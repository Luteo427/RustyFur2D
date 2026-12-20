# Записи 1191001–1192000

[По модулям](README.md) · [Предыдущий том](symbols-1191.md) · [Следующий том](symbols-1193.md)

<a id="sym-1191001"></a>

## FGenericAsyncReadFileHandle::~FGenericAsyncReadFileHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 266 · function

```
FGenericAsyncReadFileHandle::~FGenericAsyncReadFileHandle()
```

AST · строки 266–277

```
268 Объявляет — FScopeLock Lock(&LiveRequestsCritical);
269 Вызывает check(!LiveRequests.Num())
270 Цикл — for (int32 Index = 0; Index < MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE; Index++)
272   Если (HandleCache[Index])
274     Операция — delete HandleCache[Index]
```

<a id="sym-1191002"></a>

## FGenericAsyncReadFileHandle::RemoveRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 278 · function

```
void FGenericAsyncReadFileHandle::RemoveRequest(FGenericReadRequest * Req)
```

AST · строки 278–282

```
280 Объявляет — FScopeLock Lock(&LiveRequestsCritical);
281 Вызывает verify(LiveRequests.Remove(Req) == 1)
```

<a id="sym-1191003"></a>

## FGenericAsyncReadFileHandle::GetPrecachedBlock

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 283 · function

```
uint8 * FGenericAsyncReadFileHandle::GetPrecachedBlock(uint8 * UserSuppliedMemory,int64 InOffset,int64 InBytesToRead)
```

AST · строки 283–296

```
285 Объявляет — FScopeLock Lock(&LiveRequestsCritical);
286 Объявляет — uint8* Result = nullptr;
287 Перебор — for (FGenericReadRequest* Req : LiveRequests)
289   Записывает в Result значение Req->GetContainedSubblock(UserSuppliedMemory, InOffset, InBytesToRead)
290   Если (Result)
292     Выходит из ближайшего цикла или switch — break;
295 Возвращает Result
```

<a id="sym-1191004"></a>

## FGenericAsyncReadFileHandle::SizeRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 297 · function

```
IAsyncReadRequest * FGenericAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

AST · строки 297–300

```
299 Возвращает new FGenericSizeRequest(LowerLevel, *Filename, CompleteCallback)
```

<a id="sym-1191005"></a>

## FGenericAsyncReadFileHandle::ReadRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 301 · function

```
IAsyncReadRequest * FGenericAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 301–310

```
303 Объявляет — FGenericReadRequest* Result = new FGenericReadRequest(this, LowerLevel, *Filename, CompleteCallback, UserSuppliedMemory, Offset, BytesToRead, PriorityAndFlags);
304 Если (PriorityAndFlags & AIOP_FLAG_PRECACHE)
306   Объявляет — FScopeLock Lock(&LiveRequestsCritical);
307   Вызывает LiveRequests.Add(Result)
309 Возвращает Result
```

<a id="sym-1191006"></a>

## FGenericAsyncReadFileHandle::ShrinkHandleBuffers

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 312 · function

```
void FGenericAsyncReadFileHandle::ShrinkHandleBuffers()
```

AST · строки 312–325

```
314 Если (!bDisableHandleCaching)
316   Объявляет — FScopeLock Lock(&HandleCacheCritical);
317   Цикл — for (int32 Index = 0; Index < MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE; Index++)
319     Если (HandleCache[Index])
321       Вызывает HandleCache[Index]->ShrinkBuffers()
```

<a id="sym-1191007"></a>

## FGenericAsyncReadFileHandle::GetHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 327 · function

```
IFileHandle * FGenericAsyncReadFileHandle::GetHandle()
```

AST · строки 327–380

```
329 Если (bDisableHandleCaching)
331   Ветка препроцессора — #if DISABLE_BUFFERING_ON_GENERIC_ASYNC_FILE_HANDLE
332     Возвращает LowerLevel->OpenReadNoBuffering(*Filename, bAllowWrite)
333     Ветка препроцессора — #else
334       Возвращает LowerLevel->OpenRead(*Filename, bAllowWrite)
337 Объявляет — IFileHandle* Result = nullptr;
338 Если (FORCE_SINGLE_SYNC_FILE_HANDLE_PER_GENERIC_ASYNC_FILE_HANDLE)
340   Вызывает check(MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE == 1)
341   Вызывает HandleCacheCritical.Lock()
342   Если (!HandleCache[0] && !bOpenFailed)
344     Ветка препроцессора — #if DISABLE_BUFFERING_ON_GENERIC_ASYNC_FILE_HANDLE
345       Записывает в HandleCache[0] значение LowerLevel->OpenReadNoBuffering(*Filename, bAllowWrite)
346       Ветка препроцессора — #else
347         Записывает в HandleCache[0] значение LowerLevel->OpenRead(*Filename, bAllowWrite)
349     Записывает в bOpenFailed значение (HandleCache[0] == nullptr)
351   Записывает в Result значение HandleCache[0]
352   Если (!Result)
354     Вызывает HandleCacheCritical.Unlock()
357 Иначе
359   Объявляет — FScopeLock Lock(&HandleCacheCritical);
360   Цикл — for (int32 Index = 0; Index < MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE; Index++)
362     Если (HandleCache[Index])
364       Записывает в Result значение HandleCache[Index]
365       Записывает в HandleCache[Index] значение nullptr
366       Выходит из ближайшего цикла или switch — break;
369   Если (!Result && !bOpenFailed)
371     Ветка препроцессора — #if DISABLE_BUFFERING_ON_GENERIC_ASYNC_FILE_HANDLE
372       Записывает в Result значение LowerLevel->OpenReadNoBuffering(*Filename, bAllowWrite)
373       Ветка препроцессора — #else
374         Записывает в Result значение LowerLevel->OpenRead(*Filename, bAllowWrite)
376     Записывает в bOpenFailed значение (Result == nullptr)
379 Возвращает Result
```

<a id="sym-1191008"></a>

## FGenericAsyncReadFileHandle::FreeHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 382 · function

```
void FGenericAsyncReadFileHandle::FreeHandle(IFileHandle * Handle)
```

AST · строки 382–407

```
384 Если (!bDisableHandleCaching)
386   Вызывает check(!bOpenFailed)
387   Если (FORCE_SINGLE_SYNC_FILE_HANDLE_PER_GENERIC_ASYNC_FILE_HANDLE)
389     Вызывает check(Handle && Handle == HandleCache[0])
390     Вызывает HandleCacheCritical.Unlock()
391     Вызывает FPlatformProcess::Sleep(0.0f)
392     Завершает вызов без значения
395   Объявляет — FScopeLock Lock(&HandleCacheCritical);
396   Цикл — for (int32 Index = 0; Index < MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE; Index++)
398     Если (!HandleCache[Index])
400       Записывает в HandleCache[Index] значение Handle
401       Завершает вызов без значения
406 Операция — delete Handle
```

<a id="sym-1191009"></a>

## FGenericReadRequest::~FGenericReadRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 411 · function

```
FGenericReadRequest::~FGenericReadRequest()
```

AST · строки 411–428

```
413 Если (Memory)
416   Если (!bUserSuppliedMemory)
418     Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
419     Вызывает FMemory::Free(Memory)
421   Записывает в Memory значение nullptr
423 Если (PriorityAndFlags & AIOP_FLAG_PRECACHE)
425   Вызывает Owner->RemoveRequest(this)
427 Записывает в Owner значение nullptr
```

<a id="sym-1191010"></a>

## FGenericReadRequest::PerformRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 430 · function

```
void FGenericReadRequest::PerformRequest()
```

AST · строки 430–476

```
432 Вызывает LLM_SCOPE(ELLMTag::FileSystem)
434 Если (!bCanceled)
436   Объявляет — bool bMemoryHasBeenAcquired = bUserSuppliedMemory;
437   Если (FORCE_SINGLE_SYNC_FILE_HANDLE_PER_GENERIC_ASYNC_FILE_HANDLE && !bMemoryHasBeenAcquired && BytesToRead != MAX_uint64)
440     Вызывает check(!Memory)
441     Записывает в Memory значение (uint8*)FMemory::Malloc(BytesToRead)
442     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
443     Записывает в bMemoryHasBeenAcquired значение true
445   Объявляет — IFileHandle* Handle = Owner->GetHandle();
446   Записывает в bCanceled значение (Handle == nullptr)
447   Если (Handle)
449     Если (BytesToRead == MAX_int64)
451       Записывает в BytesToRead значение Handle->Size() - Offset
452       Вызывает check(BytesToRead > 0)
454     Если (!bMemoryHasBeenAcquired)
456       Вызывает check(!Memory)
457       Записывает в Memory значение (uint8*)FMemory::Malloc(BytesToRead)
458       Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
460     Вызывает check(Memory)
461     Вызывает Handle->Seek(Offset)
462     Вызывает Handle->Read(Memory, BytesToRead)
463     Вызывает Owner->FreeHandle(Handle)
465   Иначе
465     Если (!bUserSuppliedMemory && bMemoryHasBeenAcquired)
467       Вызывает check(FORCE_SINGLE_SYNC_FILE_HANDLE_PER_GENERIC_ASYNC_FILE_HANDLE)
469       Вызывает check(Memory)
470       Вызывает FMemory::Free(Memory)
471       Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
472       Записывает в Memory значение nullptr
475 Вызывает SetComplete()
```

<a id="sym-1191011"></a>

## FGenericReadRequest::CheckForPrecache

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 478 · function

```
bool FGenericReadRequest::CheckForPrecache()
```

AST · строки 478–492

```
480 Если ( ( PriorityAndFlags & AIOP_FLAG_PRECACHE ) == 0 )
482   Вызывает check(!Memory || bUserSuppliedMemory)
483   Объявляет — uint8* Result = Owner->GetPrecachedBlock(Memory, Offset, BytesToRead);
484   Если (Result)
486     Вызывает check(!bUserSuppliedMemory || Memory == Result)
487     Записывает в Memory значение Result
488     Возвращает true
491 Возвращает false
```

<a id="sym-1191012"></a>

## IPlatformFile::IPlatformFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 494 · prototype

```
IPlatformFile::IPlatformFile()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1191013"></a>

## IPlatformFile::~IPlatformFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 495 · prototype

```
IPlatformFile::~IPlatformFile()
```

Явное объявление · строки 495–495

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1191014"></a>

## IPlatformFile::OpenRead

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 497 · function

```
FFileOpenResult IPlatformFile::OpenRead(const TCHAR * Filename,IPlatformFile::EOpenReadFlags Flags)
```

AST · строки 497–515

```
499 Если (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowDelete))
501   Возвращает MakeError(TEXT("The current IPlatformFile implementation does not support the EReadFlags::AllowDelete flag"))
504 Объявляет — const bool bWrite = EnumHasAnyFlags(Flags, EOpenReadFlags::AllowWrite);
506 Объявляет — IFileHandle* Handle = OpenRead(Filename, bWrite);
507 Если (Handle != nullptr)
509   Возвращает MakeValue(Handle)
511 Иначе
513   Возвращает MakeError(TEXT("[Unknown Error] Current IPlatformFile implementation does not support returning error messages"))
```

<a id="sym-1191015"></a>

## IPlatformFile::OpenAsyncRead

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 517 · function

```
FFileOpenAsyncResult IPlatformFile::OpenAsyncRead(const TCHAR * Filename,EOpenReadFlags Flags)
```

AST · строки 517–533

```
519 Если (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowDelete))
521   Возвращает MakeError(TEXT("The current IPlatformFile implementation does not support the EReadFlags::AllowDelete flag"))
524 Объявляет — const bool bWrite = EnumHasAnyFlags(Flags, EOpenReadFlags::AllowWrite);
526 Объявляет — IAsyncReadFileHandle* Handle = OpenAsyncRead(Filename, bWrite);
527 Если (Handle != nullptr)
529   Возвращает MakeValue(Handle)
532 Возвращает MakeError(TEXT("[Unknown Error] Current IPlatformFile implementation does not support returning error messages"))
```

<a id="sym-1191016"></a>

## IPlatformFile::OpenAsyncRead

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 535 · function

```
IAsyncReadFileHandle * IPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 535–538

```
537 Возвращает new FGenericAsyncReadFileHandle(this, Filename, bAllowWrite)
```

<a id="sym-1191017"></a>

## IPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 540 · function

```
FOpenMappedResult IPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 540–546

```
545 Возвращает MakeError(TEXT("OpenMappedEx is not implemented on this platform"))
```

<a id="sym-1191018"></a>

## IPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 548 · function

```
FOpenMappedResult IPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 548–551

```
550 Возвращает MakeError(TEXT("OpenMappedEx2 is not implemented on this platform"))
```

<a id="sym-1191019"></a>

## IPlatformFile::OpenWrite

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 553 · function

```
IFileHandle * IPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 553–572

```
555 Объявляет — EOpenWriteFlags Flags = EOpenWriteFlags::None;
556 Если (bAppend)
558   Обновляет Flags операцией |= с EOpenWriteFlags::Append
560 Если (bAllowRead)
562   Обновляет Flags операцией |= с EOpenWriteFlags::AllowRead
565 Объявляет — FFileOpenResult Result = OpenWrite(Filename, Flags);
566 Если (Result.HasValue())
568   Возвращает Result.GetValue().Release()
571 Возвращает nullptr
```

<a id="sym-1191020"></a>

## IPlatformFile::OpenWrite

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 574 · function

```
FFileOpenResult IPlatformFile::OpenWrite(const TCHAR * Filename,EOpenWriteFlags Flags)
```

AST · строки 574–586

```
576 Объявляет — const bool bAppend = EnumHasAnyFlags(Flags, EOpenWriteFlags::Append);
577 Объявляет — const bool bAllowRead = EnumHasAnyFlags(Flags, EOpenWriteFlags::AllowRead);
579 Если (IFileHandle* Handle = OpenWrite(Filename, bAppend, bAllowRead); Handle != nullptr)
581   Возвращает MakeValue(Handle)
584 Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
585 Возвращает MakeError(FString::Printf(TEXT("Failed to open file '%s' for writing"), Filename != nullptr ? Filename : TEXT("<Null>")), int32(LastError))
```

<a id="sym-1191021"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 588 · prototype

```
DEFINE_STAT(STAT_AsyncFileMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191022"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 589 · prototype

```
DEFINE_STAT(STAT_AsyncFileHandles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191023"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 590 · prototype

```
DEFINE_STAT(STAT_AsyncFileRequests)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191024"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 592 · prototype

```
DEFINE_STAT(STAT_MappedFileMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191025"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 593 · prototype

```
DEFINE_STAT(STAT_MappedFileHandles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191026"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 594 · prototype

```
DEFINE_STAT(STAT_MappedFileRegions)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191027"></a>

## IFileHandle::Size

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 596 · function

```
int64 IFileHandle::Size()
```

AST · строки 596–603

```
598 Объявляет — int64 Current = Tell();
599 Вызывает SeekFromEnd()
600 Объявляет — int64 Result = Tell();
601 Вызывает Seek(Current)
602 Возвращает Result
```

<a id="sym-1191028"></a>

## IPlatformFile::GetPhysicalTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 605 · function

```
const TCHAR * IPlatformFile::GetPhysicalTypeName()
```

Возвращает результат TEXT с аргументами "PhysicalFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает TEXT("PhysicalFile")
```

<a id="sym-1191029"></a>

## IPlatformFile::GetTimeStampPair

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 610 · function

```
void IPlatformFile::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

AST · строки 610–621

```
612 Если (GetLowerLevel())
614   Вызывает GetLowerLevel()->GetTimeStampPair(PathA, PathB, OutTimeStampA, OutTimeStampB)
616 Иначе
618   Записывает в OutTimeStampA значение GetTimeStamp(PathA)
619   Записывает в OutTimeStampB значение GetTimeStamp(PathB)
```

<a id="sym-1191030"></a>

## IPlatformFile::GetTimeStampLocal

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 623 · function

```
FDateTime IPlatformFile::GetTimeStampLocal(const TCHAR * Filename)
```

AST · строки 623–632

```
625 Объявляет — FDateTime FileTimeStamp = GetTimeStamp(Filename);
628 Объявляет — FTimespan UTCOffset = FDateTime::Now() - FDateTime::UtcNow();
629 Обновляет FileTimeStamp операцией += с UTCOffset
631 Возвращает FileTimeStamp
```

<a id="sym-1191031"></a>

## IPlatformFile::FDirectoryVisitor::CallShouldVisitAndVisit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 634 · function

```
bool IPlatformFile::FDirectoryVisitor::CallShouldVisitAndVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

Границы Ctags · строки 634–642

```
636 Объявляет — FStringView LeafPathname = FPathViews::GetCleanFilename(FilenameOrDirectory);
637 Если (!ShouldVisitLeafPathname(LeafPathname))
639   Возвращает true
641 Возвращает Visit(FilenameOrDirectory, bIsDirectory)
```

<a id="sym-1191032"></a>

## IPlatformFile::FDirectoryStatVisitor::CallShouldVisitAndVisit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 644 · function

```
bool IPlatformFile::FDirectoryStatVisitor::CallShouldVisitAndVisit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

Границы Ctags · строки 644–653

```
647 Объявляет — FStringView LeafPathname = FPathViews::GetCleanFilename(FilenameOrDirectory);
648 Если (!ShouldVisitLeafPathname(LeafPathname))
650   Возвращает true
652 Возвращает Visit(FilenameOrDirectory, StatData)
```

<a id="sym-1191033"></a>

## FDirectoryVisitorFuncWrapper::FDirectoryVisitorFuncWrapper

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 659 · function

```
FDirectoryVisitorFuncWrapper::FDirectoryVisitorFuncWrapper(IPlatformFile::FDirectoryVisitorFunc InVisitorFunc)
```

AST · строки 659–662

```
660 Инициализирует — : VisitorFunc(InVisitorFunc)
661 Пустое тело функции.
```

<a id="sym-1191034"></a>

## FDirectoryVisitorFuncWrapper::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 663 · function

```
bool FDirectoryVisitorFuncWrapper::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

Возвращает результат VisitorFunc с аргументами FilenameOrDirectory, bIsDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает VisitorFunc(FilenameOrDirectory, bIsDirectory)
```

<a id="sym-1191035"></a>

## FDirectoryStatVisitorFuncWrapper::FDirectoryStatVisitorFuncWrapper

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 673 · function

```
FDirectoryStatVisitorFuncWrapper::FDirectoryStatVisitorFuncWrapper(IPlatformFile::FDirectoryStatVisitorFunc InVisitorFunc)
```

AST · строки 673–676

```
674 Инициализирует — : VisitorFunc(InVisitorFunc)
675 Пустое тело функции.
```

<a id="sym-1191036"></a>

## FDirectoryStatVisitorFuncWrapper::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 677 · function

```
bool FDirectoryStatVisitorFuncWrapper::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

Возвращает результат VisitorFunc с аргументами FilenameOrDirectory, StatData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает VisitorFunc(FilenameOrDirectory, StatData)
```

<a id="sym-1191037"></a>

## IPlatformFile::IterateDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 683 · function

```
bool IPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitorFunc Visitor)
```

AST · строки 683–687

```
685 Объявляет — FDirectoryVisitorFuncWrapper VisitorFuncWrapper(Visitor);
686 Возвращает IterateDirectory(Directory, VisitorFuncWrapper)
```

<a id="sym-1191038"></a>

## IPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 689 · function

```
bool IPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitorFunc Visitor)
```

AST · строки 689–693

```
691 Объявляет — FDirectoryStatVisitorFuncWrapper VisitorFuncWrapper(Visitor);
692 Возвращает IterateDirectoryStat(Directory, VisitorFuncWrapper)
```

<a id="sym-1191039"></a>

## IPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 695 · function

```
bool IPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 695–750

```
697 Операция — class FRecurse : public FDirectoryVisitor { public: FDirectoryVisitor& Visitor; TArray<FString>& Directories; FRecurse(FDirectoryVisitor& InVisitor, TArray<FString>& InDirectories) : FDirectoryVisitor(InVisitor.DirectoryVisitorFlags) , Visitor(InVisitor) , Directories(InDirectories) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, bIsDirectory); if (bResult && bIsDirectory) { Directories.Emplace(FilenameOrDirectory); } return bResult; } }
719 Объявляет — TArray<FString> DirectoriesToVisit;
720 Вызывает DirectoriesToVisit.Add(Directory)
722 Объявляет — constexpr int32 MinBatchSize = 1;
723 Объявляет — const EParallelForFlags ParallelForFlags = FTaskGraphInterface::IsRunning() && Visitor.IsThreadSafe() ? EParallelForFlags::Unbalanced : EParallelForFlags::ForceSingleThread;
725 Объявляет — std::atomic<bool> bResult{true};
726 Объявляет — TArray<TArray<FString>> DirectoriesToVisitNext;
727 Цикл с условием — while (bResult && DirectoriesToVisit.Num() > 0)
729   Вызывает ParallelForWithTaskContext(TEXT("IterateDirectoryRecursively.PF"), DirectoriesToVisitNext, DirectoriesToVisit.Num(), MinBatchSize, [this, &Visitor, &DirectoriesToVisit, &bResult](TArray<FString>& Directories, int32 Index) { FRecurse Recurse(Visitor, Directories); if (bResult.load(std::memory_order_relaxed) && !IterateDirectory(*DirectoriesToVisit[Index], Recurse)) { bResult.store(false, std::memory_order_relaxed); } }, ParallelForFlags)
742   Вызывает DirectoriesToVisit.Reset(Algo::TransformAccumulate(DirectoriesToVisitNext, &TArray<FString>::Num, 0))
743   Перебор — for (TArray<FString>& Directories : DirectoriesToVisitNext)
745     Вызывает DirectoriesToVisit.Append(MoveTemp(Directories))
749 Возвращает bResult
```

<a id="sym-1191040"></a>

## IPlatformFile::IterateDirectoryRecursively::FRecurse::FRecurse

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 702 · function

```
IPlatformFile::IterateDirectoryRecursively::FRecurse::FRecurse(FDirectoryVisitor & InVisitor,TArray<FString> & InDirectories)
```

AST · строки 702–707

```
703 Инициализирует — : FDirectoryVisitor(InVisitor.DirectoryVisitorFlags) , Visitor(InVisitor) , Directories(InDirectories)
706 Пустое тело функции.
```

<a id="sym-1191041"></a>

## IPlatformFile::IterateDirectoryRecursively::FRecurse::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 708 · function

```
bool IPlatformFile::IterateDirectoryRecursively::FRecurse::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 708–716

```
710 Объявляет — bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, bIsDirectory);
711 Если (bResult && bIsDirectory)
713   Вызывает Directories.Emplace(FilenameOrDirectory)
715 Возвращает bResult
```

<a id="sym-1191042"></a>

## IPlatformFile::IterateDirectoryRecursively::__anoneb6a187e0102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 734 · function

```
IPlatformFile::IterateDirectoryRecursively::__anoneb6a187e0102(TArray<FString>& Directories, int32 Index)
```

Лямбда AST · строки 734–740

```
733 Захват лямбды — [this, &Visitor, &DirectoriesToVisit, &bResult]
735 Объявляет — FRecurse Recurse(Visitor, Directories);
736 Если (bResult.load(std::memory_order_relaxed) && !IterateDirectory(*DirectoriesToVisit[Index], Recurse))
738   Вызывает bResult.store(false, std::memory_order_relaxed)
```

<a id="sym-1191043"></a>

## IPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 752 · function

```
bool IPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 752–776

```
754 Операция — class FStatRecurse : public FDirectoryStatVisitor { public: IPlatformFile& PlatformFile; FDirectoryStatVisitor& Visitor; FStatRecurse(IPlatformFile& InPlatformFile, FDirectoryStatVisitor& InVisitor) : PlatformFile(InPlatformFile) , Visitor(InVisitor) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) override { bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, StatData); if (bResult && StatData.bIsDirectory) { bResult = PlatformFile.IterateDirectoryStat(FilenameOrDirectory, *this); } return bResult; } }
774 Объявляет — FStatRecurse Recurse(*this, Visitor);
775 Возвращает IterateDirectoryStat(Directory, Recurse)
```

<a id="sym-1191044"></a>

## IPlatformFile::IterateDirectoryStatRecursively::FStatRecurse::FStatRecurse

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 759 · function

```
IPlatformFile::IterateDirectoryStatRecursively::FStatRecurse::FStatRecurse(IPlatformFile & InPlatformFile,FDirectoryStatVisitor & InVisitor)
```

AST · строки 759–763

```
760 Инициализирует — : PlatformFile(InPlatformFile) , Visitor(InVisitor)
762 Пустое тело функции.
```

<a id="sym-1191045"></a>

## IPlatformFile::IterateDirectoryStatRecursively::FStatRecurse::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 764 · function

```
bool IPlatformFile::IterateDirectoryStatRecursively::FStatRecurse::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 764–772

```
766 Объявляет — bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, StatData);
767 Если (bResult && StatData.bIsDirectory)
769   Записывает в bResult значение PlatformFile.IterateDirectoryStat(FilenameOrDirectory, *this)
771 Возвращает bResult
```

<a id="sym-1191046"></a>

## IPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 778 · function

```
bool IPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,FDirectoryVisitorFunc Visitor)
```

AST · строки 778–782

```
780 Объявляет — FDirectoryVisitorFuncWrapper VisitorFuncWrapper(Visitor);
781 Возвращает IterateDirectoryRecursively(Directory, VisitorFuncWrapper)
```

<a id="sym-1191047"></a>

## IPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 784 · function

```
bool IPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,FDirectoryStatVisitorFunc Visitor)
```

AST · строки 784–788

```
786 Объявляет — FDirectoryStatVisitorFuncWrapper VisitorFuncWrapper(Visitor);
787 Возвращает IterateDirectoryStatRecursively(Directory, VisitorFuncWrapper)
```

<a id="sym-1191048"></a>

## FFindFilesVisitor::FFindFilesVisitor

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 798 · function

```
FFindFilesVisitor::FFindFilesVisitor(IPlatformFile & InPlatformFile,TArray<FString> & InFoundFiles,const TCHAR * InFileExtension)
```

AST · строки 798–805

```
799 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , PlatformFile(InPlatformFile) , FoundFiles(InFoundFiles) , FileExtension(InFileExtension) , FileExtensionLen(InFileExtension ? FCString::Strlen(InFileExtension) : 0)
804 Пустое тело функции.
```

<a id="sym-1191049"></a>

## FFindFilesVisitor::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 806 · function

```
bool FFindFilesVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 806–825

```
808 Если (!bIsDirectory)
810   Если (FileExtensionLen > 0)
812     Объявляет — int32 FileNameLen = FCString::Strlen(FilenameOrDirectory);
813     Если (FileNameLen < FileExtensionLen || FCString::Strcmp(&FilenameOrDirectory[FileNameLen - FileExtensionLen], FileExtension) != 0)
816       Возвращает true
820   Объявляет — FString FileName(FilenameOrDirectory);
821   Объявляет — FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write);
822   Вызывает FoundFiles.Emplace(MoveTemp(FileName))
824 Возвращает true
```

<a id="sym-1191050"></a>

## IPlatformFile::FindFiles

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 828 · function

```
void IPlatformFile::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 828–832

```
830 Объявляет — FFindFilesVisitor FindFilesVisitor(*this, FoundFiles, FileExtension);
831 Вызывает IterateDirectory(Directory, FindFilesVisitor)
```

<a id="sym-1191051"></a>

## IPlatformFile::FindFilesRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 834 · function

```
void IPlatformFile::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 834–838

```
836 Объявляет — FFindFilesVisitor FindFilesVisitor(*this, FoundFiles, FileExtension);
837 Вызывает IterateDirectoryRecursively(Directory, FindFilesVisitor)
```

<a id="sym-1191052"></a>

## IPlatformFile::DeleteDirectoryRecursively

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 840 · function

```
bool IPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 840–885

```
842 Операция — class FRecurse : public FDirectoryVisitor { public: IPlatformFile& PlatformFile; uint32 FirstError = 0; FRecurse(IPlatformFile& InPlatformFile) : PlatformFile(InPlatformFile) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { PlatformFile.IterateDirectory(FilenameOrDirectory, *this); if (!PlatformFile.DeleteDirectory(FilenameOrDirectory) && FirstError == 0) { FirstError = FPlatformMisc::GetLastError(); } } else { if (PlatformFile.DeleteFile(FilenameOrDirectory)) return true; // File delete failed -- unset readonly flag and try again PlatformFile.SetReadOnly(FilenameOrDirectory, false); if (!PlatformFile.DeleteFile(FilenameOrDirectory) && FirstError == 0) { FirstError = FPlatformMisc::GetLastError(); } } return true; // continue searching } }
877 Объявляет — FRecurse Recurse(*this);
878 Вызывает Recurse.Visit(Directory, true)
879 Объявляет — const bool bSucceeded = !DirectoryExists(Directory);
880 Если (!bSucceeded)
882   Вызывает FPlatformMisc::SetLastError(Recurse.FirstError)
884 Возвращает bSucceeded
```

<a id="sym-1191053"></a>

## IPlatformFile::DeleteDirectoryRecursively::FRecurse::FRecurse

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 848 · function

```
IPlatformFile::DeleteDirectoryRecursively::FRecurse::FRecurse(IPlatformFile & InPlatformFile)
```

AST · строки 848–851

```
849 Инициализирует — : PlatformFile(InPlatformFile)
850 Пустое тело функции.
```

<a id="sym-1191054"></a>

## IPlatformFile::DeleteDirectoryRecursively::FRecurse::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 852 · function

```
bool IPlatformFile::DeleteDirectoryRecursively::FRecurse::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 852–875

```
854 Если (bIsDirectory)
856   Вызывает PlatformFile.IterateDirectory(FilenameOrDirectory, *this)
857   Если (!PlatformFile.DeleteDirectory(FilenameOrDirectory) && FirstError == 0)
859     Записывает в FirstError значение FPlatformMisc::GetLastError()
862 Иначе
864   Если (PlatformFile.DeleteFile(FilenameOrDirectory))
865     Возвращает true
868   Вызывает PlatformFile.SetReadOnly(FilenameOrDirectory, false)
869   Если (!PlatformFile.DeleteFile(FilenameOrDirectory) && FirstError == 0)
871     Записывает в FirstError значение FPlatformMisc::GetLastError()
874 Возвращает true
```

<a id="sym-1191055"></a>

## IPlatformFile::CopyFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 888 · function

```
bool IPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 888–941

```
890 Объявляет — const int64 MaxBufferSize = 1024*1024;
892 Объявляет — TUniquePtr<IFileHandle> FromFile(OpenRead(From, (ReadFlags & EPlatformFileRead::AllowWrite) != EPlatformFileRead::None));
893 Если (!FromFile)
895   Возвращает false
897 Объявляет — TUniquePtr<IFileHandle> ToFile(OpenWrite(To, false, (WriteFlags & EPlatformFileWrite::AllowRead) != EPlatformFileWrite::None));
898 Если (!ToFile)
900   Объявляет — bool bFailed = true;
901   Если ((WriteFlags & EPlatformFileWrite::AttemptDeleteAndCreate) != EPlatformFileWrite::None)
903     Если (DeleteFile(To))
905       Записывает в ToFile значение TUniquePtr<IFileHandle>(OpenWrite(To, false, (WriteFlags & EPlatformFileWrite::AllowRead) != EPlatformFileWrite::None))
906       Записывает в bFailed значение (!ToFile)
909   Если (bFailed)
911     Возвращает false
914 Объявляет — int64 Size = FromFile->Size();
915 Если (Size < 1)
917   Вызывает check(Size == 0)
918   Возвращает true
920 Объявляет — int64 AllocSize = FMath::Min<int64>(MaxBufferSize, Size);
921 Вызывает check(AllocSize)
922 Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(int32(AllocSize));
923 Вызывает check(Buffer)
924 Цикл с условием — while (Size)
926   Объявляет — int64 ThisSize = FMath::Min<int64>(AllocSize, Size);
927   Если (!FromFile->Read(Buffer, ThisSize))
929     Выходит из ближайшего цикла или switch — break;
931   Если (!ToFile->Write(Buffer, ThisSize))
933     Выходит из ближайшего цикла или switch — break;
935   Обновляет Size операцией -= с ThisSize
936   Вызывает check(Size >= 0)
938 Вызывает FMemory::Free(Buffer)
939 Вызывает check(Size >= 0)
940 Возвращает Size == 0
```

<a id="sym-1191056"></a>

## IPlatformFile::CopyDirectoryTree

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 943 · function

```
bool IPlatformFile::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

AST · строки 943–1021

```
945 Вызывает check(DestinationDirectory)
946 Вызывает check(Source)
948 Объявляет — FString DestDir(DestinationDirectory);
949 Вызывает FPaths::NormalizeDirectoryName(DestDir)
951 Объявляет — FString SourceDir(Source);
952 Вызывает FPaths::NormalizeDirectoryName(SourceDir)
955 Если (!DirectoryExists(*SourceDir))
957   Возвращает false
961 Если (!DirectoryExists(*DestDir) && !CreateDirectoryTree(*DestDir))
964   Возвращает false
968 Операция — struct FCopyFilesAndDirs : public FDirectoryVisitor { IPlatformFile & PlatformFile; const TCHAR* SourceRoot; const TCHAR* DestRoot; bool bOverwrite; FCopyFilesAndDirs(IPlatformFile& InPlatformFile, const TCHAR* InSourceRoot, const TCHAR* InDestRoot, bool bInOverwrite) : PlatformFile(InPlatformFile) , SourceRoot(InSourceRoot) , DestRoot(InDestRoot) , bOverwrite(bInOverwrite) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { FString NewName(FilenameOrDirectory); // change the root NewName = NewName.Replace(SourceRoot, DestRoot); if (bIsDirectory) { // create new directory structure if (!PlatformFile.CreateDirectoryTree(*NewName) && !PlatformFile.DirectoryExists(*NewName)) { return false; } } else { // Delete destination file if it exists and we are overwriting if (PlatformFile.FileExists(*NewName) && bOverwrite) { PlatformFile.DeleteFile(*NewName); } // Copy file from source if (!PlatformFile.CopyFile(*NewName, FilenameOrDirectory)) { // Not all files could be copied return false; } } return true; // continue searching } }
1017 Объявляет — FCopyFilesAndDirs CopyFilesAndDirs(*this, *SourceDir, *DestDir, bOverwriteAllExisting);
1020 Возвращает IterateDirectoryRecursively(*SourceDir, CopyFilesAndDirs)
```

<a id="sym-1191057"></a>

## IPlatformFile::CopyDirectoryTree::FCopyFilesAndDirs::FCopyFilesAndDirs

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 975 · function

```
IPlatformFile::CopyDirectoryTree::FCopyFilesAndDirs::FCopyFilesAndDirs(IPlatformFile & InPlatformFile,const TCHAR * InSourceRoot,const TCHAR * InDestRoot,bool bInOverwrite)
```

AST · строки 975–981

```
976 Инициализирует — : PlatformFile(InPlatformFile) , SourceRoot(InSourceRoot) , DestRoot(InDestRoot) , bOverwrite(bInOverwrite)
980 Пустое тело функции.
```

<a id="sym-1191058"></a>

## IPlatformFile::CopyDirectoryTree::FCopyFilesAndDirs::Visit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 983 · function

```
bool IPlatformFile::CopyDirectoryTree::FCopyFilesAndDirs::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 983–1013

```
985 Объявляет — FString NewName(FilenameOrDirectory);
987 Записывает в NewName значение NewName.Replace(SourceRoot, DestRoot)
989 Если (bIsDirectory)
992   Если (!PlatformFile.CreateDirectoryTree(*NewName) && !PlatformFile.DirectoryExists(*NewName))
994     Возвращает false
997 Иначе
1000   Если (PlatformFile.FileExists(*NewName) && bOverwrite)
1002     Вызывает PlatformFile.DeleteFile(*NewName)
1006   Если (!PlatformFile.CopyFile(*NewName, FilenameOrDirectory))
1009     Возвращает false
1012 Возвращает true
```

<a id="sym-1191059"></a>

## IPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1023 · function

```
FString IPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1026

```
1025 Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1191060"></a>

## IPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1028 · function

```
FString IPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1191061"></a>

## InternalCreateDirectoryTree

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1033 · function

```
bool InternalCreateDirectoryTree(IPlatformFile & Ipf,const FString & Directory)
```

AST · строки 1033–1061

```
1036 Если (Ipf.CreateDirectory(*Directory))
1037   Возвращает true
1041 Объявляет — int32 SeparatorIndex = -1;
1042 Если (Directory.FindLastChar(TEXT('/'), /* out */ SeparatorIndex))
1044   Если (SeparatorIndex)
1046     Если (!InternalCreateDirectoryTree(Ipf, Directory.Left(SeparatorIndex)))
1047       Возвращает false
1049     Если (Ipf.CreateDirectory(*Directory))
1050       Возвращает true
1054 Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
1055 Объявляет — const bool bExists = Ipf.DirectoryExists(*Directory);
1056 Если (!bExists)
1058   Вызывает FPlatformMisc::SetLastError(ErrorCode)
1060 Возвращает bExists
```

<a id="sym-1191062"></a>

## IPlatformFile::CreateDirectoryTree

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1063 · function

```
bool IPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

AST · строки 1063–1069

```
1065 Объявляет — FString LocalDirname(Directory);
1066 Вызывает FPaths::NormalizeDirectoryName(LocalDirname)
1068 Возвращает InternalCreateDirectoryTree(*this, LocalDirname)
```

<a id="sym-1191063"></a>

## FFileJournalFileHandle::ToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1071 · function

```
FString FFileJournalFileHandle::ToString()
```

AST · строки 1071–1082

```
1073 Объявляет — FString Output;
1074 Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Output.GetCharArray();
1075 Вызывает CharArray.AddUninitialized(sizeof(FFileJournalFileHandle) * 2 + 3)
1076 Объявляет — TCHAR* Data = CharArray.GetData();
1077 Записывает в Data[0] значение '0'
1078 Записывает в Data[1] значение 'x'
1079 Вызывает UE::String::BytesToHexLower(Bytes, Data + 2)
1080 Записывает в CharArray.Last() значение TCHAR('\0')
1081 Возвращает Output
```

<a id="sym-1191064"></a>

## UE::PlatformFileJournal::Private::CreateInvalidFileHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1087 · function

```
FFileJournalFileHandle UE::PlatformFileJournal::Private::CreateInvalidFileHandle()
```

AST · строки 1087–1095

```
1089 Объявляет — FFileJournalFileHandle Result;
1090 Перебор — for (uint8& Byte : Result.Bytes)
1092   Записывает в Byte значение 0
1094 Возвращает Result
```

<a id="sym-1191065"></a>

## UE::PlatformFileJournal::Private::ToJournalData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1097 · function

```
FFileJournalData UE::PlatformFileJournal::Private::ToJournalData(const FFileStatData & StatData)
```

AST · строки 1097–1106

```
1099 Объявляет — FFileJournalData JournalData;
1100 Записывает в JournalData.ModificationTime значение StatData.ModificationTime
1101 Записывает в JournalData.JournalHandle значение FileJournalFileHandleInvalid
1102 Записывает в JournalData.bIsValid значение StatData.bIsValid
1103 Записывает в JournalData.bIsDirectory значение StatData.bIsDirectory
1104 Записывает в JournalData.bIsReadOnly значение StatData.bIsReadOnly
1105 Возвращает JournalData
```

<a id="sym-1191066"></a>

## IPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1114 · function

```
bool IPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError)
```

AST · строки 1114–1126

```
1117 Если (OutErrorLevel)
1119   Записывает в *OutErrorLevel значение ELogVerbosity::Display
1121 Если (OutError)
1123   Записывает в *OutError значение UE::PlatformFileJournal::Private::PlatformNotAvailableMessage
1125 Возвращает false
```

<a id="sym-1191067"></a>

## IPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1128 · function

```
uint64 IPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError) const
```

AST · строки 1128–1140

```
1131 Если (OutErrorLevel)
1133   Записывает в *OutErrorLevel значение ELogVerbosity::Display
1135 Если (OutError)
1137   Записывает в *OutError значение UE::PlatformFileJournal::Private::PlatformNotAvailableMessage
1139 Возвращает 0
```

<a id="sym-1191068"></a>

## IPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1142 · function

```
EFileJournalResult IPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeOrPath,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError)
```

AST · строки 1142–1152

```
1145 Если (OutError)
1147   Записывает в *OutError значение UE::PlatformFileJournal::Private::PlatformNotAvailableMessage
1149 Записывает в OutJournalId значение FileJournalIdInvalid
1150 Записывает в OutEntryHandle значение FileJournalEntryHandleInvalid
1151 Возвращает EFileJournalResult::InvalidPlatform
```

<a id="sym-1191069"></a>

## IPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1154 · function

```
bool IPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError)
```

AST · строки 1154–1161

```
1156 Возвращает this->IterateDirectoryStat(Directory, [&Visitor](const TCHAR* InPackageFilename, const FFileStatData& StatData) { return Visitor(InPackageFilename, UE::PlatformFileJournal::Private::ToJournalData(StatData)); })
```

<a id="sym-1191070"></a>

## IPlatformFile::FileJournalIterateDirectory::__anoneb6a187e0202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1158 · function

```
IPlatformFile::FileJournalIterateDirectory::__anoneb6a187e0202(const TCHAR* InPackageFilename, const FFileStatData& StatData)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [&Visitor]
1159 Возвращает Visitor(InPackageFilename, UE::PlatformFileJournal::Private::ToJournalData(StatData))
```

<a id="sym-1191071"></a>

## IPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1163 · function

```
FFileJournalData IPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError)
```

AST · строки 1163–1166

```
1165 Возвращает UE::PlatformFileJournal::Private::ToJournalData(this->GetStatData(FilenameOrDirectory))
```

<a id="sym-1191072"></a>

## IPlatformFile::FileJournalReadModified

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1168 · function

```
EFileJournalResult IPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError)
```

AST · строки 1168–1179

```
1173 Записывает в OutNextJournalEntry значение FileJournalEntryHandleInvalid
1174 Если (OutError)
1176   Записывает в *OutError значение UE::PlatformFileJournal::Private::PlatformNotAvailableMessage
1178 Возвращает EFileJournalResult::InvalidPlatform
```

<a id="sym-1191073"></a>

## IPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1181 · function

```
FString IPlatformFile::FileJournalGetVolumeName(FStringView Path)
```

AST · строки 1181–1188

```
1183 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(FString(Path));
1184 Объявляет — FStringView VolumeName;
1185 Объявляет — FStringView Remainder;
1186 Вызывает FPathViews::SplitVolumeSpecifier(FullPath, VolumeName, Remainder)
1187 Возвращает FString(VolumeName)
```

<a id="sym-1191074"></a>

## IPhysicalPlatformFile::Initialize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 1190 · function

```
bool IPhysicalPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 1190–1195

```
1193 Вызывает check(Inner == NULL)
1194 Возвращает true
```

<a id="sym-1191075"></a>

## FMMapFileReadTest::RunTest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFileTest.cpp, строка 22 · function

```
bool FMMapFileReadTest::RunTest(const FString & InParameter)
```

AST · строки 22–81

```
24 Объявляет — const FString TempDir = FPaths::AutomationTransientDir();
25 Объявляет — const FString ReadPrefix = "MMap_FileToRead";
26 Объявляет — const FString TxtExtension = ".txt";
27 Объявляет — const FString TempFileToRead = FPaths::ConvertRelativePathToFull(FPaths::CreateTempFilename(*TempDir, *ReadPrefix, *TxtExtension));
28 Объявляет — const FString TestDirectory = FPaths::GetPath(TempFileToRead);
31 Объявляет — const bool bMakeTree = true;
32 Вызывает UTEST_TRUE("Making directory tree", IFileManager::Get().MakeDirectory(*TestDirectory, bMakeTree))
35 Объявляет — const char FileContent[] = "Temp file to read.";
36 Объявляет — IFileHandle* FileHandle = nullptr;
37 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
39 Записывает в FileHandle значение PlatformFile.OpenWrite(*TempFileToRead)
41 Если (FileHandle == nullptr)
43   Возвращает false
46 Вызывает FileHandle->Write((uint8*)FileContent, sizeof(FileContent))
47 Вызывает FileHandle->Flush()
48 Операция — delete FileHandle
50 Объявляет — FOpenMappedResult ResMap = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx2(*TempFileToRead);
51 Объявляет — TUniquePtr<IMappedFileHandle> Handle = ResMap.HasError() ? nullptr : ResMap.StealValue();
53 Если (Handle)
55   Объявляет — IMappedFileRegion* Region = Handle->MapRegion();
57   Объявляет — int64 Size = Region->GetMappedSize();
59   Вызывает UTEST_TRUE("Mapped size valid", Size >= sizeof(FileContent))
61   Объявляет — const char* Data = (const char*)Region->GetMappedPtr();
63   Объявляет — const bool bMemcmpSuccess = FMemory::Memcmp(FileContent, Data, sizeof(FileContent)) == 0;
64   Вызывает UTEST_TRUE("Mapped data valid", bMemcmpSuccess)
66   Операция — delete Region
68   Возвращает true
72 Если (ResMap.HasError())
74   Если (ResMap.GetError().GetMessage() == TEXT("OpenMappedEx2 is not implemented on this platform"))
76     Возвращает true
80 Возвращает false
```

<a id="sym-1191076"></a>

## FMMapFileWriteTest::RunTest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFileTest.cpp, строка 86 · function

```
bool FMMapFileWriteTest::RunTest(const FString & InParameter)
```

AST с фрагментами · строки 86–151

```
88 Объявляет — const FString TempDir = FPaths::AutomationTransientDir();
89 Объявляет — const FString WritePrefix = "MMap_FileToWrite";
90 Объявляет — const FString TxtExtension = ".txt";
91 Объявляет — const FString TempFileToWrite = FPaths::ConvertRelativePathToFull(FPaths::CreateTempFilename(*TempDir, *WritePrefix, *TxtExtension));
92 Объявляет — const int64 MapAddressSpaceSize = 1024;
93 Объявляет — const FString TestDirectory = FPaths::GetPath(TempFileToWrite);
96 Объявляет — const bool bMakeTree = true;
97 Вызывает UTEST_TRUE("Making directory tree", IFileManager::Get().MakeDirectory(*TestDirectory, bMakeTree))
99 Объявляет — const char FileContent[] = "Temp file to write.";
101 Объявляет — FOpenMappedResult ResMap = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx2( *TempFileToWrite, IPlatformFile::EOpenMappedFlags::OpenForWrite, MapAddressSpaceSize);
105 Если (ResMap.HasError())
107   Объявляет — const bool bNotImplemented = ResMap.GetError().GetMessage() == TEXT("OpenMappedEx2 is not implemented on this platform");
108   Вызывает UTEST_TRUE("OpenMappedEx2 failed but is implemented for the platform", bNotImplemented)
110   Возвращает bNotImplemented
114 Объявляет — TUniquePtr<IMappedFileHandle> Handle = ResMap.StealValue();
116 Объявляет — IMappedFileRegion* Region = Handle->MapRegion(0, MapAddressSpaceSize, EMappedFileFlags::EFileWritable);
118 Объявляет — uint8* MapPtr = (uint8*)Region->GetMappedPtr();
119 Объявляет — uint64 MapSize = Region->GetMappedSize();
121 Вызывает check(sizeof(FileContent) <= MapSize)
122 Вызывает FMemory::Memcpy(MapPtr, (uint8*)FileContent, sizeof(FileContent))
123 Вызывает Handle->Flush()
125 Операция — delete Region
128 Записывает в ResMap значение FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx2( *TempFileToWrite, IPlatformFile::EOpenMappedFlags::OpenForWrite | IPlatformFile::EOpenMappedFlags::OpenExisting, MapAddressSpaceSize)
131 Вызывает UTEST_TRUE("OpenMappedEx2 OpenForWrite | OpenExisting succeed", ResMap.HasValue())
134 Объявляет — TUniquePtr<IMappedFileHandle> Handle = ResMap.StealValue();
136 Объявляет — IMappedFileRegion* Region = Handle->MapRegion();
138 Объявляет — int64 Size = Region->GetMappedSize();
140 Вызывает UTEST_TRUE("Mapped size valid", Size >= sizeof(FileContent))
142 Объявляет — const char* Data = (const char*)Region->GetMappedPtr();
144 Объявляет — const bool bMemcmpSuccess = FMemory::Memcmp(FileContent, Data, sizeof(FileContent)) == 0;
145 Вызывает UTEST_TRUE("Mapped data valid", bMemcmpSuccess)
147 Операция — delete Region
150 Возвращает true
```

<a id="sym-1191077"></a>

## FPoolDesc::FPoolDesc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 39 · function

```
FPoolDesc::FPoolDesc(uint32 InSize,const uint32 InNumAllocs)
```

AST · строки 39–43

```
40 Инициализирует — : Size(InSize) , NumAllocs(InNumAllocs)
42 Пустое тело функции.
```

<a id="sym-1191078"></a>

## MakePoolDesc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 64 · function

```
FPoolDesc MakePoolDesc(uint32 NumAllocs)
```

AST · строки 64–69

```
66 Операция — static_assert(IsAligned(AllocSize, FGenericPlatformMallocCrash::REQUIRED_ALIGNMENT), "All pool sizes in FGenericPlatformMallocCrash must be aligned to required alignment.");
68 Возвращает FPoolDesc(AllocSize, NumAllocs * NUM_ALLOCS_MODIFIER)
```

<a id="sym-1191079"></a>

## FGenericPlatformMallocCrash::GetPoolDesc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 93 · function

```
const FPoolDesc & FGenericPlatformMallocCrash::GetPoolDesc(uint32 Index) const
```

Возвращает результат индексирования AllPoolDesc значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа AllPoolDesc.

Границы Ctags · строки 93–96

```
95 Возвращает AllPoolDesc[Index]
```

<a id="sym-1191080"></a>

## FMallocCrashPool::FMallocCrashPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 120 · function

```
FMallocCrashPool::FMallocCrashPool(const FPoolDesc & PoolDesc,FGenericPlatformMallocCrash & Outer)
```

AST · строки 120–144

```
120 Инициализирует — : NumUsed(0), MaxUsedIndex(0), MaxNumUsed(0), TotalNumUsed(0), AllocationSize( PoolDesc.Size ), MaxNumAllocations( PoolDesc.NumAllocs )
128 Записывает в Allocations значение TArrayView<FPtrInfo>( reinterpret_cast<FPtrInfo*>(Outer.AllocateFromBookkeeping(MaxNumAllocations * sizeof(FPtrInfo))), MaxNumAllocations )
133 Записывает в AllocBase значение (uint8*)Outer.AllocateFromSmallPool(AllocationSize * MaxNumAllocations)
134 Цикл — for( uint32 Index = 0; Index < MaxNumAllocations; ++Index )
136   Операция — new (&Allocations[Index]) FPtrInfo(AllocBase + Index * AllocationSize)
139 Записывает в AllocatedMemory значение MaxNumAllocations*AllocationSize + MaxNumAllocations*sizeof(FPtrInfo)
141 Ветка препроцессора — #ifdef _DEBUG
142   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "FMallocCrashPool Size=%5u Num=%4i Mem=%8u\n" ), PoolDesc.Size, MaxNumAllocations, AllocatedMemory )
```

<a id="sym-1191081"></a>

## FMallocCrashPool::AllocateFromPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 146 · function

```
uint8 * FMallocCrashPool::AllocateFromPool(uint32 InAllocationSize)
```

AST · строки 146–184

```
148 Вызывает DebugVerify()
151 Объявляет — FPtrInfo* PtrInfo = nullptr;
152 Цикл — for (uint32 Index = 0; Index < MaxNumAllocations; ++Index)
154   Если (FPtrInfo& PtrIt = Allocations[Index]; PtrIt.Size == 0)
156     Записывает в PtrInfo значение &PtrIt
157     Записывает в MaxUsedIndex значение FMath::Max(MaxUsedIndex,Index)
158     Выходит из ближайшего цикла или switch — break;
162 Если ( PtrInfo )
164   Операция — NumUsed++
165   Операция — TotalNumUsed++
166   Записывает в MaxNumUsed значение FMath::Max(MaxNumUsed,NumUsed)
167   Записывает в PtrInfo->Size значение InAllocationSize
169   Вызывает FMemory::Memset( (void*)PtrInfo->Ptr, FGenericPlatformMallocCrash::MEM_TAG, PtrInfo->Size )
170   Вызывает DebugVerify()
174   Возвращает PtrInfo->Ptr
176 Иначе
178   Вызывает UE_DEBUG_BREAK()
179   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "AllocateFromPool run out of memory allocating %u bytes for %u allocations\n" ), InAllocationSize, MaxNumAllocations )
180   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "Please increase MaxNumAllocations for that pool, exiting...\n" ) )
181   Вызывает FPlatformMisc::RequestExit( true, TEXT("GenericPlatformmallocCrash::AllocateFromPool"))
183 Возвращает nullptr
```

<a id="sym-1191082"></a>

## FMallocCrashPool::TryFreeFromPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 187 · function

```
void FMallocCrashPool::TryFreeFromPool(uint8 * Ptr)
```

AST · строки 187–211

```
192 Объявляет — int32 Index = int32((Ptr - AllocBase) / AllocationSize);
193 Если (Index < 0 || Index >=(int32)MaxNumAllocations)
195   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to free PoolSize=%u, PooledPtr=0x%016llx \n"), AllocationSize, (uint64)Ptr)
198   Вызывает UE_DEBUG_BREAK()
200 Иначе
202   Объявляет — FPtrInfo& PtrIt = Allocations[Index];
203   Вызывает FMemory::Memset((void*)PtrIt.Ptr, FGenericPlatformMallocCrash::MEM_WIPETAG, PtrIt.Size)
205   Записывает в PtrIt.Size значение 0
206   Операция — NumUsed--
210 Вызывает DebugVerify()
```

<a id="sym-1191083"></a>

## FMallocCrashPool::GetAllocationSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 213 · function

```
uint64 FMallocCrashPool::GetAllocationSize(uint8 * Ptr) const
```

AST · строки 213–222

```
215 Объявляет — SIZE_T Offset = Ptr - AllocBase;
216 Объявляет — int32 Index = int32(Offset / AllocationSize);
217 Если (Index < 0 || (uint32)Index >= MaxNumAllocations)
219   Вызывает UE_DEBUG_BREAK()
221 Возвращает Allocations[Index].Size
```

<a id="sym-1191084"></a>

## FMallocCrashPool::GetPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 224 · function

```
FMallocCrashPool & FMallocCrashPool::GetPool(int32 Index)
```

Границы Ctags · строки 224–228

```
226 Вызывает checkSlow(Index >= 0 && Index < FGenericPlatformMallocCrash::NUM_POOLS)
227 Возвращает ((FMallocCrashPool*)&BytePools)[Index]
```

<a id="sym-1191085"></a>

## FMallocCrashPool::GetPools

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 230 · function

```
TConstArrayView<FMallocCrashPool> FMallocCrashPool::GetPools()
```

AST · строки 230–233

```
232 Возвращает TConstArrayView<FMallocCrashPool>((const FMallocCrashPool*)&BytePools, FGenericPlatformMallocCrash::NUM_POOLS)
```

<a id="sym-1191086"></a>

## FMallocCrashPool::DebugVerify

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 236 · function

```
void FMallocCrashPool::DebugVerify()
```

AST · строки 236–247

```
238 Ветка препроцессора — #ifdef _DEBUG
239   Цикл — for( uint32 Index = 0; Index < MaxNumAllocations; ++Index )
241     Если (FPtrInfo& PtrIt = Allocations[Index]; PtrIt.Size > 32768)
243       Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1191087"></a>

## FGenericPlatformMallocCrash::FGenericPlatformMallocCrash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 255 · function

```
FGenericPlatformMallocCrash::FGenericPlatformMallocCrash(FMalloc * MainMalloc)
```

AST · строки 255–294

```
256 Инициализирует — : SmallMemoryPoolSize(CalculateSmallPoolTotalSize()) , BookkeepingPoolSize(CalculateBookkeepingPoolTotalSize()) , PreviousMalloc(MainMalloc)
260 Вызывает LLM_SCOPE(ELLMTag::GenericPlatformMallocCrash)
261 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GenericPlatformMallocCrashPlatform)
263 Объявляет — const uint32 LargeMemoryPoolSize = Align((int32)LARGE_MEMORYPOOL_SIZE,SafePageSize());
264 Записывает в LargeMemoryPool значение (uint8*)FPlatformMemory::BinnedAllocFromOS(LargeMemoryPoolSize)
265 Записывает в SmallMemoryPool значение (uint8*)FPlatformMemory::BinnedAllocFromOS((SIZE_T)SmallMemoryPoolSize)
266 Записывает в BookkeepingPool значение (uint8*)FPlatformMemory::BinnedAllocFromOS((SIZE_T)BookkeepingPoolSize)
268 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, LargeMemoryPool, LargeMemoryPoolSize))
269 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, SmallMemoryPool, SmallMemoryPoolSize))
270 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, BookkeepingPool, BookkeepingPoolSize))
272 Вызывает MemoryTrace_Alloc((uint64)LargeMemoryPool, LargeMemoryPoolSize, alignof(uint8), EMemoryTraceRootHeap::SystemMemory)
273 Вызывает MemoryTrace_Alloc((uint64)SmallMemoryPool, SmallMemoryPoolSize, alignof(uint8), EMemoryTraceRootHeap::SystemMemory)
274 Вызывает MemoryTrace_Alloc((uint64)BookkeepingPool, BookkeepingPoolSize, alignof(uint8), EMemoryTraceRootHeap::SystemMemory)
276 Если ( !SmallMemoryPool || !LargeMemoryPool || !BookkeepingPool )
278   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "Memory pools allocations failed, exiting...\n" ) )
279   Вызывает FPlatformMisc::RequestExit(true, TEXT("GenericPlatformmallocCrash().MemoryPoolsAllocationsFailed"))
282 Если (!IsAligned(LargeMemoryPool, REQUIRED_ALIGNMENT) || !IsAligned(SmallMemoryPool, REQUIRED_ALIGNMENT) || !IsAligned(BookkeepingPool, REQUIRED_ALIGNMENT))
286   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "OS allocations must be aligned to a value multiple of 16, exiting...\n" ) )
287   Вызывает FPlatformMisc::RequestExit(true, TEXT("GenericPlatformmallocCrash().InvalidAlignment"))
290 Вызывает InitializeSmallPools()
291 Ветка препроцессора — #ifdef _DEBUG
292   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "FGenericPlatformMallocCrash overhead is %u bytes\n" ), LargeMemoryPoolSize+CalculateSmallPoolTotalSize() )
```

<a id="sym-1191088"></a>

## FGenericPlatformMallocCrash::~FGenericPlatformMallocCrash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 296 · function

```
FGenericPlatformMallocCrash::~FGenericPlatformMallocCrash()
```

AST · строки 296–303

```
298 Цикл — for (int32 Index = NUM_POOLS; Index; )
300   Операция — --Index
301   Вызывает DestructItem(&FMallocCrashPool::GetPool(Index))
```

<a id="sym-1191089"></a>

## FGenericPlatformMallocCrash::Get

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 305 · function

```
FGenericPlatformMallocCrash & FGenericPlatformMallocCrash::Get(FMalloc * MainMalloc)
```

Границы Ctags · строки 305–309

```
307 Объявляет — static FGenericPlatformMallocCrash CrashMalloc( MainMalloc );
308 Возвращает CrashMalloc
```

<a id="sym-1191090"></a>

## FGenericPlatformMallocCrash::SetAsGMalloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 311 · function

```
void FGenericPlatformMallocCrash::SetAsGMalloc()
```

AST · строки 311–321

```
313 Вызывает InternalLock.Lock()
314 Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&UE::Private::GMalloc, this)
315 Если (PLATFORM_USES_FIXED_GMalloc_CLASS && GFixedMallocLocationPtr)
317   Записывает в *GFixedMallocLocationPtr значение this
319 Записывает в CrashedThreadId значение FPlatformTLS::GetCurrentThreadId()
320 Записывает в GIsMallocCrashActive значение true
```

<a id="sym-1191091"></a>

## FGenericPlatformMallocCrash::IsActive

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 323 · function

```
bool FGenericPlatformMallocCrash::IsActive()
```

AST · строки 323–326

```
325 Возвращает GIsMallocCrashActive
```

<a id="sym-1191092"></a>

## FGenericPlatformMallocCrash::Malloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 328 · function

```
void * FGenericPlatformMallocCrash::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 328–372

```
330 Объявляет — const uint32 Size32 = (uint32)Size;
331 Если ( Alignment > 16 )
333   Вызывает UE_DEBUG_BREAK()
334   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "Alignment > 16 is not supported\n" ) )
337 Если ( CheckThreadForAllocation() )
339   Объявляет — FMallocCrashPool* Pool = ChoosePoolForSize( Size32 );
340   Если ( Pool )
342     Объявляет — const uint8* PooledPtr = Pool->AllocateFromPool( Size32 );
343     Возвращает (void*)PooledPtr
345   Иначе
347     Объявляет — const uint32 SizeWithOverhead = Size32 + sizeof(FPtrInfo);
348     Записывает в LargeMemoryPoolOffset значение Align( LargeMemoryPoolOffset, REQUIRED_ALIGNMENT )
350     Если ( LargeMemoryPoolOffset + SizeWithOverhead <= LARGE_MEMORYPOOL_SIZE )
352       Объявляет — const uint32 ReturnMemoryPoolOffset = LargeMemoryPoolOffset;
353       Обновляет LargeMemoryPoolOffset операцией += с SizeWithOverhead
355       Объявляет — FPtrInfo* PtrInfo = (FPtrInfo*)(LargeMemoryPool+ReturnMemoryPoolOffset);
356       Записывает в PtrInfo->Size значение Size32
357       Записывает в PtrInfo->Ptr значение LargeMemoryPool+ReturnMemoryPoolOffset+sizeof(FPtrInfo)
359       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "Malloc Size=%d LargeMemoryPoolOffset=%d \n" ), Size32, LargeMemoryPoolOffset )
360       Возвращает (void*)PtrInfo->Ptr
362     Иначе
364       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "MallocCrash run out of memory allocating %u bytes, free %u bytes\n" ), Size32, LARGE_MEMORYPOOL_SIZE-LargeMemoryPoolOffset )
365       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Please increase LARGE_MEMORYPOOL_SIZE, exiting...\n"))
366       Вызывает UE_DEBUG_BREAK()
367       Вызывает FPlatformMisc::RequestExit( true, TEXT("GenericPlatformmallocCrash::Malloc.OutOfMemory"))
371 Возвращает nullptr
```

<a id="sym-1191093"></a>

## FGenericPlatformMallocCrash::Realloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 374 · function

```
void * FGenericPlatformMallocCrash::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 374–433

```
376 Если ( CheckThreadForAllocation() )
378   Объявляет — void* Result = nullptr;
379   Если ( Ptr && NewSize )
381     Объявляет — SIZE_T PtrSize = 0;
382     Объявляет — const bool bPreviousMalloc = NewSize > 0 && Ptr && !(IsPtrInLargePool(Ptr)||IsPtrInSmallPool(Ptr));
384     Если ( bPreviousMalloc )
387       Если ( FCStringWide::Stricmp( PreviousMalloc->GetDescriptiveName(), TEXT("binned") ) == 0 || FCStringWide::Stricmp( PreviousMalloc->GetDescriptiveName(), TEXT("binned2")) == 0 || FCStringWide::Stricmp( PreviousMalloc->GetDescriptiveName(), TEXT("binned3")) == 0 || FCStringWide::Stricmp( PreviousMalloc->GetDescriptiveName(), TEXT("jemalloc") ) == 0 )
393         Если (!PreviousMalloc->GetAllocationSize(Ptr, PtrSize) || PtrSize == 0)
395           Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "Realloc from previous malloc - we were not able to get correct allocation size, exiting...\n" ) )
396           Вызывает FPlatformMisc::RequestExit( true, TEXT("GenericPlatformmallocCrash::Realloc.InvalidAllocationSize"))
400       Иначе
402         Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "Realloc from previous malloc - we don't know how to get allocation size, exiting...\n" ) )
403         Вызывает FPlatformMisc::RequestExit( true, TEXT("GenericPlatformmallocCrash::Realloc.CanNotHandleMissingAllocationSize"))
406     Иначе
408       Записывает в PtrSize значение GetAllocationSize(Ptr)
411     Записывает в Result значение Malloc( NewSize, REQUIRED_ALIGNMENT )
412     Вызывает FMemory::Memcpy( Result, Ptr, FMath::Min(NewSize,PtrSize) )
414     Если ( PtrSize > 32768 )
416       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "Realloc PtrSize=%u NewSize=%u PooledPtr=0x%016llx\n" ), (uint32)PtrSize, (uint32)NewSize, (uint64)Ptr )
419     Вызывает Free( Ptr )
421   Иначе
421     Если ( Ptr == nullptr )
423       Записывает в Result значение Malloc( NewSize, REQUIRED_ALIGNMENT )
425     Иначе
427       Вызывает Free( Ptr )
428       Записывает в Result значение nullptr
430   Возвращает Result
432 Возвращает nullptr
```

<a id="sym-1191094"></a>

## FGenericPlatformMallocCrash::Free

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 435 · function

```
void FGenericPlatformMallocCrash::Free(void * Ptr)
```

AST · строки 435–460

```
437 Если ( CheckThreadForFree() )
439   Если ( IsPtrInSmallPool(Ptr) )
441     Объявляет — FMallocCrashPool* Pool = FindPoolForAlloc(Ptr);
442     Если ( Pool )
444       Вызывает Pool->TryFreeFromPool( (uint8*)Ptr )
446     Иначе
448       Вызывает UE_DEBUG_BREAK()
451   Иначе
451     Если ( IsPtrInLargePool(Ptr) )
455     Иначе
```

<a id="sym-1191095"></a>

## FGenericPlatformMallocCrash::PrintPoolsUsage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 462 · function

```
void FGenericPlatformMallocCrash::PrintPoolsUsage()
```

AST · строки 462–480

```
464 Ветка препроцессора — #ifdef _DEBUG
465   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "FPoolDesc used\n" ) )
466   Цикл — for( uint32 Index = 0; Index < FGenericPlatformMallocCrash::NUM_POOLS; ++Index )
468     Объявляет — const FMallocCrashPool& CrashPool = FMallocCrashPool::GetPool(Index);
469     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "FPoolDesc(%5u,%4u),\n" ), CrashPool.AllocationSize, CrashPool.MaxUsedIndex )
472   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT( "FPoolDesc tweaked\n" ) )
473   Цикл — for( uint32 Index = 0; Index < FGenericPlatformMallocCrash::NUM_POOLS; ++Index )
475     Объявляет — const FMallocCrashPool& CrashPool = FMallocCrashPool::GetPool(Index);
476     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "FPoolDesc(%5u,%4u),\n" ), CrashPool.AllocationSize, Align(CrashPool.MaxUsedIndex*2+16,16) )
478   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT( "LargeMemoryPoolOffset=%u\n" ), LargeMemoryPoolOffset )
```

<a id="sym-1191096"></a>

## FGenericPlatformMallocCrash::CheckThreadForAllocation

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 483 · function

```
PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS bool FGenericPlatformMallocCrash::CheckThreadForAllocation() const
```

AST · строки 483–503

```
486 Если (CrashedThreadId == FPlatformTLS::GetCurrentThreadId())
488   Возвращает true
490 Иначе
492   Выбор ветви — switch (GMallocCrashNonCrashedThreadsMode)
494     Ветка EMallocCrashNonCrashedThreadsMode::SuspendAllocationsAndSkipFrees
495     Ветка EMallocCrashNonCrashedThreadsMode::SuspendAllRequests
496       Вызывает FPlatformProcess::SleepInfinite()
497       Возвращает false
499     Ветка default
500       Возвращает false
```

<a id="sym-1191097"></a>

## FGenericPlatformMallocCrash::CheckThreadForFree

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 505 · function

```
bool FGenericPlatformMallocCrash::CheckThreadForFree() const
```

AST · строки 505–525

```
508 Если (CrashedThreadId == FPlatformTLS::GetCurrentThreadId())
510   Возвращает true
512 Иначе
514   Выбор ветви — switch (GMallocCrashNonCrashedThreadsMode)
516     Ветка EMallocCrashNonCrashedThreadsMode::SuspendAllRequests
517       Вызывает FPlatformProcess::SleepInfinite()
518       Возвращает false
520     Ветка EMallocCrashNonCrashedThreadsMode::SuspendAllocationsAndSkipFrees
521     Ветка default
522       Возвращает false
```

<a id="sym-1191098"></a>

## FGenericPlatformMallocCrash::IsPtrInLargePool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 528 · function

```
PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS bool FGenericPlatformMallocCrash::IsPtrInLargePool(void * Ptr) const
```

AST · строки 528–532

```
530 Объявляет — const bool bResult = (Ptr >= &LargeMemoryPool[0] && Ptr < &LargeMemoryPool[LARGE_MEMORYPOOL_SIZE]);
531 Возвращает bResult
```

<a id="sym-1191099"></a>

## FGenericPlatformMallocCrash::IsPtrInSmallPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 534 · function

```
bool FGenericPlatformMallocCrash::IsPtrInSmallPool(void * Ptr) const
```

AST · строки 534–538

```
536 Объявляет — const bool bResult = (Ptr >= &SmallMemoryPool[0] && Ptr < &SmallMemoryPool[SmallMemoryPoolSize]);
537 Возвращает bResult
```

<a id="sym-1191100"></a>

## FGenericPlatformMallocCrash::GetAllocationSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 540 · function

```
bool FGenericPlatformMallocCrash::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 540–544

```
542 Записывает в SizeOut значение FGenericPlatformMallocCrash::GetAllocationSize(Original)
543 Возвращает true
```

<a id="sym-1191101"></a>

## FGenericPlatformMallocCrash::CalculateSmallPoolTotalSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 546 · function

```
uint32 FGenericPlatformMallocCrash::CalculateSmallPoolTotalSize() const
```

AST · строки 546–562

```
548 Объявляет — static uint32 TotalSize = 0;
549 Если ( TotalSize == 0 )
551   Цикл — for( uint32 Index = 0; Index < NUM_POOLS; ++Index )
553     Объявляет — const FPoolDesc& PoolDesc = GetPoolDesc(Index);
554     Вызывает check(PoolDesc.NumAllocs%16==0)
555     Вызывает check(PoolDesc.Size%16==0)
556     Обновляет TotalSize операцией += с PoolDesc.NumAllocs*PoolDesc.Size
559   Записывает в TotalSize значение Align(TotalSize,SafePageSize())
561 Возвращает TotalSize
```

<a id="sym-1191102"></a>

## FGenericPlatformMallocCrash::CalculateBookkeepingPoolTotalSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 565 · function

```
uint32 FGenericPlatformMallocCrash::CalculateBookkeepingPoolTotalSize() const
```

AST · строки 565–581

```
567 Объявляет — static uint32 TotalSize = 0;
568 Если (TotalSize == 0)
570   Цикл — for (uint32 Index = 0; Index < NUM_POOLS; ++Index)
572     Объявляет — const FPoolDesc& PoolDesc = GetPoolDesc(Index);
573     Вызывает check(PoolDesc.NumAllocs % 16 == 0)
574     Вызывает check(PoolDesc.Size % 16 == 0)
575     Обновляет TotalSize операцией += с PoolDesc.NumAllocs * sizeof(FPtrInfo)
578   Записывает в TotalSize значение Align(TotalSize, SafePageSize())
580 Возвращает TotalSize
```

<a id="sym-1191103"></a>

## FGenericPlatformMallocCrash::InitializeSmallPools

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 583 · function

```
void FGenericPlatformMallocCrash::InitializeSmallPools()
```

AST · строки 583–591

```
585 Цикл — for( uint32 Index = 0; Index < NUM_POOLS; ++Index )
587   Объявляет — FMallocCrashPool* NewPool = new (&FMallocCrashPool::GetPool(Index)) FMallocCrashPool(GetPoolDesc(Index), *this);
590 Вызывает check(SmallMemoryPoolOffset<=CalculateSmallPoolTotalSize())
```

<a id="sym-1191104"></a>

## FGenericPlatformMallocCrash::ChoosePoolForSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 593 · function

```
FMallocCrashPool * FGenericPlatformMallocCrash::ChoosePoolForSize(uint32 AllocationSize) const
```

AST · строки 593–613

```
595 Цикл — for( uint32 Index = 0; Index < NUM_POOLS; ++Index )
597   Объявляет — FMallocCrashPool* Pool = &FMallocCrashPool::GetPool(Index);
600   Если (Pool->NumUsed >= Pool->MaxNumAllocations)
602     Переходит к следующей итерации — continue;
605   Если (AllocationSize <= Pool->AllocationSize)
607     Возвращает Pool
612 Возвращает nullptr
```

<a id="sym-1191105"></a>

## FGenericPlatformMallocCrash::FindPoolForAlloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 615 · function

```
FMallocCrashPool * FGenericPlatformMallocCrash::FindPoolForAlloc(void * Ptr) const
```

AST · строки 615–620

```
617 Объявляет — TArrayView<const FMallocCrashPool> Pools = FMallocCrashPool::GetPools();
618 Объявляет — int32 IndexBeyond = Algo::UpperBoundBy(Pools, (uint8*)Ptr, [](const FMallocCrashPool& Pool) { return Pool.AllocBase; });
619 Возвращает &FMallocCrashPool::GetPool(IndexBeyond - 1)
```

<a id="sym-1191106"></a>

## FGenericPlatformMallocCrash::FindPoolForAlloc::__anon91d499070102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 618 · function

```
FGenericPlatformMallocCrash::FindPoolForAlloc::__anon91d499070102(const FMallocCrashPool& Pool)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Возвращает Pool.AllocBase
```

<a id="sym-1191107"></a>

## FGenericPlatformMallocCrash::AllocateFromSmallPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 622 · function

```
uint8 * FGenericPlatformMallocCrash::AllocateFromSmallPool(uint32 AllocationSize)
```

AST · строки 622–633

```
624 Если ( SmallMemoryPoolOffset + AllocationSize <= SmallMemoryPoolSize )
626   Объявляет — const uint32 ReturnMemoryPoolOffset = SmallMemoryPoolOffset;
627   Обновляет SmallMemoryPoolOffset операцией += с AllocationSize
628   Возвращает (uint8*)SmallMemoryPool+ReturnMemoryPoolOffset
631 Вызывает check(0)
632 Возвращает nullptr
```

<a id="sym-1191108"></a>

## FGenericPlatformMallocCrash::AllocateFromBookkeeping

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 635 · function

```
uint8 * FGenericPlatformMallocCrash::AllocateFromBookkeeping(uint32 AllocationSize)
```

AST · строки 635–646

```
637 Если (BookkeepingPoolOffset + AllocationSize <= BookkeepingPoolSize)
639   Объявляет — const uint32 ReturnMemoryPoolOffset = BookkeepingPoolOffset;
640   Обновляет BookkeepingPoolOffset операцией += с AllocationSize
641   Возвращает (uint8*)BookkeepingPool + ReturnMemoryPoolOffset
644 Вызывает check(0)
645 Возвращает nullptr
```

<a id="sym-1191109"></a>

## FGenericPlatformMallocCrash::GetAllocationSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 648 · function

```
uint64 FGenericPlatformMallocCrash::GetAllocationSize(void * Original)
```

AST · строки 648–662

```
650 Если (IsPtrInSmallPool(Original))
652   Объявляет — FMallocCrashPool* Pool = FindPoolForAlloc(Original);
653   Возвращает Pool->GetAllocationSize((uint8*)Original)
655 Иначе
655   Если (IsPtrInLargePool(Original))
657     Объявляет — FPtrInfo* Info = (FPtrInfo*)((uint8*)Original - sizeof(FPtrInfo));
658     Возвращает Info->Size
661 Возвращает 0
```

<a id="sym-1191110"></a>

## FGenericPlatformMallocCrash::SafePageSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 664 · function

```
uint32 FGenericPlatformMallocCrash::SafePageSize()
```

AST · строки 664–672

```
666 Объявляет — const uint32 PageSize = (uint32)FPlatformMemory::GetStats().PageSize;
667 Если ( PageSize == 0 )
669   Возвращает 65536u
671 Возвращает PageSize
```

<a id="sym-1191111"></a>

## FGenericStackBasedMallocCrash::FGenericStackBasedMallocCrash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 680 · function

```
FGenericStackBasedMallocCrash::FGenericStackBasedMallocCrash(FMalloc * MainMalloc)
```

AST · строки 680–684

```
682 Записывает в CurrentFreeMemPtr значение (uint8*)FMemory::Malloc(MEMORYPOOL_SIZE)
683 Записывает в FreeMemoryEndPtr значение CurrentFreeMemPtr + MEMORYPOOL_SIZE
```

<a id="sym-1191112"></a>

## FGenericStackBasedMallocCrash::~FGenericStackBasedMallocCrash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 686 · function

```
FGenericStackBasedMallocCrash::~FGenericStackBasedMallocCrash()
```

AST · строки 686–688

```
687 Пустое тело функции.
```

<a id="sym-1191113"></a>

## FGenericStackBasedMallocCrash::Get

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 690 · function

```
FGenericStackBasedMallocCrash & FGenericStackBasedMallocCrash::Get(FMalloc * MainMalloc)
```

Границы Ctags · строки 690–694

```
692 Объявляет — static FGenericStackBasedMallocCrash CrashMalloc(MainMalloc);
693 Возвращает CrashMalloc
```

<a id="sym-1191114"></a>

## FGenericStackBasedMallocCrash::SetAsGMalloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 696 · function

```
void FGenericStackBasedMallocCrash::SetAsGMalloc()
```

AST · строки 696–704

```
698 Если (PLATFORM_USES_FIXED_GMalloc_CLASS && GFixedMallocLocationPtr)
700   Записывает в *GFixedMallocLocationPtr значение this
702 Записывает в UE::Private::GMalloc значение this
703 Записывает в GIsMallocCrashActive значение true
```

<a id="sym-1191115"></a>

## FGenericStackBasedMallocCrash::IsActive

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 706 · function

```
bool FGenericStackBasedMallocCrash::IsActive()
```

AST · строки 706–709

```
708 Возвращает GIsMallocCrashActive
```

<a id="sym-1191116"></a>

## FGenericStackBasedMallocCrash::Malloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 711 · function

```
void * FGenericStackBasedMallocCrash::Malloc(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 711–728

```
713 Записывает в Alignment значение FMath::Max(Size >= 16 ? (uint32)16 : (uint32)8, Alignment)
715 Объявляет — SIZE_T TotalSize = Size + Alignment + sizeof(SIZE_T);
716 Объявляет — void* Ptr = CurrentFreeMemPtr;
717 Вызывает check(Ptr)
718 Объявляет — uint8* NewFreeMemPtr = (uint8*)Ptr + TotalSize;
719 Если (NewFreeMemPtr <= FreeMemoryEndPtr)
721   Объявляет — void* Result = Align((uint8*)Ptr + sizeof(SIZE_T), Alignment);
722   Записывает в *((SIZE_T*)((uint8*)Result - sizeof(SIZE_T))) значение Size
723   Записывает в CurrentFreeMemPtr значение NewFreeMemPtr
724   Возвращает Result
726 Вызывает check(false)
727 Возвращает nullptr
```

<a id="sym-1191117"></a>

## FGenericStackBasedMallocCrash::Realloc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 730 · function

```
void * FGenericStackBasedMallocCrash::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 730–747

```
732 Если (Ptr && NewSize)
734   Объявляет — SIZE_T PtrSize = *((SIZE_T*)((uint8*)Ptr - sizeof(SIZE_T)));
735   Если (PtrSize == NewSize)
737     Возвращает Ptr
739   Объявляет — void* Result = Malloc(NewSize, Alignment);
740   Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, PtrSize))
741   Возвращает Result
743 Иначе
745   Возвращает Malloc(NewSize, Alignment)
```

<a id="sym-1191118"></a>

## FGenericStackBasedMallocCrash::Free

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMallocCrash.cpp, строка 749 · function

```
void FGenericStackBasedMallocCrash::Free(void *)
```

AST · строки 749–751

```
750 Пустое тело функции.
```

<a id="sym-1191119"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::FGenericPlatformManualResetEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 26 · prototype

```
UE::HAL::Private::FGenericPlatformManualResetEvent::FGenericPlatformManualResetEvent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1191120"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::FGenericPlatformManualResetEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 27 · prototype

```
UE::HAL::Private::FGenericPlatformManualResetEvent::FGenericPlatformManualResetEvent(const FGenericPlatformManualResetEvent &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1191121"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::operator =

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 28 · prototype

```
FGenericPlatformManualResetEvent & UE::HAL::Private::FGenericPlatformManualResetEvent::operator =(const FGenericPlatformManualResetEvent &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1191122"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::Reset

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 36 · function

```
void UE::HAL::Private::FGenericPlatformManualResetEvent::Reset()
```

AST · строки 36–40

```
38 Объявляет — std::unique_lock SelfLock(Lock);
39 Записывает в bWait значение true
```

<a id="sym-1191123"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::Poll

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 47 · function

```
bool UE::HAL::Private::FGenericPlatformManualResetEvent::Poll()
```

AST · строки 47–51

```
49 Объявляет — std::unique_lock SelfLock(Lock);
50 Возвращает !bWait
```

<a id="sym-1191124"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::Wait

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 58 · function

```
void UE::HAL::Private::FGenericPlatformManualResetEvent::Wait()
```

AST · строки 58–63

```
60 Объявляет — LowLevelTasks::FOversubscriptionScope _;
61 Объявляет — std::unique_lock SelfLock(Lock);
62 Вызывает Condition.wait(SelfLock, [this] { return !bWait; })
```

<a id="sym-1191125"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::Wait::__anon1399b1e60102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 62 · function

```
UE::HAL::Private::FGenericPlatformManualResetEvent::Wait::__anon1399b1e60102
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Возвращает !bWait
```

<a id="sym-1191126"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::WaitFor

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 73 · function

```
bool UE::HAL::Private::FGenericPlatformManualResetEvent::WaitFor(FMonotonicTimeSpan WaitTime)
```

AST · строки 73–91

```
75 Если (WaitTime.IsInfinity())
77   Вызывает Wait()
78   Возвращает true
81 Если (WaitTime <= FMonotonicTimeSpan::Zero())
83   Объявляет — std::unique_lock SelfLock(Lock);
84   Возвращает !bWait
87 Объявляет — LowLevelTasks::FOversubscriptionScope _;
88 Объявляет — std::unique_lock SelfLock(Lock);
89 Объявляет — const int64 WaitMs = FPlatformMath::CeilToInt64(WaitTime.ToMilliseconds());
90 Возвращает Condition.wait_for(SelfLock, std::chrono::milliseconds(WaitMs), [this] { return !bWait; })
```

<a id="sym-1191127"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::WaitFor::__anon1399b1e60202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 90 · function

```
UE::HAL::Private::FGenericPlatformManualResetEvent::WaitFor::__anon1399b1e60202
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Возвращает !bWait
```

<a id="sym-1191128"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::WaitUntil

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 101 · function

```
bool UE::HAL::Private::FGenericPlatformManualResetEvent::WaitUntil(FMonotonicTimePoint WaitTime)
```

AST · строки 101–104

```
103 Возвращает WaitFor(WaitTime - FMonotonicTimePoint::Now())
```

<a id="sym-1191129"></a>

## UE::HAL::Private::FGenericPlatformManualResetEvent::Notify

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformManualResetEvent.h, строка 112 · function

```
void UE::HAL::Private::FGenericPlatformManualResetEvent::Notify()
```

AST · строки 112–119

```
116 Объявляет — std::unique_lock SelfLock(Lock);
117 Записывает в bWait значение false
118 Вызывает Condition.notify_one()
```

<a id="sym-1191130"></a>

## FGenericPlatformMath::SRandInit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 12 · function

```
void FGenericPlatformMath::SRandInit(int32 Seed)
```

Выполняет присваивание GSRandSeed из Seed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в GSRandSeed значение Seed
```

<a id="sym-1191131"></a>

## FGenericPlatformMath::GetRandSeed

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 17 · function

```
int32 FGenericPlatformMath::GetRandSeed()
```

AST · строки 17–20

```
19 Возвращает GSRandSeed
```

<a id="sym-1191132"></a>

## FGenericPlatformMath::SRand

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 22 · function

```
float FGenericPlatformMath::SRand()
```

AST · строки 22–31

```
24 Записывает в GSRandSeed значение (GSRandSeed * 196314165) + 907633515
25 Объявляет — union { float f; int32 i; } Result;
26 Объявляет — union { float f; int32 i; } Temp;
27 Объявляет — const float SRandTemp = 1.0f;
28 Записывает в Temp.f значение SRandTemp
29 Записывает в Result.i значение (Temp.i & 0xff800000) | (GSRandSeed & 0x007fffff)
30 Возвращает FPlatformMath::Fractional( Result.f )
```

<a id="sym-1191133"></a>

## FGenericPlatformMath::Atan2

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 33 · function

```
float FGenericPlatformMath::Atan2(float Y,float X)
```

AST · строки 33–76

```
40 Объявляет — const float absX = FMath::Abs(X);
41 Объявляет — const float absY = FMath::Abs(Y);
42 Объявляет — const bool yAbsBigger = (absY > absX);
43 Объявляет — float t0 = yAbsBigger ? absY : absX;
44 Объявляет — float t1 = yAbsBigger ? absX : absY;
46 Если (t0 == 0.f)
47   Возвращает 0.f
49 Объявляет — float t3 = t1 / t0;
50 Объявляет — float t4 = t3 * t3;
52 Объявляет — static const float c[7] = { +7.2128853633444123e-03f, -3.5059680836411644e-02f, +8.1675882859940430e-02f, -1.3374657325451267e-01f, +1.9856563505717162e-01f, -3.3324998579202170e-01f, +1.0f };
62 Записывает в t0 значение c[0]
63 Записывает в t0 значение t0 * t4 + c[1]
64 Записывает в t0 значение t0 * t4 + c[2]
65 Записывает в t0 значение t0 * t4 + c[3]
66 Записывает в t0 значение t0 * t4 + c[4]
67 Записывает в t0 значение t0 * t4 + c[5]
68 Записывает в t0 значение t0 * t4 + c[6]
69 Записывает в t3 значение t0 * t3
71 Записывает в t3 значение yAbsBigger ? (0.5f * UE_PI) - t3 : t3
72 Записывает в t3 значение (X < 0.0f) ? UE_PI - t3 : t3
73 Записывает в t3 значение (Y < 0.0f) ? -t3 : t3
75 Возвращает t3
```

<a id="sym-1191134"></a>

## FGenericPlatformMath::Atan2

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 78 · function

```
double FGenericPlatformMath::Atan2(double Y,double X)
```

AST · строки 78–86

```
80 Если (X == 0.0 && Y == 0.0)
82   Возвращает 0.0
85 Возвращает atan2(Y,X)
```

<a id="sym-1191135"></a>

## FGenericPlatformMath::Fmod

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 88 · function

```
float FGenericPlatformMath::Fmod(float X,float Y)
```

AST · строки 88–98

```
90 Объявляет — const float AbsY = FMath::Abs(Y);
91 Если (AbsY <= UE_SMALL_NUMBER)
93   Вызывает FmodReportError(X, Y)
94   Возвращает 0.0
97 Возвращает fmodf(X, Y)
```

<a id="sym-1191136"></a>

## FGenericPlatformMath::Fmod

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 100 · function

```
double FGenericPlatformMath::Fmod(double X,double Y)
```

AST · строки 100–110

```
102 Объявляет — const double AbsY = FMath::Abs(Y);
103 Если (AbsY <= UE_DOUBLE_SMALL_NUMBER)
105   Вызывает FmodReportError(X, Y)
106   Возвращает 0.0
109 Возвращает fmod(X, Y)
```

<a id="sym-1191137"></a>

## FGenericPlatformMath::FmodReportError

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 112 · function

```
void FGenericPlatformMath::FmodReportError(float X,float Y)
```

AST · строки 112–118

```
114 Если (Y == 0)
116   Вызывает ensureMsgf(Y != 0, TEXT("FMath::FMod(X=%f, Y=%f) : Y is zero, this is invalid and would result in NaN!"), X, Y)
```

<a id="sym-1191138"></a>

## FGenericPlatformMath::FmodReportError

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 120 · function

```
void FGenericPlatformMath::FmodReportError(double X,double Y)
```

AST · строки 120–126

```
122 Если (Y == 0)
124   Вызывает ensureMsgf(Y != 0, TEXT("FMath::FMod(X=%f, Y=%f) : Y is zero, this is invalid and would result in NaN!"), X, Y)
```

<a id="sym-1191139"></a>

## FPlatformMathTest::AutoTest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 149 · function

```
void FPlatformMathTest::AutoTest()
```

AST · строки 149–172

```
151 Объявляет — using namespace CompilerHiddenConstants;
153 Вызывает check(MathPlatform::IsNaN(sqrtf(MinusOne)))
154 Вызывает check(!MathPlatform::IsFinite(sqrtf(MinusOne)))
155 Вызывает check(!MathPlatform::IsFinite(-1.0f / Zero))
156 Вызывает check(!MathPlatform::IsFinite(1.0f / Zero))
157 Вызывает check(!MathPlatform::IsNaN(-1.0f / Zero))
158 Вызывает check(!MathPlatform::IsNaN(1.0f / Zero))
159 Вызывает check(!MathPlatform::IsNaN(FloatMax))
160 Вызывает check(MathPlatform::IsFinite(FloatMax))
161 Вызывает check(!MathPlatform::IsNaN(Zero))
162 Вызывает check(MathPlatform::IsFinite(Zero))
163 Вызывает check(!MathPlatform::IsNaN(One))
164 Вызывает check(MathPlatform::IsFinite(One))
165 Вызывает check(!MathPlatform::IsNaN(MinusOneE37))
166 Вызывает check(MathPlatform::IsFinite(MinusOneE37))
167 Вызывает check(MathPlatform::FloorLog2((uint32)Zero) == 0)
168 Вызывает check(MathPlatform::FloorLog2((uint32)One) == 0)
169 Вызывает check(MathPlatform::FloorLog2((uint32)Two) == 1)
170 Вызывает check(MathPlatform::FloorLog2((uint32)Twelve) == 3)
171 Вызывает check(MathPlatform::FloorLog2((uint32)Sixteen) == 4)
```

<a id="sym-1191140"></a>

## FGenericPlatformMath::AutoTest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMath.cpp, строка 175 · function

```
void FGenericPlatformMath::AutoTest()
```

AST · строки 175–219

```
178 Вызывает FPlatformMathTest<FPlatformMath>::AutoTest()
179 Вызывает FPlatformMathTest<FGenericPlatformMath>::AutoTest()
184 Объявляет — const uint32 ShiftValue[] = { 0xCACACAC2U, 0x1U, 0x0U, 0x0U, 0x0U, 0x0U, 0x0U, 0x0U };
185 Объявляет — int256 TestValue(ShiftValue);
186 Объявляет — int256 Shift(TestValue);
187 Обновляет Shift операцией <<= с 88
188 Обновляет Shift операцией >>= с 88
189 Вызывает check(Shift == TestValue)
193 Объявляет — int256 Dividend(3806401LL);
194 Объявляет — int256 Divisor(3233LL);
195 Объявляет — int256 Remainder;
196 Вызывает Dividend.DivideWithRemainder(Divisor, Remainder)
197 Вызывает check(Dividend.ToInt() == 1177LL)
198 Вызывает check(Remainder.ToInt() == 1160LL)
203 Объявляет — int256 Dividend(4294967296LL);
204 Объявляет — int256 Divisor(897LL);
205 Объявляет — int256 Remainder;
206 Вызывает Dividend.DivideWithRemainder(Divisor, Remainder)
207 Вызывает check(Dividend.ToInt() == 4788146LL)
208 Вызывает check(Remainder.ToInt() == 334LL)
213 Объявляет — int256 Value(1);
214 Обновляет Value операцией <<= с 32
215 Вызывает check(Value.ToInt() == 4294967296LL)
216 Обновляет Value операцией >>= с 32
217 Вызывает check(Value.ToInt() == 1LL)
```

<a id="sym-1191141"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 29 · prototype

```
DEFINE_STAT(MCR_Physical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191142"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 30 · prototype

```
DEFINE_STAT(MCR_PhysicalLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191143"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 31 · prototype

```
DEFINE_STAT(MCR_GPU)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191144"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 32 · prototype

```
DEFINE_STAT(MCR_TexturePool)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191145"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 33 · prototype

```
DEFINE_STAT(MCR_StreamingPool)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191146"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 34 · prototype

```
DEFINE_STAT(MCR_UsedStreamingPool)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191147"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_TotalPhysical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191148"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_TotalVirtual)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191149"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_PageSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191150"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_TotalPhysicalGB)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191151"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_AvailablePhysical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191152"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_AvailableVirtual)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191153"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_UsedPhysical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191154"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_PeakUsedPhysical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191155"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_UsedVirtual)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191156"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_PeakUsedVirtual)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191157"></a>

## FGenericStatsUpdater::EnqueueUpdateStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 111 · function

```
bool FGenericStatsUpdater::EnqueueUpdateStats(float)
```

AST · строки 111–118

```
113 Вызывает AsyncTask( ENamedThreads::AnyBackgroundThreadNormalTask, []() { DoUpdateStats(); } )
117 Возвращает true
```

<a id="sym-1191158"></a>

## FGenericStatsUpdater::EnqueueUpdateStats::__anon46bb24b70102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 114 · function

```
FGenericStatsUpdater::EnqueueUpdateStats::__anon46bb24b70102()
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Вызывает DoUpdateStats()
```

<a id="sym-1191159"></a>

## FGenericStatsUpdater::DoUpdateStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 121 · function

```
void FGenericStatsUpdater::DoUpdateStats()
```

AST · строки 121–160

```
123 Объявляет — static UE::FMutex Mutex;
127 Если (Mutex.TryLock())
129   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGenericStatsUpdater_DoUpdateStats)
132   Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
133   Вызывает SET_MEMORY_STAT(STAT_TotalPhysical, MemoryStats.TotalPhysical)
134   Вызывает SET_MEMORY_STAT(STAT_TotalVirtual, MemoryStats.TotalVirtual)
135   Вызывает SET_MEMORY_STAT(STAT_PageSize, MemoryStats.PageSize)
136   Вызывает SET_MEMORY_STAT(STAT_TotalPhysicalGB, MemoryStats.TotalPhysicalGB)
138   Вызывает SET_MEMORY_STAT(STAT_AvailablePhysical, MemoryStats.AvailablePhysical)
139   Вызывает SET_MEMORY_STAT(STAT_AvailableVirtual, MemoryStats.AvailableVirtual)
140   Вызывает SET_MEMORY_STAT(STAT_UsedPhysical, MemoryStats.UsedPhysical)
141   Вызывает SET_MEMORY_STAT(STAT_PeakUsedPhysical, MemoryStats.PeakUsedPhysical)
142   Вызывает SET_MEMORY_STAT(STAT_UsedVirtual, MemoryStats.UsedVirtual)
143   Вызывает SET_MEMORY_STAT(STAT_PeakUsedVirtual, MemoryStats.PeakUsedVirtual)
145   Вызывает TRACE_COUNTER_SET(PlatformMemoryTotalPhysical, MemoryStats.TotalPhysical)
146   Вызывает TRACE_COUNTER_SET(PlatformMemoryTotalVirtual, MemoryStats.TotalVirtual)
147   Вызывает TRACE_COUNTER_SET(PlatformMemoryPageSize, MemoryStats.PageSize)
148   Вызывает TRACE_COUNTER_SET(PlatformMemoryAvailablePhysical, MemoryStats.AvailablePhysical)
149   Вызывает TRACE_COUNTER_SET(PlatformMemoryAvailableVirtual, MemoryStats.AvailableVirtual)
150   Вызывает TRACE_COUNTER_SET(PlatformMemoryUsedPhysical, MemoryStats.UsedPhysical)
151   Вызывает TRACE_COUNTER_SET(PlatformMemoryPeakUsedPhysical, MemoryStats.PeakUsedPhysical)
152   Вызывает TRACE_COUNTER_SET(PlatformMemoryUsedVirtual, MemoryStats.UsedVirtual)
153   Вызывает TRACE_COUNTER_SET(PlatformMemoryPeakUsedVirtual, MemoryStats.PeakUsedVirtual)
156   Вызывает FPlatformMemory::InternalUpdateStats(MemoryStats)
158   Вызывает Mutex.Unlock()
```

<a id="sym-1191160"></a>

## FGenericPlatformMemoryStats::FGenericPlatformMemoryStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 163 · function

```
FGenericPlatformMemoryStats::FGenericPlatformMemoryStats()
```

AST · строки 163–171

```
164 Инициализирует — : FGenericPlatformMemoryConstants( FPlatformMemory::GetConstants() ) , AvailablePhysical( 0 ) , AvailableVirtual( 0 ) , UsedPhysical( 0 ) , PeakUsedPhysical( 0 ) , UsedVirtual( 0 ) , PeakUsedVirtual( 0 )
171 Пустое тело функции.
```

<a id="sym-1191161"></a>

## FGenericPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 173 · function

```
FGenericPlatformMemoryStats::EMemoryPressureStatus FGenericPlatformMemoryStats::GetMemoryPressureStatus() const
```

AST · строки 173–202

```
175 Объявляет — const bool bHasMBThreshold = GenericPlatformMemory::GMemoryPressureCriticalThresholdMB > 0;
176 Объявляет — const bool bHasPercentThreshold = GenericPlatformMemory::GMemoryPressureCriticalThresholdPercent > 0;
178 Если (!bHasMBThreshold && !bHasPercentThreshold)
180   Возвращает EMemoryPressureStatus::Unknown
183 Если (bHasMBThreshold)
185   Объявляет — const float AvailablePhysicalMB = float(AvailablePhysical / 1024ull / 1024ull);
186   Если (AvailablePhysicalMB < GenericPlatformMemory::GMemoryPressureCriticalThresholdMB)
188     Возвращает EMemoryPressureStatus::Critical
192 Если (bHasPercentThreshold && TotalPhysical > 0)
194   Объявляет — const float AvailablePhysicalPercent = float(AvailablePhysical) / float(TotalPhysical) * 100.0f;
195   Если (AvailablePhysicalPercent < GenericPlatformMemory::GMemoryPressureCriticalThresholdPercent)
197     Возвращает EMemoryPressureStatus::Critical
201 Возвращает EMemoryPressureStatus::Nominal
```

<a id="sym-1191162"></a>

## FGenericPlatformMemory::SetupMemoryPools

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 211 · function

```
void FGenericPlatformMemory::SetupMemoryPools()
```

AST · строки 211–231

```
213 Вызывает SET_MEMORY_STAT(MCR_Physical, 0)
214 Вызывает SET_MEMORY_STAT(MCR_PhysicalLLM, 0)
215 Вызывает SET_MEMORY_STAT(MCR_GPU, 0)
216 Вызывает SET_MEMORY_STAT(MCR_TexturePool, 0)
217 Вызывает SET_MEMORY_STAT(MCR_StreamingPool, 0)
218 Вызывает SET_MEMORY_STAT(MCR_UsedStreamingPool, 0)
221 Если (FPlatformMemory::GetBackMemoryPoolSize() > 0)
223   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::BackupOOMMemoryPoolPlatform)
224   Вызывает LLM_SCOPE(ELLMTag::BackupOOMMemoryPool)
226   Записывает в BackupOOMMemoryPool значение FPlatformMemory::BinnedAllocFromOS(FPlatformMemory::GetBackMemoryPoolSize())
228   Вызывает MemoryTrace_Alloc((uint64)BackupOOMMemoryPool, FPlatformMemory::GetBackMemoryPoolSize(), alignof(void*), EMemoryTraceRootHeap::SystemMemory)
229   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, BackupOOMMemoryPool, FPlatformMemory::GetBackMemoryPoolSize()))
```

<a id="sym-1191163"></a>

## FGenericPlatformMemory::Init

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 233 · function

```
void FGenericPlatformMemory::Init()
```

AST · строки 233–245

```
235 Вызывает SetupMemoryPools()
237 Ветка препроцессора — #if STATS
239   Объявляет — const float PollingInterval = 1.0f;
240   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateStatic( &FGenericStatsUpdater::EnqueueUpdateStats ), PollingInterval )
243   Вызывает FGenericStatsUpdater::DoUpdateStats()
```

<a id="sym-1191164"></a>

## FGenericPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 247 · function

```
void FGenericPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

AST · строки 247–305

```
249 Объявляет — auto HandleOOM = [&]() { if (GLog) { GLog->Panic(); } // Update memory stats before we enter the crash handler. OOMAllocationSize = Size; OOMAllocationAlignment = Alignment; bIsOOM = true; const int ErrorMsgSize = 256; TCHAR ErrorMsg[ErrorMsgSize]; FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0); FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats(); if (BackupOOMMemoryPool) { const uint32 BackupPoolSize = FPlatformMemory::GetBackMemoryPoolSize(); FPlatformMemory::BinnedFreeToOS(BackupOOMMemoryPool, BackupPoolSize); UE_LOGF(LogMemory, Warning, "Freeing %d bytes (%.1f MiB) from backup pool to handle out of memory.", BackupPoolSize, double(BackupPoolSize) / (1024 * 1024)); LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, BackupOOMMemoryPool)); MemoryTrace_Free((uint64)BackupOOMMemoryPool, EMemoryTraceRootHeap::SystemMemory); } UE_LOGF(LogMemory, Warning, "MemoryStats:" "\n\tAvailablePhysical %llu (%.2f GiB)" "\n\t AvailableVirtual %llu (%.2f GiB)" "\n\t     UsedPhysical %llu (%.2f GiB)" "\n\t PeakUsedPhysical %llu (%.2f GiB)" "\n\t      UsedVirtual %llu (%.2f GiB)" "\n\t  PeakUsedVirtual %llu (%.2f GiB)", (uint64)PlatformMemoryStats.AvailablePhysical, double(PlatformMemoryStats.AvailablePhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.AvailableVirtual, double(PlatformMemoryStats.AvailableVirtual) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.UsedPhysical, double(PlatformMemoryStats.UsedPhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.PeakUsedPhysical, double(PlatformMemoryStats.PeakUsedPhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.UsedVirtual, double(PlatformMemoryStats.UsedVirtual) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.PeakUsedVirtual, double(PlatformMemoryStats.PeakUsedVirtual) / (1024 * 1024 * 1024) ); if (BackupOOMMemoryPool && GLog) { UE::Private::GMalloc->DumpAllocatorStats(*GLog); } // let any registered handlers go FCoreDelegates::GetOutOfMemoryDelegate().Broadcast(); // ErrorMsg might be unrelated to OoM error in some cases as the code that calls OnOutOfMemory could have called other system functions that modified errno UE_LOGF(LogMemory, Fatal, "Ran out of memory allocating %llu (%.1f MiB) bytes with alignment %u. Last error msg: %ls.", Size, double(Size) / (1024 * 1024), Alignment, ErrorMsg); };
303 Вызывает UE_CALL_ONCE(HandleOOM)
304 Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1191165"></a>

## FGenericPlatformMemory::OnOutOfMemory::__anon46bb24b70202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 250 · function

```
FGenericPlatformMemory::OnOutOfMemory::__anon46bb24b70202()
```

Лямбда AST · строки 250–301

```
249 Захват лямбды — [&]
251 Если (GLog)
253   Вызывает GLog->Panic()
257 Записывает в OOMAllocationSize значение Size
258 Записывает в OOMAllocationAlignment значение Alignment
260 Записывает в bIsOOM значение true
262 Объявляет — const int ErrorMsgSize = 256;
263 Объявляет — TCHAR ErrorMsg[ErrorMsgSize];
264 Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0)
266 Объявляет — FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats();
267 Если (BackupOOMMemoryPool)
269   Объявляет — const uint32 BackupPoolSize = FPlatformMemory::GetBackMemoryPoolSize();
270   Вызывает FPlatformMemory::BinnedFreeToOS(BackupOOMMemoryPool, BackupPoolSize)
271   Вызывает UE_LOGF(LogMemory, Warning, "Freeing %d bytes (%.1f MiB) from backup pool to handle out of memory.", BackupPoolSize, double(BackupPoolSize) / (1024 * 1024))
273   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, BackupOOMMemoryPool))
274   Вызывает MemoryTrace_Free((uint64)BackupOOMMemoryPool, EMemoryTraceRootHeap::SystemMemory)
277 Вызывает UE_LOGF(LogMemory, Warning, "MemoryStats:" "\n\tAvailablePhysical %llu (%.2f GiB)" "\n\t AvailableVirtual %llu (%.2f GiB)" "\n\t     UsedPhysical %llu (%.2f GiB)" "\n\t PeakUsedPhysical %llu (%.2f GiB)" "\n\t      UsedVirtual %llu (%.2f GiB)" "\n\t  PeakUsedVirtual %llu (%.2f GiB)", (uint64)PlatformMemoryStats.AvailablePhysical, double(PlatformMemoryStats.AvailablePhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.AvailableVirtual, double(PlatformMemoryStats.AvailableVirtual) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.UsedPhysical, double(PlatformMemoryStats.UsedPhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.PeakUsedPhysical, double(PlatformMemoryStats.PeakUsedPhysical) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.UsedVirtual, double(PlatformMemoryStats.UsedVirtual) / (1024 * 1024 * 1024), (uint64)PlatformMemoryStats.PeakUsedVirtual, double(PlatformMemoryStats.PeakUsedVirtual) / (1024 * 1024 * 1024) )
291 Если (BackupOOMMemoryPool && GLog)
293   Вызывает UE::Private::GMalloc->DumpAllocatorStats(*GLog)
297 Вызывает FCoreDelegates::GetOutOfMemoryDelegate().Broadcast()
300 Вызывает UE_LOGF(LogMemory, Fatal, "Ran out of memory allocating %llu (%.1f MiB) bytes with alignment %u. Last error msg: %ls.", Size, double(Size) / (1024 * 1024), Alignment, ErrorMsg)
```

<a id="sym-1191166"></a>

## FGenericPlatformMemory::BaseAllocator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 307 · function

```
FMalloc * FGenericPlatformMemory::BaseAllocator()
```

AST · строки 307–318

```
309 Объявляет — static FMalloc* Instance = nullptr;
310 Если (Instance != nullptr)
312   Возвращает Instance
315 Записывает в Instance значение new FMallocAnsi()
317 Возвращает Instance
```

<a id="sym-1191167"></a>

## FGenericPlatformMemory::GetStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 320 · function

```
FPlatformMemoryStats FGenericPlatformMemory::GetStats()
```

AST · строки 320–324

```
322 Вызывает UE_LOGF(LogMemory, Warning, "FGenericPlatformMemory::GetStats not implemented on this platform")
323 Возвращает FPlatformMemoryStats()
```

<a id="sym-1191168"></a>

## FGenericPlatformMemory::GetStatsRaw

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 326 · function

```
FPlatformMemoryStats FGenericPlatformMemory::GetStatsRaw()
```

Возвращает результат FPlatformMemory::GetStats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает FPlatformMemory::GetStats()
```

<a id="sym-1191169"></a>

## FGenericPlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 331 · function

```
uint64 FGenericPlatformMemory::GetMemoryUsedFast()
```

AST · строки 331–334

```
333 Возвращает FPlatformMemory::GetStats().UsedPhysical
```

<a id="sym-1191170"></a>

## FGenericPlatformMemory::GetStatsForMallocProfiler

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 336 · function

```
void FGenericPlatformMemory::GetStatsForMallocProfiler(FGenericMemoryStats & out_Stats)
```

AST · строки 336–353

```
338 Ветка препроцессора — #if STATS
339   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
342   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_TotalPhysical ), Stats.TotalPhysical )
343   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_TotalVirtual ), Stats.TotalVirtual )
344   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_PageSize ), Stats.PageSize )
345   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_TotalPhysicalGB ), (SIZE_T)Stats.TotalPhysicalGB )
346   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_AvailablePhysical ), Stats.AvailablePhysical )
347   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_AvailableVirtual ), Stats.AvailableVirtual )
348   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_UsedPhysical ), Stats.UsedPhysical )
349   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_PeakUsedPhysical ), Stats.PeakUsedPhysical )
350   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_UsedVirtual ), Stats.UsedVirtual )
351   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_PeakUsedVirtual ), Stats.PeakUsedVirtual )
```

<a id="sym-1191171"></a>

## FGenericPlatformMemory::GetConstants

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 355 · function

```
const FPlatformMemoryConstants & FGenericPlatformMemory::GetConstants()
```

Границы Ctags · строки 355–360

```
357 Вызывает UE_LOGF(LogMemory, Warning, "FGenericPlatformMemory::GetConstants not implemented on this platform")
358 Объявляет — static FPlatformMemoryConstants MemoryConstants;
359 Возвращает MemoryConstants
```

<a id="sym-1191172"></a>

## FGenericPlatformMemory::GetPhysicalGBRam

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 362 · function

```
uint32 FGenericPlatformMemory::GetPhysicalGBRam()
```

AST · строки 362–365

```
364 Возвращает FPlatformMemory::GetConstants().TotalPhysicalGB
```

<a id="sym-1191173"></a>

## FGenericPlatformMemory::PageProtect

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 367 · function

```
bool FGenericPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

AST · строки 367–371

```
369 Вызывает UE_LOGF(LogMemory, Verbose, "FGenericPlatformMemory::PageProtect not implemented on this platform")
370 Возвращает false
```

<a id="sym-1191174"></a>

## FGenericPlatformMemory::DumpStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 374 · function

```
void FGenericPlatformMemory::DumpStats(class FOutputDevice & Ar)
```

AST · строки 374–394

```
376 Если (GenericPlatformMemory::GLogPlatformMemoryStats)
378   Объявляет — const float InvMB = 1.0f / 1024.0f / 1024.0f;
379   Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
380   Ветка препроцессора — #if !NO_LOGGING
381     Объявляет — const FName CategoryName(LogMemory.GetCategoryName());
382     Ветка препроцессора — #else
383       Объявляет — const FName CategoryName("LogMemory");
385   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Platform Memory Stats for %s"), ANSI_TO_TCHAR(FPlatformProperties::PlatformName()))
386   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Process Physical Memory: %.2f MB used, %.2f MB peak"), (float)MemoryStats.UsedPhysical*InvMB, (float)MemoryStats.PeakUsedPhysical*InvMB)
387   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Process Virtual Memory: %.2f MB used, %.2f MB peak"), (float)MemoryStats.UsedVirtual*InvMB, (float)MemoryStats.PeakUsedVirtual*InvMB)
389   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Physical Memory: %.2f MB used,  %.2f MB free, %.2f MB total"), (float)(MemoryStats.TotalPhysical - MemoryStats.AvailablePhysical)*InvMB, (float)MemoryStats.AvailablePhysical*InvMB, (float)MemoryStats.TotalPhysical*InvMB)
391   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Virtual Memory: %.2f MB used,  %.2f MB free, %.2f MB total"), (float)(MemoryStats.TotalVirtual - MemoryStats.AvailableVirtual)*InvMB, (float)MemoryStats.AvailableVirtual*InvMB, (float)MemoryStats.TotalVirtual*InvMB)
```

<a id="sym-1191175"></a>

## FGenericPlatformMemory::DumpPlatformAndAllocatorStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 396 · function

```
void FGenericPlatformMemory::DumpPlatformAndAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 396–400

```
398 Вызывает FPlatformMemory::DumpStats( Ar )
399 Вызывает UE::Private::GMalloc->DumpAllocatorStats( Ar )
```

<a id="sym-1191176"></a>

## FGenericPlatformMemory::GetMemorySizeBucket

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 402 · function

```
EPlatformMemorySizeBucket FGenericPlatformMemory::GetMemorySizeBucket()
```

AST · строки 402–496

```
404 Объявляет — static bool bCalculatedBucket = false;
405 Объявляет — static EPlatformMemorySizeBucket Bucket = EPlatformMemorySizeBucket::Default;
408 Если (!bCalculatedBucket)
410   Записывает в bCalculatedBucket значение true
413   Объявляет — int32 LargestMemoryGB=0, LargerMemoryGB=0, DefaultMemoryGB=0, SmallerMemoryGB=0,SmallestMemoryGB=0,TiniestMemoryGB=0;
414   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("LargestMemoryBucket_MinGB"), LargestMemoryGB, GEngineIni)
415   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("LargerMemoryBucket_MinGB"), LargerMemoryGB, GEngineIni)
416   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("DefaultMemoryBucket_MinGB"), DefaultMemoryGB, GEngineIni)
417   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("SmallerMemoryBucket_MinGB"), SmallerMemoryGB, GEngineIni)
418   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("SmallestMemoryBucket_MinGB"), SmallestMemoryGB, GEngineIni)
419   Вызывает GConfig->GetInt(TEXT("PlatformMemoryBuckets"), TEXT("TiniestMemoryBucket_MinGB"), TiniestMemoryGB, GEngineIni)
421   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
427   Ветка препроцессора — #if PLATFORM_ANDROID
429     Объявляет — uint64 MemoryBucketRoundingAddition = 384;
430     Если (const FString* MemoryBucketRoundingAdditionVar = FPlatformMisc::GetConfigRulesVariable(TEXT("MemoryBucketRoundingAddition")))
432       Записывает в MemoryBucketRoundingAddition значение FCString::Atoi64(**MemoryBucketRoundingAdditionVar)
434     Объявляет — uint32 TotalPhysicalGB = (uint32)((Stats.TotalPhysical + MemoryBucketRoundingAddition * 1024 * 1024 - 1) / 1024 / 1024 / 1024);
435     Ветка препроцессора — #else
436       Объявляет — uint32 TotalPhysicalGB = (uint32)((Stats.TotalPhysical + 1024 * 1024 * 1024 - 1) / 1024 / 1024 / 1024);
438   Объявляет — uint32 AddressLimitGB = (uint32)((Stats.AddressLimit + 1024 * 1024 * 1024 - 1) / 1024 / 1024 / 1024);
439   Объявляет — int32 CurMemoryGB = (int32)FMath::Min(TotalPhysicalGB, AddressLimitGB);
442   Если (SmallerMemoryGB > 0)
444     Если (CurMemoryGB >= SmallerMemoryGB)
446       Записывает в Bucket значение EPlatformMemorySizeBucket::Smaller
448     Иначе
448       Если (CurMemoryGB >= SmallestMemoryGB)
450         Записывает в Bucket значение EPlatformMemorySizeBucket::Smallest
452       Иначе
454         Записывает в Bucket значение EPlatformMemorySizeBucket::Tiniest
457   Если (DefaultMemoryGB > 0 && CurMemoryGB >= DefaultMemoryGB)
459     Записывает в Bucket значение EPlatformMemorySizeBucket::Default
461   Если (LargerMemoryGB > 0 && CurMemoryGB >= LargerMemoryGB)
463     Записывает в Bucket значение EPlatformMemorySizeBucket::Larger
465   Если (LargestMemoryGB > 0 && CurMemoryGB >= LargestMemoryGB)
467     Записывает в Bucket значение EPlatformMemorySizeBucket::Largest
470   Объявляет — int32 BucketOverride = -1;
471   Если (FParse::Value(FCommandLine::Get(), TEXT("MemBucket="), BucketOverride))
473     Записывает в Bucket значение (EPlatformMemorySizeBucket)BucketOverride
476   Объявляет — const TCHAR* BucketName = Bucket == EPlatformMemorySizeBucket::Tiniest ? TEXT("Tiniest") : Bucket == EPlatformMemorySizeBucket::Smallest ? TEXT("Smallest") : Bucket == EPlatformMemorySizeBucket::Smaller ? TEXT("Smaller") : Bucket == EPlatformMemorySizeBucket::Default ? TEXT("Default") : Bucket == EPlatformMemorySizeBucket::Larger ? TEXT("Larger") : TEXT("Largest");
483   Если (BucketOverride == -1)
485     Вызывает UE_LOGF(LogHAL, Display, "Platform has ~ %d GB [%lld / %lld / %d], which maps to %ls [LargestMinGB=%d, LargerMinGB=%d, DefaultMinGB=%d, SmallerMinGB=%d, SmallestMinGB=0)", CurMemoryGB, Stats.TotalPhysical, Stats.AddressLimit, Stats.TotalPhysicalGB, BucketName, LargestMemoryGB, LargerMemoryGB, DefaultMemoryGB, SmallerMemoryGB)
488   Иначе
490     Вызывает UE_LOGF(LogHAL, Display, "Platform has ~ %d GB [%lld / %lld / %d], but commandline overrode bucket to %ls", CurMemoryGB, Stats.TotalPhysical, Stats.AddressLimit, Stats.TotalPhysicalGB, BucketName)
495 Возвращает Bucket
```

<a id="sym-1191177"></a>

## FGenericPlatformMemory::MemswapGreaterThan8

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 502 · function

```
void FGenericPlatformMemory::MemswapGreaterThan8(void * RESTRICT Ptr1,void * RESTRICT Ptr2,SIZE_T Size)
```

AST · строки 502–566

```
504 Операция — union PtrUnion { void* PtrVoid; uint8* Ptr8; uint16* Ptr16; uint32* Ptr32; uint64* Ptr64; UPTRINT PtrUint; }
514 Объявляет — PtrUnion Union1 = { Ptr1 };
515 Объявляет — PtrUnion Union2 = { Ptr2 };
517 Вызывает checkf(Union1.PtrVoid && Union2.PtrVoid, TEXT("Pointers must be non-null: %p, %p"), Union1.PtrVoid, Union2.PtrVoid)
521 Вызывает check(Size > 8)
523 Если (Union1.PtrUint & 1)
525   Вызывает Valswap(*Union1.Ptr8++, *Union2.Ptr8++)
526   Обновляет Size операцией -= с 1
528 Если (Union1.PtrUint & 2)
530   Вызывает Valswap(*Union1.Ptr16++, *Union2.Ptr16++)
531   Обновляет Size операцией -= с 2
533 Если (Union1.PtrUint & 4)
535   Вызывает Valswap(*Union1.Ptr32++, *Union2.Ptr32++)
536   Обновляет Size операцией -= с 4
539 Объявляет — uint32 CommonAlignment = FMath::Min(FMath::CountTrailingZeros((uint32)(Union1.PtrUint - Union2.PtrUint)), 3u);
540 Выбор ветви — switch (CommonAlignment)
542   Ветка default
543     Цикл — for (; Size >= 8; Size -= 8)
545       Вызывает Valswap(*Union1.Ptr64++, *Union2.Ptr64++)
548   Ветка 2
549     Цикл — for (; Size >= 4; Size -= 4)
551       Вызывает Valswap(*Union1.Ptr32++, *Union2.Ptr32++)
554   Ветка 1
555     Цикл — for (; Size >= 2; Size -= 2)
557       Вызывает Valswap(*Union1.Ptr16++, *Union2.Ptr16++)
560   Ветка 0
561     Цикл — for (; Size >= 1; Size -= 1)
563       Вызывает Valswap(*Union1.Ptr8++, *Union2.Ptr8++)
```

<a id="sym-1191178"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::FSharedMemoryRegion

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 568 · function

```
FGenericPlatformMemory::FSharedMemoryRegion::FSharedMemoryRegion(const FString & InName,uint32 InAccessMode,void * InAddress,SIZE_T InSize)
```

Границы Ctags · строки 568–574

```
573 Вызывает FCString::Strncpy(Name, *InName, UE_ARRAY_COUNT(Name))
```

<a id="sym-1191179"></a>

## FGenericPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 576 · function

```
FGenericPlatformMemory::FSharedMemoryRegion * FGenericPlatformMemory::MapNamedSharedMemoryRegion(const FString & Name,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

AST · строки 576–580

```
578 Вызывает UE_LOGF(LogHAL, Error, "FGenericPlatformMemory::MapNamedSharedMemoryRegion not implemented on this platform")
579 Возвращает NULL
```

<a id="sym-1191180"></a>

## FGenericPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 582 · function

```
bool FGenericPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

AST · строки 582–586

```
584 Вызывает UE_LOGF(LogHAL, Error, "FGenericPlatformMemory::UnmapNamedSharedMemoryRegion not implemented on this platform")
585 Возвращает false
```

<a id="sym-1191181"></a>

## FGenericPlatformMemory::InternalUpdateStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 589 · function

```
void FGenericPlatformMemory::InternalUpdateStats(const FPlatformMemoryStats & MemoryStats)
```

AST · строки 589–592

```
590 Пустое тело функции.
```

<a id="sym-1191182"></a>

## FGenericPlatformMemory::IsExtraDevelopmentMemoryAvailable

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 594 · function

```
bool FGenericPlatformMemory::IsExtraDevelopmentMemoryAvailable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–597

```
596 Возвращает false
```

<a id="sym-1191183"></a>

## FGenericPlatformMemory::GetExtraDevelopmentMemorySize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 599 · function

```
uint64 FGenericPlatformMemory::GetExtraDevelopmentMemorySize()
```

AST · строки 599–602

```
601 Возвращает 0
```

<a id="sym-1191184"></a>

## FGenericPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 604 · function

```
bool FGenericPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 604–607

```
606 Возвращает false
```

<a id="sym-1191185"></a>

## FGenericPlatformMemoryStats::GetPlatformSpecificStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 609 · function

```
TArray<typename FGenericPlatformMemoryStats::FPlatformSpecificStat> FGenericPlatformMemoryStats::GetPlatformSpecificStats() const
```

AST · строки 609–612

```
611 Возвращает TArray<FPlatformSpecificStat>()
```

<a id="sym-1191186"></a>

## FGenericPlatformMemoryStats::GetAvailablePhysical

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 614 · function

```
uint64 FGenericPlatformMemoryStats::GetAvailablePhysical(bool bExcludeExtraDevMemory) const
```

AST · строки 614–627

```
616 Объявляет — uint64 BytesAvailable = AvailablePhysical;
618 Ветка препроцессора — #if !UE_BUILD_SHIPPING
619   Если (bExcludeExtraDevMemory)
622     Обновляет BytesAvailable операцией -= с FMath::Min(FPlatformMemory::GetExtraDevelopmentMemorySize(), BytesAvailable)
626 Возвращает BytesAvailable
```

<a id="sym-1191187"></a>

## FGenericPlatformMemory::PrettyMemory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMemory.cpp, строка 629 · function

```
FString FGenericPlatformMemory::PrettyMemory(uint64 Memory)
```

AST · строки 629–656

```
631 Объявляет — static const TCHAR* Units[] = { TEXT("B"), TEXT("KB"), TEXT("MB"), TEXT("GB"), TEXT("TB"), TEXT("PB"), TEXT("EB") };
633 Объявляет — uint64 UnitIndex = 0;
634 Объявляет — uint64 Remainder = 0;
636 Цикл с условием — while ((Memory > 1024) && (UnitIndex++ < (UE_ARRAY_COUNT(Units) - 1)))
638   Записывает в Remainder значение Memory & 1023
639   Обновляет Memory операцией >>= с 10llu
643 Объявляет — const uint64 RemainderPerc = (Remainder * 100) >> 10;
645 Если (RemainderPerc)
647   Если (RemainderPerc % 10)
649     Возвращает FString::Printf(TEXT("%llu.%02llu%s"), Memory, RemainderPerc, Units[UnitIndex])
652   Возвращает FString::Printf(TEXT("%llu.%llu%s"), Memory, RemainderPerc / 10, Units[UnitIndex])
655 Возвращает FString::Printf(TEXT("%llu%s"), Memory, Units[UnitIndex])
```

<a id="sym-1191188"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 58 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogGenericPlatformMisc,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191189"></a>

## FNameEventEntry::FNameEventEntry

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 76 · function

```
FNameEventEntry::FNameEventEntry()
```

AST · строки 76–79

```
77 Инициализирует — : FrameCount(0) , MaxFrameCount(0) , Total(0)
79 Пустое тело функции.
```

<a id="sym-1191190"></a>

## FLogNameEventStats::FLogNameEventStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 95 · function

```
FLogNameEventStats::FLogNameEventStats()
```

AST · строки 95–100

```
97 Записывает в MaxOutput значение 100
98 Записывает в SortingType значение EOutputSort::SORTTYPE_Spike
99 Записывает в StartFrame значение 0
```

<a id="sym-1191191"></a>

## FLogNameEventStats::Init

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 102 · function

```
void FLogNameEventStats::Init()
```

AST · строки 102–105

```
104 Вызывает GConfig->GetArray(TEXT("SystemSettings"), TEXT("LogNamedEventFilters"), NamedEventExclusions, GEngineIni)
```

<a id="sym-1191192"></a>

## FLogNameEventStats::Dump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 107 · function

```
void FLogNameEventStats::Dump()
```

AST · строки 107–146

```
109 Объявляет — FScopeLock Lock(&NamedEventsCriticalSection);
111 Объявляет — int32 LogCount = (MaxOutput < 0) ? NamedEventsMap.Num() : MaxOutput;
112 Объявляет — float CurrentFrameCount = (float)GFrameCounter;
114 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "*********Log Named Events *********")
115 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "******* Top %i NamedEvents", LogCount)
117 Если (SortingType == EOutputSort::SORTTYPE_Total)
119   Вызывает NamedEventsMap.ValueSort([&](const FNameEventEntry& A, const FNameEventEntry& B) { return A.Total > B.Total; })
121 Иначе
121   Если (SortingType == EOutputSort::SORTTYPE_Average)
123     Вызывает NamedEventsMap.ValueSort([&](const FNameEventEntry& A, const FNameEventEntry& B) { return (float)A.Total / (CurrentFrameCount - (float)StartFrame) > (float)B.Total / (CurrentFrameCount - (float)StartFrame); })
125   Иначе
127     Вызывает NamedEventsMap.ValueSort([&](const FNameEventEntry& A, const FNameEventEntry& B) { return A.MaxFrameCount > B.MaxFrameCount; })
130 Объявляет — uint64 Total = 0;
131 Объявляет — int32 Index = 0;
133 Перебор — for (const TPair<FName, FNameEventEntry>& Pair : NamedEventsMap)
135   Если (Index <= LogCount)
137     Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "%ls : Max: %lu Total: %lu Avg: %f", *(Pair.Key.ToString()), Pair.Value.MaxFrameCount, Pair.Value.Total, (float)Pair.Value.Total / (CurrentFrameCount - (float)StartFrame))
139   Обновляет Total операцией += с Pair.Value.Total
140   Операция — Index++
142 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "***********************************")
143 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "Total Unique NamedEvents: %i", NamedEventsMap.Num())
144 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "Average NamedEvents per frame: %f", (float)Total / (CurrentFrameCount - (float)StartFrame))
145 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "*********Log Named Events *********")
```

<a id="sym-1191193"></a>

## FLogNameEventStats::Dump::__anon7166d60a0102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 119 · function

```
FLogNameEventStats::Dump::__anon7166d60a0102(const FNameEventEntry& A, const FNameEventEntry& B)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [&]
119 Возвращает A.Total > B.Total
```

<a id="sym-1191194"></a>

## FLogNameEventStats::Dump::__anon7166d60a0202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 123 · function

```
FLogNameEventStats::Dump::__anon7166d60a0202(const FNameEventEntry& A, const FNameEventEntry& B)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [&]
123 Возвращает (float)A.Total / (CurrentFrameCount - (float)StartFrame) > (float)B.Total / (CurrentFrameCount - (float)StartFrame)
```

<a id="sym-1191195"></a>

## FLogNameEventStats::Dump::__anon7166d60a0302

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 127 · function

```
FLogNameEventStats::Dump::__anon7166d60a0302(const FNameEventEntry& A, const FNameEventEntry& B)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [&]
127 Возвращает A.MaxFrameCount > B.MaxFrameCount
```

<a id="sym-1191196"></a>

## FLogNameEventStats::Reset

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 148 · function

```
void FLogNameEventStats::Reset()
```

AST · строки 148–153

```
150 Объявляет — FScopeLock Lock(&NamedEventsCriticalSection);
151 Вызывает NamedEventsMap.Empty()
152 Записывает в StartFrame значение GFrameCounter
```

<a id="sym-1191197"></a>

## FLogNameEventStats::ParseSortType

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 155 · function

```
void FLogNameEventStats::ParseSortType(const FString & Arg)
```

AST · строки 155–173

```
157 Если (Arg.Equals(TEXT("Avg"), ESearchCase::IgnoreCase))
159   Записывает в SortingType значение EOutputSort::SORTTYPE_Average
161 Иначе
161   Если (Arg.Equals(TEXT("Spike"), ESearchCase::IgnoreCase))
163     Записывает в SortingType значение EOutputSort::SORTTYPE_Spike
165   Иначе
165     Если (Arg.Equals(TEXT("Total"), ESearchCase::IgnoreCase))
167       Записывает в SortingType значение EOutputSort::SORTTYPE_Total
169     Иначе
171       Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "LogNamadEvent: Bad Sort argument. Option: Avg, Spike or Total")
```

<a id="sym-1191198"></a>

## FLogNameEventStats::LogEntry

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 175 · function

```
void FLogNameEventStats::LogEntry(const FString & Text)
```

AST · строки 175–190

```
180 Перебор — for (FString& Exclusion : NamedEventExclusions)
182   Если (Text.MatchesWildcard(Exclusion))
184     Завершает вызов без значения
187 Объявляет — FScopeLock Lock(&NamedEventsCriticalSection);
188 Объявляет — FNameEventEntry& StatNameEvent = NamedEventsMap.FindOrAdd(FName(Text));
189 Операция — StatNameEvent.FrameCount++
```

<a id="sym-1191199"></a>

## FLogNameEventStats::BeginFrame

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 192 · function

```
void FLogNameEventStats::BeginFrame()
```

AST · строки 192–206

```
194 Объявляет — uint64 FrameCount = 0;
195 Объявляет — FScopeLock Lock(&NamedEventsCriticalSection);
196 Перебор — for (TPair<FName, FNameEventEntry>& Pair : NamedEventsMap)
198   Объявляет — FNameEventEntry& Data = Pair.Value;
199   Если (Data.FrameCount > Data.MaxFrameCount)
201     Записывает в Data.MaxFrameCount значение Data.FrameCount
203   Обновляет Data.Total операцией += с Data.FrameCount
204   Записывает в Data.FrameCount значение 0
```

<a id="sym-1191200"></a>

## __anon7166d60a0402

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 222 · function

```
__anon7166d60a0402(const TArray<FString>& Args)
```

Лямбда AST · строки 222–255

```
221 Захват лямбды — []
223 Объявляет — bool bDumpNamedEvent = false;
225 Если (Args.Num() >= 1)
227   Если (Args[0].Compare(FString("Reset"), ESearchCase::IgnoreCase) == 0)
229     Записывает в LogNameEventStats.StartFrame значение GFrameCounter
230     Вызывает LogNameEventStats.Reset()
232   Иначе
232     Если (Args[0].Compare(FString("Dump"), ESearchCase::IgnoreCase) == 0)
234       Вызывает LogNameEventStats.Dump()
236     Иначе
236       Если (Args[0].Compare(FString("Sort"), ESearchCase::IgnoreCase) == 0)
238         Если (Args.Num() == 2)
240           Вызывает LogNameEventStats.ParseSortType(Args[1])
243       Иначе
243         Если (Args[0].Compare(FString("MaxOutput"), ESearchCase::IgnoreCase) == 0)
245           Если (Args.Num() == 2)
247             Записывает в LogNameEventStats.MaxOutput значение FCString::Atoi(*Args[1])
250         Иначе
252           Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "LogNamadEvent: Bad argument. Option: Reset, Dump, Sort [Avg,Sort,Total] or MaxOutput [int]")
```

<a id="sym-1191201"></a>

## LexTryParseString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 270 · function

```
bool LexTryParseString(EBuildConfiguration & OutConfiguration,const TCHAR * Configuration)
```

AST · строки 270–307

```
272 Если (FCString::Stricmp(Configuration, TEXT("Debug")) == 0)
274   Записывает в OutConfiguration значение EBuildConfiguration::Debug
275   Возвращает true
277 Иначе
277   Если (FCString::Stricmp(Configuration, TEXT("DebugGame")) == 0)
279     Записывает в OutConfiguration значение EBuildConfiguration::DebugGame
280     Возвращает true
282   Иначе
282     Если (FCString::Stricmp(Configuration, TEXT("Development")) == 0)
284       Записывает в OutConfiguration значение EBuildConfiguration::Development
285       Возвращает true
287     Иначе
287       Если (FCString::Stricmp(Configuration, TEXT("Shipping")) == 0)
289         Записывает в OutConfiguration значение EBuildConfiguration::Shipping
290         Возвращает true
292       Иначе
292         Если (FCString::Stricmp(Configuration, TEXT("Test")) == 0)
294           Записывает в OutConfiguration значение EBuildConfiguration::Test
295           Возвращает true
297         Иначе
297           Если (FCString::Stricmp(Configuration, TEXT("Unknown")) == 0)
299             Записывает в OutConfiguration значение EBuildConfiguration::Unknown
300             Возвращает true
302           Иначе
304             Записывает в OutConfiguration значение EBuildConfiguration::Unknown
305             Возвращает false
```

<a id="sym-1191202"></a>

## LexToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 309 · function

```
const TCHAR * LexToString(EBuildConfiguration Configuration)
```

AST · строки 309–326

```
311 Выбор ветви — switch (Configuration)
313   Ветка EBuildConfiguration::Debug
314     Возвращает TEXT("Debug")
315   Ветка EBuildConfiguration::DebugGame
316     Возвращает TEXT("DebugGame")
317   Ветка EBuildConfiguration::Development
318     Возвращает TEXT("Development")
319   Ветка EBuildConfiguration::Shipping
320     Возвращает TEXT("Shipping")
321   Ветка EBuildConfiguration::Test
322     Возвращает TEXT("Test")
323   Ветка default
324     Возвращает TEXT("Unknown")
```

<a id="sym-1191203"></a>

## EBuildConfigurations::ToText

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 330 · function

```
FText EBuildConfigurations::ToText(EBuildConfiguration Configuration)
```

AST · строки 330–352

```
332 Выбор ветви — switch (Configuration)
334   Ветка EBuildConfiguration::Debug
335     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "DebugName", "Debug")
337   Ветка EBuildConfiguration::DebugGame
338     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "DebugGameName", "DebugGame")
340   Ветка EBuildConfiguration::Development
341     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "DevelopmentName", "Development")
343   Ветка EBuildConfiguration::Shipping
344     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "ShippingName", "Shipping")
346   Ветка EBuildConfiguration::Test
347     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "TestName", "Test")
349   Ветка default
350     Возвращает NSLOCTEXT("UnrealBuildConfigurations", "UnknownName", "Unknown")
```

<a id="sym-1191204"></a>

## LexTryParseString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 359 · function

```
bool LexTryParseString(EBuildTargetType & OutType,const TCHAR * Type)
```

AST · строки 359–396

```
361 Если (FCString::Strcmp(Type, TEXT("Editor")) == 0)
363   Записывает в OutType значение EBuildTargetType::Editor
364   Возвращает true
366 Иначе
366   Если (FCString::Strcmp(Type, TEXT("Game")) == 0)
368     Записывает в OutType значение EBuildTargetType::Game
369     Возвращает true
371   Иначе
371     Если (FCString::Strcmp(Type, TEXT("Server")) == 0)
373       Записывает в OutType значение EBuildTargetType::Server
374       Возвращает true
376     Иначе
376       Если (FCString::Strcmp(Type, TEXT("Client")) == 0)
378         Записывает в OutType значение EBuildTargetType::Client
379         Возвращает true
381       Иначе
381         Если (FCString::Strcmp(Type, TEXT("Program")) == 0)
383           Записывает в OutType значение EBuildTargetType::Program
384           Возвращает true
386         Иначе
386           Если (FCString::Strcmp(Type, TEXT("Unknown")) == 0)
388             Записывает в OutType значение EBuildTargetType::Unknown
389             Возвращает true
391           Иначе
393             Записывает в OutType значение EBuildTargetType::Unknown
394             Возвращает false
```

<a id="sym-1191205"></a>

## LexToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 398 · function

```
const TCHAR * LexToString(EBuildTargetType Type)
```

AST · строки 398–415

```
400 Выбор ветви — switch (Type)
402   Ветка EBuildTargetType::Editor
403     Возвращает TEXT("Editor")
404   Ветка EBuildTargetType::Game
405     Возвращает TEXT("Game")
406   Ветка EBuildTargetType::Server
407     Возвращает TEXT("Server")
408   Ветка EBuildTargetType::Client
409     Возвращает TEXT("Client")
410   Ветка EBuildTargetType::Program
411     Возвращает TEXT("Program")
412   Ветка default
413     Возвращает TEXT("Unknown")
```

<a id="sym-1191206"></a>

## EBuildTargets::FromString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 417 · function

```
EBuildTargetType EBuildTargets::FromString(const FString & Target)
```

AST · строки 417–422

```
419 Объявляет — EBuildTargetType Type;
420 Вызывает LexTryParseString(Type, *Target)
421 Возвращает Type
```

<a id="sym-1191207"></a>

## EBuildTargets::ToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 424 · function

```
const TCHAR * EBuildTargets::ToString(EBuildTargetType Target)
```

Возвращает результат LexToString с аргументами Target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает LexToString(Target)
```

<a id="sym-1191208"></a>

## FSHA256Signature::ToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 429 · function

```
FString FSHA256Signature::ToString() const
```

AST · строки 429–437

```
431 Объявляет — FString LocalHashStr;
432 Цикл — for (int Idx = 0; Idx < 32; Idx++)
434   Обновляет LocalHashStr операцией += с FString::Printf(TEXT("%02x"), Signature[Idx])
436 Возвращает LocalHashStr
```

<a id="sym-1191209"></a>

## LexToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 439 · function

```
const TCHAR * LexToString(ENetworkConnectionStatus EnumVal)
```

AST · строки 439–451

```
441 Выбор ветви — switch (EnumVal)
443   Ветка ENetworkConnectionStatus::Unknown
443     Возвращает TEXT("Unknown")
444   Ветка ENetworkConnectionStatus::Disabled
444     Возвращает TEXT("Disabled")
445   Ветка ENetworkConnectionStatus::Local
445     Возвращает TEXT("Local")
446   Ветка ENetworkConnectionStatus::Connected
446     Возвращает TEXT("Connected")
449 Вызывает checkNoEntry()
450 Возвращает TEXT("Unknown")
```

<a id="sym-1191210"></a>

## FGenericPlatformMisc::GetNetworkConnectionStatus

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 453 · function

```
ENetworkConnectionStatus FGenericPlatformMisc::GetNetworkConnectionStatus()
```

AST · строки 453–456

```
455 Возвращает CurrentNetworkConnectionStatus
```

<a id="sym-1191211"></a>

## FGenericPlatformMisc::SetNetworkConnectionStatus

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 458 · function

```
void FGenericPlatformMisc::SetNetworkConnectionStatus(ENetworkConnectionStatus NewNetworkConnectionStatus)
```

AST · строки 458–470

```
460 Объявляет — const ENetworkConnectionStatus OldNetworkConnectionStatus = CurrentNetworkConnectionStatus;
462 Если (OldNetworkConnectionStatus != NewNetworkConnectionStatus)
464   Записывает в CurrentNetworkConnectionStatus значение NewNetworkConnectionStatus
466   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGenericPlatformMisc_SetNetworkConnectionStatus)
468   Вызывает FCoreDelegates::OnNetworkConnectionStatusChanged.Broadcast(OldNetworkConnectionStatus, NewNetworkConnectionStatus)
```

<a id="sym-1191212"></a>

## LexToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 475 · function

```
const TCHAR * LexToString(ENetworkConnectionType Target)
```

AST · строки 475–503

```
477 Выбор ветви — switch (Target)
479   Ветка ENetworkConnectionType::None
480     Возвращает TEXT("None")
482   Ветка ENetworkConnectionType::AirplaneMode
483     Возвращает TEXT("AirplaneMode")
485   Ветка ENetworkConnectionType::Cell
486     Возвращает TEXT("Cell")
488   Ветка ENetworkConnectionType::WiFi
489     Возвращает TEXT("WiFi")
491   Ветка ENetworkConnectionType::Ethernet
492     Возвращает TEXT("Ethernet")
494   Ветка ENetworkConnectionType::Bluetooth
495     Возвращает TEXT("Bluetooth")
497   Ветка ENetworkConnectionType::WiMAX
498     Возвращает TEXT("WiMAX")
500   Ветка default
501     Возвращает TEXT("Unknown")
```

<a id="sym-1191213"></a>

## FGenericPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 528 · function

```
FString FGenericPlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает FString()
```

<a id="sym-1191214"></a>

## FGenericPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 533 · function

```
void FGenericPlatformMisc::SetEnvironmentVar(const TCHAR * VariableName,const TCHAR * Value)
```

Передаёт управление UE_LOGF с аргументами LogGenericPlatformMisc, Error, "SetEnvironmentVar not implemented for this platform: %ls = %ls", VariableName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 533–536

```
535 Вызывает UE_LOGF(LogGenericPlatformMisc, Error, "SetEnvironmentVar not implemented for this platform: %ls = %ls", VariableName, Value)
```

<a id="sym-1191215"></a>

## FGenericPlatformMisc::GetPathVarDelimiter

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 538 · function

```
const TCHAR * FGenericPlatformMisc::GetPathVarDelimiter()
```

Возвращает результат TEXT с аргументами ";". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает TEXT(";")
```

<a id="sym-1191216"></a>

## FGenericPlatformMisc::GetMacAddress

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 543 · function

```
TArray<uint8> FGenericPlatformMisc::GetMacAddress()
```

AST · строки 543–546

```
545 Возвращает TArray<uint8>()
```

<a id="sym-1191217"></a>

## FGenericPlatformMisc::GetMacAddressString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 548 · function

```
FString FGenericPlatformMisc::GetMacAddressString()
```

AST с фрагментами · строки 548–559

```
550 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<uint8> MacAddr = FPlatformMisc::GetMacAddress();
552 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FString Result;
554 Цикл — for (TArray<uint8>::TConstIterator it(MacAddr);it;++it)
556   Обновляет Result операцией += с FString::Printf(TEXT("%02x"),*it)
558 Возвращает Result
```

<a id="sym-1191218"></a>

## FGenericPlatformMisc::GetHashedMacAddressString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 561 · function

```
FString FGenericPlatformMisc::GetHashedMacAddressString()
```

AST с фрагментами · строки 561–575

```
563 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // ensure empty MAC addresses don't return a hash of zero bytes. FString MacAddr = FPlatformMisc::GetMacAddressString();
566 Если (!MacAddr.IsEmpty())
568   Возвращает FMD5::HashAnsiString(*MacAddr)
570 Иначе
572   Возвращает FString()
574 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1191219"></a>

## FGenericPlatformMisc::GetDeviceId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 577 · function

```
FString FGenericPlatformMisc::GetDeviceId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–581

```
580 Возвращает FString()
```

<a id="sym-1191220"></a>

## FGenericPlatformMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 583 · function

```
FString FGenericPlatformMisc::GetUniqueAdvertisingId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–587

```
586 Возвращает FString()
```

<a id="sym-1191221"></a>

## FGenericPlatformMisc::SubmitErrorReport

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 589 · function

```
void FGenericPlatformMisc::SubmitErrorReport(const TCHAR * InErrorHist,EErrorReportMode::Type InMode)
```

AST · строки 589–607

```
591 Если ((!FPlatformMisc::IsDebuggerPresent() || GAlwaysReportCrash) && !FParse::Param(FCommandLine::Get(), TEXT("CrashForUAT")))
593   Если ( GUseCrashReportClient )
595     Объявляет — int32 FromCommandLine = 0;
596     Вызывает FParse::Value( FCommandLine::Get(), TEXT("AutomatedPerfTesting="), FromCommandLine )
597     Если (FApp::IsUnattended() && FromCommandLine != 0 && FParse::Param(FCommandLine::Get(), TEXT("KillAllPopUpBlockingWindows")))
599       Вызывает UE_LOGF(LogGenericPlatformMisc, Error, "This platform does not implement KillAllPopUpBlockingWindows")
602   Иначе
604     Вызывает UE_LOGF(LogGenericPlatformMisc, Error, "This platform cannot submit a crash report. Report was:\n%ls", InErrorHist)
```

<a id="sym-1191222"></a>

## FGenericPlatformMisc::GetProcessDiagnostics

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 609 · function

```
EProcessDiagnosticFlags FGenericPlatformMisc::GetProcessDiagnostics()
```

AST · строки 609–630

```
611 Объявляет — static EProcessDiagnosticFlags FoundDiagnostics = []() -> EProcessDiagnosticFlags { EProcessDiagnosticFlags Result = EProcessDiagnosticFlags::None; const TCHAR* CommandLine = FCommandLine::Get(); if (FCString::Stristr(CommandLine, TEXT("-ansimalloc"))) { Result |= EProcessDiagnosticFlags::AnsiMalloc; } if (FCString::Stristr(CommandLine, TEXT("-stompmalloc"))) { Result |= EProcessDiagnosticFlags::StompMalloc; } return Result; }();
629 Возвращает FoundDiagnostics
```

<a id="sym-1191223"></a>

## FGenericPlatformMisc::GetProcessDiagnostics::__anon7166d60a0502

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 612 · function

```
EProcessDiagnosticFlags FGenericPlatformMisc::GetProcessDiagnostics::__anon7166d60a0502()
```

Лямбда AST · строки 612–627

```
611 Захват лямбды — []
613 Объявляет — EProcessDiagnosticFlags Result = EProcessDiagnosticFlags::None;
614 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
616 Если (FCString::Stristr(CommandLine, TEXT("-ansimalloc")))
618   Обновляет Result операцией |= с EProcessDiagnosticFlags::AnsiMalloc
621 Если (FCString::Stristr(CommandLine, TEXT("-stompmalloc")))
623   Обновляет Result операцией |= с EProcessDiagnosticFlags::StompMalloc
626 Возвращает Result
```

<a id="sym-1191224"></a>

## xgetbv

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 639 · function

```
uint64 xgetbv(uint32 xcr)
```

AST · строки 639–646

```
641 Ветка препроцессора — #if _MSC_VER >= 1500 // VC++2008 or later
642   Возвращает _xgetbv(xcr)
643   Ветка препроцессора — #else
644     Возвращает 0
```

<a id="sym-1191225"></a>

## xgetbv

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 659 · function

```
uint64 xgetbv(uint32 xcr)
```

AST · строки 659–664

```
661 Объявляет — uint32 lo, hi;
662 Операция — __asm__ __volatile__("xgetbv" : "=a"(lo), "=d"(hi) : "c"(xcr))
663 Возвращает ((uint64)hi << 32) | lo
```

<a id="sym-1191226"></a>

## FGenericPlatformMisc::GetFeatureBits_X86

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 668 · function

```
uint32 FGenericPlatformMisc::GetFeatureBits_X86()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_CPU_X86_FAMILY
```

AST · строки 668–798

```
674 Объявляет — uint32 FeatureBits = CachedX86FeatureBits.load(std::memory_order_relaxed);
675 Если (FeatureBits)
677   Возвращает FeatureBits
680 Объявляет — int CpuInfo[4];
681 Объявляет — uint32 MaxLeaf;
684 Вызывает CpuId(CpuInfo, 0)
685 Записывает в MaxLeaf значение CpuInfo[0]
688 Вызывает CpuId(CpuInfo, 1)
690 Обновляет FeatureBits операцией |= с (CpuInfo[3] & (1u << 26)) ? ECPUFeatureBits_X86::SSE2 : 0
691 Обновляет FeatureBits операцией |= с (CpuInfo[2] & (1u << 9)) ? ECPUFeatureBits_X86::SSSE3 : 0
692 Обновляет FeatureBits операцией |= с (CpuInfo[2] & (1u << 20)) ? ECPUFeatureBits_X86::SSE42 : 0
695 Объявляет — bool bHasFMA = (CpuInfo[2] & (1u << 12)) != 0;
696 Объявляет — bool bHasPopcnt = (CpuInfo[2] & (1u << 23)) != 0;
697 Объявляет — bool bHasOsXsave = (CpuInfo[2] & (1u << 27)) != 0;
698 Объявляет — bool bHasAVX = (CpuInfo[2] & (1u << 28)) != 0;
699 Объявляет — bool bHasF16C = (CpuInfo[2] & (1u << 29)) != 0;
707 Объявляет — uint64 Xcr0 = 0;
708 Если (bHasOsXsave)
710   Записывает в Xcr0 значение xgetbv(0)
714 Объявляет — bool bAVXContextSupport = (Xcr0 & 0x6) == 0x6;
715 Объявляет — bool bAVX512ContextSupport = (Xcr0 & 0xe6) == 0xe6;
718 Если (bAVXContextSupport)
720   Если (bHasAVX)
722     Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::AVX
727   Если (bHasF16C)
729     Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::F16C
732   Если (bHasFMA)
734     Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::FMA
738 Если (MaxLeaf >= 7)
741   Вызывает CpuIdEx(CpuInfo, 7, 0)
751   Если (bAVXContextSupport && bHasAVX && bHasPopcnt)
755     Обновляет FeatureBits операцией |= с (CpuInfo[1] & (1u << 3)) ? ECPUFeatureBits_X86::BMI1 : 0
756     Обновляет FeatureBits операцией |= с (CpuInfo[1] & (1u << 8)) ? ECPUFeatureBits_X86::BMI2 : 0
765     Объявляет — const uint32 Avx2Bits = (1u << 3) /* BMI1 */ | (1u << 5) /* AVX2 */ | (1u << 8) /* BMI2 */;
766     Если ((CpuInfo[1] & Avx2Bits) == Avx2Bits)
768       Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::AVX2
771     Если (bAVX512ContextSupport)
774       Объявляет — const uint32 Avx512Bits = (1u << 31) /* AVX512VL */ | (1u << 30) /* AVX512BW */ | (1u << 17) /* AVX512DQ */ | (1u << 16) /* AVX512F */;
775       Если ((CpuInfo[1] & Avx512Bits) == Avx512Bits)
777         Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::AVX512
784       Если (CpuInfo[2] & (1u << 6))
786         Обновляет FeatureBits операцией |= с ECPUFeatureBits_X86::AVX512_NOCAVEATS
794 Обновляет FeatureBits операцией |= с 1
796 Вызывает CachedX86FeatureBits.store(FeatureBits, std::memory_order_release)
797 Возвращает FeatureBits
```

<a id="sym-1191227"></a>

## FGenericPlatformMisc::GetFeatureBits_X86

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 803 · function

```
uint32 FGenericPlatformMisc::GetFeatureBits_X86()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_CPU_X86_FAMILY → #else
```

AST · строки 803–806

```
805 Возвращает 0
```

<a id="sym-1191228"></a>

## FGenericPlatformMisc::HasAVX2InstructionSupport

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 810 · function

```
bool FGenericPlatformMisc::HasAVX2InstructionSupport()
```

Возвращает результат CheckFeatureBit_X86 с аргументами ECPUFeatureBits_X86::AVX2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает CheckFeatureBit_X86(ECPUFeatureBits_X86::AVX2)
```

<a id="sym-1191229"></a>

## FGenericPlatformMisc::GetCPUVendor

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 815 · function

```
FString FGenericPlatformMisc::GetCPUVendor()
```

Возвращает результат FString с аргументами  "GenericCPUVendor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–819

```
818 Возвращает FString( "GenericCPUVendor" )
```

<a id="sym-1191230"></a>

## FGenericPlatformMisc::GetCPUBrand

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 821 · function

```
FString FGenericPlatformMisc::GetCPUBrand()
```

Возвращает результат FString с аргументами  "GenericCPUBrand" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–825

```
824 Возвращает FString( "GenericCPUBrand" )
```

<a id="sym-1191231"></a>

## FGenericPlatformMisc::GetCPUModelID

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 827 · function

```
uint32 FGenericPlatformMisc::GetCPUModelID()
```

AST · строки 827–831

```
830 Возвращает 0
```

<a id="sym-1191232"></a>

## FGenericPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 833 · function

```
uint32 FGenericPlatformMisc::GetCPUMicrocodeRevision()
```

AST · строки 833–837

```
836 Возвращает 0
```

<a id="sym-1191233"></a>

## FGenericPlatformMisc::GetCPUChipset

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 839 · function

```
FString FGenericPlatformMisc::GetCPUChipset()
```

Возвращает результат FString с аргументами  "Unknown" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает FString( "Unknown" )
```

<a id="sym-1191234"></a>

## FGenericPlatformMisc::GetCPUInfo

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 844 · function

```
uint32 FGenericPlatformMisc::GetCPUInfo()
```

AST · строки 844–848

```
847 Возвращает 0
```

<a id="sym-1191235"></a>

## FGenericPlatformMisc::GetHostArchitecture

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 850 · function

```
FString FGenericPlatformMisc::GetHostArchitecture()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает FString()
```

<a id="sym-1191236"></a>

## FGenericPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 855 · function

```
FString FGenericPlatformMisc::GetPrimaryGPUBrand()
```

Возвращает результат FString с аргументами  "GenericGPUBrand" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–859

```
858 Возвращает FString( "GenericGPUBrand" )
```

<a id="sym-1191237"></a>

## FGenericPlatformMisc::GetDeviceMakeAndModel

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 861 · function

```
FString FGenericPlatformMisc::GetDeviceMakeAndModel()
```

AST · строки 861–876

```
863 Объявляет — const FString CPUVendor = FPlatformMisc::GetCPUVendor().TrimStartAndEnd();
864 Объявляет — const FString CPUBrand = FPlatformMisc::GetCPUBrand().TrimStartAndEnd();
865 Объявляет — const FString CPUChipset = FPlatformMisc::GetCPUChipset().TrimStartAndEnd();
866 Если (!CPUChipset.Equals(TEXT("Unknown")))
868   Если (CPUBrand.Contains(TEXT("|")))
870     Объявляет — FString FixedCPUBrand = CPUBrand.Replace(TEXT("|"), TEXT("_"));
871     Возвращает FString::Printf(TEXT("%s|%s|%s"), *CPUVendor, *FixedCPUBrand, *CPUChipset)
873   Возвращает FString::Printf(TEXT("%s|%s|%s"), *CPUVendor, *CPUBrand, *CPUChipset)
875 Возвращает FString::Printf(TEXT("%s|%s"), *CPUVendor, *CPUBrand)
```

<a id="sym-1191238"></a>

## FGenericPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 878 · function

```
FGPUDriverInfo FGenericPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription)
```

Возвращает результат FGPUDriverInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–881

```
880 Возвращает FGPUDriverInfo()
```

<a id="sym-1191239"></a>

## FGenericPlatformMisc::GetOSVersions

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 883 · function

```
void FGenericPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

AST · строки 883–888

```
886 Записывает в out_OSVersionLabel значение FString( "GenericOSVersionLabel" )
887 Записывает в out_OSSubVersionLabel значение FString( "GenericOSSubVersionLabel" )
```

<a id="sym-1191240"></a>

## FGenericPlatformMisc::GetOSVersion

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 891 · function

```
FString FGenericPlatformMisc::GetOSVersion()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–894

```
893 Возвращает FString()
```

<a id="sym-1191241"></a>

## FGenericPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 896 · function

```
bool FGenericPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

AST · строки 896–902

```
899 Записывает в TotalNumberOfBytes значение 0
900 Записывает в NumberOfFreeBytes значение 0
901 Возвращает false
```

<a id="sym-1191242"></a>

## FGenericPlatformMisc::MemoryBarrier

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 905 · function

```
void FGenericPlatformMisc::MemoryBarrier()
```

AST · строки 905–907

```
906 Пустое тело функции.
```

<a id="sym-1191243"></a>

## FGenericPlatformMisc::RaiseException

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 909 · function

```
void FGenericPlatformMisc::RaiseException(uint32 ExceptionCode)
```

AST · строки 909–915

```
912 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
914 Записывает в *((uint32*)3) значение ExceptionCode
```

<a id="sym-1191244"></a>

## FGenericPlatformMisc::StatNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 918 · function

```
void FGenericPlatformMisc::StatNamedEvent(const CharType * Text)
```

AST · строки 918–930

```
920 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
921   Если (GTrackCsvNamedEvents)
923     Операция — ++GNamedEventMarkers
926 Ветка препроцессора — #if LOG_NAMED_EVENTS
927   Объявляет — FString NamedEvent(Text);
928   Вызывает LogNameEventStats.LogEntry(NamedEvent)
```

<a id="sym-1191245"></a>

## FGenericPlatformMisc::StatNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 932 · prototype

```
void FGenericPlatformMisc::StatNamedEvent(const ANSICHAR * Text)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 971](symbols-1192.md#sym-1191250) · [строка 982](symbols-1192.md#sym-1191251)

<a id="sym-1191246"></a>

## FGenericPlatformMisc::StatNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 933 · prototype

```
void FGenericPlatformMisc::StatNamedEvent(const TCHAR * Text)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 971](symbols-1192.md#sym-1191250) · [строка 982](symbols-1192.md#sym-1191251)

<a id="sym-1191247"></a>

## FGenericPlatformMisc::TickStatNamedEvents

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 935 · function

```
void FGenericPlatformMisc::TickStatNamedEvents()
```

AST · строки 935–947

```
937 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
938   Если (GTrackCsvNamedEvents)
940     Объявляет — int32 NamedEventCount = GNamedEventMarkers.exchange(0);
941     Вызывает CSV_CUSTOM_STAT_GLOBAL(NamedEventMarkers, NamedEventCount, ECsvCustomStatOp::Set)
944 Ветка препроцессора — #if LOG_NAMED_EVENTS
945   Вызывает LogNameEventStats.BeginFrame()
```

<a id="sym-1191248"></a>

## FGenericPlatformMisc::LogNameEventStatsInit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 949 · function

```
void FGenericPlatformMisc::LogNameEventStatsInit()
```

AST · строки 949–954

```
951 Ветка препроцессора — #if LOG_NAMED_EVENTS
952   Вызывает LogNameEventStats.Init()
```

<a id="sym-1191249"></a>

## FGenericPlatformMisc::BeginNamedEventFrame

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 958 · function

```
void FGenericPlatformMisc::BeginNamedEventFrame()
```

AST · строки 958–964

```
960 Вызывает FGenericPlatformMisc::TickStatNamedEvents()
961 Ветка препроцессора — #if FRAMEPRO_ENABLED
962   Вызывает FFrameProProfiler::FrameStart()
```

<a id="sym-1191250"></a>

## FGenericPlatformMisc::BeginNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 966 · function

```
void FGenericPlatformMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 966–975

```
968 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
969   Вызывает FExternalProfilerTrace::StartScopedEvent(Color, Text)
971 Вызывает StatNamedEvent(Text)
972 Ветка препроцессора — #if FRAMEPRO_ENABLED
973   Вызывает FFrameProProfiler::PushEvent(Text)
```

<a id="sym-1191251"></a>

## FGenericPlatformMisc::BeginNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 977 · function

```
void FGenericPlatformMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 977–986

```
979 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
980   Вызывает FExternalProfilerTrace::StartScopedEvent(Color, Text)
982 Вызывает StatNamedEvent(Text)
983 Ветка препроцессора — #if FRAMEPRO_ENABLED
984   Вызывает FFrameProProfiler::PushEvent(Text)
```

<a id="sym-1191252"></a>

## FGenericPlatformMisc::EndNamedEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 988 · function

```
void FGenericPlatformMisc::EndNamedEvent()
```

AST · строки 988–996

```
990 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
991   Вызывает FExternalProfilerTrace::EndScopedEvent()
993 Ветка препроцессора — #if FRAMEPRO_ENABLED
994   Вызывает FFrameProProfiler::PopEvent()
```

<a id="sym-1191253"></a>

## FGenericPlatformMisc::CustomNamedStat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 998 · function

```
void FGenericPlatformMisc::CustomNamedStat(const TCHAR * Text,float Value,const TCHAR * Graph,const TCHAR * Unit)
```

AST · строки 998–1001

```
1000 Вызывает FRAMEPRO_DYNAMIC_CUSTOM_STAT(TCHAR_TO_WCHAR(Text), Value, TCHAR_TO_WCHAR(Graph), TCHAR_TO_WCHAR(Unit), FRAMEPRO_COLOUR(255,255,255) )
```

<a id="sym-1191254"></a>

## FGenericPlatformMisc::CustomNamedStat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1003 · function

```
void FGenericPlatformMisc::CustomNamedStat(const ANSICHAR * Text,float Value,const ANSICHAR * Graph,const ANSICHAR * Unit)
```

AST · строки 1003–1006

```
1005 Вызывает FRAMEPRO_DYNAMIC_CUSTOM_STAT(Text, Value, Graph, Unit, FRAMEPRO_COLOUR(255,255,255))
```

<a id="sym-1191255"></a>

## FGenericPlatformMisc::SetStoredValues

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1010 · function

```
bool FGenericPlatformMisc::SetStoredValues(const FString & InStoreId,const FString & InSectionName,const TMap<FString,FString> & InKeyValues)
```

AST · строки 1010–1021

```
1012 Перебор — for (const TPair<FString, FString>& InKeyValue : InKeyValues)
1014   Если (!FPlatformMisc::SetStoredValue(InStoreId, InSectionName, InKeyValue.Key, InKeyValue.Value))
1016     Возвращает false
1020 Возвращает true
```

<a id="sym-1191256"></a>

## FGenericPlatformMisc::SetStoredValue

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1023 · function

```
bool FGenericPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

AST · строки 1023–1037

```
1025 Вызывает check(!InStoreId.IsEmpty())
1026 Вызывает check(!InSectionName.IsEmpty())
1027 Вызывает check(!InKeyName.IsEmpty())
1030 Объявляет — const FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / InStoreId / FString("KeyValueStore.ini");
1032 Объявляет — FConfigFile ConfigFile;
1033 Вызывает ConfigFile.Read(ConfigPath)
1035 Вызывает ConfigFile.SetString(*InSectionName, *InKeyName, *InValue)
1036 Возвращает ConfigFile.Write(ConfigPath)
```

<a id="sym-1191257"></a>

## FGenericPlatformMisc::GetStoredValue

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1039 · function

```
bool FGenericPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

AST · строки 1039–1052

```
1041 Вызывает check(!InStoreId.IsEmpty())
1042 Вызывает check(!InSectionName.IsEmpty())
1043 Вызывает check(!InKeyName.IsEmpty())
1046 Объявляет — const FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / InStoreId / FString("KeyValueStore.ini");
1048 Объявляет — FConfigFile ConfigFile;
1049 Вызывает ConfigFile.Read(ConfigPath)
1051 Возвращает ConfigFile.GetString(*InSectionName, *InKeyName, OutValue)
```

<a id="sym-1191258"></a>

## FGenericPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1054 · function

```
bool FGenericPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

AST · строки 1054–1072

```
1056 Вызывает check(!InStoreId.IsEmpty())
1057 Вызывает check(!InSectionName.IsEmpty())
1058 Вызывает check(!InKeyName.IsEmpty())
1061 Объявляет — const FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / InStoreId / FString("KeyValueStore.ini");
1063 Объявляет — FConfigFile ConfigFile;
1064 Вызывает ConfigFile.Read(ConfigPath)
1066 Если (ConfigFile.RemoveKeyFromSection(*InSectionName, *InKeyName))
1068   Возвращает ConfigFile.Write(ConfigPath)
1071 Возвращает false
```

<a id="sym-1191259"></a>

## FGenericPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1074 · function

```
bool FGenericPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

AST · строки 1074–1092

```
1076 Вызывает check(!InStoreId.IsEmpty())
1077 Вызывает check(!InSectionName.IsEmpty())
1080 Объявляет — const FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / InStoreId / FString("KeyValueStore.ini");
1082 Объявляет — FConfigFile ConfigFile;
1083 Вызывает ConfigFile.Read(ConfigPath)
1085 Если (ConfigFile.Remove(InSectionName) != 0)
1087   Записывает в ConfigFile.Dirty значение true
1088   Возвращает ConfigFile.Write(ConfigPath)
1091 Возвращает false
```

<a id="sym-1191260"></a>

## FGenericPlatformMisc::LowLevelOutputDebugString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1094 · function

```
void FGenericPlatformMisc::LowLevelOutputDebugString(const TCHAR * Message)
```

Передаёт управление FPlatformMisc::LocalPrint с аргументами  Message . Сам вызов записан как отдельная инструкция.

AST · строки 1094–1097

```
1096 Вызывает FPlatformMisc::LocalPrint( Message )
```

<a id="sym-1191261"></a>

## FGenericPlatformMisc::LowLevelOutputDebugStringf

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1099 · function

```
void FGenericPlatformMisc::LowLevelOutputDebugStringf(const TCHAR * Fmt,...)
```

AST с фрагментами · строки 1099–1104

```
1101 Объявляет — GROWABLE_LOGF( FPlatformMisc::LowLevelOutputDebugString( Buffer ); );
```

<a id="sym-1191262"></a>

## FGenericPlatformMisc::IsLowLevelOutputDebugStringStructured

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1106 · function

```
bool FGenericPlatformMisc::IsLowLevelOutputDebugStringStructured()
```

AST · строки 1106–1114

```
1108 Если (!FCommandLine::IsInitialized())
1110   Возвращает false
1112 Объявляет — static bool bJsonDebugOutput = FParse::Param(FCommandLine::Get(), TEXT("JsonDebugOutput"));
1113 Возвращает bJsonDebugOutput
```

<a id="sym-1191263"></a>

## FGenericPlatformMisc::SetUTF8Output

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1116 · function

```
void FGenericPlatformMisc::SetUTF8Output()
```

AST · строки 1116–1119

```
1117 Пустое тело функции.
```

<a id="sym-1191264"></a>

## FGenericPlatformMisc::LocalPrint

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1121 · function

```
void FGenericPlatformMisc::LocalPrint(const TCHAR * Str)
```

AST · строки 1121–1130

```
1123 Ветка препроцессора — #if PLATFORM_TCHAR_IS_CHAR16
1124   Вызывает printf("%s", TCHAR_TO_UTF8(Str))
1125   Ветка препроцессора — #elif PLATFORM_USE_LS_SPEC_FOR_WIDECHAR
1126     Вызывает printf("%ls", Str)
1127     Ветка препроцессора — #else
1128       Вызывает wprintf(TEXT("%s"), Str)
```

<a id="sym-1191265"></a>

## FGenericPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1132 · function

```
bool FGenericPlatformMisc::HasSeparateChannelForDebugOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1132–1135

```
1134 Возвращает true
```

<a id="sym-1191266"></a>

## FGenericPlatformMisc::RequestExit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1137 · function

```
void FGenericPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST · строки 1137–1153

```
1139 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "FPlatformMisc::RequestExit(%i, %ls)", Force, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
1141 Если ( Force )
1146   Вызывает abort()
1148 Иначе
1151   Вызывает RequestEngineExit(TEXT("GenericPlatform RequestExit"))
```

<a id="sym-1191267"></a>

## FGenericPlatformMisc::RestartApplicationWithCmdLine

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1155 · function

```
bool FGenericPlatformMisc::RestartApplicationWithCmdLine(const char * CmdLine)
```

AST · строки 1155–1159

```
1157 Вызывает UE_LOGF(LogInit, Display, "Restart application (with cmdnline) is not supported or implemented in current platform")
1158 Возвращает false
```

<a id="sym-1191268"></a>

## FGenericPlatformMisc::RestartApplication

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1161 · function

```
bool FGenericPlatformMisc::RestartApplication()
```

AST · строки 1161–1165

```
1163 Вызывает UE_LOGF(LogInit, Display, "Restart application is not supported or implemented in current platform")
1164 Возвращает false
```

<a id="sym-1191269"></a>

## FGenericPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1167 · function

```
void FGenericPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite)
```

AST · строки 1167–1173

```
1170 Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "FPlatformMisc::RequestExitWithStatus(%i, %d) - return code will be ignored by the generic implementation.", Force, ReturnCode)
1172 Возвращает FPlatformMisc::RequestExit(Force, CallSite)
```

<a id="sym-1191270"></a>

## FGenericPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1175 · function

```
const TCHAR * FGenericPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

AST · строки 1175–1182

```
1177 Объявляет — const TCHAR* Message = TEXT("No system errors available on this platform.");
1178 Вызывает check(OutBuffer && BufferCount > 80)
1179 Записывает в Error значение 0
1180 Вызывает FCString::Strncpy(OutBuffer, Message, BufferCount)
1181 Возвращает OutBuffer
```

<a id="sym-1191271"></a>

## FGenericPlatformMisc::CreateGuid

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1184 · function

```
void FGenericPlatformMisc::CreateGuid(FGuid & Guid)
```

AST · строки 1184–1237

```
1186 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGenericPlatformMisc_CreateGuid)
1198 Объявляет — static std::atomic<uint32> IncrementCounter = 0;
1199 Объявляет — static FDateTime InitialDateTime;
1200 Объявляет — static uint64 InitialCycleCounter;
1202 Объявляет — FDateTime EstimatedCurrentDateTime;
1204 Объявляет — uint32 SequentialBits = IncrementCounter.fetch_add(1);
1206 Если (SequentialBits == 0)
1212   Вызывает FPlatformTime::InitTiming()
1215   Записывает в InitialDateTime значение FDateTime::Now()
1216   Записывает в InitialCycleCounter значение FPlatformTime::Cycles64()
1218   Записывает в EstimatedCurrentDateTime значение InitialDateTime
1220 Иначе
1222   Объявляет — FTimespan ElapsedTime = FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - InitialCycleCounter));
1224   Записывает в EstimatedCurrentDateTime значение InitialDateTime + ElapsedTime
1227 Объявляет — uint32 RandBits = FMath::Rand();
1230 Записывает в SequentialBits значение ( SequentialBits << 16 ) | ( SequentialBits >> 16 )
1232 Записывает в Guid значение FGuid(RandBits ^ SequentialBits, EstimatedCurrentDateTime.GetTicks() >> 32, EstimatedCurrentDateTime.GetTicks() & 0xffffffff, FPlatformTime::Cycles())
```

<a id="sym-1191272"></a>

## LexToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1239 · function

```
const TCHAR * LexToString(EAppReturnType::Type Value)
```

AST · строки 1239–1262

```
1241 Выбор ветви — switch (Value)
1243   Ветка EAppReturnType::No
1244     Возвращает TEXT("No")
1245   Ветка EAppReturnType::Yes
1246     Возвращает TEXT("Yes")
1247   Ветка EAppReturnType::YesAll
1248     Возвращает TEXT("YesAll")
1249   Ветка EAppReturnType::NoAll
1250     Возвращает TEXT("NoAll")
1251   Ветка EAppReturnType::Cancel
1252     Возвращает TEXT("Cancel")
1253   Ветка EAppReturnType::Ok
1254     Возвращает TEXT("Ok")
1255   Ветка EAppReturnType::Retry
1256     Возвращает TEXT("Retry")
1257   Ветка EAppReturnType::Continue
1258     Возвращает TEXT("Continue")
1259   Ветка default
1260     Возвращает TEXT("Unknown")
```

<a id="sym-1191273"></a>

## FGenericPlatformMisc::MessageBoxExt

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1264 · function

```
EAppReturnType::Type FGenericPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 1264–1290

```
1267 Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "MessageBox: %ls : %ls", Caption, Text)
1268 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("MessageBox: %s : %s\n"), Caption, Text)
1270 Выбор ветви — switch(MsgType)
1272   Ветка EAppMsgType::Ok
1273     Возвращает EAppReturnType::Ok
1274   Ветка EAppMsgType::YesNo
1275     Возвращает EAppReturnType::No
1276   Ветка EAppMsgType::OkCancel
1277     Возвращает EAppReturnType::Cancel
1278   Ветка EAppMsgType::YesNoCancel
1279     Возвращает EAppReturnType::Cancel
1280   Ветка EAppMsgType::CancelRetryContinue
1281     Возвращает EAppReturnType::Cancel
1282   Ветка EAppMsgType::YesNoYesAllNoAll
1283     Возвращает EAppReturnType::No
1284   Ветка EAppMsgType::YesNoYesAllNoAllCancel
1285     Возвращает EAppReturnType::Yes
1286   Ветка default
1287     Вызывает check(0)
1289 Возвращает EAppReturnType::Cancel
```

<a id="sym-1191274"></a>

## FGenericPlatformMisc::RootDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1292 · function

```
const TCHAR * FGenericPlatformMisc::RootDir()
```

AST · строки 1292–1344

```
1294 Объявляет — FString& Path = TLazySingleton<FStaticData>::Get().RootDir;
1295 Если (Path.Len() == 0)
1297   Объявляет — FString TempPath = FPaths::EngineDir();
1298   Объявляет — int32 chopPos = TempPath.Find(TEXT("/Engine"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1299   Если (chopPos != INDEX_NONE)
1301     Вызывает TempPath.LeftInline(chopPos + 1, EAllowShrinking::No)
1303   Иначе
1305     Записывает в TempPath значение FPlatformProcess::BaseDir()
1308     Если (TempPath.Right(1) == TEXT("/"))
1310       Вызывает TempPath.LeftChopInline(1, EAllowShrinking::No)
1314     Ветка препроцессора — #if IS_MONOLITHIC && !IS_PROGRAM
1315       Объявляет — int32 pos = TempPath.Find(*FString::Printf(TEXT("/%s/Binaries"), FApp::GetProjectName()));
1316       Ветка препроцессора — #else
1317         Объявляет — int32 pos = TempPath.Find(TEXT("/Engine/Binaries"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1319     Если (pos != INDEX_NONE)
1321       Вызывает TempPath.LeftInline(pos + 1, EAllowShrinking::No)
1323     Иначе
1325       Записывает в pos значение TempPath.Find(TEXT("/../Binaries"), ESearchCase::IgnoreCase, ESearchDir::FromEnd)
1326       Если (pos != INDEX_NONE)
1328         Записывает в TempPath значение TempPath.Left(pos + 1) + TEXT("../../")
1330       Иначе
1332         Цикл с условием — while (TempPath.Len() && TempPath.Right(1) != TEXT("/"))
1334           Вызывает TempPath.LeftChopInline(1, EAllowShrinking::No)
1340   Записывает в Path значение FPaths::ConvertRelativePathToFull(TempPath)
1341   Вызывает FPaths::RemoveDuplicateSlashes(Path)
1343 Возвращает *Path
```

<a id="sym-1191275"></a>

## FGenericPlatformMisc::GetAdditionalRootDirectories

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1346 · function

```
TArray<FString> FGenericPlatformMisc::GetAdditionalRootDirectories()
```

AST · строки 1346–1351

```
1348 Объявляет — FRWScopeLock Lock(TLazySingleton<FStaticData>::Get().AdditionalRootDirectoriesLock, SLT_ReadOnly);
1350 Возвращает TLazySingleton<FStaticData>::Get().AdditionalRootDirectories
```

<a id="sym-1191276"></a>

## FGenericPlatformMisc::VersionCheckPlatformName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1354 · function

```
const FString FGenericPlatformMisc::VersionCheckPlatformName()
```

AST · строки 1354–1367

```
1356 Объявляет — FString OverrideVersionCheckPlatformName;
1357 Если (!GConfig->GetString(TEXT("PatchConfig"), TEXT("PlatformOverrideName"), OverrideVersionCheckPlatformName, GEngineIni))
1359   Записывает в OverrideVersionCheckPlatformName значение ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName())
1360   Объявляет — FString PlatformNameSuffix;
1361   Если (FParse::Value(FCommandLine::Get(), TEXT("PlatformSuffix="), PlatformNameSuffix))
1363     Обновляет OverrideVersionCheckPlatformName операцией += с PlatformNameSuffix
1366 Возвращает OverrideVersionCheckPlatformName
```

<a id="sym-1191277"></a>

## FGenericPlatformMisc::AddAdditionalRootDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1369 · function

```
void FGenericPlatformMisc::AddAdditionalRootDirectory(const FString & RootDir)
```

AST · строки 1369–1377

```
1371 Объявляет — FRWScopeLock Lock(TLazySingleton<FStaticData>::Get().AdditionalRootDirectoriesLock, SLT_Write);
1373 Объявляет — TArray<FString>& RootDirectories = TLazySingleton<FStaticData>::Get().AdditionalRootDirectories;
1374 Объявляет — FString NewRootDirectory = RootDir;
1375 Вызывает FPaths::MakePlatformFilename(NewRootDirectory)
1376 Вызывает RootDirectories.Add(NewRootDirectory)
```

<a id="sym-1191278"></a>

## MakeEngineDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1379 · function

```
void MakeEngineDir(FString & OutEngineDir)
```

AST · строки 1379–1415

```
1382 Объявляет — FString DefaultEngineDir = "../../../Engine/";
1383 Ветка препроцессора — #if PLATFORM_DESKTOP
1384   Ветка препроцессора — #if !defined(DISABLE_CWD_CHANGES) || DISABLE_CWD_CHANGES == 0
1385     Вызывает FPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
1388   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1390   Объявляет — const TCHAR* BaseDir = FPlatformProcess::BaseDir();
1393   Объявляет — FString DirToTry = BaseDir / DefaultEngineDir / TEXT("Binaries");
1394   Если (PlatformFile.DirectoryExists(*DirToTry))
1396     Записывает в OutEngineDir значение MoveTemp(DefaultEngineDir)
1397     Завершает вызов без значения
1400   Если (GForeignEngineDir)
1402     Записывает в DirToTry значение FString(GForeignEngineDir) / TEXT("Binaries")
1403     Если (PlatformFile.DirectoryExists(*DirToTry))
1405       Записывает в OutEngineDir значение GForeignEngineDir
1406       Завершает вызов без значения
1411   Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "Failed to determine engine directory: Defaulting to %ls", *OutEngineDir)
1414 Записывает в OutEngineDir значение MoveTemp(DefaultEngineDir)
```

<a id="sym-1191279"></a>

## FGenericPlatformMisc::EngineDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1417 · function

```
const TCHAR * FGenericPlatformMisc::EngineDir()
```

AST · строки 1417–1425

```
1419 Объявляет — FString& EngineDirectory = TLazySingleton<FStaticData>::Get().EngineDirectory;
1420 Если (EngineDirectory.Len() == 0)
1422   Вызывает MakeEngineDir(EngineDirectory)
1424 Возвращает *EngineDirectory
```

<a id="sym-1191280"></a>

## FGenericPlatformMisc::CacheLaunchDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1427 · function

```
void FGenericPlatformMisc::CacheLaunchDir()
```

AST · строки 1427–1438

```
1429 Объявляет — FString& LaunchDir = TLazySingleton<FStaticData>::Get().LaunchDir;
1432 Если (LaunchDir.Len() != 0)
1434   Завершает вызов без значения
1437 Записывает в LaunchDir значение FPlatformProcess::GetCurrentWorkingDirectory() + TEXT("/")
```

<a id="sym-1191281"></a>

## FGenericPlatformMisc::LaunchDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1440 · function

```
const TCHAR * FGenericPlatformMisc::LaunchDir()
```

AST · строки 1440–1443

```
1442 Возвращает *TLazySingleton<FStaticData>::Get().LaunchDir
```

<a id="sym-1191282"></a>

## FGenericPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1446 · function

```
const TCHAR * FGenericPlatformMisc::GetNullRHIShaderFormat()
```

AST · строки 1446–1456

```
1448 Если (FParse::Param(FCommandLine::Get(), TEXT("sm5")))
1450   Возвращает TEXT("PCD3D_SM5")
1452 Иначе
1454   Возвращает TEXT("PCD3D_SM6")
```

<a id="sym-1191283"></a>

## FGenericPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1458 · function

```
IPlatformChunkInstall * FGenericPlatformMisc::GetPlatformChunkInstall()
```

AST · строки 1458–1462

```
1460 Объявляет — static FGenericPlatformChunkInstall Singleton;
1461 Возвращает &Singleton
```

<a id="sym-1191284"></a>

## FGenericPlatformMisc::GetPlatformHostCommunication

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1464 · function

```
IPlatformHostCommunication & FGenericPlatformMisc::GetPlatformHostCommunication()
```

Границы Ctags · строки 1464–1468

```
1466 Объявляет — static FPlatformHostCommunicationAutoInit<FGenericPlatformHostCommunication> Singleton;
1467 Возвращает Singleton
```

<a id="sym-1191285"></a>

## FGenericPlatformMisc::IsPreferredInputDevice

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1470 · function

```
bool FGenericPlatformMisc::IsPreferredInputDevice(const TCHAR * DeviceName)
```

AST с фрагментами · строки 1470–1496

```
1475 Если (!DeviceName)
1477   Возвращает true
1480 Объявляет — bool bIsPreferredAPICheckEnabled = false;
1482 Вызывает GConfig->GetBool(TEXT("/Script/Engine.InputSettings"), TEXT("bEnablePreferredInputAPIPreferences"), OUT bIsPreferredAPICheckEnabled, GInputIni)
1485 Если (!bIsPreferredAPICheckEnabled)
1487   Возвращает true
1490 Объявляет — const FString CurrentPreferredInputAPIs = FGenericPlatformMisc::GetCurrentPreferredInputDevices();
1492 Вызывает UE_CLOGF(CurrentPreferredInputAPIs.IsEmpty(), LogGenericPlatformMisc, Warning, "bEnablePreferredInputAPIPreferences is true, but no default preferred APIs were provided. Please fill out DefaultPreferredInputAPIList in the input settings for this to have any affect")
1495 Возвращает CurrentPreferredInputAPIs.Contains(DeviceName)
```

<a id="sym-1191286"></a>

## FGenericPlatformMisc::SetPreferredInputDevices

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1498 · function

```
void FGenericPlatformMisc::SetPreferredInputDevices(const TCHAR * DeviceNames)
```

AST · строки 1498–1503

```
1500 Вызывает GConfig->SetString(TEXT("GamepadAPIPreference"), TEXT("PreferredAPI"), DeviceNames, GGameUserSettingsIni)
1502 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "Changed preferred gamepad API to '%ls'", DeviceNames)
```

<a id="sym-1191287"></a>

## FGenericPlatformMisc::ResetPreferredInputDevicesToDefault

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1505 · function

```
void FGenericPlatformMisc::ResetPreferredInputDevicesToDefault()
```

AST · строки 1505–1519

```
1508 Вызывает GConfig->RemoveKey(TEXT("GamepadAPIPreference"), TEXT("PreferredAPI"), GGameUserSettingsIni)
1511 Объявляет — FString DefaultPreferredAPIs = TEXT("");
1512 Объявляет — const bool bHasDefaultPreferredList = GConfig->GetString(TEXT("/Script/Engine.InputSettings"), TEXT("DefaultPreferredInputAPIList"), DefaultPreferredAPIs, GInputIni);
1513 Если (bHasDefaultPreferredList && !DefaultPreferredAPIs.IsEmpty())
1515   Вызывает SetPreferredInputDevices(*DefaultPreferredAPIs)
1518 Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "Changed preferred gamepad API to '%ls'", *DefaultPreferredAPIs)
```

<a id="sym-1191288"></a>

## FGenericPlatformMisc::GetCurrentPreferredInputDevices

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1521 · function

```
FString FGenericPlatformMisc::GetCurrentPreferredInputDevices()
```

AST с фрагментами · строки 1521–1547

```
1524 Объявляет — FString CurrentPreferredAPIs = TEXT("");
1526 Ветка препроцессора — #if WITH_EDITOR
1528   Если (GConfig->GetString(TEXT("/Script/UnrealEd.LevelEditorPlaySettings"), TEXT("PreferredInputAPIOverride"), OUT CurrentPreferredAPIs, GEditorPerProjectIni) && !CurrentPreferredAPIs.IsEmpty())
1530     Возвращает CurrentPreferredAPIs
1535 Если (GConfig->GetString(TEXT("GamepadAPIPreference"), TEXT("PreferredAPI"), OUT CurrentPreferredAPIs, GGameUserSettingsIni))
1537   Возвращает CurrentPreferredAPIs
1541 Если (GConfig->GetString(TEXT("/Script/Engine.InputSettings"), TEXT("DefaultPreferredInputAPIList"), OUT CurrentPreferredAPIs, GInputIni))
1543   Возвращает CurrentPreferredAPIs
1546 Возвращает CurrentPreferredAPIs
```

<a id="sym-1191289"></a>

## GenericPlatformMisc_GetProjectFilePathProjectDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1549 · function

```
void GenericPlatformMisc_GetProjectFilePathProjectDir(FString & OutGameDir)
```

AST · строки 1549–1557

```
1552 Объявляет — FString BasePath = FPaths::GetPath(FPaths::GetProjectFilePath());
1553 Вызывает FPaths::NormalizeFilename(BasePath)
1554 Записывает в BasePath значение FFileManagerGeneric::DefaultConvertToRelativePath(*BasePath)
1555 Если (!BasePath.EndsWith("/"))
1555   Обновляет BasePath операцией += с TEXT("/")
1556 Записывает в OutGameDir значение BasePath
```

<a id="sym-1191290"></a>

## FGenericPlatformMisc::ProjectDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1559 · function

```
const TCHAR * FGenericPlatformMisc::ProjectDir()
```

AST · строки 1559–1682

```
1561 Объявляет — FString& ProjectDir = TLazySingleton<FStaticData>::Get().ProjectDir;
1565 Объявляет — bool bIsStaged = FPaths::IsStaged();
1568 Объявляет — static bool bWasIniReady = false;
1569 Объявляет — bool bIsIniReady = GConfig && GConfig->IsReadyForUse();
1570 Если (bWasIniReady != bIsIniReady)
1572   Вызывает ProjectDir.Reset()
1573   Записывает в bWasIniReady значение bIsIniReady
1577 Объявляет — static bool bWasProjectFilePathReady = false;
1578 Если (!bWasProjectFilePathReady && FPaths::IsProjectFilePathSet())
1580   Вызывает ProjectDir.Reset()
1581   Записывает в bWasProjectFilePathReady значение true
1585 Если (ProjectDir.Len() == 0)
1587   Вызывает ProjectDir.Reserve(FPlatformMisc::GetMaxPathLength())
1588   Записывает в ProjectDir значение GOverrideProjectDir
1591 Если (ProjectDir.Len() == 0)
1593   Вызывает ProjectDir.Reserve(FPlatformMisc::GetMaxPathLength())
1594   Если (FPlatformProperties::IsProgram())
1596     Если (bIsStaged)
1599       Записывает в ProjectDir значение FString::Printf(TEXT("../../../%s/"), FApp::GetProjectName())
1601     Иначе
1604       Записывает в ProjectDir значение FString::Printf(TEXT("../../../Engine/Programs/%s/"), FApp::GetProjectName())
1607   Иначе
1609     Если (FPaths::IsProjectFilePathSet())
1611       Вызывает GenericPlatformMisc_GetProjectFilePathProjectDir(ProjectDir)
1613     Иначе
1613       Если ( FApp::HasProjectName() )
1615         Если (FPlatformProperties::IsMonolithicBuild() == false)
1618           Записывает в ProjectDir значение FString::Printf(TEXT("../../../%s/"), FApp::GetProjectName())
1619           Объявляет — FString GameBinariesDir = ProjectDir / TEXT("Binaries/");
1620           Если (FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*GameBinariesDir) == false)
1624             Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to find game directory: %s\n"), *ProjectDir)
1627             Объявляет — FString GameProjectFile = FUProjectDictionary::GetDefault().GetRelativeProjectPathForGame(FApp::GetProjectName(), FPlatformProcess::BaseDir());
1628             Если (GameProjectFile.IsEmpty() == false)
1631               Вызывает FPaths::SetProjectFilePath(GameProjectFile)
1632               Записывает в ProjectDir значение FPaths::GetPath(GameProjectFile)
1636         Иначе
1638           Ветка препроцессора — #if !PLATFORM_PROJECT_DIR_RELATIVE_TO_EXECUTABLE
1639             Записывает в ProjectDir значение FString::Printf(TEXT("../../../%s/"), FApp::GetProjectName())
1640             Ветка препроцессора — #else
1642               Записывает в ProjectDir значение TEXT("../../")
1645               Объявляет — FString LocalBaseDir = FString(FPlatformProcess::BaseDir());
1646               Объявляет — FString LocalRootDir = FPaths::RootDir();
1647               Объявляет — FString BaseToRoot = LocalRootDir;
1648               Вызывает FPaths::MakePathRelativeTo(BaseToRoot, *LocalBaseDir)
1649               Объявляет — FString LocalProjectDir = LocalBaseDir / TEXT("../../");
1650               Вызывает FPaths::CollapseRelativeDirectories(LocalProjectDir)
1651               Вызывает FPaths::MakePathRelativeTo(LocalProjectDir, *(FPaths::RootDir()))
1652               Записывает в LocalProjectDir значение BaseToRoot / LocalProjectDir
1653               Если (LocalProjectDir.EndsWith(TEXT("/")) == false)
1655                 Обновляет LocalProjectDir операцией += с TEXT("/")
1658               Объявляет — FString CheckLocal = FPaths::ConvertRelativePathToFull(LocalProjectDir);
1659               Объявляет — FString CheckGame = FPaths::ConvertRelativePathToFull(ProjectDir);
1660               Если (CheckLocal == CheckGame)
1662                 Записывает в ProjectDir значение LocalProjectDir
1667       Иначе
1670         Записывает в ProjectDir значение FPaths::EngineUserDir()
1671         Вызывает FPaths::NormalizeFilename(ProjectDir)
1672         Записывает в ProjectDir значение FFileManagerGeneric::DefaultConvertToRelativePath(*ProjectDir)
1675   Если (!ProjectDir.EndsWith(TEXT("/")))
1677     Обновляет ProjectDir операцией += с TEXT("/")
1681 Возвращает *ProjectDir
```

<a id="sym-1191291"></a>

## FGenericPlatformMisc::GetEngineAndProjectAbsoluteDirsFromExecutable

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1684 · function

```
bool FGenericPlatformMisc::GetEngineAndProjectAbsoluteDirsFromExecutable(FString & OutProjectDir,FString & OutEngineDir)
```

AST · строки 1684–1731

```
1686 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
1688 Объявляет — FString ExecutableDir = FPaths::GetPath(FPlatformProcess::ExecutablePath());
1689 Вызывает FPaths::NormalizeFilename(ExecutableDir)
1691 Объявляет — FString AbsoluteEngineDir = FPaths::Combine(ExecutableDir, TEXT("../.."));
1692 Вызывает FPaths::CollapseRelativeDirectories(AbsoluteEngineDir)
1693 Объявляет — FString EngineBinariesDir = AbsoluteEngineDir / TEXT("Binaries");
1694 Если (!PlatformFile.DirectoryExists(*EngineBinariesDir))
1696   Возвращает false
1699 Записывает в OutEngineDir значение AbsoluteEngineDir
1703 Объявляет — FString AbsoluteProjectDir = FPaths::Combine(ExecutableDir, TEXT("../../.."), FApp::GetProjectName());
1704 Вызывает FPaths::CollapseRelativeDirectories(AbsoluteProjectDir)
1706 Объявляет — FString ProjectBinariesDir = AbsoluteProjectDir / TEXT("Binaries");
1707 Если (PlatformFile.DirectoryExists(*ProjectBinariesDir))
1709   Записывает в OutProjectDir значение AbsoluteProjectDir
1710   Возвращает true
1715 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to find game directory: %s\n"), *ProjectBinariesDir)
1717 Объявляет — FString RootDir = AbsoluteEngineDir / TEXT("..");
1718 Вызывает FPaths::CollapseRelativeDirectories(RootDir)
1721 Объявляет — FUProjectDictionary Dict(RootDir);
1722 Объявляет — FString GameProjectFile = Dict.GetProjectPathForGame(FApp::GetProjectName());
1723 Если (GameProjectFile.IsEmpty())
1725   Возвращает false
1728 Записывает в OutProjectDir значение FPaths::GetPath(GameProjectFile)
1730 Возвращает true
```

<a id="sym-1191292"></a>

## FGenericPlatformMisc::CloudDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1733 · function

```
FString FGenericPlatformMisc::CloudDir()
```

AST · строки 1733–1736

```
1735 Возвращает FPaths::ProjectSavedDir() + TEXT("Cloud/")
```

<a id="sym-1191293"></a>

## FGenericPlatformMisc::GamePersistentDownloadDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1738 · function

```
const TCHAR * FGenericPlatformMisc::GamePersistentDownloadDir()
```

AST · строки 1738–1747

```
1740 Объявляет — FString& GamePersistentDownloadDir = TLazySingleton<FStaticData>::Get().GamePersistentDownloadDir;
1742 Если (GamePersistentDownloadDir.Len() == 0)
1744   Записывает в GamePersistentDownloadDir значение FPaths::ProjectSavedDir() / TEXT("PersistentDownloadDir")
1746 Возвращает *GamePersistentDownloadDir
```

<a id="sym-1191294"></a>

## FGenericPlatformMisc::GameTemporaryDownloadDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1749 · function

```
const TCHAR * FGenericPlatformMisc::GameTemporaryDownloadDir()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1749–1752

```
1751 Возвращает nullptr
```

<a id="sym-1191295"></a>

## FGenericPlatformMisc::GeneratedConfigDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1754 · function

```
const TCHAR * FGenericPlatformMisc::GeneratedConfigDir()
```

AST · строки 1754–1758

```
1756 Объявляет — static FString Dir = FPaths::ProjectSavedDir() / TEXT("Config/");
1757 Возвращает *Dir
```

<a id="sym-1191296"></a>

## FGenericPlatformMisc::GetUBTPlatform

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1760 · function

```
const TCHAR * FGenericPlatformMisc::GetUBTPlatform()
```

AST · строки 1760–1763

```
1762 Возвращает TEXT(UE_STRINGIZE(UBT_COMPILED_PLATFORM))
```

<a id="sym-1191297"></a>

## FGenericPlatformMisc::GetUBTTarget

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1765 · function

```
const TCHAR * FGenericPlatformMisc::GetUBTTarget()
```

AST · строки 1765–1768

```
1767 Возвращает TEXT(UE_STRINGIZE(UBT_COMPILED_TARGET))
```

<a id="sym-1191298"></a>

## FGenericPlatformMisc::GetUBTArchitecture

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1770 · function

```
const TCHAR * FGenericPlatformMisc::GetUBTArchitecture()
```

AST · строки 1770–1773

```
1772 Возвращает TEXT(UE_STRINGIZE(UBT_COMPILED_ARCHITECTURE))
```

<a id="sym-1191299"></a>

## GetStaticUBTTargetName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1782 · function

```
FUBTTargetNameArrayType & GetStaticUBTTargetName()
```

Границы Ctags с фрагментами · строки 1782–1797

```
1784 Объявляет — static struct FInitializer { FInitializer() { /** The name of the UBT target that the current executable was built from. Defaults to the UE default target for this type to make content only projects work, but will be overridden by the primary game module if it exists */ FCString::Strcpy(UBTTargetName, TEXT("Unreal" UE_STRINGIZE(UBT_COMPILED_TARGET))); } TCHAR UBTTargetName[128]; } Initializer;
1796 Возвращает Initializer.UBTTargetName
```

<a id="sym-1191300"></a>

## GetStaticUBTTargetName::FInitializer::FInitializer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1786 · function

```
GetStaticUBTTargetName::FInitializer::FInitializer()
```

AST с фрагментами · строки 1786–1791

```
1790 Вызывает FCString::Strcpy(UBTTargetName, TEXT("Unreal" UE_STRINGIZE(UBT_COMPILED_TARGET)))
```

<a id="sym-1191301"></a>

## GetStaticUBTTargetName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1801 · function

```
FUBTTargetNameArrayType & GetStaticUBTTargetName()
```

Границы Ctags с фрагментами · строки 1801–1808

```
1805 Объявляет — static FUBTTargetNameArrayType GUBTTargetName = TEXT("Unreal" UE_STRINGIZE(UBT_COMPILED_TARGET));
1807 Возвращает GUBTTargetName
```

<a id="sym-1191302"></a>

## FGenericPlatformMisc::SetUBTTargetName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1812 · function

```
void FGenericPlatformMisc::SetUBTTargetName(const TCHAR * InTargetName)
```

AST · строки 1812–1817

```
1814 Объявляет — FUBTTargetNameArrayType& UBTTargetName = GetStaticUBTTargetName();
1815 Вызывает check(FCString::Strlen(InTargetName) < (UE_ARRAY_COUNT(UBTTargetName) - 1))
1816 Вызывает FCString::Strcpy(UBTTargetName, InTargetName)
```

<a id="sym-1191303"></a>

## FGenericPlatformMisc::GetUBTTargetName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1819 · function

```
const TCHAR * FGenericPlatformMisc::GetUBTTargetName()
```

Возвращает результат GetStaticUBTTargetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает GetStaticUBTTargetName()
```

<a id="sym-1191304"></a>

## FGenericPlatformMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1824 · function

```
const TCHAR * FGenericPlatformMisc::GetDefaultDeviceProfileName()
```

Возвращает результат TEXT с аргументами "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1827

```
1826 Возвращает TEXT("Default")
```

<a id="sym-1191305"></a>

## FGenericPlatformMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1829 · function

```
float FGenericPlatformMisc::GetDeviceTemperatureLevel()
```

AST · строки 1829–1832

```
1831 Возвращает -1.0f
```

<a id="sym-1191306"></a>

## FGenericPlatformMisc::GetDeviceTemperature

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1834 · function

```
float FGenericPlatformMisc::GetDeviceTemperature()
```

AST · строки 1834–1837

```
1836 Возвращает -1.0f
```

<a id="sym-1191307"></a>

## FGenericPlatformMisc::GetDeviceThermalState

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1839 · function

```
EDeviceThermalState FGenericPlatformMisc::GetDeviceThermalState()
```

AST · строки 1839–1842

```
1841 Возвращает EDeviceThermalState::Unsupported
```

<a id="sym-1191308"></a>

## FGenericPlatformMisc::SetOverrideProjectDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1844 · function

```
void FGenericPlatformMisc::SetOverrideProjectDir(const FString & InOverrideDir)
```

Выполняет присваивание GOverrideProjectDir из InOverrideDir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1844–1847

```
1846 Записывает в GOverrideProjectDir значение InOverrideDir
```

<a id="sym-1191309"></a>

## FGenericPlatformMisc::UseRenderThread

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1849 · function

```
bool FGenericPlatformMisc::UseRenderThread()
```

AST · строки 1849–1886

```
1852 Если (FParse::Param(FCommandLine::Get(), TEXT("norenderthread")) || FParse::Param(FCommandLine::Get(), TEXT("onethread")))
1854   Возвращает false
1858 Если (FPlatformMisc::NumberOfCoresIncludingHyperthreads() < 2)
1860   Возвращает false
1864 Если (FPlatformProcess::SupportsMultithreading() == false)
1866   Возвращает false
1870 Если (IsRunningDedicatedServer())
1872   Возвращает false
1876 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1878   Если (FLowLevelMemTracker::Get().ShouldReduceThreads())
1880     Возвращает false
1885 Возвращает true
```

<a id="sym-1191310"></a>

## FGenericPlatformMisc::AllowThreadHeartBeat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1888 · function

```
bool FGenericPlatformMisc::AllowThreadHeartBeat()
```

AST · строки 1888–1892

```
1890 Объявляет — static bool bHeartbeat = !FParse::Param(FCommandLine::Get(), TEXT("noheartbeatthread"));
1891 Возвращает bHeartbeat
```

<a id="sym-1191311"></a>

## FGenericPlatformMisc::NumberOfCores

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1894 · function

```
int32 FGenericPlatformMisc::NumberOfCores()
```

AST · строки 1894–1897

```
1896 Возвращает 1
```

<a id="sym-1191312"></a>

## FGenericPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1899 · function

```
int32 FGenericPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

Возвращает результат FPlatformMisc::NumberOfCores без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1899–1902

```
1901 Возвращает FPlatformMisc::NumberOfCores()
```

<a id="sym-1191313"></a>

## FGenericPlatformMisc::GetExternalAppMaxPathLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1904 · function

```
int32 FGenericPlatformMisc::GetExternalAppMaxPathLength()
```

Возвращает результат FPlatformMisc::GetMaxPathLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1904–1907

```
1906 Возвращает FPlatformMisc::GetMaxPathLength()
```

<a id="sym-1191314"></a>

## FGenericPlatformMisc::GetConfiguredCoreLimits

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1909 · function

```
void FGenericPlatformMisc::GetConfiguredCoreLimits(int32 PlatformNumPhysicalCores,int32 PlatformNumLogicalCores,bool & bOutFullyInitialized,int32 & OutPhysicalCoreLimit,int32 & OutLogicalCoreLimit,bool & bOutSetPhysicalCountToLogicalCount)
```

AST · строки 1909–1959

```
1914 Если (!FCommandLine::IsInitialized())
1916   Записывает в bOutFullyInitialized значение false
1917   Записывает в OutPhysicalCoreLimit значение 0
1918   Записывает в OutLogicalCoreLimit значение 0
1919   Записывает в bOutSetPhysicalCountToLogicalCount значение false
1920   Завершает вызов без значения
1923 Объявляет — int32 PhysicalCoreLimit = 0;
1924 Объявляет — int32 LogicalCoreLimit = 0;
1925 Объявляет — int32 LegacyCoreLimit = 0;
1926 Объявляет — bool bSetPhysicalCountToLogicalCount = false;
1928 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
1929 Вызывает FParse::Value(CommandLine, TEXT("-physicalcorelimit="), PhysicalCoreLimit)
1930 Вызывает FParse::Value(CommandLine, TEXT("-corelimit="), LegacyCoreLimit)
1931 Записывает в bSetPhysicalCountToLogicalCount значение FParse::Param(CommandLine, TEXT("usehyperthreading"))
1932 Если (bSetPhysicalCountToLogicalCount)
1934   Записывает в LogicalCoreLimit значение PhysicalCoreLimit
1936 Иначе
1938   Записывает в LogicalCoreLimit значение PlatformNumPhysicalCores > 0 ? (PhysicalCoreLimit * PlatformNumLogicalCores) / PlatformNumPhysicalCores : PhysicalCoreLimit
1942 Если (LegacyCoreLimit > 0)
1944   Записывает в PhysicalCoreLimit значение PhysicalCoreLimit == 0 ? LegacyCoreLimit : FMath::Min(PhysicalCoreLimit, LegacyCoreLimit)
1945   Записывает в LogicalCoreLimit значение LogicalCoreLimit == 0 ? LegacyCoreLimit : FMath::Min(LogicalCoreLimit, LegacyCoreLimit)
1948 Ветка препроцессора — #if USING_INSTRUMENTATION
1950   Объявляет — constexpr int32 InstrumentationCoreLimit = 32;
1951   Записывает в PhysicalCoreLimit значение PhysicalCoreLimit == 0 ? InstrumentationCoreLimit : FMath::Min(PhysicalCoreLimit, InstrumentationCoreLimit)
1952   Записывает в LogicalCoreLimit значение LogicalCoreLimit == 0 ? InstrumentationCoreLimit : FMath::Min(LogicalCoreLimit, InstrumentationCoreLimit)
1955 Записывает в bOutFullyInitialized значение true
1956 Записывает в OutPhysicalCoreLimit значение PhysicalCoreLimit
1957 Записывает в OutLogicalCoreLimit значение LogicalCoreLimit
1958 Записывает в bOutSetPhysicalCountToLogicalCount значение bSetPhysicalCountToLogicalCount
```

<a id="sym-1191315"></a>

## InternalGetProcessorGroupDesc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1961 · function

```
FProcessorGroupDesc InternalGetProcessorGroupDesc()
```

AST · строки 1961–1967

```
1963 Объявляет — FProcessorGroupDesc Desc;
1964 Записывает в Desc.NumProcessorGroups значение 1
1965 Вызывает memset(Desc.ThreadAffinities, 0xFF, sizeof(Desc.ThreadAffinities))
1966 Возвращает Desc
```

<a id="sym-1191316"></a>

## FGenericPlatformMisc::GetProcessorGroupDesc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1969 · function

```
const FProcessorGroupDesc & FGenericPlatformMisc::GetProcessorGroupDesc()
```

Границы Ctags · строки 1969–1973

```
1971 Объявляет — static FProcessorGroupDesc Desc = InternalGetProcessorGroupDesc();
1972 Возвращает Desc
```

<a id="sym-1191317"></a>

## FGenericPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1975 · function

```
int32 FGenericPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

AST · строки 1975–1985

```
1977 Объявляет — static int32 MaxGameThreads = 4;
1979 Объявляет — int32 MaxThreads = INT32_MAX;
1981 Объявляет — int32 NumberOfCores = FPlatformMisc::NumberOfCores();
1982 Объявляет — int32 MaxWorkerThreadsWanted = (IsRunningGame() || IsRunningDedicatedServer() || IsRunningClientOnly()) ? MaxGameThreads : MaxThreads;
1984 Возвращает FMath::Max(FMath::Min(NumberOfCores - 1, MaxWorkerThreadsWanted), 2)
```

<a id="sym-1191318"></a>

## FGenericPlatformMisc::NumberOfIOWorkerThreadsToSpawn

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1987 · function

```
int32 FGenericPlatformMisc::NumberOfIOWorkerThreadsToSpawn()
```

AST · строки 1987–1990

```
1989 Возвращает 4
```

<a id="sym-1191319"></a>

## FGenericPlatformMisc::GetValidTargetPlatforms

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1992 · function

```
void FGenericPlatformMisc::GetValidTargetPlatforms(class TArray<class FString> & TargetPlatformNames)
```

AST · строки 1992–1996

```
1995 Вызывает TargetPlatformNames.Add(FPlatformProperties::PlatformName())
```

<a id="sym-1191320"></a>

## FGenericPlatformMisc::GetPlatformUserForUserIndex

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 1998 · function

```
FPlatformUserId FGenericPlatformMisc::GetPlatformUserForUserIndex(int32 LocalUserIndex)
```

Возвращает результат FPlatformUserId::CreateFromInternalId с аргументами LocalUserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1998–2002

```
2001 Возвращает FPlatformUserId::CreateFromInternalId(LocalUserIndex)
```

<a id="sym-1191321"></a>

## FGenericPlatformMisc::GetUserIndexForPlatformUser

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2004 · function

```
int32 FGenericPlatformMisc::GetUserIndexForPlatformUser(FPlatformUserId PlatformUser)
```

Возвращает результат PlatformUser.GetInternalId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2004–2007

```
2006 Возвращает PlatformUser.GetInternalId()
```

<a id="sym-1191322"></a>

## FGenericPlatformMisc::GetSystemFontBytes

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2009 · function

```
TArray<uint8> FGenericPlatformMisc::GetSystemFontBytes()
```

AST · строки 2009–2012

```
2011 Возвращает TArray<uint8>()
```

<a id="sym-1191323"></a>

## FGenericPlatformMisc::GetDefaultPathSeparator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2014 · function

```
const TCHAR * FGenericPlatformMisc::GetDefaultPathSeparator()
```

Возвращает результат TEXT с аргументами  "/" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2014–2017

```
2016 Возвращает TEXT( "/" )
```

<a id="sym-1191324"></a>

## FGenericPlatformMisc::GetSHA256Signature

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2019 · function

```
bool FGenericPlatformMisc::GetSHA256Signature(const void * Data,uint32 ByteSize,FSHA256Signature & OutSignature)
```

AST · строки 2019–2024

```
2021 Вызывает checkf(false, TEXT("No SHA256 Platform implementation"))
2022 Вызывает FMemory::Memzero(OutSignature.Signature)
2023 Возвращает false
```

<a id="sym-1191325"></a>

## FGenericPlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2026 · function

```
FString FGenericPlatformMisc::GetDefaultLanguage()
```

Возвращает результат FPlatformMisc::GetDefaultLocale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2026–2029

```
2028 Возвращает FPlatformMisc::GetDefaultLocale()
```

<a id="sym-1191326"></a>

## FGenericPlatformMisc::GetDefaultLocale

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2031 · function

```
FString FGenericPlatformMisc::GetDefaultLocale()
```

AST · строки 2031–2039

```
2033 Ветка препроцессора — #if UE_ENABLE_ICU
2034   Объявляет — icu::Locale ICUDefaultLocale = icu::Locale::getDefault();
2035   Возвращает FString(ICUDefaultLocale.getName())
2036   Ветка препроцессора — #else
2037     Возвращает TEXT("en")
```

<a id="sym-1191327"></a>

## FGenericPlatformMisc::GetTimeZoneId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2041 · function

```
FString FGenericPlatformMisc::GetTimeZoneId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2041–2045

```
2044 Возвращает FString()
```

<a id="sym-1191328"></a>

## FGenericPlatformMisc::IsEnsureAllowed

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2058 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FGenericPlatformMisc::IsEnsureAllowed()
```

AST · строки 2058–2068

```
2061 Если (!GenericPlatformMisc::GEnsureSettingsEverUpdated)
2063   Вызывает FPlatformMisc::UpdateHotfixableEnsureSettings()
2067 Возвращает FMath::FRand() < GenericPlatformMisc::GEnsureChance
```

<a id="sym-1191329"></a>

## FGenericPlatformMisc::UpdateHotfixableEnsureSettings

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2070 · function

```
void FGenericPlatformMisc::UpdateHotfixableEnsureSettings()
```

AST · строки 2070–2094

```
2073 Объявляет — float HandleEnsurePercentInConfig = 100.0f;
2074 Если (GConfig && GConfig->GetFloat(TEXT("Core.System"), TEXT("HandleEnsurePercent"), HandleEnsurePercentInConfig, GEngineIni))
2076   Записывает в GenericPlatformMisc::GEnsureChance значение HandleEnsurePercentInConfig / 100.0f
2078 Иначе
2080   Объявляет — float HandleEnsurePercentOnCmdLine = 100.0f;
2081   Если (FCommandLine::IsInitialized() && FParse::Value(FCommandLine::Get(), TEXT("handleensurepercent="), HandleEnsurePercentOnCmdLine))
2083     Записывает в GenericPlatformMisc::GEnsureChance значение HandleEnsurePercentOnCmdLine / 100.0f
2088 Если (GenericPlatformMisc::GEnsureChance >= 1.00f)
2090   Записывает в GenericPlatformMisc::GEnsureChance значение 1.01f
2093 Записывает в GenericPlatformMisc::GEnsureSettingsEverUpdated значение true
```

<a id="sym-1191330"></a>

## FGenericPlatformMisc::TickHotfixables

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2097 · function

```
void FGenericPlatformMisc::TickHotfixables()
```

Передаёт управление UpdateHotfixableEnsureSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2097–2100

```
2099 Вызывает UpdateHotfixableEnsureSettings()
```

<a id="sym-1191331"></a>

## FGenericPlatformMisc::GetFileManagerName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2102 · function

```
FText FGenericPlatformMisc::GetFileManagerName()
```

Возвращает результат NSLOCTEXT с аргументами "GenericPlatform", "FileManagerName", "File Manager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2102–2105

```
2104 Возвращает NSLOCTEXT("GenericPlatform", "FileManagerName", "File Manager")
```

<a id="sym-1191332"></a>

## FGenericPlatformMisc::IsDeviceGamingHandheld

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2107 · function

```
bool FGenericPlatformMisc::IsDeviceGamingHandheld()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2107–2110

```
2109 Возвращает false
```

<a id="sym-1191333"></a>

## FGenericPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2112 · function

```
bool FGenericPlatformMisc::IsRunningOnBattery()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2112–2115

```
2114 Возвращает false
```

<a id="sym-1191334"></a>

## FGenericPlatformMisc::GetDeviceOrientation

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2117 · function

```
EDeviceScreenOrientation FGenericPlatformMisc::GetDeviceOrientation()
```

AST · строки 2117–2120

```
2119 Возвращает EDeviceScreenOrientation::Unknown
```

<a id="sym-1191335"></a>

## FGenericPlatformMisc::GetAllowedDeviceOrientation

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2122 · function

```
EDeviceScreenOrientation FGenericPlatformMisc::GetAllowedDeviceOrientation()
```

AST · строки 2122–2125

```
2124 Возвращает AllowedDeviceOrientation
```

<a id="sym-1191336"></a>

## FGenericPlatformMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2127 · function

```
void FGenericPlatformMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

Выполняет присваивание AllowedDeviceOrientation из NewAllowedDeviceOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2127–2130

```
2129 Записывает в AllowedDeviceOrientation значение NewAllowedDeviceOrientation
```

<a id="sym-1191337"></a>

## FGenericPlatformMisc::GetDeviceVolume

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2132 · function

```
int32 FGenericPlatformMisc::GetDeviceVolume()
```

AST · строки 2132–2135

```
2134 Возвращает -1
```

<a id="sym-1191338"></a>

## FGenericPlatformMisc::GetMachineId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2137 · function

```
FGuid FGenericPlatformMisc::GetMachineId()
```

AST · строки 2137–2157

```
2139 Объявляет — static FGuid MachineId;
2140 Объявляет — FString MachineIdString;
2143 Если ( !MachineId.IsValid() && (!FPlatformMisc::GetStoredValue( TEXT( "Epic Games" ), TEXT( "Unreal Engine/Identifiers" ), TEXT( "MachineId" ), MachineIdString ) || !FGuid::Parse( MachineIdString, MachineId )) )
2146   Записывает в MachineId значение FGuid::NewGuid()
2147   Записывает в MachineIdString значение MachineId.ToString( EGuidFormats::Digits )
2149   Если ( !FPlatformMisc::SetStoredValue( TEXT( "Epic Games" ), TEXT( "Unreal Engine/Identifiers" ), TEXT( "MachineId" ), MachineIdString ) )
2152     Записывает в MachineId значение FGuid()
2156 Возвращает MachineId
```

<a id="sym-1191339"></a>

## FGenericPlatformMisc::GetDeviceTag

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2159 · function

```
FString FGenericPlatformMisc::GetDeviceTag()
```

AST · строки 2159–2165

```
2161 Объявляет — FString DeviceTag;
2162 Вызывает FParse::Value( FCommandLine::Get(), TEXT("DeviceTag="), DeviceTag )
2164 Возвращает DeviceTag
```

<a id="sym-1191340"></a>

## FGenericPlatformMisc::GetLoginId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2167 · function

```
FString FGenericPlatformMisc::GetLoginId()
```

AST с фрагментами · строки 2167–2178

```
2169 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGuid Id = FPlatformMisc::GetMachineId();
2171 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // force an empty string if we cannot determine an ID. if (Id == FGuid())
2175 Возвращает FString()
2177 Возвращает Id.ToString(EGuidFormats::Digits).ToLower()
```

<a id="sym-1191341"></a>

## FGenericPlatformMisc::GetEpicAccountId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2181 · function

```
FString FGenericPlatformMisc::GetEpicAccountId()
```

AST · строки 2181–2186

```
2183 Объявляет — FString AccountId;
2184 Вызывает FPlatformMisc::GetStoredValue( TEXT( "Epic Games" ), TEXT( "Unreal Engine/Identifiers" ), TEXT( "AccountId" ), AccountId )
2185 Возвращает AccountId
```

<a id="sym-1191342"></a>

## FGenericPlatformMisc::GetConvertibleLaptopMode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2188 · function

```
EConvertibleLaptopMode FGenericPlatformMisc::GetConvertibleLaptopMode()
```

AST · строки 2188–2191

```
2190 Возвращает EConvertibleLaptopMode::NotSupported
```

<a id="sym-1191343"></a>

## FGenericPlatformMisc::GetEngineMode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2193 · function

```
const TCHAR * FGenericPlatformMisc::GetEngineMode()
```

AST · строки 2193–2200

```
2195 Возвращает IsRunningCommandlet() ? TEXT( "Commandlet" ) : GIsEditor ? TEXT( "Editor" ) : IsRunningDedicatedServer() ? TEXT( "Server" ) : TEXT( "Game" )
```

<a id="sym-1191344"></a>

## FGenericPlatformMisc::GetPreferredLanguages

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2202 · function

```
TArray<FString> FGenericPlatformMisc::GetPreferredLanguages()
```

AST · строки 2202–2209

```
2205 Объявляет — FInternationalization& Internationalization = FInternationalization::Get();
2207 Объявляет — TArray<FString> PrioritizedCultureNames = Internationalization.GetPrioritizedCultureNames(Internationalization.GetCurrentCulture()->GetName());
2208 Возвращает PrioritizedCultureNames
```

<a id="sym-1191345"></a>

## FGenericPlatformMisc::GetLocalCurrencyCode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2211 · function

```
FString FGenericPlatformMisc::GetLocalCurrencyCode()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2211–2215

```
2214 Возвращает FString()
```

<a id="sym-1191346"></a>

## FGenericPlatformMisc::GetLocalCurrencySymbol

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2217 · function

```
FString FGenericPlatformMisc::GetLocalCurrencySymbol()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2217–2221

```
2220 Возвращает FString()
```

<a id="sym-1191347"></a>

## FGenericPlatformMisc::PlatformPreInit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2223 · function

```
void FGenericPlatformMisc::PlatformPreInit()
```

Передаёт управление FGenericCrashContext::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2223–2226

```
2225 Вызывает FGenericCrashContext::Initialize()
```

<a id="sym-1191348"></a>

## FGenericPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2228 · function

```
FString FGenericPlatformMisc::GetOperatingSystemId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2228–2232

```
2231 Возвращает FString()
```

<a id="sym-1191349"></a>

## FGenericPlatformMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2234 · function

```
void FGenericPlatformMisc::RegisterForRemoteNotifications()
```

AST · строки 2234–2237

```
2235 Пустое тело функции.
```

<a id="sym-1191350"></a>

## FGenericPlatformMisc::IsRegisteredForRemoteNotifications

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2239 · function

```
bool FGenericPlatformMisc::IsRegisteredForRemoteNotifications()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2239–2243

```
2242 Возвращает false
```

<a id="sym-1191351"></a>

## FGenericPlatformMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2245 · function

```
void FGenericPlatformMisc::UnregisterForRemoteNotifications()
```

AST · строки 2245–2248

```
2246 Пустое тело функции.
```

<a id="sym-1191352"></a>

## FGenericPlatformMisc::RegisterAudioFocusChangedEventListener

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2250 · function

```
FDelegateHandle FGenericPlatformMisc::RegisterAudioFocusChangedEventListener(const FOnAudioFocusChangedDelegate Callback)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2250–2254

```
2253 Возвращает FDelegateHandle()
```

<a id="sym-1191353"></a>

## FGenericPlatformMisc::UnregisterAudioFocusChangedEventListener

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2256 · function

```
void FGenericPlatformMisc::UnregisterAudioFocusChangedEventListener(const FDelegateHandle DelegateHandle)
```

AST · строки 2256–2259

```
2257 Пустое тело функции.
```

<a id="sym-1191354"></a>

## FGenericPlatformMisc::GetPendingActivationProtocol

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2261 · function

```
FString FGenericPlatformMisc::GetPendingActivationProtocol()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2261–2265

```
2264 Возвращает FString()
```

<a id="sym-1191355"></a>

## FGenericPlatformMisc::RequestDeviceCheckToken

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2267 · function

```
bool FGenericPlatformMisc::RequestDeviceCheckToken(TFunction<void (const TArray<uint8> &)> QuerySucceededFunc,TFunction<void (const FString &,const FString &)> QueryFailedFunc)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2267–2271

```
2270 Возвращает false
```

<a id="sym-1191356"></a>

## FGenericPlatformMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2273 · function

```
FString FGenericPlatformMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

AST · строки 2273–2284

```
2275 Объявляет — FString Path = RootDir() / RelativePath;
2276 Объявляет — FString Result;
2277 Если (FFileHelper::LoadFileToString(Result, &FPlatformFileManager::Get().GetPlatformPhysical(), *Path))
2279   Возвращает Result
2282 Вызывает Result.Empty()
2283 Возвращает Result
```

<a id="sym-1191357"></a>

## FGenericPlatformMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2286 · function

```
bool FGenericPlatformMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

AST · строки 2286–2296

```
2288 Если (!FPathViews::IsRelativePath(RelativePath))
2290   Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "FileExistsInPlatformPackage: expected a relative path, but received %ls", *RelativePath)
2291   Возвращает false
2294 Объявляет — FString Path = RootDir() / RelativePath;
2295 Возвращает IPlatformFile::GetPlatformPhysical().FileExists(*Path)
```

<a id="sym-1191358"></a>

## FGenericPlatformMisc::TearDown

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2298 · function

```
void FGenericPlatformMisc::TearDown()
```

AST · строки 2298–2301

```
2300 Вызывает TLazySingleton<FStaticData>::TearDown()
```

<a id="sym-1191359"></a>

## FGenericPlatformMisc::ParseChunkIdPakchunkIndexMapping

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2303 · function

```
void FGenericPlatformMisc::ParseChunkIdPakchunkIndexMapping(TArray<FString> ChunkIndexMappingData,TMap<int32,int32> & OutMapping)
```

AST · строки 2303–2326

```
2305 Вызывает OutMapping.Empty()
2307 Объявляет — const TCHAR* PropertyOldChunkIndex = TEXT("Old=");
2308 Объявляет — const TCHAR* PropertyNewChunkIndex = TEXT("New=");
2309 Перебор — for (FString& Entry : ChunkIndexMappingData)
2312   Вызывает Entry.TrimStartAndEndInline()
2313   Вызывает Entry.ReplaceInline(TEXT("("), TEXT(""))
2314   Вызывает Entry.ReplaceInline(TEXT(")"), TEXT(""))
2316   Объявляет — int32 ChunkId = -1;
2317   Объявляет — int32 PakchunkIndex = -1;
2318   Вызывает FParse::Value(*Entry, PropertyOldChunkIndex, ChunkId)
2319   Вызывает FParse::Value(*Entry, PropertyNewChunkIndex, PakchunkIndex)
2321   Если (ChunkId != -1 && PakchunkIndex != -1 && ChunkId != PakchunkIndex && !OutMapping.Contains(ChunkId))
2323     Вызывает OutMapping.Add(ChunkId, PakchunkIndex)
```

<a id="sym-1191360"></a>

## FGenericPlatformMisc::GetPakFilenamePrefix

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2328 · function

```
FStringView FGenericPlatformMisc::GetPakFilenamePrefix()
```

Возвращает результат TEXTVIEW с аргументами "pakchunk". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2328–2331

```
2330 Возвращает TEXTVIEW("pakchunk")
```

<a id="sym-1191361"></a>

## FGenericPlatformMisc::GetPakchunkIndexFromPakFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2333 · function

```
int32 FGenericPlatformMisc::GetPakchunkIndexFromPakFile(FStringView InFilename)
```

AST · строки 2333–2375

```
2335 Объявляет — FStringView ChunkIdentifier(GetPakFilenamePrefix());
2336 Объявляет — const FString NamedChunkIdentifier(FString(GetPakFilenamePrefix()) + NAMED_PAK_CHUNK_DELIMITER_CHAR);
2337 Объявляет — FStringView BaseFilename = FPathViews::GetBaseFilename(InFilename);
2338 Объявляет — int32 ChunkNumber = INDEX_NONE;
2340 Если (FCoreDelegates::PakChunkIdOverrideDelegate.IsBound() && BaseFilename.StartsWith(*NamedChunkIdentifier))
2342   Объявляет — const int32 StartOfChunkName = NamedChunkIdentifier.Len();
2343   Объявляет — int32 CharCount = 0;
2344   Цикл с условием — while ((CharCount + StartOfChunkName) < BaseFilename.Len() && BaseFilename[StartOfChunkName + CharCount] != NAMED_PAK_CHUNK_DELIMITER_CHAR)
2346     Операция — CharCount++
2349   Объявляет — FString ChunkName = FString(BaseFilename.Mid(StartOfChunkName, CharCount));
2350   Объявляет — int32 ChunkId = FCoreDelegates::PakChunkIdOverrideDelegate.Execute(ChunkName);
2351   Если (ChunkId != INDEX_NONE)
2353     Возвращает ChunkId
2356 Иначе
2356   Если (BaseFilename.StartsWith(ChunkIdentifier))
2358     Объявляет — const int32 StartOfNumber = ChunkIdentifier.Len();
2359     Объявляет — int32 DigitCount = 0;
2361     Цикл с условием — while ((DigitCount + StartOfNumber) < BaseFilename.Len() && FChar::IsDigit(BaseFilename[StartOfNumber + DigitCount]))
2363       Операция — DigitCount++
2366     Если (DigitCount > 0 && (StartOfNumber + DigitCount) <= BaseFilename.Len())
2369       Объявляет — TStringBuilder<16> ChunkNumberString = WriteToString<16>(BaseFilename.Mid(StartOfNumber, DigitCount));
2370       Вызывает TTypeFromString<int32>::FromString(ChunkNumber, *ChunkNumberString)
2374 Возвращает ChunkNumber
```

<a id="sym-1191362"></a>

## FGenericPlatformMisc::IsPGOEnabled

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2377 · function

```
bool FGenericPlatformMisc::IsPGOEnabled()
```

Результат определяет оператор != для левого операнда PLATFORM_COMPILER_OPTIMIZATION_PG и правого операнда 0.

AST · строки 2377–2380

```
2379 Возвращает PLATFORM_COMPILER_OPTIMIZATION_PG != 0
```

<a id="sym-1191363"></a>

## FGenericPlatformMisc::IsPGICapableBinary

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2382 · function

```
bool FGenericPlatformMisc::IsPGICapableBinary()
```

Результат определяет оператор != для левого операнда PLATFORM_COMPILER_OPTIMIZATION_PG_PROFILING и правого операнда 0.

AST · строки 2382–2385

```
2384 Возвращает PLATFORM_COMPILER_OPTIMIZATION_PG_PROFILING != 0
```

<a id="sym-1191364"></a>

## FGenericPlatformMisc::IsPGIActive

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2388 · function

```
bool FGenericPlatformMisc::IsPGIActive()
```

Возвращает результат FPlatformMisc::IsPGICapableBinary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2393

```
2392 Возвращает FPlatformMisc::IsPGICapableBinary()
```

<a id="sym-1191365"></a>

## FGenericPlatformMisc::GetMobilePropagateAlphaSetting

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2395 · function

```
int FGenericPlatformMisc::GetMobilePropagateAlphaSetting()
```

AST · строки 2395–2399

```
2397 Объявляет — static auto* PropagateAlphaCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.PropagateAlpha"));
2398 Возвращает PropagateAlphaCVar ? PropagateAlphaCVar->GetInt() : 0
```

<a id="sym-1191366"></a>

## FGenericPlatformMisc::SanitizeSystemWideMutexName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2401 · function

```
void FGenericPlatformMisc::SanitizeSystemWideMutexName(FString & InName)
```

AST · строки 2401–2416

```
2406 Объявляет — const FString InvalidChars = FString::Printf(TEXT("%s."), *FPaths::GetInvalidFileSystemChars());
2408 Объявляет — int32 Index = INDEX_NONE;
2409 Перебор — for (TCHAR& Char : InName)
2411   Если (InvalidChars.FindChar(Char, Index))
2413     Записывает в Char значение TEXT('_')
```

<a id="sym-1191367"></a>

## FGenericPlatformMisc::ShowConsoleWindow

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2418 · function

```
void FGenericPlatformMisc::ShowConsoleWindow()
```

AST · строки 2418–2423

```
2420 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2421   Вызывает UE_LOGF(LogGenericPlatformMisc, Log, "Show console is not supported or implemented in current platform")
```

<a id="sym-1191368"></a>

## FGenericPlatformMisc::AddNetworkListener

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2425 · function

```
FDelegateHandle FGenericPlatformMisc::AddNetworkListener(FCoreDelegates::FOnNetworkConnectionChanged::FDelegate && InNewDelegate)
```

AST · строки 2425–2430

```
2427 Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "FGenericPlatformMisc::AddNetworkListener not implemented for this platform")
2429 Возвращает FDelegateHandle()
```

<a id="sym-1191369"></a>

## FGenericPlatformMisc::RemoveNetworkListener

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2432 · function

```
bool FGenericPlatformMisc::RemoveNetworkListener(FDelegateHandle Handle)
```

AST · строки 2432–2437

```
2434 Вызывает UE_LOGF(LogGenericPlatformMisc, Warning, "FGenericPlatformMisc::RemoveNetworkListener not implemented for this platform")
2436 Возвращает false
```

<a id="sym-1191370"></a>

## FGenericPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2439 · function

```
const TMap<FString,FString> & FGenericPlatformMisc::GetConfigRuleVars()
```

Границы Ctags · строки 2439–2443

```
2441 Объявляет — static TMap<FString, FString> Temp;
2442 Возвращает Temp
```

<a id="sym-1191371"></a>

## FGenericPlatformMisc::GetConfigRulesVariableAsUtf8

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2445 · function

```
const FUtf8StringView FGenericPlatformMisc::GetConfigRulesVariableAsUtf8(const FUtf8StringView Key)
```

Возвращает результат FUtf8StringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2445–2448

```
2447 Возвращает FUtf8StringView()
```

<a id="sym-1191372"></a>

## FGenericPlatformMisc::GetConfigRulesVariable

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformMisc.cpp, строка 2450 · function

```
const FString * FGenericPlatformMisc::GetConfigRulesVariable(const FString & Key)
```

AST · строки 2450–2453

```
2452 Возвращает FPlatformMisc::GetConfigRuleVars().Find(Key)
```

<a id="sym-1191373"></a>

## FGenericPlatformNamedPipe::FGenericPlatformNamedPipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformNamedPipe.cpp, строка 9 · function

```
FGenericPlatformNamedPipe::FGenericPlatformNamedPipe()
```

AST · строки 9–12

```
11 Записывает в NamePtr значение new FString()
```

<a id="sym-1191374"></a>

## FGenericPlatformNamedPipe::~FGenericPlatformNamedPipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformNamedPipe.cpp, строка 15 · function

```
FGenericPlatformNamedPipe::~FGenericPlatformNamedPipe()
```

AST · строки 15–19

```
17 Операция — delete NamePtr
18 Записывает в NamePtr значение NULL
```

<a id="sym-1191375"></a>

## FGenericPlatformOutputDevices::SetupOutputDevices

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 21 · function

```
void FGenericPlatformOutputDevices::SetupOutputDevices()
```

AST · строки 21–61

```
23 Вызывает check(GLog)
25 Вызывает ResetCachedAbsoluteFilename()
28 Если (!FParse::Param(FCommandLine::Get(), TEXT("NODEFAULTLOG")))
30   Вызывает GLog->AddOutputDevice(FPlatformOutputDevices::GetLog())
33 Объявляет — TArray<FOutputDevice*> ChannelFileOverrides;
34 Вызывает FPlatformOutputDevices::GetPerChannelFileOverrides(ChannelFileOverrides)
36 Перебор — for (FOutputDevice* ChannelFileOverride : ChannelFileOverrides)
38   Вызывает GLog->AddOutputDevice(ChannelFileOverride)
41 Ветка препроцессора — #if !NO_LOGGING
43   Если (GLogConsole && !FParse::Param(FCommandLine::Get(), TEXT("NOCONSOLE")))
45     Вызывает GLog->AddOutputDevice(GLogConsole)
48   Ветка препроцессора — #if USE_DEBUG_LOGGING
51     Если (FPlatformMisc::HasSeparateChannelForDebugOutput() && !FParse::Param(FCommandLine::Get(), TEXT("NODEBUGOUTPUT")))
53       Вызывает GLog->AddOutputDevice(new FOutputDeviceDebug())
58 Ветка препроцессора — #if USE_EVENT_LOGGING
59   Вызывает GLog->AddOutputDevice(FPlatformOutputDevices::GetEventLog())
```

<a id="sym-1191376"></a>

## FGenericPlatformOutputDevices::ResetCachedAbsoluteFilename

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 63 · function

```
void FGenericPlatformOutputDevices::ResetCachedAbsoluteFilename()
```

AST · строки 63–67

```
65 Объявляет — FScopeLock ScopeLock(&LogFilenameLock);
66 Записывает в CachedAbsoluteFilename[0] значение TEXT('\0')
```

<a id="sym-1191377"></a>

## FGenericPlatformOutputDevices::OnLogFileOpened

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 69 · function

```
void FGenericPlatformOutputDevices::OnLogFileOpened(const TCHAR * Pathname)
```

AST · строки 69–73

```
71 Объявляет — FScopeLock ScopeLock(&LogFilenameLock);
72 Вызывает FCString::Strncpy(CachedAbsoluteFilename, Pathname, UE_ARRAY_COUNT(CachedAbsoluteFilename))
```

<a id="sym-1191378"></a>

## FGenericPlatformOutputDevices::GetAbsoluteLogFilename

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 75 · function

```
FString FGenericPlatformOutputDevices::GetAbsoluteLogFilename()
```

AST · строки 75–129

```
77 Объявляет — FScopeLock ScopeLock(&LogFilenameLock);
79 Если (CachedAbsoluteFilename[0] == 0)
81   Вызывает FCString::Strncpy(CachedAbsoluteFilename, *FPaths::ProjectLogDir(), UE_ARRAY_COUNT(CachedAbsoluteFilename))
82   Объявляет — FString LogFilename;
83   Объявляет — const bool bShouldStopOnSeparator = false;
84   Если (!FParse::Value(FCommandLine::Get(), TEXT("LOG="), LogFilename, bShouldStopOnSeparator) && !FParse::Value(FCommandLine::Get(), TEXT("LogFileName="), LogFilename, bShouldStopOnSeparator))
87     Если (FParse::Value(FCommandLine::Get(), TEXT("ABSLOG="), LogFilename, bShouldStopOnSeparator))
89       Записывает в CachedAbsoluteFilename[0] значение TEXT('\0')
93   Объявляет — FString Extension(FPaths::GetExtension(LogFilename));
94   Если (Extension != TEXT("log") && Extension != TEXT("txt"))
97     Вызывает LogFilename.Empty()
100   Ветка препроцессора — #if defined(UE_CUSTOM_LOG_FILENAME)
101     Если (LogFilename.Len() == 0)
103       Записывает в LogFilename значение UE_CUSTOM_LOG_FILENAME
104       Если (LogFilename.Len() != 0)
106         Обновляет LogFilename операцией += с TEXT(".log")
111   Если (LogFilename.Len() == 0)
113     Если (FCString::Strlen(FApp::GetProjectName()) != 0)
115       Записывает в LogFilename значение FApp::GetProjectName()
117     Иначе
119       Записывает в LogFilename значение TEXT("Unreal")
122     Обновляет LogFilename операцией += с TEXT(".log")
125   Вызывает FCString::StrncatTruncateDest(CachedAbsoluteFilename, UE_ARRAY_COUNT(CachedAbsoluteFilename), *LogFilename)
128 Возвращает CachedAbsoluteFilename
```

<a id="sym-1191379"></a>

## FGenericPlatformOutputDevices::GetLog

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 135 · function

```
class:FOutputDevice * FGenericPlatformOutputDevices::GetLog()
```

AST с фрагментами · строки 135–171

```
137 Объявляет — static struct FLogOutputDeviceInitializer { TUniquePtr<FOutputDevice> LogDevice; FLogOutputDeviceInitializer() { #if WITH_LOGGING_TO_MEMORY if (!LogDevice #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && FParse::Param(FCommandLine::Get(), TEXT("LOGTOMEMORY")) #else && !FParse::Param(FCommandLine::Get(), TEXT("NOLOGTOMEMORY")) && !FPlatformProperties::IsServerOnly() #endif ) { LogDevice = MakeUnique<FOutputDeviceMemory>(); } #endif // WITH_LOGGING_TO_MEMORY if (!LogDevice) { #if (!UE_BUILD_SHIPPING) || PRESERVE_LOG_BACKUPS_IN_SHIPPING const bool bDisableBackup = false; #else const bool bDisableBackup = true; #endif LogDevice = MakeUnique<FOutputDeviceFile>(nullptr, bDisableBackup, /*bAppendIfExists*/false, /*bCreateWriterLazily*/true, [](const TCHAR* AbsPathname) { FGenericPlatformOutputDevices::OnLogFileOpened(AbsPathname); }); } } } Singleton;
170 Возвращает Singleton.LogDevice.Get()
```

<a id="sym-1191380"></a>

## FGenericPlatformOutputDevices::GetLog::FLogOutputDeviceInitializer::FLogOutputDeviceInitializer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 140 · function

```
FGenericPlatformOutputDevices::GetLog::FLogOutputDeviceInitializer::FLogOutputDeviceInitializer()
```

AST с фрагментами · строки 140–166

```
142 Ветка препроцессора — #if WITH_LOGGING_TO_MEMORY
143   Если (!LogDevice #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && FParse::Param(FCommandLine::Get(), TEXT("LOGTOMEMORY")) #else && !FParse::Param(FCommandLine::Get(), TEXT("NOLOGTOMEMORY")) && !FPlatformProperties::IsServerOnly() #endif )
151     Записывает в LogDevice значение MakeUnique<FOutputDeviceMemory>()
154 Если (!LogDevice)
156   Ветка препроцессора — #if (!UE_BUILD_SHIPPING) || PRESERVE_LOG_BACKUPS_IN_SHIPPING
157     Объявляет — const bool bDisableBackup = false;
158     Ветка препроцессора — #else
159       Объявляет — const bool bDisableBackup = true;
161   Записывает в LogDevice значение MakeUnique<FOutputDeviceFile>(nullptr, bDisableBackup, /*bAppendIfExists*/false, /*bCreateWriterLazily*/true, [](const TCHAR* AbsPathname) { FGenericPlatformOutputDevices::OnLogFileOpened(AbsPathname); })
```

<a id="sym-1191381"></a>

## FGenericPlatformOutputDevices::GetLog::FLogOutputDeviceInitializer::FLogOutputDeviceInitializer::__anon3bb575b20102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 162 · function

```
FGenericPlatformOutputDevices::GetLog::FLogOutputDeviceInitializer::FLogOutputDeviceInitializer::__anon3bb575b20102(const TCHAR* AbsPathname)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — []
163 Вызывает FGenericPlatformOutputDevices::OnLogFileOpened(AbsPathname)
```

<a id="sym-1191382"></a>

## FGenericPlatformOutputDevices::GetPerChannelFileOverrides

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 173 · function

```
void FGenericPlatformOutputDevices::GetPerChannelFileOverrides(TArray<FOutputDevice * > & OutputDevices)
```

AST · строки 173–203

```
175 Объявляет — FString Commands;
176 Если (FParse::Value(FCommandLine::Get(), TEXT("logcategoryfiles="), Commands))
178   Записывает в Commands значение Commands.TrimQuotes()
180   Объявляет — TArray<FString> Parts;
181   Вызывает Commands.ParseIntoArray(Parts, TEXT(","), true)
183   Перебор — for (FString Part : Parts)
185     Объявляет — FString Filename, CategoriesString;
186     Если (Part.TrimStartAndEnd().Split(TEXT("="), &Filename, &CategoriesString))
189       Объявляет — FOutputDeviceFile* OutputDevice = new FOutputDeviceFile(*Filename);
191       Объявляет — TArray<FString> Categories;
192       Вызывает CategoriesString.ParseIntoArray(Categories, TEXT("+"), true)
194       Перебор — for (FString Category : Categories)
196         Вызывает OutputDevice->IncludeCategory(FName(*Category))
199       Вызывает OutputDevices.Add(OutputDevice)
```

<a id="sym-1191383"></a>

## FGenericPlatformOutputDevices::GetError

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 205 · function

```
FOutputDeviceError * FGenericPlatformOutputDevices::GetError()
```

AST · строки 205–209

```
207 Объявляет — static FOutputDeviceAnsiError Singleton;
208 Возвращает &Singleton
```

<a id="sym-1191384"></a>

## FGenericPlatformOutputDevices::GetFeedbackContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformOutputDevices.cpp, строка 211 · function

```
FFeedbackContext * FGenericPlatformOutputDevices::GetFeedbackContext()
```

AST · строки 211–215

```
213 Объявляет — static FFeedbackContextAnsi Singleton;
214 Возвращает &Singleton
```

<a id="sym-1191385"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_Sleep)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191386"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_EventWait)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1191387"></a>

## IProcessSentinel::DoesSentinelFileExist

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 43 · function

```
bool IProcessSentinel::DoesSentinelFileExist(const TCHAR * Name,FString * OptionalOutContents)
```

AST · строки 43–46

```
45 Возвращает FPlatformProcess::CreateProcessSentinelObject()->DoesSentinelFileExistImpl(Name, OptionalOutContents)
```

<a id="sym-1191388"></a>

## IProcessSentinel::MakeFilename

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 48 · function

```
FString IProcessSentinel::MakeFilename(const TCHAR * Name)
```

AST · строки 48–51

```
50 Возвращает FPaths::ProjectIntermediateDir() + Name + TEXT(".sentinel")
```

<a id="sym-1191389"></a>

## FGenericPlatformProcess::GetDllHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 54 · function

```
void * FGenericPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

AST · строки 54–58

```
56 Вызывает UE_LOGF(LogHAL, Fatal, "FPlatformProcess::GetDllHandle not implemented on this platform")
57 Возвращает NULL
```

<a id="sym-1191390"></a>

## FGenericPlatformProcess::FreeDllHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 60 · function

```
void FGenericPlatformProcess::FreeDllHandle(void * DllHandle)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FPlatformProcess::FreeDllHandle not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает UE_LOGF(LogHAL, Fatal, "FPlatformProcess::FreeDllHandle not implemented on this platform")
```

<a id="sym-1191391"></a>

## FGenericPlatformProcess::GetDllExport

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 65 · function

```
void * FGenericPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

AST · строки 65–69

```
67 Вызывает UE_LOGF(LogHAL, Fatal, "FPlatformProcess::GetDllExport not implemented on this platform")
68 Возвращает NULL
```

<a id="sym-1191392"></a>

## FGenericPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 71 · function

```
uint32 FGenericPlatformProcess::GetCurrentProcessId()
```

AST · строки 71–75

```
74 Возвращает 0
```

<a id="sym-1191393"></a>

## FGenericPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 77 · function

```
uint32 FGenericPlatformProcess::GetCurrentCoreNumber()
```

AST · строки 77–80

```
79 Возвращает 0
```

<a id="sym-1191394"></a>

## FGenericPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 83 · function

```
void FGenericPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

AST · строки 83–86

```
84 Пустое тело функции.
```

<a id="sym-1191395"></a>

## FGenericPlatformProcess::SetThreadPriority

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 88 · function

```
void FGenericPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-1191396"></a>

## FGenericPlatformProcess::GetStackSize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 93 · function

```
uint32 FGenericPlatformProcess::GetStackSize()
```

AST · строки 93–96

```
95 Возвращает 0
```

<a id="sym-1191397"></a>

## FGenericPlatformProcess::ShouldSaveToUserDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 98 · function

```
bool FGenericPlatformProcess::ShouldSaveToUserDir()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–102

```
101 Возвращает false
```

<a id="sym-1191398"></a>

## FGenericPlatformProcess::UserDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 104 · function

```
const TCHAR * FGenericPlatformProcess::UserDir()
```

Возвращает результат FPlatformMisc::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–108

```
107 Возвращает FPlatformMisc::RootDir()
```

<a id="sym-1191399"></a>

## FGenericPlatformProcess::UserSettingsDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 110 · function

```
const TCHAR * FGenericPlatformProcess::UserSettingsDir()
```

Возвращает результат FPlatformMisc::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–114

```
113 Возвращает FPlatformMisc::RootDir()
```

<a id="sym-1191400"></a>

## FGenericPlatformProcess::UserTempDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 116 · function

```
const TCHAR * FGenericPlatformProcess::UserTempDir()
```

Возвращает результат FPlatformMisc::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает FPlatformMisc::RootDir()
```

<a id="sym-1191401"></a>

## FGenericPlatformProcess::UserHomeDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 122 · function

```
const TCHAR * FGenericPlatformProcess::UserHomeDir()
```

Возвращает результат FPlatformMisc::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
125 Возвращает FPlatformMisc::RootDir()
```

<a id="sym-1191402"></a>

## FGenericPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 128 · function

```
const TCHAR * FGenericPlatformProcess::ApplicationSettingsDir()
```

Возвращает результат FPlatformMisc::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–132

```
131 Возвращает FPlatformMisc::RootDir()
```

<a id="sym-1191403"></a>

## FGenericPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 134 · function

```
FString FGenericPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

Возвращает результат ApplicationSettingsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–138

```
137 Возвращает ApplicationSettingsDir()
```

<a id="sym-1191404"></a>

## FGenericPlatformProcess::ComputerName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 141 · function

```
const TCHAR * FGenericPlatformProcess::ComputerName()
```

Возвращает результат TEXT с аргументами "GenericComputer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает TEXT("GenericComputer")
```

<a id="sym-1191405"></a>

## FGenericPlatformProcess::UserName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 146 · function

```
const TCHAR * FGenericPlatformProcess::UserName(bool bOnlyAlphaNumeric)
```

Возвращает результат TEXT с аргументами "GenericUser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает TEXT("GenericUser")
```

<a id="sym-1191406"></a>

## FGenericPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 151 · function

```
void FGenericPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

AST · строки 151–159

```
153 Ветка препроцессора — #if defined(DISABLE_CWD_CHANGES) && DISABLE_CWD_CHANGES != 0
154   Вызывает check(false)
155   Ветка препроцессора — #else
157     Вызывает FPlatformMisc::CacheLaunchDir()
```

<a id="sym-1191407"></a>

## FGenericPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 161 · function

```
FString FGenericPlatformProcess::GetCurrentWorkingDirectory()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает TEXT("")
```

<a id="sym-1191408"></a>

## FGenericPlatformProcess::ShaderDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 169 · function

```
const TCHAR * FGenericPlatformProcess::ShaderDir()
```

AST · строки 169–176

```
171 Если (Generic_ShaderDir.Len() == 0)
173   Записывает в Generic_ShaderDir значение FPaths::Combine(*(FPaths::EngineDir()), TEXT("Shaders"))
175 Возвращает *Generic_ShaderDir
```

<a id="sym-1191409"></a>

## FGenericPlatformProcess::SetShaderDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 178 · function

```
void FGenericPlatformProcess::SetShaderDir(const TCHAR * Where)
```

AST · строки 178–188

```
180 Если ((Where != NULL) && (FCString::Strlen(Where) != 0))
182   Записывает в Generic_ShaderDir значение Where
184 Иначе
186   Записывает в Generic_ShaderDir значение TEXT("")
```

<a id="sym-1191410"></a>

## FGenericPlatformProcess::ShaderWorkingDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 193 · function

```
const FString FGenericPlatformProcess::ShaderWorkingDir()
```

AST · строки 193–196

```
195 Возвращает (FPaths::ProjectIntermediateDir() / TEXT("Shaders/tmp/"))
```

<a id="sym-1191411"></a>

## FGenericPlatformProcess::CleanShaderWorkingDir

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 201 · function

```
void FGenericPlatformProcess::CleanShaderWorkingDir()
```

AST · строки 201–209

```
204 Объявляет — FString ShaderWorkingDirectory = FPlatformProcess::ShaderWorkingDir();
205 Вызывает IFileManager::Get().DeleteDirectory(*ShaderWorkingDirectory, false, true)
207 Объявляет — FString LegacyShaderWorkingDirectory = FPaths::ProjectIntermediateDir() / TEXT("Shaders/WorkingDirectory/");
208 Вызывает IFileManager::Get().DeleteDirectory(*LegacyShaderWorkingDirectory, false, true)
```

<a id="sym-1191412"></a>

## FGenericPlatformProcess::ExecutablePath

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 211 · function

```
const TCHAR * FGenericPlatformProcess::ExecutablePath()
```

AST · строки 211–215

```
213 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ExecutablePath not implemented on this platform")
214 Возвращает NULL
```

<a id="sym-1191413"></a>

## FGenericPlatformProcess::ExecutableName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 217 · function

```
const TCHAR * FGenericPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST · строки 217–221

```
219 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ExecutableName not implemented on this platform")
220 Возвращает NULL
```

<a id="sym-1191414"></a>

## FGenericPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 223 · function

```
FString FGenericPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

AST · строки 223–227

```
225 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::GenerateApplicationPath not implemented on this platform")
226 Возвращает FString()
```

<a id="sym-1191415"></a>

## FGenericPlatformProcess::GetArchitectureSuffix

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 229 · function

```
const TCHAR * FGenericPlatformProcess::GetArchitectureSuffix()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–232

```
231 Возвращает nullptr
```

<a id="sym-1191416"></a>

## FGenericPlatformProcess::GetModulePrefix

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 234 · function

```
const TCHAR * FGenericPlatformProcess::GetModulePrefix()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает TEXT("")
```

<a id="sym-1191417"></a>

## FGenericPlatformProcess::GetModuleExtension

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 239 · function

```
const TCHAR * FGenericPlatformProcess::GetModuleExtension()
```

AST · строки 239–243

```
241 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::GetModuleExtension not implemented on this platform")
242 Возвращает TEXT("")
```

<a id="sym-1191418"></a>

## FGenericPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 245 · function

```
const TCHAR * FGenericPlatformProcess::GetBinariesSubdirectory()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает TEXT("")
```

<a id="sym-1191419"></a>

## FGenericPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 250 · function

```
const FString FGenericPlatformProcess::GetModulesDirectory()
```

AST · строки 250–253

```
252 Возвращает FPaths::Combine(*FPaths::EngineDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory())
```

<a id="sym-1191420"></a>

## FGenericPlatformProcess::ModuleExists

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 255 · function

```
bool FGenericPlatformProcess::ModuleExists(const FString & Filename)
```

Возвращает результат FPaths::FileExists с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает FPaths::FileExists(Filename)
```

<a id="sym-1191421"></a>

## FGenericPlatformProcess::LaunchURL

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 260 · function

```
void FGenericPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::LaunchURL not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::LaunchURL not implemented on this platform")
```

<a id="sym-1191422"></a>

## FGenericPlatformProcess::LaunchURLFiltered

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 265 · function

```
bool FGenericPlatformProcess::LaunchURLFiltered(const TCHAR * URL,const TCHAR * Parms,FString * Error,const UE::Core::FURLRequestFilter & Filter)
```

AST · строки 265–279

```
267 Объявляет — const bool bAllowedByFilter = Filter.IsRequestAllowed(URL);
269 Если (bAllowedByFilter)
271   Вызывает FPlatformProcess::LaunchURL(URL, Parms, Error)
273 Иначе
273   Если (Error)
275     Записывает в *Error значение TEXT("URL rejected by filter")
278 Возвращает bAllowedByFilter
```

<a id="sym-1191423"></a>

## FGenericPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 281 · function

```
bool FGenericPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

AST · строки 281–285

```
283 Вызывает UE_LOGF(LogHAL, Warning, "FGenericPlatformProcess::CanLaunchURL not implemented on this platform")
284 Возвращает false
```

<a id="sym-1191424"></a>

## FGenericPlatformProcess::GetGameBundleId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 287 · function

```
FString FGenericPlatformProcess::GetGameBundleId()
```

AST · строки 287–291

```
289 Вызывает UE_LOGF(LogHAL, Warning, "FGenericPlatformProcess::GetGameBundleId not implemented on this platform")
290 Возвращает TEXT("")
```

<a id="sym-1191425"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 293 · function

```
FProcHandle FGenericPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild)
```

AST · строки 293–297

```
295 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreateProc not implemented on this platform")
296 Возвращает FProcHandle()
```

<a id="sym-1191426"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 299 · function

```
FProcHandle FGenericPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

AST · строки 299–303

```
301 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreateProc with std out/in/err not implemented on this platform")
302 Возвращает FProcHandle()
```

<a id="sym-1191427"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 305 · function

```
TTuple<FProcHandle,UE::HAL::EProcessId> FGenericPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

AST · строки 305–309

```
307 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreateProc not implemented on this platform")
308 Возвращает {}
```

<a id="sym-1191428"></a>

## FGenericPlatformProcess::OpenProcess

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 311 · function

```
FProcHandle FGenericPlatformProcess::OpenProcess(uint32 ProcessID)
```

AST · строки 311–315

```
313 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::OpenProcess not implemented on this platform")
314 Возвращает FProcHandle()
```

<a id="sym-1191429"></a>

## FGenericPlatformProcess::IsProcRunning

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 317 · function

```
bool FGenericPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

AST · строки 317–321

```
319 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::IsProcRunning not implemented on this platform")
320 Возвращает false
```

<a id="sym-1191430"></a>

## FGenericPlatformProcess::WaitForProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 323 · function

```
void FGenericPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::WaitForProc not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::WaitForProc not implemented on this platform")
```

<a id="sym-1191431"></a>

## FGenericPlatformProcess::CloseProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 328 · function

```
void FGenericPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::CloseProc not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CloseProc not implemented on this platform")
```

<a id="sym-1191432"></a>

## FGenericPlatformProcess::TerminateProc

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 333 · function

```
void FGenericPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::TerminateProc not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::TerminateProc not implemented on this platform")
```

<a id="sym-1191433"></a>

## FGenericPlatformProcess::TerminateProcTreeWithPredicate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 338 · function

```
void FGenericPlatformProcess::TerminateProcTreeWithPredicate(FProcHandle & ProcessHandle,TFunctionRef<bool (uint32 ProcessId,const TCHAR * ApplicationName)> Predicate)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::TerminateProcTreeWithPredicate not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 338–343

```
342 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::TerminateProcTreeWithPredicate not implemented on this platform")
```

<a id="sym-1191434"></a>

## FGenericPlatformProcess::WaitAndFork

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 345 · function

```
FGenericPlatformProcess::EWaitAndForkResult FGenericPlatformProcess::WaitAndFork()
```

AST · строки 345–349

```
347 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::WaitAndFork not implemented on this platform")
348 Возвращает EWaitAndForkResult::Error
```

<a id="sym-1191435"></a>

## FGenericPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 351 · function

```
bool FGenericPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

AST · строки 351–355

```
353 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::GetProcReturnCode not implemented on this platform")
354 Возвращает false
```

<a id="sym-1191436"></a>

## FGenericPlatformProcess::GetApplicationMemoryUsage

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 357 · function

```
bool FGenericPlatformProcess::GetApplicationMemoryUsage(uint32 ProcessId,SIZE_T * OutMemoryUsage)
```

AST · строки 357–361

```
359 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::GetApplicationMemoryUsage: not implemented on this platform")
360 Возвращает false
```

<a id="sym-1191437"></a>

## FGenericPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 363 · function

```
bool FGenericPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

AST · строки 363–367

```
365 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::IsApplicationRunning not implemented on this platform")
366 Возвращает false
```

<a id="sym-1191438"></a>

## FGenericPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 369 · function

```
bool FGenericPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

AST · строки 369–373

```
371 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::IsApplicationRunning not implemented on this platform")
372 Возвращает false
```

<a id="sym-1191439"></a>

## FGenericPlatformProcess::GetApplicationName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 375 · function

```
FString FGenericPlatformProcess::GetApplicationName(uint32 ProcessId)
```

AST · строки 375–379

```
377 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::GetApplicationName not implemented on this platform")
378 Возвращает FString()
```

<a id="sym-1191440"></a>

## FGenericPlatformProcess::ExecProcess

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 381 · function

```
bool FGenericPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory,bool bShouldEndWithParentProcess)
```

AST · строки 381–385

```
383 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ExecProcess not implemented on this platform")
384 Возвращает false
```

<a id="sym-1191441"></a>

## FGenericPlatformProcess::ExecElevatedProcess

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 387 · function

```
bool FGenericPlatformProcess::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

Возвращает результат FPlatformProcess::ExecProcess с аргументами URL, Params, OutReturnCode, NULL, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает FPlatformProcess::ExecProcess(URL, Params, OutReturnCode, NULL, NULL)
```

<a id="sym-1191442"></a>

## FGenericPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 392 · function

```
bool FGenericPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms,ELaunchVerb::Type Verb,bool bPromptToOpenOnFailure)
```

AST · строки 392–396

```
394 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::LaunchFileInDefaultExternalApplication not implemented on this platform")
395 Возвращает false
```

<a id="sym-1191443"></a>

## FGenericPlatformProcess::ExploreFolder

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 398 · function

```
void FGenericPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::ExploreFolder not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ExploreFolder not implemented on this platform")
```

<a id="sym-1191444"></a>

## FGenericPlatformProcess::Sleep

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 407 · function

```
void FGenericPlatformProcess::Sleep(float Seconds)
```

AST · строки 407–412

```
409 Вызывает SCOPE_CYCLE_COUNTER(STAT_Sleep)
410 Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope;
411 Вызывает SleepNoStats(Seconds)
```

<a id="sym-1191445"></a>

## FGenericPlatformProcess::SleepNoStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 414 · function

```
void FGenericPlatformProcess::SleepNoStats(float Seconds)
```

AST · строки 414–425

```
416 Объявляет — const int32 usec = FPlatformMath::TruncToInt(Seconds * 1000000.0f);
417 Если (usec > 0)
419   Вызывает usleep(usec)
421 Иначе
423   Вызывает sched_yield()
```

<a id="sym-1191446"></a>

## FGenericPlatformProcess::SleepInfinite

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 427 · function

```
void FGenericPlatformProcess::SleepInfinite()
```

AST · строки 427–434

```
430 Цикл с условием — while (true)
432   Вызывает pause()
```

<a id="sym-1191447"></a>

## FGenericPlatformProcess::YieldThread

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 436 · function

```
void FGenericPlatformProcess::YieldThread()
```

Передаёт управление sched_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает sched_yield()
```

<a id="sym-1191448"></a>

## FGenericPlatformProcess::ConditionalSleep

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 443 · function

```
void FGenericPlatformProcess::ConditionalSleep(TFunctionRef<bool ()> Condition,float SleepTime)
```

AST · строки 443–456

```
445 Если (Condition())
447   Завершает вызов без значения
450 Вызывает SCOPE_CYCLE_COUNTER(STAT_Sleep)
451 Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope;
452 Тело цикла — do
454   Вызывает FPlatformProcess::SleepNoStats(SleepTime)
452 Условие продолжения — (!Condition())
```

<a id="sym-1191449"></a>

## FPThreadEvent::Wait

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 462 · function

```
bool FPThreadEvent::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats)
```

AST · строки 462–538

```
464 Вызывает WaitForStats()
466 Вызывает SCOPE_CYCLE_COUNTER(STAT_EventWait)
467 Вызывает CSV_SCOPED_WAIT(WaitTime)
468 Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope(bIgnoreThreadIdleStats);
470 Вызывает check(bInitialized)
472 Объявляет — struct timeval StartTime;
475 Если ( (WaitTime > 0) && (WaitTime != ((uint32)-1)) )
477   Вызывает gettimeofday(&StartTime, NULL)
480 Вызывает LockEventMutex()
482 Объявляет — bool bRetVal = false;
485 Тело цикла — do
490   Если (Triggered == TRIGGERED_ONE)
492     Записывает в Triggered значение TRIGGERED_NONE
493     Записывает в bRetVal значение true
497   Иначе
497     Если (Triggered == TRIGGERED_ALL)
499       Записывает в bRetVal значение true
503     Иначе
503       Если (WaitTime != 0)
505         Операция — WaitingThreads++
506         Если (WaitTime == ((uint32)-1))
508           Объявляет — LowLevelTasks::FOversubscriptionScope _;
509           Объявляет — int rc = pthread_cond_wait(&Condition, &Mutex);
510           Вызывает check(rc == 0)
512         Иначе
514           Объявляет — struct timespec TimeOut;
515           Объявляет — const uint32 ms = (StartTime.tv_usec / 1000) + WaitTime;
516           Записывает в TimeOut.tv_sec значение StartTime.tv_sec + (ms / 1000)
517           Записывает в TimeOut.tv_nsec значение (ms % 1000) * 1000000
518           Объявляет — LowLevelTasks::FOversubscriptionScope _;
519           Объявляет — int rc = pthread_cond_timedwait(&Condition, &Mutex, &TimeOut);
520           Вызывает check((rc == 0) || (rc == ETIMEDOUT))
523           Объявляет — struct timeval Now, Difference;
524           Вызывает gettimeofday(&Now, NULL)
525           Вызывает SubtractTimevals(&Now, &StartTime, &Difference)
526           Объявляет — const int32 DifferenceMS = ((Difference.tv_sec * 1000) + (Difference.tv_usec / 1000));
527           Записывает в WaitTime значение ((DifferenceMS >= WaitTime) ? 0 : (WaitTime - DifferenceMS))
528           Записывает в StartTime значение Now
530         Операция — WaitingThreads--
531         Вызывает check(WaitingThreads >= 0)
485 Условие продолжения — ((!bRetVal) && (WaitTime != 0))
536 Вызывает UnlockEventMutex()
537 Возвращает bRetVal
```

<a id="sym-1191450"></a>

## FGenericPlatformProcess::CreateSynchEvent

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 542 · function

```
FEvent * FGenericPlatformProcess::CreateSynchEvent(bool bIsManualReset)
```

AST · строки 542–573

```
544 Ветка препроцессора — #if PLATFORM_USE_PTHREADS
545   Объявляет — FEvent* Event = NULL;
550   Объявляет — const bool bIsMultithread = FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::SupportsMultithreadingPostFork();
552   Если (bIsMultithread)
555     Записывает в Event значение new FPThreadEvent()
557   Иначе
560     Записывает в Event значение new FSingleThreadEvent()
563   Если (!Event->Create(bIsManualReset))
565     Операция — delete Event
566     Записывает в Event значение NULL
568   Возвращает Event
569   Ветка препроцессора — #else
570     Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreateSynchEvent not implemented on this platform")
571     Возвращает NULL
```

<a id="sym-1191451"></a>

## FGenericPlatformProcess::GetSynchEventFromPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 576 · function

```
FEvent * FGenericPlatformProcess::GetSynchEventFromPool(bool bIsManualReset)
```

AST · строки 576–581

```
578 Возвращает bIsManualReset ? TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().GetEventFromPool() : TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().GetEventFromPool()
```

<a id="sym-1191452"></a>

## FGenericPlatformProcess::FlushPoolSyncEvents

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 583 · function

```
void FGenericPlatformProcess::FlushPoolSyncEvents()
```

AST · строки 583–587

```
585 Вызывает TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().EmptyPool()
586 Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().EmptyPool()
```

<a id="sym-1191453"></a>

## FGenericPlatformProcess::ReturnSynchEventToPool

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 589 · function

```
void FGenericPlatformProcess::ReturnSynchEventToPool(FEvent * Event)
```

AST · строки 589–604

```
591 Если ( !Event )
593   Завершает вызов без значения
596 Если (Event->IsManualReset())
598   Вызывает TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().ReturnToPool(Event)
600 Иначе
602   Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnToPool(Event)
```

<a id="sym-1191454"></a>

## FGenericPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 611 · function

```
FRunnableThread * FGenericPlatformProcess::CreateRunnableThread()
```

AST · строки 611–619

```
613 Ветка препроцессора — #if PLATFORM_USE_PTHREADS
614   Возвращает new FRunnableThreadPThread()
615   Ветка препроцессора — #else
616     Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreateThread not implemented on this platform")
617     Возвращает NULL
```

<a id="sym-1191455"></a>

## FGenericPlatformProcess::ClosePipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 621 · function

```
void FGenericPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FGenericPlatformProcess::ClosePipe not implemented on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ClosePipe not implemented on this platform")
```

<a id="sym-1191456"></a>

## FGenericPlatformProcess::CreatePipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 626 · function

```
bool FGenericPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal)
```

AST · строки 626–630

```
628 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::CreatePipe not implemented on this platform")
629 Возвращает false
```

<a id="sym-1191457"></a>

## FGenericPlatformProcess::ReadPipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 632 · function

```
FString FGenericPlatformProcess::ReadPipe(void * ReadPipe)
```

AST · строки 632–636

```
634 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ReadPipe not implemented on this platform")
635 Возвращает FString()
```

<a id="sym-1191458"></a>

## FGenericPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 638 · function

```
bool FGenericPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

AST · строки 638–642

```
640 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::ReadPipeToArray not implemented on this platform")
641 Возвращает false
```

<a id="sym-1191459"></a>

## FGenericPlatformProcess::WritePipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 644 · function

```
bool FGenericPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten)
```

AST · строки 644–648

```
646 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::WriteToPipe not implemented on this platform")
647 Возвращает false
```

<a id="sym-1191460"></a>

## FGenericPlatformProcess::WritePipe

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 650 · function

```
bool FGenericPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength)
```

AST · строки 650–654

```
652 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::WriteToPipe not implemented on this platform")
653 Возвращает false
```

<a id="sym-1191461"></a>

## FGenericPlatformProcess::SupportsMultithreading

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 656 · function

```
bool FGenericPlatformProcess::SupportsMultithreading()
```

AST · строки 656–671

```
658 Если (!FCommandLine::IsInitialized())
661   Возвращает !DEFAULT_NO_THREADING
664 Ветка препроцессора — #if DEFAULT_NO_THREADING
665   Объявляет — static bool bSupportsMultithreading = FParse::Param(FCommandLine::Get(), TEXT("threading"));
666   Ветка препроцессора — #else
667     Объявляет — static bool bSupportsMultithreading = !FParse::Param(FCommandLine::Get(), TEXT("nothreading"));
670 Возвращает bSupportsMultithreading
```

<a id="sym-1191462"></a>

## FGenericPlatformProcess::FSemaphore::FSemaphore

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 673 · function

```
FGenericPlatformProcess::FSemaphore::FSemaphore(const FString & InName)
```

Границы Ctags · строки 673–676

```
675 Пустое тело функции.
```

<a id="sym-1191463"></a>

## FGenericPlatformProcess::FSemaphore::FSemaphore

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 679 · function

```
FGenericPlatformProcess::FSemaphore::FSemaphore(const TCHAR * InName)
```

Границы Ctags · строки 679–682

```
681 Вызывает FCString::Strncpy(Name, InName, UE_ARRAY_COUNT(Name))
```

<a id="sym-1191464"></a>

## FGenericPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 684 · function

```
FGenericPlatformProcess::FSemaphore * FGenericPlatformProcess::NewInterprocessSynchObject(const FString & Name,bool bCreate,uint32 MaxLocks)
```

Возвращает результат NewInterprocessSynchObject с аргументами *Name, bCreate, MaxLocks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает NewInterprocessSynchObject(*Name, bCreate, MaxLocks)
```

<a id="sym-1191465"></a>

## FGenericPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 689 · function

```
FGenericPlatformProcess::FSemaphore * FGenericPlatformProcess::NewInterprocessSynchObject(const TCHAR * Name,bool bCreate,uint32 MaxLocks)
```

AST · строки 689–693

```
691 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::NewInterprocessSynchObject not implemented on this platform")
692 Возвращает NULL
```

<a id="sym-1191466"></a>

## FGenericPlatformProcess::DeleteInterprocessSynchObject

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 695 · function

```
bool FGenericPlatformProcess::DeleteInterprocessSynchObject(FSemaphore * Object)
```

AST · строки 695–699

```
697 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::DeleteInterprocessSynchObject not implemented on this platform")
698 Возвращает false
```

<a id="sym-1191467"></a>

## FGenericPlatformProcess::Daemonize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 701 · function

```
bool FGenericPlatformProcess::Daemonize()
```

AST · строки 701–705

```
703 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::Daemonize not implemented on this platform")
704 Возвращает false
```

<a id="sym-1191468"></a>

## FGenericPlatformProcess::IsFirstInstance

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 707 · function

```
bool FGenericPlatformProcess::IsFirstInstance()
```

AST с фрагментами · строки 707–712

```
709 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GIsFirstInstance;
711 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1191469"></a>

## FGenericPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 714 · function

```
void FGenericPlatformProcess::CeaseBeingFirstInstance()
```

AST с фрагментами · строки 714–719

```
716 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsFirstInstance = false;
718 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1191470"></a>

## UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 721 · function

```
UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented(const FString & Name,FTimespan Timeout)
```

Передаёт управление UE_LOGF с аргументами LogHAL, Fatal, "FPlatformSystemWideMutex not implemented on this platform.". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 721–724

```
723 Вызывает UE_LOGF(LogHAL, Fatal, "FPlatformSystemWideMutex not implemented on this platform.")
```

<a id="sym-1191471"></a>

## FGenericPlatformProcess::TearDown

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 726 · function

```
void FGenericPlatformProcess::TearDown()
```

AST · строки 726–730

```
728 Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::TearDown()
729 Вызывает TLazySingleton<TEventPool<EEventMode::ManualReset>>::TearDown()
```

<a id="sym-1191472"></a>

## FGenericPlatformProcess::GetDesiredThreadForUObjectReferenceCollector

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 732 · function

```
ENamedThreads::Type FGenericPlatformProcess::GetDesiredThreadForUObjectReferenceCollector()
```

AST · строки 732–735

```
734 Возвращает ENamedThreads::AnyThread
```

<a id="sym-1191473"></a>

## FGenericPlatformProcess::ModifyThreadAssignmentForUObjectReferenceCollector

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 737 · function

```
void FGenericPlatformProcess::ModifyThreadAssignmentForUObjectReferenceCollector(int32 & NumThreads,int32 & NumBackgroundThreads,ENamedThreads::Type & NormalThreadName,ENamedThreads::Type & BackgroundThreadName)
```

AST · строки 737–748

```
739 Ветка препроцессора — #if PLATFORM_ANDROID
741   Записывает в NormalThreadName значение ENamedThreads::AnyHiPriThreadHiPriTask
742   Записывает в NumBackgroundThreads значение 0
743   Ветка препроцессора — #elif WITH_EDITOR
745     Записывает в NormalThreadName значение ENamedThreads::AnyHiPriThreadHiPriTask
746     Записывает в BackgroundThreadName значение ENamedThreads::AnyHiPriThreadHiPriTask
```

<a id="sym-1191474"></a>

## FGenericProcessSentinel::FGenericProcessSentinel

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 755 · function

```
FGenericProcessSentinel::FGenericProcessSentinel()
```

AST · строки 755–759

```
757 Вызывает FCoreDelegates::OnHandleSystemError.AddRaw(this, &FGenericProcessSentinel::OnCrash)
758 Вызывает FCoreDelegates::OnShutdownAfterError.AddRaw(this, &FGenericProcessSentinel::OnShutdown)
```

<a id="sym-1191475"></a>

## FGenericProcessSentinel::~FGenericProcessSentinel

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 761 · function

```
FGenericProcessSentinel::~FGenericProcessSentinel()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 761–764

```
763 Вызывает Cleanup()
```

<a id="sym-1191476"></a>

## FGenericProcessSentinel::CreateSentinelFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 769 · function

```
bool FGenericProcessSentinel::CreateSentinelFile(const TCHAR * Name,const FString & Contents)
```

AST · строки 769–798

```
771 Записывает в SavedFilename значение MakeFilename(Name)
773 Если (IFileManager::Get().FileExists(*SavedFilename))
775   Если (!IFileManager::Get().Delete(*SavedFilename))
778     Вызывает UE_LOGF(LogHAL, Error, "Another instance is running, unable to delete Sentinel file %ls", *SavedFilename)
779     Возвращает false
784 Объявляет — IFileHandle* Handle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*SavedFilename);
785 Если (Handle)
787   Объявляет — char PidString[16];
788   Объявляет — int Len = FCStringAnsi::Sprintf(PidString, "%d\n", FPlatformProcess::GetCurrentProcessId());
789   Вызывает Handle->Write((uint8*)PidString, Len)
791   Объявляет — FTCHARToUTF8 Convert(*Contents);
792   Вызывает Handle->Write((uint8*)Convert.Get(), Convert.Length())
793   Вызывает Handle->Flush(true)
795   Возвращает true
797 Возвращает false
```

<a id="sym-1191477"></a>

## FGenericProcessSentinel::DoesSentinelFileExistImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 806 · function

```
bool FGenericProcessSentinel::DoesSentinelFileExistImpl(const TCHAR * Name,FString * OptionalOutContents=nullptr)
```

AST · строки 806–848

```
808 Объявляет — FString Filename = MakeFilename(Name);
809 Объявляет — FString LocalContents;
810 Объявляет — FString* Contents = (OptionalOutContents == nullptr) ? &LocalContents : OptionalOutContents;
826 Если (FFileHelper::LoadFileToString(*Contents, *Filename))
828   Объявляет — int LineBreak = Contents->Find(TEXT("\n"));
829   Если (LineBreak > 0)
831     Объявляет — FString PidString = Contents->Mid(0, LineBreak);
832     Объявляет — int Pid = FCString::Atoi(*PidString);
833     Записывает в *Contents значение Contents->Mid(LineBreak + 1)
836     Объявляет — FProcHandle Proc = FPlatformProcess::OpenProcess(Pid);
837     Если (FPlatformProcess::IsProcRunning(Proc))
839       Возвращает true
843     Вызывает IFileManager::Get().Delete(*SavedFilename)
847 Возвращает false
```

<a id="sym-1191478"></a>

## FGenericProcessSentinel::OnCrash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 851 · function

```
void FGenericProcessSentinel::OnCrash()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 851–854

```
853 Вызывает Cleanup()
```

<a id="sym-1191479"></a>

## FGenericProcessSentinel::OnShutdown

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 855 · function

```
void FGenericProcessSentinel::OnShutdown()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 855–858

```
857 Вызывает Cleanup()
```

<a id="sym-1191480"></a>

## FGenericProcessSentinel::Cleanup

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 860 · function

```
void FGenericProcessSentinel::Cleanup()
```

AST · строки 860–867

```
862 Если (FileHandle.IsValid())
864   Вызывает FileHandle.Reset()
866 Вызывает IFileManager::Get().Delete(*SavedFilename)
```

<a id="sym-1191481"></a>

## FGenericPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 874 · function

```
TSharedPtr<IProcessSentinel> FGenericPlatformProcess::CreateProcessSentinelObject()
```

AST · строки 874–878

```
876 Вызывает UE_LOGF(LogHAL, Fatal, "This platform doesn't currently support process sentinels, because the generic one can't guarantee that the file will go away on abnormal termination (ie, killing the process, as opposed to crashing normally). If this is needed, look at FGenericProcessSentinel, it's a good starting point.")
877 Возвращает TSharedPtr<IProcessSentinel>(new FGenericProcessSentinel())
```

<a id="sym-1191482"></a>

## FGenericPlatformProcess::CreateProcessSentinel

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProcess.cpp, строка 880 · function

```
TSharedPtr<IProcessSentinel> FGenericPlatformProcess::CreateProcessSentinel(const TCHAR * Name,const FString & Contents)
```

AST · строки 880–886

```
882 Объявляет — TSharedPtr<IProcessSentinel> Sentinel = FPlatformProcess::CreateProcessSentinelObject();
884 Вызывает Sentinel->CreateSentinelFile(Name, Contents)
885 Возвращает Sentinel
```

<a id="sym-1191483"></a>

## FGenericPlatformProperties::IniPlatformName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformProperties.cpp, строка 8 · function

```
const char * FGenericPlatformProperties::IniPlatformName()
```

Возвращает результат FPlatformProperties::PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FPlatformProperties::PlatformName()
```

<a id="sym-1191484"></a>

## FProgramCounterSymbolInfo::FProgramCounterSymbolInfo

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 9 · function

```
FProgramCounterSymbolInfo::FProgramCounterSymbolInfo()
```

AST · строки 9–18

```
9 Инициализирует — : LineNumber( 0 ), SymbolDisplacement( 0 ), OffsetInModule( 0 ), ProgramCounter( 0 )
15 Вызывает FCStringAnsi::Strncpy( ModuleName, "", MAX_NAME_LENGTH )
16 Вызывает FCStringAnsi::Strncpy( FunctionName, "", MAX_NAME_LENGTH )
17 Вызывает FCStringAnsi::Strncpy( Filename, "", MAX_NAME_LENGTH )
```

<a id="sym-1191485"></a>

## FProgramCounterSymbolInfoEx::FProgramCounterSymbolInfoEx

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 20 · function

```
FProgramCounterSymbolInfoEx::FProgramCounterSymbolInfoEx(FString InModuleName,FString InFunctionName,FString InFilename,uint32 InLineNumber,uint64 InSymbolDisplacement,uint64 InOffsetInModule,uint64 InProgramCounter)
```

AST · строки 20–29

```
20 Инициализирует — : ModuleName(InModuleName), FunctionName(InFunctionName), Filename(InFilename), LineNumber(InLineNumber), SymbolDisplacement(InSymbolDisplacement), OffsetInModule(InOffsetInModule), ProgramCounter(InProgramCounter)
28 Пустое тело функции.
```

<a id="sym-1191486"></a>

## FGenericPlatformStackWalk::Init

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 34 · function

```
void FGenericPlatformStackWalk::Init()
```

AST · строки 34–40

```
37 Вызывает check(GConfig)
39 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("DetailedCallstacksInNonMonolithicBuilds"), GWantsDetailedCallstacksInNonMonolithicBuilds, GEngineIni)
```

<a id="sym-1191487"></a>

## FGenericPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 42 · function

```
bool FGenericPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds()
```

AST · строки 42–45

```
44 Возвращает GWantsDetailedCallstacksInNonMonolithicBuilds
```

<a id="sym-1191488"></a>

## FGenericPlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 47 · function

```
bool FGenericPlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context)
```

AST · строки 47–57

```
49 Если (HumanReadableString && HumanReadableStringSize > 0)
51   Объявляет — FProgramCounterSymbolInfo SymbolInfo;
52   Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo( ProgramCounter, SymbolInfo )
54   Возвращает FPlatformStackWalk::SymbolInfoToHumanReadableString( SymbolInfo, HumanReadableString, HumanReadableStringSize )
56 Возвращает false
```

<a id="sym-1191489"></a>

## FGenericPlatformStackWalk::SymbolInfoToHumanReadableString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 59 · function

```
bool FGenericPlatformStackWalk::SymbolInfoToHumanReadableString(const FProgramCounterSymbolInfo & SymbolInfo,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize)
```

AST · строки 59–129

```
61 Объявляет — const int32 MAX_TEMP_SPRINTF = 256;
75 Если ( HumanReadableString && HumanReadableStringSize > 0 )
77   Объявляет — ANSICHAR StackLine[MAX_SPRINTF] = {0};
80   Объявляет — const ANSICHAR* Pos0 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '\\' );
81   Объявляет — const ANSICHAR* Pos1 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '/' );
82   Объявляет — const UPTRINT RealPos = FMath::Max( (UPTRINT)Pos0, (UPTRINT)Pos1 );
83   Объявляет — const ANSICHAR* StrippedModuleName = RealPos > 0 ? (const ANSICHAR*)(RealPos + 1) : SymbolInfo.ModuleName;
86   Объявляет — ANSICHAR PCAddress[MAX_TEMP_SPRINTF] = { 0 };
87   Вызывает FCStringAnsi::Snprintf(PCAddress, MAX_TEMP_SPRINTF, "0x%016llx ", SymbolInfo.ProgramCounter)
88   Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, PCAddress)
91   Объявляет — const bool bHasValidModuleName = FCStringAnsi::Strlen(StrippedModuleName) > 0;
92   Если (bHasValidModuleName)
94     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, StrippedModuleName)
95     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, "!")
99   Объявляет — const bool bHasValidFunctionName = FCStringAnsi::Strlen( SymbolInfo.FunctionName ) > 0;
100   Если ( bHasValidFunctionName )
102     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, SymbolInfo.FunctionName)
104   Иначе
106     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, "UnknownFunction")
110   Объявляет — const bool bHasValidFilename = FCStringAnsi::Strlen( SymbolInfo.Filename ) > 0 && SymbolInfo.LineNumber > 0;
111   Если ( bHasValidFilename )
113     Объявляет — ANSICHAR FilenameAndLineNumber[MAX_TEMP_SPRINTF] = {0};
114     Вызывает FCStringAnsi::Snprintf( FilenameAndLineNumber, MAX_TEMP_SPRINTF, " [%s:%i]", SymbolInfo.Filename, SymbolInfo.LineNumber )
115     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, FilenameAndLineNumber)
117   Иначе
119     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, " []")
123   Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, (int32)HumanReadableStringSize, StackLine)
126   Возвращает bHasValidFunctionName
128 Возвращает false
```

<a id="sym-1191490"></a>

## FGenericPlatformStackWalk::SymbolInfoToHumanReadableStringEx

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 132 · function

```
bool FGenericPlatformStackWalk::SymbolInfoToHumanReadableStringEx(const FProgramCounterSymbolInfoEx & SymbolInfo,FString & out_HumanReadableString)
```

AST · строки 132–165

```
141 Объявляет — int32 Pos0;
142 Объявляет — int32 Pos1;
143 Вызывает SymbolInfo.ModuleName.FindLastChar(TEXT('\\'), Pos0)
144 Вызывает SymbolInfo.ModuleName.FindLastChar(TEXT('/'), Pos1)
145 Объявляет — const int32 RealPos = FMath::Max( Pos0, Pos1 );
146 Объявляет — const FString StrippedModuleName = RealPos > 0 ? SymbolInfo.ModuleName.RightChop(RealPos + 1) : SymbolInfo.ModuleName;
148 Записывает в out_HumanReadableString значение StrippedModuleName
150 Объявляет — const bool bHasValidFunctionName = SymbolInfo.FunctionName.Len() > 0;
151 Если ( bHasValidFunctionName )
153   Обновляет out_HumanReadableString операцией += с TEXT( "!" )
154   Обновляет out_HumanReadableString операцией += с SymbolInfo.FunctionName
157 Объявляет — const bool bHasValidFilename = SymbolInfo.Filename.Len() > 0 && SymbolInfo.LineNumber > 0;
158 Если ( bHasValidFilename )
160   Обновляет out_HumanReadableString операцией += с FString::Printf( TEXT( " [%s:%i]" ), *SymbolInfo.Filename, SymbolInfo.LineNumber )
164 Возвращает bHasValidFunctionName
```

<a id="sym-1191491"></a>

## FGenericPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 168 · function

```
uint32 FGenericPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 168–171

```
170 Возвращает 0
```

<a id="sym-1191492"></a>

## FGenericPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 173 · function

```
uint32 FGenericPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 173–176

```
175 Возвращает 0
```

<a id="sym-1191493"></a>

## FGenericPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 178 · function

```
void FGenericPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context)
```

AST · строки 178–202

```
181 Объявляет — static const int MAX_DEPTH = 100;
182 Объявляет — uint64 StackTrace[MAX_DEPTH];
183 Вызывает FMemory::Memzero( StackTrace )
186 Если (Context == nullptr)
188   Обновляет IgnoreCount операцией += с 2
192 Объявляет — uint32 Depth = FPlatformStackWalk::CaptureStackBackTrace( StackTrace, MAX_DEPTH, Context );
195 Объявляет — uint32 CurrentDepth = IgnoreCount;
196 Цикл с условием — while( CurrentDepth < Depth )
198   Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( CurrentDepth, StackTrace[CurrentDepth], HumanReadableString, HumanReadableStringSize, reinterpret_cast< FGenericCrashContext* >( Context ) )
199   Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, (int32)HumanReadableStringSize, LINE_TERMINATOR_ANSI)
200   Операция — CurrentDepth++
```

<a id="sym-1191494"></a>

## FGenericPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 204 · function

```
void FGenericPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context)
```

AST · строки 204–229

```
206 Объявляет — uint64 StackTrace[100];
207 Объявляет — int32 Depth = FPlatformStackWalk::CaptureStackBackTrace(StackTrace, UE_ARRAY_COUNT(StackTrace), Context);
209 Объявляет — int32 CurrentDepth = 0;
210 Если (ProgramCounter != nullptr)
212   Цикл — for (int32 i = 0; i < Depth; ++i)
214     Если (StackTrace[i] != uint64(ProgramCounter))
216       Переходит к следующей итерации — continue;
219     Записывает в CurrentDepth значение i
220     Выходит из ближайшего цикла или switch — break;
224 Цикл — for (; CurrentDepth < Depth; CurrentDepth++)
226   Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( CurrentDepth, StackTrace[CurrentDepth], HumanReadableString, HumanReadableStringSize, reinterpret_cast< FGenericCrashContext* >( Context ) )
227   Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, (int32)HumanReadableStringSize, LINE_TERMINATOR_ANSI)
```

<a id="sym-1191495"></a>

## FGenericPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 231 · function

```
void FGenericPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 Flags,void * Context)
```

Возвращает результат FPlatformStackWalk::StackWalkAndDump с аргументами HumanReadableString, HumanReadableStringSize, IgnoreCount, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–235

```
234 Возвращает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, Context)
```

<a id="sym-1191496"></a>

## FGenericPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 237 · function

```
void FGenericPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,uint32 Flags,void * Context)
```

Возвращает результат FPlatformStackWalk::StackWalkAndDump с аргументами HumanReadableString, HumanReadableStringSize, ProgramCounter, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, ProgramCounter, Context)
```

<a id="sym-1191497"></a>

## FGenericPlatformStackWalk::GetStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 242 · function

```
TArray<FProgramCounterSymbolInfo> FGenericPlatformStackWalk::GetStack(int32 IgnoreCount,int32 MaxDepth,void * Context)
```

AST · строки 242–272

```
244 Объявляет — TArray<FProgramCounterSymbolInfo> Stack;
247 Объявляет — static const int MAX_DEPTH = 100;
248 Объявляет — uint64 StackTrace[MAX_DEPTH];
249 Вызывает FMemory::Memzero(StackTrace)
252 Если (Context == nullptr)
254   Обновляет IgnoreCount операцией += с 2
257 Записывает в MaxDepth значение FMath::Min(MAX_DEPTH, IgnoreCount + MaxDepth)
260 Объявляет — uint32 Depth = FPlatformStackWalk::CaptureStackBackTrace(StackTrace, MaxDepth, Context);
263 Объявляет — uint32 CurrentDepth = IgnoreCount;
264 Цикл с условием — while ( CurrentDepth < Depth )
266   Объявляет — int32 NewIndex = Stack.AddDefaulted();
267   Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(StackTrace[CurrentDepth], Stack[NewIndex])
268   Операция — CurrentDepth++
271 Возвращает Stack
```

<a id="sym-1191498"></a>

## FGenericPlatformStackWalk::GetSymbolMetaData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 274 · function

```
TMap<FName,FString> FGenericPlatformStackWalk::GetSymbolMetaData()
```

AST · строки 274–277

```
276 Возвращает TMap<FName, FString>()
```

<a id="sym-1191499"></a>

## FGenericPlatformStackWalk::CopyVirtualPathToLocal

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStackWalk.cpp, строка 279 · function

```
void FGenericPlatformStackWalk::CopyVirtualPathToLocal(char * Dest,int32 DestCapacity,const char * Source)
```

AST · строки 279–309

```
281 Объявляет — const char* VfsPathsIt = BuildSettings::GetVfsPaths();
282 Цикл с условием — while (true)
284   Объявляет — const char* VirtualPath = VfsPathsIt;
285   Объявляет — const char* VirtualPathEnd = FCStringAnsi::Strchr(VirtualPath, ';');
286   Если (!VirtualPathEnd)
288     Выходит из ближайшего цикла или switch — break;
291   Объявляет — const char* LocalPath = VirtualPathEnd + 1;
292   Объявляет — const char* LocalPathEnd = FCStringAnsi::Strchr(LocalPath, ';');
294   Объявляет — int32 VirtualPathLen = int32(VirtualPathEnd - VirtualPath);
296   Если (FCStringAnsi::Strncmp(Source, VirtualPath, VirtualPathLen) == 0)
298     Объявляет — int32 LocalPathLen = int32(LocalPathEnd - LocalPath);
300     Вызывает FCStringAnsi::Strncpy(Dest, LocalPath, FMath::Min(DestCapacity, LocalPathLen+1))
301     Вызывает FCStringAnsi::StrncatTruncateDest(Dest, DestCapacity, Source + VirtualPathLen)
302     Завершает вызов без значения
305   Записывает в VfsPathsIt значение LocalPathEnd + 1
308 Вызывает FCStringAnsi::Strncpy(Dest, Source, DestCapacity)
```

<a id="sym-1191500"></a>

## BothAscii

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 17 · function

```
bool BothAscii(uint32 C1,uint32 C2)
```

AST · строки 17–20

```
19 Возвращает ((C1 | C2) & 0xffffff80) == 0
```

<a id="sym-1191501"></a>

## StricmpImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 23 · function

```
int32 StricmpImpl(const CharType1 * String1,const CharType2 * String2)
```

AST · строки 23–56

```
25 Цикл с условием — while (true)
27   Объявляет — CharType1 C1 = *String1++;
28   Объявляет — CharType2 C2 = *String2++;
30   Объявляет — uint32 U1 = TChar<CharType1>::ToUnsigned(C1);
31   Объявляет — uint32 U2 = TChar<CharType2>::ToUnsigned(C2);
35   Если (U1 == U2)
37     Если (U1)
39       Переходит к следующей итерации — continue;
42     Возвращает 0
44   Иначе
44     Если (BothAscii(U1, U2))
46       Если (int32 Diff = LowerAscii[U1] - LowerAscii[U2])
48         Возвращает Diff
51     Иначе
53       Возвращает U1 - U2
```

<a id="sym-1191502"></a>

## StrnicmpImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 59 · function

```
int32 StrnicmpImpl(const CharType1 * String1,const CharType2 * String2,SIZE_T Count)
```

AST · строки 59–91

```
61 Цикл — for (; Count > 0; --Count)
63   Объявляет — CharType1 C1 = *String1++;
64   Объявляет — CharType2 C2 = *String2++;
68   Если (C1 == C2)
70     Если (C1)
72       Переходит к следующей итерации — continue;
75     Возвращает 0
77   Иначе
77     Если (BothAscii(C1, C2))
79       Если (int32 Diff = LowerAscii[TChar<CharType1>::ToUnsigned(C1)] - LowerAscii[TChar<CharType2>::ToUnsigned(C2)])
81         Возвращает Diff
84     Иначе
86       Возвращает TChar<CharType1>::ToUnsigned(C1) - TChar<CharType2>::ToUnsigned(C2)
90 Возвращает 0
```

<a id="sym-1191503"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 93 · function

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * Str1,const ANSICHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191504"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 94 · function

```
int32 FGenericPlatformStricmp::Stricmp(const WIDECHAR * Str1,const WIDECHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191505"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 95 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF8CHAR * Str1,const UTF8CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191506"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 96 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF16CHAR * Str1,const UTF16CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191507"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 97 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF32CHAR * Str1,const UTF32CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191508"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 98 · function

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * Str1,const WIDECHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191509"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 99 · function

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * Str1,const UTF8CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191510"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 100 · function

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * Str1,const UTF16CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191511"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 101 · function

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * Str1,const UTF32CHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191512"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 102 · function

```
int32 FGenericPlatformStricmp::Stricmp(const WIDECHAR * Str1,const ANSICHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191513"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 103 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF8CHAR * Str1,const ANSICHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191514"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 104 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF16CHAR * Str1,const ANSICHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191515"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 105 · function

```
int32 FGenericPlatformStricmp::Stricmp(const UTF32CHAR * Str1,const ANSICHAR * Str2)
```

Возвращает результат StricmpImpl с аргументами Str1, Str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает StricmpImpl(Str1, Str2)
```

<a id="sym-1191516"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 107 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191517"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 108 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const WIDECHAR * Str1,const WIDECHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191518"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 109 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF8CHAR * Str1,const UTF8CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191519"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 110 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF16CHAR * Str1,const UTF16CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191520"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 111 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF32CHAR * Str1,const UTF32CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191521"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 112 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * Str1,const WIDECHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191522"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 113 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * Str1,const UTF8CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191523"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 114 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * Str1,const UTF16CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191524"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 115 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * Str1,const UTF32CHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191525"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 116 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const WIDECHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191526"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 117 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF8CHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191527"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 118 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF16CHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191528"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 119 · function

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF32CHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат StrnicmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает StrnicmpImpl(Str1, Str2, Count)
```

<a id="sym-1191529"></a>

## StricmpExpected

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 132 · function

```
StricmpExpected(const CharType * Str1,const CharType * Str2)
```

AST · строки 132–146

```
134 Цикл — for (; *Str1 || *Str2; ++Str1, ++Str2)
136   Объявляет — CharType Char1 = TChar<CharType>::ToLower(*Str1);
137   Объявляет — CharType Char2 = TChar<CharType>::ToLower(*Str2);
139   Если (Char1 != Char2)
141     Возвращает TChar<CharType>::ToUnsigned(Char1) - TChar<CharType>::ToUnsigned(Char2)
145 Возвращает 0
```

<a id="sym-1191530"></a>

## TestStricmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 149 · function

```
void TestStricmp(const CharType * Str1,const CharType * Str2,FAutomationTestBase & Test)
```

AST · строки 149–152

```
151 Вызывает Test.TestEqual("Stricmp()", FMath::Sign(StricmpImpl(Str1, Str2)), FMath::Sign(StricmpExpected(Str1, Str2)))
```

<a id="sym-1191531"></a>

## RunStricmpTests

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 155 · function

```
void RunStricmpTests(FAutomationTestBase & Test)
```

AST · строки 155–184

```
158 Объявляет — const CharType Empty[1] = { '\0' };
159 Цикл — for (int32 Char = -2; Char < 256; ++Char)
161   Объявляет — const CharType Current[2] = { (CharType)(Char), '\0' };
162   Объявляет — const CharType Next[2] = { (CharType)(Char + 1), '\0' };
163   Объявляет — const CharType CurrentPlusCasingDistance[2] = { (CharType)(Char + ('a' - 'A')), '\0' };
165   Вызывает TestStricmp(Current, Current, Test)
166   Вызывает TestStricmp(Current, Empty, Test)
167   Вызывает TestStricmp(Current, Next, Test)
168   Вызывает TestStricmp(Next, Current, Test)
169   Вызывает TestStricmp(Current, CurrentPlusCasingDistance, Test)
173 Объявляет — const CharType HelloLower[] = { 'h', 'e', 'l', 'l', 'o', '\0' };
174 Объявляет — const CharType HelloUpper[] = { 'H', 'E', 'L', 'L', 'O', '\0' };
175 Объявляет — const CharType HelloMixed1[] = { 'H', 'e', 'L', 'L', 'o', '\0' };
176 Объявляет — const CharType HelloMixed2[] = { 'h', 'E', 'l', 'l', 'O', '\0' };
177 Объявляет — const CharType Hell0[] = { 'h', 'e', 'l', 'l', '0', '\0' };
179 Вызывает TestStricmp(HelloLower, HelloLower, Test)
180 Вызывает TestStricmp(HelloLower, HelloUpper, Test)
181 Вызывает TestStricmp(HelloLower, HelloMixed1, Test)
182 Вызывает TestStricmp(HelloLower, HelloMixed2, Test)
183 Вызывает TestStricmp(HelloLower, Hell0, Test)
```

<a id="sym-1191532"></a>

## FGenericPlatformStricmpTest::RunTest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformStricmp.cpp, строка 186 · function

```
bool FGenericPlatformStricmpTest::RunTest(const FString & Parameters)
```

AST · строки 186–192

```
188 Вызывает RunStricmpTests<ANSICHAR>(*this)
189 Вызывает RunStricmpTests<WIDECHAR>(*this)
191 Возвращает true
```

<a id="sym-1191533"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGenericPlatformString,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191534"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 15 · function

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Возвращает результат TEXT с аргументами "ANSICHAR". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–15

```
15 Возвращает TEXT("ANSICHAR")
```

<a id="sym-1191535"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 16 · function

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Возвращает результат TEXT с аргументами "WIDECHAR". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–16

```
16 Возвращает TEXT("WIDECHAR")
```

<a id="sym-1191536"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 17 · function

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Возвращает результат TEXT с аргументами "UCS2CHAR". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–17

```
17 Возвращает TEXT("UCS2CHAR")
```

<a id="sym-1191537"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 18 · function

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Возвращает результат TEXT с аргументами "UTF8CHAR". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает TEXT("UTF8CHAR")
```

<a id="sym-1191538"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 20 · function

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_TCHAR_IS_CHAR16
```

Возвращает результат TEXT с аргументами "WCHAR_T". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает TEXT("WCHAR_T")
```

<a id="sym-1191539"></a>

## FGenericPlatformString::Memcpy

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 23 · function

```
void * FGenericPlatformString::Memcpy(void * Dest,const void * Src,SIZE_T Count)
```

Возвращает результат FMemory::Memcpy с аргументами Dest, Src, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FMemory::Memcpy(Dest, Src, Count)
```

<a id="sym-1191540"></a>

## FGenericPlatformString::ReportZeroStrncpySize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 29 · function

```
void FGenericPlatformString::ReportZeroStrncpySize()
```

AST · строки 29–32

```
31 Вызывает checkf(false, TEXT("MaxLen cannot be zero as Strncpy expects to append a zero terminator"))
```

<a id="sym-1191541"></a>

## __anonf7168ad50111::TSafeDestIterator::TSafeDestIterator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 43 · prototype

```
__anonf7168ad50111::TSafeDestIterator::TSafeDestIterator(const TSafeDestIterator &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1191542"></a>

## __anonf7168ad50111::TSafeDestIterator::operator =

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 44 · prototype

```
TSafeDestIterator & __anonf7168ad50111::TSafeDestIterator::operator =(const TSafeDestIterator &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1191543"></a>

## __anonf7168ad50111::TSafeDestIterator::TSafeDestIterator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 46 · function

```
__anonf7168ad50111::TSafeDestIterator::TSafeDestIterator(CharType * InPtr,SIZE_T InSize)
```

AST · строки 46–51

```
47 Инициализирует — : NumCharsWritten(0) , Ptr(InSize ? InPtr : nullptr) , EndMinusOne(InSize ? InPtr + InSize - 1 : nullptr)
50 Пустое тело функции.
```

<a id="sym-1191544"></a>

## __anonf7168ad50111::TSafeDestIterator::~TSafeDestIterator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 53 · function

```
FORCENOINLINE __anonf7168ad50111::TSafeDestIterator::~TSafeDestIterator()
```

AST · строки 53–60

```
56 Если (Ptr)
58   Записывает в *Ptr значение 0
```

<a id="sym-1191545"></a>

## __anonf7168ad50111::TSafeDestIterator::Write

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 63 · function

```
FORCENOINLINE TSafeDestIterator & __anonf7168ad50111::TSafeDestIterator::Write(CharType Ch,int32 Count=1)
```

Границы Ctags · строки 63–83

```
65 Обновляет NumCharsWritten операцией += с Count
68 Если (EndMinusOne)
70   Объявляет — int32 NumToWrite = FPlatformMath::Min(Count, (int32)(EndMinusOne - Ptr));
71   Цикл — for (int32 Val = NumToWrite; Val; --Val)
73     Записывает в *Ptr++ значение Ch
76   Если (NumToWrite != Count)
78     Записывает в EndMinusOne значение nullptr
82 Возвращает *this
```

<a id="sym-1191546"></a>

## __anonf7168ad50111::TSafeDestIterator::Write

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 87 · function

```
FORCENOINLINE TSafeDestIterator & __anonf7168ad50111::TSafeDestIterator::Write(const OtherCharType * Src,int32 Count)
```

Границы Ctags · строки 87–140

```
89 Операция — using DstType = std::conditional_t<std::is_same_v<ANSICHAR, CharType>, UTF8CHAR, CharType>;
90 Операция — using SrcType = std::conditional_t<std::is_same_v<ANSICHAR, OtherCharType>, UTF8CHAR, OtherCharType>;
91 Если (!std::is_same_v<DstType, SrcType>)
93   Объявляет — int32 ConvertedLength = FPlatformString::ConvertedLength<DstType, SrcType>((const SrcType*)Src, Count);
94   Обновляет NumCharsWritten операцией += с ConvertedLength
97   Если (EndMinusOne)
103     Объявляет — int32 NumToWrite = FPlatformMath::Min(ConvertedLength, (int32)(EndMinusOne - Ptr));
104     Объявляет — CharType* Result = (CharType*)FPlatformString::Convert((DstType*)Ptr, NumToWrite, (const SrcType*)Src, Count);
105     Если (NumToWrite == ConvertedLength)
107       Вызывает check(Result)
108       Записывает в Ptr значение Result
110     Иначе
112       Записывает в Ptr значение Ptr + NumToWrite
113       Записывает в EndMinusOne значение nullptr
117 Иначе
119   Обновляет NumCharsWritten операцией += с Count
122   Если (EndMinusOne)
124     Объявляет — int32 NumToWrite = FPlatformMath::Min(Count, (int32)(EndMinusOne - Ptr));
127     Цикл — for (int32 Val = NumToWrite; Val; --Val)
129       Записывает в *Ptr++ значение *Src++
132     Если (NumToWrite != Count)
134       Записывает в EndMinusOne значение nullptr
139 Возвращает *this
```

<a id="sym-1191547"></a>

## __anonf7168ad50111::TSafeDestIterator::GetNumCharsWritten

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 142 · function

```
int32 __anonf7168ad50111::TSafeDestIterator::GetNumCharsWritten() const
```

AST · строки 142–145

```
144 Возвращает NumCharsWritten
```

<a id="sym-1191548"></a>

## __anonf7168ad50111::CharIsIntegerFormatSpecifier

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 153 · function

```
bool __anonf7168ad50111::CharIsIntegerFormatSpecifier(TCHAR Char)
```

AST · строки 153–156

```
155 Возвращает (Char == 'i') | (Char == 'd') | (Char == 'u') | (Char == 'X') | (Char == 'x')
```

<a id="sym-1191549"></a>

## __anonf7168ad50111::WriteStringArg

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 159 · function

```
void __anonf7168ad50111::WriteStringArg(TSafeDestIterator<FormatCharType> & DestIter,const ArgCharType * Val,int FieldLen,int PrecisionLen)
```

AST · строки 159–173

```
161 Объявляет — int RetCnt = PrecisionLen < 0 ? FPlatformString::Strlen(Val) : FPlatformString::Strnlen(Val, PrecisionLen);
163 Объявляет — int Spaces = FPlatformMath::Max(FPlatformMath::Abs(FieldLen) - RetCnt, 0);
164 Если (Spaces > 0 && FieldLen > 0)
166   Вызывает DestIter.Write(TEXT(' '), Spaces)
168 Вызывает DestIter.Write(Val, RetCnt)
169 Если (Spaces > 0 && FieldLen < 0)
171   Вызывает DestIter.Write(TEXT(' '), Spaces)
```

<a id="sym-1191550"></a>

## __anonf7168ad50111::ProcessStringArg

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 176 · function

```
void __anonf7168ad50111::ProcessStringArg(TSafeDestIterator<FormatCharType> & DestIter,const FormatCharType * & Src,int FieldLen,int PrecisionLen,VaListType & ArgPtr)
```

AST с фрагментами · строки 176–191

```
182 Операция — Src++
183 Объявляет — static const ArgCharType* Null = LITERAL(ArgCharType, "(null)");
184 Объявляет — const ArgCharType* Val = va_arg(ArgPtr, ArgCharType*);
185 Если (Val == nullptr)
187   Записывает в Val значение Null
190 Вызывает WriteStringArg(DestIter, Val, FieldLen, PrecisionLen)
```

<a id="sym-1191551"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 193 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,WIDECHAR Char,const WIDECHAR * InputFormat)
```

AST · строки 193–193

```
193 Вызывает printf(MsgFormat, (wint_t)Char, TCHAR_TO_ANSI(InputFormat))
```

<a id="sym-1191552"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 194 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,WIDECHAR Char1,WIDECHAR Char2,const WIDECHAR * InputFormat)
```

AST · строки 194–194

```
194 Вызывает printf(MsgFormat, (wint_t)Char1, (wint_t)Char2, TCHAR_TO_ANSI(InputFormat))
```

<a id="sym-1191553"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 195 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,WIDECHAR Char1,WIDECHAR Char2,WIDECHAR Char3,const WIDECHAR * InputFormat)
```

AST · строки 195–195

```
195 Вызывает printf(MsgFormat, (wint_t)Char1, (wint_t)Char2, (wint_t)Char3, TCHAR_TO_ANSI(InputFormat))
```

<a id="sym-1191554"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 196 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,WIDECHAR Char1,WIDECHAR Char2,WIDECHAR Char3,WIDECHAR Char4,const WIDECHAR * InputFormat)
```

AST · строки 196–196

```
196 Вызывает printf(MsgFormat, (wint_t)Char1, (wint_t)Char2, (wint_t)Char3, (wint_t)Char4, TCHAR_TO_ANSI(InputFormat))
```

<a id="sym-1191555"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 198 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,ANSICHAR Char,const ANSICHAR * InputFormat)
```

Передаёт управление printf с аргументами MsgFormat, Char, InputFormat. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает printf(MsgFormat, Char, InputFormat)
```

<a id="sym-1191556"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 199 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,ANSICHAR Char1,ANSICHAR Char2,const ANSICHAR * InputFormat)
```

Передаёт управление printf с аргументами MsgFormat, Char1, Char2, InputFormat. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает printf(MsgFormat, Char1, Char2, InputFormat)
```

<a id="sym-1191557"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 200 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,ANSICHAR Char1,ANSICHAR Char2,ANSICHAR Char3,const ANSICHAR * InputFormat)
```

Передаёт управление printf с аргументами MsgFormat, Char1, Char2, Char3, InputFormat. Сам вызов записан как отдельная инструкция.

AST · строки 200–200

```
200 Вызывает printf(MsgFormat, Char1, Char2, Char3, InputFormat)
```

<a id="sym-1191558"></a>

## __anonf7168ad50111::LogUnrecognizedFormatCharacters

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 201 · function

```
void __anonf7168ad50111::LogUnrecognizedFormatCharacters(const char * MsgFormat,ANSICHAR Char1,ANSICHAR Char2,ANSICHAR Char3,ANSICHAR Char4,const ANSICHAR * InputFormat)
```

Передаёт управление printf с аргументами MsgFormat, Char1, Char2, Char3, Char4, InputFormat. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает printf(MsgFormat, Char1, Char2, Char3, Char4, InputFormat)
```

<a id="sym-1191559"></a>

## __anonf7168ad50111::GetVarArgsImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 204 · function

```
int32 __anonf7168ad50111::GetVarArgsImpl(CharType * Dest,SIZE_T DestSize,const CharType * & Fmt,VaListType & ArgPtr)
```

AST с фрагментами · строки 204–689

```
206 Если (Fmt == nullptr)
208   Если ((DestSize > 0) && (Dest != nullptr))
210     Записывает в *Dest значение 0
212   Возвращает 0
215 Объявляет — const CharType* Src = Fmt;
217 Объявляет — TSafeDestIterator<CharType> DestIter(Dest, DestSize);
218 Цикл с условием — while (*Src)
220   Если (*Src != '%')
222     Вызывает DestIter.Write(*Src++)
223     Переходит к следующей итерации — continue;
226   Объявляет — const CharType* Percent = Src;
227   Объявляет — int FieldLen = 0;
228   Объявляет — bool bVariablePrecision = false;
229   Объявляет — int PrecisionLen = -1;
231   Операция — Src++
235   Цикл с условием — while (*Src == '+' || *Src == '#' || *Src == TEXT(' ') || *Src == TEXT('0'))
237     Операция — Src++
241   Если ((*Src == '-') || ((*Src >= '0') && (*Src <= '9')))
243     Объявляет — const CharType* Cur = Src + 1;
244     Цикл с условием — while ((*Cur >= '0') && (*Cur <= '9'))
246       Операция — Cur++
249     Записывает в FieldLen значение FPlatformString::Atoi(Src)
250     Записывает в Src значение Cur
254   Если (*Src == '*')
256     Записывает в FieldLen значение va_arg(ArgPtr, int32)
257     Операция — Src++
260   Если (*Src == '.')
262     Объявляет — const CharType* Cur = Src + 1;
263     Если (*Cur == '*')
265       Записывает в bVariablePrecision значение true
266       Записывает в PrecisionLen значение va_arg(ArgPtr, int32)
267       Операция — Cur++
269     Иначе
271       Цикл с условием — while ((*Cur >= '0') && (*Cur <= '9'))
273         Операция — Cur++
276       Записывает в PrecisionLen значение FPlatformString::Atoi(Src + 1)
278     Записывает в Src значение Cur
281   Объявляет — bool bIsNarrowString = std::is_same_v<CharType, ANSICHAR>;
283   Если ((Src[0] == 'l' && Src[1] == 's'))
285     Записывает в bIsNarrowString значение false
286     Операция — Src++
290   Если ((Src[0] == 'h' && Src[1] == 's'))
292     Записывает в bIsNarrowString значение true
293     Операция — Src++
296   Выбор ветви — switch (*Src)
298     Ветка '%'
300       Операция — Src++
301       Вызывает DestIter.Write('%')
302       Выходит из ближайшего цикла или switch — break;
305     Ветка 'c'
307       Объявляет — CharType Val = (CharType)va_arg(ArgPtr, int);
308       Операция — Src++
309       Если (FieldLen > 1)
311         Вызывает DestIter.Write(CharType(' '), FieldLen - 1)
313       Вызывает DestIter.Write(Val)
314       Если (FieldLen < -1)
316         Вызывает DestIter.Write(CharType(' '), FPlatformMath::Abs(FieldLen + 1))
318       Выходит из ближайшего цикла или switch — break;
321     Ветка 'd'
322     Ветка 'i'
323     Ветка 'X'
324     Ветка 'x'
325     Ветка 'u'
327       Операция — Src++
328       Объявляет — int Val = va_arg(ArgPtr, int);
329       Объявляет — ANSICHAR AnsiNum[64];
330       Объявляет — ANSICHAR FmtBuf[30];
333       Записывает в FieldLen значение FMath::Min(static_cast<int>(sizeof(AnsiNum)) - 1, FieldLen)
336       Объявляет — int CpyIdx = 0;
337       Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
339         Если (LIKELY(*Percent != '*'))
341           Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
342           Операция — ++CpyIdx
344         Иначе
346           Вызывает snprintf(&FmtBuf[CpyIdx], sizeof(FmtBuf) - CpyIdx, "%d", FieldLen)
347           Цикл с условием — while (CpyIdx < UE_ARRAY_COUNT(FmtBuf) && FmtBuf[CpyIdx] != 0)
349             Операция — ++CpyIdx
352         Операция — ++Percent
354       Записывает в FmtBuf[CpyIdx] значение 0
356       Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
357       Если (RetCnt < 0)
359         Возвращает -1
361       Вызывает DestIter.Write(AnsiNum, RetCnt)
362       Выходит из ближайшего цикла или switch — break;
365     Ветка 'z'
366     Ветка 'Z'
368       Если (Src[1] == 0)
370         Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc] in FGenericWidePlatformString::GetVarArgs() [%s]\n.", Src[0], Fmt)
371         Операция — Src++
372         Выходит из ближайшего цикла или switch — break;
375       Обновляет Src операцией += с 2
377       Объявляет — size_t Val = va_arg(ArgPtr, size_t);
379       Объявляет — ANSICHAR AnsiNum[64];
380       Объявляет — ANSICHAR FmtBuf[30];
383       Записывает в FieldLen значение FMath::Min(static_cast<int>(sizeof(AnsiNum)) - 1, FieldLen)
386       Объявляет — int CpyIdx = 0;
387       Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
389         Если (LIKELY(*Percent != '*'))
391           Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
392           Операция — ++CpyIdx
394         Иначе
396           Вызывает snprintf(&FmtBuf[CpyIdx], sizeof(FmtBuf) - CpyIdx, "%d", FieldLen)
397           Цикл с условием — while (CpyIdx < UE_ARRAY_COUNT(FmtBuf) && FmtBuf[CpyIdx] != 0)
399             Операция — ++CpyIdx
402         Операция — ++Percent
404       Записывает в FmtBuf[CpyIdx] значение 0
406       Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
407       Если (RetCnt < 0)
409         Возвращает -1
411       Вызывает DestIter.Write(AnsiNum, RetCnt)
412       Выходит из ближайшего цикла или switch — break;
415     Ветка 'p'
417       Операция — Src++
418       Объявляет — void* Val = va_arg(ArgPtr, void*);
419       Объявляет — ANSICHAR AnsiNum[30];
420       Объявляет — ANSICHAR FmtBuf[30];
423       Объявляет — int CpyIdx = 0;
424       Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
426         Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
427         Операция — Percent++
428         Операция — CpyIdx++
430       Записывает в FmtBuf[CpyIdx] значение 0
432       Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
433       Если (RetCnt < 0)
435         Возвращает -1
437       Вызывает DestIter.Write(AnsiNum, RetCnt)
438       Выходит из ближайшего цикла или switch — break;
441     Ветка 'l'
442     Ветка 'I'
443     Ветка 'h'
445       Объявляет — int RemainingSize = FPlatformString::Strlen(Src);
447       Если (RemainingSize < 2)
449         Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Fmt)
450         Операция — Src++
451         Выходит из ближайшего цикла или switch — break;
455       Если ((Src[0] == 'l' || Src[0] == 'h') && CharIsIntegerFormatSpecifier(Src[1]))
457         Обновляет Src операцией += с 2
458         Объявляет — long int Val = va_arg(ArgPtr, long int);
459         Объявляет — ANSICHAR AnsiNum[30];
460         Объявляет — ANSICHAR FmtBuf[30];
463         Объявляет — int CpyIdx = 0;
464         Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
466           Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
467           Операция — Percent++
468           Операция — CpyIdx++
470         Записывает в FmtBuf[CpyIdx] значение 0
472         Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
473         Если (RetCnt < 0)
475           Возвращает -1
477         Вызывает DestIter.Write(AnsiNum, RetCnt)
478         Выходит из ближайшего цикла или switch — break;
481       Иначе
481         Если (Src[0] == 'l' && Src[1] == 'f')
483           Обновляет Src операцией += с 2
484           Объявляет — double Val = va_arg(ArgPtr, double);
485           Объявляет — ANSICHAR AnsiNum[340];
486           Объявляет — ANSICHAR FmtBuf[30];
489           Объявляет — int CpyIdx = 0;
490           Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
492             Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
493             Операция — Percent++
494             Операция — CpyIdx++
496           Записывает в FmtBuf[CpyIdx] значение 0
498           Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
499           Если (RetCnt < 0)
501             Возвращает -1
503           Вызывает DestIter.Write(AnsiNum, RetCnt)
504           Выходит из ближайшего цикла или switch — break;
508       Если (RemainingSize < 3)
510         Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Fmt)
511         Операция — Src++
512         Выходит из ближайшего цикла или switch — break;
516       Если (Src[0] == 'h')
518         Если (Src[1] != 'h' || !CharIsIntegerFormatSpecifier(Src[2]))
520           Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Src[2], Fmt)
521           Операция — Src++
522           Выходит из ближайшего цикла или switch — break;
524         Обновляет Src операцией += с 3
525         Объявляет — int Val = va_arg(ArgPtr, int);
526         Объявляет — ANSICHAR AnsiNum[8];
527         Объявляет — ANSICHAR FmtBuf[30];
530         Объявляет — int CpyIdx = 0;
531         Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
533           Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
534           Операция — Percent++
535           Операция — CpyIdx++
537         Записывает в FmtBuf[CpyIdx] значение 0
539         Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
540         Если (RetCnt < 0)
542           Возвращает -1
544         Вызывает DestIter.Write(AnsiNum, RetCnt)
545         Выходит из ближайшего цикла или switch — break;
547       Иначе
547         Если (Src[0] == 'l')
549           Если (Src[1] != 'l' || !CharIsIntegerFormatSpecifier(Src[2]))
551             Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Src[2], Fmt)
552             Операция — Src++
553             Выходит из ближайшего цикла или switch — break;
556         Иначе
556           Если (Src[0] == 'I')
558             Если (RemainingSize < 4)
560               Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Src[2], Fmt)
561               Операция — Src++
562               Выходит из ближайшего цикла или switch — break;
564             Иначе
564               Если (Src[1] != '6' || Src[2] != '4' || !CharIsIntegerFormatSpecifier(Src[3]))
566                 Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Src[2], Src[3], Fmt)
567                 Операция — Src++
568                 Выходит из ближайшего цикла или switch — break;
571           Иначе
573             Вызывает LogUnrecognizedFormatCharacters("Unknown percent [%lc%lc%lc] in FGenericPlatformString::GetVarArgs() [%s]\n.", Src[0], Src[1], Src[2], Fmt)
574             Операция — Src++
575             Выходит из ближайшего цикла или switch — break;
579       Объявляет — unsigned long long Val = va_arg(ArgPtr, unsigned long long);
580       Объявляет — ANSICHAR AnsiNum[60];
581       Объявляет — ANSICHAR FmtBuf[30];
583       Объявляет — int CpyIdx;
584       Если (Src[0] == 'I')
587         Обновляет Src операцией += с 4
588         Обновляет Percent операцией += с 4
589         Записывает в CpyIdx значение 3
590         Записывает в FmtBuf[0] значение '%'
591         Записывает в FmtBuf[1] значение 'l'
592         Записывает в FmtBuf[2] значение 'l'
594       Иначе
596         Обновляет Src операцией += с 3
597         Записывает в CpyIdx значение 0
600       Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
602         Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
603         Операция — Percent++
604         Операция — CpyIdx++
606       Записывает в FmtBuf[CpyIdx] значение 0
608       Объявляет — int RetCnt = snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val);
609       Если (RetCnt < 0)
611         Возвращает -1
613       Вызывает DestIter.Write(AnsiNum, RetCnt)
614       Выходит из ближайшего цикла или switch — break;
617     Ветка 'f'
618     Ветка 'e'
619     Ветка 'g'
621       Операция — Src++
622       Объявляет — double Val = va_arg(ArgPtr, double);
623       Объявляет — ANSICHAR AnsiNum[340];
624       Объявляет — ANSICHAR FmtBuf[30];
627       Объявляет — int CpyIdx = 0;
628       Цикл с условием — while (Percent < Src && CpyIdx < UE_ARRAY_COUNT(FmtBuf))
630         Записывает в FmtBuf[CpyIdx] значение (ANSICHAR)*Percent
631         Операция — Percent++
632         Операция — CpyIdx++
634       Записывает в FmtBuf[CpyIdx] значение 0
636       Объявляет — int RetCnt;
637       Если (bVariablePrecision)
639         Записывает в RetCnt значение snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, PrecisionLen, Val)
641       Иначе
643         Записывает в RetCnt значение snprintf(AnsiNum, sizeof(AnsiNum), FmtBuf, Val)
645       Если (RetCnt >= UE_ARRAY_COUNT(AnsiNum))
648         Записывает в AnsiNum[UE_ARRAY_COUNT(AnsiNum) - 1] значение '\0'
649         Вызывает checkf(0, TEXT("Attempting to read past the size our buffer. Buffer Size: %" SIZE_T_FMT " Size to read: %d. Current contents: '%s'\n"), UE_ARRAY_COUNT(AnsiNum), RetCnt, UTF8_TO_TCHAR(AnsiNum))
651       Если (RetCnt < 0)
653         Возвращает -1
655       Вызывает DestIter.Write(AnsiNum, RetCnt)
656       Выходит из ближайшего цикла или switch — break;
659     Ветка 's'
661       Если (bIsNarrowString)
663         Вызывает ProcessStringArg<ANSICHAR>(DestIter, Src, FieldLen, PrecisionLen, ArgPtr)
665       Иначе
667         Вызывает ProcessStringArg<TCHAR>(DestIter, Src, FieldLen, PrecisionLen, ArgPtr)
669       Выходит из ближайшего цикла или switch — break;
672     Ветка 'S'
675       Операция — using OtherCharType = std::conditional_t<std::is_same_v<CharType, ANSICHAR>, WIDECHAR, ANSICHAR>;
676       Вызывает ProcessStringArg<OtherCharType>(DestIter, Src, FieldLen, PrecisionLen, ArgPtr)
677       Выходит из ближайшего цикла или switch — break;
680     Ветка default
681       Вызывает printf("Unknown percent [%%%c] in FGenericPlatformString::GetVarArgs().\n", *Src)
682       Операция — Src++
683       Выходит из ближайшего цикла или switch — break;
687 Объявляет — int32 Result = DestIter.GetNumCharsWritten();
688 Возвращает Result
```

<a id="sym-1191560"></a>

## UE::Core::Private::TCountingOutputIterator::TCountingOutputIterator

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 700 · function

```
UE::Core::Private::TCountingOutputIterator::TCountingOutputIterator()
```

AST · строки 700–703

```
701 Инициализирует — : Counter(0)
702 Пустое тело функции.
```

<a id="sym-1191561"></a>

## UE::Core::Private::TCountingOutputIterator::operator *

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 705 · function

```
const TCountingOutputIterator & UE::Core::Private::TCountingOutputIterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 705–705

```
705 Возвращает *this
```

<a id="sym-1191562"></a>

## UE::Core::Private::TCountingOutputIterator::operator ++

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 706 · function

```
const TCountingOutputIterator & UE::Core::Private::TCountingOutputIterator::operator ++()
```

Границы Ctags · строки 706–706

```
706 Операция — ++Counter
706 Возвращает *this
```

<a id="sym-1191563"></a>

## UE::Core::Private::TCountingOutputIterator::operator ++

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 707 · function

```
const TCountingOutputIterator & UE::Core::Private::TCountingOutputIterator::operator ++(int)
```

Границы Ctags · строки 707–707

```
707 Операция — ++Counter
707 Возвращает *this
```

<a id="sym-1191564"></a>

## UE::Core::Private::TCountingOutputIterator::operator +=

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 708 · function

```
const TCountingOutputIterator & UE::Core::Private::TCountingOutputIterator::operator +=(const int32 Amount)
```

Границы Ctags · строки 708–708

```
708 Обновляет Counter операцией += с Amount
708 Возвращает *this
```

<a id="sym-1191565"></a>

## UE::Core::Private::TCountingOutputIterator::operator =

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 710 · function

```
const DestType & UE::Core::Private::TCountingOutputIterator::operator =(const DestType & Val) const
```

Границы Ctags · строки 710–713

```
712 Возвращает Val
```

<a id="sym-1191566"></a>

## UE::Core::Private::operator -

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 715 · function

```
int32 UE::Core::Private::operator -(TCountingOutputIterator Lhs,TCountingOutputIterator Rhs)
```

AST · строки 715–718

```
717 Возвращает Lhs.Counter - Rhs.Counter
```

<a id="sym-1191567"></a>

## UE::Core::Private::TCountingOutputIterator::GetCount

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 720 · function

```
int32 UE::Core::Private::TCountingOutputIterator::GetCount() const
```

AST · строки 720–720

```
720 Возвращает Counter
```

<a id="sym-1191568"></a>

## UE::Core::Private::IsValidCodepoint

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 727 · function

```
bool UE::Core::Private::IsValidCodepoint(const uint32 Codepoint)
```

AST · строки 727–735

```
729 Если ((Codepoint > 0x10FFFF) || // No Unicode codepoints above 10FFFFh, (for now!) (Codepoint == 0xFFFE) || (Codepoint == 0xFFFF))
732   Возвращает false
734 Возвращает true
```

<a id="sym-1191569"></a>

## UE::Core::Private::IsSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 738 · function

```
bool UE::Core::Private::IsSurrogate(const uint32 Codepoint)
```

AST · строки 738–741

```
740 Возвращает (Codepoint & 0xFFFFF800) == 0xD800
```

<a id="sym-1191570"></a>

## UE::Core::Private::IsHighSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 744 · function

```
bool UE::Core::Private::IsHighSurrogate(const uint32 Codepoint)
```

AST · строки 744–747

```
746 Возвращает (Codepoint & 0xFFFFFC00) == 0xD800
```

<a id="sym-1191571"></a>

## UE::Core::Private::IsLowSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 750 · function

```
bool UE::Core::Private::IsLowSurrogate(const uint32 Codepoint)
```

AST · строки 750–753

```
752 Возвращает (Codepoint & 0xFFFFFC00) == 0xDC00
```

<a id="sym-1191572"></a>

## UE::Core::Private::EncodeSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 755 · function

```
uint32 UE::Core::Private::EncodeSurrogate(const uint16 HighSurrogate,const uint16 LowSurrogate)
```

AST · строки 755–758

```
757 Возвращает ((HighSurrogate - HIGH_SURROGATE_START_CODEPOINT) << 10) + (LowSurrogate - LOW_SURROGATE_START_CODEPOINT) + 0x10000
```

<a id="sym-1191573"></a>

## UE::Core::Private::DecodeSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 760 · function

```
void UE::Core::Private::DecodeSurrogate(const uint32 Codepoint,uint16 & OutHighSurrogate,uint16 & OutLowSurrogate)
```

AST · строки 760–765

```
762 Объявляет — const uint32 TmpCodepoint = Codepoint - 0x10000;
763 Записывает в OutHighSurrogate значение (uint16)((TmpCodepoint >> 10) + HIGH_SURROGATE_START_CODEPOINT)
764 Записывает в OutLowSurrogate значение (TmpCodepoint & 0x3FF) + LOW_SURROGATE_START_CODEPOINT
```

<a id="sym-1191574"></a>

## UE::Core::Private::IsEncodedSurrogate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 768 · function

```
bool UE::Core::Private::IsEncodedSurrogate(const uint32 Codepoint)
```

AST · строки 768–771

```
770 Возвращает Codepoint >= ENCODED_SURROGATE_START_CODEPOINT && Codepoint <= ENCODED_SURROGATE_END_CODEPOINT
```

<a id="sym-1191575"></a>

## UE::Core::Private::WriteCodepointToBuffer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 782 · function

```
bool UE::Core::Private::WriteCodepointToBuffer(uint32 Codepoint,BufferType & OutputIterator,int32 & OutputIteratorByteSizeRemaining)
```

AST · строки 782–847

```
785 Если (OutputIteratorByteSizeRemaining == 0)
787   Возвращает false
790 Если (!IsValidCodepoint(Codepoint))
792   Записывает в Codepoint значение (uint32)UNICODE_BOGUS_CHAR_CODEPOINT
794 Иначе
794   Если (IsSurrogate(Codepoint))
796     Записывает в Codepoint значение (uint32)UNICODE_BOGUS_CHAR_CODEPOINT
800 Если (Codepoint < 0x80)
802   Записывает в *OutputIterator++ значение (UTF8CHAR)Codepoint
804   Обновляет OutputIteratorByteSizeRemaining операцией -= с 1
806 Иначе
806   Если (Codepoint < 0x800)
808     Если (OutputIteratorByteSizeRemaining < 2)
810       Возвращает false
813     Записывает в *OutputIterator++ значение (UTF8CHAR)((Codepoint >> 6) | 128 | 64)
814     Записывает в *OutputIterator++ значение (UTF8CHAR)((Codepoint & 0x3F) | 128)
816     Обновляет OutputIteratorByteSizeRemaining операцией -= с 2
818   Иначе
818     Если (Codepoint < 0x10000)
820       Если (OutputIteratorByteSizeRemaining < 3)
822         Возвращает false
825       Записывает в *OutputIterator++ значение (UTF8CHAR)( (Codepoint >> 12) | 128 | 64 | 32)
826       Записывает в *OutputIterator++ значение (UTF8CHAR)(((Codepoint >> 6) & 0x3F) | 128)
827       Записывает в *OutputIterator++ значение (UTF8CHAR)( (Codepoint & 0x3F) | 128)
829       Обновляет OutputIteratorByteSizeRemaining операцией -= с 3
831     Иначе
833       Если (OutputIteratorByteSizeRemaining < 4)
835         Возвращает false
838       Записывает в *OutputIterator++ значение (UTF8CHAR)( (Codepoint >> 18) | 128 | 64 | 32 | 16)
839       Записывает в *OutputIterator++ значение (UTF8CHAR)(((Codepoint >> 12) & 0x3F) | 128)
840       Записывает в *OutputIterator++ значение (UTF8CHAR)(((Codepoint >> 6 ) & 0x3F) | 128)
841       Записывает в *OutputIterator++ значение (UTF8CHAR)( (Codepoint & 0x3F) | 128)
843       Обновляет OutputIteratorByteSizeRemaining операцией -= с 4
846 Возвращает true
```

<a id="sym-1191576"></a>

## UE::Core::Private::FNullTerminal::FNullTerminal

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 851 · prototype

```
UE::Core::Private::FNullTerminal::FNullTerminal()
```

Явное объявление · строки 851–851

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1191577"></a>

## UE::Core::Private::IsRangeEmpty

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 855 · function

```
bool UE::Core::Private::IsRangeEmpty(Pointer & Ptr,int32 & Len)
```

Результат определяет оператор <= для левого операнда Len и правого операнда 0.

AST · строки 855–858

```
857 Возвращает Len <= 0
```

<a id="sym-1191578"></a>

## UE::Core::Private::IsRangeEmpty

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 861 · function

```
bool UE::Core::Private::IsRangeEmpty(Pointer & Ptr,FNullTerminal)
```

AST · строки 861–864

```
863 Возвращает *Ptr == '\0'
```

<a id="sym-1191579"></a>

## UE::Core::Private::PopFront

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 867 · function

```
void UE::Core::Private::PopFront(Pointer & Ptr,int32 & Len)
```

AST · строки 867–872

```
869 Вызывает checkfSlow(Len > 0, TEXT("Trying to pop past end end of the range"))
870 Операция — ++Ptr
871 Операция — --Len
```

<a id="sym-1191580"></a>

## UE::Core::Private::PopFront

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 875 · function

```
void UE::Core::Private::PopFront(Pointer & Ptr,FNullTerminal)
```

AST · строки 875–879

```
877 Вызывает checkfSlow(*Ptr != '\0', TEXT("Trying to pop the null terminator of the string"))
878 Операция — ++Ptr
```

<a id="sym-1191581"></a>

## UE::Core::Private::ConvertToUTF8

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 882 · function

```
int32 UE::Core::Private::ConvertToUTF8(DestBufferType & Dest,int32 DestLen,const FromType * Source,SourceEndType SourceEnd)
```

AST · строки 882–955

```
884 Операция — using UnsignedFromType = std::make_unsigned_t<FromType>;
886 Если (sizeof(FromType) == 4)
888   Объявляет — DestBufferType DestStartingPosition = Dest;
890   Цикл — for (;;)
892     Если (IsRangeEmpty(Source, SourceEnd))
894       Возвращает UE_PTRDIFF_TO_INT32(Dest - DestStartingPosition)
897     Объявляет — uint32 Codepoint = (uint32)(UnsignedFromType)*Source;
898     Если (!WriteCodepointToBuffer(Codepoint, Dest, DestLen))
901       Возвращает -1
904     Вызывает PopFront(Source, SourceEnd)
907 Иначе
909   Объявляет — DestBufferType DestStartingPosition = Dest;
911   Цикл — for (;;)
913     Если (IsRangeEmpty(Source, SourceEnd))
915       Возвращает UE_PTRDIFF_TO_INT32(Dest - DestStartingPosition)
918     Объявляет — uint32 Codepoint = (uint32)(UnsignedFromType)*Source;
919     Вызывает PopFront(Source, SourceEnd)
922     Если (IsHighSurrogate(Codepoint))
924       Если (IsRangeEmpty(Source, SourceEnd))
927         Если (!WriteCodepointToBuffer(Codepoint, Dest, DestLen))
930           Возвращает -1
933         Возвращает UE_PTRDIFF_TO_INT32(Dest - DestStartingPosition)
937       Объявляет — uint32 NextCodepoint = (uint32)(UnsignedFromType)*Source;
941       Если (IsLowSurrogate(NextCodepoint))
943         Записывает в Codepoint значение EncodeSurrogate((uint16)Codepoint, (uint16)NextCodepoint)
944         Вызывает PopFront(Source, SourceEnd)
948     Если (!WriteCodepointToBuffer(Codepoint, Dest, DestLen))
951       Возвращает -1
```

<a id="sym-1191582"></a>

## UE::Core::Private::ReadTrailingOctet

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 958 · function

```
bool UE::Core::Private::ReadTrailingOctet(uint32 & OutOctet,const UTF8CHAR * & Ptr,SourceEndType & SourceEnd)
```

AST · строки 958–978

```
961 Если (IsRangeEmpty(Ptr, SourceEnd))
963   Возвращает false
966 Объявляет — uint32 Octet = (uint32)(uint8)*Ptr;
970 Если ((Octet & 192) != 128)
972   Возвращает false
975 Вызывает PopFront(Ptr, SourceEnd)
976 Записывает в OutOctet значение Octet
977 Возвращает true
```

<a id="sym-1191583"></a>

## UE::Core::Private::CodepointFromUtf8

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 981 · function

```
uint32 UE::Core::Private::CodepointFromUtf8(const UTF8CHAR * & SourceString,SourceEndType & SourceEnd)
```

AST · строки 981–1085

```
983 Вызывает checkSlow(!IsRangeEmpty(SourceString, SourceEnd))
985 Объявляет — uint32 Octet = (uint32)(uint8)*SourceString;
986 Вызывает PopFront(SourceString, SourceEnd)
988 Если (Octet < 128)
990   Возвращает Octet
993 Если (Octet < 192)
999   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1002 Объявляет — uint32 Octet2;
1003 Если (!ReadTrailingOctet(Octet2, SourceString, SourceEnd))
1005   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1008 Если (Octet < 224)
1010   Объявляет — uint32 Codepoint = ((Octet - 192) << 6) | (Octet2 - 128);
1011   Если (Codepoint < 0x80 || Codepoint > 0x7FF)
1013     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1017   Возвращает Codepoint
1020 Объявляет — uint32 Octet3;
1021 Если (!ReadTrailingOctet(Octet3, SourceString, SourceEnd))
1023   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1026 Если (Octet < 240)
1028   Объявляет — uint32 Codepoint = ((Octet - 224) << 12) | ((Octet2 - 128) << 6) | (Octet3 - 128);
1031   Если (Codepoint < 0x800 || Codepoint > 0xFFFD || IsSurrogate(Codepoint))
1033     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1037   Возвращает Codepoint
1040 Объявляет — uint32 Octet4;
1041 Если (!ReadTrailingOctet(Octet4, SourceString, SourceEnd))
1043   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1046 Если (Octet < 248)
1048   Обновляет Octet операцией -= с (128+64+32+16)
1050   Объявляет — uint32 Codepoint = (Octet << 18) | ((Octet2 - 128) << 12) | ((Octet3 - 128) << 6) | (Octet4 - 128);
1051   Если (Codepoint < 0x10000 || Codepoint > 0x10FFFF)
1053     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1057   Возвращает Codepoint
1060 Объявляет — uint32 Octet5;
1061 Если (!ReadTrailingOctet(Octet5, SourceString, SourceEnd))
1063   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1070 Если (Octet < 252)
1073   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1078 Объявляет — uint32 Octet6;
1079 Если (!ReadTrailingOctet(Octet6, SourceString, SourceEnd))
1081   Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
1084 Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
```

<a id="sym-1191584"></a>

## UE::Core::Private::ConvertFromUTF8

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1091 · function

```
int32 UE::Core::Private::ConvertFromUTF8(DestBufferType & ConvertedBuffer,int32 DestLen,const UTF8CHAR * Source,SourceEndType SourceEnd)
```

AST · строки 1091–1185

```
1093 Вызывает check(DestLen >= 0)
1095 Объявляет — DestBufferType DestStartingPosition = ConvertedBuffer;
1097 Объявляет — const uint64 ExtendedCharMask = 0x8080808080808080;
1098 Цикл с условием — while (!IsRangeEmpty(Source, SourceEnd))
1100   Если (DestLen == 0)
1102     Возвращает -1
1108   Если (std::is_integral_v<SourceEndType>)
1110     Если (IsAligned(Source, 8))
1113       Цикл с условием — while (SourceEnd >= 8 && DestLen >= 8)
1116         Если ((*(const uint64*)Source) & ExtendedCharMask)
1119           Выходит из ближайшего цикла или switch — break;
1126         Цикл — for (int32 Index = 0; Index < 8; ++Index)
1128           Записывает в *(ConvertedBuffer++) значение (DestType)(uint8)*(Source++)
1130         Обновляет SourceEnd операцией -= с 8
1131         Обновляет DestLen операцией -= с 8
1137   Цикл с условием — while (!IsRangeEmpty(Source, SourceEnd) && DestLen > 0)
1140     Объявляет — uint32 Codepoint = CodepointFromUtf8(Source, SourceEnd);
1142     Если (sizeof(DestType) != 4)
1145       Если (IsEncodedSurrogate(Codepoint))
1148         Если (DestLen >= 2)
1150           Объявляет — uint16 HighSurrogate = 0;
1151           Объявляет — uint16 LowSurrogate = 0;
1152           Вызывает DecodeSurrogate(Codepoint, HighSurrogate, LowSurrogate)
1154           Записывает в *(ConvertedBuffer++) значение (DestType)HighSurrogate
1155           Записывает в *(ConvertedBuffer++) значение (DestType)LowSurrogate
1156           Обновляет DestLen операцией -= с 2
1157           Переходит к следующей итерации — continue;
1161         Записывает в Codepoint значение (uint32)UNICODE_BOGUS_CHAR_CODEPOINT
1163       Иначе
1163         Если (Codepoint > ENCODED_SURROGATE_END_CODEPOINT)
1166           Записывает в Codepoint значение (uint32)UNICODE_BOGUS_CHAR_CODEPOINT
1170     Записывает в *(ConvertedBuffer++) значение (DestType)Codepoint
1171     Операция — --DestLen
1173     Если (std::is_integral_v<SourceEndType>)
1176       Если (Codepoint < 128 && IsAligned(Source, 8))
1178         Выходит из ближайшего цикла или switch — break;
1184 Возвращает UE_PTRDIFF_TO_INT32(ConvertedBuffer - DestStartingPosition)
```

<a id="sym-1191585"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1192 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const WIDECHAR * Source)
```

AST · строки 1192–1197

```
1194 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1195 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, FNullTerminal{});
1196 Возвращает Result
```

<a id="sym-1191586"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1198 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const WIDECHAR * Source,int32 SourceLen)
```

AST · строки 1198–1203

```
1200 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1201 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, SourceLen);
1202 Возвращает Result
```

<a id="sym-1191587"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1204 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const UCS2CHAR * Source)
```

AST · строки 1204–1209

```
1206 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1207 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, FNullTerminal{});
1208 Возвращает Result
```

<a id="sym-1191588"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1210 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const UCS2CHAR * Source,int32 SourceLen)
```

AST · строки 1210–1215

```
1212 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1213 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, SourceLen);
1214 Возвращает Result
```

<a id="sym-1191589"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1216 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const UTF32CHAR * Source)
```

AST · строки 1216–1221

```
1218 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1219 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, FNullTerminal{});
1220 Возвращает Result
```

<a id="sym-1191590"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1222 · function

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR *,const UTF32CHAR * Source,int32 SourceLen)
```

AST · строки 1222–1227

```
1224 Объявляет — TCountingOutputIterator<UTF8CHAR> Dest;
1225 Объявляет — int32 Result = ConvertToUTF8(Dest, INT32_MAX, Source, SourceLen);
1226 Возвращает Result
```

<a id="sym-1191591"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1228 · function

```
int32 UE::Core::Private::GetConvertedLength(const ANSICHAR *,const UTF8CHAR * Source)
```

AST · строки 1228–1233

```
1230 Объявляет — TCountingOutputIterator<ANSICHAR> Dest;
1231 Объявляет — int32 Result = ConvertFromUTF8<ANSICHAR>(Dest, INT32_MAX, Source, FNullTerminal{});
1232 Возвращает Result
```

<a id="sym-1191592"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1234 · function

```
int32 UE::Core::Private::GetConvertedLength(const ANSICHAR *,const UTF8CHAR * Source,int32 SourceLen)
```

AST · строки 1234–1239

```
1236 Объявляет — TCountingOutputIterator<ANSICHAR> Dest;
1237 Объявляет — int32 Result = ConvertFromUTF8<ANSICHAR>(Dest, INT32_MAX, Source, SourceLen);
1238 Возвращает Result
```

<a id="sym-1191593"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1240 · function

```
int32 UE::Core::Private::GetConvertedLength(const WIDECHAR *,const UTF8CHAR * Source)
```

AST · строки 1240–1245

```
1242 Объявляет — TCountingOutputIterator<WIDECHAR> Dest;
1243 Объявляет — int32 Result = ConvertFromUTF8<WIDECHAR>(Dest, INT32_MAX, Source, FNullTerminal{});
1244 Возвращает Result
```

<a id="sym-1191594"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1246 · function

```
int32 UE::Core::Private::GetConvertedLength(const WIDECHAR *,const UTF8CHAR * Source,int32 SourceLen)
```

AST · строки 1246–1251

```
1248 Объявляет — TCountingOutputIterator<WIDECHAR> Dest;
1249 Объявляет — int32 Result = ConvertFromUTF8<WIDECHAR>(Dest, INT32_MAX, Source, SourceLen);
1250 Возвращает Result
```

<a id="sym-1191595"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1252 · function

```
int32 UE::Core::Private::GetConvertedLength(const UCS2CHAR *,const UTF8CHAR * Source)
```

AST · строки 1252–1257

```
1254 Объявляет — TCountingOutputIterator<UCS2CHAR> Dest;
1255 Объявляет — int32 Result = ConvertFromUTF8<UCS2CHAR>(Dest, INT32_MAX, Source, FNullTerminal{});
1256 Возвращает Result
```

<a id="sym-1191596"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1258 · function

```
int32 UE::Core::Private::GetConvertedLength(const UCS2CHAR *,const UTF8CHAR * Source,int32 SourceLen)
```

AST · строки 1258–1263

```
1260 Объявляет — TCountingOutputIterator<UCS2CHAR> Dest;
1261 Объявляет — int32 Result = ConvertFromUTF8<UCS2CHAR>(Dest, INT32_MAX, Source, SourceLen);
1262 Возвращает Result
```

<a id="sym-1191597"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1265 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const WIDECHAR * Src)
```

AST · строки 1265–1272

```
1267 Если (ConvertToUTF8(Dest, DestLen, Src, FNullTerminal{}) == -1)
1269   Возвращает nullptr
1271 Возвращает Dest
```

<a id="sym-1191598"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1273 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const WIDECHAR * Src,int32 SrcLen)
```

AST · строки 1273–1280

```
1275 Если (ConvertToUTF8(Dest, DestLen, Src, SrcLen) == -1)
1277   Возвращает nullptr
1279 Возвращает Dest
```

<a id="sym-1191599"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1281 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UCS2CHAR * Src)
```

AST · строки 1281–1288

```
1283 Если (ConvertToUTF8(Dest, DestLen, Src, FNullTerminal{}) == -1)
1285   Возвращает nullptr
1287 Возвращает Dest
```

<a id="sym-1191600"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1289 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UCS2CHAR * Src,int32 SrcLen)
```

AST · строки 1289–1296

```
1291 Если (ConvertToUTF8(Dest, DestLen, Src, SrcLen) == -1)
1293   Возвращает nullptr
1295 Возвращает Dest
```

<a id="sym-1191601"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1297 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UTF32CHAR * Src)
```

AST · строки 1297–1304

```
1299 Если (ConvertToUTF8(Dest, DestLen, Src, FNullTerminal{}) == -1)
1301   Возвращает nullptr
1303 Возвращает Dest
```

<a id="sym-1191602"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1305 · function

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UTF32CHAR * Src,int32 SrcLen)
```

AST · строки 1305–1312

```
1307 Если (ConvertToUTF8(Dest, DestLen, Src, SrcLen) == -1)
1309   Возвращает nullptr
1311 Возвращает Dest
```

<a id="sym-1191603"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1313 · function

```
ANSICHAR * UE::Core::Private::Convert(ANSICHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

AST · строки 1313–1320

```
1315 Если (ConvertFromUTF8<ANSICHAR>(Dest, DestLen, Src, FNullTerminal{}) == -1)
1317   Возвращает nullptr
1319 Возвращает Dest
```

<a id="sym-1191604"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1321 · function

```
ANSICHAR * UE::Core::Private::Convert(ANSICHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

AST · строки 1321–1328

```
1323 Если (ConvertFromUTF8<ANSICHAR>(Dest, DestLen, Src, SrcLen) == -1)
1325   Возвращает nullptr
1327 Возвращает Dest
```

<a id="sym-1191605"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1329 · function

```
WIDECHAR * UE::Core::Private::Convert(WIDECHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

AST · строки 1329–1336

```
1331 Если (ConvertFromUTF8<WIDECHAR>(Dest, DestLen, Src, FNullTerminal{}) == -1)
1333   Возвращает nullptr
1335 Возвращает Dest
```

<a id="sym-1191606"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1337 · function

```
WIDECHAR * UE::Core::Private::Convert(WIDECHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

AST · строки 1337–1344

```
1339 Если (ConvertFromUTF8<WIDECHAR>(Dest, DestLen, Src, SrcLen) == -1)
1341   Возвращает nullptr
1343 Возвращает Dest
```

<a id="sym-1191607"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1345 · function

```
UCS2CHAR * UE::Core::Private::Convert(UCS2CHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

AST · строки 1345–1352

```
1347 Если (ConvertFromUTF8<UCS2CHAR>(Dest, DestLen, Src, FNullTerminal{}) == -1)
1349   Возвращает nullptr
1351 Возвращает Dest
```

<a id="sym-1191608"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1353 · function

```
UCS2CHAR * UE::Core::Private::Convert(UCS2CHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

AST · строки 1353–1360

```
1355 Если (ConvertFromUTF8<UCS2CHAR>(Dest, DestLen, Src, SrcLen) == -1)
1357   Возвращает nullptr
1359 Возвращает Dest
```

<a id="sym-1191609"></a>

## GenericPlatformStringPrivate::StrncmpImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1367 · function

```
int32 GenericPlatformStringPrivate::StrncmpImpl(const CharType1 * String1,const CharType2 * String2,SIZE_T Count)
```

AST · строки 1367–1385

```
1369 Цикл — for (; Count > 0; --Count)
1371   Объявляет — uint32 AsUnsignedChar1 = TChar<CharType1>::ToUnsigned(*String1++);
1372   Объявляет — uint32 AsUnsignedChar2 = TChar<CharType2>::ToUnsigned(*String2++);
1374   Если (AsUnsignedChar1 != AsUnsignedChar2)
1376     Возвращает AsUnsignedChar1 - AsUnsignedChar2
1378   Если (AsUnsignedChar1 == 0)
1380     Возвращает 0
1384 Возвращает 0
```

<a id="sym-1191610"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1389 · function

```
int32 FGenericPlatformString::FormatV(ANSICHAR * Dest,SIZE_T DestSize,const ANSICHAR * Fmt,va_list ArgPtr)
```

Возвращает результат GetVarArgsImpl с аргументами Dest, DestSize, Fmt, ArgPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1392

```
1391 Возвращает GetVarArgsImpl(Dest, DestSize, Fmt, ArgPtr)
```

<a id="sym-1191611"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1394 · function

```
int32 FGenericPlatformString::FormatV(WIDECHAR * Dest,SIZE_T DestSize,const WIDECHAR * Fmt,va_list ArgPtr)
```

Возвращает результат GetVarArgsImpl с аргументами Dest, DestSize, Fmt, ArgPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1394–1397

```
1396 Возвращает GetVarArgsImpl(Dest, DestSize, Fmt, ArgPtr)
```

<a id="sym-1191612"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1399 · function

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1399

```
1399 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191613"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1400 · function

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1400

```
1400 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191614"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1401 · function

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * Str1,const ANSICHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1401

```
1401 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191615"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1402 · function

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * Str1,const WIDECHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1402

```
1402 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191616"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1403 · function

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * Str1,const WIDECHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1403

```
1403 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191617"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1404 · function

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * Str1,const WIDECHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1404–1404

```
1404 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191618"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1405 · function

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * Str1,const UTF8CHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1405

```
1405 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191619"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1406 · function

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * Str1,const UTF8CHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1406

```
1406 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191620"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1407 · function

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * Str1,const UTF8CHAR * Str2,SIZE_T Count)
```

Возвращает результат GenericPlatformStringPrivate::StrncmpImpl с аргументами Str1, Str2, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1407

```
1407 Возвращает GenericPlatformStringPrivate::StrncmpImpl(Str1, Str2, Count)
```

<a id="sym-1191621"></a>

## TestFormatV

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1417 · function

```
void TestFormatV(const ExpectedCharType * Expected,const FormatCharType * Format,...)
```

AST · строки 1417–1450

```
1419 Объявляет — FormatCharType OutputString[OutputSize];
1421 Объявляет — int32 Result;
1423 Объявляет — va_list ArgPtr;
1424 Вызывает va_start(ArgPtr, Format)
1425 Записывает в Result значение FGenericPlatformString::FormatV(OutputString, OutputSize, Format, ArgPtr)
1426 Вызывает va_end(ArgPtr)
1429 Объявляет — TString<ExpectedCharType> ExpectedString(Expected);
1430 Вызывает CAPTURE(ExpectedString)
1431 Вызывает CHECK(ExpectedString.Len() == Result)
1432 Вызывает CHECK(ExpectedString.Left(OutputSize - 1) == TString<ExpectedCharType>(OutputString))
1433 Вызывает CHECK(OutputString[FPlatformMath::Min(Result, OutputSize - 1)] == 0)
1435 Если (!ExpectedString.IsEmpty())
1437   Операция — static_assert(OutputSize > 1);
1438   Записывает в OutputString[0] значение '.'
1439   Записывает в OutputString[1] значение '.'
1441   Объявляет — va_list ArgPtr;
1442   Вызывает va_start(ArgPtr, Format)
1443   Записывает в Result значение FGenericPlatformString::FormatV(OutputString, 1, Format, ArgPtr)
1444   Вызывает va_end(ArgPtr)
1446   Вызывает CHECK(ExpectedString.Len() == Result)
1447   Вызывает CHECK(OutputString[0] == 0)
1448   Вызывает CHECK(OutputString[1] == '.')
```

<a id="sym-1191622"></a>

## TestFormat

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1453 · function

```
int32 TestFormat(CharType * Dest,SIZE_T DestSize,const CharType * Format,...)
```

AST · строки 1453–1460

```
1455 Объявляет — va_list Args;
1456 Вызывает va_start(Args, Format)
1457 Объявляет — int32 Result = FGenericPlatformString::FormatV(Dest, DestSize, Format, Args);
1458 Вызывает va_end(Args)
1459 Возвращает Result
```

<a id="sym-1191623"></a>

## TestGetVarArgs

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1463 · function

```
int32 TestGetVarArgs(CharType * Dest,SIZE_T DestSize,const CharType * Format,...)
```

AST · строки 1463–1470

```
1465 Объявляет — va_list Args;
1466 Вызывает va_start(Args, Format)
1467 Объявляет — int32 Result = FGenericPlatformString::GetVarArgs(Dest, DestSize, Format, Args);
1468 Вызывает va_end(Args)
1469 Возвращает Result
```

<a id="sym-1191624"></a>

## OutputString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1489 · prototype

```
FString OutputString(Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191625"></a>

## OutputString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1523 · prototype

```
FAnsiString OutputString(Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191626"></a>

## FMemory::Memset

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1557 · prototype

```
FMemory::Memset(Output,Sentinel,OutputSize * sizeof (WIDECHAR))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1189.md#sym-1188190) · [строка 24](symbols-1190.md#sym-1189263) · [строка 169](symbols-1192.md#sym-1191081) · [строка 203](symbols-1192.md#sym-1191082)

<a id="sym-1191627"></a>

## CHECK

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1561 · prototype

```
CHECK(CheckAllSentinel (Output))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1191628"></a>

## CHECK

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1564 · prototype

```
CHECK(CheckAllSentinel (Output))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1191629"></a>

## FMemory::Memset

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1569 · prototype

```
FMemory::Memset(Output,Sentinel,OutputSize * sizeof (ANSICHAR))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1189.md#sym-1188190) · [строка 24](symbols-1190.md#sym-1189263) · [строка 169](symbols-1192.md#sym-1191081) · [строка 203](symbols-1192.md#sym-1191082)

<a id="sym-1191630"></a>

## CHECK

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1573 · prototype

```
CHECK(CheckAllSentinel (Output))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1191631"></a>

## CHECK

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformString.cpp, строка 1576 · prototype

```
CHECK(CheckAllSentinel (Output))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1191632"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformSymbolication.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGenericPlatformSymbolication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191633"></a>

## FGenericPlatformSymbolication::LoadSymbolDatabaseForBinary

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformSymbolication.cpp, строка 15 · function

```
bool FGenericPlatformSymbolication::LoadSymbolDatabaseForBinary(FString SourceFolder,FString Binary,FString ModuleSignature,TOptional<FString> Architecture,FGenericPlatformSymbolDatabase & OutDatabase)
```

AST · строки 15–39

```
17 Объявляет — bool bOk = false;
19 Объявляет — FString ModuleName = FPaths::GetBaseFilename(Binary);
20 Объявляет — FString InputFile = (SourceFolder / ModuleName) + TEXT(".udebugsymbols");
21 Если (IFileManager::Get().FileSize(*InputFile) > 0)
23   Объявляет — TArray<uint8> DataBuffer;
24   Если (FFileHelper::LoadFileToArray(DataBuffer, *InputFile))
26     Объявляет — FArchiveLoadCompressedProxy DataArchive(DataBuffer, NAME_Zlib);
27     Операция — DataArchive << OutDatabase
28     Если (!DataArchive.GetError())
30       Если (OutDatabase.Signature == ModuleSignature)
32         Записывает в bOk значение true
38 Возвращает bOk
```

<a id="sym-1191634"></a>

## FGenericPlatformSymbolication::SaveSymbolDatabaseForBinary

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformSymbolication.cpp, строка 41 · function

```
bool FGenericPlatformSymbolication::SaveSymbolDatabaseForBinary(FString TargetFolder,FString Name,FGenericPlatformSymbolDatabase & Database)
```

AST · строки 41–69

```
43 Объявляет — bool bOk = false;
45 Объявляет — FString ModuleName = FPaths::GetBaseFilename(Name);
46 Объявляет — FString OutputFile = (TargetFolder / ModuleName) + TEXT(".udebugsymbols");
48 Объявляет — TArray<uint8> DataBuffer;
49 Объявляет — FArchiveSaveCompressedProxy DataArchive(DataBuffer, NAME_Zlib, COMPRESS_BiasSpeed);
50 Операция — DataArchive << Database
51 Вызывает DataArchive.Flush()
52 Если (!DataArchive.GetError())
54   Если (FFileHelper::SaveArrayToFile(DataBuffer, *OutputFile))
56     Записывает в bOk значение true
58   Иначе
60     Вызывает UE_LOGF( LogGenericPlatformSymbolication, Error, "Unable to write debug symbols to output file." )
63 Иначе
65   Вызывает UE_LOGF( LogGenericPlatformSymbolication, Error, "Unable to serialise debug symbols." )
68 Возвращает bOk
```

<a id="sym-1191635"></a>

## FGenericPlatformSymbolication::SymbolInfoForStrippedSymbol

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformSymbolication.cpp, строка 71 · function

```
bool FGenericPlatformSymbolication::SymbolInfoForStrippedSymbol(FGenericPlatformSymbolDatabase const & Database,uint64 ProgramCounter,uint64 ModuleOffset,FString ModuleSignature,FProgramCounterSymbolInfo & Info)
```

AST · строки 71–110

```
73 Объявляет — bool bOk = false;
75 Если (Database.Signature == ModuleSignature)
77   Перебор — for(auto Symbol : Database.Symbols)
79     Если ((Symbol.Start <= (ProgramCounter - ModuleOffset)) && ((Symbol.Start + Symbol.Length) >= (ProgramCounter - ModuleOffset)))
81       Вызывает FCStringAnsi::Strncpy(Info.ModuleName, TCHAR_TO_ANSI(*Database.Name), FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
83       Объявляет — FString SymbolName = Database.StringTable[Symbol.NameIdx];
84       Вызывает FCStringAnsi::Strncpy(Info.FunctionName, TCHAR_TO_ANSI(*SymbolName), FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
86       Записывает в Info.ProgramCounter значение ProgramCounter
87       Записывает в Info.OffsetInModule значение Symbol.Start
89       Записывает в Info.LineNumber значение -1
91       Перебор — for(auto SymbolInfo : Symbol.SymbolInfo)
93         Если ((SymbolInfo.Start <= (ProgramCounter - ModuleOffset)) && ((SymbolInfo.Start + SymbolInfo.Length) >= (ProgramCounter - ModuleOffset)))
95           Объявляет — FString Path = Database.StringTable[SymbolInfo.PathIdx];
96           Вызывает FCStringAnsi::Strncpy(Info.Filename, TCHAR_TO_ANSI(*Path), FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
97           Записывает в Info.LineNumber значение SymbolInfo.Line
98           Выходит из ближайшего цикла или switch — break;
102       Записывает в bOk значение true
104       Выходит из ближайшего цикла или switch — break;
109 Возвращает bOk
```

<a id="sym-1191636"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGenericPlatformTime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191637"></a>

## FGenericPlatformTime::InitTiming

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 22 · function

```
double FGenericPlatformTime::InitTiming()
```

AST · строки 22–28

```
25 Записывает в SecondsPerCycle значение 1.0f / 1000000.0f
26 Записывает в SecondsPerCycle64 значение 1.0 / 1000000.0
27 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1191638"></a>

## FGenericPlatformTime::SystemTime

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 30 · function

```
void FGenericPlatformTime::SystemTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

AST · строки 30–49

```
33 Объявляет — struct timeval Time;
34 Вызывает gettimeofday(&Time, NULL)
37 Объявляет — struct tm LocalTime;
38 Вызывает localtime_r(&Time.tv_sec, &LocalTime)
41 Записывает в Year значение LocalTime.tm_year + 1900
42 Записывает в Month значение LocalTime.tm_mon + 1
43 Записывает в DayOfWeek значение LocalTime.tm_wday
44 Записывает в Day значение LocalTime.tm_mday
45 Записывает в Hour значение LocalTime.tm_hour
46 Записывает в Min значение LocalTime.tm_min
47 Записывает в Sec значение LocalTime.tm_sec
48 Записывает в MSec значение Time.tv_usec / 1000
```

<a id="sym-1191639"></a>

## FGenericPlatformTime::UtcTime

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 51 · function

```
void FGenericPlatformTime::UtcTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

AST · строки 51–70

```
54 Объявляет — struct timeval Time;
55 Вызывает gettimeofday(&Time, NULL)
58 Объявляет — struct tm LocalTime;
59 Вызывает gmtime_r(&Time.tv_sec, &LocalTime)
62 Записывает в Year значение LocalTime.tm_year + 1900
63 Записывает в Month значение LocalTime.tm_mon + 1
64 Записывает в DayOfWeek значение LocalTime.tm_wday
65 Записывает в Day значение LocalTime.tm_mday
66 Записывает в Hour значение LocalTime.tm_hour
67 Записывает в Min значение LocalTime.tm_min
68 Записывает в Sec значение LocalTime.tm_sec
69 Записывает в MSec значение Time.tv_usec / 1000
```

<a id="sym-1191640"></a>

## FGenericPlatformTime::StrDate

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 74 · function

```
TCHAR * FGenericPlatformTime::StrDate(TCHAR * Dest,SIZE_T DestSize)
```

AST · строки 74–88

```
76 Объявляет — int32 Year;
77 Объявляет — int32 Month;
78 Объявляет — int32 DayOfWeek;
79 Объявляет — int32 Day;
80 Объявляет — int32 Hour;
81 Объявляет — int32 Min;
82 Объявляет — int32 Sec;
83 Объявляет — int32 MSec;
85 Вызывает FPlatformTime::SystemTime(Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec )
86 Вызывает FCString::Snprintf(Dest, (int32)DestSize, TEXT("%02d/%02d/%02d"), Month, Day, Year % 100)
87 Возвращает Dest
```

<a id="sym-1191641"></a>

## FGenericPlatformTime::StrTime

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 90 · function

```
TCHAR * FGenericPlatformTime::StrTime(TCHAR * Dest,SIZE_T DestSize)
```

AST · строки 90–104

```
92 Объявляет — int32 Year;
93 Объявляет — int32 Month;
94 Объявляет — int32 DayOfWeek;
95 Объявляет — int32 Day;
96 Объявляет — int32 Hour;
97 Объявляет — int32 Min;
98 Объявляет — int32 Sec;
99 Объявляет — int32 MSec;
101 Вызывает FPlatformTime::SystemTime(Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec )
102 Вызывает FCString::Snprintf( Dest, (int32)DestSize, TEXT("%02d:%02d:%02d"), Hour, Min, Sec)
103 Возвращает Dest
```

<a id="sym-1191642"></a>

## FGenericPlatformTime::StrTimestamp

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 106 · function

```
const TCHAR * FGenericPlatformTime::StrTimestamp()
```

AST · строки 106–114

```
108 Объявляет — static thread_local TCHAR Result[1024];
109 Записывает в *Result значение TEXT('\0')
110 Вызывает StrDate( Result, UE_ARRAY_COUNT(Result) )
111 Вызывает FCString::Strcat( Result, TEXT(" ") )
112 Вызывает StrTime( Result + FCString::Strlen(Result), UE_ARRAY_COUNT(Result) - FCString::Strlen(Result) )
113 Возвращает Result
```

<a id="sym-1191643"></a>

## FGenericPlatformTime::PrettyTime

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 121 · function

```
FString FGenericPlatformTime::PrettyTime(double Seconds)
```

AST · строки 121–158

```
123 Если (Seconds < 0.001)
125   Возвращает FString::Printf( TEXT("%d us"), FMath::TruncToInt((float)(Seconds*1000000)) )
127 Иначе
127   Если ( Seconds < 1.0 )
129     Объявляет — int32 Ms = FMath::TruncToInt((float)(Seconds * 1000));
130     Объявляет — int32 Us = FMath::TruncToInt((float)(Seconds * 1000000)) - Ms*1000;
131     Возвращает FString::Printf( TEXT("%d.%03d ms"), Ms, Us )
133   Иначе
133     Если ( Seconds < 10.0 )
135       Объявляет — int32 Sec = FMath::TruncToInt((float)Seconds);
136       Объявляет — int32 Ms = FMath::TruncToInt((float)(Seconds*1000)) - Sec*1000;
137       Возвращает FString::Printf( TEXT("%d.%02d sec"), Sec, Ms/10 )
139     Иначе
139       Если ( Seconds < 60.0 )
141         Объявляет — int32 Sec = FMath::TruncToInt((float)Seconds);
142         Объявляет — int32 Ms = FMath::TruncToInt((float)(Seconds*1000)) - Sec*1000;
143         Возвращает FString::Printf( TEXT("%d.%d sec"), Sec, Ms/100 )
145       Иначе
145         Если ( Seconds < 60.0*60.0 )
147           Объявляет — int32 Min = FMath::TruncToInt((float)(Seconds/60.0));
148           Объявляет — int32 Sec = FMath::TruncToInt((float)Seconds) - Min*60;
149           Возвращает FString::Printf( TEXT("%d:%02d min"), Min, Sec )
151         Иначе
153           Объявляет — int32 Hr = FMath::TruncToInt((float)(Seconds/3600.0));
154           Объявляет — int32 Min = FMath::TruncToInt((float)((Seconds - Hr*3600)/60.0));
155           Объявляет — int32 Sec = FMath::TruncToInt((float)(Seconds - Hr*3600 - Min*60));
156           Возвращает FString::Printf( TEXT("%d:%02d:%02d hours"), Hr, Min, Sec )
```

<a id="sym-1191644"></a>

## FCPUTimeDump::FCPUTimeDump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 164 · function

```
FCPUTimeDump::FCPUTimeDump()
```

AST · строки 164–167

```
165 Инициализирует — : GetCPUTimeDelegate( FTickerDelegate::CreateRaw( this, &FCPUTimeDump::OnAddCPUTime ) ) , CPUTimeDumpDelegate( FTickerDelegate::CreateRaw( this, &FCPUTimeDump::OnCPUTimeDump ) )
167 Пустое тело функции.
```

<a id="sym-1191645"></a>

## FCPUTimeDump::Get

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 170 · function

```
FCPUTimeDump & FCPUTimeDump::Get()
```

Границы Ctags · строки 170–174

```
172 Объявляет — static FCPUTimeDump Singleton;
173 Возвращает Singleton
```

<a id="sym-1191646"></a>

## FCPUTimeDump::ExecuteCommand

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 177 · function

```
void FCPUTimeDump::ExecuteCommand(const TArray<FString> & Args)
```

AST · строки 177–206

```
179 Объявляет — int32 Delay = 0;
180 Если ( Args.Num() == 0 )
182   Записывает в Delay значение 30
184 Иначе
186   Вызывает FParse::Value(*Args[0], TEXT("delay="), Delay)
189 Вызывает FTSTicker::RemoveTicker( GetCPUTimeDelegateHandle )
190 Вызывает FTSTicker::RemoveTicker( CPUTimeDumpDelegateHandle )
191 Вызывает GetCPUTimeDelegateHandle .Reset()
192 Вызывает CPUTimeDumpDelegateHandle.Reset()
194 Если ( Delay == 0 )
196   Вызывает UE_LOGF(LogGenericPlatformTime, Log, "Disabling printing the CPU usage")
198 Иначе
200   Записывает в Delay значение FMath::Clamp( Delay, 10, 300 )
201   Вызывает UE_LOGF(LogGenericPlatformTime, Log, "Delay set to %i second(s), started printing the CPU usage", Delay)
203   Записывает в GetCPUTimeDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker( GetCPUTimeDelegate )
204   Записывает в CPUTimeDumpDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker( CPUTimeDumpDelegate, (float)Delay )
```

<a id="sym-1191647"></a>

## FCPUTimeDump::OnAddCPUTime

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 210 · function

```
bool FCPUTimeDump::OnAddCPUTime(float)
```

AST · строки 210–217

```
212 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCPUTimeDump_OnAddCPUTime)
214 Объявляет — const FCPUTime CPUTime = FPlatformTime::GetCPUTime();
215 Вызывает CPUTimes.Add( CPUTime )
216 Возвращает true
```

<a id="sym-1191648"></a>

## FCPUTimeDump::OnCPUTimeDump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformTime.cpp, строка 220 · function

```
bool FCPUTimeDump::OnCPUTimeDump(float)
```

AST · строки 220–235

```
222 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCPUTimeDump_OnCPUTimeDump)
224 Объявляет — FCPUTime TotalCPUTime(0.0f,0.0f);
225 Объявляет — const int32 NumCPUTimes = CPUTimes.Num();
226 Цикл — for( int32 Nx = 0; Nx < NumCPUTimes; ++Nx )
228   Обновляет TotalCPUTime операцией += с CPUTimes[Nx]
231 Вызывает UE_LOGF(LogGenericPlatformTime, Log, "CPU Time for last %3i frames: %5.1f%% (%5.1f%%)", CPUTimes.Num(), TotalCPUTime.CPUTimePct/(float)NumCPUTimes, TotalCPUTime.CPUTimePctRelative/(float)NumCPUTimes )
232 Вызывает CPUTimes.Reset()
234 Возвращает true
```

<a id="sym-1191649"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStandardPlatformString,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191650"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 19 · function

```
WIDECHAR * FGenericWidePlatformString::Strcpy(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST · строки 19–31

```
21 Объявляет — TCHAR *BufPtr = Dest;
23 Цикл с условием — while (*Src)
25   Записывает в *BufPtr++ значение *Src++
28 Записывает в *BufPtr значение 0
30 Возвращает Dest
```

<a id="sym-1191651"></a>

## FGenericWidePlatformString::Strncpy

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 33 · function

```
WIDECHAR * FGenericWidePlatformString::Strncpy(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T MaxLen)
```

AST · строки 33–67

```
35 Ветка препроцессора — #if DO_CHECK
36   Если (UNLIKELY(MaxLen == 0))
38     Вызывает ReportZeroStrncpySize()
42 Объявляет — TCHAR *BufPtr = Dest;
46 Объявляет — bool bFillWithZero = false;
47 Цикл с условием — while (--MaxLen)
49   Если (bFillWithZero)
51     Записывает в *BufPtr++ значение 0
53   Иначе
55     Если (*Src == 0)
57       Записывает в bFillWithZero значение true
59     Записывает в *BufPtr++ значение *Src++
64 Записывает в *BufPtr значение 0
66 Возвращает Dest
```

<a id="sym-1191652"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 69 · function

```
WIDECHAR * FGenericWidePlatformString::Strcat(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST · строки 69–82

```
71 Если (!*Src)
73   Возвращает Dest
75 Объявляет — TCHAR *NewDest = Dest + Strlen(Dest);
76 Тело цикла — do
78   Записывает в *NewDest++ значение *Src++
76 Условие продолжения — (*Src != 0)
80 Записывает в *NewDest значение 0
81 Возвращает Dest
```

<a id="sym-1191653"></a>

## FGenericWidePlatformString::Strncat

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 84 · function

```
WIDECHAR * FGenericWidePlatformString::Strncat(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T SrcLen)
```

AST · строки 84–99

```
86 Если (!SrcLen || !*Src)
88   Возвращает Dest
90 Объявляет — TCHAR* NewDest = Dest + Strlen(Dest);
91 Объявляет — SIZE_T AppendedCount = 0;
92 Тело цикла — do
94   Записывает в *NewDest++ значение *Src++
95   Операция — ++AppendedCount
92 Условие продолжения — (AppendedCount < SrcLen && *Src)
97 Записывает в *NewDest значение 0
98 Возвращает Dest
```

<a id="sym-1191654"></a>

## FGenericWidePlatformString::Strtoi

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 101 · function

```
int32 FGenericWidePlatformString::Strtoi(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

AST · строки 101–128

```
103 Ветка препроцессора — #if PLATFORM_TCHAR_IS_UTF8CHAR
104   Вызывает unimplemented()
105   Ветка препроцессора — #else
106     Операция — static_assert(sizeof(TCHAR) == 2, "TCHAR is expected to be 16-bit");
109 Если (End == nullptr)
111   Возвращает Strtoi(TCHAR_TO_UTF8(Start), nullptr, Base)
114 Ветка препроцессора — #if UE_BUILD_DEBUG
120 Объявляет — auto Ansi = StringCast<ANSICHAR>(Start);
121 Объявляет — ANSICHAR* AnsiEnd;
122 Объявляет — int32 Result = Strtoi(Ansi.Get(), &AnsiEnd, Base);
125 Записывает в *End значение const_cast<WIDECHAR*>(Start) + (AnsiEnd - Ansi.Get())
127 Возвращает Result
```

<a id="sym-1191655"></a>

## FGenericWidePlatformString::Strtoi64

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 130 · function

```
int64 FGenericWidePlatformString::Strtoi64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

AST · строки 130–157

```
132 Ветка препроцессора — #if PLATFORM_TCHAR_IS_UTF8CHAR
133   Вызывает unimplemented()
134   Ветка препроцессора — #else
135     Операция — static_assert(sizeof(TCHAR) == 2, "TCHAR is expected to be 16-bit");
138 Если (End == nullptr)
140   Возвращает Strtoi64(TCHAR_TO_UTF8(Start), nullptr, Base)
143 Ветка препроцессора — #if UE_BUILD_DEBUG
149 Объявляет — auto Ansi = StringCast<ANSICHAR>(Start);
150 Объявляет — ANSICHAR* AnsiEnd;
151 Объявляет — int64 Result = Strtoi64(Ansi.Get(), &AnsiEnd, Base);
154 Записывает в *End значение const_cast<WIDECHAR*>(Start) + (AnsiEnd - Ansi.Get())
156 Возвращает Result
```

<a id="sym-1191656"></a>

## FGenericWidePlatformString::Strtoui64

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 159 · function

```
uint64 FGenericWidePlatformString::Strtoui64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

AST · строки 159–180

```
161 Если (End == nullptr)
163   Возвращает Strtoui64(TCHAR_TO_UTF8(Start), nullptr, Base)
166 Ветка препроцессора — #if UE_BUILD_DEBUG
172 Объявляет — auto Ansi = StringCast<ANSICHAR>(Start);
173 Объявляет — ANSICHAR* AnsiEnd;
174 Объявляет — uint64 Result = Strtoui64(Ansi.Get(), &AnsiEnd, Base);
177 Записывает в *End значение const_cast<WIDECHAR*>(Start) + (AnsiEnd - Ansi.Get())
179 Возвращает Result
```

<a id="sym-1191657"></a>

## FGenericWidePlatformString::Strtok

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 182 · function

```
WIDECHAR * FGenericWidePlatformString::Strtok(WIDECHAR * StrToken,const WIDECHAR * Delim,WIDECHAR ** Context)
```

AST · строки 182–215

```
184 Вызывает check(Context)
185 Вызывает check(Delim)
187 Объявляет — WIDECHAR* SearchString = StrToken;
188 Если (!SearchString)
190   Вызывает check(*Context)
191   Записывает в SearchString значение *Context
194 Объявляет — WIDECHAR* TokenStart = SearchString;
195 Цикл с условием — while (*TokenStart && Strchr(Delim, *TokenStart))
197   Операция — ++TokenStart
200 Если (*TokenStart == 0)
202   Возвращает nullptr
205 Объявляет — WIDECHAR* TokenEnd = TokenStart;
206 Цикл с условием — while (*TokenEnd && !Strchr(Delim, *TokenEnd))
208   Операция — ++TokenEnd
211 Записывает в *TokenEnd значение 0
212 Записывает в *Context значение TokenEnd + 1
214 Возвращает TokenStart
```

<a id="sym-1191658"></a>

## FGenericWidePlatformString::Atof

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 217 · function

```
float FGenericWidePlatformString::Atof(const WIDECHAR * String)
```

AST · строки 217–220

```
219 Возвращает Atof(TCHAR_TO_UTF8(String))
```

<a id="sym-1191659"></a>

## FGenericWidePlatformString::Atod

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 222 · function

```
double FGenericWidePlatformString::Atod(const WIDECHAR * String)
```

AST · строки 222–225

```
224 Возвращает Atod(TCHAR_TO_UTF8(String))
```

<a id="sym-1191660"></a>

## iswspace

Source/Runtime/Core/Private/GenericPlatform/GenericWidePlatformString.cpp, строка 231 · function

```
int iswspace(wint_t wc)
```

AST · строки 231–240

```
233 Объявляет — static const wchar_t spaces[] = { ' ', '\t', '\n', '\r', 11, 12, 0x0085, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004, 0x2005, 0x2006, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x205f, 0x3000, 0 };
239 Возвращает wc && wcschr(spaces, wc)
```

<a id="sym-1191661"></a>

## UE::Core::Private::OnInvalidAnsiAllocatorNum

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.cpp, строка 6 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidAnsiAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 6–10

```
8 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize FAnsiAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
9 Цикл — for (;;)
9   Операция — ;
```

<a id="sym-1191662"></a>

## FAnsiAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.cpp, строка 12 · function

```
void FAnsiAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Границы Ctags · строки 12–33

```
15 Если (NewMax)
17   Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
20   Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
22     Вызывает UE::Core::Private::OnInvalidAnsiAllocatorNum(NewMax, NumBytesPerElement)
25   Объявляет — void* NewRealloc = ::realloc(Data, NewMax*NumBytesPerElement);
26   Записывает в Data значение (FScriptContainerElement*)NewRealloc
28 Иначе
30   Вызывает ::free(Data)
31   Записывает в Data значение nullptr
```

<a id="sym-1191663"></a>

## UE::Core::Private::OnInvalidAnsiAllocatorNum

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 15 · prototype

```
void UE::Core::Private::OnInvalidAnsiAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 22](symbols-1192.md#sym-1191662)

<a id="sym-1191664"></a>

## FAnsiAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 34 · function

```
FAnsiAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 34–36

```
35 Инициализирует — : Data(nullptr)
36 Пустое тело функции.
```

<a id="sym-1191665"></a>

## FAnsiAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 43 · function

```
void FAnsiAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 43–54

```
45 Вызывает check(this != &Other)
47 Если (Data)
49   Вызывает ::free(Data)
52 Записывает в Data значение Other.Data
53 Записывает в Other.Data значение nullptr
```

<a id="sym-1191666"></a>

## FAnsiAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 57 · function

```
FAnsiAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 57–63

```
59 Если (Data)
61   Вызывает ::free(Data)
```

<a id="sym-1191667"></a>

## FAnsiAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 66 · function

```
FScriptContainerElement * FAnsiAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 66–69

```
68 Возвращает Data
```

<a id="sym-1191668"></a>

## FAnsiAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 70 · prototype

```
void FAnsiAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191662)

<a id="sym-1191669"></a>

## FAnsiAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 71 · function

```
SizeType FAnsiAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, false)
```

<a id="sym-1191670"></a>

## FAnsiAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 75 · function

```
SizeType FAnsiAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-1191671"></a>

## FAnsiAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 79 · function

```
SizeType FAnsiAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-1191672"></a>

## FAnsiAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 84 · function

```
SIZE_T FAnsiAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 84–87

```
86 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1191673"></a>

## FAnsiAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 89 · function

```
bool FAnsiAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 89–92

```
91 Возвращает !!Data
```

<a id="sym-1191674"></a>

## FAnsiAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 94 · function

```
SizeType FAnsiAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 94–97

```
96 Возвращает 0
```

<a id="sym-1191675"></a>

## FAnsiAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 100 · prototype

```
FAnsiAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191676"></a>

## FAnsiAllocator::ForAnyElementType::operator =

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 101 · prototype

```
ForAnyElementType & FAnsiAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191677"></a>

## FAnsiAllocator::ForElementType::ForElementType

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 113 · function

```
FAnsiAllocator::ForElementType::ForElementType()
```

AST · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-1191678"></a>

## FAnsiAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Private/HAL/Allocators/AnsiAllocator.h, строка 116 · function

```
ElementType * FAnsiAllocator::ForElementType::GetAllocation() const
```

AST · строки 116–119

```
118 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1191679"></a>

## FCachedOSPageAllocator::AllocateImpl

Source/Runtime/Core/Private/HAL/Allocators/CachedOSPageAllocator.cpp, строка 11 · function

```
void * FCachedOSPageAllocator::AllocateImpl(SIZE_T Size,uint32 CachedByteLimit,FFreePageBlock * First,FFreePageBlock * Last,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 11–92

```
13 Если (!IsOSAllocation(Size, CachedByteLimit))
15   Если (First != Last)
17     Объявляет — FFreePageBlock* Found = nullptr;
19     Цикл — for (FFreePageBlock* Block = First; Block != Last; ++Block)
22       Если (Block->ByteSize == Size)
24         Записывает в Found значение Block
25         Выходит из ближайшего цикла или switch — break;
46     Если (Found)
48       Объявляет — void* Result = Found->Ptr;
49       Вызывает UE_CLOGF(!Result, LogMemory, Fatal, "OS memory allocation cache has been corrupted!")
50       Обновляет CachedTotal операцией -= с Found->ByteSize
51       Если (Found + 1 != Last)
53         Вызывает FMemory::Memmove(Found, Found + 1, sizeof(FFreePageBlock) * ((Last - Found) - 1))
55       Операция — --FreedPageBlocksNum
56       Возвращает Result
60     Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
61       Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
63     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
64     Объявляет — void* Ptr = FPlatformMemory::BinnedAllocFromOS(Size);
65     Если (Ptr)
67       Возвращает Ptr
72     Цикл — for (FFreePageBlock* Block = First; Block != Last; ++Block)
74       Вызывает FPlatformMemory::BinnedFreeToOS(Block->Ptr, Block->ByteSize)
75       Записывает в Block->Ptr значение nullptr
76       Записывает в Block->ByteSize значение 0
78     Записывает в FreedPageBlocksNum значение 0
79     Записывает в CachedTotal значение 0
83 Объявляет — void* Ret = nullptr;
85 Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
86   Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
88 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
89 Записывает в Ret значение FPlatformMemory::BinnedAllocFromOS(Size)
91 Возвращает Ret
```

<a id="sym-1191680"></a>

## FCachedOSPageAllocator::FreeImpl

Source/Runtime/Core/Private/HAL/Allocators/CachedOSPageAllocator.cpp, строка 94 · function

```
void FCachedOSPageAllocator::FreeImpl(void * Ptr,SIZE_T Size,uint32 NumCacheBlocks,uint32 CachedByteLimit,FFreePageBlock * First,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex,bool ThreadIsTimeCritical)
```

AST · строки 94–129

```
96 Если (IsOSAllocation(Size, CachedByteLimit))
98   Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
99     Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
101   Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
102   Завершает вызов без значения
105 Цикл с условием — while (FreedPageBlocksNum && (FreedPageBlocksNum >= NumCacheBlocks || CachedTotal + Size > CachedByteLimit))
108   Объявляет — void* FreePtr = First->Ptr;
109   Объявляет — SIZE_T FreeSize = First->ByteSize;
110   Обновляет CachedTotal операцией -= с FreeSize
111   Операция — FreedPageBlocksNum--
112   Если (FreedPageBlocksNum)
114     Вызывает FMemory::Memmove(First, First + 1, sizeof(FFreePageBlock) * FreedPageBlocksNum)
117   Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
118     Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
120   Вызывает FPlatformMemory::BinnedFreeToOS(FreePtr, FreeSize)
124 Записывает в First[FreedPageBlocksNum].Ptr значение Ptr
125 Записывает в First[FreedPageBlocksNum].ByteSize значение Size
127 Обновляет CachedTotal операцией += с Size
128 Операция — ++FreedPageBlocksNum
```

<a id="sym-1191681"></a>

## FCachedOSPageAllocator::FreeAllImpl

Source/Runtime/Core/Private/HAL/Allocators/CachedOSPageAllocator.cpp, строка 131 · function

```
void FCachedOSPageAllocator::FreeAllImpl(FFreePageBlock * First,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 131–146

```
133 Цикл с условием — while (FreedPageBlocksNum)
136   Объявляет — void* FreePtr = First->Ptr;
137   Объявляет — SIZE_T FreeSize = First->ByteSize;
138   Обновляет CachedTotal операцией -= с FreeSize
139   Операция — FreedPageBlocksNum--
140   Если (FreedPageBlocksNum)
142     Вызывает FMemory::Memmove(First, First + 1, sizeof(FFreePageBlock)* FreedPageBlocksNum)
144   Вызывает FPlatformMemory::BinnedFreeToOS(FreePtr, FreeSize)
```

<a id="sym-1191682"></a>

## int32

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 18 · prototype

```
static_assert (==3) int32(FMemory::AllocationHints::Max)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1200.md#sym-1199808)

<a id="sym-1191683"></a>

## FCachedOSVeryLargePageAllocator::Init

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 76 · function

```
void FCachedOSVeryLargePageAllocator::Init()
```

AST · строки 76–108

```
78 Записывает в Block значение FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(AddressSpaceToReserve)
79 Записывает в AddressSpaceReserved значение (uintptr_t)Block.GetVirtualPointer()
80 Записывает в AddressSpaceReservedEnd значение AddressSpaceReserved + AddressSpaceToReserve
81 Записывает в AddressSpaceReservedEndSmallPool значение AddressSpaceReserved + (AddressSpaceToReserve / 2)
83 Цикл — for (int i = 0; i < FMemory::AllocationHints::Max; i++)
85   Записывает в FreeLargePagesHead[i] значение nullptr
86   Записывает в UsedLargePagesWithSpaceHead[i] значение nullptr
87   Записывает в UsedLargePagesHead[i] значение nullptr
88   Записывает в EmptyButAvailableLargePagesHead[i] значение nullptr
89   Записывает в EmptyBackStoreCount[i] значение 0
90   Записывает в CommittedLargePagesCount[i] значение 0
92 Цикл — for (int i = 0; i < NumberOfLargePages / 2; i++)
94   Вызывает LargePagesArray[i].Init((void*)((uintptr_t)AddressSpaceReserved + (i * SizeOfLargePage)))
95   Вызывает LargePagesArray[i].LinkHead(FreeLargePagesHead[FMemory::AllocationHints::SmallPool])
98 Цикл — for (int i = NumberOfLargePages / 2; i < NumberOfLargePages; i++)
100   Вызывает LargePagesArray[i].Init((void*)((uintptr_t)AddressSpaceReserved + (i * SizeOfLargePage)))
101   Вызывает LargePagesArray[i].LinkHead(FreeLargePagesHead[FMemory::AllocationHints::Default])
104 Если (!GEnableVeryLargePageAllocator)
106   Записывает в bEnabled значение false
```

<a id="sym-1191684"></a>

## FCachedOSVeryLargePageAllocator::Refresh

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 110 · function

```
void FCachedOSVeryLargePageAllocator::Refresh()
```

AST · строки 110–153

```
112 Если (!bEnabled)
114   Завершает вызов без значения
118 Цикл — for (int i = 0; i < FMemory::AllocationHints::Max; i++)
120   Объявляет — FMemory::AllocationHints AllocationHint = FMemory::AllocationHints(i);
121   Вызывает ShrinkEmptyBackStore(0, AllocationHint)
125 Цикл — for (int32 i = 0; i < FMemory::AllocationHints::Max; i++)
127   Объявляет — FMemory::AllocationHints AllocationHint = FMemory::AllocationHints(i);
129   Объявляет — int32 LargePageCount = CommittedLargePagesCount[AllocationHint] + EmptyBackStoreCount[AllocationHint];
131   Если (LargePageCount < GMaxEmptyBackStoreCount[AllocationHint] && GPreAllocatePools)
134     Цикл — for (; LargePageCount < GMaxEmptyBackStoreCount[AllocationHint]; LargePageCount++)
136       Объявляет — bool bCommitFailure = false;
137       Объявляет — FLargePage* LargePage = AllocNewLargePage(AllocationHint, nullptr, bCommitFailure);
138       Если (!LargePage)
140         Если (bCommitFailure && GDisablePageCachingOnOOM)
143           Записывает в GPreAllocatePools значение false
145         Выходит из ближайшего цикла или switch — break;
147       Вызывает LargePage->LinkHead(EmptyButAvailableLargePagesHead[AllocationHint])
148       Обновляет EmptyBackStoreCount[AllocationHint] операцией += с 1
149       Обновляет ImmediatelyFreeable операцией += с SizeOfLargePage
```

<a id="sym-1191685"></a>

## FCachedOSVeryLargePageAllocator::Allocate

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 155 · function

```
void * FCachedOSVeryLargePageAllocator::Allocate(SIZE_T Size,uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 155–193

```
157 Записывает в Size значение Align(Size, 4096)
159 Объявляет — void* ret = nullptr;
161 Если (bEnabled && Size == SizeOfSubPage)
163   Объявляет — FLargePage* LargePage = GetOrAllocLargePage(AllocationHint, Mutex);
165   Если (LargePage)
167     Записывает в ret значение LargePage->Allocate()
168     Если (ret)
171       Если (LargePage->NumberOfFreeSubPages == 0)
173         Вызывает LargePage->Unlink()
174         Вызывает LargePage->LinkHead(UsedLargePagesHead[AllocationHint])
176       Обновляет CachedFree операцией -= с SizeOfSubPage
178     Иначе
180       Если (AllocationHint == FMemory::AllocationHints::SmallPool)
182         Вызывает UE_CLOGF(!ret, LogMemory, Fatal, "The FCachedOSVeryLargePageAllocator has run out of address space for SmallPool allocations, increase UE_VERYLARGEPAGEALLOCATOR_RESERVED_SIZE_IN_GB for your platform!")
188 Если (ret == nullptr)
190   Записывает в ret значение CachedOSPageAllocator.Allocate(Size, AllocationHint, Mutex)
192 Возвращает ret
```

<a id="sym-1191686"></a>

## FCachedOSVeryLargePageAllocator::GetOrAllocLargePage

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 196 · function

```
FCachedOSVeryLargePageAllocator::FLargePage * FCachedOSVeryLargePageAllocator::GetOrAllocLargePage(uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 196–227

```
199 Объявляет — FLargePage* LargePage = UsedLargePagesWithSpaceHead[AllocationHint];
200 Если (LargePage)
202   Возвращает LargePage
206 Записывает в LargePage значение EmptyButAvailableLargePagesHead[AllocationHint]
207 Если (LargePage)
209   Записывает в LargePage->AllocationHint значение AllocationHint
210   Вызывает LargePage->Unlink()
211   Обновляет EmptyBackStoreCount[AllocationHint] операцией -= с 1
212   Обновляет ImmediatelyFreeable операцией -= с SizeOfLargePage
214 Иначе
217   Объявляет — bool bCommitFailureUnused;
218   Записывает в LargePage значение AllocNewLargePage(AllocationHint, Mutex, bCommitFailureUnused)
222 Если (LargePage)
224   Вызывает LargePage->LinkHead(UsedLargePagesWithSpaceHead[AllocationHint])
226 Возвращает LargePage
```

<a id="sym-1191687"></a>

## FCachedOSVeryLargePageAllocator::AllocNewLargePage

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 229 · function

```
FCachedOSVeryLargePageAllocator::FLargePage * FCachedOSVeryLargePageAllocator::AllocNewLargePage(uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex,bool & bOutCommitFailure)
```

AST с фрагментами · строки 229–274

```
232 Записывает в bOutCommitFailure значение false
233 Если (GMaxCommittedPageCount[AllocationHint] > 0 && CommittedLargePagesCount[AllocationHint] >= GMaxCommittedPageCount[AllocationHint])
235   Возвращает nullptr
238 Объявляет — FLargePage* LargePage = FreeLargePagesHead[AllocationHint];
239 Если (LargePage != nullptr)
241   Записывает в LargePage->AllocationHint значение AllocationHint
242   Вызывает LargePage->Unlink()
244   Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
245     Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
247   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
248   Если (!Block.Commit(LargePage->BaseAddress - AddressSpaceReserved, SizeOfLargePage, false))
250     Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
251       Если (Mutex != nullptr)
253         Объявляет — UE::TUniqueLock Lock(*Mutex);
254         Вызывает LargePage->LinkHead(FreeLargePagesHead[AllocationHint])
256       Фрагмент с неоднозначным синтаксисом — else
259     Вызывает LargePage->LinkHead(FreeLargePagesHead[AllocationHint])
261     Записывает в bOutCommitFailure значение true
262     Возвращает nullptr
264   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, (void*)LargePage->BaseAddress, SizeOfLargePage))
266   Обновляет CachedFree операцией += с SizeOfLargePage
267   Обновляет CommittedLargePagesCount[AllocationHint] операцией += с 1
268   Ветка препроцессора — #if CSV_PROFILER_STATS
269     Вызывает GLargePageAllocatorCommitCount.fetch_add(1, std::memory_order_relaxed)
273 Возвращает LargePage
```

<a id="sym-1191688"></a>

## FCachedOSVeryLargePageAllocator::Free

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 276 · function

```
void FCachedOSVeryLargePageAllocator::Free(void * Ptr,SIZE_T Size,UE::FPlatformRecursiveMutex * Mutex,bool ThreadIsTimeCritical)
```

AST · строки 276–346

```
278 Записывает в Size значение Align(Size, 4096)
279 Объявляет — uint64 Index = ((uintptr_t)Ptr - (uintptr_t)AddressSpaceReserved) / SizeOfLargePage;
280 Если (Index < (NumberOfLargePages))
282   Объявляет — FLargePage* LargePage = &LargePagesArray[Index];
284   Вызывает LargePage->Free(Ptr)
285   Обновляет CachedFree операцией += с SizeOfSubPage
287   Если (LargePage->NumberOfFreeSubPages == NumberOfSubPagesPerLargePage)
290     Вызывает LargePage->Unlink()
293     Если (EmptyBackStoreCount[LargePage->AllocationHint] < GMaxEmptyBackStoreCount[LargePage->AllocationHint])
295       Вызывает LargePage->LinkHead(EmptyButAvailableLargePagesHead[LargePage->AllocationHint])
296       Обновляет EmptyBackStoreCount[LargePage->AllocationHint] операцией += с 1
297       Обновляет ImmediatelyFreeable операцией += с SizeOfLargePage
299     Иначе
303       Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
304         Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
306       Вызывает Block.Decommit(LargePage->BaseAddress - AddressSpaceReserved, SizeOfLargePage)
307       Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (void*)LargePage->BaseAddress))
310       Обновляет CommittedLargePagesCount[LargePage->AllocationHint] операцией -= с 1
311       Ветка препроцессора — #if CSV_PROFILER_STATS
312         Вызывает GLargePageAllocatorDecommitCount.fetch_add(1, std::memory_order_relaxed)
315       Вызывает LargePage->LinkHead(FreeLargePagesHead[LargePage->AllocationHint])
316       Обновляет CachedFree операцией -= с SizeOfLargePage
319   Иначе
319     Если (LargePage->NumberOfFreeSubPages == 1)
321       Вызывает LargePage->Unlink()
323       Объявляет — FLargePage* InsertPoint = UsedLargePagesWithSpaceHead[LargePage->AllocationHint];
324       Цикл с условием — while (InsertPoint != nullptr)
326         Если (LargePage->BaseAddress < InsertPoint->BaseAddress)
328           Выходит из ближайшего цикла или switch — break;
330         Записывает в InsertPoint значение InsertPoint->Next()
332       Если (InsertPoint == nullptr || InsertPoint == UsedLargePagesWithSpaceHead[LargePage->AllocationHint])
334         Вызывает LargePage->LinkHead(UsedLargePagesWithSpaceHead[LargePage->AllocationHint])
336       Иначе
338         Вызывает LargePage->LinkBefore(InsertPoint)
342 Иначе
344   Вызывает CachedOSPageAllocator.Free(Ptr, Size, Mutex, ThreadIsTimeCritical)
```

<a id="sym-1191689"></a>

## FCachedOSVeryLargePageAllocator::ShrinkEmptyBackStore

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 348 · function

```
void FCachedOSVeryLargePageAllocator::ShrinkEmptyBackStore(int32 NewEmptyBackStoreSize,FMemory::AllocationHints AllocationHint)
```

AST · строки 348–371

```
350 Цикл с условием — while (EmptyBackStoreCount[AllocationHint] > NewEmptyBackStoreSize)
352   Объявляет — FLargePage* LargePage = EmptyButAvailableLargePagesHead[AllocationHint];
354   Если (LargePage == nullptr)
356     Выходит из ближайшего цикла или switch — break;
358   Вызывает LargePage->Unlink()
359   Вызывает Block.Decommit(LargePage->BaseAddress - AddressSpaceReserved, SizeOfLargePage)
360   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (void*)LargePage->BaseAddress))
361   Вызывает LargePage->LinkHead(FreeLargePagesHead[LargePage->AllocationHint])
362   Обновляет CachedFree операцией -= с SizeOfLargePage
363   Обновляет ImmediatelyFreeable операцией -= с SizeOfLargePage
364   Обновляет EmptyBackStoreCount[AllocationHint] операцией -= с 1
365   Обновляет CommittedLargePagesCount[LargePage->AllocationHint] операцией -= с 1
367   Ветка препроцессора — #if CSV_PROFILER_STATS
368     Вызывает GLargePageAllocatorDecommitCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1191690"></a>

## FCachedOSVeryLargePageAllocator::FreeAll

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 374 · function

```
void FCachedOSVeryLargePageAllocator::FreeAll(UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 374–390

```
376 Цикл — for (int i = 0; i < FMemory::AllocationHints::Max; i++)
378   Объявляет — FMemory::AllocationHints AllocationHint = FMemory::AllocationHints(i);
379   Вызывает ShrinkEmptyBackStore(0, AllocationHint)
382 Если (GDisablePageCachingOnOOM)
385   Записывает в GPreAllocatePools значение false
389 Вызывает CachedOSPageAllocator.FreeAll(Mutex)
```

<a id="sym-1191691"></a>

## FCachedOSVeryLargePageAllocator::UpdateStats

Source/Runtime/Core/Private/HAL/Allocators/CachedOSVeryLargePageAllocator.cpp, строка 392 · function

```
void FCachedOSVeryLargePageAllocator::UpdateStats()
```

AST · строки 392–405

```
394 Ветка препроцессора — #if CSV_PROFILER_STATS
395   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorCommitCount, GLargePageAllocatorCommitCount.load(std::memory_order_relaxed), ECsvCustomStatOp::Set)
396   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorDecommitCount, GLargePageAllocatorDecommitCount.load(std::memory_order_relaxed), ECsvCustomStatOp::Set)
397   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorBackingStoreCountSmall, EmptyBackStoreCount[FMemory::AllocationHints::SmallPool], ECsvCustomStatOp::Set)
398   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorBackingStoreCountDefault, EmptyBackStoreCount[FMemory::AllocationHints::Default], ECsvCustomStatOp::Set)
399   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorPageCountSmall, CommittedLargePagesCount[FMemory::AllocationHints::SmallPool], ECsvCustomStatOp::Set)
400   Вызывает CSV_CUSTOM_STAT(FMemory, LargeAllocatorPageCountDefault, CommittedLargePagesCount[FMemory::AllocationHints::Default], ECsvCustomStatOp::Set)
402   Вызывает GLargePageAllocatorCommitCount.store(0, std::memory_order_relaxed)
403   Вызывает GLargePageAllocatorDecommitCount.store(0, std::memory_order_relaxed)
```

<a id="sym-1191692"></a>

## FPooledVirtualMemoryAllocator::FPooledVirtualMemoryAllocator

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 36 · function

```
FPooledVirtualMemoryAllocator::FPooledVirtualMemoryAllocator()
```

AST · строки 36–49

```
40 Объявляет — const int32 kInitialPoolSize = 8 * 1024 * 1024;
42 Цикл — for (int32 IdxClass = 0; IdxClass < Limits::NumAllocationSizeClasses; ++IdxClass)
44   Объявляет — const int32 SizeOfAllocationInPool = (IdxClass + 1) * 65536;
45   Записывает в NextPoolSize[IdxClass] значение FMath::Max(2, kInitialPoolSize / SizeOfAllocationInPool)
47   Записывает в ClassesListHeads[IdxClass] значение nullptr
```

<a id="sym-1191693"></a>

## FPooledVirtualMemoryAllocator::Allocate

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 51 · function

```
void * FPooledVirtualMemoryAllocator::Allocate(SIZE_T Size,uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex)
```

AST · строки 51–118

```
53 Если (Size > Limits::MaxAllocationSizeToPool)
55   Если (OsAllocatorCache.IsOSAllocation(Size))
58     Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
59       Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
61     Возвращает FPlatformMemory::BinnedAllocFromOS(Size)
63   Иначе
66     Объявляет — UE::TUniqueLock Lock(OsAllocatorCacheLock);
67     Объявляет — void* Ptr = OsAllocatorCache.Allocate(Size);
68     Возвращает Ptr
71 Иначе
73   Объявляет — int32 SizeClass = GetAllocationSizeClass(Size);
75   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
78   Объявляет — UE::TUniqueLock Lock(ClassesLocks[SizeClass]);
81   Цикл — for(FPoolDescriptorBase* BaseDesc = ClassesListHeads[SizeClass]; BaseDesc; BaseDesc = BaseDesc->Next)
84     Объявляет — FPoolDescriptor& Desc = static_cast<FPoolDescriptor&>(*BaseDesc);
86     Если (void* Ptr = Desc.Pool->Allocate(Size))
89       Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
90       Возвращает Ptr
94   Вызывает DecideOnTheNextPoolSize(SizeClass, true)
97   Объявляет — FPoolDescriptorBase* NewPool = CreatePool(CalculateAllocationSizeFromClass(SizeClass), NextPoolSize[SizeClass]);
98   Если (UNLIKELY(NewPool == nullptr))
100     Вызывает FPlatformMemory::OnOutOfMemory(Size, 65536)
107   Записывает в NewPool->Next значение ClassesListHeads[SizeClass]
108   Записывает в ClassesListHeads[SizeClass] значение NewPool
110   Объявляет — FPoolDescriptor& Desc = static_cast<FPoolDescriptor&>(*NewPool);
112   Объявляет — void* Ptr = Desc.Pool->Allocate(Size);
115   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
116   Возвращает Ptr
```

<a id="sym-1191694"></a>

## FPooledVirtualMemoryAllocator::Free

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 120 · function

```
void FPooledVirtualMemoryAllocator::Free(void * Ptr,SIZE_T Size,UE::FPlatformRecursiveMutex * Mutex,bool)
```

AST · строки 120–181

```
122 Если (Size > Limits::MaxAllocationSizeToPool)
124   Если (OsAllocatorCache.IsOSAllocation(Size))
127     Ветка препроцессора — #if UE_ALLOW_OSMEMORYLOCKFREE
128       Объявляет — UE::TScopeUnlock ScopeUnlock(Mutex);
130     Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
132   Иначе
135     Объявляет — UE::TUniqueLock Lock(OsAllocatorCacheLock);
136     Вызывает OsAllocatorCache.Free(Ptr, Size)
139 Иначе
141   Объявляет — int32 SizeClass = GetAllocationSizeClass(Size);
144   Объявляет — UE::TUniqueLock Lock(ClassesLocks[SizeClass]);
147   Объявляет — FPoolDescriptorBase* PrevBaseDesc = nullptr;
148   Цикл — for(FPoolDescriptorBase* BaseDesc = ClassesListHeads[SizeClass]; BaseDesc; PrevBaseDesc = BaseDesc, BaseDesc = BaseDesc->Next)
151     Объявляет — FPoolDescriptor& Desc = static_cast<FPoolDescriptor&>(*BaseDesc);
153     Если (UNLIKELY(Desc.Pool->WasAllocatedFromThisPool(Ptr, Size)))
157       Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
158       Вызывает Desc.Pool->Free(Ptr, Size)
162       Если (UNLIKELY(Desc.Pool->IsEmpty()))
165         Если (LIKELY(PrevBaseDesc))
167           Записывает в PrevBaseDesc->Next значение Desc.Next
169         Иначе
171           Записывает в ClassesListHeads[SizeClass] значение Desc.Next
174         Вызывает DestroyPool(BaseDesc)
175         Вызывает DecideOnTheNextPoolSize(SizeClass, false)
177       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1191695"></a>

## FPooledVirtualMemoryAllocator::DecideOnTheNextPoolSize

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 183 · function

```
void FPooledVirtualMemoryAllocator::DecideOnTheNextPoolSize(int32 SizeClass,bool bGrowing)
```

AST · строки 183–194

```
186 Если (bGrowing)
188   Записывает в NextPoolSize[SizeClass] значение static_cast<int32>(GVMAPoolScale * static_cast<float>(NextPoolSize[SizeClass]))
190 Иначе
192   Записывает в NextPoolSize[SizeClass] значение FMath::Max(2, static_cast<int32>(static_cast<float>(NextPoolSize[SizeClass]) / GVMAPoolScale))
```

<a id="sym-1191696"></a>

## FPooledVirtualMemoryAllocator::CreatePool

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 196 · function

```
FPooledVirtualMemoryAllocator::FPoolDescriptorBase * FPooledVirtualMemoryAllocator::CreatePool(SIZE_T AllocationSize,int32 NumPooledAllocations)
```

AST · строки 196–257

```
199 Объявляет — SIZE_T TotalSize = 0;
203 Объявляет — SIZE_T DescriptorSize = sizeof(FPoolDescriptor);
204 Обновляет TotalSize операцией += с DescriptorSize
207 Объявляет — SIZE_T PoolClassSizeof = sizeof(*FPoolDescriptor::Pool);
208 Обновляет TotalSize операцией += с PoolClassSizeof
209 Объявляет — SIZE_T BookkeepingMemorySize = T64KBAlignedPool::BitmaskMemorySize(NumPooledAllocations);
210 Обновляет TotalSize операцией += с BookkeepingMemorySize
213 Объявляет — SIZE_T HeaderSize = TotalSize;
216 Записывает в TotalSize значение TotalSize + 65536
219 Обновляет TotalSize операцией += с AllocationSize * static_cast<SIZE_T>(NumPooledAllocations)
221 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock VMBlock = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(Align(TotalSize, FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()));
223 Объявляет — uint8* RawPtr = static_cast<uint8*>(VMBlock.GetVirtualPointer());
224 Если (RawPtr == nullptr)
226   Возвращает nullptr
230 Вызывает VMBlock.Commit(0, Align(HeaderSize, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()))
231 Объявляет — FPoolDescriptor* Ptr = reinterpret_cast<FPoolDescriptor*>(RawPtr);
233 Записывает в Ptr->VMSizeDivVirtualSizeAlignment значение VMBlock.GetActualSizeInPages()
236 Объявляет — uint8* PointerToPool = RawPtr + DescriptorSize;
237 Объявляет — uint8* PointerToBookkeepingMemory = PointerToPool + PoolClassSizeof;
238 Объявляет — uint8* MemoryAfterTheHeader = PointerToBookkeepingMemory + BookkeepingMemorySize;
240 Объявляет — uint8* AlignedMemoryForThePool = Align(MemoryAfterTheHeader, 65536);
241 Записывает в Ptr->Pool значение new (PointerToPool) T64KBAlignedPool(AllocationSize, reinterpret_cast<SIZE_T>(AlignedMemoryForThePool), NumPooledAllocations, PointerToBookkeepingMemory, VMBlock)
246 Объявляет — uint8* AlignedMemoryAfterThePool = Align(AlignedMemoryForThePool + AllocationSize * static_cast<SIZE_T>(NumPooledAllocations), FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment());
247 Объявляет — SIZE_T PagesUsed = (AlignedMemoryAfterThePool - RawPtr) / FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment();
248 Объявляет — SIZE_T PagesLeft = Ptr->VMSizeDivVirtualSizeAlignment - PagesUsed;
249 Если (PagesLeft > 0)
251   Вызывает checkf(Ptr->VMSizeDivVirtualSizeAlignment > PagesLeft, TEXT("Arithmetic error calculating excess pages"))
252   Обновляет Ptr->VMSizeDivVirtualSizeAlignment операцией -= с PagesLeft
253   Вызывает FPlatformMemory::FPlatformVirtualMemoryBlock(AlignedMemoryAfterThePool, (uint32)PagesLeft).FreeVirtual()
256 Возвращает Ptr
```

<a id="sym-1191697"></a>

## FPooledVirtualMemoryAllocator::DestroyPool

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 259 · function

```
void FPooledVirtualMemoryAllocator::DestroyPool(FPoolDescriptorBase * Pool)
```

AST · строки 259–270

```
262 Вызывает checkf(Pool, TEXT("Passed a null pool descriptor pointer to FreePool()"))
263 Объявляет — FPoolDescriptor& PoolDesc = static_cast<FPoolDescriptor &>(*Pool);
266 Вызывает PoolDesc.Pool->~T64KBAlignedPool()
268 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock VMBlock(Pool, (uint32)Pool->VMSizeDivVirtualSizeAlignment);
269 Вызывает VMBlock.FreeVirtual()
```

<a id="sym-1191698"></a>

## FPooledVirtualMemoryAllocator::FreeAll

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 272 · function

```
void FPooledVirtualMemoryAllocator::FreeAll(UE::FPlatformRecursiveMutex *)
```

AST · строки 272–280

```
274 Объявляет — UE::TUniqueLock Lock(OsAllocatorCacheLock);
275 Вызывает OsAllocatorCache.FreeAll()
```

<a id="sym-1191699"></a>

## FPooledVirtualMemoryAllocator::GetCachedFreeTotal

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 282 · function

```
uint64 FPooledVirtualMemoryAllocator::GetCachedFreeTotal() const
```

AST · строки 282–301

```
284 Объявляет — uint64 TotalFree = 0;
286 Цикл — for (int32 IdxSizeClass = 0; IdxSizeClass < Limits::NumAllocationSizeClasses; ++IdxSizeClass)
288   Объявляет — UE::TUniqueLock Lock(ClassesLocks[IdxSizeClass]);
290   Цикл — for(FPoolDescriptorBase* BaseDesc = ClassesListHeads[IdxSizeClass]; BaseDesc; BaseDesc = BaseDesc->Next)
293     Объявляет — FPoolDescriptor& Desc = static_cast<FPoolDescriptor&>(*BaseDesc);
296     Обновляет TotalFree операцией += с Desc.Pool->GetAllocatableMemorySize()
300 Возвращает TotalFree
```

<a id="sym-1191700"></a>

## FPooledVirtualMemoryAllocator::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/Allocators/PooledVirtualMemoryAllocator.cpp, строка 303 · function

```
void FPooledVirtualMemoryAllocator::DumpAllocatorStats(FOutputDevice & Ar)
```

AST · строки 303–325

```
305 Цикл — for (int32 IdxSizeClass = 0; IdxSizeClass < Limits::NumAllocationSizeClasses; ++IdxSizeClass)
307   Объявляет — UE::TUniqueLock Lock(ClassesLocks[IdxSizeClass]);
308   Объявляет — SIZE_T AllocationSizeForClass = CalculateAllocationSizeFromClass(IdxSizeClass);
309   Вызывает Ar.Logf(TEXT("PooledVirtualMemoryAllocator Index: %d, SizeClass: %.2fKB"), IdxSizeClass, (double)AllocationSizeForClass / 1024.0)
312   Цикл — for(FPoolDescriptorBase* BaseDesc = ClassesListHeads[IdxSizeClass]; BaseDesc; BaseDesc = BaseDesc->Next)
314     Объявляет — FPoolDescriptor& Desc = static_cast<FPoolDescriptor&>(*BaseDesc);
316     Вызывает Ar.Logf(TEXT("Pool[%3d]: %10.2fKB allocatable, %10.2fKB overhead"), IdxSizeClass, (double)Desc.Pool->GetAllocatableMemorySize() / 1024.0, (double)Desc.Pool->GetOverheadSize() / 1024.0)
323 Объявляет — UE::TUniqueLock Lock(OsAllocatorCacheLock);
324 Вызывает OsAllocatorCache.DumpAllocatorStats(Ar)
```

<a id="sym-1191701"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogConsoleResponse)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1191702"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConsoleManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1191703"></a>

## GetManager

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 32 · function

```
FConsoleManager & GetManager()
```

Границы Ctags · строки 32–35

```
34 Возвращает static_cast<FConsoleManager&>(IConsoleManager::Get())
```

<a id="sym-1191704"></a>

## UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 49 · function

```
UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope()
```

AST · строки 49–75

```
51 Если (AutoRTFM::IsClosed())
56   Вызывает ensure(AutoRTFM::IsOnCurrentTransactionStack(this))
61   Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { this->~FConsoleManagerLocaleScope(); })
67 Вызывает AutoRTFM::Open([&] { if (const char* saved = std::setlocale(LC_NUMERIC, nullptr)) { SavedLocale = TArray<char>(saved, TCString<char>::Strlen(saved) + 1); } std::setlocale(LC_NUMERIC, "C"); })
```

<a id="sym-1191705"></a>

## UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope::__anonb77a71fd0102

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 62 · function

```
UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope::__anonb77a71fd0102
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Вызывает this->~FConsoleManagerLocaleScope()
```

<a id="sym-1191706"></a>

## UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope::__anonb77a71fd0202

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 68 · function

```
UE::ConsoleManager::Private::FConsoleManagerLocaleScope::FConsoleManagerLocaleScope::__anonb77a71fd0202
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [&]
69 Если (const char* saved = std::setlocale(LC_NUMERIC, nullptr))
71   Записывает в SavedLocale значение TArray<char>(saved, TCString<char>::Strlen(saved) + 1)
73 Вызывает std::setlocale(LC_NUMERIC, "C")
```

<a id="sym-1191707"></a>

## UE::ConsoleManager::Private::FConsoleManagerLocaleScope::~FConsoleManagerLocaleScope

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 78 · function

```
UE::ConsoleManager::Private::FConsoleManagerLocaleScope::~FConsoleManagerLocaleScope()
```

AST · строки 78–91

```
80 Вызывает AutoRTFM::Open([&] { std::setlocale(LC_NUMERIC, SavedLocale.GetData()); })
85 Если (AutoRTFM::IsClosed())
89   Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1191708"></a>

## UE::ConsoleManager::Private::FConsoleManagerLocaleScope::~FConsoleManagerLocaleScope::__anonb77a71fd0302

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 81 · function

```
UE::ConsoleManager::Private::FConsoleManagerLocaleScope::~FConsoleManagerLocaleScope::__anonb77a71fd0302
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&]
82 Вызывает std::setlocale(LC_NUMERIC, SavedLocale.GetData())
```

<a id="sym-1191709"></a>

## UE::ConsoleManager::Private::GetValueFromString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 98 · function

```
void UE::ConsoleManager::Private::GetValueFromString(T & Value,const TCHAR * Buffer)
```

AST · строки 98–101

```
100 Вызывает TTypeFromString<T>::FromString(Value, Buffer)
```

<a id="sym-1191710"></a>

## UE::ConsoleManager::Private::GetValueFromString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 104 · function

```
void UE::ConsoleManager::Private::GetValueFromString(float & Value,const TCHAR * Buffer)
```

AST · строки 104–108

```
106 Объявляет — FConsoleManagerLocaleScope LocaleScope;
107 Вызывает TTypeFromString<float>::FromString(Value, Buffer)
```

<a id="sym-1191711"></a>

## IsWhiteSpace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 111 · function

```
bool IsWhiteSpace(TCHAR Value)
```

AST · строки 111–111

```
111 Возвращает Value == TCHAR(' ')
```

<a id="sym-1191712"></a>

## IsGoodHelpString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 114 · function

```
bool IsGoodHelpString(const TCHAR * In)
```

AST · строки 114–136

```
116 Вызывает check(In)
118 Если (*In == 0)
120   Возвращает false
123 Объявляет — bool bGoodEndChar = true;
125 Цикл с условием — while(TCHAR c = *In++)
127   Записывает в bGoodEndChar значение true
129   Если (c == L'\n' || c == L'\t' || c == L' ' || c == L'\r')
131     Записывает в bGoodEndChar значение false
135 Возвращает bGoodEndChar
```

<a id="sym-1191713"></a>

## GetConsoleVariableSetByName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 138 · function

```
const TCHAR * GetConsoleVariableSetByName(EConsoleVariableFlags ConsoleVariableFlags)
```

AST с фрагментами · строки 138–150

```
140 Объявляет — EConsoleVariableFlags SetBy = (EConsoleVariableFlags)((uint32)ConsoleVariableFlags & ECVF_SetByMask);
142 Операция — #define CASE(x) case ECVF_SetBy##x: return TEXT(#x);
143 Выбор ветви — switch(SetBy)
145   Вызывает ENUMERATE_SET_BY(CASE)
147 Операция — #undef CASE
149 Возвращает TEXT("<UNKNOWN>")
```

<a id="sym-1191714"></a>

## GetConsoleVariableSetByValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 152 · function

```
EConsoleVariableFlags GetConsoleVariableSetByValue(const TCHAR * SetByName)
```

AST с фрагментами · строки 152–159

```
154 Операция — #define TEST(x) if (FCString::Stricmp(SetByName, TEXT(#x)) == 0) { return ECVF_SetBy##x; }
155 Вызывает ENUMERATE_SET_BY(TEST)
156 Операция — #undef TEST
158 Возвращает ECVF_SetByMask
```

<a id="sym-1191715"></a>

## FAutoConsoleObject::AccessGeneralShaderChangeCvars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 162 · function

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessGeneralShaderChangeCvars()
```

Границы Ctags · строки 162–167

```
165 Объявляет — static TArray<const FAutoConsoleObject*> GeneralShaderChangeCvars;
166 Возвращает GeneralShaderChangeCvars
```

<a id="sym-1191716"></a>

## FAutoConsoleObject::AccessMobileShaderChangeCvars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 169 · function

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessMobileShaderChangeCvars()
```

Границы Ctags · строки 169–174

```
172 Объявляет — static TArray<const FAutoConsoleObject*> MobileShaderChangeCvars;
173 Возвращает MobileShaderChangeCvars
```

<a id="sym-1191717"></a>

## FAutoConsoleObject::AccessDesktopShaderChangeCvars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 176 · function

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessDesktopShaderChangeCvars()
```

Границы Ctags · строки 176–181

```
179 Объявляет — static TArray<const FAutoConsoleObject*> DesktopShaderChangeCvars;
180 Возвращает DesktopShaderChangeCvars
```

<a id="sym-1191718"></a>

## FConsoleVariableBase::FConsoleVariableBase

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 190 · function

```
FConsoleVariableBase::FConsoleVariableBase(const TCHAR * InHelp,EConsoleVariableFlags InFlags)
```

AST · строки 190–196

```
191 Инициализирует — :Flags(InFlags), bWarnedAboutThreadSafety(false)
193 Вызывает SetHelp(InHelp)
195 Вызывает ApplyPreviewIfScalability()
```

<a id="sym-1191719"></a>

## FConsoleVariableBase::ApplyPreviewIfScalability

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 198 · function

```
void FConsoleVariableBase::ApplyPreviewIfScalability()
```

AST · строки 198–205

```
200 Если (((uint32)Flags & (uint32)ECVF_Scalability) != 0 && ((uint32)Flags & (uint32)ECVF_ExcludeFromPreview) == 0)
203   Записывает в Flags значение (EConsoleVariableFlags)((uint32)Flags | (uint32)ECVF_Preview)
```

<a id="sym-1191720"></a>

## FConsoleVariableBase::GetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 210 · function

```
const TCHAR * FConsoleVariableBase::GetHelp() const
```

AST · строки 210–213

```
212 Возвращает *Help
```

<a id="sym-1191721"></a>

## FConsoleVariableBase::SetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 215 · function

```
void FConsoleVariableBase::SetHelp(const TCHAR * Value)
```

AST · строки 215–223

```
217 Вызывает check(Value)
219 Записывает в Help значение Value
```

<a id="sym-1191722"></a>

## FConsoleVariableBase::GetDetailedHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 225 · function

```
FText FConsoleVariableBase::GetDetailedHelp() const
```

AST · строки 225–230

```
228 Объявляет — const FString CurrentValueString = GetString();
229 Возвращает FText::Format(LOCTEXT("CVarDetailedHelp", "{0}\n\nCurrent value : {1}"), FText::FromString(GetHelp()), CurrentValueString.IsEmpty() ? LOCTEXT("CVarEmptyValueString", "<empty>") : FText::FromString(CurrentValueString))
```

<a id="sym-1191723"></a>

## FConsoleVariableBase::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 233 · function

```
EConsoleVariableFlags FConsoleVariableBase::GetFlags() const
```

AST · строки 233–236

```
235 Возвращает Flags
```

<a id="sym-1191724"></a>

## FConsoleVariableBase::SetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 238 · function

```
void FConsoleVariableBase::SetFlags(const EConsoleVariableFlags Value)
```

AST · строки 238–242

```
240 Записывает в Flags значение Value
241 Вызывает ApplyPreviewIfScalability()
```

<a id="sym-1191725"></a>

## FConsoleVariableBase::AsVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 244 · function

```
class:IConsoleVariable * FConsoleVariableBase::AsVariable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 244–247

```
246 Возвращает this
```

<a id="sym-1191726"></a>

## FConsoleVariableBase::LogHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 249 · function

```
void FConsoleVariableBase::LogHistory(FOutputDevice & Ar)
```

AST · строки 249–252

```
250 Пустое тело функции.
```

<a id="sym-1191727"></a>

## FConsoleVariableBase::SetOnChangedCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 255 · function

```
void FConsoleVariableBase::SetOnChangedCallback(const FConsoleVariableDelegate & Callback)
```

AST · строки 255–259

```
257 Вызывает OnChangedCallback.Remove(LegacyDelegateHandle)
258 Записывает в LegacyDelegateHandle значение OnChangedCallback.Add(Callback)
```

<a id="sym-1191728"></a>

## FConsoleVariableBase::ClearOnChangedCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 262 · function

```
void FConsoleVariableBase::ClearOnChangedCallback()
```

Передаёт управление OnChangedCallback.Remove с аргументами LegacyDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает OnChangedCallback.Remove(LegacyDelegateHandle)
```

<a id="sym-1191729"></a>

## FConsoleVariableBase::OnChangedDelegate

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 268 · function

```
FConsoleVariableMulticastDelegate & FConsoleVariableBase::OnChangedDelegate()
```

Границы Ctags · строки 268–271

```
270 Возвращает OnChangedCallback
```

<a id="sym-1191730"></a>

## FConsoleVariableBase::CanChange

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 275 · function

```
bool FConsoleVariableBase::CanChange(EConsoleVariableFlags SetBy) const
```

AST · строки 275–312

```
277 Объявляет — uint32 OldPri = (uint32)Flags & ECVF_SetByMask;
278 Объявляет — uint32 NewPri = (uint32)SetBy & ECVF_SetByMask;
280 Объявляет — bool bRet = NewPri >= OldPri;
282 Если (!bRet)
284   Объявляет — FString CVarName = IConsoleManager::Get().FindConsoleObjectName(this);
286   Объявляет — const FString Message = FString::Printf(TEXT("Setting the console variable '%s' with 'SetBy%s' was ignored as it is lower priority than the previous 'SetBy%s'. Value remains '%s'"), CVarName.IsEmpty() ? TEXT("unknown?") : *CVarName, GetConsoleVariableSetByName((EConsoleVariableFlags)NewPri), GetConsoleVariableSetByName((EConsoleVariableFlags)OldPri), *GetString() );
293   Если (OldPri == ECVF_SetByConsoleVariablesIni || OldPri == ECVF_SetByCommandline || OldPri == ECVF_SetBySystemSettingsIni || OldPri == ECVF_SetByHotfix)
296     Вызывает UE_LOGF(LogConsoleManager, Verbose, "%ls", *Message)
298   Иначе
298     Если (NewPri == ECVF_SetByScalability && OldPri == ECVF_SetByDeviceProfile)
302       Вызывает UE_LOGF(LogConsoleManager, Log, "%ls", *Message)
304     Иначе
307       Вызывает UE_LOGF(LogConsoleManager, Warning, "%ls", *Message)
311 Возвращает bRet
```

<a id="sym-1191731"></a>

## FConsoleVariableBase::OnChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 314 · function

```
void FConsoleVariableBase::OnChanged(EConsoleVariableFlags SetBy,bool bForce)
```

AST · строки 314–337

```
317 Объявляет — bool bIsSetOnly = SetBy & ECVF_Set_SetOnly_Unsafe;
318 Записывает в SetBy значение EConsoleVariableFlags(SetBy & ~ECVF_SetFlagMask)
321 Вызывает check(((uint32)SetBy & ECVF_SetByMask) || SetBy == ECVF_Default)
324 Вызывает check(bForce || CanChange(SetBy))
328 Записывает в Flags значение (EConsoleVariableFlags)(((uint32)Flags & ECVF_FlagMask) | SetBy)
331 Если (bIsSetOnly)
333   Завершает вызов без значения
336 Вызывает OnChangedCallback.Broadcast(this)
```

<a id="sym-1191732"></a>

## FConsoleVariableBase::SetOtherPlatformValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 348 · prototype

```
void FConsoleVariableBase::SetOtherPlatformValue(const TCHAR * InValue,EConsoleVariableFlags SetBy,FName Tag)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1191733"></a>

## FConsoleVariableBase::GetShadowIndex

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 367 · function

```
uint32 FConsoleVariableBase::GetShadowIndex() const
```

AST · строки 367–392

```
369 Если ((uint32)Flags & ECVF_RenderThreadSafe)
371   Возвращает IsInGameThread() ? 0 : 1
373 Иначе
375   Объявляет — FConsoleManager& ConsoleManager = GetManager();
376   Если (ConsoleManager.IsThreadPropagationThread() && FPlatformProcess::SupportsMultithreading())
378     Если (!bWarnedAboutThreadSafety)
380       Объявляет — FString CVarName = ConsoleManager.FindConsoleObjectName(this);
381       Вызывает UE_LOGF(LogConsoleManager, Warning, "Console variable '%ls' used in the render thread. Rendering artifacts could happen. Use ECVF_RenderThreadSafe or don't use in render thread.", CVarName.IsEmpty() ? TEXT("unknown?") : *CVarName )
385       Записывает в bWarnedAboutThreadSafety значение true
391 Возвращает 0
```

<a id="sym-1191734"></a>

## FConsoleCommandBase::FConsoleCommandBase

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 402 · function

```
FConsoleCommandBase::FConsoleCommandBase(const TCHAR * InHelp,EConsoleVariableFlags InFlags)
```

Границы Ctags · строки 402–413

```
408 Ветка препроцессора — #if UE_WITH_CVAR_HELP_TEXT
409   Вызывает check(InHelp)
412 Вызывает ApplyPreviewIfScalability()
```

<a id="sym-1191735"></a>

## FConsoleCommandBase::ApplyPreviewIfScalability

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 415 · function

```
void FConsoleCommandBase::ApplyPreviewIfScalability()
```

AST · строки 415–422

```
417 Если (((uint32)Flags & (uint32)ECVF_Scalability) != 0 && ((uint32)Flags & (uint32)ECVF_ExcludeFromPreview) == 0)
420   Записывает в Flags значение (EConsoleVariableFlags)((uint32)Flags | (uint32)ECVF_Preview)
```

<a id="sym-1191736"></a>

## FConsoleCommandBase::GetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 427 · function

```
const TCHAR * FConsoleCommandBase::GetHelp() const
```

AST · строки 427–430

```
429 Возвращает *Help
```

<a id="sym-1191737"></a>

## FConsoleCommandBase::SetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 432 · function

```
void FConsoleCommandBase::SetHelp(const TCHAR * InValue)
```

AST · строки 432–438

```
434 Вызывает check(InValue)
435 Вызывает check(*InValue != 0)
437 Записывает в Help значение InValue
```

<a id="sym-1191738"></a>

## FConsoleCommandBase::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 441 · function

```
EConsoleVariableFlags FConsoleCommandBase::GetFlags() const
```

AST · строки 441–444

```
443 Возвращает Flags
```

<a id="sym-1191739"></a>

## FConsoleCommandBase::SetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 446 · function

```
void FConsoleCommandBase::SetFlags(const EConsoleVariableFlags Value)
```

AST · строки 446–450

```
448 Записывает в Flags значение Value
449 Вызывает ApplyPreviewIfScalability()
```

<a id="sym-1191740"></a>

## FConsoleCommandBase::AsCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 452 · function

```
struct:IConsoleCommand * FConsoleCommandBase::AsCommand()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 452–455

```
454 Возвращает this
```

<a id="sym-1191741"></a>

## OnCVarChange

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 466 · function

```
void OnCVarChange(T & Dst,const T & Src,EConsoleVariableFlags Flags,EConsoleVariableFlags SetBy)
```

AST с фрагментами · строки 466–508

```
469 Если (SetBy & ECVF_Set_SetOnly_Unsafe)
471   Записывает в Dst значение Src
472   Завершает вызов без значения
475 Объявляет — FConsoleManager& ConsoleManager = GetManager();
477 Ветка препроцессора — #if WITH_RELOAD
482   Если (IsInGameThread() || IsReloadActive())
484     Если (IsInGameThread())
487       Если ((Flags & ECVF_RenderThreadSafe) && ConsoleManager.GetThreadPropagationCallback())
490         Вызывает ConsoleManager.GetThreadPropagationCallback()->OnCVarChange(Dst, Src)
492       Иначе
495         Записывает в Dst значение Src
498     Иначе
501       Вызывает check(0)
504   Если ((SetBy & ECVF_Set_NoSinkCall_Unsafe) == 0)
506     Вызывает ConsoleManager.OnCVarChanged()
```

<a id="sym-1191742"></a>

## ExpandScalabilityCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 512 · function

```
void ExpandScalabilityCVar(FConfigCacheIni * ConfigSystem,const FString & CVarKey,const FString & CVarValue,TMap<FString,FString> & ExpandedCVars,bool bOverwriteExistingValue)
```

AST · строки 512–530

```
516 Объявляет — FString SectionName = FString::Printf(TEXT("%s@%s"), *CVarKey.Mid(3), *CVarValue);
518 Объявляет — const FConfigSection* ScalabilitySection = ConfigSystem->GetSection(*SectionName, false, GScalabilityIni);
519 Если (ScalabilitySection != nullptr)
521   Перебор — for (const auto& Pair : *ScalabilitySection)
523     Объявляет — FString ScalabilityKey = Pair.Key.ToString();
524     Если (bOverwriteExistingValue || !ExpandedCVars.Contains(ScalabilityKey))
526       Вызывает ExpandedCVars.Add(ScalabilityKey, Pair.Value.GetValue())
```

<a id="sym-1191743"></a>

## GetPreviewFlagsOfCvar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 532 · function

```
EConsoleVariableFlags GetPreviewFlagsOfCvar(const TCHAR * Name)
```

AST · строки 532–538

```
535 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(Name, false /* bTrackFrequentCalls */);
536 Объявляет — EConsoleVariableFlags PreviewFlag = (CVar != nullptr) ? (EConsoleVariableFlags)(CVar->GetFlags() & ECVF_Preview) : ECVF_Default;
537 Возвращает PreviewFlag
```

<a id="sym-1191744"></a>

## IConsoleManager::VisitPlatformCVarsForEmulation

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 540 · function

```
bool IConsoleManager::VisitPlatformCVarsForEmulation(FName PlatformName,const FString & DeviceProfileName,TFunctionRef<void (const FString & CVarName,const FString & CVarValue,EConsoleVariableFlags SetBy)> Visit)
```

AST · строки 540–754

```
544 Объявляет — const int DefaultScalabilityLevel = 3;
547 Объявляет — FConfigCacheIni* ConfigSystem = FConfigCacheIni::ForPlatform(*PlatformName.ToString());
548 Если (ConfigSystem == nullptr)
550   Возвращает false
581 Объявляет — const TCHAR* DeviceProfileTag = TEXT("_NamedDeviceProfile");
582 Объявляет — const TCHAR* ScalabilityTag = TEXT("_Scalability");
583 Объявляет — struct FSectionPair { const TCHAR* Name; EConsoleVariableFlags SetBy; } Sections[] = { // this order is not based on priority order, but by the order as seen in LaunchEngineLoop: // GSystemSettings.Initialize() { TEXT("SystemSettings"), ECVF_SetBySystemSettingsIni }, // ApplyCVarSettingsFromIni(...) { TEXT("/Script/Engine.RendererSettings"), ECVF_SetByProjectSetting }, { TEXT("/Script/Engine.RendererOverrideSettings"), ECVF_SetByProjectSetting }, { TEXT("/Script/Engine.StreamingSettings"), ECVF_SetByProjectSetting }, { TEXT("/Script/Engine.GarbageCollectionSettings"), ECVF_SetByProjectSetting }, { TEXT("/Script/Engine.NetworkSettings"), ECVF_SetByProjectSetting }, // Scalability::InitScalabilitySystem() { ScalabilityTag, ECVF_SetByDeviceProfile }, // UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile() { DeviceProfileTag, ECVF_SetByDeviceProfile }, // FConfigCacheIni::LoadConsoleVariablesFromINI() { TEXT("Startup"), ECVF_SetByConsoleVariablesIni }, { TEXT("ConsoleVariables"), ECVF_SetBySystemSettingsIni }, // Preview active GameFeaturePlugins - // NOTE: THIS ONLY WORKS FOR ENGINE.INI GFP CONFIG FILES! // because the code below only looks in the Engine branch, the GFPs don't run their Dynamic Modification code on other platforms configs { TEXT("PluginCVars_LowPriority"), ECVF_SetByPluginLowPriority }, { TEXT("PluginCVars_HighPriority"), ECVF_SetByPluginHighPriority }, };
617 Объявляет — TMap<FString, int32> CVarSetByMap;
618 Объявляет — auto VisitIfAllowed = [&CVarSetByMap, &Visit](const FString& InName, const FString& Value, EConsoleVariableFlags SetBy) { FString Name = InName; // get the name of the real variable for any shadows IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*Name, false /* bTrackFrequentCalls */); if (CVar && CVar->IsShadowObject()) { Name = IConsoleManager::Get().FindConsoleObjectName(CVar->GetShadowedObject()); } int32 SetByInt = (int32)(SetBy & ECVF_SetByMask); int32 WasSetBy = CVarSetByMap.FindOrAdd(Name); if (SetByInt < WasSetBy) { UE_LOGF(LogConsoleManager, Log, "Skipping CVar %ls=%ls while visiting another platform, because it was already visited with a higher priority", *Name, *Value); return; } CVarSetByMap[Name] = SetByInt; Visit(Name, Value, (EConsoleVariableFlags)(SetBy | GetPreviewFlagsOfCvar(*Name))); };
642 Перебор — for (const FSectionPair& SectionPair : Sections)
644   Объявляет — bool bDeleteSection = false;
645   Объявляет — const FConfigSection* Section;
646   Объявляет — bool bIsDeviceProfile = FCString::Strcmp(SectionPair.Name, DeviceProfileTag) == 0;
647   Объявляет — bool bIsScalabilityLevel = FCString::Strcmp(SectionPair.Name, ScalabilityTag) == 0;
649   Если (bIsDeviceProfile)
652     Если (DeviceProfileName.Len() == 0)
654       Переходит к следующей итерации — continue;
656     Если (!FCoreDelegates::GatherDeviceProfileCVars.IsBound())
658       Вызывает UE_LOGF(LogConsoleManager, Warning, "Attempted to get CVars for another platform before FCoreDelegates::GatherDeviceProfileCVars was bound to a callback. CVar values are likely incorrect.")
659       Переходит к следующей итерации — continue;
663     Объявляет — FConfigSection* NewSection = new FConfigSection();
664     Записывает в bDeleteSection значение true
666     Вызывает UE_LOGF(LogConsoleManager, Verbose, "Gathering device profile cvars for %ls, platform config %ls", *DeviceProfileName, *PlatformName.ToString())
668     Перебор — for (TPair<FName, FString>& Pair : FCoreDelegates::GatherDeviceProfileCVars.Execute(DeviceProfileName))
670       Вызывает NewSection->Add(Pair)
671       Вызывает UE_LOGF(LogConsoleManager, Verbose, "   %ls = %ls", *Pair.Key.ToString(), *Pair.Value)
674     Записывает в Section значение NewSection
676   Иначе
676     Если (bIsScalabilityLevel)
679       Объявляет — FString DefaultLevel = FString::Printf(TEXT("%d"), DefaultScalabilityLevel);
682       Объявляет — FConfigSection* NewSection = new FConfigSection();
683       Записывает в bDeleteSection значение true
684       Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda([&DefaultLevel, NewSection](const TCHAR* Name, IConsoleObject* Obj) { if (Obj->TestFlags(ECVF_ScalabilityGroup)) { NewSection->Add(Name, FConfigValue(DefaultLevel)); } } ))
693       Записывает в Section значение NewSection
695     Иначе
697       Объявляет — static const FString ConsoleVariablesIni = FPaths::EngineDir() + TEXT("Config/ConsoleVariables.ini");
698       Объявляет — const FString& IniFile = (SectionPair.SetBy == ECVF_SetByConsoleVariablesIni) ? ConsoleVariablesIni : GEngineIni;
699       Записывает в Section значение ConfigSystem->GetSection(SectionPair.Name, false, IniFile)
703   Если (Section != nullptr)
706     Перебор — for (const auto& Pair : *Section)
708       Объявляет — FString Key = Pair.Key.ToString();
709       Объявляет — FString Value = Pair.Value.GetValue();
712       Объявляет — EConsoleVariableFlags PreviewFlag = GetPreviewFlagsOfCvar(*Key);
714       Если (Key.StartsWith(TEXT("sg.")))
720         Объявляет — TMap<FString, FString> ScalabilityCVars;
721         Вызывает ExpandScalabilityCVar(ConfigSystem, Key, Value, ScalabilityCVars, true)
723         Перебор — for (const auto& ScalabilityPair : ScalabilityCVars)
726           Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*ScalabilityPair.Key, false /* bTrackFrequentCalls */);
727           Объявляет — EConsoleVariableFlags ScalabilityCvarFlags = (CVar != nullptr) ? CVar->GetFlags() : ECVF_Default;
728           Если (ScalabilityCvarFlags & ECVF_ExcludeFromPreview)
730             Вызывает VisitIfAllowed(ScalabilityPair.Key, ScalabilityPair.Value, (EConsoleVariableFlags)(ECVF_SetByScalability))
732           Иначе
734             Вызывает VisitIfAllowed(ScalabilityPair.Key, ScalabilityPair.Value, (EConsoleVariableFlags)(ECVF_SetByScalability | PreviewFlag))
740       Вызывает VisitIfAllowed(Key, Value, (EConsoleVariableFlags)(SectionPair.SetBy | PreviewFlag))
744     Если (bDeleteSection)
746       Операция — delete Section
753 Возвращает true
```

<a id="sym-1191745"></a>

## IConsoleManager::VisitPlatformCVarsForEmulation::__anonb77a71fd0402

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 619 · function

```
IConsoleManager::VisitPlatformCVarsForEmulation::__anonb77a71fd0402(const FString& InName, const FString& Value, EConsoleVariableFlags SetBy)
```

Лямбда AST · строки 619–639

```
618 Захват лямбды — [&CVarSetByMap, &Visit]
620 Объявляет — FString Name = InName;
622 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*Name, false /* bTrackFrequentCalls */);
623 Если (CVar && CVar->IsShadowObject())
625   Записывает в Name значение IConsoleManager::Get().FindConsoleObjectName(CVar->GetShadowedObject())
628 Объявляет — int32 SetByInt = (int32)(SetBy & ECVF_SetByMask);
629 Объявляет — int32 WasSetBy = CVarSetByMap.FindOrAdd(Name);
630 Если (SetByInt < WasSetBy)
632   Вызывает UE_LOGF(LogConsoleManager, Log, "Skipping CVar %ls=%ls while visiting another platform, because it was already visited with a higher priority", *Name, *Value)
633   Завершает вызов без значения
636 Записывает в CVarSetByMap[Name] значение SetByInt
638 Вызывает Visit(Name, Value, (EConsoleVariableFlags)(SetBy | GetPreviewFlagsOfCvar(*Name)))
```

<a id="sym-1191746"></a>

## IConsoleManager::VisitPlatformCVarsForEmulation::__anonb77a71fd0502

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 685 · function

```
IConsoleManager::VisitPlatformCVarsForEmulation::__anonb77a71fd0502(const TCHAR* Name, IConsoleObject* Obj)
```

Лямбда AST · строки 685–690

```
684 Захват лямбды — [&DefaultLevel, NewSection]
686 Если (Obj->TestFlags(ECVF_ScalabilityGroup))
688   Вызывает NewSection->Add(Name, FConfigValue(DefaultLevel))
```

<a id="sym-1191747"></a>

## IsArrayPriority

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 760 · function

```
bool IsArrayPriority(EConsoleVariableFlags Priority)
```

AST · строки 760–771

```
762 Записывает в Priority значение (EConsoleVariableFlags)(Priority & ECVF_SetByMask)
763 Возвращает Priority == ECVF_SetByPluginLowPriority || Priority == ECVF_SetByPluginHighPriority || Priority == ECVF_SetByHotfix || Priority == ECVF_SetByDeviceProfile || Priority == ECVF_SetByScalability || Priority == ECVF_SetByPreview || Priority == ECVF_SetByTemp
```

<a id="sym-1191748"></a>

## FConsoleVariableHistory::FindHighestPriorityAndTag

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 783 · function

```
void FConsoleVariableHistory::FindHighestPriorityAndTag(EConsoleVariableFlags MinPriority,EConsoleVariableFlags MaxPriority,EConsoleVariableFlags & OutFlags,FName & OutTag)
```

AST · строки 783–810

```
789 Записывает в OutTag значение NAME_None
790 Записывает в OutFlags значение MinPriority
792 Цикл — for (typename TSortedMap<int, TArray<FTaggedHistoryData>>::TReverseIterator It(History); It; ++It)
794   Если (It.Value().Num() > 0)
796     Если (((EConsoleVariableFlags)It.Key() <= MaxPriority) && ((EConsoleVariableFlags)It.Key() >= MinPriority))
799       Записывает в OutTag значение It.Value().Last().Key
800       Записывает в OutFlags значение (EConsoleVariableFlags)(It.Key())
802       Если (OutFlags == ECVF_SetByConstructor)
804         Записывает в OutFlags значение SETBY_ERROR
806       Завершает вызов без значения
```

<a id="sym-1191749"></a>

## FConsoleVariableHistory::Track

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 819 · function

```
bool FConsoleVariableHistory::Track(const TCHAR * InValue,EConsoleVariableFlags Flags,FName Tag)
```

AST · строки 819–868

```
821 Объявляет — T LocalCopy;
822 Вызывает UE::ConsoleManager::Private::GetValueFromString<T>(LocalCopy, UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue(InValue))
824 Объявляет — EConsoleVariableFlags SetBy = (EConsoleVariableFlags)(Flags & ECVF_SetByMask);
825 Объявляет — TArray<FTaggedHistoryData>& ValueArray = History.FindOrAdd((int)SetBy);
829 Если (Flags & ECVF_Set_ReplaceExistingTag)
831   Цикл — for (int32 Index = 0; Index < ValueArray.Num(); Index++)
833     Объявляет — FTaggedHistoryData& HistoryItem = ValueArray[Index];
834     Если (HistoryItem.Key == Tag)
836       Записывает в HistoryItem.Value значение LocalCopy
839       Возвращает Index == ValueArray.Num() - 1
844 Если (!IsArrayPriority(SetBy) && ValueArray.Num() > 0)
847   Записывает в ValueArray[0].Value значение LocalCopy
849 Иначе
854   Цикл — for (int32 Index = 0; Index < ValueArray.Num(); Index++)
856     Если (ValueArray[Index].Key == Tag)
858       Вызывает ValueArray.RemoveAt(Index)
859       Выходит из ближайшего цикла или switch — break;
864   Вызывает ValueArray.Emplace(Tag, LocalCopy)
867 Возвращает true
```

<a id="sym-1191750"></a>

## FConsoleVariableHistory::Unset

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 874 · function

```
bool FConsoleVariableHistory::Unset(EConsoleVariableFlags Flags,FName Tag)
```

AST · строки 874–921

```
876 Объявляет — EConsoleVariableFlags SetBy = (EConsoleVariableFlags)(Flags & ECVF_SetByMask);
878 Если (!History.Contains(SetBy))
880   Возвращает false
883 Объявляет — TArray<FTaggedHistoryData>& ValueArray = History[SetBy];
885 Объявляет — bool bUnsetSomething = false;
888 Если (Tag != NAME_None)
890   Если (IsArrayPriority(SetBy))
893     Цикл — for (auto It = ValueArray.CreateIterator(); It; ++It)
895       Если (It->Key == Tag)
897         Записывает в bUnsetSomething значение true
898         Вызывает It.RemoveCurrent()
903     Если (ValueArray.IsEmpty())
905       Вызывает History.Remove(SetBy)
908   Иначе
908     Если (ValueArray.Num() > 0 && ValueArray[0].Key == Tag)
910       Записывает в bUnsetSomething значение true
911       Вызывает History.Remove(SetBy)
914 Иначе
914   Если (ValueArray.Num() > 0)
916     Записывает в bUnsetSomething значение true
917     Вызывает History.Remove(SetBy)
920 Возвращает bUnsetSomething
```

<a id="sym-1191751"></a>

## FConsoleVariableHistory::GetMaxValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 923 · function

```
const FHistoryData & FConsoleVariableHistory::GetMaxValue(EConsoleVariableFlags & MaxSetBy)
```

Границы Ctags · строки 923–938

```
925 Цикл — for (typename TSortedMap<int, TArray<FTaggedHistoryData>>::TReverseIterator It(History); It; ++It)
927   Если (It.Value().Num() > 0)
929     Записывает в MaxSetBy значение (EConsoleVariableFlags)It.Key()
930     Возвращает It.Value().Last().Value
935 Записывает в MaxSetBy значение ECVF_SetByMask
936 Объявляет — static FHistoryData Default(T{});
937 Возвращает Default
```

<a id="sym-1191752"></a>

## FConsoleVariableHistory::Log

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 940 · function

```
void FConsoleVariableHistory::Log(FOutputDevice & Ar)
```

AST · строки 940–957

```
942 Вызывает Ar.Logf(TEXT("\nHISTORY"))
943 Объявляет — int Prio = 0;
944 Перебор — for (auto& Pri : History)
946   Перебор — for (FTaggedHistoryData& Pair : Pri.Value)
948     Объявляет — FString KeyStr = FString();
950     Вызывает Ar.Logf(TEXT("%s: %s%s"), GetConsoleVariableSetByName((EConsoleVariableFlags)(Pri.Key)), *TTypeToString<T>::ToString(Pair.Value.GetValueOnGameThread()), (Pair.Key != NAME_None) ? *FString::Printf(TEXT(" [%s]"), *Pair.Key.ToString()) : TEXT(""))
955   Операция — Prio++
```

<a id="sym-1191753"></a>

## FConsoleVariableExtendedData::FConsoleVariableExtendedData

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 969 · prototype

```
FConsoleVariableExtendedData::FConsoleVariableExtendedData(const T & DefaultValue,const TCHAR * Help,EConsoleVariableFlags Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191838)

<a id="sym-1191754"></a>

## FConsoleVariableExtendedData::~FConsoleVariableExtendedData

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 971 · function

```
FConsoleVariableExtendedData::~FConsoleVariableExtendedData()
```

AST · строки 971–984

```
974 Если (PriorityHistory != nullptr && PriorityHistory->bHasTaggedArrayData)
977   Перебор — for (auto Pair : UE::ConsoleManager::Private::TaggedCVars)
979     Вызывает Pair.Value->Remove(this)
982   Операция — delete PriorityHistory
```

<a id="sym-1191755"></a>

## FConsoleVariableExtendedData::ResolveContext

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 986 · function

```
FResolvedContext FConsoleVariableExtendedData::ResolveContext(const FSetContext & Context)
```

AST · строки 986–1034

```
988 Объявляет — FResolvedContext Resolved;
989 Записывает в Resolved.Flags значение Context.Flags
990 Записывает в Resolved.Tag значение Context.Tag
992 Объявляет — EConsoleVariableFlags HighestSetBy = ECVF_SetByConstructor;
993 Объявляет — FName HighestTag = NAME_None;
995 Если ((Context.PriorityMode == FSetContext::EPriorityMode::ReplaceCurrent) || (Context.TagMode == FSetContext::ETagMode::ReplaceCurrent))
998   Если (PriorityHistory == nullptr)
1000     Записывает в PriorityHistory значение new FConsoleVariableHistory<T>()
1001     Вызывает PriorityHistory->Track(*GetString(), ECVF_SetByConstructor, NAME_None)
1004   Вызывает PriorityHistory->FindHighestPriorityAndTag( Context.MinPriority, Context.MaxPriority, HighestSetBy, HighestTag)
1011 Если (Context.PriorityMode == FSetContext::EPriorityMode::ReplaceCurrent)
1013   Объявляет — EConsoleVariableFlags ExtraFlags = (EConsoleVariableFlags)(Context.Flags & ~ECVF_SetByMask);
1014   Записывает в Resolved.Flags значение (EConsoleVariableFlags)(HighestSetBy | ExtraFlags)
1015   Если (HighestSetBy == SETBY_ERROR)
1017     Вызывает UE_LOGF(LogConsoleManager, Display, "Trying to Replace Cvar=%ls Set By Constructor Value implicitly by calling SetWithCurrentPriority or ReplaceCurrentPriorityAndTag.\n" "This is not allowed, possible solutions:\n" "1. Use SetWithCurrentPriority or ReplaceCurrentPriorityAndTag with explicit MinPriority and MaxPriority values, with MinPriority >= ECVF_SetByScalability.\n" "2. Use explicit Set, Cvar->Set(<Value>, <SetByPriority>)", *IConsoleManager::Get().FindConsoleObjectName(this))
1023 Если (Context.TagMode == FSetContext::ETagMode::ReplaceCurrent)
1025   Записывает в Resolved.Tag значение HighestTag
1028 Если ((Context.TagMode == FSetContext::ETagMode::Replace))
1030   Записывает в Resolved.Flags значение (EConsoleVariableFlags)(Resolved.Flags | ECVF_Set_ReplaceExistingTag)
1033 Возвращает Resolved
```

<a id="sym-1191756"></a>

## FConsoleVariableExtendedData::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1039 · prototype

```
void FConsoleVariableExtendedData::SetInternal(const T & TypedValue,EConsoleVariableFlags SetBy)
```

Явное объявление · строки 1039–1039

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1191757"></a>

## FConsoleVariableExtendedData::SetInternalAndUpdateState

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1045 · function

```
void FConsoleVariableExtendedData::SetInternalAndUpdateState(const T & TypedValue,EConsoleVariableFlags SetBy)
```

AST · строки 1045–1049

```
1047 Вызывает SetInternal(TypedValue, SetBy)
1048 Вызывает OnChanged(SetBy, true)
```

<a id="sym-1191758"></a>

## FConsoleVariableExtendedData::GetPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1053 · prototype

```
TSharedPtr<IConsoleVariable> FConsoleVariableExtendedData::GetPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191844)

<a id="sym-1191759"></a>

## FConsoleVariableExtendedData::HasPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1054 · prototype

```
bool FConsoleVariableExtendedData::HasPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191843)

<a id="sym-1191760"></a>

## FConsoleVariableExtendedData::ClearPlatformVariables

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1055 · prototype

```
void FConsoleVariableExtendedData::ClearPlatformVariables(FName PlatformName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191845)

<a id="sym-1191761"></a>

## FConsoleVariableExtendedData::GetDefaultValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1064 · function

```
FString FConsoleVariableExtendedData::GetDefaultValue()
```

AST · строки 1064–1068

```
1067 Возвращает TTypeToString<T>::ToString(GetDefaultTypedValue())
```

<a id="sym-1191762"></a>

## FConsoleVariableExtendedData::GetDefaultTypedValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1070 · function

```
T FConsoleVariableExtendedData::GetDefaultTypedValue()
```

AST · строки 1070–1083

```
1073 Если (PriorityHistory != nullptr)
1076   Возвращает PriorityHistory->History[ECVF_SetByConstructor][0].Value.GetValueOnAnyThread()
1080 Объявляет — T ConstructorValue;
1081 Вызывает GetValue(ConstructorValue)
1082 Возвращает ConstructorValue
```

<a id="sym-1191763"></a>

## FConsoleVariableExtendedData::SetOtherPlatformValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1091 · function

```
void FConsoleVariableExtendedData::SetOtherPlatformValue(const TCHAR * InValue,EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 1091–1114

```
1094 Если (TrackHistory(InValue, SetBy, Tag) == false)
1096   Завершает вызов без значения
1100 Объявляет — uint32 CurrentSetBy = GetFlags() & ECVF_SetByMask;
1101 Объявляет — uint32 NewSetBy = SetBy & ECVF_SetByMask;
1103 Если (NewSetBy >= CurrentSetBy)
1106   Объявляет — T ConvertedValue;
1107   Вызывает UE::ConsoleManager::Private::GetValueFromString<T>(ConvertedValue, UE::ConfigUtilities::ConvertValueFromHumanFriendlyValue(InValue))
1109   Вызывает SetInternalAndUpdateState(ConvertedValue, (EConsoleVariableFlags)(SetBy | ECVF_Set_SetOnly_Unsafe))
1112   Вызывает SetFlags((EConsoleVariableFlags)((GetFlags() & ~ECVF_SetByMask) | NewSetBy))
```

<a id="sym-1191764"></a>

## FConsoleVariableExtendedData::TrackHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1121 · function

```
bool FConsoleVariableExtendedData::TrackHistory(const TCHAR * InValue,EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 1121–1150

```
1124 Если (PriorityHistory == nullptr)
1126   Записывает в PriorityHistory значение new FConsoleVariableHistory<T>()
1127   Вызывает PriorityHistory->Track(*GetString(), ECVF_SetByConstructor, NAME_None)
1130 Если (PriorityHistory->Track(InValue, SetBy, Tag) == false)
1132   Возвращает false
1136 Если (Tag != NAME_None)
1138   Объявляет — TSet<IConsoleVariable*>* TaggedSet = UE::ConsoleManager::Private::TaggedCVars.FindRef(Tag);
1139   Если (TaggedSet == nullptr)
1141     Записывает в TaggedSet значение UE::ConsoleManager::Private::TaggedCVars.Add(Tag, new TSet<IConsoleVariable*>())
1143   Вызывает TaggedSet->Add(this)
1146   Записывает в PriorityHistory->bHasTaggedArrayData значение true
1149 Возвращает true
```

<a id="sym-1191765"></a>

## FConsoleVariableExtendedData::GetHistorySize

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1152 · function

```
SIZE_T FConsoleVariableExtendedData::GetHistorySize()
```

AST · строки 1152–1159

```
1154 Если (PriorityHistory != nullptr)
1156   Возвращает PriorityHistory->History.GetAllocatedSize()
1158 Возвращает 0
```

<a id="sym-1191766"></a>

## FConsoleVariableExtendedData::LogHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1161 · function

```
void FConsoleVariableExtendedData::LogHistory(FOutputDevice & Ar)
```

AST · строки 1161–1167

```
1163 Если (PriorityHistory != nullptr)
1165   Вызывает PriorityHistory->Log(Ar)
```

<a id="sym-1191767"></a>

## FConsoleVariableExtendedData::PreprocessSet

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1169 · function

```
bool FConsoleVariableExtendedData::PreprocessSet(const TCHAR * InValue,EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 1169–1184

```
1173 Если (TrackHistory(InValue, SetBy, Tag) == false)
1175   Возвращает false
1178 Если (CanChange(SetBy) == false)
1180   Возвращает false
1183 Возвращает true
```

<a id="sym-1191768"></a>

## FConsoleVariableExtendedData::Unset

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1191 · function

```
void FConsoleVariableExtendedData::Unset(EConsoleVariableFlags SetBy,FName Tag)
```

AST с фрагментами · строки 1191–1241

```
1193 Если (PriorityHistory == nullptr)
1195   Завершает вызов без значения
1198 Объявляет — uint32 UnsetFlags = (uint32)SetBy & ECVF_SetFlagMask;
1202 Если ((SetBy & ECVF_SetByMask) == ECVF_SetByMask)
1204   Операция — #define RECURSE(x) Unset(EConsoleVariableFlags(ECVF_SetBy##x | UnsetFlags), Tag);
1205   Вызывает ENUMERATE_SET_BY(RECURSE)
1206   Операция — #undef RECURSE
1208   Завершает вызов без значения
1212 Если (PriorityHistory->Unset(SetBy, Tag) == false)
1214   Завершает вызов без значения
1217 Объявляет — uint32 CurrentPri = (uint32)this->Flags & ECVF_SetByMask;
1218 Объявляет — uint32 UnsetPri = (uint32)SetBy & ECVF_SetByMask;
1221 Если (UnsetPri >= CurrentPri)
1224   Объявляет — EConsoleVariableFlags NewSetBy;
1225   Объявляет — auto MaxValue = PriorityHistory->GetMaxValue(NewSetBy);
1228   Если (GetFlags() & ECVF_ScalabilityGroup)
1230     Обновляет UnsetFlags операцией |= с ECVF_Set_SetOnly_Unsafe
1233   Записывает в NewSetBy значение (EConsoleVariableFlags)(NewSetBy | UnsetFlags)
1235   Вызывает UE_LOGF(LogConsoleManager, Verbose, " |-> Unsetting %ls, now %ls", *IConsoleManager::Get().FindConsoleObjectName(this), *TTypeToString<T>::ToString(MaxValue.GetValueOnGameThread()))
1239   Вызывает SetInternalAndUpdateState(MaxValue.GetValueOnGameThread(), NewSetBy)
```

<a id="sym-1191769"></a>

## FConsoleVariableConversionHelper::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1249 · prototype

```
bool FConsoleVariableConversionHelper::GetBool(T Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191770"></a>

## FConsoleVariableConversionHelper::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1250 · prototype

```
int32 FConsoleVariableConversionHelper::GetInt(T Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191771"></a>

## FConsoleVariableConversionHelper::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1251 · prototype

```
float FConsoleVariableConversionHelper::GetFloat(T Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191772"></a>

## FConsoleVariableConversionHelper::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1252 · prototype

```
FString FConsoleVariableConversionHelper::GetString(T Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1191773"></a>

## FConsoleVariableConversionHelper::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1256 · function

```
bool FConsoleVariableConversionHelper::GetBool(bool Value)
```

AST · строки 1256–1259

```
1258 Возвращает Value
```

<a id="sym-1191774"></a>

## FConsoleVariableConversionHelper::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1260 · function

```
int32 FConsoleVariableConversionHelper::GetInt(bool Value)
```

Выбирает возвращаемое выражение по условию Value. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 1260–1263

```
1262 Возвращает Value ? 1 : 0
```

<a id="sym-1191775"></a>

## FConsoleVariableConversionHelper::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1264 · function

```
float FConsoleVariableConversionHelper::GetFloat(bool Value)
```

Выбирает возвращаемое выражение по условию Value. При истинном условии вычисляется 1.0f, при ложном — 0.0f.

AST · строки 1264–1267

```
1266 Возвращает Value ? 1.0f : 0.0f
```

<a id="sym-1191776"></a>

## FConsoleVariableConversionHelper::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1268 · function

```
FString FConsoleVariableConversionHelper::GetString(bool Value)
```

AST · строки 1268–1271

```
1270 Возвращает Value ? TEXT("true") : TEXT("false")
```

<a id="sym-1191777"></a>

## FConsoleVariableConversionHelper::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1274 · function

```
bool FConsoleVariableConversionHelper::GetBool(int32 Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 1274–1277

```
1276 Возвращает Value != 0
```

<a id="sym-1191778"></a>

## FConsoleVariableConversionHelper::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1278 · function

```
int32 FConsoleVariableConversionHelper::GetInt(int32 Value)
```

AST · строки 1278–1281

```
1280 Возвращает Value
```

<a id="sym-1191779"></a>

## FConsoleVariableConversionHelper::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1282 · function

```
float FConsoleVariableConversionHelper::GetFloat(int32 Value)
```

AST · строки 1282–1285

```
1284 Возвращает (float)Value
```

<a id="sym-1191780"></a>

## FConsoleVariableConversionHelper::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1286 · function

```
FString FConsoleVariableConversionHelper::GetString(int32 Value)
```

AST · строки 1286–1289

```
1288 Возвращает FString::Printf(TEXT("%d"), Value)
```

<a id="sym-1191781"></a>

## FConsoleVariableConversionHelper::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1292 · function

```
bool FConsoleVariableConversionHelper::GetBool(float Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.0f.

AST · строки 1292–1295

```
1294 Возвращает Value != 0.0f
```

<a id="sym-1191782"></a>

## FConsoleVariableConversionHelper::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1296 · function

```
int32 FConsoleVariableConversionHelper::GetInt(float Value)
```

AST · строки 1296–1299

```
1298 Возвращает (int32)Value
```

<a id="sym-1191783"></a>

## FConsoleVariableConversionHelper::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1300 · function

```
float FConsoleVariableConversionHelper::GetFloat(float Value)
```

AST · строки 1300–1303

```
1302 Возвращает Value
```

<a id="sym-1191784"></a>

## FConsoleVariableConversionHelper::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1304 · function

```
FString FConsoleVariableConversionHelper::GetString(float Value)
```

AST · строки 1304–1308

```
1306 Объявляет — UE::ConsoleManager::Private::FConsoleManagerLocaleScope LocaleScope;
1307 Возвращает FString::Printf(TEXT("%g"), Value)
```

<a id="sym-1191785"></a>

## FConsoleVariableConversionHelper::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1311 · function

```
bool FConsoleVariableConversionHelper::GetBool(FString Value)
```

AST · строки 1311–1316

```
1313 Объявляет — bool OutValue = false;
1314 Вызывает TTypeFromString<bool>::FromString(OutValue, *Value)
1315 Возвращает OutValue
```

<a id="sym-1191786"></a>

## FConsoleVariableConversionHelper::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1317 · function

```
int32 FConsoleVariableConversionHelper::GetInt(FString Value)
```

AST · строки 1317–1322

```
1319 Объявляет — int32 OutValue = 0;
1320 Вызывает TTypeFromString<int32>::FromString(OutValue, *Value)
1321 Возвращает OutValue
```

<a id="sym-1191787"></a>

## FConsoleVariableConversionHelper::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1323 · function

```
float FConsoleVariableConversionHelper::GetFloat(FString Value)
```

AST · строки 1323–1328

```
1325 Объявляет — float OutValue = 0.0f;
1326 Вызывает UE::ConsoleManager::Private::GetValueFromString<float>(OutValue, *Value)
1327 Возвращает OutValue
```

<a id="sym-1191788"></a>

## FConsoleVariableConversionHelper::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1329 · function

```
FString FConsoleVariableConversionHelper::GetString(FString Value)
```

AST · строки 1329–1332

```
1331 Возвращает Value
```

<a id="sym-1191789"></a>

## FConsoleVariable::FConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1345 · function

```
FConsoleVariable::FConsoleVariable(T DefaultValue,const TCHAR * Help,EConsoleVariableFlags Flags,IConsoleVariable * Parent=nullptr)
```

AST · строки 1345–1352

```
1346 Инициализирует — : FConsoleVariableExtendedData<T>(DefaultValue, Help, Flags) , Data(DefaultValue) #if ALLOW_OTHER_PLATFORM_CONFIG , ParentVariable(Parent)
1351 Пустое тело функции.
```

<a id="sym-1191790"></a>

## FConsoleVariable::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1356 · function

```
void FConsoleVariable::Release()
```

AST · строки 1356–1359

```
1358 Операция — delete this
```

<a id="sym-1191791"></a>

## FConsoleVariable::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1361 · function

```
void FConsoleVariable::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 1361–1374

```
1364 Если (this->TrackHistory(Value, Context.Flags, Context.Tag) == false)
1366   Завершает вызов без значения
1369 Если (CanChange(Context.Flags))
1371   Вызывает UE::ConsoleManager::Private::GetValueFromString<T>(Data.ShadowedValue[0], Value)
1372   Вызывает OnChanged(Context.Flags, false)
```

<a id="sym-1191792"></a>

## FConsoleVariable::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1376 · function

```
bool FConsoleVariable::GetBool() const
```

AST · строки 1376–1376

```
1376 Возвращает FConsoleVariableConversionHelper<T>::GetBool(Value())
```

<a id="sym-1191793"></a>

## FConsoleVariable::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1377 · function

```
int32 FConsoleVariable::GetInt() const
```

AST · строки 1377–1377

```
1377 Возвращает FConsoleVariableConversionHelper<T>::GetInt(Value())
```

<a id="sym-1191794"></a>

## FConsoleVariable::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1378 · function

```
float FConsoleVariable::GetFloat() const
```

AST · строки 1378–1378

```
1378 Возвращает FConsoleVariableConversionHelper<T>::GetFloat(Value())
```

<a id="sym-1191795"></a>

## FConsoleVariable::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1379 · function

```
FString FConsoleVariable::GetString() const
```

AST · строки 1379–1379

```
1379 Возвращает FConsoleVariableConversionHelper<T>::GetString(Value())
```

<a id="sym-1191796"></a>

## FConsoleVariable::IsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1381 · function

```
bool FConsoleVariable::IsVariableBool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1381–1381

```
1381 Возвращает false
```

<a id="sym-1191797"></a>

## FConsoleVariable::IsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1382 · function

```
bool FConsoleVariable::IsVariableInt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1382–1382

```
1382 Возвращает false
```

<a id="sym-1191798"></a>

## FConsoleVariable::IsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1383 · function

```
bool FConsoleVariable::IsVariableFloat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1383–1383

```
1383 Возвращает false
```

<a id="sym-1191799"></a>

## FConsoleVariable::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1384 · function

```
bool FConsoleVariable::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1384–1384

```
1384 Возвращает false
```

<a id="sym-1191800"></a>

## FConsoleVariable::AsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1386 · function

```
class:TConsoleVariableData * FConsoleVariable::AsVariableBool()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1386–1386

```
1386 Возвращает nullptr
```

<a id="sym-1191801"></a>

## FConsoleVariable::AsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1387 · function

```
class:TConsoleVariableData * FConsoleVariable::AsVariableInt()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1387–1387

```
1387 Возвращает nullptr
```

<a id="sym-1191802"></a>

## FConsoleVariable::AsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1388 · function

```
class:TConsoleVariableData * FConsoleVariable::AsVariableFloat()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1388–1388

```
1388 Возвращает nullptr
```

<a id="sym-1191803"></a>

## FConsoleVariable::AsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1389 · function

```
class:TConsoleVariableData * FConsoleVariable::AsVariableString()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1389–1389

```
1389 Возвращает nullptr
```

<a id="sym-1191804"></a>

## FConsoleVariable::GetParentObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1392 · function

```
IConsoleObject * FConsoleVariable::GetParentObject() const
```

AST · строки 1392–1395

```
1394 Возвращает ParentVariable
```

<a id="sym-1191805"></a>

## FConsoleVariable::Value

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1405 · function

```
const T & FConsoleVariable::Value() const
```

Границы Ctags · строки 1405–1410

```
1408 Объявляет — FConsoleVariable<T>* This = (FConsoleVariable<T>*)this;
1409 Возвращает This->Data.GetReferenceOnAnyThread()
```

<a id="sym-1191806"></a>

## FConsoleVariable::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1412 · function

```
void FConsoleVariable::SetInternal(const T & TypedValue,EConsoleVariableFlags SetBy)
```

AST · строки 1412–1415

```
1414 Записывает в Data.ShadowedValue[0] значение TypedValue
```

<a id="sym-1191807"></a>

## FConsoleVariable::OnChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1417 · function

```
void FConsoleVariable::OnChanged(EConsoleVariableFlags SetBy,bool bForce=false)
```

AST · строки 1417–1422

```
1420 Вызывает OnCVarChange(Data.ShadowedValue[1], Data.ShadowedValue[0], Flags, SetBy)
1421 Вызывает FConsoleVariableBase::OnChanged(SetBy, bForce)
```

<a id="sym-1191808"></a>

## FConsoleVariable::IsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1427 · function

```
bool FConsoleVariable::IsVariableBool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1427–1430

```
1429 Возвращает true
```

<a id="sym-1191809"></a>

## FConsoleVariable::IsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1431 · function

```
bool FConsoleVariable::IsVariableInt() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1431–1434

```
1433 Возвращает true
```

<a id="sym-1191810"></a>

## FConsoleVariable::IsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1435 · function

```
bool FConsoleVariable::IsVariableFloat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1435–1438

```
1437 Возвращает true
```

<a id="sym-1191811"></a>

## FConsoleVariable::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1439 · function

```
bool FConsoleVariable::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1439–1442

```
1441 Возвращает true
```

<a id="sym-1191812"></a>

## FConsoleVariable::AsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1447 · function

```
TConsoleVariableData<bool> * FConsoleVariable::AsVariableBool()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 1447–1450

```
1449 Возвращает &Data
```

<a id="sym-1191813"></a>

## FConsoleVariable::AsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1454 · function

```
TConsoleVariableData<int32> * FConsoleVariable::AsVariableInt()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 1454–1457

```
1456 Возвращает &Data
```

<a id="sym-1191814"></a>

## FConsoleVariable::AsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1461 · function

```
TConsoleVariableData<float> * FConsoleVariable::AsVariableFloat()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 1461–1464

```
1463 Возвращает &Data
```

<a id="sym-1191815"></a>

## FConsoleVariable::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1468 · function

```
void FConsoleVariable::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 1468–1475

```
1470 Если (PreprocessSet(Value, Context.Flags, Context.Tag))
1472   Записывает в Data.ShadowedValue[0] значение Value
1473   Вызывает OnChanged(Context.Flags)
```

<a id="sym-1191816"></a>

## FConsoleVariable::AsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1477 · function

```
TConsoleVariableData<FString> * FConsoleVariable::AsVariableString()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 1477–1480

```
1479 Возвращает &Data
```

<a id="sym-1191817"></a>

## FDelegatedConsoleVariable::FDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1491 · function

```
FDelegatedConsoleVariable::FDelegatedConsoleVariable(T InDefaultValue,TFunction<T ()> InGetter,TFunction<void (const T &)> InSetter,const TCHAR * Help,EConsoleVariableFlags InFlags)
```

AST · строки 1491–1505

```
1497 Инициализирует — : FConsoleVariableBase(Help, InFlags) , DefaultValue(MoveTemp(InDefaultValue)) , Getter(MoveTemp(InGetter)) , Setter(MoveTemp(InSetter))
1502 Вызывает check(Getter)
1503 Вызывает check(Setter)
1504 Вызывает check(!(InFlags & ECVF_RenderThreadSafe))
```

<a id="sym-1191818"></a>

## FDelegatedConsoleVariable::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1507 · function

```
void FDelegatedConsoleVariable::Release()
```

AST · строки 1507–1507

```
1507 Операция — delete this
```

<a id="sym-1191819"></a>

## FDelegatedConsoleVariable::ResolveContext

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1509 · function

```
FResolvedContext FDelegatedConsoleVariable::ResolveContext(const FSetContext & Context)
```

AST · строки 1509–1513

```
1512 Возвращает FResolvedContext{ Context.Flags, Context.Tag }
```

<a id="sym-1191820"></a>

## FDelegatedConsoleVariable::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1515 · function

```
void FDelegatedConsoleVariable::Set(const TCHAR * Value,const FResolvedContext & Context)
```

AST · строки 1515–1524

```
1517 Если (CanChange(Context.Flags))
1519   Объявляет — T ParsedValue;
1520   Вызывает UE::ConsoleManager::Private::GetValueFromString<T>(ParsedValue, Value)
1521   Вызывает Setter(ParsedValue)
1522   Вызывает OnChanged(Context.Flags, false)
```

<a id="sym-1191821"></a>

## FDelegatedConsoleVariable::Unset

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1526 · function

```
void FDelegatedConsoleVariable::Unset(EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 1526–1529

```
1527 Пустое тело функции.
```

<a id="sym-1191822"></a>

## FDelegatedConsoleVariable::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1531 · function

```
bool FDelegatedConsoleVariable::GetBool() const
```

AST · строки 1531–1531

```
1531 Возвращает FConsoleVariableConversionHelper<T>::GetBool(Getter())
```

<a id="sym-1191823"></a>

## FDelegatedConsoleVariable::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1532 · function

```
int32 FDelegatedConsoleVariable::GetInt() const
```

AST · строки 1532–1532

```
1532 Возвращает FConsoleVariableConversionHelper<T>::GetInt(Getter())
```

<a id="sym-1191824"></a>

## FDelegatedConsoleVariable::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1533 · function

```
float FDelegatedConsoleVariable::GetFloat() const
```

AST · строки 1533–1533

```
1533 Возвращает FConsoleVariableConversionHelper<T>::GetFloat(Getter())
```

<a id="sym-1191825"></a>

## FDelegatedConsoleVariable::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1534 · function

```
FString FDelegatedConsoleVariable::GetString() const
```

AST · строки 1534–1534

```
1534 Возвращает FConsoleVariableConversionHelper<T>::GetString(Getter())
```

<a id="sym-1191826"></a>

## FDelegatedConsoleVariable::GetDefaultValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1536 · function

```
FString FDelegatedConsoleVariable::GetDefaultValue()
```

AST · строки 1536–1539

```
1538 Возвращает TTypeToString<T>::ToString(DefaultValue)
```

<a id="sym-1191827"></a>

## FDelegatedConsoleVariable::LogHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1542 · function

```
void FDelegatedConsoleVariable::LogHistory(FOutputDevice & Ar)
```

AST · строки 1542–1542

```
1542 Пустое тело функции.
```

<a id="sym-1191828"></a>

## FDelegatedConsoleVariable::GetHistorySize

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1543 · function

```
SIZE_T FDelegatedConsoleVariable::GetHistorySize()
```

AST · строки 1543–1543

```
1543 Возвращает 0
```

<a id="sym-1191829"></a>

## FDelegatedConsoleVariable::GetPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1546 · function

```
TSharedPtr<IConsoleVariable> FDelegatedConsoleVariable::GetPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1546–1546

```
1546 Возвращает nullptr
```

<a id="sym-1191830"></a>

## FDelegatedConsoleVariable::HasPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1547 · function

```
bool FDelegatedConsoleVariable::HasPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1547–1547

```
1547 Возвращает false
```

<a id="sym-1191831"></a>

## FDelegatedConsoleVariable::SetOtherPlatformValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1548 · function

```
void FDelegatedConsoleVariable::SetOtherPlatformValue(const TCHAR * InValue,EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 1548–1548

```
1548 Пустое тело функции.
```

<a id="sym-1191832"></a>

## FDelegatedConsoleVariable::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1558 · function

```
void FDelegatedConsoleVariable::Set(const TCHAR * Value,const FResolvedContext & Context)
```

AST · строки 1558–1567

```
1562 Если (CanChange(Context.Flags))
1564   Вызывает Setter(FString(Value))
1565   Вызывает OnChanged(Context.Flags, false)
```

<a id="sym-1191833"></a>

## FConsoleManager::RegisterDelegatedConsoleVariableImpl

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1570 · function

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariableImpl(const TCHAR * Name,T DefaultValue,TFunction<T ()> Getter,TFunction<void (const T &)> Setter,const TCHAR * Help,uint32 Flags)
```

AST · строки 1570–1583

```
1575 Возвращает AddConsoleObject( Name, new FDelegatedConsoleVariable<T>( MoveTemp(DefaultValue), MoveTemp(Getter), MoveTemp(Setter), Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191834"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1585 · function

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,int32 DefaultValue,TFunction<int32 ()> Getter,TFunction<void (const int32 &)> Setter,const TCHAR * Help,uint32 Flags)
```

AST · строки 1585–1588

```
1587 Возвращает RegisterDelegatedConsoleVariableImpl(Name, DefaultValue, MoveTemp(Getter), MoveTemp(Setter), Help, Flags)
```

<a id="sym-1191835"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1590 · function

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,float DefaultValue,TFunction<float ()> Getter,TFunction<void (const float &)> Setter,const TCHAR * Help,uint32 Flags)
```

AST · строки 1590–1593

```
1592 Возвращает RegisterDelegatedConsoleVariableImpl(Name, DefaultValue, MoveTemp(Getter), MoveTemp(Setter), Help, Flags)
```

<a id="sym-1191836"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1595 · function

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,bool DefaultValue,TFunction<bool ()> Getter,TFunction<void (const bool &)> Setter,const TCHAR * Help,uint32 Flags)
```

AST · строки 1595–1598

```
1597 Возвращает RegisterDelegatedConsoleVariableImpl(Name, DefaultValue, MoveTemp(Getter), MoveTemp(Setter), Help, Flags)
```

<a id="sym-1191837"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1600 · function

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,const FString & DefaultValue,TFunction<FString ()> Getter,TFunction<void (const FString &)> Setter,const TCHAR * Help,uint32 Flags)
```

AST · строки 1600–1603

```
1602 Возвращает RegisterDelegatedConsoleVariableImpl(Name, DefaultValue, MoveTemp(Getter), MoveTemp(Setter), Help, Flags)
```

<a id="sym-1191838"></a>

## FConsoleVariableExtendedData::FConsoleVariableExtendedData

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1606 · function

```
FConsoleVariableExtendedData::FConsoleVariableExtendedData(const T & DefaultValue,const TCHAR * Help,EConsoleVariableFlags Flags)
```

AST · строки 1606–1610

```
1607 Инициализирует — : FConsoleVariableBase(Help, Flags)
1608 Пустое тело функции.
```

<a id="sym-1191839"></a>

## FindOrCreateTypedPlatformCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1619 · function

```
FConsoleVariable<T> * FindOrCreateTypedPlatformCVar(FConsoleVariableExtendedData<T> * CVar,FName PlatformKey)
```

AST · строки 1619–1635

```
1621 Объявляет — FRWScopeLock Lock(CVar->PlatformValuesLock, SLT_Write);
1622 Объявляет — TSharedPtr<IConsoleVariable> PlatformCVar = CVar->PlatformValues.FindRef(PlatformKey);
1623 Если (!PlatformCVar.IsValid())
1625   Записывает в PlatformCVar значение TSharedPtr<IConsoleVariable>(new FConsoleVariable(CVar->GetDefaultTypedValue(), TEXT("Platform CVar copy"), (EConsoleVariableFlags)(CVar->GetFlags() & ~ECVF_SetByMask), CVar))
1628   Вызывает CVar->PlatformValues.Add(PlatformKey, PlatformCVar)
1631   Вызывает GetManager().OnCreatedPlatformCVar(CVar, PlatformCVar, PlatformKey)
1634 Возвращает static_cast<FConsoleVariable<T>*>(PlatformCVar.Get())
```

<a id="sym-1191840"></a>

## FindOrCreatePlatformCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1640 · function

```
FConsoleVariableBase * FindOrCreatePlatformCVar(IConsoleVariable * CVar,FName PlatformKey)
```

AST · строки 1640–1649

```
1642 Если (CVar->IsVariableBool())
1642   Возвращает FindOrCreateTypedPlatformCVar(static_cast<FConsoleVariableExtendedData<bool>*>(CVar), PlatformKey)
1643 Если (CVar->IsVariableInt())
1643   Возвращает FindOrCreateTypedPlatformCVar(static_cast<FConsoleVariableExtendedData<int32>*>(CVar), PlatformKey)
1644 Если (CVar->IsVariableFloat())
1644   Возвращает FindOrCreateTypedPlatformCVar(static_cast<FConsoleVariableExtendedData<float>*>(CVar), PlatformKey)
1645 Если (CVar->IsVariableString())
1645   Возвращает FindOrCreateTypedPlatformCVar(static_cast<FConsoleVariableExtendedData<FString>*>(CVar), PlatformKey)
1647 Вызывает unimplemented()
1648 Возвращает nullptr
```

<a id="sym-1191841"></a>

## MakePlatformKey

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1660 · function

```
FName MakePlatformKey(FName PlatformName,const FString & DeviceProfileName)
```

AST · строки 1660–1668

```
1663 Если (DeviceProfileName == GSpecialDPNameForPremadePlatformKey || PlatformName == NAME_None)
1665   Возвращает PlatformName
1667 Возвращает *(PlatformName.ToString() + TEXT("/") + (DeviceProfileName.Len() ? DeviceProfileName : PlatformName.ToString()))
```

<a id="sym-1191842"></a>

## CheckForRemappedDP

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1670 · function

```
FString CheckForRemappedDP(FName PlatformName,const FString & DeviceProfileName)
```

AST · строки 1670–1683

```
1673 Если (DeviceProfileName == TEXT(""))
1675   Объявляет — FName MappedOverride = ConsoleVariablePlatformMapping::GetPlatformToDeviceProfileMapping(PlatformName);
1676   Если (MappedOverride != NAME_None)
1678     Возвращает MappedOverride.ToString()
1682 Возвращает DeviceProfileName
```

<a id="sym-1191843"></a>

## FConsoleVariableExtendedData::HasPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1686 · function

```
bool FConsoleVariableExtendedData::HasPlatformValueVariable(FName PlatformName,const FString & InDeviceProfileName)
```

AST · строки 1686–1693

```
1688 Объявляет — FString DeviceProfileName = CheckForRemappedDP(PlatformName, InDeviceProfileName);
1691 Объявляет — FRWScopeLock Lock(PlatformValuesLock, SLT_Write);
1692 Возвращает PlatformValues.Contains(MakePlatformKey(PlatformName, DeviceProfileName))
```

<a id="sym-1191844"></a>

## FConsoleVariableExtendedData::GetPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1696 · function

```
TSharedPtr<IConsoleVariable> FConsoleVariableExtendedData::GetPlatformValueVariable(FName PlatformName,const FString & InDeviceProfileName)
```

AST · строки 1696–1719

```
1698 Объявляет — FString DeviceProfileName = CheckForRemappedDP(PlatformName, InDeviceProfileName);
1702 Если (DeviceProfileName != GSpecialDPNameForPremadePlatformKey)
1705   Вызывает IConsoleManager::Get().LoadAllPlatformCVars(PlatformName, DeviceProfileName)
1711 Если (!HasPlatformValueVariable(PlatformName, DeviceProfileName))
1713   Вызывает FindOrCreatePlatformCVar(this, MakePlatformKey(PlatformName, DeviceProfileName))
1717 Объявляет — FRWScopeLock Lock(PlatformValuesLock, SLT_Write);
1718 Возвращает PlatformValues.FindRef(MakePlatformKey(PlatformName, DeviceProfileName))
```

<a id="sym-1191845"></a>

## FConsoleVariableExtendedData::ClearPlatformVariables

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1722 · function

```
void FConsoleVariableExtendedData::ClearPlatformVariables(FName PlatformName)
```

AST · строки 1722–1734

```
1724 Объявляет — FRWScopeLock Lock(PlatformValuesLock, SLT_Write);
1726 Если (PlatformName == NAME_None)
1728   Вызывает PlatformValues.Empty()
1730 Иначе
1732   Вызывает PlatformValues.Remove(PlatformName)
```

<a id="sym-1191846"></a>

## FConsoleVariableRef::FConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1752 · function

```
FConsoleVariableRef::FConsoleVariableRef(T & InRefValue,const TCHAR * Help,EConsoleVariableFlags Flags)
```

AST · строки 1752–1757

```
1753 Инициализирует — : FConsoleVariableExtendedData<T>(InRefValue, Help, Flags) , RefValue(InRefValue) , MainValue(InRefValue)
1756 Пустое тело функции.
```

<a id="sym-1191847"></a>

## FConsoleVariableRef::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1761 · function

```
void FConsoleVariableRef::Release()
```

AST · строки 1761–1764

```
1763 Операция — delete this
```

<a id="sym-1191848"></a>

## FConsoleVariableRef::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1766 · function

```
void FConsoleVariableRef::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 1766–1778

```
1768 Если (this->TrackHistory(Value, Context.Flags, Context.Tag) == false)
1770   Завершает вызов без значения
1773 Если (CanChange(Context.Flags))
1775   Вызывает UE::ConsoleManager::Private::GetValueFromString<T>(MainValue, Value)
1776   Вызывает OnChanged(Context.Flags)
```

<a id="sym-1191849"></a>

## FConsoleVariableRef::IsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1780 · function

```
bool FConsoleVariableRef::IsVariableBool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1780–1780

```
1780 Возвращает false
```

<a id="sym-1191850"></a>

## FConsoleVariableRef::IsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1781 · function

```
bool FConsoleVariableRef::IsVariableInt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1781–1781

```
1781 Возвращает false
```

<a id="sym-1191851"></a>

## FConsoleVariableRef::IsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1782 · function

```
bool FConsoleVariableRef::IsVariableFloat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1782–1782

```
1782 Возвращает false
```

<a id="sym-1191852"></a>

## FConsoleVariableRef::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1783 · function

```
bool FConsoleVariableRef::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1783–1783

```
1783 Возвращает false
```

<a id="sym-1191853"></a>

## FConsoleVariableRef::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1785 · function

```
bool FConsoleVariableRef::GetBool() const
```

AST · строки 1785–1785

```
1785 Возвращает FConsoleVariableConversionHelper<T>::GetBool(Value())
```

<a id="sym-1191854"></a>

## FConsoleVariableRef::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1786 · function

```
int32 FConsoleVariableRef::GetInt() const
```

AST · строки 1786–1786

```
1786 Возвращает FConsoleVariableConversionHelper<T>::GetInt(Value())
```

<a id="sym-1191855"></a>

## FConsoleVariableRef::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1787 · function

```
float FConsoleVariableRef::GetFloat() const
```

AST · строки 1787–1787

```
1787 Возвращает FConsoleVariableConversionHelper<T>::GetFloat(Value())
```

<a id="sym-1191856"></a>

## FConsoleVariableRef::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1788 · function

```
FString FConsoleVariableRef::GetString() const
```

AST · строки 1788–1788

```
1788 Возвращает FConsoleVariableConversionHelper<T>::GetString(Value())
```

<a id="sym-1191857"></a>

## FConsoleVariableRef::Value

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1797 · function

```
const T & FConsoleVariableRef::Value() const
```

Границы Ctags · строки 1797–1802

```
1799 Объявляет — uint32 Index = GetShadowIndex();
1800 Вызывает checkSlow(Index < 2)
1801 Возвращает (Index == 0) ? MainValue : RefValue
```

<a id="sym-1191858"></a>

## FConsoleVariableRef::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1804 · function

```
void FConsoleVariableRef::SetInternal(const T & TypedValue,EConsoleVariableFlags SetBy)
```

Выполняет присваивание MainValue из TypedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1804–1807

```
1806 Записывает в MainValue значение TypedValue
```

<a id="sym-1191859"></a>

## FConsoleVariableRef::OnChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1809 · function

```
void FConsoleVariableRef::OnChanged(EConsoleVariableFlags SetBy,bool bForce=false)
```

AST · строки 1809–1814

```
1812 Вызывает OnCVarChange(RefValue, MainValue, Flags, SetBy)
1813 Вызывает FConsoleVariableBase::OnChanged(SetBy, bForce)
```

<a id="sym-1191860"></a>

## FConsoleVariableRef::IsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1818 · function

```
bool FConsoleVariableRef::IsVariableBool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1818–1821

```
1820 Возвращает true
```

<a id="sym-1191861"></a>

## FConsoleVariableRef::IsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1824 · function

```
bool FConsoleVariableRef::IsVariableInt() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1824–1827

```
1826 Возвращает true
```

<a id="sym-1191862"></a>

## FConsoleVariableRef::IsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1830 · function

```
bool FConsoleVariableRef::IsVariableFloat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1830–1833

```
1832 Возвращает true
```

<a id="sym-1191863"></a>

## FConsoleVariableStringRef::FConsoleVariableStringRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1841 · function

```
FConsoleVariableStringRef::FConsoleVariableStringRef(FString & InRefValue,const TCHAR * Help,EConsoleVariableFlags Flags)
```

AST · строки 1841–1846

```
1842 Инициализирует — : FConsoleVariableExtendedData<FString>(FString(), Help, Flags) , RefValue(InRefValue) , MainValue(InRefValue)
1845 Пустое тело функции.
```

<a id="sym-1191864"></a>

## FConsoleVariableStringRef::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1850 · function

```
void FConsoleVariableStringRef::Release()
```

AST · строки 1850–1853

```
1852 Операция — delete this
```

<a id="sym-1191865"></a>

## FConsoleVariableStringRef::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1854 · function

```
void FConsoleVariableStringRef::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 1854–1861

```
1856 Если (PreprocessSet(Value, Context.Flags, Context.Tag))
1858   Записывает в MainValue значение Value
1859   Вызывает OnChanged(Context.Flags)
```

<a id="sym-1191866"></a>

## FConsoleVariableStringRef::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1862 · function

```
bool FConsoleVariableStringRef::GetBool() const
```

AST · строки 1862–1867

```
1864 Объявляет — bool Result = false;
1865 Вызывает TTypeFromString<bool>::FromString(Result, *MainValue)
1866 Возвращает Result
```

<a id="sym-1191867"></a>

## FConsoleVariableStringRef::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1868 · function

```
int32 FConsoleVariableStringRef::GetInt() const
```

AST · строки 1868–1873

```
1870 Объявляет — int32 Result = 0;
1871 Вызывает TTypeFromString<int32>::FromString(Result, *MainValue)
1872 Возвращает Result
```

<a id="sym-1191868"></a>

## FConsoleVariableStringRef::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1874 · function

```
float FConsoleVariableStringRef::GetFloat() const
```

AST · строки 1874–1879

```
1876 Объявляет — float Result = 0.0f;
1877 Вызывает UE::ConsoleManager::Private::GetValueFromString<float>(Result, *MainValue)
1878 Возвращает Result
```

<a id="sym-1191869"></a>

## FConsoleVariableStringRef::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1880 · function

```
FString FConsoleVariableStringRef::GetString() const
```

AST · строки 1880–1883

```
1882 Возвращает MainValue
```

<a id="sym-1191870"></a>

## FConsoleVariableStringRef::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1884 · function

```
bool FConsoleVariableStringRef::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1884–1887

```
1886 Возвращает true
```

<a id="sym-1191871"></a>

## FConsoleVariableStringRef::Value

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1896 · function

```
const FString & FConsoleVariableStringRef::Value() const
```

Границы Ctags · строки 1896–1901

```
1898 Объявляет — uint32 Index = GetShadowIndex();
1899 Вызывает checkSlow(Index < 2)
1900 Возвращает (Index == 0) ? MainValue : RefValue
```

<a id="sym-1191872"></a>

## FConsoleVariableStringRef::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1903 · function

```
void FConsoleVariableStringRef::SetInternal(const FString & TypedValue,EConsoleVariableFlags SetBy)
```

Выполняет присваивание MainValue из TypedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1903–1906

```
1905 Записывает в MainValue значение TypedValue
```

<a id="sym-1191873"></a>

## FConsoleVariableStringRef::OnChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1908 · function

```
void FConsoleVariableStringRef::OnChanged(EConsoleVariableFlags SetBy,bool bForce=false)
```

AST · строки 1908–1913

```
1911 Вызывает OnCVarChange(RefValue, MainValue, Flags, SetBy)
1912 Вызывает FConsoleVariableBase::OnChanged(SetBy, bForce)
```

<a id="sym-1191874"></a>

## FConsoleVariableNameRef::FConsoleVariableNameRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1921 · function

```
FConsoleVariableNameRef::FConsoleVariableNameRef(FName & InRefValue,const TCHAR * Help,EConsoleVariableFlags Flags)
```

AST · строки 1921–1926

```
1922 Инициализирует — : FConsoleVariableExtendedData<FString>(FString(), Help, Flags) , RefValue(InRefValue) , MainValue(InRefValue)
1925 Пустое тело функции.
```

<a id="sym-1191875"></a>

## FConsoleVariableNameRef::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1930 · function

```
void FConsoleVariableNameRef::Release()
```

AST · строки 1930–1933

```
1932 Операция — delete this
```

<a id="sym-1191876"></a>

## FConsoleVariableNameRef::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1934 · function

```
void FConsoleVariableNameRef::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 1934–1943

```
1936 Вызывает TrackHistory(Value, Context.Flags, Context.Tag)
1938 Если (CanChange(Context.Flags))
1940   Записывает в MainValue значение FName(Value)
1941   Вызывает OnChanged(Context.Flags)
```

<a id="sym-1191877"></a>

## FConsoleVariableNameRef::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1944 · function

```
bool FConsoleVariableNameRef::GetBool() const
```

AST · строки 1944–1948

```
1946 Вызывает ensureMsgf(false, TEXT("Getting the bool value of a FName based CVar is not supported"))
1947 Возвращает false
```

<a id="sym-1191878"></a>

## FConsoleVariableNameRef::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1949 · function

```
int32 FConsoleVariableNameRef::GetInt() const
```

AST · строки 1949–1953

```
1951 Вызывает ensureMsgf(false, TEXT("Getting the integer value of a FName based CVar is not supported"))
1952 Возвращает 0
```

<a id="sym-1191879"></a>

## FConsoleVariableNameRef::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1954 · function

```
float FConsoleVariableNameRef::GetFloat() const
```

AST · строки 1954–1958

```
1956 Вызывает ensureMsgf(false, TEXT("Getting the float value of a FName based CVar is not supported"))
1957 Возвращает 0.0f
```

<a id="sym-1191880"></a>

## FConsoleVariableNameRef::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1959 · function

```
FString FConsoleVariableNameRef::GetString() const
```

Возвращает результат MainValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1959–1962

```
1961 Возвращает MainValue.ToString()
```

<a id="sym-1191881"></a>

## FConsoleVariableNameRef::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1963 · function

```
bool FConsoleVariableNameRef::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1963–1966

```
1965 Возвращает true
```

<a id="sym-1191882"></a>

## FConsoleVariableNameRef::Value

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1975 · function

```
const FName & FConsoleVariableNameRef::Value() const
```

Границы Ctags · строки 1975–1980

```
1977 Объявляет — uint32 Index = GetShadowIndex();
1978 Вызывает checkSlow(Index < 2)
1979 Возвращает (Index == 0) ? MainValue : RefValue
```

<a id="sym-1191883"></a>

## FConsoleVariableNameRef::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1982 · function

```
void FConsoleVariableNameRef::SetInternal(const FString & TypedValue,EConsoleVariableFlags SetBy)
```

AST · строки 1982–1985

```
1984 Записывает в MainValue значение FName(TypedValue)
```

<a id="sym-1191884"></a>

## FConsoleVariableNameRef::OnChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1987 · function

```
void FConsoleVariableNameRef::OnChanged(EConsoleVariableFlags SetBy,bool bForce=false)
```

AST · строки 1987–1992

```
1990 Вызывает OnCVarChange(RefValue, MainValue, Flags, SetBy)
1991 Вызывает FConsoleVariableBase::OnChanged(SetBy, bForce)
```

<a id="sym-1191885"></a>

## FConsoleVariableBitRef::FConsoleVariableBitRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 1999 · function

```
FConsoleVariableBitRef::FConsoleVariableBitRef(const TCHAR * FlagName,uint32 InBitNumber,uint8 * InForce0MaskPtr,uint8 * InForce1MaskPtr,const TCHAR * Help,EConsoleVariableFlags Flags)
```

AST · строки 1999–2002

```
2000 Инициализирует — : FConsoleVariableExtendedData<int>(0, Help, Flags), Force0MaskPtr(InForce0MaskPtr), Force1MaskPtr(InForce1MaskPtr), BitNumber(InBitNumber)
2001 Пустое тело функции.
```

<a id="sym-1191886"></a>

## FConsoleVariableBitRef::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2006 · function

```
void FConsoleVariableBitRef::Release()
```

AST · строки 2006–2009

```
2008 Операция — delete this
```

<a id="sym-1191887"></a>

## FConsoleVariableBitRef::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2010 · function

```
void FConsoleVariableBitRef::Set(const TCHAR * InValue,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 2010–2023

```
2012 Если (PreprocessSet(InValue, Context.Flags, Context.Tag))
2014   Объявляет — int32 Value = FCString::Atoi(InValue);
2016   Вызывает check(IsInGameThread())
2018   Вызывает FMath::SetBoolInBitField(Force0MaskPtr, BitNumber, Value == 0)
2019   Вызывает FMath::SetBoolInBitField(Force1MaskPtr, BitNumber, Value == 1)
2021   Вызывает OnChanged(Context.Flags, false)
```

<a id="sym-1191888"></a>

## FConsoleVariableBitRef::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2024 · function

```
bool FConsoleVariableBitRef::GetBool() const
```

AST · строки 2024–2027

```
2026 Возвращает GetInt() != 0
```

<a id="sym-1191889"></a>

## FConsoleVariableBitRef::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2028 · function

```
int32 FConsoleVariableBitRef::GetInt() const
```

AST · строки 2028–2043

```
2031 Вызывает check(IsInGameThread())
2033 Объявляет — bool Force0 = FMath::ExtractBoolFromBitfield(Force0MaskPtr, BitNumber);
2034 Объявляет — bool Force1 = FMath::ExtractBoolFromBitfield(Force1MaskPtr, BitNumber);
2036 Если (!Force0 && !Force1)
2039   Возвращает 2
2042 Возвращает Force1 ? 1 : 0
```

<a id="sym-1191890"></a>

## FConsoleVariableBitRef::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2044 · function

```
float FConsoleVariableBitRef::GetFloat() const
```

AST · строки 2044–2047

```
2046 Возвращает (float)GetInt()
```

<a id="sym-1191891"></a>

## FConsoleVariableBitRef::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2048 · function

```
FString FConsoleVariableBitRef::GetString() const
```

AST · строки 2048–2051

```
2050 Возвращает FString::Printf(TEXT("%d"), GetInt())
```

<a id="sym-1191892"></a>

## FConsoleVariableBitRef::SetInternal

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2059 · function

```
void FConsoleVariableBitRef::SetInternal(const int & TypedValue,EConsoleVariableFlags SetBy)
```

AST · строки 2059–2063

```
2061 Вызывает FMath::SetBoolInBitField(Force0MaskPtr, BitNumber, TypedValue == 0)
2062 Вызывает FMath::SetBoolInBitField(Force1MaskPtr, BitNumber, TypedValue == 1)
```

<a id="sym-1191893"></a>

## FConsoleManager::RegisterConsoleVariableBitRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2067 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableBitRef(const TCHAR * CVarName,const TCHAR * FlagName,uint32 BitNumber,uint8 * Force0MaskPtr,uint8 * Force1MaskPtr,const TCHAR * Help,uint32 Flags)
```

AST · строки 2067–2070

```
2069 Возвращает AddConsoleObject(CVarName, new FConsoleVariableBitRef(FlagName, BitNumber, Force0MaskPtr, Force1MaskPtr, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191894"></a>

## FRangedConsoleVariable::FRangedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2081 · function

```
FRangedConsoleVariable::FRangedConsoleVariable(const FString & Name,T DefaultValue,T MinValue,T MaxValue,const TCHAR * Help,EConsoleVariableFlags Flags,IConsoleVariable * Parent)
```

AST · строки 2081–2091

```
2082 Инициализирует — : FConsoleVariable<T>(DefaultValue, Help, Flags, Parent)
2084 Объявляет — FConsoleManager& Manager = (FConsoleManager&)IConsoleManager::Get();
2085 Записывает в Min значение Manager.RegisterConsoleVariable(*(Name + ".min"), MinValue, *FString::Printf(TEXT("The min value for CVar %s"), *Name), Flags)
2086 Записывает в Max значение Manager.RegisterConsoleVariable(*(Name + ".max"), MaxValue, *FString::Printf(TEXT("The max value for CVar %s"), *Name), Flags)
2089 Вызывает Min->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable*) { this->OnChangedDelegate().Broadcast(this); }))
2090 Вызывает Max->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable*) { this->OnChangedDelegate().Broadcast(this); }))
```

<a id="sym-1191895"></a>

## FRangedConsoleVariable::FRangedConsoleVariable::__anonb77a71fd0602

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2089 · function

```
FRangedConsoleVariable::FRangedConsoleVariable::__anonb77a71fd0602(IConsoleVariable*)
```

Лямбда AST · строки 2089–2089

```
2089 Захват лямбды — [this]
2089 Вызывает this->OnChangedDelegate().Broadcast(this)
```

<a id="sym-1191896"></a>

## FRangedConsoleVariable::FRangedConsoleVariable::__anonb77a71fd0702

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2090 · function

```
FRangedConsoleVariable::FRangedConsoleVariable::__anonb77a71fd0702(IConsoleVariable*)
```

Лямбда AST · строки 2090–2090

```
2090 Захват лямбды — [this]
2090 Вызывает this->OnChangedDelegate().Broadcast(this)
```

<a id="sym-1191897"></a>

## FRangedConsoleVariable::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2093 · function

```
bool FRangedConsoleVariable::GetBool() const
```

AST · строки 2093–2097

```
2095 Вызывает unimplemented()
2096 Возвращает false
```

<a id="sym-1191898"></a>

## FRangedConsoleVariable::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2098 · function

```
int32 FRangedConsoleVariable::GetInt() const
```

AST · строки 2098–2101

```
2100 Возвращает FMath::Clamp(Base::GetInt(), Min->GetInt(), Max->GetInt())
```

<a id="sym-1191899"></a>

## FRangedConsoleVariable::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2102 · function

```
float FRangedConsoleVariable::GetFloat() const
```

AST · строки 2102–2105

```
2104 Возвращает FMath::Clamp(Base::GetFloat(), Min->GetFloat(), Max->GetFloat())
```

<a id="sym-1191900"></a>

## FRangedConsoleVariable::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2106 · function

```
FString FRangedConsoleVariable::GetString() const
```

AST · строки 2106–2114

```
2108 Объявляет — T Value, MinValue, MaxValue;
2109 Вызывает this->GetValue(Value)
2110 Вызывает Min->GetValue(MinValue)
2111 Вызывает Max->GetValue(MaxValue)
2113 Возвращает LexToString(FMath::Clamp(Value, MinValue, MaxValue))
```

<a id="sym-1191901"></a>

## TAutoRangedConsoleVariable::TAutoRangedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2118 · function

```
TAutoRangedConsoleVariable::TAutoRangedConsoleVariable(IConsoleVariable * Parent,const TCHAR * Name,int32 DefaultValue,int32 MinValue,int32 MaxValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2118–2121

```
2119 Инициализирует — : TAutoConsoleVariable(GetManager().AddConsoleObject(Name, new FRangedConsoleVariable(Name, DefaultValue, MinValue, MaxValue, Help, (EConsoleVariableFlags)Flags, Parent))->AsVariable())
2120 Пустое тело функции.
```

<a id="sym-1191902"></a>

## TAutoRangedConsoleVariable::TAutoRangedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2124 · function

```
TAutoRangedConsoleVariable::TAutoRangedConsoleVariable(IConsoleVariable * Parent,const TCHAR * Name,float DefaultValue,float MinValue,float MaxValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2124–2127

```
2125 Инициализирует — : TAutoConsoleVariable(GetManager().AddConsoleObject(Name, new FRangedConsoleVariable(Name, DefaultValue, MinValue, MaxValue, Help, (EConsoleVariableFlags)Flags, Parent))->AsVariable())
2126 Пустое тело функции.
```

<a id="sym-1191903"></a>

## FConsoleManager::CallAllConsoleVariableSinks

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2129 · function

```
void FConsoleManager::CallAllConsoleVariableSinks()
```

AST · строки 2129–2142

```
2131 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ConsoleManager_CallAllConsoleVariableSinks)
2133 Если (bCallAllConsoleVariableSinks)
2135   Цикл — for (int32 i = 0; i < ConsoleVariableChangeSinks.Num(); ++i)
2137     Вызывает ConsoleVariableChangeSinks[i].ExecuteIfBound()
2140   Записывает в bCallAllConsoleVariableSinks значение false
```

<a id="sym-1191904"></a>

## FConsoleManager::RegisterConsoleVariableSink_Handle

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2144 · function

```
FConsoleVariableSinkHandle FConsoleManager::RegisterConsoleVariableSink_Handle(const FConsoleCommandDelegate & Command)
```

AST · строки 2144–2148

```
2146 Вызывает ConsoleVariableChangeSinks.Add(Command)
2147 Возвращает FConsoleVariableSinkHandle(Command.GetHandle())
```

<a id="sym-1191905"></a>

## FConsoleManager::UnregisterConsoleVariableSink_Handle

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2150 · function

```
void FConsoleManager::UnregisterConsoleVariableSink_Handle(FConsoleVariableSinkHandle Handle)
```

AST · строки 2150–2153

```
2152 Вызывает ConsoleVariableChangeSinks.RemoveAll([=](const FConsoleCommandDelegate& Delegate){ return Handle.HasSameHandle(Delegate); })
```

<a id="sym-1191906"></a>

## FConsoleManager::UnregisterConsoleVariableSink_Handle::__anonb77a71fd0802

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2152 · function

```
FConsoleManager::UnregisterConsoleVariableSink_Handle::__anonb77a71fd0802(const FConsoleCommandDelegate& Delegate)
```

Лямбда AST · строки 2152–2152

```
2152 Захват лямбды — [=]
2152 Возвращает Handle.HasSameHandle(Delegate)
```

<a id="sym-1191907"></a>

## FConsoleCommand::FConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2159 · function

```
FConsoleCommand::FConsoleCommand(const FConsoleCommandDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2159–2163

```
2160 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags ), Delegate( InitDelegate )
2162 Пустое тело функции.
```

<a id="sym-1191908"></a>

## FConsoleCommand::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2167 · function

```
void FConsoleCommand::Release()
```

AST · строки 2167–2170

```
2169 Операция — delete this
```

<a id="sym-1191909"></a>

## FConsoleCommand::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2172 · function

```
bool FConsoleCommand::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2172–2176

```
2175 Возвращает Delegate.ExecuteIfBound()
```

<a id="sym-1191910"></a>

## FConsoleCommandWithArgs::FConsoleCommandWithArgs

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2190 · function

```
FConsoleCommandWithArgs::FConsoleCommandWithArgs(const FConsoleCommandWithArgsDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2190–2194

```
2191 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags ), Delegate( InitDelegate )
2193 Пустое тело функции.
```

<a id="sym-1191911"></a>

## FConsoleCommandWithArgs::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2198 · function

```
void FConsoleCommandWithArgs::Release()
```

AST · строки 2198–2201

```
2200 Операция — delete this
```

<a id="sym-1191912"></a>

## FConsoleCommandWithArgs::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2203 · function

```
bool FConsoleCommandWithArgs::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами  Args . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2203–2206

```
2205 Возвращает Delegate.ExecuteIfBound( Args )
```

<a id="sym-1191913"></a>

## FConsoleCommandWithWorld::FConsoleCommandWithWorld

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2219 · function

```
FConsoleCommandWithWorld::FConsoleCommandWithWorld(const FConsoleCommandWithWorldDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2219–2223

```
2220 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags ), Delegate( InitDelegate )
2222 Пустое тело функции.
```

<a id="sym-1191914"></a>

## FConsoleCommandWithWorld::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2227 · function

```
void FConsoleCommandWithWorld::Release()
```

AST · строки 2227–2230

```
2229 Операция — delete this
```

<a id="sym-1191915"></a>

## FConsoleCommandWithWorld::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2232 · function

```
bool FConsoleCommandWithWorld::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами  InWorld . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2232–2235

```
2234 Возвращает Delegate.ExecuteIfBound( InWorld )
```

<a id="sym-1191916"></a>

## FConsoleCommandWithWorldAndArgs::FConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2248 · function

```
FConsoleCommandWithWorldAndArgs::FConsoleCommandWithWorldAndArgs(const FConsoleCommandWithWorldAndArgsDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2248–2252

```
2249 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags ), Delegate( InitDelegate )
2251 Пустое тело функции.
```

<a id="sym-1191917"></a>

## FConsoleCommandWithWorldAndArgs::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2256 · function

```
void FConsoleCommandWithWorldAndArgs::Release()
```

AST · строки 2256–2259

```
2258 Операция — delete this
```

<a id="sym-1191918"></a>

## FConsoleCommandWithWorldAndArgs::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2261 · function

```
bool FConsoleCommandWithWorldAndArgs::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами  Args, InWorld . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2261–2264

```
2263 Возвращает Delegate.ExecuteIfBound( Args, InWorld )
```

<a id="sym-1191919"></a>

## FConsoleCommanWithArgsAndOutputDevice::FConsoleCommanWithArgsAndOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2277 · function

```
FConsoleCommanWithArgsAndOutputDevice::FConsoleCommanWithArgsAndOutputDevice(const FConsoleCommandWithArgsAndOutputDeviceDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2277–2281

```
2278 Инициализирует — : FConsoleCommandBase(InitHelp, InitFlags), Delegate(InitDelegate)
2280 Пустое тело функции.
```

<a id="sym-1191920"></a>

## FConsoleCommanWithArgsAndOutputDevice::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2285 · function

```
void FConsoleCommanWithArgsAndOutputDevice::Release()
```

AST · строки 2285–2288

```
2287 Операция — delete this
```

<a id="sym-1191921"></a>

## FConsoleCommanWithArgsAndOutputDevice::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2290 · function

```
bool FConsoleCommanWithArgsAndOutputDevice::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами Args, OutputDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2290–2293

```
2292 Возвращает Delegate.ExecuteIfBound(Args, OutputDevice)
```

<a id="sym-1191922"></a>

## FConsoleCommandWithWorldArgsAndOutputDevice::FConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2306 · function

```
FConsoleCommandWithWorldArgsAndOutputDevice::FConsoleCommandWithWorldArgsAndOutputDevice(const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2306–2310

```
2307 Инициализирует — : FConsoleCommandBase(InitHelp, InitFlags), Delegate(InitDelegate)
2309 Пустое тело функции.
```

<a id="sym-1191923"></a>

## FConsoleCommandWithWorldArgsAndOutputDevice::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2314 · function

```
void FConsoleCommandWithWorldArgsAndOutputDevice::Release()
```

AST · строки 2314–2317

```
2316 Операция — delete this
```

<a id="sym-1191924"></a>

## FConsoleCommandWithWorldArgsAndOutputDevice::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2319 · function

```
bool FConsoleCommandWithWorldArgsAndOutputDevice::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами Args, InWorld, OutputDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2319–2322

```
2321 Возвращает Delegate.ExecuteIfBound(Args, InWorld, OutputDevice)
```

<a id="sym-1191925"></a>

## FConsoleCommandWithOutputDevice::FConsoleCommandWithOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2336 · function

```
FConsoleCommandWithOutputDevice::FConsoleCommandWithOutputDevice(const FConsoleCommandWithOutputDeviceDelegate & InitDelegate,const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2336–2340

```
2337 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags ), Delegate( InitDelegate )
2339 Пустое тело функции.
```

<a id="sym-1191926"></a>

## FConsoleCommandWithOutputDevice::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2344 · function

```
void FConsoleCommandWithOutputDevice::Release()
```

AST · строки 2344–2347

```
2346 Операция — delete this
```

<a id="sym-1191927"></a>

## FConsoleCommandWithOutputDevice::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2349 · function

```
bool FConsoleCommandWithOutputDevice::Execute(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & OutputDevice)
```

Возвращает результат Delegate.ExecuteIfBound с аргументами  OutputDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2349–2352

```
2351 Возвращает Delegate.ExecuteIfBound( OutputDevice )
```

<a id="sym-1191928"></a>

## FConsoleCommandExec::FConsoleCommandExec

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2365 · function

```
FConsoleCommandExec::FConsoleCommandExec(const TCHAR * InitHelp,const EConsoleVariableFlags InitFlags)
```

AST · строки 2365–2368

```
2366 Инициализирует — : FConsoleCommandBase( InitHelp, InitFlags )
2367 Пустое тело функции.
```

<a id="sym-1191929"></a>

## FConsoleCommandExec::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2372 · function

```
void FConsoleCommandExec::Release()
```

AST · строки 2372–2375

```
2374 Операция — delete this
```

<a id="sym-1191930"></a>

## FConsoleCommandExec::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2377 · function

```
bool FConsoleCommandExec::Execute(const TArray<FString> & Args,UWorld * InCmdWorld,FOutputDevice & OutputDevice)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2377–2380

```
2379 Возвращает false
```

<a id="sym-1191931"></a>

## FConsoleManager::FConsoleManager

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2384 · function

```
FConsoleManager::FConsoleManager()
```

AST · строки 2384–2388

```
2385 Инициализирует — : bHistoryWasLoaded(false) , ThreadPropagationCallback(0) , bCallAllConsoleVariableSinks(true)
2388 Пустое тело функции.
```

<a id="sym-1191932"></a>

## FConsoleManager::~FConsoleManager

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2390 · function

```
FConsoleManager::~FConsoleManager()
```

AST · строки 2390–2397

```
2392 Цикл — for (TMap<FString, IConsoleObject*>::TConstIterator PairIt(ConsoleObjects); PairIt; ++PairIt)
2394   Объявляет — IConsoleObject* Var = PairIt.Value();
2395   Операция — delete Var
```

<a id="sym-1191933"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2399 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,bool DefaultValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2399–2403

```
2401 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2402 Возвращает AddConsoleObject(Name, new FConsoleVariable<bool>(DefaultValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191934"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2405 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2405–2409

```
2407 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2408 Возвращает AddConsoleObject(Name, new FConsoleVariable<int32>(DefaultValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191935"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2411 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2411–2415

```
2413 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2414 Возвращает AddConsoleObject(Name, new FConsoleVariable<float>(DefaultValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191936"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2417 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2417–2421

```
2419 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2420 Возвращает RegisterConsoleVariable(Name, FString(DefaultValue), Help, Flags)
```

<a id="sym-1191937"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2423 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const FString & DefaultValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2423–2429

```
2426 Вызывает check((Flags & (uint32)ECVF_RenderThreadSafe) == 0)
2427 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2428 Возвращает AddConsoleObject(Name, new FConsoleVariable<FString>(DefaultValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191938"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2431 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2431–2435

```
2433 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2434 Возвращает AddConsoleObject(Name, new FConsoleVariableRef<bool>(RefValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191939"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2437 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2437–2441

```
2439 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2440 Возвращает AddConsoleObject(Name, new FConsoleVariableRef<int32>(RefValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191940"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2443 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2443–2447

```
2445 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2446 Возвращает AddConsoleObject(Name, new FConsoleVariableRef<float>(RefValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191941"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2449 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2449–2453

```
2451 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2452 Возвращает AddConsoleObject(Name, new FConsoleVariableStringRef(RefValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191942"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2455 · function

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FName & RefValue,const TCHAR * Help,uint32 Flags)
```

AST · строки 2455–2459

```
2457 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2458 Возвращает AddConsoleObject(Name, new FConsoleVariableNameRef(RefValue, Help, (EConsoleVariableFlags)Flags))->AsVariable()
```

<a id="sym-1191943"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2462 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command,uint32 Flags)
```

AST · строки 2462–2466

```
2464 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2465 Возвращает AddConsoleObject(Name, new FConsoleCommand(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191944"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2468 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,uint32 Flags)
```

AST · строки 2468–2472

```
2470 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2471 Возвращает AddConsoleObject(Name, new FConsoleCommandExec(Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191945"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2474 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command,uint32 Flags)
```

AST · строки 2474–2478

```
2476 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2477 Возвращает AddConsoleObject(Name, new FConsoleCommandWithArgs(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191946"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2480 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags)
```

AST · строки 2480–2484

```
2482 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2483 Возвращает AddConsoleObject(Name, new FConsoleCommandWithWorld(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191947"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2486 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command,uint32 Flags)
```

AST · строки 2486–2490

```
2488 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2489 Возвращает AddConsoleObject(Name, new FConsoleCommandWithWorldAndArgs(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191948"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2492 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags)
```

AST · строки 2492–2496

```
2494 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2495 Возвращает AddConsoleObject(Name, new FConsoleCommanWithArgsAndOutputDevice(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191949"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2498 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags)
```

AST · строки 2498–2502

```
2500 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2501 Возвращает AddConsoleObject(Name, new FConsoleCommandWithWorldArgsAndOutputDevice(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191950"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2504 · function

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags)
```

AST · строки 2504–2508

```
2506 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
2507 Возвращает AddConsoleObject(Name, new FConsoleCommandWithOutputDevice(Command, Help, (EConsoleVariableFlags)Flags))->AsCommand()
```

<a id="sym-1191951"></a>

## FConsoleManager::FindConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2511 · function

```
IConsoleVariable * FConsoleManager::FindConsoleVariable(const TCHAR * Name,bool bTrackFrequentCalls) const
```

AST · строки 2511–2526

```
2513 Объявляет — IConsoleObject* Obj = FindConsoleObject(Name, bTrackFrequentCalls);
2515 Если (Obj)
2517   Если (Obj->TestFlags(ECVF_Unregistered))
2519     Возвращает 0
2522   Возвращает Obj->AsVariable()
2525 Возвращает 0
```

<a id="sym-1191952"></a>

## FConsoleManager::FindConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2528 · function

```
IConsoleObject * FConsoleManager::FindConsoleObject(const TCHAR * Name,bool bTrackFrequentCalls) const
```

AST · строки 2528–2576

```
2530 Объявляет — IConsoleObject* CVar = FindConsoleObjectUnfiltered(Name);
2532 Ветка препроцессора — #if TRACK_CONSOLE_FIND_COUNT
2533   Если (bTrackFrequentCalls)
2535     Объявляет — const bool bEarlyAppPhase = GFrameCounter < 1000;
2536     Если (CVar)
2538       Операция — ++CVar->FindCallCount
2541       Если (bEarlyAppPhase && CVar->FindCallCount == 500)
2543         Вызывает UE_LOGF(LogConsoleManager, Warning, "Performance warning: Console object named '%ls' shows many (%d) FindConsoleObject() calls (consider caching e.g. using static)", Name, CVar->FindCallCount)
2546     Иначе
2548       Объявляет — static uint32 NullFindCallCount = 0;
2549       Объявляет — static TMap<FName, uint32> PerNameNullFindCallCount;
2551       Операция — ++NullFindCallCount
2552       Объявляет — FName CVarName(Name);
2553       Если (PerNameNullFindCallCount.FindOrAdd(Name)++ == 30)
2555         Вызывает UE_LOGF(LogConsoleManager, Warning, "Performance warning: Many (%d) failed FindConsoleObject() for '%ls'. ", PerNameNullFindCallCount[Name], Name)
2558       Если (NullFindCallCount == 500)
2560         Вызывает UE_LOGF(LogConsoleManager, Warning, "Performance warning: Many (%d) failed FindConsoleObject() across all CVars. Fail counts per name:", NullFindCallCount)
2561         Перебор — for (TPair<FName, uint32> Entry : PerNameNullFindCallCount)
2563           Вызывает UE_LOGF(LogConsoleManager, Warning, "   %ls : %d", *Entry.Key.ToString(), Entry.Value)
2570 Если (CVar && CVar->TestFlags(ECVF_CreatedFromIni))
2572   Возвращает nullptr
2575 Возвращает CVar
```

<a id="sym-1191953"></a>

## FConsoleManager::FindConsoleObjectUnfiltered

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2578 · function

```
IConsoleObject * FConsoleManager::FindConsoleObjectUnfiltered(const TCHAR * Name) const
```

AST · строки 2578–2583

```
2580 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
2581 Объявляет — IConsoleObject* Var = ConsoleObjects.FindRef(Name);
2582 Возвращает Var
```

<a id="sym-1191954"></a>

## FConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2585 · function

```
void FConsoleManager::UnregisterConsoleObject(IConsoleObject * CVar,bool bKeepState)
```

AST · строки 2585–2599

```
2587 Если (!CVar)
2589   Завершает вызов без значения
2591 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
2594 Объявляет — const FString ObjName = FindConsoleObjectName( CVar );
2595 Если ( !ObjName.IsEmpty() )
2597   Вызывает UnregisterConsoleObject(*ObjName, bKeepState)
```

<a id="sym-1191955"></a>

## FConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2602 · function

```
void FConsoleManager::UnregisterConsoleObject(const TCHAR * Name,bool bKeepState)
```

AST · строки 2602–2630

```
2604 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
2606 Объявляет — IConsoleObject* Object = FindConsoleObject(Name);
2608 Если (Object)
2610   Вызывает ConsoleObjectUnregisteredDelegate.Broadcast(Name, Object)
2612   Объявляет — IConsoleVariable* CVar = Object->AsVariable();
2614   Если (CVar)
2616     Вызывает ConsoleVariableUnregisteredDelegate.Broadcast(CVar)
2619   Если (CVar && bKeepState)
2622     Вызывает CVar->SetFlags(ECVF_Unregistered)
2624   Иначе
2626     Вызывает ConsoleObjects.Remove(Name)
2627     Вызывает Object->Release()
```

<a id="sym-1191956"></a>

## FConsoleManager::LoadHistoryIfNeeded

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2632 · function

```
void FConsoleManager::LoadHistoryIfNeeded()
```

AST · строки 2632–2673

```
2634 Если (bHistoryWasLoaded)
2636   Завершает вызов без значения
2639 Записывает в bHistoryWasLoaded значение true
2640 Вызывает HistoryEntriesMap.Reset()
2642 Объявляет — FConfigFile Ini;
2643 Вызывает FConfigContext::ReadSingleIntoLocalFile(Ini).Load(*(FPaths::GeneratedConfigDir() + TEXT("ConsoleHistory.ini")))
2645 Объявляет — const FString SectionName = "ConsoleHistory";
2646 Объявляет — const FName KeyName = "History";
2648 Перебор — for (const auto& ConfigPair : AsConst(Ini))
2650   Объявляет — FString HistoryKey;
2651   Если (ConfigPair.Key == SectionName)
2655   Иначе
2655     Если (ConfigPair.Key.StartsWith(SectionName))
2657       Записывает в HistoryKey значение ConfigPair.Key.Mid(SectionName.Len())
2659     Иначе
2661       Переходит к следующей итерации — continue;
2664   Объявляет — TArray<FString>& HistoryEntries = HistoryEntriesMap.FindOrAdd(HistoryKey);
2665   Перебор — for (const auto& ConfigSectionPair : ConfigPair.Value)
2667     Если (ConfigSectionPair.Key == KeyName)
2669       Вызывает HistoryEntries.Add(ConfigSectionPair.Value.GetValue())
```

<a id="sym-1191957"></a>

## FConsoleManager::SaveHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2675 · function

```
void FConsoleManager::SaveHistory()
```

AST · строки 2675–2695

```
2677 Объявляет — FConfigFile Ini;
2679 Объявляет — const FString SectionName = "ConsoleHistory";
2680 Объявляет — const FName KeyName = "History";
2682 Перебор — for (const auto& HistoryPair : HistoryEntriesMap)
2684   Объявляет — FString ConfigSectionName = FString::Printf(TEXT("%s%s"), *SectionName, *HistoryPair.Key);
2685   Перебор — for (const auto& HistoryEntry : HistoryPair.Value)
2687     Вызывает Ini.AddToSection(*ConfigSectionName, KeyName, HistoryEntry)
2691 Объявляет — const FString ConfigPath = FPaths::GeneratedConfigDir() + TEXT("ConsoleHistory.ini");
2693 Записывает в Ini.Dirty значение true
2694 Вызывает Ini.Write(ConfigPath)
```

<a id="sym-1191958"></a>

## FConsoleManager::ForEachConsoleObjectThatStartsWith

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2697 · function

```
void FConsoleManager::ForEachConsoleObjectThatStartsWith(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatStartsWith) const
```

AST · строки 2697–2714

```
2699 Вызывает check(Visitor.IsBound())
2700 Вызывает check(ThatStartsWith)
2703 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
2704 Цикл — for(TMap<FString, IConsoleObject*>::TConstIterator PairIt(ConsoleObjects); PairIt; ++PairIt)
2706   Объявляет — const FString& Name = PairIt.Key();
2707   Объявляет — IConsoleObject* CVar = PairIt.Value();
2709   Если (!CVar->IsShadowObject() && MatchPartialName(*Name, ThatStartsWith))
2711     Вызывает Visitor.Execute(*Name, CVar)
```

<a id="sym-1191959"></a>

## FConsoleManager::ForEachConsoleObjectThatContains

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2716 · function

```
void FConsoleManager::ForEachConsoleObjectThatContains(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatContains) const
```

AST · строки 2716–2761

```
2718 Вызывает check(Visitor.IsBound())
2719 Вызывает check(ThatContains)
2721 Объявляет — TArray<FString> ThatContainsArray;
2722 Вызывает FString(ThatContains).ParseIntoArray(ThatContainsArray, TEXT(" "), true)
2723 Объявляет — int32 ContainsStringLength = FCString::Strlen(ThatContains);
2726 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
2727 Цикл — for(TMap<FString, IConsoleObject*>::TConstIterator PairIt(ConsoleObjects); PairIt; ++PairIt)
2729   Объявляет — const FString& Name = PairIt.Key();
2730   Объявляет — IConsoleObject* CVar = PairIt.Value();
2732   Если (CVar->IsShadowObject())
2734     Переходит к следующей итерации — continue;
2736   Если (ContainsStringLength == 1)
2738     Если (MatchPartialName(*Name, ThatContains))
2740       Вызывает Visitor.Execute(*Name, CVar)
2743   Иначе
2745     Объявляет — bool bMatchesAll = true;
2747     Цикл — for (int32 MatchIndex = 0; MatchIndex < ThatContainsArray.Num(); MatchIndex++)
2749       Если (!MatchSubstring(*Name, *ThatContainsArray[MatchIndex]))
2751         Записывает в bMatchesAll значение false
2755     Если (bMatchesAll && ThatContainsArray.Num() > 0)
2757       Вызывает Visitor.Execute(*Name, CVar)
```

<a id="sym-1191960"></a>

## MultiLogf

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2764 · function

```
void MultiLogf(FOutputDevice * Device,FArchive * File,const FmtType & Fmt,Types...Args)
```

AST · строки 2764–2774

```
2766 Если (Device != nullptr)
2768   Вызывает Device->Logf(Fmt, Args...)
2770 Если (File != nullptr)
2772   Вызывает File->Logf(Fmt, Args...)
```

<a id="sym-1191961"></a>

## FConsoleManager::DumpObjects

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2776 · function

```
void FConsoleManager::DumpObjects(const TCHAR * Params,FOutputDevice & InAr,bool bDisplayCommands) const
```

AST · строки 2776–2898

```
2778 Объявляет — bool bShowHelp = FParse::Param(Params, TEXT("showhelp"));
2779 Объявляет — bool bShowDeprecated = FParse::Param(Params, TEXT("deprecated"));
2781 Объявляет — FString CSVFilename;
2782 Объявляет — bool bWriteToCSV = FParse::Value(Params, TEXT("-csv="), CSVFilename);
2783 Записывает в bWriteToCSV значение bWriteToCSV || FParse::Param(Params, TEXT("csv"))
2784 Объявляет — FString FilterSetBy;
2785 Вызывает FParse::Value(Params, TEXT("-setby="), FilterSetBy)
2786 Объявляет — FString Prefix = FParse::Token(Params, false);
2787 Если (Prefix.StartsWith(TEXT("-")))
2789   Записывает в Prefix значение TEXT("")
2793 Объявляет — TArray<FString> SortedKeys;
2794 Вызывает ConsoleObjects.GetKeys(SortedKeys)
2795 Вызывает SortedKeys.Sort()
2797 Объявляет — FOutputDevice* Log = nullptr;
2798 Объявляет — FArchive* CSV = nullptr;
2799 Если (bWriteToCSV)
2801   Если (CSVFilename.IsEmpty())
2803     Записывает в CSVFilename значение FPaths::Combine(FPaths::ProjectLogDir(), bDisplayCommands ? TEXT("ConsoleCommands.csv") : TEXT("ConsoleVars.csv"))
2805   Записывает в CSV значение IFileManager::Get().CreateFileWriter(*CSVFilename, FILEWRITE_AllowRead)
2806   Если (CSV == nullptr)
2808     Вызывает InAr.Logf(TEXT("Unable to create CSV file for writing: '%s'"), *CSVFilename)
2809     Завершает вызов без значения
2812   Вызывает InAr.Logf(TEXT("Dumping to CSV file: '%s'"), *CSVFilename)
2813   Если (bDisplayCommands)
2815     Вызывает CSV->Logf(TEXT("NAME%s"), bShowHelp ? TEXT(",HELP") : TEXT(""))
2817   Иначе
2819     Вызывает CSV->Logf(TEXT("NAME,VALUE,SETBY%s"), bShowHelp ? TEXT(",HELP") : TEXT(""))
2822 Иначе
2825   Записывает в Log значение &InAr
2828 Перебор — for (const FString& Key : SortedKeys)
2830   Если (Prefix.IsEmpty() || Key.StartsWith(Prefix))
2832     Объявляет — IConsoleObject* Obj = ConsoleObjects[Key];
2833     Объявляет — IConsoleVariable* CVar = Obj->AsVariable();
2834     Объявляет — IConsoleCommand* CCmd = Obj->AsCommand();
2836     Если (Obj->TestFlags(ECVF_Unregistered))
2838       Переходит к следующей итерации — continue;
2841     Объявляет — bool bDisplay = true;
2842     Обновляет bDisplay операцией &= с bShowDeprecated == Obj->IsDeprecated()
2843     Обновляет bDisplay операцией &= с bDisplayCommands ? CCmd != nullptr : CVar != nullptr
2844     Если (!bDisplay)
2846       Переходит к следующей итерации — continue;
2849     Объявляет — FString Annotation = Obj->IsDeprecated() ? TEXT(" [DEPRECATED]") : Obj->IsShadowObject() ? TEXT(" [SHADOW]") : TEXT("");
2855     Объявляет — FString Help;
2856     Если (bShowHelp)
2858       Записывает в Help значение FString(Obj->GetHelp()).TrimStartAndEnd()
2859       Если (bWriteToCSV)
2862         Записывает в Help значение FString::Printf(TEXT(",\"%s\""), *Help.Replace(TEXT("\n"), TEXT("\\n")))
2864       Иначе
2866         Записывает в Help значение FString::Printf(TEXT("\n%s\n "), *Help)
2870     Если (CCmd != nullptr)
2872       Вызывает MultiLogf(Log, CSV, TEXT("%s%s%s"), *Key, *Annotation, *Help)
2874     Если (CVar != nullptr)
2876       Объявляет — const TCHAR* SetBy = GetConsoleVariableSetByName(CVar->GetFlags());
2877       Если (FilterSetBy.Len() > 0 && SetBy != FilterSetBy)
2879         Переходит к следующей итерации — continue;
2883       Объявляет — FString Value = Obj->IsDeprecated() ? TEXT("<deprecated, can't show>") : CVar->GetString();
2885       Если (bWriteToCSV)
2887         Вызывает MultiLogf(Log, CSV, TEXT("%s%s,%s,%s%s"), *Key, *Annotation, *Value, SetBy, *Help)
2889       Иначе
2891         Вызывает MultiLogf(Log, CSV, TEXT("%s%s = \"%s\"      LastSetBy: %s%s"), *Key, *Annotation, *Value, SetBy, *Help)
2897 Операция — delete CSV
```

<a id="sym-1191962"></a>

## MakeUnknownCVarKey

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2902 · function

```
FString MakeUnknownCVarKey(const FString & CVarName,FName PlatformKey)
```

AST · строки 2902–2905

```
2904 Возвращает FString::Printf(TEXT("%s@%s"), *CVarName, *PlatformKey.ToString())
```

<a id="sym-1191963"></a>

## FConsoleManager::OnCreatedPlatformCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2907 · function

```
void FConsoleManager::OnCreatedPlatformCVar(IConsoleVariable * MainVariable,TSharedPtr<IConsoleVariable> PlatformVariable,FName PlatformKey)
```

AST · строки 2907–2927

```
2909 Объявляет — FString UnknownCVarKey = MakeUnknownCVarKey(FindConsoleObjectName(MainVariable), PlatformKey);
2911 Объявляет — FScopeLock Lock(&CachedPlatformsAndDeviceProfilesLock);
2914 Объявляет — TArray<TTuple<FString, EConsoleVariableFlags>*> LoadedValues;
2915 Вызывает UnknownCVarCache.MultiFindPointer(UnknownCVarKey, LoadedValues, true)
2916 Если (LoadedValues.Num() > 0)
2918   Перебор — for (TTuple<FString, EConsoleVariableFlags>* Value : LoadedValues)
2920     Вызывает PlatformVariable->Set(*Value->Key, Value->Value)
2922     Вызывает UE_LOGF(LogConsoleManager, Verbose, "Setting delayed platform cvar value, %ls = %ls, at priority %ls", *UnknownCVarKey, *Value->Key, GetConsoleVariableSetByName(Value->Value))
2925   Вызывает UnknownCVarCache.Remove(UnknownCVarKey)
```

<a id="sym-1191964"></a>

## SetUnsetCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 2930 · function

```
void SetUnsetCVar(const TMap<FString,IConsoleObject * > & ConsoleObjects,const TCHAR * Params,FOutputDevice & Ar,bool bSet)
```

AST с фрагментами · строки 2930–3028

```
2932 Объявляет — FString CVarName = FParse::Token(Params, false);
2934 Если (CVarName.Len() == 0)
2936   Если (bSet)
2938     Вызывает Ar.Logf(TEXT("Usage: SetCVar [Platform@]CVarName Value [-setby=Priority] [-tag=SomeTag] [-replacecurrent]"))
2940   Иначе
2942     Вызывает Ar.Logf(TEXT("Usage: UnsetCVar [Platform@]CVarName [-setby=Priority] [-tag=SomeTag]"))
2944   Вызывает Ar.Logf(TEXT("   Priority can be one of the following (default is Console):"))
2946   Операция — #define LOGOP(x) Ar.Logf(TEXT("      %s%s"), TEXT(#x), IsArrayPriority(ECVF_SetBy##x) ? TEXT(" [*]") : TEXT(""));
2947   Вызывает ENUMERATE_SET_BY(LOGOP)
2948   Операция — #undef LOGOP
2949   Вызывает Ar.Logf(TEXT("      [*] Array type priorities, used for dynamic setting/unsetting"))
2950   Вызывает Ar.Logf(TEXT("   Tag should be set for the ones marked as Array types, for ability to set and unset"))
2954 Объявляет — FString PlatformName;
2955 Объявляет — FString DeviceProfileName;
2956 Объявляет — int32 PlatformDelim = CVarName.Find(TEXT("@"));
2957 Если (PlatformDelim > 0)
2959   Записывает в PlatformName значение CVarName.Mid(0, PlatformDelim)
2960   Если (PlatformName.Contains(TEXT("/")))
2962     Объявляет — FString Plat;
2963     Вызывает PlatformName.Split(TEXT("/"), &Plat, &DeviceProfileName)
2964     Записывает в PlatformName значение *Plat
2967   Записывает в CVarName значение CVarName.Mid(PlatformDelim + 1)
2970 Объявляет — IConsoleObject* Obj = ConsoleObjects.FindRef(CVarName);
2971 Объявляет — IConsoleVariable* CVar = Obj ? Obj->AsVariable() : nullptr;
2973 Если (CVar == nullptr)
2975   Вызывает Ar.Logf(TEXT("No CVar named %s"), *CVarName)
2976   Завершает вызов без значения
2980 Если (PlatformName.Len())
2982   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
2983     Записывает в CVar значение CVar->GetPlatformValueVariable(*PlatformName, *DeviceProfileName).Get()
2984     Если (CVar == nullptr)
2986       Вызывает Ar.Logf(TEXT("Failed to get CVar for platform %s"), *PlatformName)
2987       Завершает вызов без значения
2989     Ветка препроцессора — #else
2990       Вызывает Ar.Logf(TEXT("Unable to lookup a CVar value on another platform in this build"))
2991       Завершает вызов без значения
2995 Объявляет — FString Value;
2996 Если (bSet)
2998   Записывает в Value значение FParse::Token(Params, false)
3001 Если (bSet && FParse::Param(Params, TEXT("-replacecurrent")))
3003   Вызывает CVar->ReplaceCurrentPriorityAndTag(*Value)
3005 Иначе
3007   Объявляет — EConsoleVariableFlags SetBy = ECVF_SetByConsole;
3008   Объявляет — FName Tag = NAME_None;
3009   Объявляет — FString Str;
3010   Если (FParse::Value(Params, TEXT("-setby="), Str))
3012     Записывает в SetBy значение GetConsoleVariableSetByValue(*Str)
3014   Если (FParse::Value(Params, TEXT("-tag="), Str))
3016     Записывает в Tag значение *Str
3019   Если (bSet)
3021     Вызывает CVar->Set(*Value, SetBy, Tag)
3023   Иначе
3025     Вызывает CVar->Unset(SetBy, Tag)
```

<a id="sym-1191965"></a>

## UnsetCVarTag

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3030 · function

```
void UnsetCVarTag(const TCHAR * Params,FOutputDevice & Ar)
```

AST · строки 3030–3034

```
3032 Объявляет — FString TagName = FParse::Token(Params, false);
3033 Вызывает IConsoleManager::Get().UnsetAllConsoleVariablesWithTag(*TagName)
```

<a id="sym-1191966"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3036 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,ConsoleCmd,NoSync)
```

Границы Ctags · строки 3036–3252

```
3042 Вызывает check(InInput)
3044 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
3045   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, ConsoleCmd, CpuChannel) << ConsoleCmd.Cmd(InInput)
3049 Вызывает CSV_EVENT_GLOBAL(TEXT("Cmd: %s"), InInput)
3051 Если (FParse::Command(&InInput, TEXT("dumpcvars")))
3053   Вызывает DumpObjects(InInput, Ar, false)
3054   Возвращает true
3056 Если (FParse::Command(&InInput, TEXT("dumpccmds")))
3058   Вызывает DumpObjects(InInput, Ar, true)
3059   Возвращает true
3061 Если (FParse::Command(&InInput, TEXT("setcvar")))
3063   Вызывает SetUnsetCVar(ConsoleObjects, InInput, Ar, true)
3064   Возвращает true
3066 Если (FParse::Command(&InInput, TEXT("unsetcvar")))
3068   Вызывает SetUnsetCVar(ConsoleObjects, InInput, Ar, false)
3069   Возвращает true
3071 Если (FParse::Command(&InInput, TEXT("unsetcvartag")))
3073   Вызывает UnsetCVarTag(InInput, Ar)
3074   Возвращает true
3077 Объявляет — const TCHAR* It = InInput;
3079 Объявляет — FString Param1 = GetTextSection(It);
3080 Если (Param1.IsEmpty())
3082   Возвращает false
3086 Объявляет — const bool bCommandEndedInQuestion = Param1.EndsWith(TEXT("?"), ESearchCase::CaseSensitive);
3087 Если (bCommandEndedInQuestion)
3089   Вызывает Param1.MidInline(0, Param1.Len() - 1, EAllowShrinking::No)
3093 Объявляет — FName PlatformName;
3094 Объявляет — FString DeviceProfileName;
3095 Если (Param1.Contains(TEXT("@")))
3097   Объявляет — FString Left, Right;
3098   Вызывает Param1.Split(TEXT("@"), &Left, &Right)
3100   Если (Left.Len() && Right.Len())
3102     Записывает в Param1 значение Left
3103     Если (Right.Contains(TEXT("/")))
3105       Объявляет — FString Plat;
3106       Вызывает Right.Split(TEXT("/"), &Plat, &DeviceProfileName)
3107       Записывает в PlatformName значение *Plat
3109     Иначе
3111       Записывает в PlatformName значение *Right
3116 Объявляет — IConsoleObject* CObj = FindConsoleObject(*Param1);
3117 Если (!CObj)
3119   Возвращает false
3122 Если (!CObj->IsEnabled())
3124   Возвращает false
3128 Записывает в Param1 значение FindConsoleObjectName(CObj)
3130 Объявляет — IConsoleCommand* CCmd = CObj->AsCommand();
3131 Объявляет — IConsoleVariable* CVar = CObj->AsVariable();
3132 Объявляет — TSharedPtr<IConsoleVariable> PlatformCVar;
3134 Если (PlatformName != NAME_None)
3136   Если (CVar == nullptr)
3138     Вызывает Ar.Logf(TEXT("Ignoring platform portion (@%s), which is only valid for looking up CVars"), *PlatformName.ToString())
3140   Иначе
3142     Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
3143       Записывает в PlatformCVar значение CVar->GetPlatformValueVariable(PlatformName, DeviceProfileName)
3144       Записывает в CVar значение PlatformCVar.Get()
3145       Если (!CVar)
3147         Вызывает Ar.Logf(TEXT("Unable find CVar %s for platform %s (possibly invalid platform name?)"), *Param1, *PlatformName.ToString())
3148         Возвращает false
3150       Ветка препроцессора — #else
3151         Вызывает Ar.Logf(TEXT("Unable to lookup a CVar value on another platform in this build"))
3152         Возвращает false
3157 Если ( CCmd )
3161   Объявляет — TArray<FString> Args;
3162   Объявляет — FString Arg;
3163   Цикл с условием — while (FParse::Token(It, Arg, false))
3165     Вызывает Args.Add(Arg)
3168   Объявляет — const bool bShowHelp = bCommandEndedInQuestion || ((Args.Num() == 1) && (Args[0] == TEXT("?")));
3169   Если ( bShowHelp )
3172     Вызывает Ar.Logf(TEXT("HELP for '%s':\n%s"), *Param1, CCmd->GetHelp())
3174   Иначе
3178     Возвращает CCmd->Execute( Args, InWorld, Ar )
3181 Иначе
3181   Если ( CVar )
3184     Объявляет — bool bShowHelp = bCommandEndedInQuestion;
3185     Объявляет — bool bShowCurrentState = false;
3187     Если (*It == 0)
3189       Записывает в bShowCurrentState значение true
3191     Иначе
3193       Объявляет — FString Param2 = FString(It).TrimStartAndEnd();
3195       Объявляет — const bool bReadOnly = CVar->TestFlags(ECVF_ReadOnly);
3197       Если (Param2.Len() >= 2)
3199         Если (Param2[0] == (TCHAR)'\"' && Param2[Param2.Len() - 1] == (TCHAR)'\"')
3201           Вызывает Param2.MidInline(1, Param2.Len() - 2, EAllowShrinking::No)
3204         Если (Param2.Len() > 0 && Param2[0] == (TCHAR)'=')
3206           Вызывает Ar.Logf(TEXT("Warning: Processing the console input parameters the leading '=' is ignored (only needed for ini files)."))
3207           Вызывает Param2.MidInline(1, Param2.Len() - 1, EAllowShrinking::No)
3211       Если (Param2 == TEXT("?"))
3213         Записывает в bShowHelp значение true
3215       Иначе
3217         Если (PlatformName != NAME_None)
3219           Вызывает Ar.Logf(TEXT("Error: Unable to set a value for %s another platform!"), *Param1)
3221         Иначе
3221           Если (bReadOnly)
3223             Вызывает Ar.Logf(TEXT("Error: %s is read only!"), *Param1)
3225           Иначе
3228             Вызывает CVar->Set(*Param2, ECVF_SetByConsole)
3230             Вызывает Ar.Logf(TEXT("%s = \"%s\""), *Param1, *CVar->GetString())
3235     Если (bShowHelp)
3238       Объявляет — const bool bReadOnly = CVar->TestFlags(ECVF_ReadOnly);
3239       Вызывает Ar.Logf(TEXT("HELP for '%s'%s:\n%s"), *Param1, bReadOnly ? TEXT("(ReadOnly)") : TEXT(""), CVar->GetHelp())
3240       Записывает в bShowCurrentState значение true
3243     Если (bShowCurrentState)
3245       Вызывает ((FConsoleVariableBase*)CVar)->LogHistory(Ar)
3247       Вызывает Ar.Logf(TEXT("%s = \"%s\"      LastSetBy: %s"), *Param1, *CVar->GetString(), GetConsoleVariableSetByName(CVar->GetFlags()))
3251 Возвращает true
```

<a id="sym-1191967"></a>

## FConsoleManager::AddShadowConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3254 · function

```
void FConsoleManager::AddShadowConsoleObject(const TCHAR * Name,IConsoleObject * Obj)
```

Передаёт управление ConsoleObjects.Add с аргументами Name, Obj. Сам вызов записан как отдельная инструкция.

AST · строки 3254–3257

```
3256 Вызывает ConsoleObjects.Add(Name, Obj)
```

<a id="sym-1191968"></a>

## FConsoleManager::AddConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3259 · function

```
IConsoleObject * FConsoleManager::AddConsoleObject(const TCHAR * Name,IConsoleObject * Obj)
```

AST с фрагментами · строки 3259–3407

```
3261 Вызывает check(Name)
3262 Вызывает check(*Name != 0)
3263 Вызывает check(Obj)
3264 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
3266 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
3267 Объявляет — IConsoleObject* ExistingObj = ConsoleObjects.FindRef(Name);
3269 Если (Obj->GetFlags() & ECVF_Scalability)
3272   Вызывает check(!(Obj->GetFlags() & ECVF_Cheat))
3274   Вызывает check(!(Obj->GetFlags() & ECVF_ReadOnly))
3277 Если (Obj->GetFlags() & ECVF_RenderThreadSafe)
3279   Если (Obj->AsCommand())
3282     Вызывает check(0)
3286 Ветка препроцессора — #if UE_EDITOR
3287   Если (Obj->GetFlags() & ECVF_SaveForNextBoot)
3289     Вызывает UE::ConfigUtilities::ApplyCVarOfDllFromBootHotfix(Name, Obj)
3293 Если (ExistingObj)
3298   Ветка препроцессора — #if WITH_RELOAD
3299     Объявляет — const bool bCanUpdateOrReplaceObj = (ExistingObj->AsVariable()||ExistingObj->AsCommand()) && (IsReloadActive() || ExistingObj->TestFlags(ECVF_Unregistered));
3300     Ветка препроцессора — #else
3301       Объявляет — const bool bCanUpdateOrReplaceObj = ExistingObj->AsVariable() && ExistingObj->TestFlags(ECVF_Unregistered);
3303   Если ( !bCanUpdateOrReplaceObj )
3308     Вызывает UE_LOGF(LogConsoleManager, Warning, "Console object named '%ls' already exists but is being registered again, but we weren't expected it to be! (FConsoleManager::AddConsoleObject)", Name )
3311   Объявляет — IConsoleVariable* ExistingVar = ExistingObj->AsVariable();
3312   Объявляет — IConsoleCommand* ExistingCmd = ExistingObj->AsCommand();
3313   Объявляет — const int ExistingType = ExistingVar ? ExistingCmd ? 3 : 2 : 1;
3315   Объявляет — IConsoleVariable* Var = Obj->AsVariable();
3316   Объявляет — IConsoleCommand* Cmd = Obj->AsCommand();
3317   Объявляет — const int NewType = Var ? Cmd ? 3 : 2 : 1;
3321   Если ( ExistingType != NewType )
3323     Вызывает UE_LOGF(LogConsoleManager, Fatal, "Console object named '%ls' can't be replaced with the new one of different type!", Name )
3326   Если ( ExistingVar && Var )
3328     Если (ExistingVar->TestFlags(ECVF_CreatedFromIni))
3331       Объявляет — bool bScalabilityUpdate = (Var->GetFlags() & ECVF_SetByScalability) && (ExistingVar->GetFlags() & ECVF_SetByScalability);
3335       Если (!Var->TestFlags(ECVF_Cheat) && !bScalabilityUpdate)
3338         Вызывает Var->Set(*ExistingVar->GetString(), (EConsoleVariableFlags)((uint32)ExistingVar->GetFlags() & ECVF_SetByMask))
3342       Вызывает ExistingVar->Release()
3344       Вызывает ConsoleObjects.Add(Name, Var)
3345       Возвращает Var
3347     Ветка препроцессора — #if WITH_RELOAD
3348       Вложенное определение — else if (IsReloadActive())
3374     Операция — else { // Copy data over from the new variable, // but keep the value from the existing one. // This way references to the old variable are preserved (no crash). // Changing the type of a variable however is not possible with this. ExistingVar->SetFlags(Var->GetFlags())
3381     Вызывает ExistingVar->SetHelp(Var->GetHelp())
3384     Вызывает Var->Release()
3386     Возвращает ExistingVar
3389 Иначе
3389   Если ( ExistingCmd )
3393     Вызывает ConsoleObjects.Add( Name, Cmd )
3394     Вызывает ExistingCmd->Release()
3396     Возвращает Cmd
3400 Возвращает nullptr
```

<a id="sym-1191969"></a>

## FConsoleManager::GetTextSection

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3409 · function

```
FString FConsoleManager::GetTextSection(const TCHAR * & It)
```

AST · строки 3409–3429

```
3411 Объявляет — FString ret;
3413 Цикл с условием — while(*It)
3415   Если (IsWhiteSpace(*It))
3417     Выходит из ближайшего цикла или switch — break;
3420   Обновляет ret операцией += с *It++
3423 Цикл с условием — while(IsWhiteSpace(*It))
3425   Операция — ++It
3428 Возвращает ret
```

<a id="sym-1191970"></a>

## FConsoleManager::FindConsoleObjectName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3431 · function

```
FString FConsoleManager::FindConsoleObjectName(const IConsoleObject * InVar) const
```

AST · строки 3431–3455

```
3433 Вызывает check(InVar)
3435 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
3436 Цикл — for(TMap<FString, IConsoleObject*>::TConstIterator PairIt(ConsoleObjects); PairIt; ++PairIt)
3438   Объявляет — IConsoleObject* Var = PairIt.Value();
3440   Если (Var == InVar)
3442     Объявляет — const FString& Name = PairIt.Key();
3444     Возвращает Name
3449 Если (InVar->GetParentObject() != nullptr)
3451   Возвращает FindConsoleObjectName(InVar->GetParentObject())
3454 Возвращает FString()
```

<a id="sym-1191971"></a>

## FConsoleManager::MatchPartialName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3457 · function

```
bool FConsoleManager::MatchPartialName(const TCHAR * Stream,const TCHAR * Pattern)
```

AST · строки 3457–3471

```
3459 Цикл с условием — while(*Pattern)
3461   Если (FChar::ToLower(*Stream) != FChar::ToLower(*Pattern))
3463     Возвращает false
3466   Операция — ++Stream
3467   Операция — ++Pattern
3470 Возвращает true
```

<a id="sym-1191972"></a>

## FConsoleManager::MatchSubstring

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3473 · function

```
bool FConsoleManager::MatchSubstring(const TCHAR * Stream,const TCHAR * Pattern)
```

AST · строки 3473–3500

```
3475 Цикл с условием — while(*Stream)
3477   Объявляет — int32 StreamIndex = 0;
3478   Объявляет — int32 PatternIndex = 0;
3480   Тело цикла — do
3482     Если (Pattern[PatternIndex] == 0)
3484       Возвращает true
3486     Иначе
3486       Если (FChar::ToLower(Stream[StreamIndex]) != FChar::ToLower(Pattern[PatternIndex]))
3488         Выходит из ближайшего цикла или switch — break;
3491     Операция — PatternIndex++
3492     Операция — StreamIndex++
3480   Условие продолжения — (Stream[StreamIndex] != 0 || Pattern[PatternIndex] == 0)
3496   Операция — ++Stream
3499 Возвращает false
```

<a id="sym-1191973"></a>

## CreateConsoleVariables

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3502 · prototype

```
void CreateConsoleVariables()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191991)

<a id="sym-1191974"></a>

## IConsoleManager::SetupSingleton

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3506 · function

```
void IConsoleManager::SetupSingleton()
```

AST · строки 3506–3516

```
3508 Вызывает check(!Singleton)
3509 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
3510 Если (!Singleton)
3512   Записывает в Singleton значение new FConsoleManager
3513   Вызывает CreateConsoleVariables()
3515 Вызывает check(Singleton)
```

<a id="sym-1191975"></a>

## FConsoleManager::AddConsoleHistoryEntry

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3518 · function

```
void FConsoleManager::AddConsoleHistoryEntry(const TCHAR * Key,const TCHAR * Input)
```

AST · строки 3518–3535

```
3520 Вызывает LoadHistoryIfNeeded()
3522 Объявляет — TArray<FString>& HistoryEntries = HistoryEntriesMap.FindOrAdd(Key);
3525 Цикл с условием — while(HistoryEntries.Num() > 64)
3527   Вызывает HistoryEntries.RemoveAt(0)
3530 Объявляет — const FString InString(Input);
3531 Вызывает HistoryEntries.Remove(InString)
3532 Вызывает HistoryEntries.Add(InString)
3534 Вызывает SaveHistory()
```

<a id="sym-1191976"></a>

## FConsoleManager::GetConsoleHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3537 · function

```
void FConsoleManager::GetConsoleHistory(const TCHAR * Key,TArray<FString> & Out)
```

AST · строки 3537–3542

```
3539 Вызывает LoadHistoryIfNeeded()
3541 Записывает в Out значение HistoryEntriesMap.FindOrAdd(Key)
```

<a id="sym-1191977"></a>

## FConsoleManager::IsNameRegistered

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3544 · function

```
bool FConsoleManager::IsNameRegistered(const TCHAR * Name) const
```

AST · строки 3544–3548

```
3546 Объявляет — UE::TScopeLock ScopeLock(ConsoleObjectsSynchronizationObject);
3547 Возвращает ConsoleObjects.Contains(Name)
```

<a id="sym-1191978"></a>

## FConsoleManager::RegisterThreadPropagation

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3550 · function

```
void FConsoleManager::RegisterThreadPropagation(uint32 ThreadId,IConsoleThreadPropagation * InCallback)
```

AST · строки 3550–3565

```
3552 Если (InCallback)
3555   Вызывает check(!ThreadPropagationCallback)
3557 Иначе
3560   Вызывает check(!ThreadId)
3563 Записывает в ThreadPropagationCallback значение InCallback
```

<a id="sym-1191979"></a>

## FConsoleManager::GetThreadPropagationCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3567 · function

```
IConsoleThreadPropagation * FConsoleManager::GetThreadPropagationCallback()
```

AST · строки 3567–3570

```
3569 Возвращает ThreadPropagationCallback
```

<a id="sym-1191980"></a>

## FConsoleManager::IsThreadPropagationThread

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3572 · function

```
bool FConsoleManager::IsThreadPropagationThread()
```

Возвращает результат IsInActualRenderingThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3572–3575

```
3574 Возвращает IsInActualRenderingThread()
```

<a id="sym-1191981"></a>

## FConsoleManager::OnCVarChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3577 · function

```
void FConsoleManager::OnCVarChanged()
```

Выполняет присваивание bCallAllConsoleVariableSinks из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3577–3580

```
3579 Записывает в bCallAllConsoleVariableSinks значение true
```

<a id="sym-1191982"></a>

## FConsoleManager::OnCVarUnregistered

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3582 · function

```
FConsoleVariableMulticastDelegate & FConsoleManager::OnCVarUnregistered()
```

Границы Ctags · строки 3582–3585

```
3584 Возвращает ConsoleVariableUnregisteredDelegate
```

<a id="sym-1191983"></a>

## FConsoleManager::OnConsoleObjectUnregistered

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3587 · function

```
FConsoleObjectWithNameMulticastDelegate & FConsoleManager::OnConsoleObjectUnregistered()
```

Границы Ctags · строки 3587–3590

```
3589 Возвращает ConsoleObjectUnregisteredDelegate
```

<a id="sym-1191984"></a>

## FConsoleManager::UnsetAllConsoleVariablesWithTag

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3592 · function

```
void FConsoleManager::UnsetAllConsoleVariablesWithTag(FName Tag,EConsoleVariableFlags Priority)
```

AST · строки 3592–3607

```
3594 Объявляет — TSet<IConsoleVariable*>* TaggedSet = UE::ConsoleManager::Private::TaggedCVars.FindRef(Tag);
3595 Если (TaggedSet == nullptr)
3597   Завершает вызов без значения
3600 Перебор — for (IConsoleVariable* Var : *TaggedSet)
3602   Вызывает Var->Unset(Priority, Tag)
3605 Операция — delete UE::ConsoleManager::Private::TaggedCVars.FindRef(Tag)
3606 Вызывает UE::ConsoleManager::Private::TaggedCVars.Remove(Tag)
```

<a id="sym-1191985"></a>

## FConsoleManager::BatchUpdateTag

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3609 · function

```
void FConsoleManager::BatchUpdateTag(FName Tag,const TMap<FName,FString> & CVarsAndValues)
```

AST · строки 3609–3663

```
3612 Объявляет — TSet<IConsoleVariable*>* TaggedCVarsPtr = UE::ConsoleManager::Private::TaggedCVars.FindRef(Tag);
3613 Объявляет — TSet<IConsoleVariable*> TaggedCVars;
3614 Если (TaggedCVarsPtr != nullptr)
3616   Записывает в TaggedCVars значение *TaggedCVarsPtr
3619 Перебор — for (auto& Pair : CVarsAndValues)
3621   Объявляет — FString CVarNameString = Pair.Key.ToString();
3622   Объявляет — IConsoleObject* CObj = ConsoleObjects.FindRef(CVarNameString);
3624   Если (CObj)
3626     Если (IConsoleVariable* CVar = CObj->AsVariable())
3629       Вызывает TaggedCVars.Remove(CVar)
3636 Перебор — for (IConsoleVariable* CVar : TaggedCVars)
3638   Вызывает CVar->Unset(ECVF_SetByMask, Tag)
3642 Операция — delete UE::ConsoleManager::Private::TaggedCVars.FindRef(Tag)
3643 Вызывает UE::ConsoleManager::Private::TaggedCVars.Remove(Tag)
3646 Перебор — for (auto& Pair : CVarsAndValues)
3648   Объявляет — FString CVarNameString = Pair.Key.ToString();
3649   Объявляет — IConsoleObject* CObj = ConsoleObjects.FindRef(CVarNameString);
3651   Если (CObj)
3653     Если (IConsoleVariable* CVar = CObj->AsVariable())
3655       Объявляет — bool bIsScalabilityBucket = CVarNameString.StartsWith(TEXT("sg."));
3656       Объявляет — uint32 CVarPriority = bIsScalabilityBucket ? ECVF_SetByScalability : ECVF_SetByDeviceProfile;
3658       Вызывает CVar->Set(*Pair.Value, (EConsoleVariableFlags)(CVarPriority | ECVF_Set_ReplaceExistingTag), Tag)
```

<a id="sym-1191986"></a>

## FConsoleManager::LoadAllPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3667 · function

```
void FConsoleManager::LoadAllPlatformCVars(FName PlatformName,const FString & DeviceProfileName)
```

AST · строки 3667–3709

```
3669 Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
3671 Объявляет — FName PlatformKey = MakePlatformKey(PlatformName, DeviceProfileName);
3674 Объявляет — FScopeLock Lock(&CachedPlatformsAndDeviceProfilesLock);
3675 Если (CachedPlatformsAndDeviceProfiles.Contains(PlatformKey))
3677   Завершает вызов без значения
3679 Вызывает CachedPlatformsAndDeviceProfiles.Add(PlatformKey)
3682 Вызывает VisitPlatformCVarsForEmulation(PlatformName, DeviceProfileName.IsEmpty() ? PlatformName.ToString() : DeviceProfileName, [PlatformName, PlatformKey, this](const FString& CVarName, const FString& CVarValue, EConsoleVariableFlags SetByAndPreview) { int32 SetBy = SetByAndPreview & ECVF_SetByMask; // make sure the named cvar exists IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName, false /* bTrackFrequentCalls */); if (CVar == nullptr) { // store this unknown value in a map, so when the cvar gets created later, we can grab this platform's values into the platform variable
			FString UnknownCVarKey = MakeUnknownCVarKey(CVarName, PlatformKey);
			UnknownCVarCache.Add(UnknownCVarKey, { CVarValue, (EConsoleVariableFlags)SetBy });

			UE_LOGF(LogConsoleManager, Verbose, "Loaded %ls@%ls = %ls, but the main CVar doesn't exist!", *CVarName, *PlatformKey.ToString(), *CVarValue);
			return;
		}
		
		// find or make the cvar for this platformkey
		FConsoleVariableBase* PlatformCVar = FindOrCreatePlatformCVar(CVar, PlatformKey);

		// now cache the passed in value
		PlatformCVar->SetOtherPlatformValue(*CVarValue, (EConsoleVariableFlags)SetBy, NAME_None);
		
		UE_LOGF(LogConsoleManager, Verbose, "Loading %ls@%ls = %ls [get = %ls]", *CVarName, *PlatformKey.ToString(), *CVarValue, *CVar->GetPlatformValueVariable(*PlatformName.ToString())->GetString()); })
```

<a id="sym-1191987"></a>

## FConsoleManager::LoadAllPlatformCVars::__anonb77a71fd0902

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3684 · function

```
FConsoleManager::LoadAllPlatformCVars::__anonb77a71fd0902(const FString& CVarName, const FString& CVarValue, EConsoleVariableFlags SetByAndPreview)
```

Лямбда AST · строки 3684–3708

```
3683 Захват лямбды — [PlatformName, PlatformKey, this]
3685 Объявляет — int32 SetBy = SetByAndPreview & ECVF_SetByMask;
3688 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName, false /* bTrackFrequentCalls */);
3689 Если (CVar == nullptr)
3692   Объявляет — FString UnknownCVarKey = MakeUnknownCVarKey(CVarName, PlatformKey);
3693   Вызывает UnknownCVarCache.Add(UnknownCVarKey, { CVarValue, (EConsoleVariableFlags)SetBy })
3695   Вызывает UE_LOGF(LogConsoleManager, Verbose, "Loaded %ls@%ls = %ls, but the main CVar doesn't exist!", *CVarName, *PlatformKey.ToString(), *CVarValue)
3696   Завершает вызов без значения
3700 Объявляет — FConsoleVariableBase* PlatformCVar = FindOrCreatePlatformCVar(CVar, PlatformKey);
3703 Вызывает PlatformCVar->SetOtherPlatformValue(*CVarValue, (EConsoleVariableFlags)SetBy, NAME_None)
3705 Вызывает UE_LOGF(LogConsoleManager, Verbose, "Loading %ls@%ls = %ls [get = %ls]", *CVarName, *PlatformKey.ToString(), *CVarValue, *CVar->GetPlatformValueVariable(*PlatformName.ToString())->GetString())
```

<a id="sym-1191988"></a>

## FConsoleManager::PreviewPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3711 · function

```
void FConsoleManager::PreviewPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName PreviewModeTag)
```

Передаёт управление StompPlatformCVars с аргументами PlatformName, DeviceProfileName, PreviewModeTag, ECVF_SetByPreview, ECVF_Preview, ECVF_Cheat. Сам вызов записан как отдельная инструкция.

AST · строки 3711–3715

```
3714 Вызывает StompPlatformCVars(PlatformName, DeviceProfileName, PreviewModeTag, ECVF_SetByPreview, ECVF_Preview, ECVF_Cheat)
```

<a id="sym-1191989"></a>

## FConsoleManager::StompPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3717 · function

```
void FConsoleManager::StompPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName Tag,EConsoleVariableFlags SetBy,EConsoleVariableFlags RequiredFlags,EConsoleVariableFlags DisallowedFlags)
```

AST · строки 3717–3754

```
3719 Вызывает UE_LOGF(LogConsoleManager, Display, "Previewing/Stomping CVars for Platform '%ls', DeviceProfile '%ls', ModeTag '%ls'", *PlatformName.ToString(), *DeviceProfileName, *Tag.ToString())
3721 Вызывает LoadAllPlatformCVars(PlatformName, DeviceProfileName.Len() ? DeviceProfileName : PlatformName.ToString())
3723 Объявляет — FName PlatformKey = MakePlatformKey(PlatformName, DeviceProfileName);
3725 Перебор — for (auto Pair : ConsoleObjects)
3727   Если (Pair.Value->IsShadowObject())
3729     Переходит к следующей итерации — continue;
3731   Если (IConsoleVariable* CVar = Pair.Value->AsVariable())
3734     Если ((CVar->GetFlags() & (RequiredFlags | DisallowedFlags)) == RequiredFlags)
3736       Объявляет — EConsoleVariableFlags Flags = SetBy;
3737       Если (CVar->GetFlags() & ECVF_ScalabilityGroup)
3740         Записывает в Flags значение (EConsoleVariableFlags)(Flags | ECVF_Set_SetOnly_Unsafe)
3744       Если (CVar->HasPlatformValueVariable(PlatformKey, GSpecialDPNameForPremadePlatformKey))
3746         Объявляет — TSharedPtr<IConsoleVariable> PlatformCVar = CVar->GetPlatformValueVariable(PlatformKey, GSpecialDPNameForPremadePlatformKey);
3747         Вызывает CVar->Set(*PlatformCVar->GetString(), Flags, Tag)
3749         Вызывает UE_LOGF(LogConsoleManager, Display, "  |-> Setting %ls = %ls", *Pair.Key, *PlatformCVar->GetString())
```

<a id="sym-1191990"></a>

## FConsoleManager::ClearAllPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3756 · function

```
void FConsoleManager::ClearAllPlatformCVars(FName PlatformName,const FString & DeviceProfileName)
```

AST · строки 3756–3782

```
3758 Объявляет — FName PlatformKey = MakePlatformKey(PlatformName, DeviceProfileName);
3761 Объявляет — FScopeLock Lock(&CachedPlatformsAndDeviceProfilesLock);
3763 Если (!CachedPlatformsAndDeviceProfiles.Contains(PlatformKey))
3765   Завершает вызов без значения
3767 Вызывает CachedPlatformsAndDeviceProfiles.Remove(PlatformKey)
3769 Перебор — for (auto Pair : ConsoleObjects)
3771   Если (Pair.Value->IsShadowObject())
3773     Переходит к следующей итерации — continue;
3776   Если (IConsoleVariable* CVar = Pair.Value->AsVariable())
3779     Вызывает CVar->ClearPlatformVariables(PlatformKey)
```

<a id="sym-1191991"></a>

## CreateConsoleVariables

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 3787 · function

```
void CreateConsoleVariables()
```

AST с фрагментами · строки 3787–3863

```
3789 Ветка препроцессора — #if !NO_CVARS
3790   Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/ConsoleCommands"))
3792   Вызывает IConsoleManager::Get().RegisterConsoleVariableRef(TEXT("r.DumpingMovie"), GIsDumpingMovie, TEXT("Allows to dump each rendered frame to disk (slow fps, names MovieFrame..).\n" "<=0:off (default), <0:remains on, >0:remains on for n frames (n is the number specified)"), ECVF_Cheat)
3799   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3802     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("VisualizeTexture"), TEXT("To visualize internal textures"), ECVF_Cheat)
3803     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("Vis"), TEXT("short version of visualizetexture"), ECVF_Cheat)
3804     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("VisRT"), TEXT("GUI for visualizetexture"), ECVF_Cheat)
3805     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("HighResShot"), TEXT("High resolution screenshots ResolutionX(int32)xResolutionY(int32) Or Magnification(float) [CaptureRegionX(int32) CaptureRegionY(int32) CaptureRegionWidth(int32) CaptureRegionHeight(int32) MaskEnabled(int32) DumpBufferVisualizationTargets(int32) CaptureHDR(int32)]\nExample: HighResShot 500x500 50 50 120 500 1 1 1"), ECVF_Cheat)
3806     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("DumpUnbuiltLightInteractions"), TEXT("Logs all lights and primitives that have an unbuilt interaction."), ECVF_Cheat)
3807     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("Stat MapBuildData"), TEXT(""), ECVF_Cheat)
3808     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("r.ResetViewState"), TEXT("Reset some state (e.g. TemporalAA index) to make rendering more deterministic (for automated screenshot verification)"), ECVF_Cheat)
3809     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("r.RHI.Name"), TEXT("Show current RHI's name"), ECVF_Cheat)
3810     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("r.ResetRenderTargetsExtent"), TEXT("To reset internal render target extents"), ECVF_Cheat)
3813   Ветка препроцессора — #if WITH_DUMPGPU
3814     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("DumpGPU"), TEXT("Dump one frame of rendering intermediary resources to disk."), ECVF_Cheat)
3817   Ветка препроцессора — #if WITH_GPUDEBUGCRASH
3818     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("GPUDebugCrash"), TEXT("Crash GPU intentionally for debugging."), ECVF_Cheat)
3821   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
3822     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("SlackReport"), TEXT("Generate an array slack memory report to Saved/Logs/SlackReport.  TSV format can be loaded as a spreadsheet.\nUage: SlackReport [Filename] [-Stack=N] [-Verbose=0,1]\nIf no filename, writes to a default filename which increments each report.\nStack setting specifies number of stack frames to consider when grouping allocations"), ECVF_Default)
3827   Ветка препроцессора — #if !UE_BUILD_SHIPPING
3828     Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT( "RedirectToFile" ), TEXT( "Creates a file inside Project's Saved folder and outputs command result into it as well as into the log.\n" ) TEXT( "Usage: RedirectToFile <filepath/filename> <command> [command arguments]\n" ) TEXT( "Example: RedirectToFile Profiling/CSV/objlist.csv obj list -csv -all\n" ) TEXT( "Directory structure under Project/Saved folder specified by <filepath> will be created for you if it doesn't exist." ), ECVF_Default )
3835     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("DumpCVars"), TEXT("List all console variables, their values, and how they were last modified.\n") TEXT("Usage: DumpCVars [prefix] [-showhelp] [-deprecated] [-csv[=path]]\n") TEXT("prefix      - Only list variables that start with this string\n") TEXT("-showhelp   - Show help information for each variable\n") TEXT("-deprecated - Only list deprecated variables. Values are not shown for deprecated variables.\n") TEXT("-csv        - Save results to a csv file. If a file is not specified, it will be created in the Project Logs directory."), ECVF_Default)
3844     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("DumpCCmds"), TEXT("List all registered console commands.\n") TEXT("Not all commands are registered. Unregistered commands will not be listed by this command\n") TEXT("Use DumpConsoleCommands if you need to list unregistered commands as well\n") TEXT("Usage: DumpCCmds [prefix] [-showhelp] [-deprecated] [-csv[=path]]\n") TEXT("prefix      - Only list commands that start with this string\n") TEXT("-showhelp   - Show help information for each command\n") TEXT("-deprecated - Only list deprecated commands\n") TEXT("-csv        - Save results to a csv file. If a file is not specified, it will be created in the Project Logs directory."), ECVF_Default)
3855     Вызывает IConsoleManager::Get().RegisterConsoleCommand(TEXT("DumpConsoleCommands"), TEXT("List all console commands, both registered and unregistered\n") TEXT("Usage: DumpConsoleCommands [prefix]\n") TEXT("prefix      - Only list commands that start with this string\n"), ECVF_Default)
```

<a id="sym-1191992"></a>

## FConsoleObjectShadowData::FConsoleObjectShadowData

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4751 · function

```
FConsoleObjectShadowData::FConsoleObjectShadowData(const TCHAR * CVarToShadow,EShadowCVarBehavior InLookupBehavior,EShadowCVarBehavior InUsageBehavior,bool bInIsDeprecated,const TCHAR * InDeprecatedVersion,const TCHAR * InDeprecationMessage=nullptr)
```

AST · строки 4751–4769

```
4759 Инициализирует — : ShadowName(CVarToShadow) , DeprecatedVersion(InDeprecatedVersion) , DeprecationMessage(InDeprecationMessage) , LookupBehavior(InLookupBehavior) , UsageBehavior(InUsageBehavior) , bHasLooked(false) , bHasMessagedForUsage(false) , bHasMessagedEditorForUsage(false) , bIsDeprecated(bInIsDeprecated)
4768 Пустое тело функции.
```

<a id="sym-1191993"></a>

## FConsoleObjectShadowData::~FConsoleObjectShadowData

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4771 · function

```
FConsoleObjectShadowData::~FConsoleObjectShadowData()
```

AST · строки 4771–4773

```
4772 Пустое тело функции.
```

<a id="sym-1191994"></a>

## FConsoleObjectShadowData::GetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4775 · prototype

```
IConsoleObject * FConsoleObjectShadowData::GetRealObject() const
```

Явное объявление · строки 4775–4775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1191995"></a>

## FConsoleObjectShadowData::SetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4776 · prototype

```
void FConsoleObjectShadowData::SetRealObject(IConsoleObject * Object) const
```

Явное объявление · строки 4776–4776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1191996"></a>

## FConsoleObjectShadowData::GetThisName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4777 · prototype

```
FString FConsoleObjectShadowData::GetThisName() const
```

Явное объявление · строки 4777–4777

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1191997"></a>

## FConsoleObjectShadowData::LogOrEditorMessage

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4779 · function

```
void FConsoleObjectShadowData::LogOrEditorMessage(const FText & Msg,bool bIsError) const
```

AST · строки 4779–4800

```
4781 Если (GIsEditor && !bHasMessagedEditorForUsage)
4783   Записывает в bHasMessagedEditorForUsage значение true
4785   Объявляет — FMessageLog EditorErrors("EditorErrors");
4786   Объявляет — TSharedRef<FTokenizedMessage> Message = EditorErrors.Message(bIsError ? EMessageSeverity::Error : EMessageSeverity::Warning);
4787   Вызывает Message->AddToken(FTextToken::Create(Msg))
4788   Вызывает EditorErrors.Notify()
4792 Если (bIsError)
4794   Вызывает UE_LOGF(LogConsoleManager, Error, "%ls", *Msg.ToString())
4796 Иначе
4798   Вызывает UE_LOGF(LogConsoleManager, Warning, "%ls", *Msg.ToString())
```

<a id="sym-1191998"></a>

## FConsoleObjectShadowData::Bind

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4802 · function

```
bool FConsoleObjectShadowData::Bind() const
```

AST · строки 4802–4862

```
4804 Если (GetRealObject() == nullptr)
4807   Если (bHasLooked)
4809     Возвращает false
4811   Записывает в bHasLooked значение true
4813   Объявляет — IConsoleObject* Object = IConsoleManager::Get().FindConsoleObject(*ShadowName, false);
4814   Если (Object == nullptr)
4816     Если (LookupBehavior != EShadowCVarBehavior::NoMessaging)
4818       Объявляет — FFormatNamedArguments Arguments;
4819       Вызывает Arguments.Add(TEXT("ThisName"), FText::FromString(GetThisName()))
4820       Вызывает Arguments.Add(TEXT("ShadowName"), FText::FromString(ShadowName))
4822       Объявляет — FText Message;
4823       Если (DeprecationMessage.IsEmpty())
4825         Если (LookupBehavior == EShadowCVarBehavior::Assert)
4827           Записывает в Message значение FText::Format(LOCTEXT("FailedShadowCVarLookup_Assert", "Attempted to delay-load real CVar '{ThisName}' for shadowed CVar '{ShadowName}' failed."), Arguments)
4829         Иначе
4831           Записывает в Message значение FText::Format(LOCTEXT("FailedShadowCVarLookup", "Attempted to delay-load real CVar '{ThisName}' for shadowed CVar '{ShadowName}' failed. Uses of '{ThisName}' will do nothing."), Arguments)
4834       Иначе
4836         Записывает в Message значение FText::FromString(DeprecationMessage)
4839       Выбор ветви — switch (LookupBehavior)
4841         Ветка EShadowCVarBehavior::Warn
4842           Вызывает LogOrEditorMessage(Message, false)
4843           Выходит из ближайшего цикла или switch — break;
4844         Ветка EShadowCVarBehavior::Error
4845           Вызывает LogOrEditorMessage(Message, true)
4846           Выходит из ближайшего цикла или switch — break;
4847         Ветка EShadowCVarBehavior::Ensure
4848           Вызывает ensureMsgf(false, TEXT("%s"), *Message.ToString())
4849           Выходит из ближайшего цикла или switch — break;
4850         Ветка EShadowCVarBehavior::Assert
4851           Вызывает UE_LOGF(LogConsoleManager, Fatal, "%ls", *Message.ToString())
4852           Выходит из ближайшего цикла или switch — break;
4855     Возвращает false
4858   Вызывает SetRealObject(Object)
4861 Возвращает true
```

<a id="sym-1191999"></a>

## FConsoleObjectShadowData::BindForUsage

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4864 · function

```
bool FConsoleObjectShadowData::BindForUsage() const
```

AST · строки 4864–4926

```
4866 Если (!Bind())
4868   Возвращает false
4871 Если (!bHasMessagedForUsage && !FCVarDisableDeprecationWarningScope::IsDisabled() )
4873   Если (UsageBehavior != EShadowCVarBehavior::NoMessaging)
4875     Объявляет — FFormatNamedArguments Arguments;
4876     Вызывает Arguments.Add(TEXT("ThisName"), FText::FromString(GetThisName()))
4877     Вызывает Arguments.Add(TEXT("ShadowName"), FText::FromString(ShadowName))
4878     Вызывает Arguments.Add(TEXT("DeprecatedVersion"), FText::FromString(DeprecatedVersion))
4880     Объявляет — FText Message;
4881     Если (DeprecationMessage.IsEmpty())
4883       Если (ShadowName.IsEmpty() || !!(GetRealObject()->GetFlags() & ECVF_Unregistered))
4886         Записывает в Message значение FText::Format(LOCTEXT("ShadowCVarUsage_DeprecatedInPlace", "Using a deprecated (as of UE {DeprecatedVersion}) CVar/Command: '{ThisName}'. It will be removed in the future, and may not function as expected. Please review your usage of {ThisName}."), Arguments)
4888       Иначе
4890         Если (DeprecatedVersion != TEXT(""))
4892           Записывает в Message значение FText::Format(LOCTEXT("ShadowCVarUsage_Deprecated", "Using a deprecated (as of UE {DeprecatedVersion}) CVar/Command: '{ThisName}'. It will be removed in the future. Change all uses to '{ShadowName}' instead."), Arguments)
4894         Иначе
4896           Записывает в Message значение FText::Format(LOCTEXT("ShadowCVarUsage", "Using a shadowed CVar '{ThisName}'. It is recommended to change all uses to '{ShadowName}' instead."), Arguments)
4900     Иначе
4902       Записывает в Message значение FText::FromString(DeprecationMessage)
4905     Выбор ветви — switch (UsageBehavior)
4907       Ветка EShadowCVarBehavior::Warn
4908         Вызывает LogOrEditorMessage(Message, false)
4909         Выходит из ближайшего цикла или switch — break;
4910       Ветка EShadowCVarBehavior::Error
4911         Вызывает LogOrEditorMessage(Message, true)
4912         Выходит из ближайшего цикла или switch — break;
4913       Ветка EShadowCVarBehavior::Ensure
4915         Записывает в bHasMessagedForUsage значение true
4916         Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *Message.ToString())
4917         Выходит из ближайшего цикла или switch — break;
4918       Ветка EShadowCVarBehavior::Assert
4919         Вызывает UE_LOGF(LogConsoleManager, Fatal, "%ls", *Message.ToString())
4920         Выходит из ближайшего цикла или switch — break;
4925 Возвращает true
```

<a id="sym-1192000"></a>

## FConsoleVariableShadow::FConsoleVariableShadow

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4943 · function

```
FConsoleVariableShadow::FConsoleVariableShadow(const TCHAR * CVarToShadow,EShadowCVarBehavior InLookupBehavior,EShadowCVarBehavior InUsageBehavior,bool bInIsDeprecated,const TCHAR * InDeprecatedVersion,const TCHAR * InDeprecationMessage)
```

AST · строки 4943–4954

```
4951 Инициализирует — : FConsoleObjectShadowData(CVarToShadow, InLookupBehavior, InUsageBehavior, bInIsDeprecated, InDeprecatedVersion, InDeprecationMessage) , RealVariable(nullptr)
4953 Пустое тело функции.
```

