# Записи 1205001–1206000

[По модулям](README.md) · [Предыдущий том](symbols-1205.md) · [Следующий том](symbols-1207.md)

<a id="sym-1205001"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 539 · function

```
size_t FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

Границы Ctags · строки 539–543

```
541 Объявляет — static SIZE_T OsAllocationGranularity = FPlatformMemory::GetConstants().OsAllocationGranularity;
542 Возвращает OsAllocationGranularity
```

<a id="sym-1205002"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 545 · function

```
size_t FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

Границы Ctags · строки 545–549

```
547 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
548 Возвращает OSPageSize
```

<a id="sym-1205003"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 551 · function

```
FWindowsPlatformMemory::FPlatformVirtualMemoryBlock FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t InSize,size_t InAlignment)
```

Границы Ctags · строки 551–571

```
553 Объявляет — FPlatformVirtualMemoryBlock Result;
554 Записывает в InSize значение Align(InSize, GetVirtualSizeAlignment())
555 Записывает в Result.VMSizeDivVirtualSizeAlignment значение InSize / GetVirtualSizeAlignment()
557 Объявляет — size_t Alignment = FMath::Max(InAlignment, GetVirtualSizeAlignment());
558 Вызывает check(Alignment <= GetVirtualSizeAlignment())
560 Объявляет — bool bTopDown = Result.GetActualSize() > 100ll * 1024 * 1024;
562 Записывает в Result.Ptr значение VirtualAlloc(NULL, Result.GetActualSize(), MEM_RESERVE | (bTopDown ? MEM_TOP_DOWN : 0), PAGE_NOACCESS)
565 Если (!LIKELY(Result.Ptr))
567   Вызывает FPlatformMemory::OnOutOfMemory(Result.GetActualSize(), Alignment)
569 Вызывает check(Result.Ptr && IsAligned(Result.Ptr, Alignment))
570 Возвращает Result
```

<a id="sym-1205004"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 575 · function

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

Границы Ctags с фрагментами · строки 575–588

```
577 Если (Ptr)
579   Вызывает check(GetActualSize() > 0)
581   Вызывает CA_SUPPRESS(6001)
583   Вызывает verify(VirtualFree(Ptr, 0, MEM_RELEASE) != 0)
585   Записывает в Ptr значение nullptr
586   Записывает в VMSizeDivVirtualSizeAlignment значение 0
```

<a id="sym-1205005"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 590 · function

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 590–600

```
592 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
593 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
595 Объявляет — uint8* UsePtr = ((uint8*)Ptr) + InOffset;
596 Если (VirtualAlloc(UsePtr, InSize, MEM_COMMIT, PAGE_READWRITE) != UsePtr)
598   Вызывает FPlatformMemory::OnOutOfMemory(InSize, 0)
```

<a id="sym-1205006"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 602 · function

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 602–608

```
604 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
605 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
606 Объявляет — uint8* UsePtr = ((uint8*)Ptr) + InOffset;
607 Вызывает VirtualFree(UsePtr, InSize, MEM_DECOMMIT)
```

<a id="sym-1205007"></a>

## FWindowsPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 614 · function

```
FPlatformMemory::FSharedMemoryRegion * FWindowsPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size,const void * pSecurityAttributes)
```

AST с фрагментами · строки 614–704

```
616 Объявляет — FString Name;
619 Объявляет — FGuid Guid;
620 Если (FGuid::ParseExact(InName, EGuidFormats::DigitsWithHyphensInBraces, Guid))
623   Записывает в Name значение Guid.ToString(EGuidFormats::DigitsWithHyphensInBraces)
625 Иначе
628   Записывает в Name значение TEXT("Global\\")
629   Обновляет Name операцией += с InName
632 Объявляет — DWORD OpenMappingAccess = FILE_MAP_READ;
633 Вызывает check(AccessMode != 0)
634 Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Write)
636   Записывает в OpenMappingAccess значение FILE_MAP_WRITE
638 Иначе
638   Если (AccessMode == (FPlatformMemory::ESharedMemoryAccess::Write | FPlatformMemory::ESharedMemoryAccess::Read))
640     Записывает в OpenMappingAccess значение FILE_MAP_ALL_ACCESS
643 Объявляет — HANDLE Mapping = NULL;
644 Если (bCreate)
646   Объявляет — DWORD CreateMappingAccess = PAGE_READONLY;
647   Вызывает check(AccessMode != 0)
648   Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Write)
650     Записывает в CreateMappingAccess значение PAGE_WRITECOPY
652   Иначе
652     Если (AccessMode == (FPlatformMemory::ESharedMemoryAccess::Write | FPlatformMemory::ESharedMemoryAccess::Read))
654       Записывает в CreateMappingAccess значение PAGE_READWRITE
657   Объявляет — DWORD MaxSizeHigh = (Size >> 32);
658   Объявляет — DWORD MaxSizeLow = Size & 0xFFFFFFFF;
660   Записывает в Mapping значение CreateFileMapping(INVALID_HANDLE_VALUE, (SECURITY_ATTRIBUTES*)pSecurityAttributes, CreateMappingAccess, MaxSizeHigh, MaxSizeLow, *Name)
662   Если (Mapping == NULL)
664     Объявляет — DWORD ErrNo = GetLastError();
665     Вызывает UE_LOGF(LogHAL, Warning, "CreateFileMapping(file=INVALID_HANDLE_VALUE, security=NULL, protect=0x%x, MaxSizeHigh=%d, MaxSizeLow=%d, name='%ls') failed with GetLastError() = %d", CreateMappingAccess, MaxSizeHigh, MaxSizeLow, *Name, ErrNo )
671 Иначе
673   Записывает в Mapping значение OpenFileMapping(OpenMappingAccess, FALSE, *Name)
675   Если (Mapping == NULL)
677     Объявляет — DWORD ErrNo = GetLastError();
678     Вызывает UE_LOGF(LogHAL, Warning, "OpenFileMapping(access=0x%x, inherit=false, name='%ls') failed with GetLastError() = %d", OpenMappingAccess, *Name, ErrNo )
685 Если (Mapping == NULL)
687   Возвращает NULL
690 Объявляет — void* Ptr = MapViewOfFile(Mapping, OpenMappingAccess, 0, 0, Size);
691 Если (Ptr == NULL)
693   Объявляет — DWORD ErrNo = GetLastError();
694   Вызывает UE_LOG(LogHAL, Warning, TEXT("MapViewOfFile(mapping=0x%" UPTRINT_x_FMT ", access=0x%x, OffsetHigh=0, OffsetLow=0, NumBytes=%" SIZE_T_FMT ") failed with GetLastError() = %d"), Mapping, OpenMappingAccess, Size, ErrNo )
699   Вызывает CloseHandle(Mapping)
700   Возвращает NULL
703 Возвращает new FWindowsSharedMemoryRegion(Name, AccessMode, Ptr, Size, Mapping)
```

<a id="sym-1205008"></a>

## FWindowsPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 706 · function

```
bool FWindowsPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

AST с фрагментами · строки 706–741

```
708 Объявляет — bool bAllSucceeded = true;
710 Если (MemoryRegion)
712   Объявляет — FWindowsSharedMemoryRegion * WindowsRegion = static_cast< FWindowsSharedMemoryRegion* >( MemoryRegion );
714   Если (!UnmapViewOfFile(WindowsRegion->GetAddress()))
716     Записывает в bAllSucceeded значение false
718     Объявляет — int ErrNo = GetLastError();
719     Вызывает UE_LOGF(LogHAL, Warning, "UnmapViewOfFile(address=%p) failed with GetLastError() = %d", WindowsRegion->GetAddress(), ErrNo )
725   Если (!CloseHandle(WindowsRegion->GetMapping()))
727     Записывает в bAllSucceeded значение false
729     Объявляет — int ErrNo = GetLastError();
730     Вызывает UE_LOG(LogHAL, Warning, TEXT("CloseHandle(handle=0x%" UPTRINT_x_FMT ") failed with GetLastError() = %d"), WindowsRegion->GetMapping(), ErrNo )
737   Операция — delete WindowsRegion
740 Возвращает bAllSucceeded
```

<a id="sym-1205009"></a>

## FWindowsPlatformMemory::InternalUpdateStats

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 743 · function

```
void FWindowsPlatformMemory::InternalUpdateStats(const FPlatformMemoryStats & MemoryStats)
```

Передаёт управление SET_MEMORY_STAT с аргументами  STAT_WindowsSpecificMemoryStat, MemoryStats.WindowsSpecificMemoryStat . Сам вызов записан как отдельная инструкция.

AST · строки 743–747

```
746 Вызывает SET_MEMORY_STAT( STAT_WindowsSpecificMemoryStat, MemoryStats.WindowsSpecificMemoryStat )
```

<a id="sym-1205010"></a>

## LLMAlloc

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 761 · function

```
void * LLMAlloc(size_t Size)
```

AST · строки 761–773

```
763 Объявляет — size_t AlignedSize = Align(Size, LLMPageSize);
765 Объявляет — off_t DirectMem = 0;
766 Объявляет — void* Addr = VirtualAlloc(NULL, Size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
768 Вызывает check(Addr)
770 Обновляет LLMMallocTotal операцией += с static_cast<int64>(AlignedSize)
772 Возвращает Addr
```

<a id="sym-1205011"></a>

## LLMFree

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 775 · function

```
void LLMFree(void * Addr,size_t Size)
```

AST · строки 775–781

```
777 Вызывает VirtualFree(Addr, 0, MEM_RELEASE)
779 Объявляет — size_t AlignedSize = Align(Size, LLMPageSize);
780 Обновляет LLMMallocTotal операцией -= с static_cast<int64>(AlignedSize)
```

<a id="sym-1205012"></a>

## FWindowsPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 784 · function

```
bool FWindowsPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

AST · строки 784–791

```
786 Записывает в OutAllocFunction значение LLMAlloc
787 Записывает в OutFreeFunction значение LLMFree
788 Записывает в OutAlignment значение LLMPageSize
790 Возвращает true
```

<a id="sym-1205013"></a>

## GetVirtualAllocPageStatus

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 795 · function

```
FVirtualAllocPageStatus & GetVirtualAllocPageStatus()
```

Границы Ctags · строки 795–799

```
797 Объявляет — static FVirtualAllocPageStatus PageBits;
798 Возвращает PageBits
```

<a id="sym-1205014"></a>

## MiMallocVirtualAlloc

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 801 · function

```
LPVOID __stdcall MiMallocVirtualAlloc(LPVOID lpAddress,SIZE_T dwSize,DWORD flAllocationType,DWORD flProtect)
```

AST · строки 801–820

```
803 Объявляет — LPVOID Result = VirtualAlloc(lpAddress, dwSize, flAllocationType, flProtect);
804 Если (Result && FLowLevelMemTracker::IsEnabled())
806   Если (flAllocationType & MEM_RESERVE)
808     Объявляет — SIZE_T dwOldSize;
809     Вызывает GetVirtualAllocPageStatus().AddReservationSize(Result, dwSize, dwOldSize)
810     Вызывает LLMCheck(dwOldSize == 0 || dwSize == dwOldSize)
812   Если (flAllocationType & MEM_COMMIT)
814     Объявляет — int64 DeltaSize = GetVirtualAllocPageStatus().MarkChangedAndReturnDeltaSize(Result, dwSize, true /* bCommitted */);
815     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
816     Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, DeltaSize)
819 Возвращает Result
```

<a id="sym-1205015"></a>

## MiMallocVirtualFree

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 822 · function

```
BOOL __stdcall MiMallocVirtualFree(LPVOID lpAddress,SIZE_T dwSize,DWORD dwFreeType)
```

AST · строки 822–838

```
824 Если (dwFreeType & (MEM_DECOMMIT | MEM_RELEASE) && FLowLevelMemTracker::IsEnabled())
826   Объявляет — SIZE_T AllocationSize = dwSize;
827   Если (dwFreeType & MEM_RELEASE)
829     Вызывает LLMCheck(AllocationSize == 0)
830     Записывает в AllocationSize значение GetVirtualAllocPageStatus().GetAndRemoveReservationSize(lpAddress)
831     Вызывает LLMCheck(AllocationSize > 0)
833   Объявляет — int64 DeltaSize = GetVirtualAllocPageStatus().MarkChangedAndReturnDeltaSize(lpAddress, AllocationSize, false /* bCommitted */);
834   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
835   Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, DeltaSize)
837 Возвращает VirtualFree(lpAddress, dwSize, dwFreeType)
```

<a id="sym-1205016"></a>

## MiMallocVirtualAlloc2

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 843 · function

```
PVOID __stdcall MiMallocVirtualAlloc2(HANDLE Process,PVOID BaseAddress,SIZE_T Size,ULONG AllocationType,ULONG PageProtection,void * ExtendedParameters,ULONG ParameterCount)
```

AST · строки 843–863

```
846 Объявляет — PVOID Result = GOSVirtualAlloc2(Process, BaseAddress, Size, AllocationType, PageProtection, ExtendedParameters, ParameterCount);
847 Если (Result && FLowLevelMemTracker::IsEnabled())
849   Если (AllocationType & MEM_RESERVE)
851     Объявляет — SIZE_T OldSize;
852     Вызывает GetVirtualAllocPageStatus().AddReservationSize(Result, Size, OldSize)
853     Вызывает LLMCheck(OldSize == 0 || OldSize == Size)
855   Если (AllocationType & MEM_COMMIT)
857     Объявляет — int64 DeltaSize = GetVirtualAllocPageStatus().MarkChangedAndReturnDeltaSize(Result, Size, true /* bCommitted */);
858     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
859     Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, DeltaSize)
862 Возвращает Result
```

<a id="sym-1205017"></a>

## GetMiMallocVirtualAlloc2

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 865 · function

```
VirtualAlloc2Func GetMiMallocVirtualAlloc2()
```

AST · строки 865–881

```
867 Записывает в GOSVirtualAlloc2 значение nullptr
868 Объявляет — HINSTANCE hDll;
869 Записывает в hDll значение LoadLibrary(TEXT("kernelbase.dll"))
870 Если (hDll != NULL)
876   Записывает в GOSVirtualAlloc2 значение (VirtualAlloc2Func)(void *)GetProcAddress(hDll, "VirtualAlloc2FromApp")
877   Если (GOSVirtualAlloc2 == nullptr)
877     Записывает в GOSVirtualAlloc2 значение (VirtualAlloc2Func)(void *)GetProcAddress(hDll, "VirtualAlloc2")
878   Вызывает FreeLibrary(hDll)
880 Возвращает GOSVirtualAlloc2 ? MiMallocVirtualAlloc2 : nullptr
```

<a id="sym-1205018"></a>

## MiMallocNtAllocateVirtualMemoryEx

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 886 · function

```
NTSTATUS __stdcall MiMallocNtAllocateVirtualMemoryEx(HANDLE Process,PVOID * BaseAddress,SIZE_T * Size,ULONG AllocationType,ULONG PageProtection,PVOID ExtendedParameters,ULONG ParameterCount)
```

AST · строки 886–906

```
889 Объявляет — NTSTATUS Result = GOSNtAllocateVirtualMemoryEx(Process, BaseAddress, Size, AllocationType, PageProtection, ExtendedParameters, ParameterCount);
890 Если (*BaseAddress && FLowLevelMemTracker::IsEnabled())
892   Если (AllocationType & MEM_RESERVE)
894     Объявляет — SIZE_T OldSize;
895     Вызывает GetVirtualAllocPageStatus().AddReservationSize(*BaseAddress, *Size, OldSize)
896     Вызывает LLMCheck(OldSize == 0 || OldSize == *Size)
898   Если (AllocationType & MEM_COMMIT)
900     Объявляет — int64 DeltaSize = GetVirtualAllocPageStatus().MarkChangedAndReturnDeltaSize(*BaseAddress, *Size, true /* bCommitted */);
901     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
902     Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, DeltaSize)
905 Возвращает Result
```

<a id="sym-1205019"></a>

## GetMiMallocNtAllocateVirtualMemoryEx

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 908 · function

```
NtAllocateVirtualMemoryExFunc GetMiMallocNtAllocateVirtualMemoryEx()
```

AST · строки 908–919

```
910 Записывает в GOSNtAllocateVirtualMemoryEx значение nullptr
911 Объявляет — HINSTANCE hDll = LoadLibrary(TEXT("ntdll.dll"));
912 Если (hDll != NULL)
915   Записывает в GOSNtAllocateVirtualMemoryEx значение (NtAllocateVirtualMemoryExFunc)(void *)GetProcAddress(hDll, "NtAllocateVirtualMemoryEx")
916   Вызывает FreeLibrary(hDll)
918 Возвращает GOSNtAllocateVirtualMemoryEx ? MiMallocNtAllocateVirtualMemoryEx : nullptr
```

<a id="sym-1205020"></a>

## FWindowsPlatformMemory::MiMallocInit

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 925 · function

```
void FWindowsPlatformMemory::MiMallocInit()
```

AST · строки 925–936

```
927 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER && MIMALLOC_ENABLED
928   Объявляет — mi_ext_win32_allocators_t allocators;
929   Записывает в allocators.VirtualAlloc значение MiMallocVirtualAlloc
930   Записывает в allocators.VirtualFree значение MiMallocVirtualFree
931   Записывает в allocators.VirtualAlloc2 значение GetMiMallocVirtualAlloc2()
932   Записывает в allocators.NtAllocateVirtualMemoryEx значение GetMiMallocNtAllocateVirtualMemoryEx()
934   Вызывает mi_ext_set_win32_allocators(&allocators)
```

<a id="sym-1205021"></a>

## GetOSVersionsHelper

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 147 · function

```
int32 GetOSVersionsHelper(TCHAR * OutOSVersionLabel,int32 OSVersionLabelLength,TCHAR * OutOSSubVersionLabel,int32 OSSubVersionLabelLength)
```

AST с фрагментами · строки 147–383

```
149 Объявляет — int32 ErrorCode = (int32)FWindowsOSVersionHelper::SUCCEEDED;
152 Объявляет — SYSTEM_INFO SystemInfo;
153 Вызывает GetNativeSystemInfo( &SystemInfo )
155 Объявляет — OSVERSIONINFOEX OsVersionInfo = {0};
156 Записывает в OsVersionInfo.dwOSVersionInfoSize значение sizeof( OSVERSIONINFOEX )
157 Объявляет — FString OSVersionLabel = "Windows (unknown version)";
158 Объявляет — FString OSSubVersionLabel;
159 Ветка препроцессора — #ifdef __clang__
160   Операция — #pragma clang diagnostic push
161   Операция — #pragma clang diagnostic ignored "-Wdeprecated-declarations"
162   Ветка препроцессора — #else
163     Операция — #pragma warning(push)
164     Операция — #pragma warning(disable : 4996) // 'function' was declared deprecated
166 Вызывает CA_SUPPRESS(28159)
167 Если ( GetVersionEx( (LPOSVERSIONINFO)&OsVersionInfo ) )
167   Операция — 
168 Ветка препроцессора — #ifdef __clang__
169   Операция — #pragma clang diagnostic pop
170   Ветка препроцессора — #else
171     Операция — #pragma warning(pop)
174 Объявляет — bool bIsInvalidVersion = false;
176 Выбор ветви — switch (OsVersionInfo.dwMajorVersion)
178   Ветка 6
179     Выбор ветви — switch (OsVersionInfo.dwMinorVersion)
181       Ветка 1
182         Если (OsVersionInfo.wProductType == VER_NT_WORKSTATION)
184           Записывает в OSVersionLabel значение TEXT("Windows 7")
186         Иначе
188           Записывает в OSVersionLabel значение TEXT("Windows Server 2008 R2")
190         Выходит из ближайшего цикла или switch — break;
191       Ветка 2
192         Если (OsVersionInfo.wProductType == VER_NT_WORKSTATION)
194           Записывает в OSVersionLabel значение TEXT("Windows 8")
196         Иначе
198           Записывает в OSVersionLabel значение TEXT("Windows Server 2012")
200         Выходит из ближайшего цикла или switch — break;
201       Ветка 3
202         Если (OsVersionInfo.wProductType == VER_NT_WORKSTATION)
204           Записывает в OSVersionLabel значение TEXT("Windows 8.1")
206         Иначе
208           Записывает в OSVersionLabel значение TEXT("Windows Server 2012 R2")
210         Выходит из ближайшего цикла или switch — break;
211       Ветка default
212         Обновляет ErrorCode операцией |= с (int32)FWindowsOSVersionHelper::ERROR_UNKNOWNVERSION
213         Выходит из ближайшего цикла или switch — break;
215     Выходит из ближайшего цикла или switch — break;
216   Ветка 10
217     Выбор ветви — switch (OsVersionInfo.dwMinorVersion)
219       Ветка 0
220         Если (OsVersionInfo.wProductType == VER_NT_WORKSTATION)
224           Если (OsVersionInfo.dwBuildNumber >= 22000)
226             Записывает в OSVersionLabel значение TEXT("Windows 11")
228           Иначе
230             Записывает в OSVersionLabel значение TEXT("Windows 10")
233         Иначе
237           Если (OsVersionInfo.dwBuildNumber >= 20348)
239             Записывает в OSVersionLabel значение TEXT("Windows Server 2022")
241           Иначе
243             Записывает в OSVersionLabel значение TEXT("Windows Server 2019")
252         Объявляет — FString DisplayVersion;
253         Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), TEXT("DisplayVersion"), DisplayVersion))
255           Обновляет OSVersionLabel операцией += с FString::Printf(TEXT(" (%s)"), *DisplayVersion)
257         Иначе
259           Объявляет — FString ReleaseId;
260           Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), TEXT("ReleaseId"), ReleaseId))
262             Обновляет OSVersionLabel операцией += с FString::Printf(TEXT(" (Release %s)"), *ReleaseId)
266         Объявляет — FString UpdateBuildRevision;
267         Если (!FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), TEXT("UBR"), UpdateBuildRevision))
269           Записывает в UpdateBuildRevision значение TEXT("UNKNOWN")
273         Обновляет OSVersionLabel операцией += с FString::Printf(TEXT(" [%u.%u.%u.%s]"), (uint32)OsVersionInfo.dwMajorVersion, (uint32)OsVersionInfo.dwMinorVersion, (uint32)OsVersionInfo.dwBuildNumber, *UpdateBuildRevision)
275         Выходит из ближайшего цикла или switch — break;
276       Ветка default
277         Обновляет ErrorCode операцией |= с (int32)FWindowsOSVersionHelper::ERROR_UNKNOWNVERSION
278         Выходит из ближайшего цикла или switch — break;
280     Выходит из ближайшего цикла или switch — break;
281   Ветка default
282     Обновляет ErrorCode операцией |= с FWindowsOSVersionHelper::ERROR_UNKNOWNVERSION
283     Выходит из ближайшего цикла или switch — break;
286 Если (OsVersionInfo.dwMajorVersion >= 6)
288   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS typedef BOOL( WINAPI *LPFN_GETPRODUCTINFO )(DWORD, DWORD, DWORD, DWORD, PDWORD);
290   Объявляет — LPFN_GETPRODUCTINFO fnGetProductInfo = (LPFN_GETPRODUCTINFO)GetProcAddress( GetModuleHandle( TEXT( "kernel32.dll" ) ), "GetProductInfo" );
291   Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if( fnGetProductInfo != NULL )
294   Объявляет — DWORD Type;
295   Вызывает fnGetProductInfo( OsVersionInfo.dwMajorVersion, OsVersionInfo.dwMinorVersion, 0, 0, &Type )
297   Выбор ветви — switch( Type )
299     Ветка PRODUCT_ULTIMATE
300       Записывает в OSSubVersionLabel значение TEXT( "Ultimate Edition" )
301       Выходит из ближайшего цикла или switch — break;
302     Ветка PRODUCT_PROFESSIONAL
303       Записывает в OSSubVersionLabel значение TEXT( "Professional" )
304       Выходит из ближайшего цикла или switch — break;
305     Ветка PRODUCT_HOME_PREMIUM
306       Записывает в OSSubVersionLabel значение TEXT( "Home Premium Edition" )
307       Выходит из ближайшего цикла или switch — break;
308     Ветка PRODUCT_HOME_BASIC
309       Записывает в OSSubVersionLabel значение TEXT( "Home Basic Edition" )
310       Выходит из ближайшего цикла или switch — break;
311     Ветка PRODUCT_ENTERPRISE
312       Записывает в OSSubVersionLabel значение TEXT( "Enterprise Edition" )
313       Выходит из ближайшего цикла или switch — break;
314     Ветка PRODUCT_BUSINESS
315       Записывает в OSSubVersionLabel значение TEXT( "Business Edition" )
316       Выходит из ближайшего цикла или switch — break;
317     Ветка PRODUCT_STARTER
318       Записывает в OSSubVersionLabel значение TEXT( "Starter Edition" )
319       Выходит из ближайшего цикла или switch — break;
320     Ветка PRODUCT_CLUSTER_SERVER
321       Записывает в OSSubVersionLabel значение TEXT( "Cluster Server Edition" )
322       Выходит из ближайшего цикла или switch — break;
323     Ветка PRODUCT_DATACENTER_SERVER
324       Записывает в OSSubVersionLabel значение TEXT( "Datacenter Edition" )
325       Выходит из ближайшего цикла или switch — break;
326     Ветка PRODUCT_DATACENTER_SERVER_CORE
327       Записывает в OSSubVersionLabel значение TEXT( "Datacenter Edition (core installation)" )
328       Выходит из ближайшего цикла или switch — break;
329     Ветка PRODUCT_ENTERPRISE_SERVER
330       Записывает в OSSubVersionLabel значение TEXT( "Enterprise Edition" )
331       Выходит из ближайшего цикла или switch — break;
332     Ветка PRODUCT_ENTERPRISE_SERVER_CORE
333       Записывает в OSSubVersionLabel значение TEXT( "Enterprise Edition (core installation)" )
334       Выходит из ближайшего цикла или switch — break;
335     Ветка PRODUCT_ENTERPRISE_SERVER_IA64
336       Записывает в OSSubVersionLabel значение TEXT( "Enterprise Edition for Itanium-based Systems" )
337       Выходит из ближайшего цикла или switch — break;
338     Ветка PRODUCT_SMALLBUSINESS_SERVER
339       Записывает в OSSubVersionLabel значение TEXT( "Small Business Server" )
340       Выходит из ближайшего цикла или switch — break;
341     Ветка PRODUCT_SMALLBUSINESS_SERVER_PREMIUM
342       Записывает в OSSubVersionLabel значение TEXT( "Small Business Server Premium Edition" )
343       Выходит из ближайшего цикла или switch — break;
344     Ветка PRODUCT_STANDARD_SERVER
345       Записывает в OSSubVersionLabel значение TEXT( "Standard Edition" )
346       Выходит из ближайшего цикла или switch — break;
347     Ветка PRODUCT_STANDARD_SERVER_CORE
348       Записывает в OSSubVersionLabel значение TEXT( "Standard Edition (core installation)" )
349       Выходит из ближайшего цикла или switch — break;
350     Ветка PRODUCT_WEB_SERVER
351       Записывает в OSSubVersionLabel значение TEXT( "Web Server Edition" )
352       Выходит из ближайшего цикла или switch — break;
355   Операция — else { OSSubVersionLabel = TEXT( "(type unknown)" )
358   Обновляет ErrorCode операцией |= с (int32)FWindowsOSVersionHelper::ERROR_GETPRODUCTINFO_FAILED
362 Ветка препроцессора — #if 0
365   Если ( OsVersionInfo.szCSDVersion[0] != 0 )
367     Обновляет OSSubVersionLabel операцией += с FString::Printf( TEXT( " (%s)" ), OsVersionInfo.szCSDVersion )
369   Ветка препроцессора — #else
371     Записывает в OSSubVersionLabel значение OsVersionInfo.szCSDVersion
```

<a id="sym-1205022"></a>

## FWindowsOSVersionHelper::GetOSVersions

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 385 · function

```
int32 FWindowsOSVersionHelper::GetOSVersions(FString & OutOSVersionLabel,FString & OutOSSubVersionLabel)
```

AST · строки 385–399

```
387 Объявляет — TCHAR OSVersionLabel[128];
388 Объявляет — TCHAR OSSubVersionLabel[128];
390 Записывает в OSVersionLabel[0] значение TEXT('\0')
391 Записывает в OSSubVersionLabel[0] значение TEXT('\0')
393 Объявляет — int32 Result = GetOSVersionsHelper( OSVersionLabel, UE_ARRAY_COUNT(OSVersionLabel), OSSubVersionLabel, UE_ARRAY_COUNT(OSSubVersionLabel) );
395 Записывает в OutOSVersionLabel значение OSVersionLabel
396 Записывает в OutOSSubVersionLabel значение OSSubVersionLabel
398 Возвращает Result
```

<a id="sym-1205023"></a>

## __anon144fc7810111::GetOSVersionHelper

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 403 · function

```
bool __anon144fc7810111::GetOSVersionHelper(TCHAR * OutString,int32 Length)
```

AST с фрагментами · строки 403–432

```
405 Объявляет — int32 ErrorCode = (int32)FWindowsOSVersionHelper::SUCCEEDED;
408 Объявляет — SYSTEM_INFO SystemInfo;
409 Вызывает GetNativeSystemInfo(&SystemInfo)
411 Объявляет — OSVERSIONINFOEX OsVersionInfo = { 0 };
412 Записывает в OsVersionInfo.dwOSVersionInfoSize значение sizeof(OSVERSIONINFOEX)
413 Ветка препроцессора — #ifdef __clang__
414   Операция — #pragma clang diagnostic push
415   Операция — #pragma clang diagnostic ignored "-Wdeprecated-declarations"
416   Ветка препроцессора — #else
417     Операция — #pragma warning(push)
418     Операция — #pragma warning(disable : 4996) // 'function' was declared deprecated
420 Вызывает CA_SUPPRESS(28159) if (GetVersionEx((LPOSVERSIONINFO)&OsVersionInfo))
422 Ветка препроцессора — #ifdef __clang__
423   Операция — #pragma clang diagnostic pop
424   Ветка препроцессора — #else
425     Операция — #pragma warning(pop)
428 Вызывает FCString::Snprintf(OutString, Length, TEXT("%d.%d.%d.%d.%d.64bit"), OsVersionInfo.dwMajorVersion, OsVersionInfo.dwMinorVersion, OsVersionInfo.dwBuildNumber, OsVersionInfo.wProductType, OsVersionInfo.wSuiteMask)
429 Возвращает true
431 Возвращает false
```

<a id="sym-1205024"></a>

## __anon144fc7810111::FStorageDevice::FStorageDevice

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 440 · function

```
__anon144fc7810111::FStorageDevice::FStorageDevice(FString && InSerialNumber,WIDECHAR DriveLetter)
```

AST · строки 440–446

```
441 Инициализирует — : SerialNumber(MoveTemp(InSerialNumber)) , Drive(DriveLetter) , Stats{ DriveLetter, 0, 0, EStorageDeviceType ::Unknown}
445 Вызывает SerialNumber.TrimStartAndEndInline()
```

<a id="sym-1205025"></a>

## __anon144fc7810111::LogStorageInformationWarning

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 453 · function

```
void __anon144fc7810111::LogStorageInformationWarning(HRESULT HRes,const TCHAR * message)
```

AST · строки 453–476

```
455 Объявляет — IErrorInfo* ErrorInfo = nullptr;
456 Вызывает GetErrorInfo(0, &ErrorInfo)
457 Если (ErrorInfo)
459   Объявляет — BSTR ErrorMessage;
460   Вызывает ErrorInfo->GetDescription(&ErrorMessage)
461   Если (ErrorMessage && *ErrorMessage)
463     Вызывает UE_LOGF(LogWindows, Log, "%ls [%ls]", message, ErrorMessage)
465   Иначе
467     Вызывает UE_LOGF(LogWindows, Log, "%ls [error code %x]", message, HRes)
469   Вызывает ::SysFreeString(ErrorMessage)
470   Вызывает ErrorInfo->Release()
472 Иначе
474   Вызывает UE_LOGF(LogWindows, Log, "%ls [error code %x]", message, HRes)
```

<a id="sym-1205026"></a>

## __anon144fc7810111::CollectStorageInformationImpl

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 479 · function

```
void __anon144fc7810111::CollectStorageInformationImpl()
```

AST · строки 479–719

```
481 Объявляет — IWbemLocator* WbemLocator = nullptr;
482 Объявляет — IWbemServices* WbemServices = nullptr;
484 Если (!FWindowsPlatformMisc::CoInitialize())
486   Завершает вызов без значения
488 Объявляет — HRESULT hres = CoInitializeSecurity(NULL, -1, NULL, NULL, RPC_C_AUTHN_LEVEL_DEFAULT, RPC_C_IMP_LEVEL_IMPERSONATE, NULL, EOAC_NONE, NULL);
489 Если (FAILED(hres))
491   Вызывает LogStorageInformationWarning(hres, TEXT("Error initializing COM"))
492   Вызывает FWindowsPlatformMisc::CoUninitialize()
493   Завершает вызов без значения
495 Записывает в hres значение CoCreateInstance(CLSID_WbemLocator, 0, CLSCTX_INPROC_SERVER, IID_IWbemLocator, (LPVOID*)&WbemLocator)
496 Если (FAILED(hres))
498   Вызывает LogStorageInformationWarning(hres, TEXT("Error creating Wbem instance"))
499   Вызывает FWindowsPlatformMisc::CoUninitialize()
500   Завершает вызов без значения
502 Записывает в hres значение WbemLocator->ConnectServer(_bstr_t(L"ROOT\\microsoft\\windows\\storage"), NULL, NULL, 0, NULL, 0, 0, &WbemServices)
503 Если (FAILED(hres))
505   Вызывает LogStorageInformationWarning(hres, TEXT("Error connecting to storage service"))
506   Вызывает WbemLocator->Release()
507   Вызывает FWindowsPlatformMisc::CoUninitialize()
508   Завершает вызов без значения
510 Записывает в hres значение CoSetProxyBlanket( WbemServices, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, NULL, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, NULL, EOAC_NONE )
520 Если (FAILED(hres))
522   Вызывает LogStorageInformationWarning(hres, TEXT("Error setting authentication information"))
523   Вызывает WbemServices->Release()
524   Вызывает WbemLocator->Release()
525   Вызывает FWindowsPlatformMisc::CoUninitialize()
526   Завершает вызов без значения
530 Объявляет — IEnumWbemClassObject* StorageEnumerator = nullptr;
531 Записывает в hres значение WbemServices->ExecQuery( bstr_t("WQL"), bstr_t("SELECT * FROM MSFT_DiskToPartition"), WBEM_FLAG_FORWARD_ONLY, NULL, &StorageEnumerator)
538 Если (FAILED(hres))
540   Вызывает LogStorageInformationWarning(hres, TEXT("Error listing partitions"))
541   Вызывает WbemServices->Release()
542   Вызывает WbemLocator->Release()
543   Вызывает FWindowsPlatformMisc::CoUninitialize()
544   Завершает вызов без значения
548 Цикл с условием — while (StorageEnumerator)
550   Объявляет — ULONG Returned;
551   Объявляет — IWbemClassObject* StorageWbemObject[10]{};
552   Записывает в hres значение StorageEnumerator->Next(WBEM_INFINITE, 10, StorageWbemObject, &Returned)
553   Если (FAILED(hres))
555     Вызывает LogStorageInformationWarning(hres, TEXT("Error iterating over partitions"))
556     Выходит из ближайшего цикла или switch — break;
558   Иначе
558     Если (Returned == 0)
560       Выходит из ближайшего цикла или switch — break;
562   Цикл — for (ULONG i = 0; i < Returned; ++i)
564     Объявляет — VARIANT Disk;
565     Объявляет — VARIANT Partition;
567     Вызывает StorageWbemObject[i]->Get(L"Disk", 0, &Disk, NULL, NULL)
568     Вызывает StorageWbemObject[i]->Get(L"Partition", 0, &Partition, NULL, NULL)
570     Объявляет — IWbemClassObject* PartitionObject = nullptr;
571     Объявляет — IWbemClassObject* DiskObject = nullptr;
572     Записывает в hres значение WbemServices->GetObject( Partition.bstrVal, WBEM_FLAG_RETURN_WBEM_COMPLETE, NULL, &PartitionObject, NULL)
578     Если (SUCCEEDED(hres))
580       Записывает в hres значение WbemServices->GetObject( Disk.bstrVal, WBEM_FLAG_RETURN_WBEM_COMPLETE, NULL, &DiskObject, NULL)
586       Если (SUCCEEDED(hres))
588         Объявляет — VARIANT Drive;
589         Записывает в hres значение PartitionObject->Get(L"DriveLetter", 0, &Drive, NULL, NULL)
590         Если (SUCCEEDED(hres))
592           Если (Drive.uiVal != 0)
594             Объявляет — VARIANT SerialNumber;
595             Записывает в hres значение DiskObject->Get(L"SerialNumber", 0, &SerialNumber, NULL, NULL)
596             Если (SUCCEEDED(hres))
598               Вызывает StorageDevices.Emplace(SerialNumber.bstrVal, Drive.uiVal)
599               Вызывает VariantClear(&SerialNumber)
601             Иначе
603               Вызывает LogStorageInformationWarning(hres, TEXT("Error retrieving serial number"))
605             Вызывает VariantClear(&Drive)
608         Иначе
610           Вызывает LogStorageInformationWarning(hres, TEXT("Error retrieving drive letter"))
612         Вызывает DiskObject->Release()
614       Иначе
616         Вызывает LogStorageInformationWarning(hres, TEXT("Error retrieving disk information"))
618       Вызывает PartitionObject->Release()
620     Иначе
622       Вызывает LogStorageInformationWarning(hres, TEXT("Error retrieving partition information"))
625     Вызывает VariantClear(&Disk)
626     Вызывает VariantClear(&Partition)
627     Вызывает StorageWbemObject[i]->Release()
631 Вызывает StorageEnumerator->Release()
632 Записывает в hres значение WbemServices->ExecQuery( bstr_t("WQL"), bstr_t("SELECT * FROM MSFT_PhysicalDisk"), WBEM_FLAG_FORWARD_ONLY, NULL, &StorageEnumerator)
639 Если (FAILED(hres))
641   Вызывает LogStorageInformationWarning(hres, TEXT("Error when querying physical disks"))
642   Вызывает WbemServices->Release()
643   Вызывает WbemLocator->Release()
644   Вызывает FWindowsPlatformMisc::CoUninitialize()
645   Завершает вызов без значения
648 Цикл с условием — while (StorageEnumerator)
650   Объявляет — ULONG Returned;
651   Объявляет — IWbemClassObject* StorageWbemObject = nullptr;
652   Записывает в hres значение StorageEnumerator->Next(WBEM_INFINITE, 1, &StorageWbemObject, &Returned)
653   Если (FAILED(hres))
655     Вызывает LogStorageInformationWarning(hres, TEXT("Error when iterating over physical disks"))
656     Выходит из ближайшего цикла или switch — break;
658   Иначе
658     Если (Returned == 0)
660       Выходит из ближайшего цикла или switch — break;
664   Объявляет — VARIANT SerialNumber;
665   Объявляет — VARIANT MediaType;
666   Объявляет — VARIANT BusType;
667   Объявляет — VARIANT SpindleSpeed;
669   Вызывает StorageWbemObject->Get(L"SerialNumber", 0, &SerialNumber, NULL, NULL)
670   Вызывает StorageWbemObject->Get(L"MediaType", 0, &MediaType, NULL, NULL)
671   Вызывает StorageWbemObject->Get(L"BusType", 0, &BusType, NULL, NULL)
672   Вызывает StorageWbemObject->Get(L"SpindleSpeed", 0, &SpindleSpeed, NULL, NULL)
674   Объявляет — FString OriginalSerial(SerialNumber.bstrVal);
676   Объявляет — FStringView Serial = FStringView(OriginalSerial).TrimStartAndEnd();
678   Перебор — for (FStorageDevice& StorageDevice : StorageDevices)
680     Если (StorageDevice.SerialNumber == Serial)
682       Если (MediaType.uiVal == 3)
684         Записывает в StorageDevice.Stats.DriveType значение EStorageDeviceType::HDD
686       Иначе
686         Если (MediaType.uiVal == 4)
688           Если (BusType.uiVal == 17)
690             Записывает в StorageDevice.Stats.DriveType значение EStorageDeviceType::NVMe
692           Иначе
692             Если (SpindleSpeed.uintVal != 0)
694               Записывает в StorageDevice.Stats.DriveType значение EStorageDeviceType::Hybrid
696             Иначе
698               Записывает в StorageDevice.Stats.DriveType значение EStorageDeviceType::SSD
701         Иначе
703           Записывает в StorageDevice.Stats.DriveType значение EStorageDeviceType::Other
708   Вызывает VariantClear(&BusType)
709   Вызывает VariantClear(&MediaType)
710   Вызывает VariantClear(&SerialNumber)
711   Вызывает StorageWbemObject->Release()
714 Вызывает StorageEnumerator->Release()
715 Вызывает WbemServices->Release()
716 Вызывает WbemLocator->Release()
717 Вызывает FWindowsPlatformMisc::CoUninitialize()
718 Вызывает FWindowsPlatformMisc::UpdateDriveFreeSpace()
```

<a id="sym-1205027"></a>

## __anon144fc7810111::FCollectStorageInformationAsyncThread::FCollectStorageInformationAsyncThread

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 726 · function

```
__anon144fc7810111::FCollectStorageInformationAsyncThread::FCollectStorageInformationAsyncThread()
```

AST · строки 726–730

```
727 Инициализирует — : HThread(NULL) , HThreadId(0)
729 Пустое тело функции.
```

<a id="sym-1205028"></a>

## __anon144fc7810111::FCollectStorageInformationAsyncThread::~FCollectStorageInformationAsyncThread

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 732 · function

```
__anon144fc7810111::FCollectStorageInformationAsyncThread::~FCollectStorageInformationAsyncThread()
```

AST · строки 732–742

```
734 Если (HThread)
736   Если (::WaitForSingleObject(HThread, 1000) == WAIT_OBJECT_0)
738     Вызывает ::CloseHandle(HThread)
740   Записывает в HThread значение NULL
```

<a id="sym-1205029"></a>

## __anon144fc7810111::CollectStorageInformationAsyncProc

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 746 · function

```
DWORD WINAPI __anon144fc7810111::CollectStorageInformationAsyncProc(LPVOID Arg)
```

AST · строки 746–750

```
748 Вызывает CollectStorageInformationImpl()
749 Возвращает 0
```

<a id="sym-1205030"></a>

## __anon144fc7810111::CollectStorageInformationAsync

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 752 · function

```
void __anon144fc7810111::CollectStorageInformationAsync()
```

AST · строки 752–760

```
754 Записывает в GCollectStorageInformationAsyncThread.HThread значение ::CreateThread(NULL, 0, CollectStorageInformationAsyncProc, NULL, 0, &GCollectStorageInformationAsyncThread.HThreadId)
755 Если (GCollectStorageInformationAsyncThread.HThread == NULL)
757   Вызывает UE_LOGF(LogWindows, Error, "Unable to create thread for CollectStorageInformationAsync, running synchronous...")
758   Вызывает CollectStorageInformationImpl()
```

<a id="sym-1205031"></a>

## __anon144fc7810111::WaitOnCollectStorageInformationAsync

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 763 · function

```
void __anon144fc7810111::WaitOnCollectStorageInformationAsync()
```

AST · строки 763–771

```
765 Ветка препроцессора — #if ALLOW_COLLECT_STORAGE_INFORMATION
766   Если (GCollectStorageInformationAsync && ::GetCurrentThreadId() != GCollectStorageInformationAsyncThread.HThreadId)
768     Вызывает ::WaitForSingleObject(GCollectStorageInformationAsyncThread.HThread, INFINITE)
```

<a id="sym-1205032"></a>

## __anon144fc7810111::CollectStorageInformation

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 773 · function

```
void __anon144fc7810111::CollectStorageInformation()
```

AST · строки 773–785

```
775 Ветка препроцессора — #if ALLOW_COLLECT_STORAGE_INFORMATION
776   Если (GCollectStorageInformationAsync)
778     Вызывает CollectStorageInformationAsync()
780   Иначе
782     Вызывает CollectStorageInformationImpl()
```

<a id="sym-1205033"></a>

## LexToString

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 788 · function

```
const TCHAR * LexToString(EStorageDeviceType StorageType)
```

AST · строки 788–807

```
790 Выбор ветви — switch (StorageType)
792   Ветка EStorageDeviceType::Other
793     Возвращает TEXT("Other")
794   Ветка EStorageDeviceType::HDD
795     Возвращает TEXT("HDD")
796   Ветка EStorageDeviceType::SSD
797     Возвращает TEXT("SSD")
798   Ветка EStorageDeviceType::NVMe
799     Возвращает TEXT("NVMe")
800   Ветка EStorageDeviceType::Hybrid
801     Возвращает TEXT("Hybrid")
802   Ветка EStorageDeviceType::Unknown
803     Операция — [[fallthrough]];
804   Ветка default
805     Возвращает TEXT("Unknown")
```

<a id="sym-1205034"></a>

## LexToString

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 809 · function

```
const TCHAR * LexToString(ETDRLevel TDRLevel)
```

AST · строки 809–826

```
811 Выбор ветви — switch (TDRLevel)
813   Ветка ETDRLevel::Disabled
814     Возвращает TEXT("Disabled")
815   Ветка ETDRLevel::BugCheck
816     Возвращает TEXT("BugCheck")
817   Ветка ETDRLevel::RecoverVGA
818     Возвращает TEXT("RecoverVGA")
819   Ветка ETDRLevel::Recover
820     Возвращает TEXT("Recover")
821   Ветка ETDRLevel::Invalid
822     Операция — [[fallthrough]];
823   Ветка default
824     Возвращает TEXT("Invalid")
```

<a id="sym-1205035"></a>

## PureCallHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 848 · function

```
void PureCallHandler()
```

AST · строки 848–869

```
850 Объявляет — static bool bHasAlreadyBeenCalled = false;
851 Вызывает UE_DEBUG_BREAK()
852 Если ( bHasAlreadyBeenCalled )
855   Если ( DefaultPureCallHandler )
857     Вызывает DefaultPureCallHandler()
860 Иначе
862   Записывает в bHasAlreadyBeenCalled значение true
863   Если ( GIsRunning )
865     Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("Core", "PureVirtualFunctionCalledWhileRunningApp", "Pure virtual function being called while application was running (GIsRunning == 1).") )
867   Вызывает UE_LOGF(LogWindows, Fatal,"Pure virtual function being called" )
```

<a id="sym-1205036"></a>

## PGO_WriteFile

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 872 · function

```
void PGO_WriteFile()
```

AST · строки 872–929

```
878 Объявляет — static uint32 FileCounter = 0;
881 Объявляет — TCHAR ExeFilePath[MAX_PATH + 1];
882 Вызывает GetModuleFileNameW(NULL, ExeFilePath, MAX_PATH + 1)
883 Объявляет — FString ExeFileName = FPaths::GetCleanFilename(ExeFilePath);
884 Объявляет — FString ExeFolder = FPaths::GetPath(ExeFilePath);
885 Объявляет — FString ExeFileNameWithoutExtension = FPaths::GetBaseFilename(ExeFilePath);
888 Объявляет — bool bSweepToSaveDir = FParse::Param(FCommandLine::Get(), TEXT("PGOSweepToSaveDir"));
889 Объявляет — FString OutputDirectory = bSweepToSaveDir ? FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("PGO")) : ExeFolder;
892 Объявляет — FString OutputFilePath;
893 Тело цикла — do
895   Объявляет — FString PGCFileName = FString::Printf(TEXT("%s!%d.pgc"), *ExeFileNameWithoutExtension, ++FileCounter);
896   Записывает в OutputFilePath значение FPaths::Combine(OutputDirectory, PGCFileName).Replace(TEXT("/"), TEXT("\\"))
893 Условие продолжения — (GetFileAttributesW(*OutputFilePath) != INVALID_FILE_ATTRIBUTES)
900 Ветка препроцессора — #if PLATFORM_WINDOWS_ARM64EC
901   Объявляет — FString PGOSweepPath = FPaths::Combine(ExeFolder, TEXT("arm64ec"), TEXT("pgosweep.exe"));
902   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
903     Объявляет — FString PGOSweepPath = FPaths::Combine(ExeFolder, TEXT("arm64"), TEXT("pgosweep.exe"));
904     Ветка препроцессора — #else
905       Объявляет — FString PGOSweepPath = FPaths::Combine(ExeFolder, TEXT("pgosweep.exe"));
908 Объявляет — FString CommandLine = FString::Printf(TEXT("/pid:%d \"%s\" \"%s\""), ::GetCurrentProcessId(), ExeFilePath, *OutputFilePath);
910 Объявляет — const bool bLaunchDetached = true;
911 Объявляет — const bool bLaunchHidden = true;
912 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
913 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*PGOSweepPath, *CommandLine, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, nullptr, nullptr, nullptr);
915 Если (ProcHandle.IsValid())
917   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
918   Объявляет — int32 ExitCode = 0;
919   Если (FPlatformProcess::GetProcReturnCode(ProcHandle, &ExitCode))
921     Вызывает UE_LOGF(LogWindows, Log, "pgosweep.exe exit code %d", ExitCode)
923   Вызывает FPlatformProcess::CloseProc(ProcHandle)
925 Иначе
927   Вызывает UE_LOGF(LogWindows, Error, "Failed to launch pgosweep.exe")
```

<a id="sym-1205037"></a>

## InitSHAHashes

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 952 · function

```
void InitSHAHashes()
```

AST · строки 952–986

```
954 Объявляет — uint32 SectionSize = 0;
955 Объявляет — void* SectionData = NULL;
957 Объявляет — HRSRC HashFileFindResH = FindResource(NULL,MAKEINTRESOURCE(ID_HASHFILE),RT_RCDATA);
958 Если ( HashFileFindResH )
961   Объявляет — HGLOBAL HashFileLoadResH = LoadResource(NULL,HashFileFindResH);
962   Если ( !HashFileLoadResH )
964     Вызывает FMessageDialog::ShowLastError()
966   Иначе
969     Записывает в SectionSize значение SizeofResource(NULL,HashFileFindResH)
971     Записывает в SectionData значение (uint8*)LockResource(HashFileLoadResH)
976 Если (SectionSize <= 1)
978   Завершает вызов без значения
982 Если ( SectionData )
984   Вызывает FSHA1::InitializeFileHashesFromBuffer((uint8*)SectionData, SectionSize)
```

<a id="sym-1205038"></a>

## SetProcessMemoryLimit

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 992 · function

```
void SetProcessMemoryLimit(SIZE_T ProcessMemoryLimitMB)
```

AST · строки 992–1003

```
994 Объявляет — HANDLE JobObject = ::CreateJobObject(nullptr, TEXT("UE4-JobObject"));
995 Вызывает check(JobObject)
996 Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION JobLimitInfo;
997 Вызывает FMemory::Memzero( JobLimitInfo )
998 Записывает в JobLimitInfo.ProcessMemoryLimit значение 1024*1024*ProcessMemoryLimitMB
999 Записывает в JobLimitInfo.BasicLimitInformation.LimitFlags значение JOB_OBJECT_LIMIT_PROCESS_MEMORY
1000 Объявляет — const BOOL bSetJob = ::SetInformationJobObject(JobObject,JobObjectExtendedLimitInformation,&JobLimitInfo,sizeof(JobLimitInfo));
1002 Объявляет — const BOOL bAssign = ::AssignProcessToJobObject(JobObject, GetCurrentProcess());
```

<a id="sym-1205039"></a>

## FWindowsPlatformMisc::PlatformPreInit

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1005 · function

```
void FWindowsPlatformMisc::PlatformPreInit()
```

AST · строки 1005–1064

```
1009 Вызывает FGenericPlatformMisc::PlatformPreInit()
1011 Ветка препроцессора — #if WITH_APPLICATION_CORE && WITH_WINDOWS_CONFIGRULES
1013   Вызывает SCOPED_BOOT_TIMING("FWindowsConfigRules::Init")
1014   Вызывает FWindowsConfigRules::Init()
1017   Вызывает SCOPED_BOOT_TIMING("FWindowsConfigRules::Parse")
1018   Вызывает FWindowsConfigRules::SetStandardPredefinedVars()
1019   Вызывает FWindowsConfigRules::Parse()
1023 Вызывает FThreadHeartBeat::Get().GetOnThreadStuck().BindStatic(&FGenericCrashContext::OnThreadStuck)
1024 Вызывает FThreadHeartBeat::Get().GetOnThreadUnstuck().BindStatic(&FGenericCrashContext::OnThreadUnstuck)
1027 Ветка препроцессора — #if USE_BUNDLED_DBGHELP
1029   Если (IsWindows8OrGreater())
1032     Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
1033       Объявляет — FString DbgHlpPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/DbgHelp/arm64/dbghelp.dll");
1034       Ветка препроцессора — #else
1035         Объявляет — FString DbgHlpPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/DbgHelp/dbghelp.dll");
1037     Вызывает FPlatformProcess::GetDllHandle(*DbgHlpPath)
1042 Записывает в DefaultPureCallHandler значение _set_purecall_handler( PureCallHandler )
1044 Объявляет — const int32 MinResolution[] = {640,480};
1045 Если ( ::GetSystemMetrics(SM_CXSCREEN) < MinResolution[0] || ::GetSystemMetrics(SM_CYSCREEN) < MinResolution[1] )
1047   Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("Launch", "Error_ResolutionTooLow", "The current resolution is too low to run this game.") )
1048   Вызывает FPlatformMisc::RequestExit( false, TEXT("FWindowsPlatformMisc::PlatformPreInit.ResolutionTooLow"))
1052 Вызывает InitSHAHashes()
1054 Ветка препроцессора — #if !PLATFORM_CPU_ARM_FAMILY
1058   Если (CheckFeatureBit_X86(ECPUFeatureBits_X86::SSE42) == false)
1060     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Launch", "Error_CPUNotSupported", "This CPU does not support a required feature (SSE4.2)."))
1061     Вызывает FPlatformMisc::RequestExit(false, TEXT("FWindowsPlatformMisc::PlatformPreInit.CPUNotSupported"))
```

<a id="sym-1205040"></a>

## FWindowsPlatformMisc::PlatformInit

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1066 · function

```
void FWindowsPlatformMisc::PlatformInit()
```

AST с фрагментами · строки 1066–1100

```
1068 Вызывает FGenericPlatformMisc::LogNameEventStatsInit()
1070 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER == 1800
1072   Вызывает _set_FMA3_enable(0)
1076 Вызывает timeBeginPeriod( 1 )
1079 Вызывает UE_LOGF(LogInit, Log, "Computer: %ls", FPlatformProcess::ComputerName() )
1080 Вызывает UE_LOGF(LogInit, Log, "User: %ls", FPlatformProcess::UserName() )
1083 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
1084 Вызывает UE_LOG(LogInit, Log, TEXT("CPU Page size=%" SIZE_T_FMT ", Cores=%i"), MemoryConstants.PageSize, FPlatformMisc::NumberOfCores() )
1087 Вызывает UE_LOGF(LogInit, Log, "High frequency timer resolution =%f MHz", 0.000001 / FPlatformTime::GetSecondsPerCycle() )
1090 Вызывает UE_LOGF(LogInit, Log, "Gaming Handheld Device: %d", FPlatformMisc::IsDeviceGamingHandheld() ? 1 : 0)
1093 Вызывает FWindowsPlatformStackWalk::RegisterOnModulesChanged()
1096 Вызывает CollectStorageInformation()
1099 Вызывает StartNetworkConnectionMonitoring()
```

<a id="sym-1205041"></a>

## FWindowsPlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1102 · function

```
void FWindowsPlatformMisc::PlatformTearDown()
```

Передаёт управление FPlatformProcess::CeaseBeingFirstInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1106

```
1105 Вызывает FPlatformProcess::CeaseBeingFirstInstance()
```

<a id="sym-1205042"></a>

## ConsoleCtrlHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1113 · function

```
BOOL WINAPI ConsoleCtrlHandler(DWORD CtrlType)
```

AST · строки 1113–1170

```
1116 Объявляет — bool IsRequestingExit = IsEngineExitRequested();
1117 Объявляет — static bool AppTermDelegateBroadcast = false;
1118 Если (!AppTermDelegateBroadcast)
1120   Вызывает RequestEngineExit(TEXT("ConsoleCtrl RequestExit"))
1122   Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast()
1124   Записывает в AppTermDelegateBroadcast значение true
1129 Если (CtrlType != CTRL_C_EVENT || FApp::IsUnattended())
1131   Записывает в IsRequestingExit значение true
1134 Если (!IsRequestingExit)
1136   Вызывает UE_LOGF(LogCore, Warning, "*** INTERRUPTED *** : SHUTTING DOWN")
1137   Вызывает UE_LOGF(LogCore, Warning, "*** INTERRUPTED *** : CTRL-C TO FORCE QUIT")
1141 Если (GLog)
1143   Вызывает GLog->Flush()
1145 Если (GWarn)
1147   Вызывает GWarn->Flush()
1149 Если (GError)
1151   Вызывает GError->Flush()
1154 Если (!IsRequestingExit)
1158   Возвращает true
1168 Вызывает TerminateProcess(GetCurrentProcess(), 0xc000013au)
1169 Возвращает false
```

<a id="sym-1205043"></a>

## FWindowsPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1172 · function

```
void FWindowsPlatformMisc::SetGracefulTerminationHandler()
```

AST · строки 1172–1209

```
1174 Если (GetConsoleWindow() == nullptr)
1176   Завершает вызов без значения
1180 Вызывает SetConsoleCtrlHandler(ConsoleCtrlHandler, true)
1182 Ветка препроцессора — #if !UE_BUILD_SHIPPING && PLATFORM_CPU_X86_FAMILY
1188   Объявляет — auto* SetCtrlCProc = (uint8*)SetConsoleCtrlHandler;
1189   Если (SetCtrlCProc[0] == 0xff && SetCtrlCProc[1] == 0x25)
1193     Записывает в SetCtrlCProc значение *(uint8**)(SetCtrlCProc + 6 + *(uint32*)(SetCtrlCProc + 2))
1197   Объявляет — uint8 Patch[] = { 0xb8, 0x01, 0x00, 0x00, 0x00, // mov eax, 1 0xc3 // ret };
1201   Объявляет — DWORD PrevProtection;
1202   Если (VirtualProtect(SetCtrlCProc, sizeof(Patch), PAGE_EXECUTE_READWRITE, &PrevProtection))
1204     Вызывает memcpy(SetCtrlCProc, Patch, sizeof(Patch))
1205     Вызывает VirtualProtect(SetCtrlCProc, sizeof(Patch), PrevProtection, &PrevProtection)
1206     Вызывает FlushInstructionCache(GetCurrentProcess(), nullptr, 0)
```

<a id="sym-1205044"></a>

## FWindowsPlatformMisc::CallGracefulTerminationHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1211 · function

```
void FWindowsPlatformMisc::CallGracefulTerminationHandler()
```

Передаёт управление ConsoleCtrlHandler с аргументами CTRL_CLOSE_EVENT. Сам вызов записан как отдельная инструкция.

AST · строки 1211–1214

```
1213 Вызывает ConsoleCtrlHandler(CTRL_CLOSE_EVENT)
```

<a id="sym-1205045"></a>

## FWindowsPlatformMisc::GetCrashHandlingType

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1218 · function

```
ECrashHandlingType FWindowsPlatformMisc::GetCrashHandlingType()
```

AST · строки 1218–1221

```
1220 Возвращает GCrashHandlingType
```

<a id="sym-1205046"></a>

## FWindowsPlatformMisc::SetCrashHandlingType

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1223 · function

```
ECrashHandlingType FWindowsPlatformMisc::SetCrashHandlingType(ECrashHandlingType Type)
```

AST · строки 1223–1227

```
1225 Записывает в GCrashHandlingType значение Type
1226 Возвращает GCrashHandlingType
```

<a id="sym-1205047"></a>

## FWindowsPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1229 · function

```
int32 FWindowsPlatformMisc::GetMaxPathLength()
```

AST с фрагментами · строки 1229–1261

```
1231 Операция — struct FLongPathsEnabled { bool bValue; FLongPathsEnabled() { HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll")); if (Handle == NULL) { bValue = false; } else { typedef BOOLEAN(NTAPI *RtlAreLongPathsEnabledFunc)(); RtlAreLongPathsEnabledFunc RtlAreLongPathsEnabled = (RtlAreLongPathsEnabledFunc)(void*)GetProcAddress(Handle, "RtlAreLongPathsEnabled"); if (RtlAreLongPathsEnabled != NULL) { bValue = RtlAreLongPathsEnabled(); } else { // Long paths are always supported under Wine bValue = FWindowsPlatformMisc::IsWine(); } } } }
1259 Объявляет — static FLongPathsEnabled LongPathsEnabled;
1260 Возвращает LongPathsEnabled.bValue? 32767 : MAX_PATH
```

<a id="sym-1205048"></a>

## FWindowsPlatformMisc::GetMaxPathLength::FLongPathsEnabled::FLongPathsEnabled

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1235 · function

```
FWindowsPlatformMisc::GetMaxPathLength::FLongPathsEnabled::FLongPathsEnabled()
```

AST с фрагментами · строки 1235–1256

```
1237 Объявляет — HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll"));
1238 Если (Handle == NULL)
1240   Записывает в bValue значение false
1242 Иначе
1244   Операция — typedef BOOLEAN(NTAPI *RtlAreLongPathsEnabledFunc)();
1245   Объявляет — RtlAreLongPathsEnabledFunc RtlAreLongPathsEnabled = (RtlAreLongPathsEnabledFunc)(void*)GetProcAddress(Handle, "RtlAreLongPathsEnabled");
1246   Если (RtlAreLongPathsEnabled != NULL)
1248     Записывает в bValue значение RtlAreLongPathsEnabled()
1250   Иначе
1253     Записывает в bValue значение FWindowsPlatformMisc::IsWine()
```

<a id="sym-1205049"></a>

## FWindowsPlatformMisc::GetExternalAppMaxPathLength

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1263 · function

```
int32 FWindowsPlatformMisc::GetExternalAppMaxPathLength()
```

AST · строки 1263–1267

```
1266 Возвращает MAX_PATH
```

<a id="sym-1205050"></a>

## FWindowsPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1269 · function

```
FString FWindowsPlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

AST · строки 1269–1291

```
1272 Объявляет — FString Buffer;
1273 Цикл — for(uint32 Length = 128;;)
1275   Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Buffer.GetCharArray();
1276   Вызывает CharArray.SetNumUninitialized(Length)
1278   Записывает в Length значение ::GetEnvironmentVariableW(VariableName, CharArray.GetData(), CharArray.Num())
1279   Если (Length == 0)
1281     Вызывает Buffer.Reset()
1282     Выходит из ближайшего цикла или switch — break;
1284   Иначе
1284     Если (Length < (uint32)CharArray.Num())
1286       Вызывает CharArray.SetNum(Length + 1)
1287       Выходит из ближайшего цикла или switch — break;
1290 Возвращает Buffer
```

<a id="sym-1205051"></a>

## FWindowsPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1293 · function

```
void FWindowsPlatformMisc::SetEnvironmentVar(const TCHAR * VariableName,const TCHAR * Value)
```

AST · строки 1293–1305

```
1295 Если (Value != nullptr && Value[0] == TEXT('\0'))
1297   Записывает в Value значение nullptr
1300 Объявляет — uint32 Error = ::SetEnvironmentVariable(VariableName, Value);
1301 Если (Error == 0)
1303   Вызывает UE_LOGF(LogWindows, Warning, "Failed to set EnvironmentVariable: %ls to : %ls", VariableName, Value)
```

<a id="sym-1205052"></a>

## FWindowsPlatformMisc::GetMacAddress

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1307 · function

```
TArray<uint8> FWindowsPlatformMisc::GetMacAddress()
```

AST · строки 1307–1332

```
1309 Объявляет — TArray<uint8> Result;
1310 Объявляет — IP_ADAPTER_INFO IpAddresses[16];
1311 Объявляет — ULONG OutBufferLength = sizeof(IP_ADAPTER_INFO) * 16;
1313 Объявляет — uint32 RetVal = GetAdaptersInfo(IpAddresses,&OutBufferLength);
1314 Если (RetVal == NO_ERROR)
1316   Объявляет — PIP_ADAPTER_INFO AdapterList = IpAddresses;
1318   Цикл с условием — while (AdapterList)
1321     Если (AdapterList->AddressLength > 0)
1324       Вызывает Result.AddZeroed(AdapterList->AddressLength)
1325       Вызывает FMemory::Memcpy(Result.GetData(),AdapterList->Address,AdapterList->AddressLength)
1326       Выходит из ближайшего цикла или switch — break;
1328     Записывает в AdapterList значение AdapterList->Next
1331 Возвращает Result
```

<a id="sym-1205053"></a>

## HardKillIfAutomatedTesting

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1339 · function

```
void HardKillIfAutomatedTesting()
```

AST · строки 1339–1353

```
1342 Объявляет — int32 FromCommandLine = 0;
1343 Вызывает FParse::Value( FCommandLine::Get(), TEXT("AutomatedPerfTesting="), FromCommandLine )
1344 Если (( FApp::IsUnattended() == true ) && ( FromCommandLine != 0 ) && ( FParse::Param(FCommandLine::Get(), TEXT("KillAllPopUpBlockingWindows")) == true ))
1347   Вызывает UE_LOGF(LogWindows, Warning, "Attempting to run KillAllPopUpBlockingWindows")
1351   Вызывает FPlatformProcess::LaunchURL( TEXT("KillAllPopUpBlockingWindows.bat"), NULL, NULL )
```

<a id="sym-1205054"></a>

## FWindowsPlatformMisc::SubmitErrorReport

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1356 · function

```
void FWindowsPlatformMisc::SubmitErrorReport(const TCHAR * InErrorHist,EErrorReportMode::Type InMode)
```

AST · строки 1356–1362

```
1358 Если ((!FPlatformMisc::IsDebuggerPresent() || GAlwaysReportCrash) && !FParse::Param(FCommandLine::Get(), TEXT("CrashForUAT")))
1360   Вызывает HardKillIfAutomatedTesting()
```

<a id="sym-1205055"></a>

## FWindowsPlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1365 · function

```
bool FWindowsPlatformMisc::IsDebuggerPresent()
```

AST · строки 1365–1368

```
1367 Возвращает !GIgnoreDebugger && !!::IsDebuggerPresent()
```

<a id="sym-1205056"></a>

## FWindowsPlatformMisc::GetProcessDiagnostics

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1370 · function

```
EProcessDiagnosticFlags FWindowsPlatformMisc::GetProcessDiagnostics()
```

AST · строки 1370–1403

```
1372 Объявляет — static EProcessDiagnosticFlags FoundDiagnostics = []() -> EProcessDiagnosticFlags { EProcessDiagnosticFlags Result = FGenericPlatformMisc::GetProcessDiagnostics(); TCHAR* ImageFileName = PathFindFileName(FPlatformProcess::ExecutablePath()); FString ImageFileSubkey = FString::Printf(TEXT("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\%s"), ImageFileName); // via https://docs.microsoft.com/en-us/windows-hardware/drivers/debugger/gflags-flag-table constexpr uint32 MemorySanitizerMask = 0x00000010| // FLG_HEAP_ENABLE_TAIL_CHECK 0x00000020| // FLG_HEAP_ENABLE_FREE_CHECK 0x00000080| // FLG_HEAP_VALIDATE_ALL 0x00000100| // FLG_APPLICATION_VERIFIER 0x00000800| // FLG_HEAP_ENABLE_TAGGING 0x00008000| // FLG_HEAP_ENABLE_TAG_BY_DLL 0x00200000| // FLG_HEAP_DISABLE_COALESCING 0x02000000; // FLG_HEAP_PAGE_ALLOCS DWORD Data, DataCount = sizeof(Data); if (ERROR_SUCCESS == RegGetValue(HKEY_LOCAL_MACHINE, *ImageFileSubkey, TEXT("GlobalFlag"), RRF_RT_REG_DWORD, nullptr, &Data, &DataCount)) { if (MemorySanitizerMask & Data) { Result |= EProcessDiagnosticFlags::MemorySanitizer; } } return Result; }();
1402 Возвращает FoundDiagnostics
```

<a id="sym-1205057"></a>

## FWindowsPlatformMisc::GetProcessDiagnostics::__anon144fc7810202

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1373 · function

```
EProcessDiagnosticFlags FWindowsPlatformMisc::GetProcessDiagnostics::__anon144fc7810202()
```

Лямбда AST · строки 1373–1400

```
1372 Захват лямбды — []
1374 Объявляет — EProcessDiagnosticFlags Result = FGenericPlatformMisc::GetProcessDiagnostics();
1376 Объявляет — TCHAR* ImageFileName = PathFindFileName(FPlatformProcess::ExecutablePath());
1377 Объявляет — FString ImageFileSubkey = FString::Printf(TEXT("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\%s"), ImageFileName);
1380 Объявляет — constexpr uint32 MemorySanitizerMask = 0x00000010| // FLG_HEAP_ENABLE_TAIL_CHECK 0x00000020| // FLG_HEAP_ENABLE_FREE_CHECK 0x00000080| // FLG_HEAP_VALIDATE_ALL 0x00000100| // FLG_APPLICATION_VERIFIER 0x00000800| // FLG_HEAP_ENABLE_TAGGING 0x00008000| // FLG_HEAP_ENABLE_TAG_BY_DLL 0x00200000| // FLG_HEAP_DISABLE_COALESCING 0x02000000;
1390 Объявляет — DWORD Data, DataCount = sizeof(Data);
1391 Если (ERROR_SUCCESS == RegGetValue(HKEY_LOCAL_MACHINE, *ImageFileSubkey, TEXT("GlobalFlag"), RRF_RT_REG_DWORD, nullptr, &Data, &DataCount))
1393   Если (MemorySanitizerMask & Data)
1395     Обновляет Result операцией |= с EProcessDiagnosticFlags::MemorySanitizer
1399 Возвращает Result
```

<a id="sym-1205058"></a>

## FWindowsPlatformMisc::AsymmetricThreadFenceHeavy

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1406 · function

```
void FWindowsPlatformMisc::AsymmetricThreadFenceHeavy()
```

AST · строки 1406–1413

```
1408 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlatformMisc::AsymmetricThreadFenceHeavy)
1412 Вызывает FlushProcessWriteBuffers()
```

<a id="sym-1205059"></a>

## FWindowsPlatformMisc::IsRemoteSession

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1415 · function

```
bool FWindowsPlatformMisc::IsRemoteSession()
```

AST · строки 1415–1418

```
1417 Возвращает ::GetSystemMetrics(SM_REMOTESESSION) != 0
```

<a id="sym-1205060"></a>

## FWindowsPlatformMisc::SetUTF8Output

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1420 · function

```
void FWindowsPlatformMisc::SetUTF8Output()
```

Передаёт управление SetConsoleOutputCP с аргументами CP_UTF8. Сам вызов записан как отдельная инструкция.

AST · строки 1420–1425

```
1424 Вызывает SetConsoleOutputCP(CP_UTF8)
```

<a id="sym-1205061"></a>

## FWindowsPlatformMisc::LocalPrint

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1427 · function

```
void FWindowsPlatformMisc::LocalPrint(const TCHAR * Message)
```

AST · строки 1427–1456

```
1429 Ветка препроцессора — #if USE_DEBUG_LOGGING
1431   Объявляет — static SRWLOCK Lock = SRWLOCK_INIT;
1437   Объявляет — constexpr int32 MaxOutputDebugStringLength = WORD_MAX / sizeof(TCHAR) - 1;
1438   Если (const int32 Len = FCString::Strlen(Message); LIKELY(Len <= MaxOutputDebugStringLength))
1440     Вызывает AcquireSRWLockShared(&Lock)
1441     Вызывает OutputDebugString(Message)
1442     Вызывает ReleaseSRWLockShared(&Lock)
1444   Иначе
1446     Вызывает AcquireSRWLockExclusive(&Lock)
1447     Объявляет — FStringView MessageView(Message, Len);
1448     Цикл — for (FString Part; !MessageView.IsEmpty(); MessageView.RightChopInline(MaxOutputDebugStringLength))
1450       Записывает в Part значение MessageView.Left(MaxOutputDebugStringLength)
1451       Вызывает OutputDebugString(*Part)
1453     Вызывает ReleaseSRWLockExclusive(&Lock)
```

<a id="sym-1205062"></a>

## FWindowsPlatformMisc::RequestExit

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1458 · function

```
void FWindowsPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST · строки 1458–1472

```
1460 Вызывает UE_LOGF(LogWindows, Log, "FPlatformMisc::RequestExit(%i, %ls)", Force, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
1464 Если ( Force )
1466   Вызывает RequestExitWithStatus(Force, GIsCriticalError ? 3 : 0, CallSite)
1468 Иначе
1470   Вызывает RequestExitWithStatus(false, 0, CallSite)
```

<a id="sym-1205063"></a>

## FWindowsPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1474 · function

```
void FWindowsPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite)
```

AST · строки 1474–1523

```
1476 Вызывает UE_LOGF(LogWindows, Log, "FPlatformMisc::RequestExitWithStatus(%i, %i, %ls)", Force, ReturnCode, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
1479 Ветка препроцессора — #if ENABLE_PGO_PROFILE && !defined(__clang__) && !defined(__INTEL_LLVM_COMPILER)
1481   Вызывает PGO_WriteFile()
1482   Вызывает TerminateProcess(GetCurrentProcess(), 0)
1483   Завершает вызов без значения
1484   Ветка препроцессора — #else
1486     Вызывает RequestEngineExit(TEXT("Win RequestExit"))
1488     Если (!UE::IsGCLocked())
1490       Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast()
1493     Если (Force)
1502       Если (GLog)
1504         Вызывает GLog->Flush()
1507       Если (UE::Core::Private::CVarWindowsRaiseExceptionsOnFaultTermination->GetBool())
1509         Если (ReturnCode != 0)
1511           Вызывает RaiseException(1)
1515       Вызывает TerminateProcess(GetCurrentProcess(), ReturnCode)
1517     Иначе
1520       Вызывает PostQuitMessage(ReturnCode)
```

<a id="sym-1205064"></a>

## FWindowsPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1525 · function

```
const TCHAR * FWindowsPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

AST · строки 1525–1545

```
1527 Вызывает check(OutBuffer && BufferCount)
1528 Записывает в *OutBuffer значение TEXT('\0')
1529 Если (Error == 0)
1531   Записывает в Error значение GetLastError()
1533 Вызывает FormatMessage( FORMAT_MESSAGE_FROM_SYSTEM, NULL, Error, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), OutBuffer, BufferCount, NULL )
1534 Объявляет — TCHAR* Found = FCString::Strchr(OutBuffer,TEXT('\r'));
1535 Если (Found)
1537   Записывает в *Found значение TEXT('\0')
1539 Записывает в Found значение FCString::Strchr(OutBuffer,TEXT('\n'))
1540 Если (Found)
1542   Записывает в *Found значение TEXT('\0')
1544 Возвращает OutBuffer
```

<a id="sym-1205065"></a>

## FWindowsPlatformMisc::CreateGuid

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1547 · function

```
void FWindowsPlatformMisc::CreateGuid(FGuid & Result)
```

AST · строки 1547–1562

```
1549 Если (AutoRTFM::IsTransactional())
1551   Записывает в Result значение AutoRTFM::Open([] { FGuid Guid; verify( CoCreateGuid( (GUID*)&Guid )==S_OK ); return Guid; })
1558 Иначе
1560   Вызывает verify( CoCreateGuid( (GUID*)&Result )==S_OK )
```

<a id="sym-1205066"></a>

## FWindowsPlatformMisc::CreateGuid::__anon144fc7810302

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1552 · function

```
FWindowsPlatformMisc::CreateGuid::__anon144fc7810302
```

Лямбда AST · строки 1552–1556

```
1551 Захват лямбды — []
1553 Объявляет — FGuid Guid;
1554 Вызывает verify( CoCreateGuid( (GUID*)&Guid )==S_OK )
1555 Возвращает Guid
```

<a id="sym-1205067"></a>

## FWindowsDialog::SetDlgItem

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1576 · function

```
bool FWindowsDialog::SetDlgItem(HWND HandleWnd,const TCHAR * Text,int32 DlgItemId,float DPIScale,int32 * PositionX,int32 * PositionY)
```

AST · строки 1576–1601

```
1578 Объявляет — SIZE SizeButton;
1580 Объявляет — HDC DC = CreateCompatibleDC(NULL);
1581 Вызывает GetTextExtentPoint32(DC, Text, wcslen(Text), &SizeButton)
1582 Вызывает DeleteDC(DC)
1583 Записывает в DC значение NULL
1585 Обновляет SizeButton.cx операцией += с (int)(14 * DPIScale)
1586 Обновляет SizeButton.cy операцией += с (int)(8 * DPIScale)
1587 Записывает в SizeButton.cx значение FMath::Max((int)(73 * DPIScale), (int)SizeButton.cx)
1588 Записывает в SizeButton.cy значение FMath::Max((int)(21 * DPIScale), (int)SizeButton.cy)
1590 Объявляет — HWND Handle = GetDlgItem(HandleWnd, DlgItemId);
1591 Если (Handle)
1593   Обновляет *PositionX операцией -= с (SizeButton.cx + (int)(7 * DPIScale))
1594   Вызывает SetWindowPos(Handle, HWND_TOP, *PositionX, *PositionY - SizeButton.cy, SizeButton.cx, SizeButton.cy, 0)
1595   Вызывает SetDlgItemText(HandleWnd, DlgItemId, Text)
1597   Возвращает true
1600 Возвращает false
```

<a id="sym-1205068"></a>

## FWindowsDialog::MessageBoxDlgGetDPI

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1603 · function

```
float FWindowsDialog::MessageBoxDlgGetDPI(HWND HandleWnd)
```

AST с фрагментами · строки 1603–1613

```
1605 Объявляет — HMODULE User32Module = GetModuleHandle(L"user32.dll");
1606 Если (User32Module == nullptr)
1606   Возвращает 1.0f
1608 Операция — typedef UINT(WINAPI* LPGetDpiForWindow)(HWND Hwnd);
1609 Объявляет — LPGetDpiForWindow GetDpiForWindow = (LPGetDpiForWindow)(void*)GetProcAddress(User32Module, "GetDpiForWindow");
1610 Если (GetDpiForWindow == nullptr)
1610   Возвращает 1.0f
1612 Возвращает static_cast<float>(GetDpiForWindow(HandleWnd)) / USER_DEFAULT_SCREEN_DPI
```

<a id="sym-1205069"></a>

## FWindowsDialog::SetWindowStyleFlags

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1615 · function

```
void FWindowsDialog::SetWindowStyleFlags(HWND HandleWnd,LONG Flags,bool bEnabled)
```

AST · строки 1615–1627

```
1617 Объявляет — LONG Style = GetWindowLong(HandleWnd, GWL_STYLE);
1618 Если (bEnabled)
1620   Обновляет Style операцией |= с Flags
1622 Иначе
1624   Обновляет Style операцией &= с ~Flags
1626 Вызывает SetWindowLong(HandleWnd, GWL_STYLE, Style)
```

<a id="sym-1205070"></a>

## FWindowsDialog::MeasureText

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1629 · function

```
SIZE FWindowsDialog::MeasureText(HWND HandleWnd,LPCWSTR Text,int TextLength)
```

AST · строки 1629–1642

```
1631 Объявляет — HDC DC = CreateCompatibleDC(NULL);
1632 Объявляет — HFONT Font = (HFONT)SendMessageW(HandleWnd, WM_GETFONT, 0, 0);
1633 Вызывает SelectObject(DC, Font)
1634 Объявляет — RECT TextRect{};
1635 Вызывает DrawTextW(DC, Text, TextLength, &TextRect, DT_CALCRECT | DT_EDITCONTROL | DT_LEFT | DT_EXPANDTABS)
1636 Вызывает DeleteDC(DC)
1638 Объявляет — SIZE TextSize;
1639 Записывает в TextSize.cx значение TextRect.right - TextRect.left
1640 Записывает в TextSize.cy значение TextRect.bottom - TextRect.top
1641 Возвращает TextSize
```

<a id="sym-1205071"></a>

## FWindowsDialog::UpdateEditTextScrollbar

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1644 · function

```
void FWindowsDialog::UpdateEditTextScrollbar(HWND HandleWnd,float DPIScale)
```

AST · строки 1644–1658

```
1646 Объявляет — RECT MessageRect;
1647 Вызывает GetWindowRect(HandleWnd, &MessageRect)
1648 Объявляет — SIZE MessageSize;
1649 Записывает в MessageSize.cx значение MessageRect.right - MessageRect.left - (int)(20 * DPIScale)
1650 Записывает в MessageSize.cy значение MessageRect.bottom - MessageRect.top - (int)(16 * DPIScale)
1652 Объявляет — SIZE TextSize = MeasureText(HandleWnd, *Text, Text.Len());
1654 Объявляет — bool bNeedsHScroll = TextSize.cx > MessageSize.cx;
1655 Вызывает SetWindowStyleFlags(HandleWnd, WS_HSCROLL, bNeedsHScroll)
1656 Объявляет — bool bNeedsVScroll = TextSize.cy > MessageSize.cy;
1657 Вызывает SetWindowStyleFlags(HandleWnd, WS_VSCROLL, bNeedsVScroll)
```

<a id="sym-1205072"></a>

## FWindowsDialog::Close

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1660 · function

```
void FWindowsDialog::Close(EAppReturnType::Type NewResult)
```

AST · строки 1660–1665

```
1662 Записывает в WasClosed значение true
1663 Записывает в Result значение NewResult
1664 Вызывает DestroyWindow(DialogHwnd)
```

<a id="sym-1205073"></a>

## FWindowsDialog::OnInitDialog

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1667 · function

```
bool FWindowsDialog::OnInitDialog()
```

AST · строки 1667–1770

```
1670 Объявляет — POINT Point;
1672 Вызывает GetWindowRect(DialogHwnd, &DefaultWindowRect)
1673 Вызывает GetClientRect(DialogHwnd, &ClientRect)
1674 Записывает в WasClosed значение false
1676 Записывает в Point.x значение ClientRect.right
1677 Записывает в Point.y значение ClientRect.bottom
1679 Объявляет — float DPIScale = MessageBoxDlgGetDPI(DialogHwnd);
1681 Объявляет — int32 PositionX = Point.x - (int)(5 * DPIScale);
1682 Объявляет — int32 PositionY = Point.y - (int)(10 * DPIScale);
1685 Объявляет — FString CancelString;
1686 Объявляет — FString RetryString;
1687 Объявляет — FString ContinueString;
1688 Объявляет — FString NoToAllString;
1689 Объявляет — FString NoString;
1690 Объявляет — FString YesToAllString;
1691 Объявляет — FString YesString;
1692 Объявляет — FString OKString;
1696 Если (!GConfig)
1698   Записывает в CancelString значение TEXT("Cancel")
1699   Записывает в RetryString значение TEXT("Retry")
1700   Записывает в ContinueString значение TEXT("Continue")
1701   Записывает в NoToAllString значение TEXT("No to All")
1702   Записывает в NoString значение TEXT("No")
1703   Записывает в YesToAllString значение TEXT("Yes to All")
1704   Записывает в YesString значение TEXT("Yes")
1705   Записывает в OKString значение TEXT("OK")
1707 Иначе
1709   Записывает в CancelString значение NSLOCTEXT("UnrealEd", "Cancel", "Cancel").ToString()
1710   Записывает в RetryString значение NSLOCTEXT("UnrealEd", "Retry", "Retry").ToString()
1711   Записывает в ContinueString значение NSLOCTEXT("UnrealEd", "Continue", "Continue").ToString()
1712   Записывает в NoToAllString значение NSLOCTEXT("UnrealEd", "NoToAll", "No to All").ToString()
1713   Записывает в NoString значение NSLOCTEXT("UnrealEd", "No", "No").ToString()
1714   Записывает в YesToAllString значение NSLOCTEXT("UnrealEd", "YesToAll", "Yes to All").ToString()
1715   Записывает в YesString значение NSLOCTEXT("UnrealEd", "Yes", "Yes").ToString()
1716   Записывает в OKString значение NSLOCTEXT("UnrealEd", "OK", "OK").ToString()
1718 Вызывает SetDlgItem(DialogHwnd, *ContinueString, IDC_CONTINUE, DPIScale, &PositionX, &PositionY)
1719 Вызывает SetDlgItem(DialogHwnd, *RetryString, IDC_RETRY, DPIScale, &PositionX, &PositionY)
1720 Вызывает SetDlgItem(DialogHwnd, *CancelString, IDC_CANCEL, DPIScale, &PositionX, &PositionY)
1721 Вызывает SetDlgItem(DialogHwnd, *NoToAllString, IDC_NOTOALL, DPIScale, &PositionX, &PositionY)
1722 Вызывает SetDlgItem(DialogHwnd, *NoString, IDC_NO_B, DPIScale, &PositionX, &PositionY)
1723 Вызывает SetDlgItem(DialogHwnd, *YesToAllString, IDC_YESTOALL, DPIScale, &PositionX, &PositionY)
1724 Вызывает SetDlgItem(DialogHwnd, *YesString, IDC_YES, DPIScale, &PositionX, &PositionY)
1725 Вызывает SetDlgItem(DialogHwnd, *OKString, IDC_OK, DPIScale, &PositionX, &PositionY)
1727 Вызывает SetDlgItemText(DialogHwnd, IDC_MESSAGE, *Text)
1728 Вызывает SetWindowText(DialogHwnd, *Caption)
1730 Объявляет — HWND MessageHandle = GetDlgItem(DialogHwnd, IDC_MESSAGE);
1731 Вызывает UpdateEditTextScrollbar(MessageHandle, DPIScale)
1734 Объявляет — HWND ParentWindow = GetTopWindow(DialogHwnd);
1735 Если (ParentWindow)
1737   Вызывает SetWindowPos(ParentWindow, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
1740 Вызывает SetForegroundWindow(DialogHwnd)
1741 Вызывает SetWindowPos(DialogHwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
1745 Вызывает SetWindowPos(DialogHwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
1746 Если (ParentWindow)
1748   Вызывает SetWindowPos(ParentWindow, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
1752 Объявляет — int Width = DefaultWindowRect.right - DefaultWindowRect.left;
1753 Объявляет — int Height = DefaultWindowRect.bottom - DefaultWindowRect.top;
1754 Объявляет — SIZE TextSize = MeasureText(MessageHandle, *Text, Text.Len());
1756 Объявляет — HMONITOR Monitor = MonitorFromWindow(DialogHwnd, MONITOR_DEFAULTTONEAREST);
1757 Объявляет — MONITORINFO MonInfo;
1758 Записывает в MonInfo.cbSize значение sizeof(MONITORINFO)
1759 Вызывает GetMonitorInfo(Monitor, &MonInfo)
1760 Объявляет — int MonitorWidth = MonInfo.rcMonitor.right - MonInfo.rcMonitor.left;
1761 Объявляет — int MonitorHeight = MonInfo.rcMonitor.bottom - MonInfo.rcMonitor.top;
1763 Объявляет — int NewWidth = FMath::Clamp((int)((float)TextSize.cx + 100.0f * DPIScale), Width, (int)((float)MonitorWidth * 0.8f));
1764 Объявляет — int NewHeight = FMath::Clamp((int)((float)TextSize.cy + 165.0f * DPIScale), Height, (int)((float)MonitorHeight * 0.8f));
1765 Объявляет — int NewLeft = DefaultWindowRect.left - (NewWidth - Width) / 2;
1766 Объявляет — int NewTop = DefaultWindowRect.top - (NewHeight - Height) / 2;
1767 Вызывает SetWindowPos(DialogHwnd, HWND_NOTOPMOST, NewLeft, NewTop, NewWidth, NewHeight, SWP_NOZORDER)
1769 Возвращает true
```

<a id="sym-1205074"></a>

## FWindowsDialog::SetDialogTextInClipboard

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1772 · function

```
void FWindowsDialog::SetDialogTextInClipboard(HWND HandleWnd)
```

AST · строки 1772–1788

```
1774 Объявляет — size_t TextByteCount = Text.GetAllocatedSize();
1775 Объявляет — HGLOBAL StrClipboardMemory = GlobalAlloc(GMEM_MOVEABLE, TextByteCount);
1776 Если (StrClipboardMemory == nullptr)
1776   Завершает вызов без значения
1778 Объявляет — void* StrTarget = GlobalLock(StrClipboardMemory);
1779 Если (StrTarget == nullptr)
1779   Завершает вызов без значения
1780 Вызывает memcpy(StrTarget, *Text, TextByteCount)
1781 Записывает в ((char*)StrTarget)[TextByteCount] значение 0
1782 Вызывает GlobalUnlock(StrClipboardMemory)
1784 Если (!OpenClipboard(HandleWnd))
1784   Завершает вызов без значения
1785 Если (!EmptyClipboard())
1785   Завершает вызов без значения
1786 Вызывает SetClipboardData(CF_UNICODETEXT, StrClipboardMemory)
1787 Вызывает CloseClipboard()
```

<a id="sym-1205075"></a>

## FWindowsDialog::MessageBoxDlgProc

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1794 · function

```
PTRINT FWindowsDialog::MessageBoxDlgProc(HWND HandleWnd,uint32 Message,WPARAM WParam,LPARAM LParam)
```

AST · строки 1794–1975

```
1796 Выбор ветви — switch (Message)
1798   Ветка WM_INITDIALOG
1800     Возвращает OnInitDialog()
1802   Ветка WM_DESTROY
1804     Возвращает true
1806   Ветка WM_CLOSE
1808     Вызывает Close(Result)
1809     Возвращает true
1811   Ветка WM_COMMAND
1813     Выбор ветви — switch (LOWORD(WParam))
1815       Ветка IDC_OK
1816         Вызывает Close(EAppReturnType::Ok)
1817         Выходит из ближайшего цикла или switch — break;
1818       Ветка IDC_YES
1819         Вызывает Close(EAppReturnType::Yes)
1820         Выходит из ближайшего цикла или switch — break;
1821       Ветка IDC_YESTOALL
1822         Вызывает Close(EAppReturnType::YesAll)
1823         Выходит из ближайшего цикла или switch — break;
1824       Ветка IDC_NO_B
1825         Вызывает Close(EAppReturnType::No)
1826         Выходит из ближайшего цикла или switch — break;
1827       Ветка IDC_NOTOALL
1828         Вызывает Close(EAppReturnType::NoAll)
1829         Выходит из ближайшего цикла или switch — break;
1830       Ветка IDC_RETRY
1831         Вызывает Close(EAppReturnType::Retry)
1832         Выходит из ближайшего цикла или switch — break;
1833       Ветка IDC_CONTINUE
1834         Вызывает Close(EAppReturnType::Continue)
1835         Выходит из ближайшего цикла или switch — break;
1836       Ветка IDC_CANCEL
1837         Если (CancelButtonEnabled)
1839           Вызывает Close(EAppReturnType::Cancel)
1840           Выходит из ближайшего цикла или switch — break;
1842         Выходит из ближайшего цикла или switch — break;
1843       Ветка IDC_COPY
1845         Вызывает SetDialogTextInClipboard(HandleWnd)
1846         Выходит из ближайшего цикла или switch — break;
1848       Ветка default
1849         Возвращает false
1851     Возвращает true
1853   Ветка WM_CTLCOLORSTATIC
1855     Если ((HWND)LParam == GetDlgItem(HandleWnd, IDC_MESSAGE))
1857       Вызывает SetBkMode((HDC)WParam, TRANSPARENT)
1858       Возвращает (LRESULT)(GetSysColorBrush(COLOR_WINDOW))
1860     Иначе
1862       Возвращает false
1865   Ветка WM_PAINT
1867     Объявляет — PAINTSTRUCT Paint;
1868     Объявляет — HDC Hdc = BeginPaint(HandleWnd, &Paint);
1870     Объявляет — float DPIScale = MessageBoxDlgGetDPI(HandleWnd);
1872     Объявляет — RECT MainAreaRect;
1873     Записывает в MainAreaRect значение ClientRect
1874     Объявляет — const int ActionBarHeight = (int)(45 * DPIScale);
1875     Обновляет MainAreaRect.bottom операцией -= с ActionBarHeight
1876     Вызывает FillRect(Hdc, &MainAreaRect, GetSysColorBrush(COLOR_WINDOW))
1888     Вызывает EndPaint(HandleWnd, &Paint)
1889     Возвращает false
1891   Ветка WM_SIZE
1893     Объявляет — RECT PrevDialogRect = ClientRect;
1894     Вызывает GetClientRect(HandleWnd, &ClientRect)
1896     Объявляет — int ControlsStretch[] = { IDC_MESSAGE };
1901     Перебор — for (const int ControlId : ControlsStretch)
1903       Объявляет — HWND ControlHandle = GetDlgItem(HandleWnd, ControlId);
1904       Если (ControlHandle == nullptr)
1904         Переходит к следующей итерации — continue;
1906       Объявляет — RECT PrevMessageRect;
1907       Вызывает GetWindowRect(ControlHandle, &PrevMessageRect)
1908       Вызывает ScreenToClient(HandleWnd, (POINT*)&PrevMessageRect.left)
1909       Вызывает ScreenToClient(HandleWnd, (POINT*)&PrevMessageRect.right)
1911       Вызывает SetWindowPos(ControlHandle, 0, PrevMessageRect.left, PrevMessageRect.top, (PrevMessageRect.right - PrevMessageRect.left) + (ClientRect.right - PrevDialogRect.right), (PrevMessageRect.bottom - PrevMessageRect.top) + (ClientRect.bottom - PrevDialogRect.bottom), SWP_NOZORDER)
1918     Объявляет — int ControlsBottomRight[] = { IDC_OK, IDC_YES, IDC_YESTOALL, IDC_NO_B, IDC_NOTOALL, IDC_CANCEL, IDC_RETRY, IDC_CONTINUE };
1923     Перебор — for (const int ControlId : ControlsBottomRight)
1925       Объявляет — HWND ControlHandle = GetDlgItem(HandleWnd, ControlId);
1926       Если (ControlHandle == nullptr)
1926         Переходит к следующей итерации — continue;
1928       Объявляет — RECT PrevMessageRect;
1929       Вызывает GetWindowRect(ControlHandle, &PrevMessageRect)
1930       Вызывает ScreenToClient(HandleWnd, (POINT*)&PrevMessageRect.left)
1931       Вызывает ScreenToClient(HandleWnd, (POINT*)&PrevMessageRect.right)
1933       Вызывает SetWindowPos(ControlHandle, 0, PrevMessageRect.left + (ClientRect.right - PrevDialogRect.right), PrevMessageRect.top + (ClientRect.bottom - PrevDialogRect.bottom), (PrevMessageRect.right - PrevMessageRect.left), (PrevMessageRect.bottom - PrevMessageRect.top), SWP_NOZORDER)
1940     Объявляет — float DPIScale = MessageBoxDlgGetDPI(HandleWnd);
1942     Объявляет — HWND MessageHandle = GetDlgItem(HandleWnd, IDC_MESSAGE);
1943     Вызывает UpdateEditTextScrollbar(MessageHandle, DPIScale)
1945     Вызывает InvalidateRect(HandleWnd, nullptr, true)
1947     Возвращает true
1948   Ветка WM_GETMINMAXINFO
1950     Объявляет — MINMAXINFO* Info = (MINMAXINFO*)LParam;
1952     Записывает в Info->ptMinTrackSize.x значение DefaultWindowRect.right - DefaultWindowRect.left
1953     Записывает в Info->ptMinTrackSize.y значение DefaultWindowRect.bottom - DefaultWindowRect.top
1955     Возвращает true
1956   Ветка WM_DPICHANGED
1971     Возвращает true
1972   Ветка default
1973     Возвращает false
```

<a id="sym-1205076"></a>

## FWindowsDialog::FWindowsDialog

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1977 · function

```
FWindowsDialog::FWindowsDialog()
```

AST · строки 1977–1977

```
1977 Пустое тело функции.
```

<a id="sym-1205077"></a>

## FWindowsDialog::Show

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 1996 · function

```
EAppReturnType::Type FWindowsDialog::Show(HWND ParentWindowHandle,int Template)
```

AST · строки 1996–2043

```
1998 Объявляет — HACCEL AcceleratorHandle = LoadAccelerators(hInstance, MAKEINTRESOURCE(IDR_ACCEL1));
2000 Записывает в DialogHwnd значение CreateDialogParam(GetModuleHandle(NULL), MAKEINTRESOURCE(Template), ParentWindowHandle, [](HWND HandleWnd, uint32 Message, WPARAM WParam, LPARAM LParam) { FWindowsDialog* Instance; if (Message == WM_INITDIALOG) { Instance = (FWindowsDialog*)LParam; Instance->DialogHwnd = HandleWnd; SetWindowLongPtr(HandleWnd, DWLP_USER, (LPARAM)Instance); } else { Instance = (FWindowsDialog*)GetWindowLongPtr(HandleWnd, DWLP_USER); } return Instance->MessageBoxDlgProc(HandleWnd, Message, WParam, LParam); }, (LPARAM)this)
2017 Если (!DialogHwnd)
2019   Объявляет — DWORD LastError = GetLastError();
2020   Объявляет — TCHAR ErrorBuffer[1024];
2021   Вызывает FWindowsPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), LastError)
2022   Вызывает UE_LOGF(LogWindows, Error, "Failed to create dialog. %ls Error: 0x%X (%u)", ErrorBuffer, LastError, LastError)
2023   Возвращает Result
2026 Вызывает ShowWindow(DialogHwnd, SW_SHOW)
2027 Объявляет — MSG Msg;
2028 Цикл с условием — while (!WasClosed && GetMessageW(&Msg, NULL, 0, 0))
2030   Объявляет — bool bIsTextEditMsg = Msg.hwnd == GetDlgItem(DialogHwnd, IDC_MESSAGE);
2031   Объявляет — bool bCheckAccelerators = DialogHwnd == Msg.hwnd || (IsChild(DialogHwnd, Msg.hwnd) && !bIsTextEditMsg);
2032   Если (!(bCheckAccelerators && TranslateAccelerator(DialogHwnd, AcceleratorHandle, &Msg)) && !IsDialogMessage(DialogHwnd, &Msg))
2035     Вызывает TranslateMessage(&Msg)
2036     Вызывает DispatchMessage(&Msg)
2040 Вызывает DestroyAcceleratorTable(AcceleratorHandle)
2042 Возвращает Result
```

<a id="sym-1205078"></a>

## FWindowsDialog::Show::__anon144fc7810402

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2001 · function

```
FWindowsDialog::Show::__anon144fc7810402(HWND HandleWnd, uint32 Message, WPARAM WParam, LPARAM LParam)
```

Лямбда AST · строки 2001–2015

```
2001 Захват лямбды — []
2002 Объявляет — FWindowsDialog* Instance;
2003 Если (Message == WM_INITDIALOG)
2005   Записывает в Instance значение (FWindowsDialog*)LParam
2006   Записывает в Instance->DialogHwnd значение HandleWnd
2007   Вызывает SetWindowLongPtr(HandleWnd, DWLP_USER, (LPARAM)Instance)
2009 Иначе
2011   Записывает в Instance значение (FWindowsDialog*)GetWindowLongPtr(HandleWnd, DWLP_USER)
2014 Возвращает Instance->MessageBoxDlgProc(HandleWnd, Message, WParam, LParam)
```

<a id="sym-1205079"></a>

## FWindowsDialog::Show

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2046 · function

```
EAppReturnType::Type FWindowsDialog::Show(HWND ParentWindowHandle,EAppMsgType::Type MsgType,const FString & Text,const FString & Caption)
```

AST · строки 2046–2113

```
2048 Объявляет — FWindowsDialog Instance {};
2049 Объявляет — int MaxLength = 1 << 20;
2050 Если (Text.Len() > MaxLength)
2052   Записывает в Instance.Text значение Text.Left(MaxLength) + TEXT("\r\n[Message truncated]")
2054 Иначе
2056   Записывает в Instance.Text значение Text
2058 Записывает в Instance.Caption значение Caption
2060 Выбор ветви — switch (MsgType)
2062   Ветка EAppMsgType::Ok
2064     Записывает в Instance.CancelButtonEnabled значение false
2065     Записывает в Instance.Result значение EAppReturnType::Ok
2066     Возвращает Instance.Show(ParentWindowHandle, IDD_OK)
2068   Ветка EAppMsgType::YesNo
2070     Записывает в Instance.CancelButtonEnabled значение false
2071     Записывает в Instance.Result значение EAppReturnType::No
2072     Возвращает Instance.Show(ParentWindowHandle, IDD_YESNO)
2074   Ветка EAppMsgType::OkCancel
2076     Записывает в Instance.CancelButtonEnabled значение true
2077     Записывает в Instance.Result значение EAppReturnType::Cancel
2078     Возвращает Instance.Show(ParentWindowHandle, IDD_OKCANCEL)
2080   Ветка EAppMsgType::YesNoCancel
2082     Записывает в Instance.CancelButtonEnabled значение true
2083     Записывает в Instance.Result значение EAppReturnType::Cancel
2084     Возвращает Instance.Show(ParentWindowHandle, IDD_YESNOCANCEL)
2086   Ветка EAppMsgType::CancelRetryContinue
2088     Записывает в Instance.CancelButtonEnabled значение true
2089     Записывает в Instance.Result значение EAppReturnType::Cancel
2090     Возвращает Instance.Show(ParentWindowHandle, IDD_CANCELRETRYCONTINUE)
2092   Ветка EAppMsgType::YesNoYesAllNoAll
2094     Записывает в Instance.CancelButtonEnabled значение false
2095     Записывает в Instance.Result значение EAppReturnType::No
2096     Возвращает Instance.Show(ParentWindowHandle, IDD_YESNO2ALL)
2098   Ветка EAppMsgType::YesNoYesAllNoAllCancel
2100     Записывает в Instance.CancelButtonEnabled значение true
2101     Записывает в Instance.Result значение EAppReturnType::Cancel
2102     Возвращает Instance.Show(ParentWindowHandle, IDD_YESNO2ALLCANCEL)
2104   Ветка EAppMsgType::YesNoYesAll
2106     Записывает в Instance.CancelButtonEnabled значение false
2107     Записывает в Instance.Result значение EAppReturnType::No
2108     Возвращает Instance.Show(ParentWindowHandle, IDD_YESNOYESTOALL)
2110   Ветка default
2111     Возвращает EAppReturnType::Cancel
```

<a id="sym-1205080"></a>

## FWindowsPlatformMisc::MessageBoxExt

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2117 · function

```
EAppReturnType::Type FWindowsPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 2117–2134

```
2119 Если (UE::Core::Private::CVarDisableWindowsMessageBox.GetValueOnAnyThread() == true)
2121   Вызывает UE_LOGF(LogWindows, Warning, "FWindowsPlatformMisc::MessageBoxExt: A popup creation was auto-cancelled (%ls)", Caption)
2122   Возвращает EAppReturnType::Cancel
2125 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
2127 Объявляет — HWND ParentWindow = (HWND)NULL;
2129 Объявляет — FString PlatformText = FString(Text);
2130 Вызывает PlatformText.ReplaceInline(TEXT("\r"), TEXT(""))
2131 Вызывает PlatformText.ReplaceInline(TEXT("\n"), TEXT("\r\n"))
2133 Возвращает FWindowsDialog::Show(ParentWindow, MsgType, PlatformText, FString(Caption))
```

<a id="sym-1205081"></a>

## HandleGameExplorerIntegration

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2136 · function

```
bool HandleGameExplorerIntegration()
```

AST с фрагментами · строки 2136–2307

```
2139 Если (FPlatformProperties::SupportsWindowedMode() && !IsWindowsServer())
2141   Объявляет — TCHAR AppPath[MAX_PATH];
2142   Вызывает GetModuleFileName(NULL, AppPath, MAX_PATH - 1)
2145   Если (!FWindowsPlatformMisc::CoInitialize())
2147     Возвращает false
2151   Объявляет — IGameExplorer* GameExp;
2152   Объявляет — HRESULT hr = CoCreateInstance(__uuidof(GameExplorer), NULL, CLSCTX_INPROC_SERVER, __uuidof(IGameExplorer), (void**) &GameExp);
2154   Объявляет — BOOL bHasAccess = 1;
2155   Объявляет — BSTR AppPathBSTR = SysAllocString(AppPath);
2159   Если (SUCCEEDED(hr) && GameExp)
2161     Вызывает GameExp->VerifyAccess(AppPathBSTR, &bHasAccess)
2166   Объявляет — static const GUID GEGuid = { 0x7089dd1d, 0xfe97, 0x4cc8, { 0x8a, 0xac, 0x26, 0x3e, 0x44, 0x1f, 0x3c, 0x42 } };
2170   Если (FParse::Param( FCommandLine::Get(), TEXT("installge")))
2172     Если (bHasAccess && GameExp)
2174       Объявляет — BSTR AppDirBSTR = SysAllocString(FPlatformProcess::BaseDir());
2175       Объявляет — GUID Guid = GEGuid;
2176       Записывает в hr значение GameExp->AddGame(AppPathBSTR, AppDirBSTR, FParse::Param( FCommandLine::Get(), TEXT("allusers")) ? GIS_ALL_USERS : GIS_CURRENT_USER, &Guid)
2178       Объявляет — bool bWasSuccessful = false;
2180       Если (SUCCEEDED(hr))
2183         Объявляет — TCHAR UserPath[MAX_PATH];
2184         Вызывает SHGetFolderPath(NULL, CSIDL_LOCAL_APPDATA | CSIDL_FLAG_CREATE, NULL, SHGFP_TYPE_CURRENT, UserPath)
2187         Объявляет — TCHAR GuidDir[MAX_PATH];
2188         Вызывает CA_SUPPRESS(6031)
2189         Вызывает StringFromGUID2(GEGuid, GuidDir, MAX_PATH - 1)
2192         Объявляет — FString BaseTaskDirectory = FString(UserPath) + TEXT("\\Microsoft\\Windows\\GameExplorer\\") + GuidDir;
2195         Объявляет — FString PlayTaskDirectory = BaseTaskDirectory + TEXT("\\PlayTasks");
2196         Объявляет — FString SupportTaskDirectory = BaseTaskDirectory + TEXT("\\SupportTasks");
2199         Вызывает IFileManager::Get().MakeDirectory(*PlayTaskDirectory, true)
2200         Вызывает IFileManager::Get().MakeDirectory(*SupportTaskDirectory, true)
2203         Объявляет — IShellLink* Link;
2204         Записывает в hr значение CoCreateInstance(CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, IID_IShellLink, (void**)&Link)
2207         Объявляет — IPersistFile* LinkFile;
2208         Вызывает Link->QueryInterface(IID_IPersistFile, (void**)&LinkFile)
2210         Вызывает Link->SetPath(AppPath)
2215         Вызывает Link->SetArguments(TEXT(""))
2216         Вызывает Link->SetDescription(TEXT("Play"))
2217         Вызывает IFileManager::Get().MakeDirectory(*(PlayTaskDirectory + TEXT("\\0")), true)
2218         Вызывает LinkFile->Save(*(PlayTaskDirectory + TEXT("\\0\\Play.lnk")), true)
2220         Вызывает Link->SetArguments(TEXT("editor"))
2221         Вызывает Link->SetDescription(TEXT("Editor"))
2222         Вызывает IFileManager::Get().MakeDirectory(*(PlayTaskDirectory + TEXT("\\1")), true)
2223         Вызывает LinkFile->Save(*(PlayTaskDirectory + TEXT("\\1\\Editor.lnk")), true)
2225         Вызывает LinkFile->Release()
2226         Вызывает Link->Release()
2228         Объявляет — IUniformResourceLocator* InternetLink;
2229         Вызывает CA_SUPPRESS(6031)
2230         Вызывает CoCreateInstance (CLSID_InternetShortcut, NULL, CLSCTX_INPROC_SERVER, IID_IUniformResourceLocator, (LPVOID*) &InternetLink)
2233         Вызывает InternetLink->QueryInterface(IID_IPersistFile, (void**)&LinkFile)
2236         Вызывает InternetLink->SetURL(TEXT("http://www.unrealtournament3.com/"), 0)
2237         Вызывает IFileManager::Get().MakeDirectory(*(SupportTaskDirectory + TEXT("\\0")), true)
2238         Вызывает LinkFile->Save(*(SupportTaskDirectory + TEXT("\\0\\UT3.url")), true)
2240         Вызывает LinkFile->Release()
2241         Вызывает InternetLink->Release()
2244       Если ( SUCCEEDED(hr) )
2246         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerInstallationSuccessful", "GameExplorer installation was successful, quitting now.") )
2248       Иначе
2250         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerInstallationFailed", "GameExplorer installation was a failure, quitting now.") )
2253       Вызывает SysFreeString(AppDirBSTR)
2255     Иначе
2257       Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerInstallationFailedDoToAccessPermissions", "GameExplorer installation failed because you don't have access (check parental control levels and that you are running XP). You should not need Admin access"))
2261     Вызывает SysFreeString(AppPathBSTR)
2262     Вызывает SAFE_RELEASE(GameExp)
2263     Вызывает FWindowsPlatformMisc::CoUninitialize()
2265     Возвращает false
2267   Иначе
2267     Если (FParse::Param( FCommandLine::Get(), TEXT("uninstallge")))
2269       Если (GameExp)
2271         Записывает в hr значение GameExp->RemoveGame(GEGuid)
2272         Если ( SUCCEEDED(hr) )
2274           Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerUninstallationSuccessful", "GameExplorer uninstallation was successful, quitting now.") )
2276         Иначе
2278           Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerUninstallationFailed", "GameExplorer uninstallation was a failure, quitting now.") )
2281       Иначе
2283         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("WindowsPlatform", "GameExplorerUninstallationFailedDoToNotRunningVista", "GameExplorer uninstallation failed because you are probably not running Vista."))
2287       Вызывает SysFreeString(AppPathBSTR)
2288       Вызывает SAFE_RELEASE(GameExp)
2289       Вызывает FWindowsPlatformMisc::CoUninitialize()
2291       Возвращает false
2295   Вызывает SysFreeString(AppPathBSTR)
2296   Вызывает SAFE_RELEASE(GameExp)
2297   Вызывает FWindowsPlatformMisc::CoUninitialize()
2300   Если (!bHasAccess)
2302     Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_ParentalControls", "The current level of parental controls do not allow you to run this game." ) )
2303     Возвращает false
2306 Возвращает true
```

<a id="sym-1205082"></a>

## GetFirewallProfile

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2313 · function

```
INetFwProfile * GetFirewallProfile(void)
```

AST · строки 2313–2342

```
2315 Объявляет — HRESULT hr;
2316 Объявляет — INetFwMgr* pFwMgr = NULL;
2317 Объявляет — INetFwPolicy* pFwPolicy = NULL;
2318 Объявляет — INetFwProfile* pFwProfile = NULL;
2321 Записывает в hr значение CoCreateInstance( __uuidof( NetFwMgr ), NULL, CLSCTX_INPROC_SERVER, __uuidof( INetFwMgr ), ( void** )&pFwMgr )
2322 Если ( SUCCEEDED( hr ) )
2324   Записывает в hr значение pFwMgr->get_LocalPolicy( &pFwPolicy )
2325   Если ( SUCCEEDED( hr ) )
2327     Вызывает pFwPolicy->get_CurrentProfile( &pFwProfile )
2332 Если ( pFwPolicy )
2334   Вызывает pFwPolicy->Release()
2336 Если ( pFwMgr )
2338   Вызывает pFwMgr->Release()
2341 Возвращает ( pFwProfile )
```

<a id="sym-1205083"></a>

## HandleFirewallIntegration

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2345 · function

```
bool HandleFirewallIntegration()
```

AST с фрагментами · строки 2345–2421

```
2347 Ветка препроцессора — #if WITH_FIREWALL_SUPPORT
2349   Если ( !(FParse::Param( FCommandLine::Get(), TEXT( "installfw" ) ) || FParse::Param( FCommandLine::Get(), TEXT( "uninstallfw" ) )) )
2349     Операция — 
2352 Возвращает true
2354 Ветка препроцессора — #if WITH_FIREWALL_SUPPORT
2356   Объявляет — TCHAR AppPath[MAX_PATH];
2358   Вызывает GetModuleFileName( NULL, AppPath, MAX_PATH - 1 )
2359   Объявляет — BSTR bstrGameExeFullPath = SysAllocString( AppPath );
2360   Объявляет — BSTR bstrFriendlyAppName = SysAllocString( TEXT( "Unreal Tournament 3" ) );
2362   Если ( bstrGameExeFullPath && bstrFriendlyAppName )
2364     Объявляет — HRESULT hr = S_OK;
2366     Если ( FWindowsPlatformMisc::CoInitialize() )
2368       Объявляет — INetFwProfile* pFwProfile = GetFirewallProfile();
2369       Если ( pFwProfile )
2371         Объявляет — INetFwAuthorizedApplications* pFwApps = NULL;
2373         Записывает в hr значение pFwProfile->get_AuthorizedApplications( &pFwApps )
2374         Если ( SUCCEEDED( hr ) && pFwApps )
2377           Если ( FParse::Param( CmdLine, TEXT( "installfw" ) ) )
2379             Объявляет — INetFwAuthorizedApplication* pFwApp = NULL;
2382             Записывает в hr значение CoCreateInstance( __uuidof( NetFwAuthorizedApplication ), NULL, CLSCTX_INPROC_SERVER, __uuidof( INetFwAuthorizedApplication ), ( void** )&pFwApp )
2383             Если ( SUCCEEDED( hr ) && pFwApp )
2386               Записывает в hr значение pFwApp->put_ProcessImageFileName( bstrGameExeFullPath )
2387               Если ( SUCCEEDED( hr ) )
2390                 Записывает в hr значение pFwApp->put_Name( bstrFriendlyAppName )
2391                 Если ( SUCCEEDED( hr ) )
2394                   Записывает в hr значение pFwApps->Add( pFwApp )
2398               Вызывает pFwApp->Release()
2401           Иначе
2401             Если ( FParse::Param( CmdLine, TEXT( "uninstallfw" ) ) )
2404               Записывает в hr значение pFwApps->Remove( bstrGameExeFullPath )
2407           Вызывает pFwApps->Release()
2410         Вызывает pFwProfile->Release()
2413       Вызывает FWindowsPlatformMisc::CoUninitialize()
2416     Вызывает SysFreeString( bstrFriendlyAppName )
2417     Вызывает SysFreeString( bstrGameExeFullPath )
2419   Возвращает false
```

<a id="sym-1205084"></a>

## HandleFirstInstall

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2423 · function

```
bool HandleFirstInstall()
```

AST · строки 2423–2435

```
2425 Если (FParse::Param( FCommandLine::Get(), TEXT("firstinstall")))
2427   Вызывает GLog->Flush()
2430   Вызывает GConfig->Flush(false)
2432   Возвращает false
2434 Возвращает true
```

<a id="sym-1205085"></a>

## FWindowsPlatformMisc::CommandLineCommands

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2437 · function

```
bool FWindowsPlatformMisc::CommandLineCommands()
```

AST · строки 2437–2440

```
2439 Возвращает HandleFirstInstall() && HandleGameExplorerIntegration() && HandleFirewallIntegration()
```

<a id="sym-1205086"></a>

## FWindowsPlatformMisc::VerifyWindowsVersion

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2442 · function

```
bool FWindowsPlatformMisc::VerifyWindowsVersion(uint32 MajorVersion,uint32 MinorVersion,uint32 BuildNumber)
```

AST · строки 2442–2456

```
2444 Объявляет — OSVERSIONINFOEX Version;
2445 Записывает в Version.dwOSVersionInfoSize значение sizeof(OSVERSIONINFOEX)
2446 Записывает в Version.dwMajorVersion значение MajorVersion
2447 Записывает в Version.dwMinorVersion значение MinorVersion
2448 Записывает в Version.dwBuildNumber значение BuildNumber
2450 Объявляет — ULONGLONG ConditionMask = 0;
2451 Записывает в ConditionMask значение VerSetConditionMask(ConditionMask, VER_MAJORVERSION, VER_GREATER_EQUAL)
2452 Записывает в ConditionMask значение VerSetConditionMask(ConditionMask, VER_MINORVERSION, VER_GREATER_EQUAL)
2453 Записывает в ConditionMask значение VerSetConditionMask(ConditionMask, VER_BUILDNUMBER, VER_GREATER_EQUAL)
2455 Возвращает !!VerifyVersionInfo(&Version, VER_MAJORVERSION | VER_MINORVERSION | VER_BUILDNUMBER, ConditionMask)
```

<a id="sym-1205087"></a>

## FWindowsPlatformMisc::IsWine

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2458 · function

```
bool FWindowsPlatformMisc::IsWine()
```

AST · строки 2458–2481

```
2460 Операция — struct FWineDetected { bool bValue; FWineDetected() { HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll")); if (Handle == NULL) { bValue = false; } else { void* WineGetVersion = (void*)GetProcAddress(Handle, "wine_get_version"); bValue = (WineGetVersion != NULL); } } }
2479 Объявляет — static FWineDetected WineDetected;
2480 Возвращает WineDetected.bValue
```

<a id="sym-1205088"></a>

## FWindowsPlatformMisc::IsWine::FWineDetected::FWineDetected

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2464 · function

```
FWindowsPlatformMisc::IsWine::FWineDetected::FWineDetected()
```

AST · строки 2464–2476

```
2466 Объявляет — HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll"));
2467 Если (Handle == NULL)
2469   Записывает в bValue значение false
2471 Иначе
2473   Объявляет — void* WineGetVersion = (void*)GetProcAddress(Handle, "wine_get_version");
2474   Записывает в bValue значение (WineGetVersion != NULL)
```

<a id="sym-1205089"></a>

## FWindowsPlatformMisc::IsValidAbsolutePathFormat

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2483 · function

```
bool FWindowsPlatformMisc::IsValidAbsolutePathFormat(const FString & Path)
```

AST · строки 2483–2523

```
2485 Объявляет — bool bIsValid = true;
2486 Объявляет — const FString OnlyPath = FPaths::GetPath(Path);
2487 Если ( OnlyPath.IsEmpty() )
2489   Записывает в bIsValid значение false
2493 Если ( bIsValid && !FChar::IsAlpha(OnlyPath[0]) )
2495   Записывает в bIsValid значение false
2499 Если ( bIsValid && !(Path.Find(TEXT(":/"))==1 || Path.Find(TEXT(":\\"))==1) )
2501   Записывает в bIsValid значение false
2505 Если ( bIsValid && (Path.Find(TEXT("//"))!=INDEX_NONE || Path.Find(TEXT("\\/"))!=INDEX_NONE || Path.Find(TEXT("/\\"))!=INDEX_NONE || Path.Find(TEXT("\\\\"))!=INDEX_NONE) )
2507   Записывает в bIsValid значение false
2511 Если (bIsValid && Path.Find(TEXT("\\ \\")) != INDEX_NONE || Path.EndsWith(TEXT("\\ ")))
2513   Записывает в bIsValid значение false
2517 Если ( bIsValid && !(Path.Find(TEXT(":"), ESearchCase::IgnoreCase, ESearchDir::FromStart, 2)==INDEX_NONE) )
2519   Записывает в bIsValid значение false
2522 Возвращает bIsValid
```

<a id="sym-1205090"></a>

## QueryCpuInformation

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2525 · function

```
void QueryCpuInformation(FProcessorGroupDesc & OutGroupDesc,uint32 & OutNumaNodeCount,uint32 & OutCoreCount,uint32 & OutLogicalProcessorCount,bool bForceSingleNumaNode=false)
```

AST · строки 2525–2612

```
2527 Объявляет — GROUP_AFFINITY FilterGroupAffinity = {};
2529 Если (bForceSingleNumaNode)
2531   Объявляет — PROCESSOR_NUMBER ProcessorNumber = {};
2532   Объявляет — USHORT NodeNumber = 0;
2534   Вызывает GetThreadIdealProcessorEx(GetCurrentThread(), &ProcessorNumber)
2535   Вызывает GetNumaProcessorNodeEx(&ProcessorNumber, &NodeNumber)
2536   Вызывает GetNumaNodeProcessorMaskEx(NodeNumber, &FilterGroupAffinity)
2539 Записывает в OutNumaNodeCount значение OutCoreCount = OutLogicalProcessorCount = 0
2540 Объявляет — uint8* BufferPtr = nullptr;
2541 Объявляет — DWORD BufferBytes = 0;
2543 Если (false == GetLogicalProcessorInformationEx(RelationAll, (PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX) BufferPtr, &BufferBytes))
2545   Если (GetLastError() == ERROR_INSUFFICIENT_BUFFER)
2547     Записывает в BufferPtr значение reinterpret_cast<uint8*>(FMemory::Malloc(BufferBytes))
2549     Если (GetLogicalProcessorInformationEx(RelationAll, (PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX) BufferPtr, &BufferBytes))
2551       Объявляет — uint8* InfoPtr = BufferPtr;
2553       Цикл с условием — while (InfoPtr < BufferPtr + BufferBytes)
2555         Объявляет — PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX ProcessorInfo = (PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX) InfoPtr;
2557         Если (nullptr == ProcessorInfo)
2559           Выходит из ближайшего цикла или switch — break;
2562         Если (ProcessorInfo->Relationship == RelationProcessorCore)
2564           Если (bForceSingleNumaNode)
2566             Цикл — for (int GroupIdx = 0; GroupIdx < ProcessorInfo->Processor.GroupCount; ++GroupIdx)
2568               Если (FilterGroupAffinity.Group == ProcessorInfo->Processor.GroupMask[GroupIdx].Group)
2570                 Объявляет — KAFFINITY Intersection = FilterGroupAffinity.Mask & ProcessorInfo->Processor.GroupMask[GroupIdx].Mask;
2572                 Если (Intersection > 0)
2574                   Операция — OutCoreCount++
2576                   Обновляет OutLogicalProcessorCount операцией += с FMath::CountBits64(Intersection)
2581           Иначе
2583             Операция — OutCoreCount++
2585             Цикл — for (int GroupIdx = 0; GroupIdx < ProcessorInfo->Processor.GroupCount; ++GroupIdx)
2587               Обновляет OutLogicalProcessorCount операцией += с FMath::CountBits64(ProcessorInfo->Processor.GroupMask[GroupIdx].Mask)
2591         Если (ProcessorInfo->Relationship == RelationNumaNode)
2593           Операция — OutNumaNodeCount++
2596         Если (ProcessorInfo->Relationship == RelationGroup)
2598           Записывает в OutGroupDesc.NumProcessorGroups значение FMath::Min<uint16>(FProcessorGroupDesc::MaxNumProcessorGroups, ProcessorInfo->Group.ActiveGroupCount)
2599           Цикл — for(int32 GroupIndex = 0; GroupIndex < OutGroupDesc.NumProcessorGroups; GroupIndex++)
2601             Записывает в OutGroupDesc.ThreadAffinities[GroupIndex] значение ProcessorInfo->Group.GroupInfo[GroupIndex].ActiveProcessorMask
2605         Обновляет InfoPtr операцией += с ProcessorInfo->Size
2609     Вызывает FMemory::Free(BufferPtr)
```

<a id="sym-1205091"></a>

## FWindowsPlatformMisc::NumberOfCores

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2614 · function

```
int32 FWindowsPlatformMisc::NumberOfCores()
```

AST · строки 2614–2644

```
2616 Объявляет — static int32 CoreCount = 0;
2617 Если (CoreCount > 0)
2619   Возвращает CoreCount
2622 Объявляет — FProcessorGroupDesc GroupDesc;
2623 Объявляет — uint32 NumaNodeCount = 0;
2624 Объявляет — uint32 NumCores = 0;
2625 Объявляет — uint32 LogicalProcessorCount = 0;
2626 Вызывает QueryCpuInformation(GroupDesc, NumaNodeCount, NumCores, LogicalProcessorCount)
2628 Объявляет — bool bLimitsInitialized;
2629 Объявляет — int32 PhysicalCoreLimit;
2630 Объявляет — int32 LogicalCoreLimit;
2631 Объявляет — bool bSetPhysicalCountToLogicalCount;
2632 Вызывает GetConfiguredCoreLimits(NumCores, LogicalProcessorCount, bLimitsInitialized, PhysicalCoreLimit, LogicalCoreLimit, bSetPhysicalCountToLogicalCount)
2635 Записывает в CoreCount значение bSetPhysicalCountToLogicalCount ? LogicalProcessorCount : NumCores
2638 Если (PhysicalCoreLimit > 0)
2640   Записывает в CoreCount значение FMath::Min(CoreCount, PhysicalCoreLimit)
2643 Возвращает CoreCount
```

<a id="sym-1205092"></a>

## NumberOfProcessorGroupsInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2646 · function

```
FProcessorGroupDesc NumberOfProcessorGroupsInternal()
```

AST · строки 2646–2654

```
2648 Объявляет — FProcessorGroupDesc GroupDesc;
2649 Объявляет — uint32 NumaNodeCount = 0;
2650 Объявляет — uint32 NumCores = 0;
2651 Объявляет — uint32 LogicalProcessorCount = 0;
2652 Вызывает QueryCpuInformation(GroupDesc, NumaNodeCount, NumCores, LogicalProcessorCount)
2653 Возвращает GroupDesc
```

<a id="sym-1205093"></a>

## FWindowsPlatformMisc::GetProcessorGroupDesc

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2656 · function

```
const FProcessorGroupDesc & FWindowsPlatformMisc::GetProcessorGroupDesc()
```

Границы Ctags · строки 2656–2660

```
2658 Объявляет — static FProcessorGroupDesc GroupDesc(NumberOfProcessorGroupsInternal());
2659 Возвращает GroupDesc
```

<a id="sym-1205094"></a>

## FWindowsPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2662 · function

```
int32 FWindowsPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

AST · строки 2662–2692

```
2664 Объявляет — static int32 CoreCount = 0;
2665 Если (CoreCount > 0)
2667   Возвращает CoreCount
2670 Объявляет — FProcessorGroupDesc GroupDesc;
2671 Объявляет — uint32 NumaNodeCount = 0;
2672 Объявляет — uint32 NumCores = 0;
2673 Объявляет — uint32 LogicalProcessorCount = 0;
2674 Вызывает QueryCpuInformation(GroupDesc, NumaNodeCount, NumCores, LogicalProcessorCount)
2676 Объявляет — bool bLimitsInitialized;
2677 Объявляет — int32 PhysicalCoreLimit;
2678 Объявляет — int32 LogicalCoreLimit;
2679 Объявляет — bool bSetPhysicalCountToLogicalCount;
2680 Вызывает GetConfiguredCoreLimits(NumCores, LogicalProcessorCount, bLimitsInitialized, PhysicalCoreLimit, LogicalCoreLimit, bSetPhysicalCountToLogicalCount)
2683 Записывает в CoreCount значение LogicalProcessorCount
2686 Если (LogicalCoreLimit > 0)
2688   Записывает в CoreCount значение FMath::Min(CoreCount, LogicalCoreLimit)
2691 Возвращает CoreCount
```

<a id="sym-1205095"></a>

## FWindowsPlatformMisc::GetPlatformFeaturesModuleName

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2694 · function

```
const TCHAR * FWindowsPlatformMisc::GetPlatformFeaturesModuleName()
```

AST · строки 2694–2717

```
2697 Если (!IsRunningDedicatedServer())
2699   Объявляет — static FString PlatformFeaturesName = "WindowsPlatformFeatures";
2700   Объявляет — static bool bIniChecked = false;
2701   Если (!bIniChecked && !GEngineIni.IsEmpty())
2703     Вызывает GConfig->GetString(TEXT("PlatformFeatures"), TEXT("PlatformFeaturesModule"), PlatformFeaturesName, GEngineIni)
2704     Записывает в bIniChecked значение true
2707   Объявляет — bool bModuleExists = FModuleManager::Get().ModuleExists(*PlatformFeaturesName);
2708   Если (bModuleExists && !PlatformFeaturesName.IsEmpty())
2710     Вызывает UE_LOGF(LogWindows, Log, "%ls enabled", *PlatformFeaturesName)
2711     Возвращает *PlatformFeaturesName
2715 Вызывает UE_LOGF(LogWindows, Log, "WindowsPlatformFeatures disabled or dedicated server build")
2716 Возвращает nullptr
```

<a id="sym-1205096"></a>

## FWindowsPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2719 · function

```
int32 FWindowsPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

AST · строки 2719–2740

```
2721 Объявляет — static int32 MaxServerWorkerThreads = 4;
2723 Объявляет — int32 MaxWorkerThreads = INT32_MAX;
2724 Объявляет — int32 NumberOfCores = FWindowsPlatformMisc::NumberOfCores();
2725 Объявляет — int32 NumberOfCoresIncludingHyperthreads = FWindowsPlatformMisc::NumberOfCoresIncludingHyperthreads();
2726 Объявляет — int32 NumberOfThreads = 0;
2728 Если (NumberOfCoresIncludingHyperthreads > NumberOfCores)
2730   Записывает в NumberOfThreads значение NumberOfCoresIncludingHyperthreads - 2
2732 Иначе
2734   Записывает в NumberOfThreads значение NumberOfCores - 1
2737 Объявляет — int32 MaxWorkerThreadsWanted = IsRunningDedicatedServer() ? MaxServerWorkerThreads : MaxWorkerThreads;
2739 Возвращает FMath::Max(FMath::Min(NumberOfThreads, MaxWorkerThreadsWanted), 2)
```

<a id="sym-1205097"></a>

## FWindowsPlatformMisc::OsExecute

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2742 · function

```
bool FWindowsPlatformMisc::OsExecute(const TCHAR * CommandType,const TCHAR * Command,const TCHAR * CommandLine)
```

AST · строки 2742–2752

```
2744 Объявляет — HINSTANCE hApp = ShellExecute(NULL, CommandType, Command, CommandLine, NULL, SW_SHOWNORMAL);
2750 Объявляет — bool bSucceeded = hApp > (HINSTANCE)32;
2751 Возвращает bSucceeded
```

<a id="sym-1205098"></a>

## GetMainWindowHandleCallback

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2760 · function

```
int32 CALLBACK GetMainWindowHandleCallback(HWND Handle,LPARAM lParam)
```

AST · строки 2760–2777

```
2762 Объявляет — FGetMainWindowHandleData& Data = *(FGetMainWindowHandleData*)lParam;
2764 Объявляет — unsigned long ProcessId = 0;
2766 Вызывает ::GetWindowThreadProcessId(Handle, &ProcessId)
2769 Если ((Data.ProcessId != ProcessId) || (::GetWindow(Handle, GW_OWNER) != (HWND)0) || !::IsWindowVisible(Handle))
2771   Возвращает 1
2774 Записывает в Data.Handle значение Handle
2776 Возвращает 0
```

<a id="sym-1205099"></a>

## FWindowsPlatformMisc::GetTopLevelWindowHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2779 · function

```
HWND FWindowsPlatformMisc::GetTopLevelWindowHandle(uint32 ProcessId)
```

AST · строки 2779–2790

```
2781 Объявляет — FGetMainWindowHandleData Data;
2783 Записывает в Data.Handle значение 0
2784 Записывает в Data.ProcessId значение ProcessId
2787 Вызывает ::EnumWindows(GetMainWindowHandleCallback, (LPARAM)&Data)
2789 Возвращает Data.Handle
```

<a id="sym-1205100"></a>

## FWindowsPlatformMisc::RaiseException

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2792 · function

```
FORCENOINLINE void FWindowsPlatformMisc::RaiseException(uint32 ExceptionCode)
```

AST · строки 2792–2798

```
2795 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
2797 Вызывает ::RaiseException( ExceptionCode, 0, 0, NULL )
```

<a id="sym-1205101"></a>

## FWindowsPlatformMisc::SetStoredValue

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2800 · function

```
bool FWindowsPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

AST · строки 2800–2826

```
2802 Вызывает check(!InStoreId.IsEmpty())
2803 Вызывает check(!InSectionName.IsEmpty())
2804 Вызывает check(!InKeyName.IsEmpty())
2806 Объявляет — FString FullRegistryKey = FString("Software") / InStoreId / InSectionName;
2807 Записывает в FullRegistryKey значение FullRegistryKey.Replace(TEXT("/"), TEXT("\\"))
2809 Объявляет — HKEY hKey;
2810 Объявляет — HRESULT Result = ::RegCreateKeyEx(HKEY_CURRENT_USER, *FullRegistryKey, 0, nullptr, REG_OPTION_NON_VOLATILE, KEY_WRITE, nullptr, &hKey, nullptr);
2811 Если (Result == ERROR_SUCCESS)
2813   Записывает в Result значение ::RegSetValueEx(hKey, *InKeyName, 0, REG_SZ, (const BYTE*)*InValue, (InValue.Len() + 1) * sizeof(TCHAR))
2814   Вызывает ::RegCloseKey(hKey)
2817 Если (Result != ERROR_SUCCESS)
2819   Объявляет — TCHAR ErrorBuffer[1024];
2820   Вызывает ::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Result, 0, ErrorBuffer, 1024, nullptr)
2821   Вызывает GWarn->Logf(TEXT("FWindowsPlatformMisc::SetStoredValue: ERROR: Could not store value for '%s'. Error Code %u: %s"), *InKeyName, Result, ErrorBuffer)
2822   Возвращает false
2825 Возвращает true
```

<a id="sym-1205102"></a>

## FWindowsPlatformMisc::GetStoredValue

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2828 · function

```
bool FWindowsPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

AST · строки 2828–2838

```
2830 Вызывает check(!InStoreId.IsEmpty())
2831 Вызывает check(!InSectionName.IsEmpty())
2832 Вызывает check(!InKeyName.IsEmpty())
2834 Объявляет — FString FullRegistryKey = FString("Software") / InStoreId / InSectionName;
2835 Записывает в FullRegistryKey значение FullRegistryKey.Replace(TEXT("/"), TEXT("\\"))
2837 Возвращает QueryRegKey(HKEY_CURRENT_USER, *FullRegistryKey, *InKeyName, OutValue)
```

<a id="sym-1205103"></a>

## FWindowsPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2840 · function

```
bool FWindowsPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

AST · строки 2840–2879

```
2844 Вызывает check(!InStoreId.IsEmpty())
2845 Вызывает check(!InSectionName.IsEmpty())
2846 Вызывает check(!InKeyName.IsEmpty())
2848 Объявляет — FString FullRegistryKey = FString("Software") / InStoreId / InSectionName;
2849 Записывает в FullRegistryKey значение FullRegistryKey.Replace(TEXT("/"), TEXT("\\"))
2851 Объявляет — HKEY hKey;
2852 Объявляет — HRESULT Result = ::RegOpenKeyEx(HKEY_CURRENT_USER, *FullRegistryKey, 0, KEY_WRITE | KEY_READ, &hKey);
2853 Если (Result == ERROR_SUCCESS)
2855   Записывает в Result значение ::RegDeleteValue(hKey, *InKeyName)
2858   Объявляет — TCHAR CheckKeyName[256];
2859   Объявляет — ::DWORD CheckKeyNameLength = sizeof(CheckKeyName) / sizeof(CheckKeyName[0]);
2860   Объявляет — HRESULT EnumResult = RegEnumKeyEx(hKey, 0, CheckKeyName, &CheckKeyNameLength, NULL, NULL, NULL, NULL);
2861   Объявляет — bool bZeroSubKeys = EnumResult != ERROR_SUCCESS;
2864   Объявляет — wchar_t CheckValueName[256];
2865   Объявляет — ::DWORD CheckValueNameLength = sizeof(CheckValueName) / sizeof(CheckValueName[0]);
2866   Записывает в EnumResult значение RegEnumValue(hKey, 0, CheckValueName, &CheckValueNameLength, NULL, NULL, NULL, NULL)
2867   Объявляет — bool bZeroValues = EnumResult != ERROR_SUCCESS;
2869   Вызывает ::RegCloseKey(hKey)
2871   Если (bZeroSubKeys && bZeroValues)
2874     Вызывает ::RegDeleteKey(HKEY_CURRENT_USER, *FullRegistryKey)
2878 Возвращает Result == ERROR_SUCCESS
```

<a id="sym-1205104"></a>

## FWindowsPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2881 · function

```
bool FWindowsPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

AST · строки 2881–2890

```
2883 Вызывает check(!InStoreId.IsEmpty())
2884 Вызывает check(!InSectionName.IsEmpty())
2886 Объявляет — FString FullRegistryKey = FString("Software") / InStoreId / InSectionName;
2887 Записывает в FullRegistryKey значение FullRegistryKey.Replace(TEXT("/"), TEXT("\\"))
2889 Возвращает ::RegDeleteTree(HKEY_CURRENT_USER, *FullRegistryKey) == ERROR_SUCCESS
```

<a id="sym-1205105"></a>

## FWindowsPlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2892 · function

```
FString FWindowsPlatformMisc::GetDefaultLanguage()
```

AST · строки 2892–2913

```
2895 Если (FPlatformMisc::VerifyWindowsVersion(6, 2))
2897   Объявляет — ULONG NumLanguages = 0;
2898   Объявляет — ULONG LangBufferSize = 0;
2899   Если (::GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &NumLanguages, nullptr, &LangBufferSize))
2901     Объявляет — TArray<WCHAR> LangBuffer;
2902     Вызывает LangBuffer.SetNumZeroed(LangBufferSize)
2904     Если (::GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &NumLanguages, LangBuffer.GetData(), &LangBufferSize))
2907       Возвращает FString(LangBuffer.GetData())
2912 Возвращает GetDefaultLocale()
```

<a id="sym-1205106"></a>

## FWindowsPlatformMisc::GetDefaultLocale

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2915 · function

```
FString FWindowsPlatformMisc::GetDefaultLocale()
```

AST · строки 2915–2924

```
2917 Объявляет — WCHAR LocaleName[LOCALE_NAME_MAX_LENGTH];
2918 Если (::GetUserDefaultLocaleName(LocaleName, LOCALE_NAME_MAX_LENGTH))
2920   Возвращает FString(LocaleName)
2923 Возвращает FGenericPlatformMisc::GetDefaultLocale()
```

<a id="sym-1205107"></a>

## FWindowsPlatformMisc::GetLastError

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2926 · function

```
uint32 FWindowsPlatformMisc::GetLastError()
```

AST · строки 2926–2929

```
2928 Возвращает (uint32)::GetLastError()
```

<a id="sym-1205108"></a>

## FWindowsPlatformMisc::SetLastError

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2931 · function

```
void FWindowsPlatformMisc::SetLastError(uint32 ErrorCode)
```

AST · строки 2931–2934

```
2933 Вызывает ::SetLastError((DWORD)ErrorCode)
```

<a id="sym-1205109"></a>

## FWindowsPlatformMisc::CoInitialize

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2936 · function

```
bool FWindowsPlatformMisc::CoInitialize(ECOMModel Model)
```

AST · строки 2936–2940

```
2938 Объявляет — HRESULT hr = ::CoInitializeEx(NULL, (Model == ECOMModel::Singlethreaded) ? COINIT_APARTMENTTHREADED : COINIT_MULTITHREADED);
2939 Возвращает hr == S_OK || hr == S_FALSE
```

<a id="sym-1205110"></a>

## FWindowsPlatformMisc::CoUninitialize

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2942 · function

```
void FWindowsPlatformMisc::CoUninitialize()
```

AST · строки 2942–2945

```
2944 Вызывает ::CoUninitialize()
```

<a id="sym-1205111"></a>

## FWindowsPlatformMisc::PromptForRemoteDebugging

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 2950 · function

```
void FWindowsPlatformMisc::PromptForRemoteDebugging(bool bIsEnsure)
```

AST · строки 2950–2991

```
2952 Если (bShouldPromptForRemoteDebugging)
2954   Если (bIsEnsure && !bPromptForRemoteDebugOnEnsure)
2957     Завершает вызов без значения
2960   Если (FApp::IsUnattended())
2963     Завершает вызов без значения
2966   Если (GIsCriticalError && !GIsGuarded)
2970     Завершает вызов без значения
2974   Вызывает FPlatformStackWalk::UploadLocalSymbols()
2976   Вызывает FCString::Sprintf(GErrorRemoteDebugPromptMessage, TEXT("Have a programmer remote debug this crash?\n" "Hit NO to exit and submit error report as normal.\n" "Otherwise, contact a programmer for remote debugging,\n" "giving them the changelist number below.\n" "Once they have confirmed they are connected to the machine,\n" "hit YES to allow them to debug the crash.\n" "[Changelist = %d]"), FEngineVersion::Current().GetChangelist())
2985   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
2986   Если (MessageBox(0, GErrorRemoteDebugPromptMessage, TEXT("CRASHED"), MB_YESNO|MB_SYSTEMMODAL) == IDYES)
2988     Вызывает ::DebugBreak()
```

<a id="sym-1205112"></a>

## FCPUIDQueriedData::FCPUIDQueriedData

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3000 · function

```
FCPUIDQueriedData::FCPUIDQueriedData()
```

AST · строки 3000–3016

```
3001 Инициализирует — : bHasCPUIDInstruction(CheckForCPUIDInstruction()), Vendor(), CPUInfo(0), CacheLineSize(PLATFORM_CACHE_LINE_SIZE)
3003 Записывает в bHasTimedPauseInstruction значение false
3004 Если (bHasCPUIDInstruction)
3006   Вызывает GetCPUVendor(Vendor)
3007   Вызывает GetCPUBrand(Brand)
3008   Объявляет — int Info[4];
3009   Вызывает QueryCPUInfo(Info)
3010   Записывает в CPUInfo значение Info[0]
3011   Записывает в CPUInfo2 значение Info[2]
3012   Записывает в CacheLineSize значение QueryCacheLineSize()
3013   Записывает в bHasTimedPauseInstruction значение CheckForTimedPauseInstruction()
3014   Вызывает UE_CLOGF(bHasTimedPauseInstruction, LogWindows, Log, "Enabling Tpause support")
```

<a id="sym-1205113"></a>

## FCPUIDQueriedData::HasCPUIDInstruction

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3023 · function

```
bool FCPUIDQueriedData::HasCPUIDInstruction()
```

AST · строки 3023–3026

```
3025 Возвращает CPUIDStaticCache.bHasCPUIDInstruction
```

<a id="sym-1205114"></a>

## FCPUIDQueriedData::HasTimedPauseInstruction

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3033 · function

```
bool FCPUIDQueriedData::HasTimedPauseInstruction()
```

AST · строки 3033–3036

```
3035 Возвращает CPUIDStaticCache.bHasTimedPauseInstruction
```

<a id="sym-1205115"></a>

## FCPUIDQueriedData::__anon144fc7810502

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3044 · function

```
FCPUIDQueriedData::__anon144fc7810502
```

Тело лямбды · строки 3044–3046

```
3045 Возвращает CPUIDStaticCache.Vendor
```

<a id="sym-1205116"></a>

## FCPUIDQueriedData::__anon144fc7810602

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3054 · function

```
FCPUIDQueriedData::__anon144fc7810602
```

Тело лямбды · строки 3054–3056

```
3055 Возвращает CPUIDStaticCache.Brand
```

<a id="sym-1205117"></a>

## FCPUIDQueriedData::GetVendor

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3043 · function

```
const ANSICHAR (&)[12+1]{}const ANSICHAR (& GetBrand ())[0x40]{}uint32 GetCPUInfo () FCPUIDQueriedData::GetVendor()
```

Границы Ctags · строки 3043–3066

```
3065 Возвращает CPUIDStaticCache.CPUInfo
```

<a id="sym-1205118"></a>

## FCPUIDQueriedData::GetCPUInfo2

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3073 · function

```
uint32 FCPUIDQueriedData::GetCPUInfo2()
```

AST · строки 3073–3076

```
3075 Возвращает CPUIDStaticCache.CPUInfo2
```

<a id="sym-1205119"></a>

## FCPUIDQueriedData::CheckForCPUIDInstruction

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3086 · function

```
bool FCPUIDQueriedData::CheckForCPUIDInstruction()
```

AST · строки 3086–3107

```
3089 Ветка препроцессора — #if PLATFORM_HAS_CPUID
3090   Возвращает true
3091   Ветка препроцессора — #else
3092     Ветка препроцессора — #if PLATFORM_SEH_EXCEPTIONS_DISABLED
3093       Возвращает false
3094       Ветка препроцессора — #else
3095         Операция — __try { int Args[4]; __cpuid(Args, 0); } __except (EXCEPTION_EXECUTE_HANDLER) { return false; }
3104         Возвращает true
```

<a id="sym-1205120"></a>

## FCPUIDQueriedData::FilterInvalidOpcode

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3109 · function

```
int FCPUIDQueriedData::FilterInvalidOpcode(DWORD ExceptionCode,struct _EXCEPTION_POINTERS * ExceptionInformation)
```

AST · строки 3109–3119

```
3111 Если (ExceptionCode == STATUS_ILLEGAL_INSTRUCTION || ExceptionCode == STATUS_PRIVILEGED_INSTRUCTION)
3113   Возвращает EXCEPTION_EXECUTE_HANDLER
3115 Иначе
3117   Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1205121"></a>

## FCPUIDQueriedData::CheckForTimedPauseInstruction

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3126 · function

```
bool FCPUIDQueriedData::CheckForTimedPauseInstruction()
```

AST · строки 3126–3159

```
3128 Ветка препроцессора — #if PLATFORM_SEH_EXCEPTIONS_DISABLED
3129   Возвращает false
3130   Ветка препроцессора — #else
3131     Объявляет — bool bSupportsTpause = false;
3132     Объявляет — int CPUInfo[4];
3133     Вызывает UE_CPUID(CPUInfo, 0)
3135     Если (CPUInfo[0] >= 7)
3137       Объявляет — int CPUExtendedInfo[4];
3138       Вызывает __cpuidex(CPUExtendedInfo, 7, 0)
3140       Если ((CPUExtendedInfo[2] & (1 << 5)) != 0)
3143         Операция — __try { unsigned long long tsc = __rdtsc(); _tpause(0, tsc + 1024); // TPAUSE is supported bSupportsTpause = true; } __except (FilterInvalidOpcode(GetExceptionCode(), GetExceptionInformation())) { bSupportsTpause = false; }
3157     Возвращает bSupportsTpause
```

<a id="sym-1205122"></a>

## FCPUIDQueriedData::GetCPUVendor

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3166 · function

```
void FCPUIDQueriedData::GetCPUVendor(ANSICHAR (& OutBuffer)[12+1])
```

AST · строки 3166–3188

```
3168 Объявляет — union { char Buffer[12 + 1]; struct { int dw0; int dw1; int dw2; } Dw; } VendorResult;
3179 Объявляет — int Args[4];
3180 Вызывает UE_CPUID(Args, 0)
3182 Записывает в VendorResult.Dw.dw0 значение Args[1]
3183 Записывает в VendorResult.Dw.dw1 значение Args[3]
3184 Записывает в VendorResult.Dw.dw2 значение Args[2]
3185 Записывает в VendorResult.Buffer[12] значение 0
3187 Вызывает FMemory::Memcpy(OutBuffer, VendorResult.Buffer)
```

<a id="sym-1205123"></a>

## FCPUIDQueriedData::GetCPUBrand

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3195 · function

```
void FCPUIDQueriedData::GetCPUBrand(ANSICHAR (& OutBrandString)[0x40])
```

AST · строки 3195–3217

```
3198 Объявляет — ANSICHAR BrandString[0x40] = {0};
3199 Объявляет — int32 CPUInfo[4] = {-1};
3200 Объявляет — const SIZE_T CPUInfoSize = sizeof( CPUInfo );
3202 Вызывает UE_CPUID(CPUInfo, 0x80000000)
3203 Объявляет — const uint32 MaxExtIDs = CPUInfo[0];
3205 Если ( MaxExtIDs >= 0x80000004 )
3207   Объявляет — const uint32 FirstBrandString = 0x80000002;
3208   Объявляет — const uint32 NumBrandStrings = 3;
3209   Цикл — for( uint32 Index = 0; Index < NumBrandStrings; Index++ )
3211     Вызывает UE_CPUID(CPUInfo, FirstBrandString + Index)
3212     Вызывает FPlatformMemory::Memcpy( BrandString + CPUInfoSize * Index, CPUInfo, CPUInfoSize )
3216 Вызывает FMemory::Memcpy(OutBrandString, BrandString)
```

<a id="sym-1205124"></a>

## FCPUIDQueriedData::QueryCPUInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3224 · function

```
void FCPUIDQueriedData::QueryCPUInfo(int Args[4])
```

Передаёт управление UE_CPUID с аргументами Args, 1. Сам вызов записан как отдельная инструкция.

AST · строки 3224–3227

```
3226 Вызывает UE_CPUID(Args, 1)
```

<a id="sym-1205125"></a>

## FCPUIDQueriedData::QueryCacheLineSize

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3234 · function

```
int32 FCPUIDQueriedData::QueryCacheLineSize()
```

AST · строки 3234–3245

```
3236 Объявляет — int32 Result = 1;
3238 Объявляет — int Args[4];
3239 Вызывает UE_CPUID(Args, 0x80000006)
3241 Записывает в Result значение Args[2] & 0xFF
3242 Вызывает check(Result && !(Result & (Result - 1)))
3244 Возвращает Result
```

<a id="sym-1205126"></a>

## FWindowsPlatformMisc::HasCPUIDInstruction

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3281 · function

```
bool FWindowsPlatformMisc::HasCPUIDInstruction()
```

Возвращает результат FCPUIDQueriedData::HasCPUIDInstruction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3281–3284

```
3283 Возвращает FCPUIDQueriedData::HasCPUIDInstruction()
```

<a id="sym-1205127"></a>

## FWindowsPlatformMisc::GetCPUVendor

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3286 · function

```
FString FWindowsPlatformMisc::GetCPUVendor()
```

Возвращает результат FCPUIDQueriedData::GetVendor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3286–3289

```
3288 Возвращает FCPUIDQueriedData::GetVendor()
```

<a id="sym-1205128"></a>

## FWindowsPlatformMisc::GetCPUBrand

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3291 · function

```
FString FWindowsPlatformMisc::GetCPUBrand()
```

Возвращает результат FCPUIDQueriedData::GetBrand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3291–3294

```
3293 Возвращает FCPUIDQueriedData::GetBrand()
```

<a id="sym-1205129"></a>

## FWindowsPlatformMisc::GetCPUModelID

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3296 · function

```
uint32 FWindowsPlatformMisc::GetCPUModelID()
```

AST · строки 3296–3317

```
3298 Объявляет — uint32 CpuID = FCPUIDQueriedData::GetCPUInfo();
3299 Объявляет — uint32 SteppingID = CpuID & 0x0F;
3300 Объявляет — uint32 ModelID = (CpuID >> 4) & 0x0F;
3301 Объявляет — uint32 FamilyID = (CpuID >> 8) & 0x0F;
3303 Если (FamilyID == 0x06 || FamilyID == 0x0F)
3305   Объявляет — uint32 ExtendedModelID = (CpuID >> 16) & 0x0F;
3306   Записывает в ModelID значение (ExtendedModelID << 4) + ModelID
3309 Если (FamilyID == 0x0F)
3311   Объявляет — uint32 ExtendedFamilyID = (CpuID >> 20) & 0xFF;
3312   Записывает в FamilyID значение FamilyID + ExtendedFamilyID
3316 Возвращает (FamilyID << 12) | (ModelID << 4) | SteppingID
```

<a id="sym-1205130"></a>

## FWindowsPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3319 · function

```
uint32 FWindowsPlatformMisc::GetCPUMicrocodeRevision()
```

AST · строки 3319–3354

```
3324 Объявляет — HKEY Key = 0;
3325 Если (RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), 0, KEY_READ, &Key) != ERROR_SUCCESS)
3327   Возвращает 0
3330 Объявляет — uint32 MicrocodeVersion = 0;
3332 Объявляет — uint32 MicrocodeVersionBuf[2];
3333 Объявляет — ::DWORD Size = 0, ValueType = 0;
3334 Если (RegQueryValueEx(Key, TEXT("Update Revision"), NULL, &ValueType, NULL, &Size) == ERROR_SUCCESS && ValueType == REG_BINARY && Size <= sizeof(MicrocodeVersionBuf))
3336   Если (RegQueryValueEx(Key, TEXT("Update Revision"), NULL, NULL, (LPBYTE)MicrocodeVersionBuf, &Size) == ERROR_SUCCESS)
3338     Если (Size == 8)
3342       Записывает в MicrocodeVersion значение MicrocodeVersionBuf[1]
3344     Иначе
3344       Если (Size == 4)
3347         Записывает в MicrocodeVersion значение MicrocodeVersionBuf[0]
3352 Вызывает RegCloseKey(Key)
3353 Возвращает MicrocodeVersion
```

<a id="sym-1205131"></a>

## FWindowsPlatformMisc::HasTPM2Support

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3358 · function

```
bool FWindowsPlatformMisc::HasTPM2Support()
```

AST с фрагментами · строки 3358–3409

```
3360 Объявляет — auto HasTPM2SupportInternal = []() -> bool { #if (NTDDI_VERSION >= NTDDI_WIN8) #pragma comment(lib, "tbs.lib") TPM_DEVICE_INFO TpmInfo; FMemory::Memzero(TpmInfo); if (Tbsi_GetDeviceInfo(sizeof(TpmInfo), &TpmInfo) == TBS_SUCCESS) { return TpmInfo.tpmVersion == TPM_VERSION_20; } #else // Until _WIN32_WINNT is set to _WIN32_WINNT_WIN8 we will need to check TPM status dynamically if (void* hTbs = FPlatformProcess::GetDllHandle(TEXT("tbs.dll"))) { struct TPM_DEVICE_INFO { UINT32 structVersion; UINT32 tpmVersion; // 1.2 = 1, 2.0 = 2 UINT32 tpmInterfaceType; UINT32 tpmImpRevision; }; // https://learn.microsoft.com/en-us/windows/win32/api/tbs/nf-tbs-tbsi_getdeviceinfo typedef TBS_RESULT (WINAPI *pfnTbsiGetDeviceInfo)(UINT32 Size, PVOID Info); if (const pfnTbsiGetDeviceInfo Tbsi_GetDeviceInfo = reinterpret_cast<pfnTbsiGetDeviceInfo>(FPlatformProcess::GetDllExport(hTbs, TEXT("Tbsi_GetDeviceInfo")))) { TPM_DEVICE_INFO TpmInfo; FMemory::Memzero(TpmInfo); if (Tbsi_GetDeviceInfo(sizeof(TpmInfo), &TpmInfo) == TBS_SUCCESS) { FPlatformProcess::FreeDllHandle(hTbs); return TpmInfo.tpmVersion == 2; } UE_LOGF(LogWindows, Warning, "Failed to retrieve TPM device information"); } else { UE_LOGF(LogWindows, Warning, "Failed to load proc address for Tbsi_GetDeviceInfo"); } FPlatformProcess::FreeDllHandle(hTbs); } else { UE_LOGF(LogWindows, Warning, "Failed to load tbs.dll"); } #endif return false; };
3407 Объявляет — static bool bSupportsTpm2 = HasTPM2SupportInternal();
3408 Возвращает bSupportsTpm2
```

<a id="sym-1205132"></a>

## FWindowsPlatformMisc::HasTPM2Support::__anon144fc7810902

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3361 · function

```
bool FWindowsPlatformMisc::HasTPM2Support::__anon144fc7810902()
```

Лямбда AST с фрагментами · строки 3361–3406

```
3360 Захват лямбды — []
3362 Ветка препроцессора — #if (NTDDI_VERSION >= NTDDI_WIN8)
3363   Операция — #pragma comment(lib, "tbs.lib")
3364   Объявляет — TPM_DEVICE_INFO TpmInfo;
3365   Вызывает FMemory::Memzero(TpmInfo)
3366   Если (Tbsi_GetDeviceInfo(sizeof(TpmInfo), &TpmInfo) == TBS_SUCCESS)
3368     Возвращает TpmInfo.tpmVersion == TPM_VERSION_20
3370   Ветка препроцессора — #else
3372     Если (void* hTbs = FPlatformProcess::GetDllHandle(TEXT("tbs.dll")))
3374       Операция — struct TPM_DEVICE_INFO { UINT32 structVersion; UINT32 tpmVersion; // 1.2 = 1, 2.0 = 2 UINT32 tpmInterfaceType; UINT32 tpmImpRevision; }
3382       Операция — typedef TBS_RESULT (WINAPI *pfnTbsiGetDeviceInfo)(UINT32 Size, PVOID Info);
3383       Если (const pfnTbsiGetDeviceInfo Tbsi_GetDeviceInfo = reinterpret_cast<pfnTbsiGetDeviceInfo>(FPlatformProcess::GetDllExport(hTbs, TEXT("Tbsi_GetDeviceInfo"))))
3385         Объявляет — TPM_DEVICE_INFO TpmInfo;
3386         Вызывает FMemory::Memzero(TpmInfo)
3387         Если (Tbsi_GetDeviceInfo(sizeof(TpmInfo), &TpmInfo) == TBS_SUCCESS)
3389           Вызывает FPlatformProcess::FreeDllHandle(hTbs)
3390           Возвращает TpmInfo.tpmVersion == 2
3392         Вызывает UE_LOGF(LogWindows, Warning, "Failed to retrieve TPM device information")
3394       Иначе
3396         Вызывает UE_LOGF(LogWindows, Warning, "Failed to load proc address for Tbsi_GetDeviceInfo")
3398       Вызывает FPlatformProcess::FreeDllHandle(hTbs)
3400     Иначе
3402       Вызывает UE_LOGF(LogWindows, Warning, "Failed to load tbs.dll")
3405 Возвращает false
```

<a id="sym-1205133"></a>

## FWindowsPlatformMisc::HasSecureBootSupport

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3413 · function

```
bool FWindowsPlatformMisc::HasSecureBootSupport()
```

AST · строки 3413–3453

```
3415 Объявляет — auto HasSecureBootSupportInternal = []() -> bool { if (void* hNtDll = FPlatformProcess::GetDllHandle(TEXT("ntdll.dll"))) { // Using an undocumented SYSTEM_INFORMATION_CLASS type SYSTEM_SECUREBOOT_INFORMATION static SYSTEM_INFORMATION_CLASS SecureBootInformationClassId = static_cast<SYSTEM_INFORMATION_CLASS>(0x91); struct SYSTEM_SECUREBOOT_INFORMATION { bool bSecureBootEnabled; bool bSecureBootCapable; }; // https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation typedef NTSTATUS (*pfnNtQuerySystemInformation)(SYSTEM_INFORMATION_CLASS SystemInformationClass, PVOID SystemInformation, ULONG SystemInformationLength, PULONG ReturnLength); if (const pfnNtQuerySystemInformation fnNtQuerySystemInformation = reinterpret_cast<pfnNtQuerySystemInformation>(FPlatformProcess::GetDllExport(hNtDll, TEXT("NtQuerySystemInformation")))) { SYSTEM_SECUREBOOT_INFORMATION SecureBootInfo; FMemory::Memzero(SecureBootInfo); if (fnNtQuerySystemInformation(SecureBootInformationClassId, &SecureBootInfo, sizeof(SecureBootInfo), nullptr) == STATUS_SUCCESS) { FPlatformProcess::FreeDllHandle(hNtDll); return SecureBootInfo.bSecureBootCapable; } UE_LOGF(LogWindows, Warning, "Failed to retrieve secure boot information"); } else { UE_LOGF(LogWindows, Warning, "Failed to load proc address for NtQuerySystemInformation"); } FPlatformProcess::FreeDllHandle(hNtDll); } else { UE_LOGF(LogWindows, Warning, "Failed to load ntdll.dll"); } return false; };
3451 Объявляет — static bool bHasSecureBootSupport = HasSecureBootSupportInternal();
3452 Возвращает bHasSecureBootSupport
```

<a id="sym-1205134"></a>

## FWindowsPlatformMisc::HasSecureBootSupport::__anon144fc7810a02

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3416 · function

```
bool FWindowsPlatformMisc::HasSecureBootSupport::__anon144fc7810a02()
```

Лямбда AST · строки 3416–3450

```
3415 Захват лямбды — []
3417 Если (void* hNtDll = FPlatformProcess::GetDllHandle(TEXT("ntdll.dll")))
3420   Объявляет — static SYSTEM_INFORMATION_CLASS SecureBootInformationClassId = static_cast<SYSTEM_INFORMATION_CLASS>(0x91);
3421   Операция — struct SYSTEM_SECUREBOOT_INFORMATION { bool bSecureBootEnabled; bool bSecureBootCapable; }
3427   Операция — typedef NTSTATUS (*pfnNtQuerySystemInformation)(SYSTEM_INFORMATION_CLASS SystemInformationClass, PVOID SystemInformation, ULONG SystemInformationLength, PULONG ReturnLength);
3428   Если (const pfnNtQuerySystemInformation fnNtQuerySystemInformation = reinterpret_cast<pfnNtQuerySystemInformation>(FPlatformProcess::GetDllExport(hNtDll, TEXT("NtQuerySystemInformation"))))
3430     Объявляет — SYSTEM_SECUREBOOT_INFORMATION SecureBootInfo;
3431     Вызывает FMemory::Memzero(SecureBootInfo)
3432     Если (fnNtQuerySystemInformation(SecureBootInformationClassId, &SecureBootInfo, sizeof(SecureBootInfo), nullptr) == STATUS_SUCCESS)
3434       Вызывает FPlatformProcess::FreeDllHandle(hNtDll)
3435       Возвращает SecureBootInfo.bSecureBootCapable
3437     Вызывает UE_LOGF(LogWindows, Warning, "Failed to retrieve secure boot information")
3439   Иначе
3441     Вызывает UE_LOGF(LogWindows, Warning, "Failed to load proc address for NtQuerySystemInformation")
3443   Вызывает FPlatformProcess::FreeDllHandle(hNtDll)
3445 Иначе
3447   Вызывает UE_LOGF(LogWindows, Warning, "Failed to load ntdll.dll")
3449 Возвращает false
```

<a id="sym-1205135"></a>

## FWindowsPlatformMisc::SupportsWindows11

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3456 · function

```
bool FWindowsPlatformMisc::SupportsWindows11()
```

AST · строки 3456–3476

```
3458 Объявляет — static struct FWindows11SupportCheck { bool bSupported; FWindows11SupportCheck() { // https://www.microsoft.com/en-us/windows/windows-11-specifications?r=1 // Note that this check is mostly complete, but does not check for: // - Whether the CPU is on Microsoft's approved processor list https://aka.ms/CPUlist // - DX12 Support bSupported = HasTPM2Support(); bSupported &= HasSecureBootSupport(); bSupported &= NumberOfCores() >= 2; bSupported &= FPlatformMemory::GetPhysicalGBRam() >= 4; } } Win11Check;
3475 Возвращает Win11Check.bSupported
```

<a id="sym-1205136"></a>

## FWindowsPlatformMisc::SupportsWindows11::FWindows11SupportCheck::FWindows11SupportCheck

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3462 · function

```
FWindowsPlatformMisc::SupportsWindows11::FWindows11SupportCheck::FWindows11SupportCheck()
```

AST · строки 3462–3472

```
3468 Записывает в bSupported значение HasTPM2Support()
3469 Обновляет bSupported операцией &= с HasSecureBootSupport()
3470 Обновляет bSupported операцией &= с NumberOfCores() >= 2
3471 Обновляет bSupported операцией &= с FPlatformMemory::GetPhysicalGBRam() >= 4
```

<a id="sym-1205137"></a>

## FWindowsPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3479 · function

```
FString FWindowsPlatformMisc::GetPrimaryGPUBrand()
```

AST · строки 3479–3506

```
3481 Объявляет — static FString PrimaryGPUBrand;
3482 Если ( PrimaryGPUBrand.IsEmpty() )
3485   Записывает в PrimaryGPUBrand значение FGenericPlatformMisc::GetPrimaryGPUBrand()
3487   Объявляет — DISPLAY_DEVICE DisplayDevice;
3488   Записывает в DisplayDevice.cb значение sizeof( DisplayDevice )
3489   Объявляет — DWORD DeviceIndex = 0;
3491   Цикл с условием — while( EnumDisplayDevices( 0, DeviceIndex, &DisplayDevice, 0 ) )
3493     Если ( (DisplayDevice.StateFlags & (DISPLAY_DEVICE_ATTACHED_TO_DESKTOP | DISPLAY_DEVICE_PRIMARY_DEVICE)) > 0 )
3495       Записывает в PrimaryGPUBrand значение DisplayDevice.DeviceString
3496       Выходит из ближайшего цикла или switch — break;
3499     Вызывает FMemory::Memzero( DisplayDevice )
3500     Записывает в DisplayDevice.cb значение sizeof( DisplayDevice )
3501     Операция — DeviceIndex++
3505 Возвращает PrimaryGPUBrand
```

<a id="sym-1205138"></a>

## GetVideoDriverDetailsFromSetup

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3523 · function

```
void GetVideoDriverDetailsFromSetup(const FString & DeviceName,bool bVerbose,FGPUDriverInfo & Out)
```

AST · строки 3523–3676

```
3526 Объявляет — HDEVINFO hDevInfo = SetupDiGetClassDevs(&GUID_DEVCLASS_DISPLAY, NULL, NULL, DIGCF_PRESENT);
3528 Объявляет — FString RegistryKey;
3530 Если (hDevInfo != INVALID_HANDLE_VALUE)
3532   Объявляет — DWORD DataType = 0;
3534   Объявляет — const uint32 BufferSize = 512;
3535   Объявляет — TCHAR Buffer[BufferSize + 1] = { 0 };
3537   Объявляет — SP_DEVINFO_DATA DeviceInfoData;
3538   Записывает в DeviceInfoData.cbSize значение sizeof(SP_DEVINFO_DATA)
3540   Объявляет — bool bFound = false;
3541   Цикл — for (int32 Idx = 0; SetupDiEnumDeviceInfo(hDevInfo, Idx, &DeviceInfoData); Idx++)
3544     Если (SetupDiGetDeviceProperty(hDevInfo, &DeviceInfoData, &DEVPKEY_Device_DriverDesc, &DataType, (PBYTE)Buffer, sizeof(Buffer), nullptr, 0))
3547       Если (DeviceName.Compare(Buffer) == 0)
3549         Записывает в Out.DeviceDescription значение Buffer
3550         Записывает в bFound значение true
3551         Вызывает ZeroMemory(Buffer, sizeof(Buffer))
3554         Если (SetupDiGetDeviceProperty(hDevInfo, &DeviceInfoData, &DEVPKEY_Device_Driver, &DataType, (PBYTE)Buffer, sizeof(Buffer), nullptr, 0))
3557           Записывает в RegistryKey значение Buffer
3558           Вызывает ZeroMemory(Buffer, sizeof(Buffer))
3560         Иначе
3562           Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to retrieve driver registry key for device %d", Idx)
3565         Выходит из ближайшего цикла или switch — break;
3567       Вызывает ZeroMemory(Buffer, sizeof(Buffer))
3569     Иначе
3571       Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to retrieve driver description for device %d", Idx)
3575   Если (bFound)
3578     Если (SetupDiGetDeviceProperty(hDevInfo, &DeviceInfoData, &DEVPKEY_Device_DriverProvider, &DataType, (PBYTE)Buffer, sizeof(Buffer), nullptr, 0))
3581       Записывает в Out.ProviderName значение Buffer
3582       Вызывает ZeroMemory(Buffer, sizeof(Buffer))
3584     Иначе
3586       Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to find provider name")
3589     Если (SetupDiGetDeviceProperty(hDevInfo, &DeviceInfoData, &DEVPKEY_Device_DriverVersion, &DataType, (PBYTE)Buffer, sizeof(Buffer), nullptr, 0))
3592       Записывает в Out.InternalDriverVersion значение Buffer
3593       Вызывает ZeroMemory(Buffer, sizeof(Buffer))
3595     Иначе
3597       Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to find internal driver version")
3600     Объявляет — FILETIME FileTime;
3601     Если (SetupDiGetDeviceProperty(hDevInfo, &DeviceInfoData, &DEVPKEY_Device_DriverDate, &DataType, (PBYTE)&FileTime, sizeof(FILETIME), nullptr, 0))
3604       Объявляет — SYSTEMTIME SystemTime;
3605       Вызывает FileTimeToSystemTime(&FileTime, &SystemTime)
3606       Записывает в Out.DriverDate значение FString::Printf(TEXT("%d-%d-%d"), SystemTime.wMonth, SystemTime.wDay, SystemTime.wYear)
3608     Иначе
3610       Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to find driver date")
3613   Иначе
3615     Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Unable to find requested device '%ls' using Setup API.", *DeviceName)
3618   Вызывает SetupDiDestroyDeviceInfoList(hDevInfo)
3620 Иначе
3622   Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to initialize Setup API")
3625 Если (!Out.ProviderName.IsEmpty())
3627   Если (Out.ProviderName.Contains(TEXT("NVIDIA")))
3629     Вызывает Out.SetNVIDIA()
3631   Иначе
3631     Если (Out.ProviderName.Contains(TEXT("Advanced Micro Devices")))
3633       Вызывает Out.SetAMD()
3635     Иначе
3635       Если (Out.ProviderName.Contains(TEXT("Intel")))
3637         Вызывает Out.SetIntel()
3639       Иначе
3639         Если (Out.ProviderName.Contains(TEXT("Qualcomm")))
3641           Вызывает Out.SetQualcomm()
3645 Записывает в Out.UserDriverVersion значение Out.InternalDriverVersion
3647 Если (Out.IsNVIDIA())
3649   Записывает в Out.UserDriverVersion значение Out.GetNVIDIAUnifiedVersion(Out.InternalDriverVersion)
3651 Иначе
3651   Если (Out.IsAMD() && !RegistryKey.IsEmpty())
3657     Объявляет — const FString Key = FString::Printf(TEXT("SYSTEM\\CurrentControlSet\\Control\\Class\\%s"), *RegistryKey);
3659     Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("Catalyst_Version"), Out.UserDriverVersion))
3661       Записывает в Out.UserDriverVersion значение FString("Catalyst ") + Out.UserDriverVersion
3664     Объявляет — FString Edition;
3665     Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("RadeonSoftwareEdition"), Edition))
3667       Объявляет — FString Version;
3668       Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("RadeonSoftwareVersion"), Version))
3671         Записывает в Out.UserDriverVersion значение Edition + TEXT(" ") + Version
```

<a id="sym-1205139"></a>

## GetVideoDriverDetails

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3678 · function

```
void GetVideoDriverDetails(const FString & Key,FGPUDriverInfo & Out)
```

AST · строки 3678–3764

```
3682 Объявляет — const TCHAR* DeviceDescriptionValueName = TEXT("Device Description");
3684 Объявляет — bool bDevice = FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, DeviceDescriptionValueName, Out.DeviceDescription);
3685 Если (!bDevice)
3687   Записывает в bDevice значение FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("DriverDesc"), Out.DeviceDescription)
3690 Если (!bDevice)
3699   Объявляет — const FString SettingsSubKey = Key + TEXT("\\Settings");
3700   Записывает в bDevice значение FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *SettingsSubKey, DeviceDescriptionValueName, Out.DeviceDescription)
3702   Если (!bDevice)
3705     Записывает в Out значение FGPUDriverInfo()
3706     Завершает вызов без значения
3712 Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("ProviderName"), Out.ProviderName)
3714 Если (!Out.ProviderName.IsEmpty())
3716   Если (Out.ProviderName.Find(TEXT("NVIDIA")) != INDEX_NONE)
3718     Вызывает Out.SetNVIDIA()
3720   Иначе
3720     Если (Out.ProviderName.Find(TEXT("Advanced Micro Devices")) != INDEX_NONE)
3722       Вызывает Out.SetAMD()
3724     Иначе
3724       Если (Out.ProviderName.Find(TEXT("Intel")) != INDEX_NONE)
3726         Вызывает Out.SetIntel()
3728       Иначе
3728         Если (Out.ProviderName.Find(TEXT("Qualcomm")) != INDEX_NONE)
3730           Вызывает Out.SetQualcomm()
3735 Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("DriverVersion"), Out.InternalDriverVersion)
3737 Записывает в Out.UserDriverVersion значение Out.InternalDriverVersion
3739 Если (Out.IsNVIDIA())
3741   Записывает в Out.UserDriverVersion значение Out.GetNVIDIAUnifiedVersion(Out.InternalDriverVersion)
3743 Иначе
3743   Если (Out.IsAMD())
3745     Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("Catalyst_Version"), Out.UserDriverVersion))
3747       Записывает в Out.UserDriverVersion значение FString("Catalyst ") + Out.UserDriverVersion
3750     Объявляет — FString Edition;
3751     Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("RadeonSoftwareEdition"), Edition))
3753       Объявляет — FString Version;
3754       Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("RadeonSoftwareVersion"), Version))
3757         Записывает в Out.UserDriverVersion значение Edition + TEXT(" ") + Version
3763 Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, *Key, TEXT("DriverDate"), Out.DriverDate)
```

<a id="sym-1205140"></a>

## MonitorEnumProc

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3766 · function

```
BOOL CALLBACK MonitorEnumProc(HMONITOR Monitor,HDC MonitorDC,LPRECT Rect,LPARAM UserData)
```

AST · строки 3766–3783

```
3768 Объявляет — int* NumMonitors = (int*)UserData;
3769 Обновляет *NumMonitors операцией += с 1
3771 Объявляет — MONITORINFOEX MonitorInfoEx;
3772 Записывает в MonitorInfoEx.cbSize значение sizeof(MonitorInfoEx)
3773 Вызывает GetMonitorInfo(Monitor, &MonitorInfoEx)
3775 Вызывает UE_LOGF(LogWindows, Log, "    resolution: %dx%d, work area: (%d, %d) -> (%d, %d), device: '%ls'%ls", MonitorInfoEx.rcMonitor.right - MonitorInfoEx.rcMonitor.left, MonitorInfoEx.rcMonitor.bottom - MonitorInfoEx.rcMonitor.top, MonitorInfoEx.rcWork.left, MonitorInfoEx.rcWork.top, MonitorInfoEx.rcWork.right, MonitorInfoEx.rcWork.bottom, MonitorInfoEx.szDevice, MonitorInfoEx.dwFlags & MONITORINFOF_PRIMARY ? TEXT(" [PRIMARY]") : TEXT("") )
3782 Возвращает TRUE
```

<a id="sym-1205141"></a>

## FWindowsPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 3785 · function

```
FGPUDriverInfo FWindowsPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription,bool bVerbose)
```

AST · строки 3785–4008

```
3787 Если (bVerbose)
3790   Вызывает UE_LOGF(LogWindows, Log, "Attached monitors:")
3791   Объявляет — int NumMonitors = 0;
3792   Вызывает EnumDisplayMonitors(nullptr, nullptr, MonitorEnumProc, (LPARAM)&NumMonitors)
3793   Вызывает UE_LOGF(LogWindows, Log, "Found %d attached monitors.", NumMonitors)
3797 Объявляет — FGPUDriverInfo Ret;
3799 Записывает в Ret.InternalDriverVersion значение TEXT("Unknown")
3800 Записывает в Ret.UserDriverVersion значение TEXT("Unknown")
3801 Записывает в Ret.DriverDate значение TEXT("Unknown")
3804 Объявляет — FString DebugString;
3806 Объявляет — uint32 FoundDriverCount = 0;
3808 Объявляет — int32 Method = CVarDriverDetectionMethod.GetValueOnGameThread();
3810 Если (Method == 5)
3812   Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Gathering driver information using Windows Setup API")
3813   Объявляет — FGPUDriverInfo Local;
3814   Вызывает GetVideoDriverDetailsFromSetup(DeviceDescription, bVerbose, Local)
3816   Если (Local.IsValid() && Local.DeviceDescription == DeviceDescription)
3818     Возвращает Local
3821   Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "Failed to get driver data for device '%ls' using Setup API. Switching to fallback method.", *DeviceDescription)
3822   Записывает в Method значение 4
3825 Если (Method == 3 || Method == 4)
3827   Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "EnumDisplayDevices:")
3829   Цикл — for(uint32 i = 0; i < 256; ++i)
3831     Объявляет — DISPLAY_DEVICE Device;
3833     Вызывает ZeroMemory(&Device, sizeof(Device))
3834     Записывает в Device.cb значение sizeof(Device)
3837     Если (EnumDisplayDevices(0, i, &Device, EDD_GET_DEVICE_INTERFACE_NAME) == 0)
3840       Выходит из ближайшего цикла или switch — break;
3843     Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "   %d. '%ls' (P:%d D:%d), name: '%ls'", i, Device.DeviceString, (Device.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE) != 0, (Device.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) != 0, Device.DeviceName )
3851     Если (Method == 3)
3853       Если (!(Device.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE))
3856         Обновляет DebugString операцией += с TEXT("JumpOverNonPrimary ")
3858         Переходит к следующей итерации — continue;
3862     Объявляет — FString DriverLocation = Device.DeviceKey;
3864     Если (DriverLocation.Left(18) == TEXT("\\Registry\\Machine\\"))
3866       Записывает в DriverLocation значение FString("\\HKEY_LOCAL_MACHINE\\") + DriverLocation.RightChop(18)
3868     Если (DriverLocation.Left(20) == TEXT("\\HKEY_LOCAL_MACHINE\\"))
3870       Объявляет — FString DriverKey = DriverLocation.RightChop(20);
3872       Объявляет — FGPUDriverInfo Local;
3873       Вызывает GetVideoDriverDetails(DriverKey, Local)
3875       Если (!Local.IsValid())
3877         Обновляет DebugString операцией += с TEXT("GetVideoDriverDetailsInvalid ")
3880       Если ((Method == 3) || (Local.DeviceDescription == DeviceDescription))
3882         Если (!FoundDriverCount)
3884           Записывает в Ret значение Local
3886         Операция — ++FoundDriverCount
3888       Иначе
3890         Обновляет DebugString операцией += с TEXT("PrimaryIsNotTheChoosenAdapter ")
3893     Иначе
3895       Обновляет DebugString операцией += с TEXT("PrimaryDriverLocationFailed ")
3899   Если (FoundDriverCount != 1)
3902     Обновляет DebugString операцией += с FString::Printf(TEXT("FoundDriverCount:%d "), FoundDriverCount)
3905   Если (!DebugString.IsEmpty())
3907     Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "DebugString: %ls", *DebugString)
3910   Возвращает Ret
3913 Объявляет — const bool bIterateAvailableAndChoose = Method == 0;
3915 Если (bIterateAvailableAndChoose)
3917   Цикл — for(uint32 i = 0; i < 256; ++i)
3920     Объявляет — const FString DriverNKey = FString::Printf(TEXT("SYSTEM\\CurrentControlSet\\Control\\Class\\{4D36E968-E325-11CE-BFC1-08002BE10318}\\%04d"), i);
3922     Объявляет — FGPUDriverInfo Local;
3923     Вызывает GetVideoDriverDetails(DriverNKey, Local)
3925     Если (!Local.IsValid())
3928       Обновляет DebugString операцией += с TEXT("GetVideoDriverDetailsInvalid ")
3929       Выходит из ближайшего цикла или switch — break;
3932     Если (Local.DeviceDescription == DeviceDescription)
3935       Записывает в Ret значение Local
3936       Операция — ++FoundDriverCount
3937       Выходит из ближайшего цикла или switch — break;
3947 Если (FoundDriverCount != 1)
3950   Записывает в Ret.InternalDriverVersion значение TEXT("Unknown")
3951   Записывает в Ret.UserDriverVersion значение TEXT("Unknown")
3952   Записывает в Ret.DriverDate значение TEXT("Unknown")
3954   Если (bIterateAvailableAndChoose)
3956     Обновляет DebugString операцией += с FString::Printf(TEXT("FoundDriverCount:%d FallbackToPrimary "), FoundDriverCount)
3959   Объявляет — FString DriverLocation;
3961   Объявляет — bool bOk = FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("HARDWARE\\DEVICEMAP\\VIDEO"), TEXT("\\Device\\Video0"), /*out*/ DriverLocation);
3963   Если (bOk)
3965     Если (DriverLocation.Left(18) == TEXT("\\Registry\\Machine\\"))
3967       Записывает в DriverLocation значение FString("\\HKEY_LOCAL_MACHINE\\") + DriverLocation.RightChop(18)
3969     Если (DriverLocation.Left(20) == TEXT("\\HKEY_LOCAL_MACHINE\\"))
3971       Объявляет — FString DriverLocationKey = DriverLocation.RightChop(20);
3973       Объявляет — FGPUDriverInfo Local;
3974       Вызывает GetVideoDriverDetails(DriverLocationKey, Local)
3976       Если (!Local.IsValid())
3978         Обновляет DebugString операцией += с TEXT("GetVideoDriverDetailsInvalid ")
3981       Если (Local.DeviceDescription == DeviceDescription)
3983         Записывает в Ret значение Local
3984         Записывает в FoundDriverCount значение 1
3986       Иначе
3988         Обновляет DebugString операцией += с TEXT("PrimaryIsNotTheChoosenAdapter ")
3991     Иначе
3993       Обновляет DebugString операцией += с TEXT("PrimaryDriverLocationFailed ")
3996   Иначе
3998     Обновляет DebugString операцией += с TEXT("QueryForPrimaryFailed ")
4002 Если (!DebugString.IsEmpty())
4004   Вызывает UE_CLOGF(bVerbose, LogWindows, Log, "DebugString: %ls", *DebugString)
4007 Возвращает Ret
```

<a id="sym-1205142"></a>

## FWindowsPlatformMisc::GetTDRInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4010 · function

```
FTDRInfo FWindowsPlatformMisc::GetTDRInfo()
```

AST · строки 4010–4039

```
4012 Объявляет — FTDRInfo TDRInfo;
4013 Записывает в TDRInfo.Level значение ETDRLevel::Recover
4014 Записывает в TDRInfo.Delay значение FTDRInfo::DefaultDelay
4015 Записывает в TDRInfo.DdiDelay значение FTDRInfo::DefaultDdiDelay
4017 Объявляет — const TCHAR* GraphicsDriverKey = TEXT("System\\CurrentControlSet\\Control\\GraphicsDrivers");
4019 Объявляет — FString TDRLevel;
4020 Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, GraphicsDriverKey, TEXT("TdrLevel"), TDRLevel))
4022   Объявляет — int32 Value = FCString::Atoi(*TDRLevel);
4023   Записывает в TDRInfo.Level значение (Value >= 0 && Value < int32(ETDRLevel::Invalid)) ? ETDRLevel(Value) : ETDRLevel::Invalid
4026 Объявляет — FString TDRDelay;
4027 Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, GraphicsDriverKey, TEXT("TdrDelay"), TDRDelay))
4029   Вызывает LexFromString(TDRInfo.Delay, *TDRDelay)
4032 Объявляет — FString TDRDdiDelay;
4033 Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, GraphicsDriverKey, TEXT("TdrDdiDelay"), TDRDdiDelay))
4035   Вызывает LexFromString(TDRInfo.DdiDelay, *TDRDdiDelay)
4038 Возвращает TDRInfo
```

<a id="sym-1205143"></a>

## FWindowsPlatformMisc::GetOSVersions

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4043 · function

```
void FWindowsPlatformMisc::GetOSVersions(FString & OutOSVersionLabel,FString & OutOSSubVersionLabel)
```

AST · строки 4043–4060

```
4045 Объявляет — static struct FOSVersionsInitializer { FOSVersionsInitializer() { OSVersionLabel[0] = TEXT('\0'); OSSubVersionLabel[0] = TEXT('\0'); GetOSVersionsHelper( OSVersionLabel, UE_ARRAY_COUNT(OSVersionLabel), OSSubVersionLabel, UE_ARRAY_COUNT(OSSubVersionLabel) ); } TCHAR OSVersionLabel[128]; TCHAR OSSubVersionLabel[128]; } OSVersionsInitializer;
4058 Записывает в OutOSVersionLabel значение OSVersionsInitializer.OSVersionLabel
4059 Записывает в OutOSSubVersionLabel значение OSVersionsInitializer.OSSubVersionLabel
```

<a id="sym-1205144"></a>

## FWindowsPlatformMisc::GetOSVersions::FOSVersionsInitializer::FOSVersionsInitializer

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4047 · function

```
FWindowsPlatformMisc::GetOSVersions::FOSVersionsInitializer::FOSVersionsInitializer()
```

AST · строки 4047–4052

```
4049 Записывает в OSVersionLabel[0] значение TEXT('\0')
4050 Записывает в OSSubVersionLabel[0] значение TEXT('\0')
4051 Вызывает GetOSVersionsHelper( OSVersionLabel, UE_ARRAY_COUNT(OSVersionLabel), OSSubVersionLabel, UE_ARRAY_COUNT(OSSubVersionLabel) )
```

<a id="sym-1205145"></a>

## FWindowsPlatformMisc::GetOSVersion

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4063 · function

```
FString FWindowsPlatformMisc::GetOSVersion()
```

AST · строки 4063–4079

```
4065 Объявляет — static struct FOSVersionInitializer { FOSVersionInitializer() { CachedOSVersion[0] = TEXT('\0'); if (!GetOSVersionHelper(CachedOSVersion, UE_ARRAY_COUNT(CachedOSVersion))) { CachedOSVersion[0] = TEXT('\0'); } } TCHAR CachedOSVersion[128]; } OSVersionInitializer;
4078 Возвращает OSVersionInitializer.CachedOSVersion
```

<a id="sym-1205146"></a>

## FWindowsPlatformMisc::GetOSVersion::FOSVersionInitializer::FOSVersionInitializer

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4067 · function

```
FWindowsPlatformMisc::GetOSVersion::FOSVersionInitializer::FOSVersionInitializer()
```

AST · строки 4067–4074

```
4069 Записывает в CachedOSVersion[0] значение TEXT('\0')
4070 Если (!GetOSVersionHelper(CachedOSVersion, UE_ARRAY_COUNT(CachedOSVersion)))
4072   Записывает в CachedOSVersion[0] значение TEXT('\0')
```

<a id="sym-1205147"></a>

## FWindowsPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4081 · function

```
bool FWindowsPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

AST · строки 4081–4090

```
4083 Объявляет — const FString ValidatedPath = FPaths::ConvertRelativePathToFull(InPath).Replace(TEXT("/"), TEXT("\\"));
4085 Объявляет — bool bSuccess = !!::GetDiskFreeSpaceEx( *ValidatedPath, nullptr, reinterpret_cast<ULARGE_INTEGER*>(&TotalNumberOfBytes), reinterpret_cast<ULARGE_INTEGER*>(&NumberOfFreeBytes));
4089 Возвращает bSuccess
```

<a id="sym-1205148"></a>

## FWindowsPlatformMisc::GetPageFaultStats

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4092 · function

```
bool FWindowsPlatformMisc::GetPageFaultStats(FPageFaultStats & OutStats,EPageFaultFlags Flags)
```

AST · строки 4092–4109

```
4094 Объявляет — bool bSuccess = false;
4096 Если (EnumHasAnyFlags(Flags, EPageFaultFlags::TotalPageFaults))
4098   Объявляет — PROCESS_MEMORY_COUNTERS ProcessMemoryCounters;
4100   Вызывает FPlatformMemory::Memzero(&ProcessMemoryCounters, sizeof(ProcessMemoryCounters))
4101   Вызывает ::GetProcessMemoryInfo(::GetCurrentProcess(), &ProcessMemoryCounters, sizeof(ProcessMemoryCounters))
4103   Записывает в OutStats.TotalPageFaults значение ProcessMemoryCounters.PageFaultCount
4105   Записывает в bSuccess значение true
4108 Возвращает bSuccess
```

<a id="sym-1205149"></a>

## FWindowsPlatformMisc::GetBlockingIOStats

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4111 · function

```
bool FWindowsPlatformMisc::GetBlockingIOStats(FProcessIOStats & OutStats,EInputOutputFlags Flags)
```

AST · строки 4111–4132

```
4113 Объявляет — bool bSuccess = false;
4114 Объявляет — IO_COUNTERS Counters;
4116 Вызывает FPlatformMemory::Memzero(&Counters, sizeof(Counters))
4119 Если (::GetProcessIoCounters(::GetCurrentProcess(), &Counters) != 0)
4121   Записывает в OutStats.BlockingInput значение Counters.ReadOperationCount
4122   Записывает в OutStats.BlockingOutput значение Counters.WriteOperationCount
4123   Записывает в OutStats.BlockingOther значение Counters.OtherOperationCount
4124   Записывает в OutStats.InputBytes значение Counters.ReadTransferCount
4125   Записывает в OutStats.OutputBytes значение Counters.WriteTransferCount
4126   Записывает в OutStats.OtherBytes значение Counters.OtherTransferCount
4128   Записывает в bSuccess значение true
4131 Возвращает bSuccess
```

<a id="sym-1205150"></a>

## FWindowsPlatformMisc::GetCPUInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4136 · function

```
uint32 FWindowsPlatformMisc::GetCPUInfo()
```

Возвращает результат FCPUIDQueriedData::GetCPUInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4136–4139

```
4138 Возвращает FCPUIDQueriedData::GetCPUInfo()
```

<a id="sym-1205151"></a>

## FWindowsPlatformMisc::HasTimedPauseCPUFeature

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4141 · function

```
bool FWindowsPlatformMisc::HasTimedPauseCPUFeature()
```

Возвращает результат FCPUIDQueriedData::HasTimedPauseInstruction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4141–4144

```
4143 Возвращает FCPUIDQueriedData::HasTimedPauseInstruction()
```

<a id="sym-1205152"></a>

## FWindowsPlatformMisc::QueryRegKey

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4146 · function

```
bool FWindowsPlatformMisc::QueryRegKey(const Windows::HKEY InKey,const TCHAR * InSubKey,const TCHAR * InValueName,FString & OutData)
```

AST с фрагментами · строки 4146–4207

```
4148 Объявляет — bool bSuccess = false;
4151 Цикл — for (int32 RegistryIndex = 0; RegistryIndex < 2 && !bSuccess; ++RegistryIndex)
4153   Объявляет — HKEY Key = 0;
4154   Объявляет — const uint32 RegFlags = (RegistryIndex == 0) ? KEY_WOW64_32KEY : KEY_WOW64_64KEY;
4155   Если (RegOpenKeyEx( InKey, InSubKey, 0, KEY_READ | RegFlags, &Key ) == ERROR_SUCCESS)
4157     Объявляет — ::DWORD Size = 0, ValueType = 0;
4159     Если ((RegQueryValueEx( Key, InValueName, NULL, &ValueType, NULL, &Size ) == ERROR_SUCCESS) && Size)
4161       Выбор ветви — switch (ValueType)
4163         Ветка REG_DWORD
4165           Объявляет — ::DWORD Value;
4166           Если (RegQueryValueEx(Key, InValueName, NULL, NULL, (LPBYTE)&Value, &Size) == ERROR_SUCCESS)
4168             Записывает в OutData значение FString::Printf(TEXT("%u"), (uint32)Value)
4169             Записывает в bSuccess значение true
4171           Выходит из ближайшего цикла или switch — break;
4174         Ветка REG_QWORD
4176           Объявляет — int64 Value;
4177           Если (RegQueryValueEx(Key, InValueName, NULL, NULL, (LPBYTE)&Value, &Size) == ERROR_SUCCESS)
4179             Записывает в OutData значение FString::Printf(TEXT("%" INT64_FMT ), Value)
4180             Записывает в bSuccess значение true
4182           Выходит из ближайшего цикла или switch — break;
4185         Ветка REG_SZ
4186         Ветка REG_EXPAND_SZ
4187         Ветка REG_MULTI_SZ
4190           Объявляет — char* Buffer = new char[Size];
4191           Если (RegQueryValueEx(Key, InValueName, NULL, NULL, (LPBYTE)Buffer, &Size) == ERROR_SUCCESS)
4193             Объявляет — const uint32 Length = (Size / sizeof(TCHAR)) - 1;
4194             Записывает в OutData значение FString::ConstructFromPtrSize((TCHAR*)Buffer, Length)
4195             Записывает в bSuccess значение true
4197           Операция — delete[] Buffer
4198           Выходит из ближайшего цикла или switch — break;
4202     Вызывает RegCloseKey( Key )
4206 Возвращает bSuccess
```

<a id="sym-1205153"></a>

## FWindowsPlatformMisc::GetVSComnTools

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4209 · function

```
bool FWindowsPlatformMisc::GetVSComnTools(int32 Version,FString & OutData)
```

AST · строки 4209–4232

```
4211 Вызывает checkf(12 <= Version && Version <= 15, L"Not supported Visual Studio version.")
4213 Объявляет — FString ValueName = FString::Printf(TEXT("%d.0"), Version);
4215 Объявляет — FString IDEPath;
4216 Если (!QueryRegKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Microsoft\\VisualStudio\\SxS\\VS7"), *ValueName, IDEPath))
4218   Если (!QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\VisualStudio\\SxS\\VS7"), *ValueName, IDEPath))
4220     Если (!QueryRegKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Wow6432Node\\Microsoft\\VisualStudio\\SxS\\VS7"), *ValueName, IDEPath))
4222       Если (!QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Wow6432Node\\Microsoft\\VisualStudio\\SxS\\VS7"), *ValueName, IDEPath))
4224         Возвращает false
4230 Записывает в OutData значение FPaths::ConvertRelativePathToFull(FPaths::Combine(*IDEPath, L"Common7", L"Tools"))
4231 Возвращает true
```

<a id="sym-1205154"></a>

## FWindowsPlatformMisc::GetDefaultPathSeparator

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4234 · function

```
const TCHAR * FWindowsPlatformMisc::GetDefaultPathSeparator()
```

Возвращает результат TEXT с аргументами  "\\" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4234–4237

```
4236 Возвращает TEXT( "\\" )
```

<a id="sym-1205155"></a>

## FWindowsPlatformMisc::GetFileManagerName

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4239 · function

```
FText FWindowsPlatformMisc::GetFileManagerName()
```

Возвращает результат NSLOCTEXT с аргументами "WindowsPlatform", "FileManagerName", "Explorer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4239–4242

```
4241 Возвращает NSLOCTEXT("WindowsPlatform", "FileManagerName", "Explorer")
```

<a id="sym-1205156"></a>

## FWindowsPlatformMisc::IsDeviceGamingHandheld

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4244 · function

```
bool FWindowsPlatformMisc::IsDeviceGamingHandheld()
```

AST с фрагментами · строки 4244–4293

```
4246 Ветка препроцессора — #ifndef DEVICEFAMILYDEVICEFORM_GAMING_HANDHELD
4247   Операция — #define DEVICEFAMILYDEVICEFORM_GAMING_HANDHELD 0x0000002E
4250 Объявляет — static const TSet<FString> HandheldAPU_CPUBrandSet = { TEXT("AMD Custom APU 0405"), //Steam Deck LCD TEXT("AMD Custom APU 0932") //Steam Deck OLED };
4256 Объявляет — static struct FWindowsHandheldCheck { bool DeviceHandheld = false; FWindowsHandheldCheck() { // https://learn.microsoft.com/en-us/gaming/gdk/docs/gdk-dev/pc-dev/handheld/handheld-guidance DWORD DeviceForm = 0; HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll")); if (Handle != NULL) { typedef VOID(NTAPI *RtlGetDeviceFamilyInfoEnum)(_Out_opt_ ULONGLONG*, _Out_opt_ DWORD*, _Out_opt_ DWORD*); RtlGetDeviceFamilyInfoEnum RtlGetDeviceFamilyInfo = (RtlGetDeviceFamilyInfoEnum)(void*)GetProcAddress(Handle, "RtlGetDeviceFamilyInfoEnum"); if (RtlGetDeviceFamilyInfo != NULL) { RtlGetDeviceFamilyInfo(nullptr, nullptr, &DeviceForm); } } if (DeviceForm == DEVICEFAMILYDEVICEFORM_GAMING_HANDHELD) { DeviceHandheld = true; } if (!DeviceHandheld) { // Some devices are not correctly reporting that they are an Handheld device, check our hard-coded table of Handheld CPU Brand if (HandheldAPU_CPUBrandSet.Contains(FWindowsPlatformMisc::GetCPUBrand())) { DeviceHandheld = true; } } } } HandheldCheck;
4292 Возвращает HandheldCheck.DeviceHandheld
```

<a id="sym-1205157"></a>

## FWindowsPlatformMisc::IsDeviceGamingHandheld::FWindowsHandheldCheck::FWindowsHandheldCheck

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4260 · function

```
FWindowsPlatformMisc::IsDeviceGamingHandheld::FWindowsHandheldCheck::FWindowsHandheldCheck()
```

AST с фрагментами · строки 4260–4289

```
4263 Объявляет — DWORD DeviceForm = 0;
4265 Объявляет — HMODULE Handle = GetModuleHandle(TEXT("ntdll.dll"));
4266 Если (Handle != NULL)
4268   Операция — typedef VOID(NTAPI *RtlGetDeviceFamilyInfoEnum)(_Out_opt_ ULONGLONG*, _Out_opt_ DWORD*, _Out_opt_ DWORD*);
4269   Объявляет — RtlGetDeviceFamilyInfoEnum RtlGetDeviceFamilyInfo = (RtlGetDeviceFamilyInfoEnum)(void*)GetProcAddress(Handle, "RtlGetDeviceFamilyInfoEnum");
4270   Если (RtlGetDeviceFamilyInfo != NULL)
4272     Вызывает RtlGetDeviceFamilyInfo(nullptr, nullptr, &DeviceForm)
4276 Если (DeviceForm == DEVICEFAMILYDEVICEFORM_GAMING_HANDHELD)
4278   Записывает в DeviceHandheld значение true
4281 Если (!DeviceHandheld)
4284   Если (HandheldAPU_CPUBrandSet.Contains(FWindowsPlatformMisc::GetCPUBrand()))
4286     Записывает в DeviceHandheld значение true
```

<a id="sym-1205158"></a>

## IsRunningOnBatteryInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4295 · function

```
bool IsRunningOnBatteryInternal(SYSTEM_POWER_STATUS Status)
```

AST · строки 4295–4308

```
4297 Объявляет — BYTE BatteryPresentFlags = 4 // Critical-the battery capacity is at less than five percent. | 2 // Low-the battery capacity is at less than 33 percent. | 1 // High-the battery capacity is at more than 66 percent. | 8;
4302 Объявляет — BYTE BatteryNotPresentFlags = 128;
4304 Объявляет — bool BatteryPresent = ((Status.BatteryFlag & BatteryPresentFlags) != 0) && ((Status.BatteryFlag & BatteryNotPresentFlags) == 0);
4307 Возвращает BatteryPresent || Status.BatteryFlag == 0
```

<a id="sym-1205159"></a>

## FWindowsPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4310 · function

```
bool FWindowsPlatformMisc::IsRunningOnBattery()
```

AST · строки 4310–4318

```
4312 Объявляет — SYSTEM_POWER_STATUS Status;
4313 Если (GetSystemPowerStatus(&Status) == 0)
4315   Возвращает false
4317 Возвращает IsRunningOnBatteryInternal(Status)
```

<a id="sym-1205160"></a>

## FWindowsPlatformMisc::GetBatteryLevel

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4320 · function

```
int FWindowsPlatformMisc::GetBatteryLevel()
```

AST · строки 4320–4332

```
4322 Объявляет — SYSTEM_POWER_STATUS Status;
4323 Если (GetSystemPowerStatus(&Status) == 0 || !IsRunningOnBatteryInternal(Status))
4325   Возвращает -1
4327 Если (Status.BatteryLifePercent == 255)
4329   Возвращает -1
4331 Возвращает Status.BatteryLifePercent
```

<a id="sym-1205161"></a>

## FWindowsPlatformMisc::IsUsingBatterySaver

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4334 · function

```
bool FWindowsPlatformMisc::IsUsingBatterySaver()
```

AST · строки 4334–4344

```
4336 Объявляет — SYSTEM_POWER_STATUS Status;
4337 Если (GetSystemPowerStatus(&Status) == 0 || !IsRunningOnBatteryInternal(Status))
4339   Возвращает false
4343 Возвращает Status.SystemStatusFlag == 1
```

<a id="sym-1205162"></a>

## FWindowsPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4346 · function

```
FString FWindowsPlatformMisc::GetOperatingSystemId()
```

AST · строки 4346–4352

```
4348 Объявляет — FString Result;
4350 Вызывает QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("Software\\Microsoft\\Cryptography"), TEXT("MachineGuid"), Result)
4351 Возвращает Result
```

<a id="sym-1205163"></a>

## FWindowsPlatformMisc::GetHostArchitecture

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4354 · function

```
FString FWindowsPlatformMisc::GetHostArchitecture()
```

AST с фрагментами · строки 4354–4385

```
4356 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
4359   Возвращает TEXT("arm64")
4361   Ветка препроцессора — #else
4364     Операция — #pragma warning( push )
4365     Операция — #pragma warning( disable: 6387 ) // 'GetModuleHandleW("kernel32")' could be '0'
4366     Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS typedef BOOL( WINAPI *LPFN_IsWow64Process2)(HANDLE, USHORT*, USHORT*);
4368     Объявляет — LPFN_IsWow64Process2 fnIsWow64Process2 = (LPFN_IsWow64Process2)GetProcAddress( GetModuleHandle(TEXT("kernel32")), "IsWow64Process2" );
4369     Операция — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
4370     Операция — #pragma warning( pop )
4372     Объявляет — USHORT ProcessMachine, NativeMachine;
4373     Если (fnIsWow64Process2 != nullptr && fnIsWow64Process2(::GetCurrentProcess(), &ProcessMachine, &NativeMachine) )
4375       Если (NativeMachine == IMAGE_FILE_MACHINE_ARM64)
4377         Возвращает TEXT("arm64")
4382     Возвращает "x64"
```

<a id="sym-1205164"></a>

## FWindowsPlatformMisc::GetConvertibleLaptopMode

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4388 · function

```
EConvertibleLaptopMode FWindowsPlatformMisc::GetConvertibleLaptopMode()
```

AST · строки 4388–4401

```
4390 Если (!VerifyWindowsVersion(6, 2))
4392   Возвращает EConvertibleLaptopMode::NotSupported
4395 Если (::GetSystemMetrics(SM_CONVERTIBLESLATEMODE) == 0)
4397   Возвращает EConvertibleLaptopMode::Tablet
4400 Возвращает EConvertibleLaptopMode::Laptop
```

<a id="sym-1205165"></a>

## FWindowsPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4403 · function

```
IPlatformChunkInstall * FWindowsPlatformMisc::GetPlatformChunkInstall()
```

AST · строки 4403–4435

```
4405 Объявляет — static IPlatformChunkInstall* ChunkInstall = nullptr;
4406 Объявляет — static bool bIniChecked = false;
4407 Если (!ChunkInstall || !bIniChecked)
4409   Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = nullptr;
4410   Если (!GEngineIni.IsEmpty())
4412     Объявляет — FString InstallModule;
4413     Вызывает GConfig->GetString(TEXT("StreamingInstall"), TEXT("DefaultProviderName"), InstallModule, GEngineIni)
4415     Если (!InstallModule.IsEmpty())
4417       Записывает в PlatformChunkInstallModule значение FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(*InstallModule)
4418       Если (PlatformChunkInstallModule != nullptr)
4421         Записывает в ChunkInstall значение PlatformChunkInstallModule->GetPlatformChunkInstall()
4424     Записывает в bIniChecked значение true
4427   Если (PlatformChunkInstallModule == nullptr)
4430     Записывает в ChunkInstall значение FGenericPlatformMisc::GetPlatformChunkInstall()
4434 Возвращает ChunkInstall
```

<a id="sym-1205166"></a>

## FWindowsPlatformMisc::PumpMessagesOutsideMainLoop

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4437 · function

```
void FWindowsPlatformMisc::PumpMessagesOutsideMainLoop()
```

AST · строки 4437–4445

```
4439 Объявляет — TGuardValue<bool> PumpMessageGuard(GPumpingMessagesOutsideOfMainLoop, true);
4442 Объявляет — MSG Msg;
4443 Вызывает PeekMessage(&Msg, NULL, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE)
4444 Завершает вызов без значения
```

<a id="sym-1205167"></a>

## FWindowsPlatformMisc::GetFileVersion

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4447 · function

```
uint64 FWindowsPlatformMisc::GetFileVersion(const FString & FileName)
```

AST · строки 4447–4465

```
4449 Объявляет — ::DWORD VersionInfoSize = GetFileVersionInfoSize(*FileName, NULL);
4450 Если (VersionInfoSize != 0)
4452   Объявляет — TArray<uint8> VersionInfo;
4453   Вызывает VersionInfo.AddUninitialized(VersionInfoSize)
4454   Если (GetFileVersionInfo(*FileName, NULL, VersionInfoSize, VersionInfo.GetData()))
4456     Объявляет — VS_FIXEDFILEINFO *FileInfo;
4457     Объявляет — ::UINT FileInfoLen;
4458     Если (VerQueryValue(VersionInfo.GetData(), TEXT("\\"), (LPVOID*)&FileInfo, &FileInfoLen))
4460       Возвращает (uint64(FileInfo->dwFileVersionMS) << 32) | uint64(FileInfo->dwFileVersionLS)
4464 Возвращает 0
```

<a id="sym-1205168"></a>

## FWindowsPlatformMisc::GetMaxRefreshRate

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4467 · function

```
int32 FWindowsPlatformMisc::GetMaxRefreshRate()
```

AST · строки 4467–4486

```
4469 Объявляет — int32 Result = FGenericPlatformMisc::GetMaxRefreshRate();
4471 Ветка препроцессора — #if !UE_SERVER
4472   Объявляет — DEVMODE DeviceMode;
4473   Вызывает FMemory::Memzero(DeviceMode)
4474   Записывает в DeviceMode.dmSize значение sizeof(DEVMODE)
4476   Если (EnumDisplaySettings(NULL, ENUM_CURRENT_SETTINGS, &DeviceMode) != 0)
4481     Записывает в Result значение FMath::Max(Result, (int32)DeviceMode.dmDisplayFrequency)
4485 Возвращает Result
```

<a id="sym-1205169"></a>

## FWindowsPlatformMisc::UpdateDriveFreeSpace

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4488 · function

```
void FWindowsPlatformMisc::UpdateDriveFreeSpace()
```

AST · строки 4488–4501

```
4490 Вызывает WaitOnCollectStorageInformationAsync()
4491 Перебор — for (auto& StorageDevice : StorageDevices)
4493   Объявляет — ULARGE_INTEGER TotalNumberOfBytes, TotalNumberOfFreeBytes;
4494   Объявляет — WCHAR DriveName[4] = { StorageDevice.Stats.DriveName, L':', L'\\', 0 };
4495   Если (GetDiskFreeSpaceExW(DriveName, NULL, &TotalNumberOfBytes, &TotalNumberOfFreeBytes))
4497     Записывает в StorageDevice.Stats.FreeBytes значение TotalNumberOfFreeBytes.QuadPart
4498     Записывает в StorageDevice.Stats.UsedBytes значение TotalNumberOfBytes.QuadPart - TotalNumberOfFreeBytes.QuadPart
```

<a id="sym-1205170"></a>

## FWindowsPlatformMisc::GetDriveStats

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4503 · function

```
const FPlatformDriveStats * FWindowsPlatformMisc::GetDriveStats(WIDECHAR DriveLetter)
```

AST · строки 4503–4514

```
4505 Вызывает WaitOnCollectStorageInformationAsync()
4506 Перебор — for (auto& StorageDevice : StorageDevices)
4508   Если (StorageDevice.Stats.DriveName == DriveLetter)
4510     Возвращает &StorageDevice.Stats
4513 Возвращает nullptr
```

<a id="sym-1205171"></a>

## FWindowsPlatformMisc::ApplyWindowsCompatConfigRules

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4516 · function

```
void FWindowsPlatformMisc::ApplyWindowsCompatConfigRules(void)
```

AST · строки 4516–4553

```
4518 Ветка препроцессора — #if WITH_APPLICATION_CORE && WITH_WINDOWS_CONFIGRULES
4520   Объявляет — bool bSkipAllowList = false;
4521   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4522     Записывает в bSkipAllowList значение FParse::Param(FCommandLine::Get(), TEXT("SkipConfigRulesAllowList"))
4525   Объявляет — TArray<FString> WindowsCompatCVars;
4526   Если (bSkipAllowList || GConfig->GetArray(TEXT("WindowsCompatCVars"), TEXT("CVars"), WindowsCompatCVars, GEngineIni))
4528     Объявляет — TSet<FString> AllowedCompatCVars(WindowsCompatCVars);
4529     Объявляет — const TMap<FString, FString>& ConfigRuleVars = FPlatformMisc::GetConfigRuleVars();
4530     Перебор — for (const TTuple<FString, FString>& Pair : ConfigRuleVars)
4532       Объявляет — const FString& Key = Pair.Key;
4533       Объявляет — const FString& Value = Pair.Value;
4534       Объявляет — static const TCHAR WindowsCompat[] = TEXT("WindowsCompat.");
4535       Если (Key.StartsWith(WindowsCompat))
4537         Объявляет — FString CVarName = Key.Mid(UE_ARRAY_COUNT(WindowsCompat) - 1);
4538         Если (bSkipAllowList || AllowedCompatCVars.Contains(CVarName))
4540           Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
4541           Если (CVar)
4545             Вызывает CVar->Set(*Value, ECVF_SetByHotfix)
4546             Вызывает UE_LOGF(LogConfigRules, Log, "Compat Setting %ls = %ls", *CVarName, *Value)
```

<a id="sym-1205172"></a>

## FWindowsPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4555 · function

```
const class TMap & FWindowsPlatformMisc::GetConfigRuleVars()
```

Границы Ctags · строки 4555–4562

```
4557 Ветка препроцессора — #if WITH_APPLICATION_CORE && WITH_WINDOWS_CONFIGRULES
4558   Возвращает FWindowsConfigRules::GetConfigRulesMap()
4559   Ветка препроцессора — #else
4560     Возвращает FGenericPlatformMisc::GetConfigRuleVars()
```

<a id="sym-1205173"></a>

## DetermineConnectionTypeFromNLM

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4574 · function

```
ENetworkConnectionType DetermineConnectionTypeFromNLM(INetworkListManager * NetworkListManager)
```

AST · строки 4574–4646

```
4577 Объявляет — IEnumNetworkConnections* EnumConnections = nullptr;
4578 Объявляет — HRESULT Result = NetworkListManager->GetNetworkConnections(&EnumConnections);
4579 Если (FAILED(Result) || EnumConnections == nullptr)
4581   Возвращает ENetworkConnectionType::Unknown
4584 Объявляет — bool bHasWiFi = false;
4585 Объявляет — bool bHasEthernet = false;
4588 Объявляет — INetworkConnection* Connection = nullptr;
4589 Цикл с условием — while (EnumConnections->Next(1, &Connection, nullptr) == S_OK)
4591   Объявляет — VARIANT_BOOL IsConnected = VARIANT_FALSE;
4592   Если (SUCCEEDED(Connection->get_IsConnected(&IsConnected)) && IsConnected != VARIANT_FALSE)
4595     Объявляет — GUID AdapterId;
4596     Если (SUCCEEDED(Connection->GetAdapterId(&AdapterId)))
4601       Объявляет — NET_LUID Luid;
4602       Объявляет — NET_IFINDEX IfIndex;
4604       Если (ConvertInterfaceGuidToLuid(&AdapterId, &Luid) == NO_ERROR && ConvertInterfaceLuidToIndex(&Luid, &IfIndex) == NO_ERROR)
4609         Объявляет — MIB_IFROW IfRow = {};
4610         Записывает в IfRow.dwIndex значение IfIndex
4612         Если (GetIfEntry(&IfRow) == NO_ERROR)
4614           Если (IfRow.dwType == IF_TYPE_IEEE80211)
4616             Записывает в bHasWiFi значение true
4618           Иначе
4618             Если (IfRow.dwType == IF_TYPE_ETHERNET_CSMACD)
4620               Записывает в bHasEthernet значение true
4627   Вызывает Connection->Release()
4630 Вызывает EnumConnections->Release()
4634 Если (bHasEthernet)
4636   Возвращает ENetworkConnectionType::Ethernet
4639 Если (bHasWiFi)
4641   Возвращает ENetworkConnectionType::WiFi
4645 Возвращает ENetworkConnectionType::Unknown
```

<a id="sym-1205174"></a>

## QueryNetworkConnectionTypeFromNLM

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4653 · function

```
ENetworkConnectionType QueryNetworkConnectionTypeFromNLM()
```

AST · строки 4653–4676

```
4655 Если (GNetworkListManager == nullptr)
4657   Возвращает ENetworkConnectionType::Unknown
4660 Объявляет — NLM_CONNECTIVITY Connectivity;
4661 Объявляет — HRESULT GetConnectivityResult = GNetworkListManager->GetConnectivity(&Connectivity);
4662 Если (SUCCEEDED(GetConnectivityResult))
4664   Если (Connectivity & (NLM_CONNECTIVITY_IPV4_INTERNET | NLM_CONNECTIVITY_IPV6_INTERNET | NLM_CONNECTIVITY_IPV4_LOCALNETWORK | NLM_CONNECTIVITY_IPV6_LOCALNETWORK))
4667     Возвращает DetermineConnectionTypeFromNLM(GNetworkListManager)
4669   Иначе
4671     Возвращает ENetworkConnectionType::None
4675 Возвращает ENetworkConnectionType::Unknown
```

<a id="sym-1205175"></a>

## FNLMEventListener::FNLMEventListener

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4685 · function

```
FNLMEventListener::FNLMEventListener()
```

AST · строки 4685–4685

```
4685 Инициализирует — : RefCount(1), Cookie(0), ConnectionPoint(nullptr)
4685 Пустое тело функции.
```

<a id="sym-1205176"></a>

## FNLMEventListener::~FNLMEventListener

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4686 · prototype

```
FNLMEventListener::~FNLMEventListener()
```

Явное объявление · строки 4686–4686

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1205177"></a>

## FNLMEventListener::QueryInterface

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4690 · function

```
HRESULT STDMETHODCALLTYPE FNLMEventListener::QueryInterface(REFIID riid,void ** ppvObject)
```

AST · строки 4690–4700

```
4692 Если (riid == IID_IUnknown || riid == IID_INetworkListManagerEvents)
4694   Записывает в *ppvObject значение this
4695   Вызывает AddRef()
4696   Возвращает S_OK
4698 Записывает в *ppvObject значение nullptr
4699 Возвращает E_NOINTERFACE
```

<a id="sym-1205178"></a>

## FNLMEventListener::AddRef

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4702 · function

```
ULONG STDMETHODCALLTYPE FNLMEventListener::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4702–4706

```
4705 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-1205179"></a>

## FNLMEventListener::Release

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4708 · function

```
ULONG STDMETHODCALLTYPE FNLMEventListener::Release()
```

AST · строки 4708–4717

```
4711 Объявляет — int32 Ref = FPlatformAtomics::InterlockedDecrement(&RefCount);
4712 Если (Ref == 0)
4714   Операция — delete this
4716 Возвращает Ref
```

<a id="sym-1205180"></a>

## FNLMEventListener::ConnectivityChanged

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4723 · function

```
HRESULT STDMETHODCALLTYPE FNLMEventListener::ConnectivityChanged(NLM_CONNECTIVITY)
```

AST · строки 4723–4752

```
4726 Объявляет — const ENetworkConnectionType ConnectionType = QueryNetworkConnectionTypeFromNLM();
4727 Объявляет — const ENetworkConnectionType PreviousType = GCachedNetworkConnectionType;
4728 Записывает в GCachedNetworkConnectionType значение ConnectionType
4731 Если (ConnectionType == PreviousType)
4733   Возвращает S_OK
4736 Вызывает UE_LOGF(LogInit, Verbose, "Network connectivity changed (ConnectionType=%d)", static_cast<int32>(ConnectionType))
4738 Если (FTaskGraphInterface::IsRunning())
4740   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([ConnectionType]() { FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType); FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType)); }, TStatId(), nullptr, ENamedThreads::GameThread)
4746 Иначе
4749   Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType))
4751 Возвращает S_OK
```

<a id="sym-1205181"></a>

## FNLMEventListener::ConnectivityChanged::__anon144fc7810b02

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4741 · function

```
FNLMEventListener::ConnectivityChanged::__anon144fc7810b02()
```

Лямбда AST · строки 4741–4744

```
4740 Захват лямбды — [ConnectionType]
4742 Вызывает FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType)
4743 Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType))
```

<a id="sym-1205182"></a>

## FNLMEventListener::Advise

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4757 · function

```
bool FNLMEventListener::Advise(INetworkListManager * NetworkListManager)
```

AST · строки 4757–4782

```
4759 Объявляет — IConnectionPointContainer* Container = nullptr;
4760 Объявляет — HRESULT Result = NetworkListManager->QueryInterface(IID_IConnectionPointContainer, (void**)&Container);
4761 Если (FAILED(Result) || Container == nullptr)
4763   Возвращает false
4766 Записывает в Result значение Container->FindConnectionPoint(IID_INetworkListManagerEvents, &ConnectionPoint)
4767 Вызывает Container->Release()
4768 Если (FAILED(Result) || ConnectionPoint == nullptr)
4770   Возвращает false
4773 Записывает в Result значение ConnectionPoint->Advise(this, &Cookie)
4774 Если (FAILED(Result))
4776   Вызывает ConnectionPoint->Release()
4777   Записывает в ConnectionPoint значение nullptr
4778   Возвращает false
4781 Возвращает true
```

<a id="sym-1205183"></a>

## FNLMEventListener::Unadvise

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4785 · function

```
void FNLMEventListener::Unadvise()
```

AST · строки 4785–4797

```
4787 Если (ConnectionPoint != nullptr)
4789   Если (Cookie != 0)
4791     Вызывает ConnectionPoint->Unadvise(Cookie)
4792     Записывает в Cookie значение 0
4794   Вызывает ConnectionPoint->Release()
4795   Записывает в ConnectionPoint значение nullptr
```

<a id="sym-1205184"></a>

## FWindowsPlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4812 · function

```
ENetworkConnectionType FWindowsPlatformMisc::GetNetworkConnectionType()
```

AST · строки 4812–4815

```
4814 Возвращает GCachedNetworkConnectionType
```

<a id="sym-1205185"></a>

## FWindowsPlatformMisc::StartNetworkConnectionMonitoring

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4817 · function

```
void FWindowsPlatformMisc::StartNetworkConnectionMonitoring()
```

AST · строки 4817–4866

```
4819 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWindowsPlatformMisc::StartNetworkConnectionMonitoring)
4821 Вызывает check(GNetworkListManager == nullptr && GNLMEventListener == nullptr)
4827 Если (!FWindowsPlatformMisc::CoInitialize())
4829   Вызывает UE_LOGF(LogInit, Log, "Failed to initialize COM for network monitoring")
4830   Завершает вызов без значения
4833 Записывает в GNetworkMonitoringInitializedCOM значение true
4835 Объявляет — HRESULT CoCreateInstanceResult = CoCreateInstance(CLSID_NetworkListManager, nullptr, CLSCTX_ALL, IID_INetworkListManager, (void**)&GNetworkListManager);
4836 Если (FAILED(CoCreateInstanceResult) || GNetworkListManager == nullptr)
4838   Вызывает UE_LOGF(LogInit, Log, "Failed to create INetworkListManager for network monitoring (HRESULT=0x%08X)", CoCreateInstanceResult)
4839   Записывает в GNetworkListManager значение nullptr
4840   Вызывает FWindowsPlatformMisc::CoUninitialize()
4841   Записывает в GNetworkMonitoringInitializedCOM значение false
4842   Завершает вызов без значения
4845 Записывает в GNLMEventListener значение new FNLMEventListener()
4846 Если (!GNLMEventListener->Advise(GNetworkListManager))
4848   Вызывает UE_LOGF(LogInit, Log, "Failed to subscribe to INetworkListManagerEvents")
4849   Вызывает GNLMEventListener->Release()
4850   Записывает в GNLMEventListener значение nullptr
4851   Вызывает GNetworkListManager->Release()
4852   Записывает в GNetworkListManager значение nullptr
4853   Вызывает FWindowsPlatformMisc::CoUninitialize()
4854   Записывает в GNetworkMonitoringInitializedCOM значение false
4855   Завершает вызов без значения
4859 Объявляет — const ENetworkConnectionType InitialConnectionType = QueryNetworkConnectionTypeFromNLM();
4860 Записывает в GCachedNetworkConnectionType значение InitialConnectionType
4861 Вызывает SetNetworkConnectionStatus(NetworkConnectionTypeToStatus(InitialConnectionType))
4865 Вызывает FCoreDelegates::OnEnginePreExit.AddStatic(StopNetworkConnectionMonitoring)
```

<a id="sym-1205186"></a>

## FWindowsPlatformMisc::StopNetworkConnectionMonitoring

Source/Runtime/Core/Private/Windows/WindowsPlatformMisc.cpp, строка 4868 · function

```
void FWindowsPlatformMisc::StopNetworkConnectionMonitoring()
```

AST · строки 4868–4890

```
4872 Если (GNLMEventListener != nullptr)
4874   Вызывает GNLMEventListener->Unadvise()
4875   Вызывает GNLMEventListener->Release()
4876   Записывает в GNLMEventListener значение nullptr
4879 Если (GNetworkListManager != nullptr)
4881   Вызывает GNetworkListManager->Release()
4882   Записывает в GNetworkListManager значение nullptr
4885 Если (GNetworkMonitoringInitializedCOM)
4887   Вызывает FWindowsPlatformMisc::CoUninitialize()
4888   Записывает в GNetworkMonitoringInitializedCOM значение false
```

<a id="sym-1205187"></a>

## UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex

Source/Runtime/Core/Private/Windows/WindowsPlatformMutex.cpp, строка 13 · function

```
UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex(const FString & InName,FTimespan InTimeout)
```

AST с фрагментами · строки 13–57

```
16 Вызывает check(InName.Len() > 0)
17 Вызывает check(InName.Len() < MAX_PATH)
19 Вызывает check(InTimeout >= FTimespan::Zero())
20 Вызывает check(InTimeout.GetTotalMilliseconds() < (double)0x7FFFFFFE)
23 Объявляет — FString SanitizedName(InName);
24 Вызывает FGenericPlatformMisc::SanitizeSystemWideMutexName(SanitizedName)
26 Объявляет — TCHAR MutexName[MAX_PATH] = {};
27 Вызывает FCString::Strcpy(MutexName, *SanitizedName)
30 Записывает в Mutex значение CreateMutex(NULL, true, MutexName)
32 Если (Mutex != NULL && GetLastError() == ERROR_ALREADY_EXISTS)
35   Объявляет — bool bMutexOwned = false;
37   Если (InTimeout != FTimespan::Zero())
40     Объявляет — DWORD WaitResult = WaitForSingleObject(Mutex, FMath::TruncToInt((float)InTimeout.GetTotalMilliseconds()));
44     Если (WaitResult == WAIT_ABANDONED || WaitResult == WAIT_OBJECT_0)
46       Записывает в bMutexOwned значение true
50   Если (!bMutexOwned)
53     Вызывает CloseHandle(Mutex)
54     Записывает в Mutex значение NULL
```

<a id="sym-1205188"></a>

## UE::FWindowsSystemWideMutex::~FWindowsSystemWideMutex

Source/Runtime/Core/Private/Windows/WindowsPlatformMutex.cpp, строка 59 · function

```
UE::FWindowsSystemWideMutex::~FWindowsSystemWideMutex()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Release()
```

<a id="sym-1205189"></a>

## UE::FWindowsSystemWideMutex::IsValid

Source/Runtime/Core/Private/Windows/WindowsPlatformMutex.cpp, строка 64 · function

```
bool UE::FWindowsSystemWideMutex::IsValid() const
```

Результат определяет оператор != для левого операнда Mutex и правого операнда NULL.

AST · строки 64–67

```
66 Возвращает Mutex != NULL
```

<a id="sym-1205190"></a>

## UE::FWindowsSystemWideMutex::Release

Source/Runtime/Core/Private/Windows/WindowsPlatformMutex.cpp, строка 69 · function

```
void UE::FWindowsSystemWideMutex::Release()
```

AST · строки 69–79

```
71 Если (IsValid())
74   Вызывает ReleaseMutex(Mutex)
76   Вызывает CloseHandle(Mutex)
77   Записывает в Mutex значение NULL
```

<a id="sym-1205191"></a>

## VerifyWinResult

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 22 · function

```
void VerifyWinResult(BOOL bResult,const TCHAR * InMessage)
```

AST · строки 22–34

```
24 Если (!bResult)
26   Объявляет — TCHAR ErrorBuffer[ MAX_SPRINTF ];
27   Объявляет — uint32 Error = GetLastError();
28   Объявляет — const TCHAR* Buffer = FWindowsPlatformMisc::GetSystemErrorMessage(ErrorBuffer, MAX_SPRINTF, Error);
29   Объявляет — FString Message = FString::Printf(TEXT("FAILED (%s) with GetLastError() %d: %s!\n"), InMessage, Error, ErrorBuffer);
30   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Message)
31   Вызывает UE_LOGF(LogWindows, Fatal, "%ls", *Message)
33 Вызывает verify(bResult != 0)
```

<a id="sym-1205192"></a>

## FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 37 · function

```
FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe()
```

AST · строки 37–45

```
37 Инициализирует — : Pipe(INVALID_HANDLE_VALUE), bUseOverlapped(false), bIsServer(false), State(FPlatformNamedPipe::State_Uninitialized)
43 Вызывает FMemory::Memzero(Overlapped)
44 Вызывает LogInternals("(Constructor)")
```

<a id="sym-1205193"></a>

## FWindowsPlatformNamedPipe::~FWindowsPlatformNamedPipe

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 47 · function

```
FWindowsPlatformNamedPipe::~FWindowsPlatformNamedPipe()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1205194"></a>

## FWindowsPlatformNamedPipe::Create

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 51 · function

```
bool FWindowsPlatformNamedPipe::Create(const FString & PipeName,bool bAsServer,bool bAsync)
```

AST · строки 51–108

```
53 Вызывает check(State == State_Uninitialized)
54 Объявляет — FString& Name = *NamePtr;
56 Записывает в Name значение PipeName
57 Записывает в bIsServer значение bAsServer
58 Если (bAsServer)
60   Объявляет — uint32 OpenModeFlags = PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE;
61   Если (bAsync)
63     Обновляет OpenModeFlags операцией |= с FILE_FLAG_OVERLAPPED
66   Записывает в Pipe значение CreateNamedPipe(*Name, OpenModeFlags, PIPE_TYPE_BYTE | PIPE_WAIT, 1, 0, 0, 0, NULL)
68 Иначе
70   Объявляет — uint32 Flags = FILE_ATTRIBUTE_NORMAL;
71   Если (bAsync)
73     Обновляет Flags операцией |= с FILE_FLAG_OVERLAPPED
76   Записывает в Pipe значение CreateFile(*Name, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, Flags, NULL )
86 Объявляет — const bool bSuccess = Pipe != INVALID_HANDLE_VALUE;
87 Если (bSuccess)
89   Вызывает FMemory::Memzero(Overlapped)
91   Записывает в State значение bAsServer ? State_Created : State_ReadyForRW
93   Записывает в bUseOverlapped значение bAsync
94   Если (bAsync)
96     Записывает в Overlapped.hEvent значение CreateEventW(NULL, true, true, NULL)
97     Вызывает VerifyWinResult(Overlapped.hEvent != 0, TEXT("CreateEventW"))
100   Вызывает LogInternals("Create=Success")
102 Иначе
104   Вызывает LogInternals("Create=Fail")
107 Возвращает bSuccess
```

<a id="sym-1205195"></a>

## FWindowsPlatformNamedPipe::Destroy

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 110 · function

```
bool FWindowsPlatformNamedPipe::Destroy()
```

AST · строки 110–196

```
112 Объявляет — FString& Name = *NamePtr;
114 Объявляет — bool bFlushBuffers = false;
115 Объявляет — bool bDisconnect = true;
116 Выбор ветви — switch (State)
118   Ветка State_Created
119     Записывает в bFlushBuffers значение false
120     Записывает в bDisconnect значение false
121     Выходит из ближайшего цикла или switch — break;
123   Ветка State_ReadyForRW
125     Выходит из ближайшего цикла или switch — break;
127   Ветка State_WaitingForRW
129     Записывает в bFlushBuffers значение true
130     Выходит из ближайшего цикла или switch — break;
132   Ветка State_Uninitialized
134     Возвращает true
136   Ветка State_Connecting
138     Выходит из ближайшего цикла или switch — break;
140   Ветка State_ErrorPipeClosedUnexpectedly
141     Записывает в bFlushBuffers значение false
142     Записывает в bDisconnect значение false
143     Выходит из ближайшего цикла или switch — break;
145   Ветка default
147     Вызывает check(0)
148     Возвращает false
152 Если (bFlushBuffers)
154   Вызывает VerifyWinResult(FlushFileBuffers(Pipe), TEXT("Flushing File Buffers"))
157 Если (bDisconnect && bIsServer)
159   Вызывает VerifyWinResult(DisconnectNamedPipe(Pipe), TEXT("Disconnecting Named Pipe"))
162 Если (bUseOverlapped)
164   Выбор ветви — switch (WaitForSingleObject(Overlapped.hEvent, 0))
166     Ветка WAIT_TIMEOUT
167       Если (Windows::CancelIoEx(Pipe, &Overlapped))
169         Вызывает VerifyWinResult(WaitForSingleObject(Overlapped.hEvent, INFINITE) == WAIT_OBJECT_0, TEXT("Wait for Overlapped cancel"))
171       Иначе
173         Вызывает VerifyWinResult(GetLastError() == ERROR_NOT_FOUND, TEXT("CancelIoEx failed for an unexpected reason"))
175       Операция — [[fallthrough]];
176     Ветка WAIT_OBJECT_0
177       Вызывает VerifyWinResult(CloseHandle(Overlapped.hEvent), TEXT("Close Overlapped.hEvent"))
178       Выходит из ближайшего цикла или switch — break;
179     Ветка WAIT_FAILED
180     Ветка default
181       Вызывает VerifyWinResult(false, TEXT("Failed to wait for Overlapped.hEvent"))
182       Выходит из ближайшего цикла или switch — break;
185   Записывает в bUseOverlapped значение false
188 Вызывает VerifyWinResult(CloseHandle(Pipe), TEXT("Closing Handle"))
189 Записывает в Pipe значение INVALID_HANDLE_VALUE
190 Записывает в Name значение TEXT("")
192 Записывает в State значение State_Uninitialized
194 Вызывает LogInternals("Destroy")
195 Возвращает true
```

<a id="sym-1205196"></a>

## FWindowsPlatformNamedPipe::OpenConnection

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 198 · function

```
bool FWindowsPlatformNamedPipe::OpenConnection()
```

AST · строки 198–253

```
200 Вызывает check(bIsServer)
201 Вызывает check(State == State_Created)
204 Объявляет — uint32 Result = Windows::ConnectNamedPipe(Pipe, bUseOverlapped ? &Overlapped : nullptr);
205 Если (!bUseOverlapped)
207   Если (Result == 0)
209     Объявляет — uint32 LastError = GetLastError();
210     Если (LastError != ERROR_PIPE_CONNECTED)
212       Вызывает LogInternals("OpenConnection=SyncFail")
213       Вызывает VerifyWinResult(Result, TEXT("During OpenConnection()"))
214       Возвращает false
218   Вызывает LogInternals("OpenConnection=SyncSuccess")
219   Записывает в State значение State_ReadyForRW
220   Возвращает true
224 Если (!Result)
227   Объявляет — uint32 LastError = GetLastError();
228   Выбор ветви — switch (LastError)
230     Ветка ERROR_IO_PENDING
231       Записывает в State значение State_Connecting
232       Выходит из ближайшего цикла или switch — break;
234     Ветка ERROR_PIPE_CONNECTED
235       Записывает в State значение State_ReadyForRW
236       Выходит из ближайшего цикла или switch — break;
238     Ветка ERROR_BROKEN_PIPE
239     Ветка ERROR_NO_DATA
240     Ветка ERROR_PIPE_NOT_CONNECTED
241     Ветка ERROR_BAD_PIPE
242       Записывает в State значение State_ErrorPipeClosedUnexpectedly
243       Выходит из ближайшего цикла или switch — break;
245     Ветка default
246       Вызывает VerifyWinResult(false, TEXT("During OpenConnection()"))
247       Возвращает false
251 Вызывает LogInternals("OpenConnection=Pending")
252 Возвращает true
```

<a id="sym-1205197"></a>

## FWindowsPlatformNamedPipe::BlockForAsyncIO

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 255 · function

```
bool FWindowsPlatformNamedPipe::BlockForAsyncIO()
```

AST · строки 255–297

```
257 Объявляет — bool bTryAgain = false;
258 Тело цикла — do
260   Записывает в bTryAgain значение false
262   Вызывает FPlatformProcess::Sleep(.01f)
263   Если (!UpdateAsyncStatus())
265     Возвращает false
268   Выбор ветви — switch (State)
270     Ветка State_Uninitialized
271       Вызывает UE_LOGF(LogWindows, Fatal, "Need to Create() first!!\n")
272       Вызывает check(0)
273       Выходит из ближайшего цикла или switch — break;
275     Ветка State_Created
276     Ветка State_ReadyForRW
278       Возвращает true
280     Ветка State_Connecting
281     Ветка State_WaitingForRW
282       Вызывает check(bUseOverlapped)
283       Записывает в bTryAgain значение true
284       Выходит из ближайшего цикла или switch — break;
286     Ветка State_ErrorPipeClosedUnexpectedly
288     Ветка default
290       Вызывает check(0)
291       Выходит из ближайшего цикла или switch — break;
258 Условие продолжения — (bTryAgain)
296 Возвращает true
```

<a id="sym-1205198"></a>

## FWindowsPlatformNamedPipe::UpdateAsyncStatusAfterRW

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 299 · function

```
bool FWindowsPlatformNamedPipe::UpdateAsyncStatusAfterRW()
```

AST · строки 299–327

```
301 Вызывает check(bUseOverlapped)
302 Объявляет — uint32 LastError = GetLastError();
303 Выбор ветви — switch (LastError)
305   Ветка ERROR_IO_PENDING
307     Вызывает FPlatformProcess::Sleep(.01f)
308     Возвращает true
310   Ветка ERROR_NO_DATA
312     Записывает в State значение State_ErrorPipeClosedUnexpectedly
313     Вызывает LogInternals("UpdateAsyncStatusAfterRW=ERROR_NO_DATA")
314     Выходит из ближайшего цикла или switch — break;
316   Ветка ERROR_BROKEN_PIPE
317     Записывает в State значение State_ErrorPipeClosedUnexpectedly
318     Вызывает LogInternals("UpdateAsyncStatusAfterRW=ERROR_BROKEN_PIPE")
319     Выходит из ближайшего цикла или switch — break;
321   Ветка default
322     Вызывает VerifyWinResult(false, TEXT("During UpdateAsyncStatusAfterRW()"))
323     Выходит из ближайшего цикла или switch — break;
326 Возвращает false
```

<a id="sym-1205199"></a>

## FWindowsPlatformNamedPipe::IsReadyForRW

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 329 · function

```
bool FWindowsPlatformNamedPipe::IsReadyForRW() const
```

AST · строки 329–332

```
331 Возвращает (State == State_ReadyForRW)
```

<a id="sym-1205200"></a>

## FWindowsPlatformNamedPipe::UpdateAsyncStatus

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 334 · function

```
bool FWindowsPlatformNamedPipe::UpdateAsyncStatus()
```

AST · строки 334–389

```
336 Выбор ветви — switch (State)
338   Ветка State_Connecting
339   Ветка State_WaitingForRW
341     Вызывает check(bUseOverlapped)
344     Объявляет — Windows::DWORD Unused = 0;
345     Объявляет — Windows::BOOL Result = Windows::GetOverlappedResult(Pipe, &Overlapped, &Unused, false);
346     Если (Result)
349       Записывает в State значение State_ReadyForRW
350       Вызывает LogInternals("UpdateAsyncStatus=ReadyForRW")
352     Иначе
354       Объявляет — uint32 LastError = GetLastError();
355       Выбор ветви — switch (LastError)
357         Ветка ERROR_IO_INCOMPLETE
358           Выходит из ближайшего цикла или switch — break;
360         Ветка ERROR_BROKEN_PIPE
361           Записывает в State значение State_ErrorPipeClosedUnexpectedly
362           Вызывает LogInternals("UpdateAsyncStatus=ErrorPipeClosedUnexpectedly")
363           Возвращает false
365         Ветка default
366           Вызывает VerifyWinResult(false, TEXT("During UpdateAsyncStatus()"))
367           Выходит из ближайшего цикла или switch — break;
371     Выходит из ближайшего цикла или switch — break;
373   Ветка State_ReadyForRW
374   Ветка State_Created
376     Выходит из ближайшего цикла или switch — break;
378   Ветка State_Uninitialized
379   Ветка State_ErrorPipeClosedUnexpectedly
380     Возвращает false
382   Ветка default
384     Вызывает check(0)
385     Выходит из ближайшего цикла или switch — break;
388 Возвращает true
```

<a id="sym-1205201"></a>

## FWindowsPlatformNamedPipe::WriteBytes

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 391 · function

```
bool FWindowsPlatformNamedPipe::WriteBytes(int32 NumBytes,const void * Data)
```

AST · строки 391–471

```
393 Вызывает check(NumBytes > 0)
394 Вызывает check(Data)
396 Выбор ветви — switch (State)
398   Ветка State_Created
399     Вызывает UE_LOGF(LogWindows, Fatal, "Need to OpenConnection() first!!\n")
400     Вызывает check(0)
401     Выходит из ближайшего цикла или switch — break;
403   Ветка State_ReadyForRW
405     Выходит из ближайшего цикла или switch — break;
407   Ветка State_Uninitialized
408     Вызывает UE_LOGF(LogWindows, Fatal, "Need to Create() first!!\n")
409     Вызывает check(0)
410     Выходит из ближайшего цикла или switch — break;
412   Ветка State_WaitingForRW
413   Ветка State_Connecting
415     Вызывает check(0)
416     Выходит из ближайшего цикла или switch — break;
418   Ветка State_ErrorPipeClosedUnexpectedly
419     Возвращает false
421   Ветка default
423     Вызывает check(0)
424     Выходит из ближайшего цикла или switch — break;
429 Объявляет — uint64 WrittenBytes = 0;
430 Объявляет — Windows::LPDWORD WrittenBytesPtr = bUseOverlapped ? nullptr : (Windows::LPDWORD)&WrittenBytes;
431 Объявляет — BOOL Result = Windows::WriteFile(Pipe, Data, NumBytes, WrittenBytesPtr, bUseOverlapped ? &Overlapped : nullptr);
432 Если (!bUseOverlapped)
435   Если (!Result)
437     Объявляет — uint32 LastError = GetLastError();
438     Выбор ветви — switch (LastError)
440       Ветка ERROR_BROKEN_PIPE
441       Ветка ERROR_NO_DATA
442         Записывает в State значение State_ErrorPipeClosedUnexpectedly
443         Вызывает LogInternals("WriteBytes=ErrorPipeClosedUnexpectedly")
444         Выходит из ближайшего цикла или switch — break;
446       Ветка default
447         Вызывает VerifyWinResult(0, TEXT("During WriteBytes()"))
448         Выходит из ближайшего цикла или switch — break;
452   Возвращает (Result && WrittenBytes == NumBytes)
455 Если (Result)
458   Записывает в State значение State_ReadyForRW
459   Вызывает LogInternals("WriteBytes=State_ReadyForRW")
460   Возвращает true
463 Если (!UpdateAsyncStatusAfterRW())
465   Возвращает false
468 Записывает в State значение State_WaitingForRW
469 Вызывает LogInternals("WriteBytes=State_WaitingForRW")
470 Возвращает UpdateAsyncStatus()
```

<a id="sym-1205202"></a>

## FWindowsPlatformNamedPipe::ReadBytes

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 473 · function

```
bool FWindowsPlatformNamedPipe::ReadBytes(int32 NumBytes,void * OutData)
```

AST · строки 473–552

```
475 Вызывает check(NumBytes > 0)
476 Выбор ветви — switch (State)
478   Ветка State_Created
479     Вызывает UE_LOGF(LogWindows, Fatal, "Need to OpenConnection() first!!\n")
480     Вызывает check(0)
481     Выходит из ближайшего цикла или switch — break;
483   Ветка State_ReadyForRW
485     Выходит из ближайшего цикла или switch — break;
487   Ветка State_Uninitialized
488     Вызывает UE_LOGF(LogWindows, Fatal, "Need to Create() first!!\n")
489     Вызывает check(0)
490     Выходит из ближайшего цикла или switch — break;
492   Ветка State_WaitingForRW
493   Ветка State_Connecting
495     Вызывает check(0)
496     Выходит из ближайшего цикла или switch — break;
498   Ветка State_ErrorPipeClosedUnexpectedly
499     Возвращает false
501   Ветка default
503     Вызывает check(0)
504     Выходит из ближайшего цикла или switch — break;
510 Объявляет — Windows::DWORD ReadBytes = 0;
511 Объявляет — Windows::LPDWORD ReadBytesPtr = bUseOverlapped ? nullptr : &ReadBytes;
512 Объявляет — BOOL Result = Windows::ReadFile(Pipe, OutData, NumBytes, ReadBytesPtr, bUseOverlapped ? &Overlapped : nullptr);
513 Если (!bUseOverlapped)
516   Если (!Result)
518     Объявляет — uint32 LastError = GetLastError();
519     Выбор ветви — switch (LastError)
521       Ветка ERROR_BROKEN_PIPE
522       Ветка ERROR_PIPE_NOT_CONNECTED
523         Записывает в State значение State_ErrorPipeClosedUnexpectedly
524         Вызывает LogInternals("ReadBytes=ErrorPipeClosedUnexpectedly")
525         Выходит из ближайшего цикла или switch — break;
527       Ветка default
528         Вызывает VerifyWinResult(0, TEXT("During ReadBytes()"))
529         Выходит из ближайшего цикла или switch — break;
533   Возвращает (Result && NumBytes == ReadBytes)
536 Если (Result)
539   Записывает в State значение State_ReadyForRW
540   Вызывает LogInternals("ReadBytes=ReadyForRW")
541   Возвращает true
544 Если (!UpdateAsyncStatusAfterRW())
546   Возвращает false
549 Записывает в State значение State_WaitingForRW
550 Вызывает LogInternals("ReadBytes=WaitingForRW")
551 Возвращает UpdateAsyncStatus()
```

<a id="sym-1205203"></a>

## FWindowsPlatformNamedPipe::IsCreated

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 554 · function

```
bool FWindowsPlatformNamedPipe::IsCreated() const
```

AST · строки 554–575

```
556 Выбор ветви — switch (State)
558   Ветка State_Created
559   Ветка State_ReadyForRW
560   Ветка State_WaitingForRW
561   Ветка State_Connecting
562     Возвращает true
564   Ветка State_Uninitialized
565   Ветка State_ErrorPipeClosedUnexpectedly
566     Выходит из ближайшего цикла или switch — break;
568   Ветка default
570     Вызывает check(0)
571     Выходит из ближайшего цикла или switch — break;
574 Возвращает false
```

<a id="sym-1205204"></a>

## FWindowsPlatformNamedPipe::HasFailed

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 577 · function

```
bool FWindowsPlatformNamedPipe::HasFailed() const
```

AST · строки 577–589

```
579 Выбор ветви — switch (State)
581   Ветка State_ErrorPipeClosedUnexpectedly
582     Возвращает true
584   Ветка default
585     Выходит из ближайшего цикла или switch — break;
588 Возвращает false
```

<a id="sym-1205205"></a>

## FWindowsPlatformNamedPipe::LogInternals

Source/Runtime/Core/Private/Windows/WindowsPlatformNamedPipe.cpp, строка 591 · function

```
void FWindowsPlatformNamedPipe::LogInternals(const char * Context) const
```

AST · строки 591–607

```
593 Если (CVarWindowsLogNamedPipeEvents.GetValueOnAnyThread())
595   Вызывает UE_LOGF(LogWindows, Log, "[%s] Name=%ls Pipe=0x%llX Overlapped=%llX:%llX:%llX:%llX bUseOverlapped=%d bIsServer=%d State=%d", Context, NamePtr ? **NamePtr : TEXT("[Unknown]"), (unsigned long long)Pipe, Overlapped.Internal, Overlapped.InternalHigh, (unsigned long long)Overlapped.Pointer, (unsigned long long)Overlapped.hEvent, (int32)bUseOverlapped, (int32)bIsServer, (int32)State)
```

<a id="sym-1205206"></a>

## FWindowsPlatformOutputDevices::GetEventLog

Source/Runtime/Core/Private/Windows/WindowsPlatformOutputDevices.cpp, строка 36 · function

```
class:FOutputDevice * FWindowsPlatformOutputDevices::GetEventLog()
```

AST · строки 36–44

```
38 Ветка препроцессора — #if WANTS_WINDOWS_EVENT_LOGGING
39   Объявляет — static FWindowsEventLogOutputDevice Singleton;
40   Возвращает &Singleton
41   Ветка препроцессора — #else // no event logging
42     Возвращает NULL
```

<a id="sym-1205207"></a>

## FWindowsPlatformOutputDevices::GetError

Source/Runtime/Core/Private/Windows/WindowsPlatformOutputDevices.cpp, строка 46 · function

```
FOutputDeviceError * FWindowsPlatformOutputDevices::GetError()
```

AST · строки 46–50

```
48 Объявляет — static FWindowsErrorOutputDevice Singleton;
49 Возвращает &Singleton
```

<a id="sym-1205208"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::FPerfCountersThread

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 62 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::FPerfCountersThread(float SampleIntervalInSeconds)
```

AST · строки 62–67

```
63 Инициализирует — : SampleIntervalInSeconds(SampleIntervalInSeconds)
65 Записывает в Thread значение FRunnableThread::Create(this, TEXT("PerfCountersThread"), 512 * 1024, TPri_AboveNormal)
66 Вызывает check(Thread)
```

<a id="sym-1205209"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::~FPerfCountersThread

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 69 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::~FPerfCountersThread()
```

AST · строки 69–74

```
71 Записывает в bContinue значение false
72 Операция — delete Thread
73 Записывает в Thread значение nullptr
```

<a id="sym-1205210"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 84 · function

```
uint32 WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run()
```

AST · строки 84–165

```
86 Объявляет — FCounter Counters[] = { { L"\\Processor(_Total)\\% Processor Time", [](double Value) { TRACE_COUNTER_SET(System_CPU_Usage, Value); } }, { L"\\Process(_Total)\\Thread Count", [](double Value) { TRACE_COUNTER_SET(System_Thread_Count, (int64)Value); } }, { L"\\Memory\\Demand Zero Faults/sec", [](double Value) { TRACE_COUNTER_SET(System_DemandZeroPageFaults, Value); } }, { L"\\Memory\\Free & Zero Page List Bytes", [](double Value) { TRACE_COUNTER_SET(Memory_FreeAndZeroPageList, (int64)Value); } }, { L"\\Network Interface(*)\\Bytes Received/sec", [](double Value) { TRACE_COUNTER_SET(System_Network_Received, (int64)Value); } }, { L"\\Network Interface(*)\\Bytes Sent/sec", [](double Value) { TRACE_COUNTER_SET(System_Network_Sent, (int64)Value); } }, { L"\\GPU Engine(*)\\Utilization Percentage", [](double Value) { TRACE_COUNTER_SET(System_GPU_Usage, Value); } }, { L"\\GPU Adapter Memory(*)\\Dedicated Usage", [](double Value) { TRACE_COUNTER_SET(Memory_UsedDedicatedVRAM, (int64)Value); } }, { L"\\Process(ShaderCompileWorker*)\\Page File Bytes", [](double Value) { TRACE_COUNTER_SET(Memory_UsedVirtualShaderCompilation, (int64)Value); } }, { L"\\Process(ShaderCompileWorker*)\\Private Bytes", [](double Value) { TRACE_COUNTER_SET(Memory_PrivateBytesShaderCompilation, (int64)Value); } }, };
100 Объявляет — PDH_HQUERY PdhQueryHandle = nullptr;
101 Вызывает PdhOpenQuery(NULL, 0, &PdhQueryHandle)
103 Перебор — for (FCounter& Counter : Counters)
105   Вызывает PdhAddCounter(PdhQueryHandle, Counter.Name, 0, &Counter.Handle)
108 Объявляет — DWORD CurrentBufferSize = 0;
109 Объявляет — PDH_FMT_COUNTERVALUE_ITEM* Buffer = nullptr;
110 Объявляет — const float SampleInterval = this->SampleIntervalInSeconds;
112 Цикл с условием — while (bContinue)
114   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCountersStatsThread::Tick)
116   Вызывает FPlatformProcess::SleepNoStats(SampleInterval)
118   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
119   Вызывает TRACE_COUNTER_SET(Memory_TotalPhysical, Stats.TotalPhysical)
120   Вызывает TRACE_COUNTER_SET(Memory_TotalVirtual, Stats.TotalVirtual)
121   Вызывает TRACE_COUNTER_SET(Memory_UsedPhysical, Stats.UsedPhysical)
122   Вызывает TRACE_COUNTER_SET(Memory_UsedVirtual, Stats.UsedVirtual)
123   Вызывает TRACE_COUNTER_SET(Memory_AvailablePhysical, Stats.AvailablePhysical)
124   Вызывает TRACE_COUNTER_SET(Memory_AvailableVirtual, Stats.AvailableVirtual)
126   Вызывает PdhCollectQueryData(PdhQueryHandle)
128   Перебор — for (FCounter& Counter : Counters)
130     Объявляет — DWORD ItemCount = 0;
131     Объявляет — DWORD RequiredBufferSize = 0;
133     Объявляет — PDH_STATUS PdhStatus = PdhGetFormattedCounterArray(Counter.Handle, PDH_FMT_DOUBLE, &RequiredBufferSize, &ItemCount, nullptr);
134     Если (PDH_MORE_DATA == PdhStatus)
136       Если (Buffer == nullptr || RequiredBufferSize > CurrentBufferSize)
138         Записывает в Buffer значение (PDH_FMT_COUNTERVALUE_ITEM*)FMemory::Realloc(Buffer, RequiredBufferSize)
139         Записывает в CurrentBufferSize значение RequiredBufferSize
142       Если (Buffer)
144         Записывает в PdhStatus значение PdhGetFormattedCounterArray(Counter.Handle, PDH_FMT_DOUBLE, &RequiredBufferSize, &ItemCount, Buffer)
145         Если (ERROR_SUCCESS == PdhStatus)
147           Объявляет — double doubleValue = 0;
149           Цикл — for (DWORD Index = 0; Index < ItemCount; ++Index)
151             Обновляет doubleValue операцией += с Buffer[Index].FmtValue.doubleValue
154           Вызывает Counter.Setter(doubleValue)
161 Вызывает FMemory::Free(Buffer)
162 Вызывает PdhCloseQuery(PdhQueryHandle)
164 Возвращает 0
```

<a id="sym-1205211"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50102

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 88 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50102()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Вызывает TRACE_COUNTER_SET(System_CPU_Usage, Value)
```

<a id="sym-1205212"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50202

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 89 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50202()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Вызывает TRACE_COUNTER_SET(System_Thread_Count, (int64)Value)
```

<a id="sym-1205213"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50302

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 90 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50302()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Вызывает TRACE_COUNTER_SET(System_DemandZeroPageFaults, Value)
```

<a id="sym-1205214"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50402

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 91 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50402()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Вызывает TRACE_COUNTER_SET(Memory_FreeAndZeroPageList, (int64)Value)
```

<a id="sym-1205215"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50502

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 92 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50502()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Вызывает TRACE_COUNTER_SET(System_Network_Received, (int64)Value)
```

<a id="sym-1205216"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50602

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 93 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50602()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Вызывает TRACE_COUNTER_SET(System_Network_Sent, (int64)Value)
```

<a id="sym-1205217"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50702

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 94 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50702()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Вызывает TRACE_COUNTER_SET(System_GPU_Usage, Value)
```

<a id="sym-1205218"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50802

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 95 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50802()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Вызывает TRACE_COUNTER_SET(Memory_UsedDedicatedVRAM, (int64)Value)
```

<a id="sym-1205219"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50902

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 96 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50902()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Вызывает TRACE_COUNTER_SET(Memory_UsedVirtualShaderCompilation, (int64)Value)
```

<a id="sym-1205220"></a>

## WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50a02

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 97 · function

```
WindowsPlatformPerfCountersImpl::FPerfCountersThread::Run::__anon9a7be6d50a02()
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Вызывает TRACE_COUNTER_SET(Memory_PrivateBytesShaderCompilation, (int64)Value)
```

<a id="sym-1205221"></a>

## FWindowsPlatformPerfCounters::Init

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 176 · function

```
void FWindowsPlatformPerfCounters::Init()
```

AST · строки 176–191

```
178 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
179   Объявляет — using namespace WindowsPlatformPerfCountersImpl;
180   Если (PerfCountersThread == nullptr && FParse::Param(FCommandLine::Get(), TEXT("perfcounters")))
182     Объявляет — float SampleInterval = 0;
183     Вызывает FParse::Value(FCommandLine::Get(), TEXT("perfcountersinterval="), SampleInterval)
184     Если (SampleInterval <= 0)
186       Записывает в SampleInterval значение 0.25f
188     Записывает в PerfCountersThread значение new FPerfCountersThread(SampleInterval)
```

<a id="sym-1205222"></a>

## FWindowsPlatformPerfCounters::Shutdown

Source/Runtime/Core/Private/Windows/WindowsPlatformPerfCounters.cpp, строка 193 · function

```
void FWindowsPlatformPerfCounters::Shutdown()
```

AST · строки 193–201

```
195 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
196   Объявляет — using namespace WindowsPlatformPerfCountersImpl;
198   Операция — delete PerfCountersThread
199   Записывает в PerfCountersThread значение nullptr
```

<a id="sym-1205223"></a>

## WindowsPlatformProcess::ReleaseNamedMutex

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 71 · function

```
void WindowsPlatformProcess::ReleaseNamedMutex(void)
```

AST · строки 71–78

```
73 Если (GNamedMutex)
75   Вызывает ReleaseMutex(GNamedMutex)
76   Записывает в GNamedMutex значение NULL
```

<a id="sym-1205224"></a>

## WindowsPlatformProcess::MakeNamedMutex

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 80 · function

```
bool WindowsPlatformProcess::MakeNamedMutex(const TCHAR * CmdLine)
```

AST · строки 80–104

```
82 Объявляет — bool bIsFirstInstance = false;
84 Объявляет — TCHAR MutexName[MAX_SPRINTF] = TEXT("");
86 Вызывает FCString::Strncpy(MutexName, TEXT("UnrealEngine4"), MAX_SPRINTF)
88 Записывает в GNamedMutex значение CreateMutex(NULL, true, MutexName)
90 Если (GNamedMutex && GetLastError() != ERROR_ALREADY_EXISTS && !FParse::Param(CmdLine, TEXT("NEVERFIRST")))
93   Записывает в bIsFirstInstance значение true
95 Иначе
98   Вызывает ReleaseNamedMutex()
100   Записывает в bIsFirstInstance значение false
103 Возвращает (bIsFirstInstance)
```

<a id="sym-1205225"></a>

## VerifyHandleIsInheritable

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 116 · function

```
void * VerifyHandleIsInheritable(void * Handle,const ANSICHAR * Label)
```

AST · строки 116–132

```
118 Если (!Handle)
120   Возвращает nullptr
123 Объявляет — DWORD Flags = 0;
124 Вызывает ensure(GetHandleInformation(HANDLE(Handle), &Flags))
125 Если (!(Flags & HANDLE_FLAG_INHERIT))
127   Вызывает UE_LOGF(LogWindows, Error, "%s passed to CreateProc is not inheritable.", Label)
128   Возвращает nullptr
131 Возвращает Handle
```

<a id="sym-1205226"></a>

## FWindowsPlatformProcess::SetProcessAffinity

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 135 · function

```
bool FWindowsPlatformProcess::SetProcessAffinity(uint32 NumCoresForAffinity,bool bPhysicalCoresOnly)
```

AST · строки 135–198

```
137 Если (NumCoresForAffinity == 0)
139   Возвращает false
142 Объявляет — DWORD_PTR AffinityMask = 0;
143 Если (!bPhysicalCoresOnly)
145   Если (NumCoresForAffinity > 64)
147     Вызывает UE_LOGF(LogWindows, Warning, "Requested process affinity to %d logical cores but the maximum affinity is 64 cores. Will use 64.", NumCoresForAffinity)
148     Записывает в NumCoresForAffinity значение 64
151   Если (NumCoresForAffinity == 64)
153     Записывает в AffinityMask значение 0xFFFFFFFFFFFFFFFF
155   Иначе
157     Записывает в AffinityMask значение (((DWORD_PTR)1) << NumCoresForAffinity) - 1
160 Иначе
162   Если (NumCoresForAffinity > 32)
164     Вызывает UE_LOGF(LogWindows, Warning, "Requested process affinity to %d physical cores but the maximum affinity is 32 cores. Will use 32.", NumCoresForAffinity)
165     Записывает в NumCoresForAffinity значение 32
170   Объявляет — constexpr DWORD_PTR PhysicalMask = 0x5555555555555555;
172   Если (NumCoresForAffinity == 32)
174     Записывает в AffinityMask значение PhysicalMask
176   Иначе
178     Записывает в AffinityMask значение (((DWORD_PTR)1) << (NumCoresForAffinity * 2)) - 1
179     Обновляет AffinityMask операцией &= с PhysicalMask
184 Если (!SetProcessAffinityMask(GetCurrentProcess(), AffinityMask))
186   Объявляет — DWORD LastError = GetLastError();
187   Объявляет — TCHAR ErrorMsg[1024];
188   Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, 1024, LastError)
189   Вызывает UE_LOGF(LogWindows, Error, "Failed to set process affinity, process may run on all available logical cores. Error: %d [%ls]", LastError, ErrorMsg)
191 Иначе
193   Вызывает UE_LOGF(LogWindows, Log, "Successfully set process affinity, process will only use %d cores", NumCoresForAffinity)
194   Записывает в bCustomProcessAffinity значение true
197 Возвращает bCustomProcessAffinity
```

<a id="sym-1205227"></a>

## FWindowsPlatformProcess::IsProcessAffinitySet

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 200 · function

```
bool FWindowsPlatformProcess::IsProcessAffinitySet()
```

AST · строки 200–203

```
202 Возвращает bCustomProcessAffinity
```

<a id="sym-1205228"></a>

## FWindowsPlatformProcess::AddDllDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 205 · function

```
void FWindowsPlatformProcess::AddDllDirectory(const TCHAR * Directory)
```

AST · строки 205–227

```
207 Объявляет — FString NormalizedDirectory = FPaths::ConvertRelativePathToFull(Directory);
208 Вызывает FPaths::NormalizeDirectoryName(NormalizedDirectory)
209 Вызывает FPaths::MakePlatformFilename(NormalizedDirectory)
211 Если (DllDirectories.Find(NormalizedDirectory) == INDEX_NONE)
213   Вызывает DllDirectories.Add(NormalizedDirectory)
217   Объявляет — TArray<FString> FoundDllFileNames;
218   Вызывает IPlatformFile::GetPlatformPhysical().FindFiles(FoundDllFileNames, *NormalizedDirectory, TEXT(".dll"))
219   Перебор — for (FString& DllPath : FoundDllFileNames)
221     Объявляет — TArray<FString>& Paths = SearchPathDllCache.FindOrAdd(FName(FPathViews::GetCleanFilename(DllPath)));
222     Вызывает FPaths::NormalizeDirectoryName(DllPath)
223     Вызывает Paths.Add(DllPath)
```

<a id="sym-1205229"></a>

## FWindowsPlatformProcess::GetDllDirectories

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 229 · function

```
void FWindowsPlatformProcess::GetDllDirectories(TArray<FString> & OutDllDirectories)
```

Выполняет присваивание OutDllDirectories из DllDirectories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в OutDllDirectories значение DllDirectories
```

<a id="sym-1205230"></a>

## FWindowsPlatformProcess::GetDllHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 234 · function

```
void * FWindowsPlatformProcess::GetDllHandle(const TCHAR * FileName)
```

AST · строки 234–280

```
236 Вызывает check(FileName)
242 Объявляет — TArray<FString, TInlineAllocator<16>> SearchPaths;
243 Вызывает SearchPaths.Reserve(1 + ((DllDirectoryStack.Num() > 0) ? 1 : 0) + DllDirectories.Num())
244 Вызывает SearchPaths.Add(FPlatformProcess::GetModulesDirectory())
245 Если (DllDirectoryStack.Num() > 0)
247   Вызывает SearchPaths.Add(DllDirectoryStack.Top())
249 Цикл — for(int32 Idx = 0; Idx < DllDirectories.Num(); Idx++)
251   Вызывает SearchPaths.Add(DllDirectories[Idx])
255 Объявляет — static const bool CMDLINE_dllerrors = FParse::Param(::GetCommandLineW(), TEXT("dllerrors"));
256 Объявляет — static const bool CMDLINE_unattended = FParse::Param(::GetCommandLineW(), TEXT("unattended"));
258 Объявляет — DWORD ErrorMode = 0;
259 Если (!CMDLINE_dllerrors)
261   Обновляет ErrorMode операцией |= с SEM_NOOPENFILEERRORBOX
262   Если (CMDLINE_unattended)
264     Обновляет ErrorMode операцией |= с SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX
268 Объявляет — DWORD PrevErrorMode = 0;
269 Объявляет — const BOOL bHavePrevErrorMode = ::SetThreadErrorMode(ErrorMode, &PrevErrorMode);
272 Объявляет — void* Handle = LoadLibraryWithSearchPaths(FileName, SearchPaths);
274 Если (bHavePrevErrorMode)
276   Вызывает ::SetThreadErrorMode(PrevErrorMode, NULL)
279 Возвращает Handle
```

<a id="sym-1205231"></a>

## FWindowsPlatformProcess::FreeDllHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 282 · function

```
void FWindowsPlatformProcess::FreeDllHandle(void * DllHandle)
```

AST · строки 282–286

```
285 Вызывает ::FreeLibrary((HMODULE)DllHandle)
```

<a id="sym-1205232"></a>

## FWindowsPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 288 · function

```
FString FWindowsPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

AST · строки 288–302

```
290 Объявляет — FString PlatformName = GetBinariesSubdirectory();
291 Объявляет — FString ExecutablePath = FPaths::EngineDir() / FString::Printf(TEXT("Binaries/%s/%s"), *PlatformName, *AppName);
292 Вызывает FPaths::MakePlatformFilename(ExecutablePath)
294 Если (BuildConfiguration != EBuildConfiguration::Development)
296   Обновляет ExecutablePath операцией += с FString::Printf(TEXT("-%s-%s"), *PlatformName, LexToString(BuildConfiguration))
299 Обновляет ExecutablePath операцией += с TEXT(".exe")
301 Возвращает ExecutablePath
```

<a id="sym-1205233"></a>

## FWindowsPlatformProcess::GetArchitectureSuffix

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 304 · function

```
const TCHAR * FWindowsPlatformProcess::GetArchitectureSuffix()
```

AST · строки 304–313

```
306 Ветка препроцессора — #if PLATFORM_WINDOWS_ARM64EC
307   Возвращает TEXT("arm64ec")
308   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
309     Возвращает TEXT("arm64")
310     Ветка препроцессора — #else
311       Возвращает nullptr
```

<a id="sym-1205234"></a>

## FWindowsPlatformProcess::GetDllExport

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 315 · function

```
void * FWindowsPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

AST · строки 315–320

```
317 Вызывает check(DllHandle)
318 Вызывает check(ProcName)
319 Возвращает (void*)::GetProcAddress( (HMODULE)DllHandle, TCHAR_TO_ANSI(ProcName) )
```

<a id="sym-1205235"></a>

## FWindowsPlatformProcess::PushDllDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 322 · function

```
void FWindowsPlatformProcess::PushDllDirectory(const TCHAR * Directory)
```

AST · строки 322–328

```
325 Вызывает ::SetDllDirectory(Directory)
327 Вызывает DllDirectoryStack.Push(Directory)
```

<a id="sym-1205236"></a>

## FWindowsPlatformProcess::PopDllDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 330 · function

```
void FWindowsPlatformProcess::PopDllDirectory(const TCHAR * Directory)
```

AST · строки 330–348

```
333 Вызывает ensureMsgf(DllDirectoryStack.Num() > 0, TEXT("Tried to PopDllDirectory too many times"))
335 Вызывает checkf(DllDirectoryStack.Top() == Directory, TEXT("There was a PushDllDirectory/PopDllDirectory mismatch (Popped %s, which didn't match %s)"), *DllDirectoryStack.Top(), Directory)
337 Вызывает DllDirectoryStack.Pop()
340 Если (DllDirectoryStack.Num() > 0)
342   Вызывает ::SetDllDirectory(*DllDirectoryStack.Top())
344 Иначе
346   Вызывает ::SetDllDirectory(TEXT(""))
```

<a id="sym-1205237"></a>

## LaunchWebURL

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 350 · function

```
void LaunchWebURL(const FString & URLParams,FString * Error)
```

AST · строки 350–446

```
352 Вызывает UE_LOGF(LogWindows, Log, "LaunchURL %ls", *URLParams)
354 Объявляет — FString BrowserOpenCommand;
355 Вызывает BrowserOpenCommand.GetCharArray().SetNumUninitialized(MAX_PATH)
358 Объявляет — bool bRetry = true;
359 Цикл — for (;;)
362   Объявляет — DWORD Size = BrowserOpenCommand.GetCharArray().Num();
363   Объявляет — HRESULT hResult = AssocQueryString(ASSOCF_NOTRUNCATE | ASSOCF_IS_PROTOCOL, ASSOCSTR_COMMAND, TEXT("http"), TEXT("open"), BrowserOpenCommand.GetCharArray().GetData(), &Size);
366   Если (hResult == E_POINTER || hResult == S_FALSE || hResult == HRESULT_FROM_WIN32(ERROR_MORE_DATA))
368     Если (bRetry && Size <= (DWORD)MIN_int32)
370       Записывает в bRetry значение false
371       Вызывает BrowserOpenCommand.GetCharArray().SetNum((int32)Size)
372       Переходит к следующей итерации — continue;
377   Если (hResult != S_OK)
379     Записывает в Size значение 0
383   Вызывает BrowserOpenCommand.GetCharArray().SetNum((int32)Size)
384   Выходит из ближайшего цикла или switch — break;
389 Если (!BrowserOpenCommand.IsEmpty())
391   Объявляет — FString ExePath, ExeArgs;
399   Объявляет — const int32 FirstQuote = BrowserOpenCommand.Find(TEXT("\""));
400   Если (FirstQuote != INDEX_NONE)
402     Объявляет — const int32 SecondQuote = BrowserOpenCommand.Find(TEXT("\""), ESearchCase::IgnoreCase, ESearchDir::FromStart, FirstQuote + 1);
403     Если (SecondQuote != INDEX_NONE)
405       Записывает в ExePath значение BrowserOpenCommand.Mid(FirstQuote + 1, (SecondQuote - 1) - FirstQuote)
406       Записывает в ExeArgs значение BrowserOpenCommand.Mid(SecondQuote + 1)
411   Если (!ExePath.IsEmpty())
413     Если (ExeArgs.ReplaceInline(TEXT("%1"), *URLParams) == 0)
417       Вызывает ExeArgs.Append(TEXT(" \"") + URLParams + TEXT("\""))
421     Если (FPlatformProcess::CreateProc(*ExePath, *ExeArgs, true, false, false, NULL, 0, NULL, NULL).IsValid())
424       Завершает вызов без значения
426     Иначе
428       Если (Error)
430         Записывает в *Error значение NSLOCTEXT("Core", "UrlFailed", "Failed launching URL").ToString()
438 Если (URLParams.StartsWith(TEXT("http://")) || URLParams.StartsWith(TEXT("https://")))
440   Объявляет — const HINSTANCE Code = ::ShellExecuteW(NULL, TEXT("open"), *URLParams, NULL, NULL, SW_SHOWNORMAL);
441   Если (Error)
443     Записывает в *Error значение ((PTRINT)Code <= 32) ? NSLOCTEXT("Core", "UrlFailed", "Failed launching URL").ToString() : TEXT("")
```

<a id="sym-1205238"></a>

## LaunchDefaultHandlerForURL

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 448 · function

```
void LaunchDefaultHandlerForURL(const TCHAR * URL,FString * Error)
```

AST · строки 448–456

```
451 Объявляет — const HINSTANCE Code = ::ShellExecuteW(NULL, TEXT("open"), URL, NULL, NULL, SW_SHOWNORMAL);
452 Если (Error)
454   Записывает в *Error значение ((PTRINT)Code <= 32) ? NSLOCTEXT("Core", "UrlFailed", "Failed launching URL").ToString() : TEXT("")
```

<a id="sym-1205239"></a>

## FWindowsPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 458 · function

```
bool FWindowsPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

Результат определяет оператор != для левого операнда URL и правого операнда nullptr.

AST · строки 458–461

```
460 Возвращает URL != nullptr
```

<a id="sym-1205240"></a>

## FWindowsPlatformProcess::LaunchURL

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 463 · function

```
void FWindowsPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST · строки 463–475

```
465 Вызывает check(URL)
467 Если (LaunchURLOverrideDelegate.IsBound())
469   Вызывает LaunchURLOverrideDelegate.Execute(URL)
471 Иначе
473   Вызывает LaunchURLInternal(URL, Parms, Error)
```

<a id="sym-1205241"></a>

## FWindowsPlatformProcess::LaunchURLInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 477 · function

```
void FWindowsPlatformProcess::LaunchURLInternal(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST · строки 477–509

```
479 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
481   Если (Error)
483     Записывает в *Error значение TEXT("LaunchURL cancelled by delegate")
486 Иначе
489   Если (Error)
491     Записывает в *Error значение TEXT("")
494   Если (FCoreDelegates::LaunchCustomHandlerForURL.IsBound())
496     Вызывает FCoreDelegates::LaunchCustomHandlerForURL.Execute(URL, Error)
499   Иначе
499     Если (FString SchemeName; FParse::SchemeNameFromURI(URL, SchemeName) && SchemeName.Len() > 1 && SchemeName != TEXT("http") && SchemeName != TEXT("https"))
501       Вызывает LaunchDefaultHandlerForURL(URL, Error)
503     Иначе
505       Объявляет — FString URLParams = FString::Printf(TEXT("%s %s"), URL, Parms ? Parms : TEXT("")).TrimEnd();
506       Вызывает LaunchWebURL(URLParams, Error)
```

<a id="sym-1205242"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 511 · function

```
FProcHandle FWindowsPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild)
```

AST · строки 511–519

```
513 Записывает в PipeWriteChild значение VerifyHandleIsInheritable(PipeWriteChild, "PipeWriteChild")
514 Записывает в PipeReadChild значение VerifyHandleIsInheritable(PipeReadChild, "PipeReadChild")
518 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, false, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeWriteChild, false)
```

<a id="sym-1205243"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 521 · function

```
FProcHandle FWindowsPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

AST · строки 521–528

```
523 Записывает в PipeWriteChild значение VerifyHandleIsInheritable(PipeWriteChild, "PipeWriteChild")
524 Записывает в PipeReadChild значение VerifyHandleIsInheritable(PipeReadChild, "PipeReadChild")
525 Записывает в PipeStdErrChild значение VerifyHandleIsInheritable(PipeStdErrChild, "PipeStdErrChild")
527 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, false, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeStdErrChild, false)
```

<a id="sym-1205244"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 530 · function

```
TTuple<FProcHandle,UE::HAL::EProcessId> FWindowsPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

AST · строки 530–535

```
532 Объявляет — uint32 Id;
533 Объявляет — FProcHandle Handle = CreateProcInternal(StartInfo.Uri, StartInfo.Arguments, StartInfo.bDetached, false, StartInfo.bHidden, StartInfo.bBreakawayFromJob, &Id, StartInfo.PriorityModifier, StartInfo.WorkingDirectory, StartInfo.StdOut, StartInfo.StdIn, StartInfo.StdErr, StartInfo.bInheritHandles);
534 Возвращает {Handle, UE::HAL::EProcessId{Id}}
```

<a id="sym-1205245"></a>

## FWindowsPlatformProcess::CreateProcInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 538 · function

```
FProcHandle FWindowsPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,bool bBreakawayFromJob,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild,bool bInheritHandles)
```

AST с фрагментами · строки 538–698

```
540 Вызывает check(URL)
541 Вызывает check(URL[0] != '\"')
542 Вызывает check(Parms)
544 Объявляет — auto HandleError = [&URL, &Parms, &OutProcessID] { #if !UE_BUILD_SHIPPING DWORD Error = GetLastError(); TCHAR ErrorMessage[512]; FWindowsPlatformMisc::GetSystemErrorMessage(ErrorMessage, 512, Error); UE_LOGF(LogWindows, Warning, "CreateProc failed: %ls (0x%08x)", ErrorMessage, Error); if (Error == ERROR_NOT_ENOUGH_MEMORY || Error == ERROR_OUTOFMEMORY) { // These errors are common enough that we want some available memory information FPlatformMemoryStats Stats = FPlatformMemory::GetStats(); UE_LOGF(LogWindows, Warning, "Mem used: %.2f MB, OS Free %.2f MB", Stats.UsedPhysical / 1048576.0f, Stats.AvailablePhysical / 1048576.0f); } UE_LOGF(LogWindows, Warning, "URL: %ls %ls", URL, Parms); #endif if (OutProcessID) { *OutProcessID = 0; } };
568 Объявляет — DWORD CreationFlags = CREATE_NEW_PROCESS_GROUP;
570 Если (PriorityModifier < 0)
572   Обновляет CreationFlags операцией |= с PriorityModifier == -1 ? BELOW_NORMAL_PRIORITY_CLASS : IDLE_PRIORITY_CLASS
574 Иначе
574   Если (PriorityModifier > 0)
576     Обновляет CreationFlags операцией |= с PriorityModifier == 1 ? ABOVE_NORMAL_PRIORITY_CLASS : HIGH_PRIORITY_CLASS
578   Иначе
580     Обновляет CreationFlags операцией |= с NORMAL_PRIORITY_CLASS
583 Если (bLaunchDetached)
587   Обновляет CreationFlags операцией |= с bLaunchReallyHidden ? CREATE_NO_WINDOW : DETACHED_PROCESS
590 Если (bBreakawayFromJob)
592   Обновляет CreationFlags операцией |= с CREATE_BREAKAWAY_FROM_JOB
595 Объявляет — DWORD Flags;
596 Объявляет — WORD ShowWindow;
597 Если (bLaunchReallyHidden)
599   Записывает в Flags значение STARTF_USESHOWWINDOW
600   Записывает в ShowWindow значение SW_HIDE
602 Иначе
602   Если (bLaunchHidden)
604     Записывает в Flags значение STARTF_USESHOWWINDOW
605     Записывает в ShowWindow значение SW_SHOWMINNOACTIVE
607   Иначе
609     Записывает в Flags значение 0
610     Записывает в ShowWindow значение 0
614 Объявляет — HANDLE Handles[3];
615 Объявляет — LPPROC_THREAD_ATTRIBUTE_LIST AttributeList = nullptr;
616 Операция — ON_SCOPE_EXIT { if (AttributeList) { DeleteProcThreadAttributeList(AttributeList); } }
624 Если (!bInheritHandles)
626   Объявляет — uint32 HandleCount = 0;
627   Если (PipeWriteChild)
629     Записывает в Handles[HandleCount++] значение HANDLE(PipeWriteChild)
631   Если (PipeReadChild && PipeReadChild != PipeWriteChild)
633     Записывает в Handles[HandleCount++] значение HANDLE(PipeReadChild)
635   Если (PipeStdErrChild && PipeStdErrChild != PipeWriteChild && PipeStdErrChild != PipeReadChild)
637     Записывает в Handles[HandleCount++] значение HANDLE(PipeStdErrChild)
640   Если (HandleCount)
642     Объявляет — SIZE_T Size = 0;
643     Вызывает verify(!InitializeProcThreadAttributeList(nullptr, 1, 0, &Size))
644     Вызывает check(GetLastError() == ERROR_INSUFFICIENT_BUFFER)
645     Вызывает check(Size > 0)
646     Вызывает check(Size < 1024)
648     Объявляет — void* Buffer = _alloca(Size);
650     Если (!InitializeProcThreadAttributeList(LPPROC_THREAD_ATTRIBUTE_LIST(Buffer), 1, 0, &Size))
652       Вызывает HandleError()
653       Возвращает {}
656     Записывает в AttributeList значение LPPROC_THREAD_ATTRIBUTE_LIST(Buffer)
658     Если (!UpdateProcThreadAttribute(AttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, Handles, HandleCount * sizeof(HANDLE), nullptr, nullptr))
660       Вызывает HandleError()
661       Возвращает {}
664     Обновляет CreationFlags операцией |= с EXTENDED_STARTUPINFO_PRESENT
665     Обновляет Flags операцией |= с STARTF_USESTDHANDLES
669 Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" %s"), URL, Parms);
670 Объявляет — STARTUPINFOEX StartupInfoEx { { .cb = sizeof(STARTUPINFOEX), .dwFlags = Flags, .wShowWindow = ShowWindow, .hStdInput = HANDLE(PipeReadChild), .hStdOutput = HANDLE(PipeWriteChild), .hStdError = HANDLE(PipeStdErrChild) }, AttributeList };
682 Объявляет — PROCESS_INFORMATION ProcessInformation;
684 Если (!CreateProcess(nullptr, CommandLine.GetCharArray().GetData(), nullptr, nullptr, bInheritHandles || AttributeList, CreationFlags, nullptr, OptionalWorkingDirectory, &StartupInfoEx.StartupInfo, &ProcessInformation))
686   Вызывает HandleError()
687   Возвращает {}
690 Вызывает CloseHandle(ProcessInformation.hThread)
692 Если (OutProcessID)
694   Записывает в *OutProcessID значение ProcessInformation.dwProcessId
697 Возвращает FProcHandle{ProcessInformation.hProcess}
```

<a id="sym-1205246"></a>

## FWindowsPlatformProcess::CreateProcInternal::__anone501fdd40102

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 545 · function

```
FWindowsPlatformProcess::CreateProcInternal::__anone501fdd40102
```

Лямбда AST · строки 545–565

```
544 Захват лямбды — [&URL, &Parms, &OutProcessID]
546 Ветка препроцессора — #if !UE_BUILD_SHIPPING
547   Объявляет — DWORD Error = GetLastError();
548   Объявляет — TCHAR ErrorMessage[512];
549   Вызывает FWindowsPlatformMisc::GetSystemErrorMessage(ErrorMessage, 512, Error)
551   Вызывает UE_LOGF(LogWindows, Warning, "CreateProc failed: %ls (0x%08x)", ErrorMessage, Error)
552   Если (Error == ERROR_NOT_ENOUGH_MEMORY || Error == ERROR_OUTOFMEMORY)
555     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
556     Вызывает UE_LOGF(LogWindows, Warning, "Mem used: %.2f MB, OS Free %.2f MB", Stats.UsedPhysical / 1048576.0f, Stats.AvailablePhysical / 1048576.0f)
558   Вызывает UE_LOGF(LogWindows, Warning, "URL: %ls %ls", URL, Parms)
561 Если (OutProcessID)
563   Записывает в *OutProcessID значение 0
```

<a id="sym-1205247"></a>

## FWindowsPlatformProcess::SetProcPriority

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 701 · function

```
bool FWindowsPlatformProcess::SetProcPriority(FProcHandle & InProcHandle,int32 PriorityModifier)
```

AST · строки 701–719

```
703 Объявляет — DWORD PriorityClass = NORMAL_PRIORITY_CLASS;
704 Если (PriorityModifier < 0)
706   Записывает в PriorityClass значение (PriorityModifier == -1) ? BELOW_NORMAL_PRIORITY_CLASS : IDLE_PRIORITY_CLASS
708 Иначе
708   Если (PriorityModifier > 0)
710     Записывает в PriorityClass значение (PriorityModifier == 1) ? ABOVE_NORMAL_PRIORITY_CLASS : HIGH_PRIORITY_CLASS
713 Если (InProcHandle.IsValid())
715   Возвращает SetPriorityClass(InProcHandle.Get(), PriorityClass)
717 Возвращает false
```

<a id="sym-1205248"></a>

## FWindowsPlatformProcess::OpenProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 721 · function

```
FProcHandle FWindowsPlatformProcess::OpenProcess(uint32 ProcessID)
```

AST · строки 721–724

```
723 Возвращает FProcHandle(::OpenProcess(PROCESS_ALL_ACCESS, 0, ProcessID))
```

<a id="sym-1205249"></a>

## FWindowsPlatformProcess::IsProcRunning

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 726 · function

```
bool FWindowsPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

AST · строки 726–735

```
728 Объявляет — bool bApplicationRunning = true;
729 Объявляет — uint32 WaitResult = ::WaitForSingleObject(ProcessHandle.Get(), 0);
730 Если (WaitResult != WAIT_TIMEOUT)
732   Записывает в bApplicationRunning значение false
734 Возвращает bApplicationRunning
```

<a id="sym-1205250"></a>

## FWindowsPlatformProcess::WaitForProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 737 · function

```
void FWindowsPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

AST · строки 737–740

```
739 Вызывает ::WaitForSingleObject(ProcessHandle.Get(), INFINITE)
```

<a id="sym-1205251"></a>

## FWindowsPlatformProcess::CloseProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 742 · function

```
void FWindowsPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

AST · строки 742–749

```
744 Если (ProcessHandle.IsValid())
746   Вызывает ::CloseHandle(ProcessHandle.Get())
747   Вызывает ProcessHandle.Reset()
```

<a id="sym-1205252"></a>

## FWindowsPlatformProcess::TerminateProc

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 751 · function

```
void FWindowsPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree)
```

AST · строки 751–761

```
753 Если (KillTree)
755   Вызывает TerminateProcTreeWithPredicate(ProcessHandle, [](uint32 ProcessId, const TCHAR* ApplicationName) { return true; })
757 Иначе
759   Вызывает TerminateProcess(ProcessHandle.Get(),0)
```

<a id="sym-1205253"></a>

## FWindowsPlatformProcess::TerminateProc::__anone501fdd40202

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 755 · function

```
FWindowsPlatformProcess::TerminateProc::__anone501fdd40202(uint32 ProcessId, const TCHAR* ApplicationName)
```

Лямбда AST · строки 755–755

```
755 Захват лямбды — []
755 Возвращает true
```

<a id="sym-1205254"></a>

## TerminateProcTreeWithPredicateInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 763 · function

```
void TerminateProcTreeWithPredicateInternal(HANDLE ProcessHandle,TFunctionRef<bool (uint32 ProcessId,const TCHAR * ApplicationName)> Predicate,TSet<DWORD> & VisitedProcessIds)
```

AST · строки 763–810

```
768 Объявляет — ::DWORD ProcessId = ::GetProcessId(ProcessHandle);
769 Объявляет — FString ProcessName = FPlatformProcess::GetApplicationName(ProcessId);
771 Вызывает VisitedProcessIds.Add(ProcessId)
773 Если (!Predicate(ProcessId, *ProcessName))
775   Завершает вызов без значения
778 Объявляет — HANDLE SnapShot = ::CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
780 Если (SnapShot != INVALID_HANDLE_VALUE)
783   Объявляет — PROCESSENTRY32 Entry;
784   Записывает в Entry.dwSize значение sizeof(PROCESSENTRY32)
786   Если (::Process32First(SnapShot, &Entry))
788     Тело цикла — do
790       Если (Entry.th32ParentProcessID == ProcessId)
792         Объявляет — HANDLE ChildProcHandle = ::OpenProcess(PROCESS_ALL_ACCESS, 0, Entry.th32ProcessID);
794         Если (ChildProcHandle)
796           Если (!VisitedProcessIds.Contains(Entry.th32ProcessID))
798             Вызывает TerminateProcTreeWithPredicateInternal(ChildProcHandle, Predicate, VisitedProcessIds)
800           Вызывает ::CloseHandle(ChildProcHandle)
788     Условие продолжения — (::Process32Next(SnapShot, &Entry))
807 Вызывает ::CloseHandle(SnapShot)
809 Вызывает TerminateProcess(ProcessHandle,0)
```

<a id="sym-1205255"></a>

## FWindowsPlatformProcess::TerminateProcTreeWithPredicate

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 812 · function

```
void FWindowsPlatformProcess::TerminateProcTreeWithPredicate(FProcHandle & ProcessHandle,TFunctionRef<bool (uint32 ProcessId,const TCHAR * ApplicationName)> Predicate)
```

AST · строки 812–818

```
816 Объявляет — TSet<DWORD> VisitedProcessIds;
817 Вызывает TerminateProcTreeWithPredicateInternal(ProcessHandle.Get(), Predicate, VisitedProcessIds)
```

<a id="sym-1205256"></a>

## FWindowsPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 820 · function

```
uint32 FWindowsPlatformProcess::GetCurrentProcessId()
```

AST · строки 820–823

```
822 Возвращает ::GetCurrentProcessId()
```

<a id="sym-1205257"></a>

## FWindowsPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 825 · function

```
uint32 FWindowsPlatformProcess::GetCurrentCoreNumber()
```

AST · строки 825–828

```
827 Возвращает ::GetCurrentProcessorNumber()
```

<a id="sym-1205258"></a>

## FWindowsPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 830 · function

```
void FWindowsPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

AST · строки 830–846

```
837 Если (FWindowsPlatformProcess::IsProcessAffinitySet())
839   Завершает вызов без значения
842 Если ( AffinityMask != FPlatformAffinity::GetNoAffinityMask() )
844   Вызывает ::SetThreadAffinityMask( ::GetCurrentThread(), (DWORD_PTR)AffinityMask )
```

<a id="sym-1205259"></a>

## FWindowsPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 848 · function

```
bool FWindowsPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

AST · строки 848–860

```
850 Объявляет — DWORD ExitCode = 0;
851 Если (::GetExitCodeProcess(ProcHandle.Get(), &ExitCode) && ExitCode != STILL_ACTIVE)
853   Если (ReturnCode)
855     Записывает в *ReturnCode значение (int32)ExitCode
857   Возвращает true
859 Возвращает false
```

<a id="sym-1205260"></a>

## FWindowsPlatformProcess::GetApplicationMemoryUsage

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 862 · function

```
bool FWindowsPlatformProcess::GetApplicationMemoryUsage(uint32 ProcessId,SIZE_T * OutMemoryUsage)
```

AST · строки 862–881

```
864 Объявляет — bool bSuccess = false;
865 Объявляет — HANDLE ProcessHandle = ::OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, ProcessId);
867 Если (ProcessHandle != NULL)
869   Объявляет — PROCESS_MEMORY_COUNTERS_EX MemoryInfo;
871   Если (GetProcessMemoryInfo(ProcessHandle, (PROCESS_MEMORY_COUNTERS*)&MemoryInfo, sizeof(MemoryInfo)))
873     Записывает в *OutMemoryUsage значение MemoryInfo.PrivateUsage
874     Записывает в bSuccess значение true
877   Вызывает ::CloseHandle(ProcessHandle)
880 Возвращает bSuccess
```

<a id="sym-1205261"></a>

## FWindowsPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 883 · function

```
bool FWindowsPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

AST · строки 883–981

```
885 Объявляет — bool bSuccess = true;
887 Объявляет — static double LastProcessTime = 0.f;
888 Объявляет — static double LastIdleTime = 0.f;
889 Объявляет — static uint32 LastFrameNumber = 0;
891 Если (LastFrameNumber != GFrameNumber)
893   Записывает в LastFrameNumber значение GFrameNumber
896   Объявляет — HANDLE ProcessHandle = ::OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, ProcessId);
898   Если (ProcessHandle != nullptr)
900     Объявляет — const uint64 NumCores = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
901     Объявляет — const uint32 CurrFrameIndex = LastFrameNumber % 2;
902     Объявляет — const uint32 PrevFrameIndex = 1 - CurrFrameIndex;
905     Объявляет — static double DeltaCyclesPerSecond = 0.0;
906     Если (DeltaCyclesPerSecond == 0.0)
908       Объявляет — LARGE_INTEGER Frequency;
909       Вызывает QueryPerformanceFrequency(&Frequency)
910       Записывает в DeltaCyclesPerSecond значение (double)(Frequency.QuadPart) * 1000.0
911       Обновляет DeltaCyclesPerSecond операцией *= с NumCores
915     Объявляет — static double PrevTotalSeconds = 0.0;
916     Объявляет — double TotalSeconds = FPlatformTime::Seconds();
917     Объявляет — double DeltaSecondsPerFrame = (double)(TotalSeconds - PrevTotalSeconds);
918     Записывает в PrevTotalSeconds значение TotalSeconds
920     Объявляет — double DeltaCyclesPerFrame = DeltaSecondsPerFrame * DeltaCyclesPerSecond;
923     Объявляет — static uint64 ProcessCycleTimeBuffers[2] = {0};
924     Объявляет — uint64& ProcessCycleTime = ProcessCycleTimeBuffers[CurrFrameIndex];
925     Объявляет — uint64& PrevProcessCycleTime = ProcessCycleTimeBuffers[PrevFrameIndex];
927     Если (!QueryProcessCycleTime(ProcessHandle, (PULONG64)&ProcessCycleTime))
929       Записывает в bSuccess значение false
931     Объявляет — uint64 DeltaProcessCycleTime = ProcessCycleTime - PrevProcessCycleTime;
932     Записывает в LastProcessTime значение (double)DeltaProcessCycleTime / DeltaCyclesPerFrame
935     Объявляет — const uint32 BufferLength = NumCores * 8;
936     Объявляет — static uint64* IdleCycleTimeBuffers[2] = { nullptr };
938     Если (IdleCycleTimeBuffers[0] == nullptr)
941       Записывает в IdleCycleTimeBuffers[0] значение new uint64[BufferLength]
942       Записывает в IdleCycleTimeBuffers[1] значение new uint64[BufferLength]
945     Объявляет — uint64* IdleCycleTime = IdleCycleTimeBuffers[CurrFrameIndex];
946     Объявляет — uint64* PrevIdleCycleTime = IdleCycleTimeBuffers[PrevFrameIndex];
950     Если (!QueryIdleProcessorCycleTime((PULONG)&BufferLength, (PULONG64)IdleCycleTime))
952       Записывает в bSuccess значение false
955     Объявляет — uint64 DeltaIdleTime = 0;
956     Цикл — for (int Core = 0; Core < NumCores; ++Core)
958       Обновляет DeltaIdleTime операцией += с IdleCycleTime[Core] - PrevIdleCycleTime[Core]
960     Записывает в LastIdleTime значение (double)DeltaIdleTime / DeltaCyclesPerFrame
962     Вызывает ::CloseHandle(ProcessHandle)
964   Иначе
966     Записывает в bSuccess значение false
970 Если (bSuccess)
972   Записывает в ProcessUsageFraction значение LastProcessTime * 100.0f
973   Записывает в IdleUsageFraction значение LastIdleTime * 100.0f
975 Иначе
977   Записывает в ProcessUsageFraction значение IdleUsageFraction = 0.f
980 Возвращает bSuccess
```

<a id="sym-1205262"></a>

## FWindowsPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 983 · function

```
bool FWindowsPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

AST · строки 983–1001

```
985 Объявляет — bool bApplicationRunning = true;
986 Объявляет — HANDLE ProcessHandle = ::OpenProcess(SYNCHRONIZE, false, ProcessId);
987 Если (ProcessHandle == NULL)
989   Записывает в bApplicationRunning значение false
991 Иначе
993   Объявляет — uint32 WaitResult = WaitForSingleObject(ProcessHandle, 0);
994   Если (WaitResult != WAIT_TIMEOUT)
996     Записывает в bApplicationRunning значение false
998   Вызывает ::CloseHandle(ProcessHandle)
1000 Возвращает bApplicationRunning
```

<a id="sym-1205263"></a>

## FWindowsPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1003 · function

```
bool FWindowsPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

AST · строки 1003–1034

```
1007 Объявляет — FString ProcNameWithExtension = ProcName;
1008 Если ( ProcNameWithExtension.Find( TEXT(".exe"), ESearchCase::IgnoreCase, ESearchDir::FromEnd ) == INDEX_NONE )
1010   Обновляет ProcNameWithExtension операцией += с TEXT(".exe")
1013 Объявляет — HANDLE SnapShot = ::CreateToolhelp32Snapshot( TH32CS_SNAPPROCESS, 0 );
1014 Если ( SnapShot != INVALID_HANDLE_VALUE )
1016   Объявляет — PROCESSENTRY32 Entry;
1017   Записывает в Entry.dwSize значение sizeof( PROCESSENTRY32 )
1019   Если ( ::Process32First( SnapShot, &Entry ) )
1021     Тело цикла — do
1023       Если ( FCString::Stricmp( *ProcNameWithExtension, Entry.szExeFile ) == 0 )
1025         Вызывает ::CloseHandle( SnapShot )
1026         Возвращает true
1021     Условие продолжения — ( ::Process32Next( SnapShot, &Entry ) )
1032 Вызывает ::CloseHandle( SnapShot )
1033 Возвращает false
```

<a id="sym-1205264"></a>

## FWindowsPlatformProcess::GetApplicationName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1036 · function

```
FString FWindowsPlatformProcess::GetApplicationName(uint32 ProcessId)
```

AST · строки 1036–1058

```
1038 Объявляет — FString Output;
1039 Объявляет — HANDLE ProcessHandle = ::OpenProcess(PROCESS_QUERY_INFORMATION, false, ProcessId);
1040 Если (ProcessHandle != NULL)
1042   Объявляет — const int32 ProcessNameBufferSize = 4096;
1043   Объявляет — TCHAR ProcessNameBuffer[ProcessNameBufferSize];
1045   Объявляет — int32 InOutSize = ProcessNameBufferSize;
1046   Операция — static_assert(sizeof(::DWORD) == sizeof(int32), "DWORD size doesn't match int32. Is it the future or the past?");
1048   Если (QueryFullProcessImageName(ProcessHandle, 0, ProcessNameBuffer, (PDWORD)(&InOutSize)))
1051     Записывает в Output значение ProcessNameBuffer
1054   Вызывает ::CloseHandle(ProcessHandle)
1057 Возвращает Output
```

<a id="sym-1205265"></a>

## FWindowsPlatformProcess::ReadFromPipes

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1060 · function

```
void FWindowsPlatformProcess::ReadFromPipes(FString * OutStrings[],HANDLE InPipes[],int32 PipeCount)
```

AST · строки 1060–1069

```
1062 Цикл — for (int32 PipeIndex = 0; PipeIndex < PipeCount; ++PipeIndex)
1064   Если (InPipes[PipeIndex] && OutStrings[PipeIndex])
1066     Обновляет *OutStrings[PipeIndex] операцией += с ReadPipe(InPipes[PipeIndex])
```

<a id="sym-1205266"></a>

## FWindowsPlatformProcess::ExecProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1076 · function

```
bool FWindowsPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory,bool bShouldEndWithParentProcess)
```

AST · строки 1076–1271

```
1078 Если (bShouldEndWithParentProcess && !IsJobObjectSet)
1080   Записывает в GhJob значение CreateJobObject(NULL, NULL)
1081   Если (!GhJob)
1083     Вызывает UE_LOGF(LogWindows, Warning, "Failed to create Job Object")
1085   Иначе
1087     Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION LimitInformation;
1088     Вызывает FPlatformMemory::Memzero(&LimitInformation, sizeof(LimitInformation))
1090     Записывает в LimitInformation.BasicLimitInformation.LimitFlags значение JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
1091     Если (0 == SetInformationJobObject(GhJob, JobObjectExtendedLimitInformation, &LimitInformation, sizeof(LimitInformation)))
1093       Вызывает UE_LOGF(LogWindows, Warning, "Could not SetInformationJobObject")
1096   Записывает в IsJobObjectSet значение true
1099 Объявляет — STARTUPINFOEX StartupInfoEx;
1100 Вызывает ZeroMemory(&StartupInfoEx, sizeof(StartupInfoEx))
1101 Записывает в StartupInfoEx.StartupInfo.cb значение sizeof(StartupInfoEx)
1102 Записывает в StartupInfoEx.StartupInfo.dwX значение CW_USEDEFAULT
1103 Записывает в StartupInfoEx.StartupInfo.dwY значение CW_USEDEFAULT
1104 Записывает в StartupInfoEx.StartupInfo.dwXSize значение CW_USEDEFAULT
1105 Записывает в StartupInfoEx.StartupInfo.dwYSize значение CW_USEDEFAULT
1106 Записывает в StartupInfoEx.StartupInfo.dwFlags значение STARTF_USESHOWWINDOW
1107 Записывает в StartupInfoEx.StartupInfo.wShowWindow значение SW_SHOWMINNOACTIVE
1108 Записывает в StartupInfoEx.StartupInfo.hStdInput значение ::GetStdHandle(STD_INPUT_HANDLE)
1110 Объявляет — HANDLE hStdOutRead = NULL;
1111 Объявляет — HANDLE hStdErrRead = NULL;
1113 Объявляет — HANDLE InheritHandles[2];
1114 Объявляет — TArray<uint8> AttributeList;
1116 Если (OutStdOut != nullptr || OutStdErr != nullptr)
1118   Обновляет StartupInfoEx.StartupInfo.dwFlags операцией |= с STARTF_USESTDHANDLES
1120   Объявляет — SECURITY_ATTRIBUTES Attr;
1121   Вызывает ZeroMemory(&Attr, sizeof(Attr))
1122   Записывает в Attr.nLength значение sizeof(SECURITY_ATTRIBUTES)
1123   Записывает в Attr.bInheritHandle значение TRUE
1125   Вызывает verify(::CreatePipe(&hStdOutRead, &StartupInfoEx.StartupInfo.hStdOutput, &Attr, 0))
1126   Вызывает verify(::CreatePipe(&hStdErrRead, &StartupInfoEx.StartupInfo.hStdError, &Attr, 0))
1128   Объявляет — SIZE_T BufferSize = 0;
1129   Если (!InitializeProcThreadAttributeList(NULL, 1, 0, &BufferSize) && GetLastError() == ERROR_INSUFFICIENT_BUFFER)
1131     Вызывает AttributeList.SetNum(BufferSize)
1132     Записывает в StartupInfoEx.lpAttributeList значение (LPPROC_THREAD_ATTRIBUTE_LIST)AttributeList.GetData()
1133     Вызывает verify(InitializeProcThreadAttributeList(StartupInfoEx.lpAttributeList, 1, 0, &BufferSize))
1136   Записывает в InheritHandles[0] значение StartupInfoEx.StartupInfo.hStdOutput
1137   Записывает в InheritHandles[1] значение StartupInfoEx.StartupInfo.hStdError
1138   Вызывает verify(UpdateProcThreadAttribute(StartupInfoEx.lpAttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, InheritHandles, sizeof(InheritHandles), NULL, NULL))
1141 Объявляет — bool bSuccess = false;
1143 Объявляет — FString CommandLine;
1144 Если (URL[0] != '\"')
1146   Записывает в CommandLine значение FString::Printf(TEXT("\"%s\" %s"), URL, Params)
1148 Иначе
1150   Записывает в CommandLine значение FString::Printf(TEXT("%s %s"), URL, Params)
1156 Объявляет — uint32 CreateFlags = NORMAL_PRIORITY_CLASS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
1160 Если (StartupInfoEx.lpAttributeList != NULL)
1162   Обновляет CreateFlags операцией |= с EXTENDED_STARTUPINFO_PRESENT
1165 Объявляет — PROCESS_INFORMATION ProcInfo;
1166 Если (CreateProcess(NULL, CommandLine.GetCharArray().GetData(), NULL, NULL, TRUE, CreateFlags, NULL, OptionalWorkingDirectory, &StartupInfoEx.StartupInfo, &ProcInfo))
1168   Если (bShouldEndWithParentProcess && GhJob)
1170     Объявляет — int RetVal = AssignProcessToJobObject(GhJob, ProcInfo.hProcess);
1171     Если (RetVal == 0)
1173       Вызывает UE_LOGF(LogWindows, Warning, "AssignProcessToObject failed.")
1176   Если (hStdOutRead != NULL)
1178     Объявляет — HANDLE ReadablePipes[2] = { hStdOutRead, hStdErrRead };
1179     Объявляет — FString* OutStrings[2] = { OutStdOut, OutStdErr };
1180     Объявляет — TArray<uint8> PipeBytes[2];
1182     Объявляет — auto ReadPipes = [&]() { for (int32 PipeIndex = 0; PipeIndex < 2; ++PipeIndex) { if (ReadablePipes[PipeIndex] && OutStrings[PipeIndex]) { TArray<uint8> BinaryData; ReadPipeToArray(ReadablePipes[PipeIndex], BinaryData); PipeBytes[PipeIndex].Append(BinaryData); } } };
1195     Объявляет — FProcHandle ProcHandle(ProcInfo.hProcess);
1196     Тело цикла — do
1198       Вызывает ReadPipes()
1199       Вызывает FPlatformProcess::Sleep(0)
1196     Условие продолжения — (IsProcRunning(ProcHandle))
1201     Вызывает ReadPipes()
1204     Цикл — for (int32 PipeIndex = 0; PipeIndex < 2; ++PipeIndex)
1206       Если (OutStrings[PipeIndex] && PipeBytes[PipeIndex].Num() > 0)
1208         Вызывает PipeBytes[PipeIndex].Add('\0')
1209         Записывает в *OutStrings[PipeIndex] значение FUTF8ToTCHAR((const ANSICHAR*)PipeBytes[PipeIndex].GetData()).Get()
1213   Иначе
1215     Вызывает ::WaitForSingleObject(ProcInfo.hProcess, INFINITE)
1217   Если (OutReturnCode)
1219     Вызывает verify(::GetExitCodeProcess(ProcInfo.hProcess, (DWORD*)OutReturnCode))
1221   Вызывает ::CloseHandle(ProcInfo.hProcess)
1222   Вызывает ::CloseHandle(ProcInfo.hThread)
1223   Записывает в bSuccess значение true
1225 Иначе
1227   Объявляет — DWORD ErrorCode = GetLastError();
1230   Если (OutReturnCode)
1232     Записывает в *OutReturnCode значение ErrorCode
1235   Объявляет — TCHAR ErrorMessage[512];
1236   Вызывает FWindowsPlatformMisc::GetSystemErrorMessage(ErrorMessage, 512, ErrorCode)
1238   Вызывает UE_LOGF(LogWindows, Warning, "CreateProc failed: %ls (0x%08x)", ErrorMessage, ErrorCode)
1239   Если (ErrorCode == ERROR_NOT_ENOUGH_MEMORY || ErrorCode == ERROR_OUTOFMEMORY)
1242     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
1243     Вызывает UE_LOGF(LogWindows, Warning, "Mem used: %.2f MB, OS Free %.2f MB", Stats.UsedPhysical / 1048576.0f, Stats.AvailablePhysical / 1048576.0f)
1245   Вызывает UE_LOGF(LogWindows, Warning, "URL: %ls %ls", URL, Params)
1248 Если (StartupInfoEx.StartupInfo.hStdOutput != NULL)
1250   Вызывает CloseHandle(StartupInfoEx.StartupInfo.hStdOutput)
1252 Если (StartupInfoEx.StartupInfo.hStdError != NULL)
1254   Вызывает CloseHandle(StartupInfoEx.StartupInfo.hStdError)
1256 Если (hStdOutRead != NULL)
1258   Вызывает CloseHandle(hStdOutRead)
1260 Если (hStdErrRead != NULL)
1262   Вызывает CloseHandle(hStdErrRead)
1265 Если (StartupInfoEx.lpAttributeList != NULL)
1267   Вызывает DeleteProcThreadAttributeList(StartupInfoEx.lpAttributeList)
1270 Возвращает bSuccess
```

<a id="sym-1205267"></a>

## FWindowsPlatformProcess::ExecProcess::__anone501fdd40302

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1183 · function

```
FWindowsPlatformProcess::ExecProcess::__anone501fdd40302()
```

Лямбда AST · строки 1183–1193

```
1182 Захват лямбды — [&]
1184 Цикл — for (int32 PipeIndex = 0; PipeIndex < 2; ++PipeIndex)
1186   Если (ReadablePipes[PipeIndex] && OutStrings[PipeIndex])
1188     Объявляет — TArray<uint8> BinaryData;
1189     Вызывает ReadPipeToArray(ReadablePipes[PipeIndex], BinaryData)
1190     Вызывает PipeBytes[PipeIndex].Append(BinaryData)
```

<a id="sym-1205268"></a>

## FWindowsPlatformProcess::ExecElevatedProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1274 · function

```
bool FWindowsPlatformProcess::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

AST · строки 1274–1297

```
1276 Объявляет — SHELLEXECUTEINFO ShellExecuteInfo;
1277 Вызывает ZeroMemory(&ShellExecuteInfo, sizeof(ShellExecuteInfo))
1278 Записывает в ShellExecuteInfo.cbSize значение sizeof(ShellExecuteInfo)
1279 Записывает в ShellExecuteInfo.fMask значение SEE_MASK_UNICODE | SEE_MASK_NOCLOSEPROCESS
1280 Записывает в ShellExecuteInfo.lpFile значение URL
1281 Записывает в ShellExecuteInfo.lpVerb значение TEXT("runas")
1282 Записывает в ShellExecuteInfo.nShow значение SW_SHOW
1283 Записывает в ShellExecuteInfo.lpParameters значение Params
1285 Объявляет — bool bSuccess = false;
1286 Если (ShellExecuteEx(&ShellExecuteInfo))
1288   Вызывает ::WaitForSingleObject(ShellExecuteInfo.hProcess, INFINITE)
1289   Если (OutReturnCode != NULL)
1291     Вызывает verify(::GetExitCodeProcess(ShellExecuteInfo.hProcess, (::DWORD*)OutReturnCode))
1293   Вызывает verify(::CloseHandle(ShellExecuteInfo.hProcess))
1294   Записывает в bSuccess значение true
1296 Возвращает bSuccess
```

<a id="sym-1205269"></a>

## FWindowsPlatformProcess::CreateElevatedProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1299 · function

```
FProcHandle FWindowsPlatformProcess::CreateElevatedProcess(const TCHAR * URL,const TCHAR * Params)
```

AST · строки 1299–1316

```
1301 Объявляет — SHELLEXECUTEINFO ShellExecuteInfo;
1302 Вызывает ZeroMemory(&ShellExecuteInfo, sizeof(ShellExecuteInfo))
1303 Записывает в ShellExecuteInfo.cbSize значение sizeof(ShellExecuteInfo)
1304 Записывает в ShellExecuteInfo.fMask значение SEE_MASK_UNICODE | SEE_MASK_NOCLOSEPROCESS
1305 Записывает в ShellExecuteInfo.lpFile значение URL
1306 Записывает в ShellExecuteInfo.lpVerb значение TEXT("runas")
1307 Записывает в ShellExecuteInfo.nShow значение SW_SHOW
1308 Записывает в ShellExecuteInfo.lpParameters значение Params
1310 Если (ShellExecuteEx(&ShellExecuteInfo))
1312   Возвращает FProcHandle(ShellExecuteInfo.hProcess)
1315 Возвращает FProcHandle{}
```

<a id="sym-1205270"></a>

## FWindowsPlatformProcess::BaseDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1320 · function

```
const TCHAR * FWindowsPlatformProcess::BaseDir()
```

AST с фрагментами · строки 1320–1397

```
1322 Если ( !GBaseDirectory[0] )
1324   Ветка препроцессора — #if WINDOWS_ALLOW_BASEDIR_OVERRIDE
1331     Объявляет — FString BaseArg;
1332     Вызывает FParse::Value(::GetCommandLineW(), TEXT("-basedir="), BaseArg)
1334     Если (BaseArg.Len())
1336       Записывает в BaseArg значение BaseArg.Replace(TEXT("\\"), TEXT("/"))
1337       Если (!BaseArg.EndsWith(TEXT("/")))
1339         Обновляет BaseArg операцией += с TEXT('/')
1341       Вызывает FCString::Strcpy(GBaseDirectory, *BaseArg)
1343     Иначе
1343       Если (FCString::Stristr(::GetCommandLineW(), TEXT("-BaseFromWorkingDir")))
1345         Вызывает ::GetCurrentDirectory(512, GBaseDirectory)
1347         Объявляет — FString TempResult(GBaseDirectory);
1348         Записывает в TempResult значение TempResult.Replace(TEXT("\\"), TEXT("/"))
1349         Если (!TempResult.EndsWith(TEXT("/")))
1351           Обновляет TempResult операцией += с TEXT('/')
1353         Вызывает FCString::Strcpy(GBaseDirectory, *TempResult)
1355     Фрагмент с неоднозначным синтаксисом — else
1359   Объявляет — HMODULE hCurrentModule;
1360   Если (GetModuleHandleEx(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCWSTR)&BaseDir, &hCurrentModule) == 0)
1362     Записывает в hCurrentModule значение hInstance
1364   Вызывает GetModuleFileName(hCurrentModule, GBaseDirectory, UE_ARRAY_COUNT(GBaseDirectory))
1365   Объявляет — FString TempResult(GBaseDirectory);
1366   Записывает в TempResult значение TempResult.Replace(TEXT("\\"), TEXT("/"))
1368   Вызывает FCString::Strcpy(GBaseDirectory, *TempResult)
1369   Объявляет — int32 StringLength = FCString::Strlen(GBaseDirectory);
1370   Если (StringLength > 0)
1372     Операция — --StringLength
1373     Цикл — for (; StringLength > 0; StringLength--)
1375       Если (GBaseDirectory[StringLength - 1] == TEXT('/') || GBaseDirectory[StringLength - 1] == TEXT('\\'))
1377         Выходит из ближайшего цикла или switch — break;
1381   Записывает в GBaseDirectory[StringLength] значение TCHAR('\0')
1383   Объявляет — FString CollapseResult(GBaseDirectory);
1384   Ветка препроцессора — #ifdef UE_RELATIVE_BASE_DIR
1387     Если (IFileManager::Get().DirectoryExists(*FPaths::Combine(CollapseResult, UE_RELATIVE_BASE_DIR)))
1389       Записывает в CollapseResult значение FPaths::Combine(CollapseResult, UE_RELATIVE_BASE_DIR)
1392   Вызывает FPaths::CollapseRelativeDirectories(CollapseResult)
1393   Вызывает FCString::Strcpy(GBaseDirectory, *CollapseResult)
1396 Возвращает GBaseDirectory
```

<a id="sym-1205271"></a>

## FWindowsPlatformProcess::SetBaseDirForTesting

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1400 · function

```
void FWindowsPlatformProcess::SetBaseDirForTesting(const TCHAR * InBaseDir)
```

AST · строки 1400–1403

```
1402 Вызывает FCString::Strncpy(GBaseDirectory, InBaseDir, UE_ARRAY_COUNT(GBaseDirectory))
```

<a id="sym-1205272"></a>

## FWindowsPlatformProcess::UserDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1406 · function

```
const TCHAR * FWindowsPlatformProcess::UserDir()
```

AST · строки 1406–1423

```
1408 Объявляет — static FString WindowsUserDir;
1409 Если ( !WindowsUserDir.Len() )
1411   Объявляет — TCHAR* UserPath;
1414   Объявляет — HRESULT Ret = SHGetKnownFolderPath(FOLDERID_Documents, 0, NULL, &UserPath);
1415   Если (SUCCEEDED(Ret))
1418     Записывает в WindowsUserDir значение FString(UserPath).Replace(TEXT("\\"), TEXT("/")) + TEXT("/")
1419     Вызывает CoTaskMemFree(UserPath)
1422 Возвращает *WindowsUserDir
```

<a id="sym-1205273"></a>

## FWindowsPlatformProcess::UserTempDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1425 · function

```
const TCHAR * FWindowsPlatformProcess::UserTempDir()
```

AST · строки 1425–1457

```
1427 Объявляет — static FString WindowsUserTempDir;
1428 Если ( !WindowsUserTempDir.Len() )
1431   Если (ShouldExpectLowIntegrityLevel())
1433     Объявляет — TCHAR* UserPath;
1434     Объявляет — HRESULT Ret = SHGetKnownFolderPath(FOLDERID_LocalAppDataLow, 0, NULL, &UserPath);
1435     Если (SUCCEEDED(Ret))
1437       Записывает в WindowsUserTempDir значение FString(UserPath).Replace(TEXT("\\"), TEXT("/")) + TEXT("/Temp/")
1438       Вызывает CoTaskMemFree(UserPath)
1441   Иначе
1443     Объявляет — TCHAR TempPath[MAX_PATH];
1444     Вызывает ZeroMemory(TempPath, sizeof(TCHAR) * MAX_PATH)
1446     Вызывает ::GetTempPath(MAX_PATH, TempPath)
1449     Объявляет — TCHAR FullTempPath[MAX_PATH];
1450     Вызывает ZeroMemory(FullTempPath, sizeof(TCHAR) * MAX_PATH)
1451     Вызывает ::GetLongPathName(TempPath, FullTempPath, MAX_PATH)
1453     Записывает в WindowsUserTempDir значение FString(FullTempPath).Replace(TEXT("\\"), TEXT("/"))
1456 Возвращает *WindowsUserTempDir
```

<a id="sym-1205274"></a>

## FWindowsPlatformProcess::UserSettingsDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1459 · function

```
const TCHAR * FWindowsPlatformProcess::UserSettingsDir()
```

AST · строки 1459–1476

```
1461 Объявляет — static FString WindowsUserSettingsDir;
1462 Если (!WindowsUserSettingsDir.Len())
1464   Объявляет — TCHAR* UserPath;
1467   Объявляет — HRESULT Ret = SHGetKnownFolderPath(ShouldExpectLowIntegrityLevel() ? FOLDERID_LocalAppDataLow : FOLDERID_LocalAppData, 0, NULL, &UserPath);
1468   Если (SUCCEEDED(Ret))
1471     Записывает в WindowsUserSettingsDir значение FString(UserPath).Replace(TEXT("\\"), TEXT("/")) + TEXT("/")
1472     Вызывает CoTaskMemFree(UserPath)
1475 Возвращает *WindowsUserSettingsDir
```

<a id="sym-1205275"></a>

## FWindowsPlatformProcess::UserHomeDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1478 · function

```
const TCHAR * FWindowsPlatformProcess::UserHomeDir()
```

AST · строки 1478–1495

```
1480 Объявляет — static FString WindowsUserHomeDir = [&]() -> FString { if (TCHAR* UserPath; SUCCEEDED(SHGetKnownFolderPath(FOLDERID_Profile, 0, nullptr, &UserPath))) { FString Directory = UserPath; Directory.ReplaceInline(TEXT("\\"), TEXT("/")); Directory.Append(TEXT("/")); Directory.Shrink(); CoTaskMemFree(UserPath); return Directory; } return {}; }();
1494 Возвращает *WindowsUserHomeDir
```

<a id="sym-1205276"></a>

## FWindowsPlatformProcess::UserHomeDir::__anone501fdd40402

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1481 · function

```
FString FWindowsPlatformProcess::UserHomeDir::__anone501fdd40402()
```

Лямбда AST · строки 1481–1493

```
1480 Захват лямбды — [&]
1482 Если (TCHAR* UserPath; SUCCEEDED(SHGetKnownFolderPath(FOLDERID_Profile, 0, nullptr, &UserPath)))
1484   Объявляет — FString Directory = UserPath;
1485   Вызывает Directory.ReplaceInline(TEXT("\\"), TEXT("/"))
1486   Вызывает Directory.Append(TEXT("/"))
1487   Вызывает Directory.Shrink()
1488   Вызывает CoTaskMemFree(UserPath)
1489   Возвращает Directory
1492 Возвращает {}
```

<a id="sym-1205277"></a>

## FWindowsPlatformProcess::UserSettingsDirMediumIntegrity

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1497 · function

```
const TCHAR * FWindowsPlatformProcess::UserSettingsDirMediumIntegrity()
```

AST · строки 1497–1514

```
1499 Объявляет — static FString WindowsUserSettingsDir;
1500 Если (!WindowsUserSettingsDir.Len())
1502   Объявляет — TCHAR* UserPath;
1505   Объявляет — HRESULT Ret = SHGetKnownFolderPath(FOLDERID_LocalAppData, 0, NULL, &UserPath);
1506   Если (SUCCEEDED(Ret))
1509     Записывает в WindowsUserSettingsDir значение FString(UserPath).Replace(TEXT("\\"), TEXT("/")) + TEXT("/")
1510     Вызывает CoTaskMemFree(UserPath)
1513 Возвращает *WindowsUserSettingsDir
```

<a id="sym-1205278"></a>

## FWindowsPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1516 · function

```
const TCHAR * FWindowsPlatformProcess::ApplicationSettingsDir()
```

AST · строки 1516–1533

```
1518 Объявляет — static FString WindowsApplicationSettingsDir;
1519 Если ( !WindowsApplicationSettingsDir.Len() )
1521   Объявляет — TCHAR* ApplictionSettingsPath;
1524   Объявляет — HRESULT Ret = SHGetKnownFolderPath(FOLDERID_ProgramData, 0, NULL, &ApplictionSettingsPath);
1525   Если (SUCCEEDED(Ret))
1528     Записывает в WindowsApplicationSettingsDir значение FString(ApplictionSettingsPath).Replace(TEXT("\\"), TEXT("/")) + TEXT("/Epic/")
1529     Вызывает CoTaskMemFree(ApplictionSettingsPath)
1532 Возвращает *WindowsApplicationSettingsDir
```

<a id="sym-1205279"></a>

## FWindowsPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1535 · function

```
FString FWindowsPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

AST · строки 1535–1591

```
1537 Объявляет — FString WindowsApplicationSettingsDir;
1538 Объявляет — TCHAR* ApplicationSettingsPath;
1539 Выбор ветви — switch (Settings.Location)
1541   Ветка ApplicationSettingsContext::Context::ApplicationSpecific
1543     Объявляет — const HRESULT Ret = SHGetKnownFolderPath(FOLDERID_ProgramData, 0, NULL, &ApplicationSettingsPath);
1544     Если (SUCCEEDED(Ret))
1546       Записывает в WindowsApplicationSettingsDir значение FString(ApplicationSettingsPath)
1547       Выходит из ближайшего цикла или switch — break;
1549     Иначе
1551       Возвращает ""
1554   Ветка ApplicationSettingsContext::Context::LocalUser
1556     Объявляет — const HRESULT Ret = SHGetKnownFolderPath(ShouldExpectLowIntegrityLevel() ? FOLDERID_LocalAppDataLow : FOLDERID_LocalAppData, 0, NULL, &ApplicationSettingsPath);
1557     Если (SUCCEEDED(Ret))
1559       Записывает в WindowsApplicationSettingsDir значение FString(ApplicationSettingsPath)
1560       Выходит из ближайшего цикла или switch — break;
1562     Иначе
1564       Возвращает ""
1567   Ветка ApplicationSettingsContext::Context::RoamingUser
1569     Объявляет — const HRESULT Ret = SHGetKnownFolderPath(FOLDERID_RoamingAppData, 0, NULL, &ApplicationSettingsPath);
1570     Если (SUCCEEDED(Ret))
1572       Записывает в WindowsApplicationSettingsDir значение FString(ApplicationSettingsPath)
1573       Выходит из ближайшего цикла или switch — break;
1575     Иначе
1577       Возвращает ""
1580   Ветка default
1581     Вызывает checkf(false, TEXT("Attempting to call `ApplicationSettingsDir` with an invalid context!"))
1582     Возвращает ""
1584 Записывает в WindowsApplicationSettingsDir значение WindowsApplicationSettingsDir.Replace(TEXT("\\"), TEXT("/")) + TEXT("/")
1585 Вызывает CoTaskMemFree(ApplicationSettingsPath)
1586 Если (Settings.bIsEpic)
1588   Обновляет WindowsApplicationSettingsDir операцией += с TEXT("Epic/")
1590 Возвращает WindowsApplicationSettingsDir
```

<a id="sym-1205280"></a>

## FWindowsPlatformProcess::WindowsSystemDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1593 · function

```
const TCHAR * FWindowsPlatformProcess::WindowsSystemDir()
```

AST · строки 1593–1609

```
1595 Объявляет — static FString WindowsSystemDir;
1596 Если ( !WindowsSystemDir.Len() )
1598   Объявляет — TCHAR* SystemPath;
1600   Объявляет — HRESULT Ret = SHGetKnownFolderPath(FOLDERID_System, 0, nullptr, &SystemPath);
1601   Если (SUCCEEDED(Ret))
1603     Записывает в WindowsSystemDir значение FString(SystemPath).Replace(TEXT("\\"), TEXT("/"))
1604     Вызывает CoTaskMemFree(SystemPath)
1607 Возвращает *WindowsSystemDir
```

<a id="sym-1205281"></a>

## FWindowsPlatformProcess::ComputerName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1611 · function

```
const TCHAR * FWindowsPlatformProcess::ComputerName()
```

AST · строки 1611–1620

```
1613 Объявляет — static TCHAR Result[256] = {};
1614 Если ( !Result[0] )
1616   Объявляет — uint32 Size=UE_ARRAY_COUNT(Result);
1617   Вызывает GetComputerName( Result, (::DWORD*)&Size )
1619 Возвращает Result
```

<a id="sym-1205282"></a>

## FWindowsPlatformProcess::UserName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1622 · function

```
const TCHAR * FWindowsPlatformProcess::UserName(bool bOnlyAlphaNumeric)
```

AST · строки 1622–1649

```
1624 Объявляет — static TCHAR Result[256] = {};
1625 Объявляет — static TCHAR ResultAlpha[256] = {};
1626 Если ( bOnlyAlphaNumeric )
1628   Если ( !ResultAlpha[0] )
1630     Объявляет — uint32 Size=UE_ARRAY_COUNT(ResultAlpha);
1631     Вызывает GetUserName( ResultAlpha, (::DWORD*)&Size )
1632     Объявляет — TCHAR *c, *d;
1633     Цикл — for( c=ResultAlpha, d=ResultAlpha; *c!=0; c++ )
1634       Если ( FChar::IsAlnum(*c) )
1635         Записывает в *d++ значение *c
1636     Записывает в *d++ значение TCHAR('\0')
1638   Возвращает ResultAlpha
1640 Иначе
1642   Если ( !Result[0] )
1644     Объявляет — uint32 Size=UE_ARRAY_COUNT(Result);
1645     Вызывает GetUserName( Result, (::DWORD*)&Size )
1647   Возвращает Result
```

<a id="sym-1205283"></a>

## FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1651 · function

```
void FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

AST · строки 1651–1668

```
1653 Ветка препроцессора — #if defined(DISABLE_CWD_CHANGES) && DISABLE_CWD_CHANGES != 0
1654   Вызывает checkf(false, TEXT("Attempting to call 'SetCurrentWorkingDirectoryToBaseDir' while DISABLE_CWD_CHANGES is set!"))
1655   Ветка препроцессора — #else
1656     Вызывает FPlatformMisc::CacheLaunchDir()
1660     Ветка препроцессора — #if DO_CHECK
1661       Объявляет — TCHAR SystemError[1024];
1664     Вызывает verifyf(::SetCurrentDirectoryW(BaseDir()), TEXT("Failed to set the working directory to '%s' (%s)"), BaseDir(), FWindowsPlatformMisc::GetSystemErrorMessage(SystemError, UE_ARRAY_COUNT(SystemError), 0))
```

<a id="sym-1205284"></a>

## FWindowsPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1671 · function

```
FString FWindowsPlatformProcess::GetCurrentWorkingDirectory()
```

AST · строки 1671–1693

```
1674 Объявляет — FString Buffer;
1675 Цикл — for (uint32 Length = 128;;)
1677   Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Buffer.GetCharArray();
1678   Вызывает CharArray.SetNumUninitialized(Length)
1680   Записывает в Length значение ::GetCurrentDirectoryW(CharArray.Num(), CharArray.GetData())
1681   Если (Length == 0)
1683     Вызывает Buffer.Reset()
1684     Выходит из ближайшего цикла или switch — break;
1686   Если (Length < (uint32)CharArray.Num())
1688     Вызывает CharArray.SetNum(Length + 1)
1689     Выходит из ближайшего цикла или switch — break;
1692 Возвращает Buffer
```

<a id="sym-1205285"></a>

## FWindowsPlatformProcess::ShaderWorkingDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1695 · function

```
const FString FWindowsPlatformProcess::ShaderWorkingDir()
```

AST · строки 1695–1698

```
1697 Возвращает (FString(FPlatformProcess::UserTempDir()) / TEXT("UnrealShaderWorkingDir/"))
```

<a id="sym-1205286"></a>

## FWindowsPlatformProcess::ExecutablePath

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1701 · function

```
const TCHAR * FWindowsPlatformProcess::ExecutablePath()
```

AST · строки 1701–1712

```
1703 Объявляет — static TCHAR Result[512] = {};
1704 Если ( !Result[0] )
1706   Если ( !GetModuleFileName( hInstance, Result, UE_ARRAY_COUNT(Result) ) )
1708     Записывает в Result[0] значение TCHAR('\0')
1711 Возвращает Result
```

<a id="sym-1205287"></a>

## FWindowsPlatformProcess::ExecutableName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1714 · function

```
const TCHAR * FWindowsPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST · строки 1714–1738

```
1716 Объявляет — static TCHAR Result[512] = {};
1717 Объявляет — static TCHAR ResultWithExt[512] = {};
1718 Если ( !Result[0] )
1721   Если ( GetModuleFileName( hInstance, Result, UE_ARRAY_COUNT(Result) ) != 0 )
1724     Объявляет — FString FileName = Result;
1725     Объявляет — FString FileNameWithExt = Result;
1726     Вызывает FCString::Strncpy( Result, *( FPaths::GetBaseFilename(FileName) ), UE_ARRAY_COUNT(Result) )
1727     Вызывает FCString::Strncpy( ResultWithExt, *( FPaths::GetCleanFilename(FileNameWithExt) ), UE_ARRAY_COUNT(ResultWithExt) )
1730   Иначе
1732     Вызывает FMemory::Memzero( Result, sizeof( Result ) )
1733     Вызывает FMemory::Memzero( ResultWithExt, sizeof( ResultWithExt ) )
1737 Возвращает (bRemoveExtension ? Result : ResultWithExt)
```

<a id="sym-1205288"></a>

## FWindowsPlatformProcess::GetModuleExtension

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1740 · function

```
const TCHAR * FWindowsPlatformProcess::GetModuleExtension()
```

Возвращает результат TEXT с аргументами "dll". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1743

```
1742 Возвращает TEXT("dll")
```

<a id="sym-1205289"></a>

## FWindowsPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1745 · function

```
const TCHAR * FWindowsPlatformProcess::GetBinariesSubdirectory()
```

Возвращает результат TEXT с аргументами "Win64". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1745–1748

```
1747 Возвращает TEXT("Win64")
```

<a id="sym-1205290"></a>

## FWindowsPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1750 · function

```
const FString FWindowsPlatformProcess::GetModulesDirectory()
```

AST · строки 1750–1772

```
1752 Объявляет — static TCHAR Result[MAX_PATH];
1753 Если (Result[0] == 0)
1756   Объявляет — HMODULE hCurrentModule;
1757   Если (GetModuleHandleEx(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCWSTR)&GetModulesDirectory, &hCurrentModule) == 0)
1759     Записывает в hCurrentModule значение hInstance
1763   Вызывает GetModuleFileName(hCurrentModule, Result, UE_ARRAY_COUNT(Result))
1764   Записывает в *FCString::Strrchr(Result, '\\') значение 0
1767   Объявляет — FString Buffer = Result;
1768   Вызывает FPaths::MakeStandardFilename(Buffer)
1769   Вызывает FCString::Strcpy(Result, *Buffer)
1771 Возвращает Result
```

<a id="sym-1205291"></a>

## FWindowsPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1774 · function

```
bool FWindowsPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms,ELaunchVerb::Type Verb,bool bPromptToOpenOnFailure)
```

AST с фрагментами · строки 1774–1800

```
1776 Объявляет — const TCHAR* VerbString = Verb == ELaunchVerb::Edit ? TEXT("edit") : TEXT("open");
1779 Вызывает UE_LOGF(LogWindows, Log, "LaunchFileInExternalEditor %ls %ls", FileName, Parms ? Parms : TEXT("") )
1780 Объявляет — HINSTANCE Code = ::ShellExecuteW( NULL, VerbString, FileName, Parms ? Parms : TEXT(""), TEXT(""), SW_SHOWNORMAL );
1782 Вызывает UE_LOG(LogWindows, Log, TEXT("Launch application code for %s %s: %" PTRINT_FMT), FileName, Parms ? Parms : TEXT(""), (PTRINT)Code )
1785 Если ((PTRINT)Code == SE_ERR_NOASSOC || (PTRINT)Code == SE_ERR_ASSOCINCOMPLETE)
1787   Записывает в Code значение ::ShellExecuteW(NULL, NULL, FileName, NULL, NULL, SW_SHOW)
1793 Если (bPromptToOpenOnFailure && ((PTRINT)Code == SE_ERR_NOASSOC || (PTRINT)Code == SE_ERR_ASSOCINCOMPLETE))
1795   Записывает в Code значение ::ShellExecuteW( NULL, VerbString, TEXT("RUNDLL32.EXE"), *FString::Printf( TEXT("shell32.dll,OpenAs_RunDLL %s"), FileName ), TEXT(""), SW_SHOWNORMAL )
1799 Возвращает ((PTRINT)Code > 32)
```

<a id="sym-1205292"></a>

## FWindowsPlatformProcess::ExploreFolder

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1803 · function

```
void FWindowsPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

AST · строки 1803–1817

```
1805 Если (IPlatformFile::GetPlatformPhysical().DirectoryExists( FilePath ))
1808   Вызывает ::ShellExecuteW( NULL, TEXT("explore"), FilePath, NULL, NULL, SW_SHOWNORMAL )
1810 Иначе
1813   Объявляет — FString NativeFilePath = FString(FilePath).Replace(TEXT("/"), TEXT("\\"));
1814   Объявляет — FString Parameters = FString::Printf( TEXT("/select,%s"), *NativeFilePath);
1815   Вызывает ::ShellExecuteW( NULL, TEXT("open"), TEXT("explorer.exe"), *Parameters, NULL, SW_SHOWNORMAL )
```

<a id="sym-1205293"></a>

## FWindowsPlatformProcess::ResolveNetworkPath

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1828 · function

```
bool FWindowsPlatformProcess::ResolveNetworkPath(FString InUNCPath,FString & OutPath)
```

AST · строки 1828–1865

```
1832 Объявляет — uint32 ComputerNameSize = MAX_COMPUTERNAME_LENGTH;
1833 Объявляет — TCHAR ComputerName[MAX_COMPUTERNAME_LENGTH + 3] = { TEXT('\\'), TEXT('\\'), TEXT('\0'), };
1835 Если ( GetComputerName( ComputerName + 2, (::DWORD*)&ComputerNameSize ) )
1838   Если ( InUNCPath.StartsWith( ComputerName ) )
1841     Объявляет — int32 ComputerNameLen = FCString::Strlen( ComputerName );
1842     Объявляет — int32 ShareNameLen = InUNCPath.Find( TEXT( "\\" ), ESearchCase::CaseSensitive, ESearchDir::FromStart, ComputerNameLen + 1 ) - ComputerNameLen - 1;
1843     Объявляет — FString ShareName = InUNCPath.Mid( ComputerNameLen + 1, ShareNameLen );
1846     Объявляет — SHARE_INFO_2* BufPtr = NULL;
1847     Объявляет — ::NET_API_STATUS res;
1850     Если ( ( res = NetShareGetInfo( NULL, ShareName.GetCharArray().GetData(), 2, (LPBYTE*)&BufPtr ) ) == ERROR_SUCCESS )
1853       Записывает в OutPath значение FString( BufPtr->shi2_path ) + InUNCPath.Mid( ComputerNameLen + 1 + ShareNameLen )
1856       Вызывает NetApiBufferFree(BufPtr)
1858       Возвращает true
1864 Возвращает false
```

<a id="sym-1205294"></a>

## FWindowsPlatformProcess::Sleep

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1867 · function

```
void FWindowsPlatformProcess::Sleep(float Seconds)
```

AST · строки 1867–1872

```
1869 Вызывает SCOPE_CYCLE_COUNTER( STAT_Sleep )
1870 Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope;
1871 Вызывает SleepNoStats( Seconds )
```

<a id="sym-1205295"></a>

## FWindowsPlatformProcess::SleepNoStats

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1874 · function

```
void FWindowsPlatformProcess::SleepNoStats(float Seconds)
```

AST · строки 1874–1885

```
1876 Объявляет — uint32 Milliseconds = (uint32)(Seconds * 1000.0);
1877 Если (Milliseconds == 0)
1879   Вызывает ::SwitchToThread()
1881 Иначе
1883   Вызывает ::Sleep(Milliseconds)
```

<a id="sym-1205296"></a>

## FWindowsPlatformProcess::SleepInfinite

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1887 · function

```
void FWindowsPlatformProcess::SleepInfinite()
```

AST · строки 1887–1893

```
1889 Цикл с условием — while (true)
1891   Вызывает ::Sleep(INFINITE)
```

<a id="sym-1205297"></a>

## FWindowsPlatformProcess::YieldThread

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1895 · function

```
void FWindowsPlatformProcess::YieldThread()
```

AST · строки 1895–1898

```
1897 Вызывает ::SwitchToThread()
```

<a id="sym-1205298"></a>

## FWindowsPlatformProcess::CreateSynchEvent

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1902 · function

```
FEvent * FWindowsPlatformProcess::CreateSynchEvent(bool bIsManualReset)
```

AST с фрагментами · строки 1902–1927

```
1905 Объявляет — const bool bIsMultithread = FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::SupportsMultithreadingPostFork();
1908 Объявляет — FEvent* Event = NULL;
1909 Если (bIsMultithread)
1911   Записывает в Event значение new FEventWin()
1913 Иначе
1916   Записывает в Event значение new FSingleThreadEvent()
1919 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1926 Возвращает Event
```

<a id="sym-1205299"></a>

## FEventWin::Wait

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1931 · function

```
bool FEventWin::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats)
```

AST · строки 1931–1942

```
1933 Вызывает WaitForStats()
1935 Вызывает SCOPE_CYCLE_COUNTER( STAT_EventWait )
1936 Вызывает CSV_SCOPED_WAIT(WaitTime)
1937 Вызывает check(Event)
1939 Объявляет — LowLevelTasks::FOversubscriptionScope _(WaitTime != 0);
1940 Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope( bIgnoreThreadIdleStats );
1941 Возвращает (WaitForSingleObject( Event, WaitTime ) == WAIT_OBJECT_0)
```

<a id="sym-1205300"></a>

## FEventWin::Trigger

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1944 · function

```
void FEventWin::Trigger()
```

AST · строки 1944–1949

```
1946 Вызывает TriggerForStats()
1947 Вызывает check( Event )
1948 Вызывает SetEvent( Event )
```

<a id="sym-1205301"></a>

## FEventWin::Reset

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1951 · function

```
void FEventWin::Reset()
```

AST · строки 1951–1956

```
1953 Вызывает ResetForStats()
1954 Вызывает check( Event )
1955 Вызывает ResetEvent( Event )
```

<a id="sym-1205302"></a>

## FWindowsPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1962 · function

```
FRunnableThread * FWindowsPlatformProcess::CreateRunnableThread()
```

AST · строки 1962–1965

```
1964 Возвращает new FRunnableThreadWin()
```

<a id="sym-1205303"></a>

## FWindowsPlatformProcess::ClosePipe

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1967 · function

```
void FWindowsPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

AST · строки 1967–1977

```
1969 Если ( ReadPipe != NULL && ReadPipe != INVALID_HANDLE_VALUE )
1971   Вызывает ::CloseHandle(ReadPipe)
1973 Если ( WritePipe != NULL && WritePipe != INVALID_HANDLE_VALUE )
1975   Вызывает ::CloseHandle(WritePipe)
```

<a id="sym-1205304"></a>

## FWindowsPlatformProcess::CreatePipe

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1979 · function

```
bool FWindowsPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal)
```

AST · строки 1979–1994

```
1981 Объявляет — SECURITY_ATTRIBUTES Attr = { sizeof(SECURITY_ATTRIBUTES), NULL, true };
1983 Если (!::CreatePipe(&ReadPipe, &WritePipe, &Attr, 0))
1985   Возвращает false
1988 Если (!::SetHandleInformation(bWritePipeLocal ? WritePipe : ReadPipe, HANDLE_FLAG_INHERIT, 0))
1990   Возвращает false
1993 Возвращает true
```

<a id="sym-1205305"></a>

## FWindowsPlatformProcess::ReadPipe

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 1996 · function

```
FString FWindowsPlatformProcess::ReadPipe(void * ReadPipe)
```

AST · строки 1996–2012

```
1999 Объявляет — ::DWORD BytesAvailable;
2000 Если (::PeekNamedPipe(ReadPipe, nullptr, 0, nullptr, &BytesAvailable, nullptr) && BytesAvailable)
2002   Объявляет — TUtf8StringBuilder<256> Buffer;
2003   Вызывает Buffer.AddUninitialized(int32(BytesAvailable))
2004   Объявляет — ::DWORD BytesRead;
2005   Если (::ReadFile(ReadPipe, Buffer.GetData(), BytesAvailable, &BytesRead, nullptr))
2007     Возвращает FString{Buffer.ToView().Left(int32(BytesRead))}
2011 Возвращает {}
```

<a id="sym-1205306"></a>

## FWindowsPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2014 · function

```
bool FWindowsPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

AST · строки 2014–2037

```
2016 Объявляет — uint32 BytesAvailable = 0;
2017 Если (::PeekNamedPipe(ReadPipe, NULL, 0, NULL, (::DWORD*)&BytesAvailable, NULL) && (BytesAvailable > 0))
2019   Вызывает Output.SetNumUninitialized(BytesAvailable)
2020   Объявляет — uint32 BytesRead = 0;
2021   Если (::ReadFile(ReadPipe, Output.GetData(), BytesAvailable, (::DWORD*)&BytesRead, NULL))
2023     Если (BytesRead < BytesAvailable)
2025       Вызывает Output.SetNum(BytesRead)
2028     Возвращает true
2030   Иначе
2032     Вызывает Output.Empty()
2036 Возвращает false
```

<a id="sym-1205307"></a>

## FWindowsPlatformProcess::WritePipe

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2039 · function

```
bool FWindowsPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten)
```

AST · строки 2039–2066

```
2042 Объявляет — int32 MessageLen = Message.Len();
2043 Если (MessageLen == 0 || WritePipe == nullptr)
2045   Возвращает false
2049 Объявляет — const TCHAR* MessagePtr = *Message;
2050 Объявляет — int32 BytesAvailable = FPlatformString::ConvertedLength<UTF8CHAR>(MessagePtr, MessageLen);
2051 Объявляет — UTF8CHAR* Buffer = new UTF8CHAR[BytesAvailable + 2];
2052 Записывает в *FPlatformString::Convert(Buffer, BytesAvailable, MessagePtr, MessageLen) значение (UTF8CHAR)'\n'
2055 Объявляет — uint32 BytesWritten = 0;
2056 Объявляет — bool bIsWritten = !!WriteFile(WritePipe, Buffer, BytesAvailable + 1, (::DWORD*)&BytesWritten, nullptr);
2059 Если (OutWritten)
2061   Записывает в *OutWritten значение StringCast<TCHAR>(Buffer, BytesWritten).Get()
2064 Операция — delete[] Buffer
2065 Возвращает bIsWritten
```

<a id="sym-1205308"></a>

## FWindowsPlatformProcess::WritePipe

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2068 · function

```
bool FWindowsPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength)
```

AST · строки 2068–2087

```
2071 Если ((DataLength == 0) || (WritePipe == nullptr))
2073   Возвращает false
2077 Объявляет — uint32 BytesWritten = 0;
2078 Объявляет — bool bIsWritten = !!WriteFile(WritePipe, Data, DataLength, (::DWORD*)&BytesWritten, nullptr);
2081 Если (OutDataLength)
2083   Записывает в *OutDataLength значение (int32)BytesWritten
2086 Возвращает bIsWritten
```

<a id="sym-1205309"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2091 · function

```
FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore(const FString & InName,HANDLE InSemaphore)
```

Границы Ctags · строки 2091–2094

```
2093 Пустое тело функции.
```

<a id="sym-1205310"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2096 · function

```
FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore(const TCHAR * InName,Windows::HANDLE InSemaphore)
```

Границы Ctags · строки 2096–2101

```
2099 Пустое тело функции.
```

<a id="sym-1205311"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::~FWindowsSemaphore

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2103 · function

```
FWindowsPlatformProcess::FWindowsSemaphore::~FWindowsSemaphore()
```

Границы Ctags · строки 2103–2106

```
2104 Пустое тело функции.
```

<a id="sym-1205312"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::Lock

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2108 · function

```
void FWindowsPlatformProcess::FWindowsSemaphore::Lock()
```

Границы Ctags · строки 2108–2120

```
2110 Вызывает check(Semaphore)
2111 Объявляет — DWORD WaitResult = WaitForSingleObject(Semaphore, INFINITE);
2112 Если (WaitResult != WAIT_OBJECT_0)
2114   Объявляет — DWORD ErrNo = GetLastError();
2115   Вызывает UE_LOGF(LogHAL, Warning, "WaitForSingleObject(,INFINITE) for semaphore '%ls' failed with return code 0x%08x and LastError = %d", GetName(), WaitResult, ErrNo)
```

<a id="sym-1205313"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::TryLock

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2122 · function

```
bool FWindowsPlatformProcess::FWindowsSemaphore::TryLock(uint64 NanosecondsToWait)
```

Границы Ctags · строки 2122–2137

```
2124 Вызывает check(Semaphore)
2125 Объявляет — DWORD MillisecondsToWait = NanosecondsToWait / 1000000ULL;
2126 Объявляет — DWORD WaitResult = WaitForSingleObject(Semaphore, MillisecondsToWait);
2127 Если (WaitResult != WAIT_OBJECT_0 && WaitResult != WAIT_TIMEOUT)
2129   Объявляет — DWORD ErrNo = GetLastError();
2130   Вызывает UE_LOGF(LogHAL, Warning, "WaitForSingleObject(,INFINITE) for semaphore '%ls' failed with return code 0x%08x and LastError = %d", GetName(), WaitResult, ErrNo)
2136 Возвращает WaitResult == WAIT_OBJECT_0
```

<a id="sym-1205314"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::Unlock

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2139 · function

```
void FWindowsPlatformProcess::FWindowsSemaphore::Unlock()
```

Границы Ctags · строки 2139–2149

```
2141 Вызывает check(Semaphore)
2142 Если (!ReleaseSemaphore(Semaphore, 1, NULL))
2144   Объявляет — DWORD ErrNo = GetLastError();
2145   Вызывает UE_LOGF(LogHAL, Warning, "ReleaseSemaphore(,ReleaseCount=1,) for semaphore '%ls' failed with LastError = %d", GetName(), ErrNo)
```

<a id="sym-1205315"></a>

## FWindowsPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2151 · function

```
FWindowsPlatformProcess::FSemaphore * FWindowsPlatformProcess::NewInterprocessSynchObject(const FString & Name,bool bCreate,uint32 MaxLocks)
```

Возвращает результат NewInterprocessSynchObject с аргументами *Name, bCreate, MaxLocks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2151–2154

```
2153 Возвращает NewInterprocessSynchObject(*Name, bCreate, MaxLocks)
```

<a id="sym-1205316"></a>

## FWindowsPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2156 · function

```
FWindowsPlatformProcess::FSemaphore * FWindowsPlatformProcess::NewInterprocessSynchObject(const TCHAR * Name,bool bCreate,uint32 MaxLocks)
```

AST · строки 2156–2201

```
2158 Объявляет — HANDLE Semaphore = NULL;
2160 Если (bCreate)
2162   Записывает в Semaphore значение CreateSemaphore(NULL, MaxLocks, MaxLocks, Name)
2163   Если (NULL == Semaphore)
2165     Объявляет — DWORD ErrNo = GetLastError();
2166     Вызывает UE_LOGF(LogHAL, Warning, "CreateSemaphore(Attrs=NULL, InitialValue=%d, MaxValue=%d, Name='%ls') failed with LastError = %d", MaxLocks, MaxLocks, Name, ErrNo)
2170     Возвращает NULL
2173 Иначе
2175   Объявляет — DWORD AccessRights = SYNCHRONIZE | SEMAPHORE_MODIFY_STATE;
2176   Записывает в Semaphore значение OpenSemaphore(AccessRights, false, Name)
2177   Если (NULL == Semaphore)
2179     Объявляет — const DWORD ErrNo = GetLastError();
2184     Если (ErrNo == ERROR_FILE_NOT_FOUND)
2186       Вызывает UE_LOGF(LogHAL, Verbose, "OpenSemaphore(AccessRights=0x%08x, bInherit=false, Name='%ls') returned ERROR_FILE_NOT_FOUND (LastError = %d)", AccessRights, Name, ErrNo)
2189     Иначе
2191       Вызывает UE_LOGF(LogHAL, Warning, "OpenSemaphore(AccessRights=0x%08x, bInherit=false, Name='%ls') failed with LastError = %d", AccessRights, Name, ErrNo)
2195     Возвращает NULL
2198 Вызывает check(Semaphore)
2200 Возвращает new FWindowsSemaphore(Name, Semaphore)
```

<a id="sym-1205317"></a>

## FWindowsPlatformProcess::DeleteInterprocessSynchObject

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2203 · function

```
bool FWindowsPlatformProcess::DeleteInterprocessSynchObject(FSemaphore * Object)
```

AST · строки 2203–2231

```
2205 Если (NULL == Object)
2207   Возвращает false
2210 Объявляет — FWindowsSemaphore * WinSem = static_cast< FWindowsSemaphore * >(Object);
2211 Вызывает check( WinSem )
2213 Объявляет — HANDLE Semaphore = WinSem->GetSemaphore();
2214 Объявляет — bool bSucceeded = false;
2215 Если (Semaphore)
2217   Записывает в bSucceeded значение (CloseHandle(Semaphore) == TRUE)
2218   Если (!bSucceeded)
2220     Объявляет — DWORD ErrNo = GetLastError();
2221     Вызывает UE_LOGF(LogHAL, Warning, "CloseHandle() for semaphore '%ls' failed with LastError = %d", Object->GetName(), ErrNo)
2228 Операция — delete WinSem
2230 Возвращает bSucceeded
```

<a id="sym-1205318"></a>

## FWindowsPlatformProcess::Daemonize

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2233 · function

```
bool FWindowsPlatformProcess::Daemonize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2233–2237

```
2236 Возвращает true
```

<a id="sym-1205319"></a>

## FWindowsPlatformProcess::SetupAudioThread

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2239 · function

```
void FWindowsPlatformProcess::SetupAudioThread()
```

AST · строки 2239–2242

```
2241 Вызывает ensure(FPlatformMisc::CoInitialize())
```

<a id="sym-1205320"></a>

## FWindowsPlatformProcess::TeardownAudioThread

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2244 · function

```
void FWindowsPlatformProcess::TeardownAudioThread()
```

Передаёт управление FPlatformMisc::CoUninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2244–2247

```
2246 Вызывает FPlatformMisc::CoUninitialize()
```

<a id="sym-1205321"></a>

## MapRvaToPointer

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2258 · function

```
const void * MapRvaToPointer(const IMAGE_DOS_HEADER * Header,const IMAGE_NT_HEADERS * NtHeader,size_t Rva)
```

AST · строки 2258–2270

```
2260 Объявляет — const IMAGE_SECTION_HEADER *SectionHeaders = (const IMAGE_SECTION_HEADER*)(NtHeader + 1);
2261 Цикл — for(size_t SectionIdx = 0; SectionIdx < NtHeader->FileHeader.NumberOfSections; SectionIdx++)
2263   Объявляет — const IMAGE_SECTION_HEADER *SectionHeader = SectionHeaders + SectionIdx;
2264   Если (Rva >= SectionHeader->VirtualAddress && Rva < SectionHeader->VirtualAddress + SectionHeader->SizeOfRawData)
2266     Возвращает (const BYTE*)Header + SectionHeader->PointerToRawData + (Rva - SectionHeader->VirtualAddress)
2269 Возвращает NULL
```

<a id="sym-1205322"></a>

## ReadLibraryImportsFromMemory

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2278 · function

```
bool ReadLibraryImportsFromMemory(const IMAGE_DOS_HEADER * Header,TArray<FString> & ImportNames)
```

AST · строки 2278–2310

```
2280 Объявляет — bool bResult = false;
2281 Если (Header->e_magic == IMAGE_DOS_SIGNATURE)
2283   Объявляет — IMAGE_NT_HEADERS *NtHeader = (IMAGE_NT_HEADERS*)((BYTE*)Header + Header->e_lfanew);
2284   Если (NtHeader->Signature == IMAGE_NT_SIGNATURE)
2287     Объявляет — IMAGE_DATA_DIRECTORY *ImportDirectoryEntry = &NtHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
2290     Объявляет — IMAGE_IMPORT_DESCRIPTOR *ImportDescriptors = (IMAGE_IMPORT_DESCRIPTOR*)MapRvaToPointer(Header, NtHeader, ImportDirectoryEntry->VirtualAddress);
2291     Цикл — for(size_t ImportIdx = 0; ImportIdx * sizeof(IMAGE_IMPORT_DESCRIPTOR) < ImportDirectoryEntry->Size; ImportIdx++)
2293       Объявляет — IMAGE_IMPORT_DESCRIPTOR *ImportDescriptor = ImportDescriptors + ImportIdx;
2296       Если (ImportDescriptor->Characteristics == 0 && ImportDescriptor->TimeDateStamp == 0 && ImportDescriptor->ForwarderChain == 0 && ImportDescriptor->Name == 0 && ImportDescriptor->FirstThunk == 0)
2297         Выходит из ближайшего цикла или switch — break;
2299       Если (ImportDescriptor->Name != 0)
2301         Объявляет — const char *ImportName = (const char*)MapRvaToPointer(Header, NtHeader, ImportDescriptor->Name);
2302         Вызывает ImportNames.Add(ImportName)
2306     Записывает в bResult значение true
2309 Возвращает bResult
```

<a id="sym-1205323"></a>

## ReadLibraryImports

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2318 · function

```
bool ReadLibraryImports(const TCHAR * FileName,TArray<FString> & ImportNames)
```

AST · строки 2318–2342

```
2320 Объявляет — bool bResult = false;
2323 Объявляет — HANDLE NewFileHandle = CreateFile(FileName, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
2324 Если (NewFileHandle != INVALID_HANDLE_VALUE)
2326   Объявляет — HANDLE NewFileMappingHandle = CreateFileMapping(NewFileHandle, NULL, PAGE_READONLY, 0, 0, NULL);
2327   Если (NewFileMappingHandle != NULL)
2329     Объявляет — void* NewData = MapViewOfFile(NewFileMappingHandle, FILE_MAP_READ, 0, 0, 0);
2330     Если (NewData != NULL)
2332       Объявляет — const IMAGE_DOS_HEADER* Header = (const IMAGE_DOS_HEADER*)NewData;
2333       Записывает в bResult значение ReadLibraryImportsFromMemory(Header, ImportNames)
2334       Вызывает UnmapViewOfFile(NewData)
2336     Вызывает CloseHandle(NewFileMappingHandle)
2338   Вызывает CloseHandle(NewFileHandle)
2341 Возвращает bResult
```

<a id="sym-1205324"></a>

## FWindowsPlatformProcess::ResolveImport

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2344 · function

```
bool FWindowsPlatformProcess::ResolveImport(const FString & Name,TConstArrayView<FString> SearchPaths,FString & OutFileName)
```

AST · строки 2344–2408

```
2346 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
2347 Объявляет — auto SearchPathsFunc = [&PlatformFile, &OutFileName, &SearchPaths, &Name](int StartIdx, int EndIdx) { for (int Idx = StartIdx; Idx < EndIdx; Idx++) { TStringBuilder<MAX_PATH> FileName; FPathViews::Append(FileName, SearchPaths[Idx], Name); if (PlatformFile.FileExists(*FileName)) { OutFileName = FPaths::ConvertRelativePathToFull(*FileName); return true; } } return false; };
2365 Объявляет — const int FirstAddedSearchPathIdx = 1 + ((DllDirectoryStack.Num() > 0) ? 1 : 0);
2366 Если (SearchPathsFunc(0, FirstAddedSearchPathIdx))
2368   Возвращает true
2372 Объявляет — FName DllName(*Name, FNAME_Find);
2373 Если (DllName != NAME_None)
2375   Если (TArray<FString>* CachedPaths = SearchPathDllCache.Find(DllName))
2377     Цикл — for (auto Itr = CachedPaths->CreateIterator(); Itr; ++Itr)
2379       Объявляет — const FString& FoundPath = *Itr;
2381       Если (PlatformFile.FileExists(*FoundPath))
2383         Записывает в OutFileName значение FoundPath
2384         Возвращает true
2386       Иначе
2389         Вызывает Itr.RemoveCurrent()
2394     Если (CachedPaths->Num() == 0)
2396       Вызывает SearchPathDllCache.Remove(DllName)
2402 Если (SearchPathsFunc(FirstAddedSearchPathIdx, SearchPaths.Num()))
2404   Возвращает true
2407 Возвращает false
```

<a id="sym-1205325"></a>

## FWindowsPlatformProcess::ResolveImport::__anone501fdd40502

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2348 · function

```
FWindowsPlatformProcess::ResolveImport::__anone501fdd40502(int StartIdx, int EndIdx)
```

Лямбда AST · строки 2348–2360

```
2347 Захват лямбды — [&PlatformFile, &OutFileName, &SearchPaths, &Name]
2349 Цикл — for (int Idx = StartIdx; Idx < EndIdx; Idx++)
2351   Объявляет — TStringBuilder<MAX_PATH> FileName;
2352   Вызывает FPathViews::Append(FileName, SearchPaths[Idx], Name)
2353   Если (PlatformFile.FileExists(*FileName))
2355     Записывает в OutFileName значение FPaths::ConvertRelativePathToFull(*FileName)
2356     Возвращает true
2359 Возвращает false
```

<a id="sym-1205326"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2412 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,ResolveMissingImports,NoSync)
```

Границы Ctags · строки 2412–2451

```
2420 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2421   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, ResolveMissingImports, CpuChannel) << ResolveMissingImports.Name(*FileName)
2426 Объявляет — TArray<FString> ImportNames;
2427 Если (ReadLibraryImports(*FileName, ImportNames))
2430   Цикл — for(int Idx = 0; Idx < ImportNames.Num(); Idx++)
2432     Объявляет — const FString &ImportName = ImportNames[Idx];
2433     Если (!VisitedImportNames.Contains(ImportName))
2436       Вызывает VisitedImportNames.Add(ImportName)
2439       Если (GetModuleHandle(*ImportName) == NULL)
2441         Объявляет — FString ImportFileName;
2442         Если (ResolveImport(*ImportName, SearchPaths, ImportFileName))
2444           Вызывает ResolveMissingImportsRecursive(ImportFileName, SearchPaths, ImportFileNames, VisitedImportNames)
2445           Вызывает ImportFileNames.Add(ImportFileName)
```

<a id="sym-1205327"></a>

## LogImportDiagnostics

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2459 · function

```
void LogImportDiagnostics(const FString & FileName,TConstArrayView<FString> SearchPaths)
```

AST · строки 2459–2481

```
2461 Объявляет — TArray<FString> ImportNames;
2462 Если (ReadLibraryImports(*FileName, ImportNames))
2464   Объявляет — bool bIncludeSearchPaths = false;
2465   Перебор — for(const FString& ImportName : ImportNames)
2467     Если (GetModuleHandle(*ImportName) == nullptr)
2469       Вызывает UE_LOGF(LogWindows, Log, "  Missing import: %ls", *ImportName)
2470       Записывает в bIncludeSearchPaths значение true
2473   Если (bIncludeSearchPaths)
2475     Перебор — for (const FString& SearchPath : SearchPaths)
2477       Вызывает UE_LOGF(LogWindows, Log, "  Looked in: %ls", *SearchPath)
```

<a id="sym-1205328"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2485 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,Windows_LoadLibrary,NoSync)
```

Границы Ctags · строки 2485–2581

```
2493 Вызывает UE_SCOPED_IO_ACTIVITY(*WriteToString<256>("Loading Dll ", FileName))
2496 Объявляет — FString FullFileName = FileName;
2497 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
2498 Если (PlatformFile.FileExists(*FullFileName))
2501   Записывает в FullFileName значение FPaths::ConvertRelativePathToFull(FullFileName)
2504   Если (void* Handle = GetModuleHandle(*FullFileName))
2506     Возвращает Handle
2511   Объявляет — TSet<FString> VisitedImportNames;
2514   Объявляет — TArray<FString> ImportFileNames;
2515   Вызывает ResolveMissingImportsRecursive(*FullFileName, SearchPaths, ImportFileNames, VisitedImportNames)
2517   Объявляет — TArray<TTuple<FString, DWORD>> ImportFailed;
2520   Перебор — for (const FString& ImportFileName : ImportFileNames)
2522     Если (!GetModuleHandle(*ImportFileName))
2524       Объявляет — const void* DependencyHandle = [&ImportFileName]() { #if CPUPROFILERTRACE_ENABLED UE_TRACE_LOG_SCOPED_T(Cpu, Windows_LoadLibrary, CpuChannel) << Windows_LoadLibrary.Name(*ImportFileName); #endif // CPUPROFILERTRACE_ENABLED return LoadLibrary(*ImportFileName); }();
2533       Если (DependencyHandle)
2535         Вызывает UE_LOGF(LogWindows, Verbose, "Preloaded '%ls'", *ImportFileName)
2537       Иначе
2539         Вызывает ImportFailed.Add({ImportFileName, GetLastError()})
2544   Перебор — for (const auto& Import : ImportFailed)
2546     Если (!GetModuleHandle(*Import.Key))
2548       Вызывает UE_LOGF(LogWindows, Log, "Failed to preload '%ls' (GetLastError=%d)", *Import.Key, Import.Value)
2549       Вызывает LogImportDiagnostics(Import.Key, SearchPaths)
2555 Объявляет — void* Handle = [&FullFileName]() { #if CPUPROFILERTRACE_ENABLED UE_TRACE_LOG_SCOPED_T(Cpu, Windows_LoadLibrary, CpuChannel) << Windows_LoadLibrary.Name(*FullFileName); #endif // CPUPROFILERTRACE_ENABLED return LoadLibrary(*FullFileName); }();
2564 Если (Handle)
2566   Вызывает UE_LOGF(LogWindows, Verbose, "Loaded %ls", *FullFileName)
2568 Иначе
2570   Вызывает UE_LOGF(LogWindows, Log, "Failed to load '%ls' (GetLastError=%d)", *FileName, ::GetLastError())
2571   Если (PlatformFile.FileExists(*FileName))
2573     Вызывает LogImportDiagnostics(FileName, SearchPaths)
2575   Иначе
2577     Вызывает UE_LOGF(LogWindows, Log, "File '%ls' does not exist", *FileName)
2580 Возвращает Handle
```

<a id="sym-1205329"></a>

## UE_TRACE_EVENT_BEGIN::__anone501fdd40602

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2525 · function

```
UE_TRACE_EVENT_BEGIN::__anone501fdd40602()
```

Лямбда AST · строки 2525–2531

```
2524 Захват лямбды — [&ImportFileName]
2526 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2527   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, Windows_LoadLibrary, CpuChannel) << Windows_LoadLibrary.Name(*ImportFileName)
2530 Возвращает LoadLibrary(*ImportFileName)
```

<a id="sym-1205330"></a>

## UE_TRACE_EVENT_BEGIN::__anone501fdd40702

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2556 · function

```
UE_TRACE_EVENT_BEGIN::__anone501fdd40702()
```

Лямбда AST · строки 2556–2562

```
2555 Захват лямбды — [&FullFileName]
2557 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2558   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, Windows_LoadLibrary, CpuChannel) << Windows_LoadLibrary.Name(*FullFileName)
2561 Возвращает LoadLibrary(*FullFileName)
```

<a id="sym-1205331"></a>

## FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2583 · function

```
FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator()
```

Границы Ctags · строки 2583–2588

```
2585 Записывает в SnapshotHandle значение ::CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
2586 Записывает в CurrentEntry значение new PROCESSENTRY32()
2587 Записывает в CurrentEntry->dwSize значение 0
```

<a id="sym-1205332"></a>

## FWindowsPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2590 · function

```
FWindowsPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

Границы Ctags · строки 2590–2594

```
2592 Вызывает ::CloseHandle(SnapshotHandle)
2593 Операция — delete CurrentEntry
```

<a id="sym-1205333"></a>

## FWindowsPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2596 · function

```
FWindowsPlatformProcess::FProcEnumInfo::FProcEnumInfo(const PROCESSENTRY32 & InInfo)
```

Границы Ctags · строки 2596–2600

```
2598 Пустое тело функции.
```

<a id="sym-1205334"></a>

## FWindowsPlatformProcess::FProcEnumInfo::~FProcEnumInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2602 · function

```
FWindowsPlatformProcess::FProcEnumInfo::~FProcEnumInfo()
```

Границы Ctags · строки 2602–2605

```
2604 Операция — delete Info
```

<a id="sym-1205335"></a>

## FWindowsPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2607 · function

```
bool FWindowsPlatformProcess::FProcEnumerator::MoveNext()
```

Границы Ctags · строки 2607–2617

```
2609 Если (CurrentEntry->dwSize == 0)
2611   Записывает в CurrentEntry->dwSize значение sizeof(PROCESSENTRY32)
2613   Возвращает ::Process32First(SnapshotHandle, CurrentEntry) == TRUE
2616 Возвращает ::Process32Next(SnapshotHandle, CurrentEntry) == TRUE
```

<a id="sym-1205336"></a>

## FWindowsPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2619 · function

```
FWindowsPlatformProcess::FProcEnumInfo FWindowsPlatformProcess::FProcEnumerator::GetCurrent() const
```

Возвращает результат FProcEnumInfo с аргументами *CurrentEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2619–2622

```
2621 Возвращает FProcEnumInfo(*CurrentEntry)
```

<a id="sym-1205337"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2624 · function

```
uint32 FWindowsPlatformProcess::FProcEnumInfo::GetPID() const
```

Границы Ctags · строки 2624–2627

```
2626 Возвращает Info->th32ProcessID
```

<a id="sym-1205338"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2629 · function

```
uint32 FWindowsPlatformProcess::FProcEnumInfo::GetParentPID() const
```

Границы Ctags · строки 2629–2632

```
2631 Возвращает Info->th32ParentProcessID
```

<a id="sym-1205339"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2634 · function

```
FString FWindowsPlatformProcess::FProcEnumInfo::GetName() const
```

Границы Ctags · строки 2634–2637

```
2636 Возвращает Info->szExeFile
```

<a id="sym-1205340"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2639 · function

```
FString FWindowsPlatformProcess::FProcEnumInfo::GetFullPath() const
```

Границы Ctags · строки 2639–2642

```
2641 Возвращает GetApplicationName(GetPID())
```

<a id="sym-1205341"></a>

## FWindowsPlatformProcess::SetupGameThread

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2644 · function

```
void FWindowsPlatformProcess::SetupGameThread()
```

AST · строки 2644–2647

```
2646 Вызывает SetThreadName(TEXT("GameThread"))
```

<a id="sym-1205342"></a>

## FWindowsPlatformProcess::IsFirstInstance

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2649 · function

```
bool FWindowsPlatformProcess::IsFirstInstance()
```

AST · строки 2649–2655

```
2653 Объявляет — static bool bIsFirstInstance = WindowsPlatformProcess::MakeNamedMutex(FCommandLine::Get());
2654 Возвращает bIsFirstInstance
```

<a id="sym-1205343"></a>

## FWindowsPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2657 · function

```
void FWindowsPlatformProcess::CeaseBeingFirstInstance()
```

Передаёт управление WindowsPlatformProcess::ReleaseNamedMutex без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2657–2661

```
2660 Вызывает WindowsPlatformProcess::ReleaseNamedMutex()
```

<a id="sym-1205344"></a>

## FWindowsPlatformProcess::TryGetMemoryUsage

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2663 · function

```
bool FWindowsPlatformProcess::TryGetMemoryUsage(FProcHandle & ProcessHandle,FPlatformProcessMemoryStats & OutStats)
```

AST · строки 2663–2684

```
2665 Объявляет — PROCESS_MEMORY_COUNTERS ProcessMemoryCounters;
2666 Вызывает FPlatformMemory::Memzero(&ProcessMemoryCounters, sizeof(ProcessMemoryCounters))
2667 Если (!::GetProcessMemoryInfo(ProcessHandle.Get(), &ProcessMemoryCounters, sizeof(ProcessMemoryCounters)))
2669   Если (FWindowsPlatformMisc::IsWine() && ::GetLastError() == ERROR_ACCESS_DENIED)
2673   Иначе
2675     Вызывает UE_LOGF(LogWindows, Warning, "Failure in call to GetProcessMemoryInfo (GetLastError=%d)", ::GetLastError())
2677   Возвращает false
2679 Записывает в OutStats.UsedPhysical значение ProcessMemoryCounters.WorkingSetSize
2680 Записывает в OutStats.PeakUsedPhysical значение ProcessMemoryCounters.PeakWorkingSetSize
2681 Записывает в OutStats.UsedVirtual значение ProcessMemoryCounters.PagefileUsage
2682 Записывает в OutStats.PeakUsedVirtual значение ProcessMemoryCounters.PeakPagefileUsage
2683 Возвращает true
```

<a id="sym-1205345"></a>

## InitShouldExpectLowIntegrityLevel

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2686 · function

```
bool InitShouldExpectLowIntegrityLevel()
```

AST · строки 2686–2703

```
2689 Объявляет — bool Ret = WINDOWS_LOWINTEGRITYLEVEL_EXPECT_DEFAULT;
2694 Если (FParse::Param(::GetCommandLineW(), TEXT("ExpectLowIntegrityLevel")))
2696   Записывает в Ret значение true
2698 Иначе
2698   Если (FParse::Param(::GetCommandLineW(), TEXT("ExpectMediumIntegrityLevel")))
2700     Записывает в Ret значение false
2702 Возвращает Ret
```

<a id="sym-1205346"></a>

## FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2705 · function

```
bool FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel()
```

AST · строки 2705–2709

```
2707 Объявляет — static bool bExpectLowIntegrityLevel = InitShouldExpectLowIntegrityLevel();
2708 Возвращает bExpectLowIntegrityLevel
```

<a id="sym-1205347"></a>

## WindowsPlatformProcessImpl::SetThreadName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2713 · function

```
void WindowsPlatformProcessImpl::SetThreadName(LPCSTR ThreadName)
```

AST с фрагментами · строки 2713–2746

```
2715 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
2721   Объявляет — const uint32 MS_VC_EXCEPTION=0x406D1388;
2723   Операция — struct THREADNAME_INFO { uint32 dwType; // Must be 0x1000. LPCSTR szName; // Pointer to name (in user addr space). uint32 dwThreadID; // Thread ID (-1=caller thread). uint32 dwFlags; // Reserved for future use, must be zero. }
2731   Объявляет — THREADNAME_INFO ThreadNameInfo;
2732   Записывает в ThreadNameInfo.dwType значение 0x1000
2733   Записывает в ThreadNameInfo.szName значение ThreadName
2734   Записывает в ThreadNameInfo.dwThreadID значение ::GetCurrentThreadId()
2735   Записывает в ThreadNameInfo.dwFlags значение 0
2737   Операция — __try { RaiseException( MS_VC_EXCEPTION, 0, sizeof(ThreadNameInfo)/sizeof(ULONG_PTR), (ULONG_PTR*)&ThreadNameInfo ); } __except( EXCEPTION_EXECUTE_HANDLER ) CA_SUPPRESS(6322) { }
```

<a id="sym-1205348"></a>

## WindowsPlatformProcessImpl::SetThreadDescription

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2748 · function

```
void WindowsPlatformProcessImpl::SetThreadDescription(PCWSTR lpThreadDescription)
```

AST с фрагментами · строки 2748–2765

```
2755 Операция — typedef HRESULT(WINAPI *SetThreadDescriptionFnPtr)(HANDLE hThread, PCWSTR lpThreadDescription);
2757 Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS static SetThreadDescriptionFnPtr RealSetThreadDescription = (SetThreadDescriptionFnPtr) GetProcAddress(GetModuleHandle(TEXT("kernel32.dll")), "SetThreadDescription");
2759 Вложенное определение — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
```

<a id="sym-1205349"></a>

## WindowsPlatformProcessImpl::SetThreadPriority

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2767 · function

```
void WindowsPlatformProcessImpl::SetThreadPriority(int NewPriority)
```

AST · строки 2767–2770

```
2769 Вызывает ::SetThreadPriority(::GetCurrentThread(), NewPriority)
```

<a id="sym-1205350"></a>

## FWindowsPlatformProcess::SetThreadName

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2773 · function

```
void FWindowsPlatformProcess::SetThreadName(const TCHAR * ThreadName)
```

AST · строки 2773–2780

```
2777 Вызывает WindowsPlatformProcessImpl::SetThreadDescription(TCHAR_TO_WCHAR(ThreadName))
2779 Вызывает WindowsPlatformProcessImpl::SetThreadName(TCHAR_TO_ANSI(ThreadName))
```

<a id="sym-1205351"></a>

## FWindowsPlatformProcess::SetThreadPriority

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2782 · function

```
void FWindowsPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 2782–2785

```
2784 Вызывает ::SetThreadPriority(::GetCurrentThread(), FRunnableThreadWin::TranslateThreadPriority(NewPriority))
```

<a id="sym-1205352"></a>

## FWindowsProcessSentinel::~FWindowsProcessSentinel

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2790 · function

```
FWindowsProcessSentinel::~FWindowsProcessSentinel()
```

Передаёт управление CloseHandle с аргументами FileHandle. Сам вызов записан как отдельная инструкция.

AST · строки 2790–2794

```
2793 Вызывает CloseHandle(FileHandle)
```

<a id="sym-1205353"></a>

## FWindowsProcessSentinel::CreateSentinelFile

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2796 · function

```
bool FWindowsProcessSentinel::CreateSentinelFile(const TCHAR * Name,const FString & Contents)
```

AST · строки 2796–2818

```
2798 Объявляет — FString Filename = MakeFilename(Name);
2801 Если (IFileManager::Get().FileExists(*Filename))
2803   Возвращает false
2807 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(Filename), true)
2808 Объявляет — DWORD Sharing = FILE_SHARE_READ | FILE_SHARE_DELETE;
2809 Объявляет — DWORD Flags = FILE_FLAG_DELETE_ON_CLOSE;
2810 Записывает в FileHandle значение CreateFile(*Filename, GENERIC_WRITE, Sharing, nullptr, CREATE_ALWAYS, Flags, nullptr)
2813 Объявляет — FTCHARToUTF8 Convert(*Contents);
2814 Объявляет — DWORD BytesWritten = 0;
2815 Вызывает WriteFile(FileHandle, Convert.Get(), Convert.Length(), &BytesWritten, nullptr)
2816 Вызывает FlushFileBuffers(FileHandle)
2817 Возвращает FileHandle != nullptr
```

<a id="sym-1205354"></a>

## FWindowsProcessSentinel::DoesSentinelFileExistImpl

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2820 · function

```
bool FWindowsProcessSentinel::DoesSentinelFileExistImpl(const TCHAR * Name,FString * OptionalOutContents)
```

AST · строки 2820–2859

```
2822 Объявляет — FString Filename = MakeFilename(Name);
2825 Объявляет — DWORD Sharing = FILE_SHARE_DELETE | FILE_SHARE_WRITE;
2826 Объявляет — DWORD Flags = 0;
2827 Объявляет — HANDLE Handle = CreateFile(*Filename, GENERIC_READ, Sharing, nullptr, OPEN_EXISTING, Flags, nullptr);
2830 Если (Handle == INVALID_HANDLE_VALUE)
2832   Если (IFileManager::Get().FileExists(*Filename))
2834     Вызывает UE_LOGF(LogWindows, Error, "WindowsSentinel: Didn't expect the file to exist if the Handle is invalid!")
2837   Возвращает false
2840 Если (OptionalOutContents != nullptr)
2843   Объявляет — DWORD FileSize = SetFilePointer(Handle, 0, nullptr, FILE_END);
2844   Вызывает SetFilePointer(Handle, 0, nullptr, FILE_BEGIN)
2847   Объявляет — ANSICHAR* Buf = (ANSICHAR*)FMemory::Malloc(FileSize + 1);
2848   Если (ReadFile(Handle, Buf, FileSize, nullptr, nullptr))
2850     Записывает в Buf[FileSize] значение 0
2851     Записывает в *OptionalOutContents значение FString(Buf)
2853   Вызывает FMemory::Free(Buf)
2857 Вызывает CloseHandle(Handle)
2858 Возвращает true
```

<a id="sym-1205355"></a>

## FWindowsPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Private/Windows/WindowsPlatformProcess.cpp, строка 2864 · function

```
TSharedPtr<IProcessSentinel> FWindowsPlatformProcess::CreateProcessSentinelObject()
```

AST · строки 2864–2867

```
2866 Возвращает TSharedPtr<IProcessSentinel>(new FWindowsProcessSentinel())
```

<a id="sym-1205356"></a>

## OriginalBaseDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcessTests.cpp, строка 16 · prototype

```
const FString OriginalBaseDir(FWindowsPlatformProcess::BaseDir ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1205357"></a>

## FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Private/Windows/WindowsPlatformProcessTests.cpp, строка 23 · prototype

```
REQUIRE_CHECK_MSG ("Failed to set the working directory",) FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205358"></a>

## CanProcessStackWalk

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 52 · function

```
bool CanProcessStackWalk(ANSICHAR * HumanReadableString=nullptr,SIZE_T HumanReadableStringSize=0)
```

AST · строки 52–63

```
54 Если (GStackWalkInProgress)
56   Если (HumanReadableString && HumanReadableStringSize > 0)
58     Вызывает FCStringAnsi::Strncpy(HumanReadableString, "[stack walker re-entered; skipping]\n", HumanReadableStringSize)
60   Возвращает false
62 Возвращает true
```

<a id="sym-1205359"></a>

## GetRemoteStorage

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 105 · prototype

```
FString GetRemoteStorage(const FString & DownstreamStorage)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205391)

<a id="sym-1205360"></a>

## GetSymbolSearchPath

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 106 · prototype

```
FString GetSymbolSearchPath()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205392)

<a id="sym-1205361"></a>

## GetProcessModules

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 107 · prototype

```
HMODULE * GetProcessModules(HANDLE ProcessHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205380)

<a id="sym-1205362"></a>

## LoadSymbolsForModule

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 108 · prototype

```
void LoadSymbolsForModule(HMODULE ModuleHandle,const FString & RemoteStorage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 802](symbols-1206.md#sym-1205383) · [строка 833](symbols-1206.md#sym-1205384)

<a id="sym-1205363"></a>

## LoadSymbolsForProcessModules

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 109 · prototype

```
void LoadSymbolsForProcessModules(const FString & RemoteStorage)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205383)

<a id="sym-1205364"></a>

## LoadSymbolsForModuleByAddress

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 110 · prototype

```
void LoadSymbolsForModuleByAddress(uint64 Address,const FString & RemoteStorage,bool bShouldReloadModuleMissingSymbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205365"></a>

## FWindowsThreadContextWrapper::FWindowsThreadContextWrapper

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 123 · function

```
FWindowsThreadContextWrapper::FWindowsThreadContextWrapper()
```

AST · строки 123–127

```
124 Инициализирует — : Magic(MAGIC_VAL) , Context{}
126 Пустое тело функции.
```

<a id="sym-1205366"></a>

## FWindowsThreadContextWrapper::CheckOk

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 128 · function

```
void FWindowsThreadContextWrapper::CheckOk()
```

Передаёт управление check с аргументами Magic == MAGIC_VAL. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает check(Magic == MAGIC_VAL)
```

<a id="sym-1205367"></a>

## RtlCaptureStackBackTrace

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 135 · prototype

```
NTSYSAPI uint16 NTAPI RtlCaptureStackBackTrace(__in uint32 FramesToSkip,__in uint32 FramesToCapture,__out_ecount (FramesToCapture)PVOID * BackTrace,__out_opt PDWORD BackTraceHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205368"></a>

## FWindowsPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 147 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context)
```

AST · строки 147–172

```
149 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
151   Завершает вызов без значения
153 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
155 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
157 Вызывает InitStackWalking()
160 Если (Context == nullptr)
162   Операция — IgnoreCount++
164 Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, Context)
167 Если (Context == nullptr)
169   Объявляет — static volatile int32 ForceCompilerToReturnHere = 0;
170   Обновляет ForceCompilerToReturnHere операцией += с static_cast<int32>(HumanReadableStringSize)
```

<a id="sym-1205369"></a>

## FWindowsPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 174 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context)
```

AST · строки 174–186

```
176 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
178   Завершает вызов без значения
180 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
182 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
184 Вызывает InitStackWalking()
185 Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, ProgramCounter, Context)
```

<a id="sym-1205370"></a>

## FWindowsPlatformStackWalk::GetStack

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 188 · function

```
UE_AUTORTFM_ALWAYS_OPEN TArray<FProgramCounterSymbolInfo> FWindowsPlatformStackWalk::GetStack(int32 IgnoreCount,int32 MaxDepth,void * Context)
```

Границы Ctags · строки 188–206

```
190 Если (!CanProcessStackWalk())
192   Возвращает TArray<FProgramCounterSymbolInfo>()
194 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
196 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
198 Вызывает InitStackWalking()
201 Если (Context == nullptr)
203   Операция — IgnoreCount++
205 Возвращает FGenericPlatformStackWalk::GetStack(IgnoreCount, MaxDepth, Context)
```

<a id="sym-1205371"></a>

## FWindowsPlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 208 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

AST · строки 208–245

```
210 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
212   Завершает вызов без значения
214 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
216 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
218 Вызывает InitStackWalking()
219 Объявляет — HANDLE ThreadHandle = OpenThread(THREAD_GET_CONTEXT | THREAD_SET_CONTEXT | THREAD_TERMINATE | THREAD_SUSPEND_RESUME, false, ThreadId);
220 Если (ThreadHandle)
223   Объявляет — static UE::FPlatformRecursiveMutex Mutex;
224   Объявляет — UE::TUniqueLock Lock(Mutex);
227   Вызывает SuspendThread(ThreadHandle)
230   Вызывает FPlatformProcess::Sleep(0.01f)
232   Объявляет — FWindowsThreadContextWrapper ContextWapper;
233   Записывает в ContextWapper.Context.ContextFlags значение CONTEXT_ALL
234   Записывает в ContextWapper.ThreadHandle значение ThreadHandle
236   Если (GetThreadContext(ThreadHandle, &ContextWapper.Context))
238     Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, &ContextWapper)
241   Вызывает ResumeThread(ThreadHandle)
243   Вызывает CloseHandle(ThreadHandle)
```

<a id="sym-1205372"></a>

## CaptureStackTraceExternalProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 247 · function

```
int32 CaptureStackTraceExternalProcess(uint64 * BackTrace,uint32 MaxDepth,CONTEXT * InContext,HANDLE ThreadHandle,uint32 * Depth)
```

AST с фрагментами · строки 247–329

```
249 Объявляет — STACKFRAME64 StackFrame64;
250 Объявляет — HANDLE ProcessHandle = GProcessHandle;
251 Объявляет — unsigned long LastError;
252 Объявляет — bool bStackWalkSucceeded = true;
253 Объявляет — uint32 CurrentDepth = 0;
254 Объявляет — uint32 MachineType = IMAGE_FILE_MACHINE_I386;
255 Объявляет — CONTEXT ContextCopy = *InContext;
257 Записывает в *Depth значение 0
259 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
260   Фрагмент с неоднозначным синтаксисом — __try
264 Вызывает FMemory::Memzero( StackFrame64 )
267 Записывает в StackFrame64.AddrPC.Mode значение AddrModeFlat
268 Записывает в StackFrame64.AddrStack.Mode значение AddrModeFlat
269 Записывает в StackFrame64.AddrFrame.Mode значение AddrModeFlat
270 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
271   Записывает в StackFrame64.AddrPC.Offset значение ContextCopy.Pc
272   Записывает в StackFrame64.AddrStack.Offset значение ContextCopy.Sp
273   Записывает в StackFrame64.AddrFrame.Offset значение ContextCopy.Fp
274   Записывает в MachineType значение IMAGE_FILE_MACHINE_ARM64
275   Ветка препроцессора — #else
276     Записывает в StackFrame64.AddrPC.Offset значение ContextCopy.Rip
277     Записывает в StackFrame64.AddrStack.Offset значение ContextCopy.Rsp
278     Записывает в StackFrame64.AddrFrame.Offset значение ContextCopy.Rbp
279     Записывает в MachineType значение IMAGE_FILE_MACHINE_AMD64
283 Цикл с условием — while( bStackWalkSucceeded && (CurrentDepth < MaxDepth) )
285   Записывает в bStackWalkSucceeded значение !!StackWalk64(MachineType, ProcessHandle, ThreadHandle, &StackFrame64, &ContextCopy, NULL, SymFunctionTableAccess64, SymGetModuleBase64, NULL )
295   Если ( !bStackWalkSucceeded )
298     Записывает в LastError значение GetLastError( )
299     Выходит из ближайшего цикла или switch — break;
304   Если ( StackFrame64.AddrFrame.Offset == 0 )
306     Выходит из ближайшего цикла или switch — break;
309   Записывает в BackTrace[CurrentDepth++] значение StackFrame64.AddrPC.Offset
310   Записывает в *Depth значение CurrentDepth
313 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
314   Вложенное определение — __except( EXCEPTION_EXECUTE_HANDLER )
323 Цикл — for ( ; CurrentDepth<MaxDepth; CurrentDepth++ )
325   Записывает в BackTrace[CurrentDepth] значение 0
328 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1205373"></a>

## FWindowsPlatformStackWalk::CaptureStackTraceByProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 331 · function

```
void FWindowsPlatformStackWalk::CaptureStackTraceByProcess(uint64 * OutBacktrace,uint32 MaxDepth,void * InContext,void * InThreadHandle,uint32 * OutDepth,bool bExternalProcess)
```

AST · строки 331–346

```
333 Если (!bExternalProcess)
335   Вызывает FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(OutBacktrace, MaxDepth, InContext, InThreadHandle, OutDepth)
337   Если (*OutDepth != 0)
339     Завершает вызов без значения
344 Вызывает InitStackWalking()
345 Вызывает CaptureStackTraceExternalProcess(OutBacktrace, MaxDepth, reinterpret_cast<PCONTEXT>(InContext), reinterpret_cast<HANDLE>(InThreadHandle), OutDepth)
```

<a id="sym-1205374"></a>

## FWindowsPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 348 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FWindowsPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 348–408

```
350 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
352 Если (BackTrace == nullptr || MaxDepth == 0)
354   Возвращает 0
360 Если (ThreadId == FPlatformTLS::GetCurrentThreadId())
363   Объявляет — uint32 Depth = CaptureStackBackTrace(BackTrace, MaxDepth);
364   Если (Depth != 0)
366     Возвращает Depth
370 Объявляет — HANDLE ThreadHandle = OpenThread(THREAD_GET_CONTEXT | THREAD_SET_CONTEXT | THREAD_TERMINATE | THREAD_SUSPEND_RESUME, false, (DWORD)ThreadId);
371 Если (!ThreadHandle)
373   Возвращает 0
377 Если (SuspendThread(ThreadHandle) == (DWORD)-1)
379   Возвращает 0
382 Объявляет — bool bExternalProcess = GProcessHandle != INVALID_HANDLE_VALUE && GProcessHandle != GetCurrentProcess();
384 Объявляет — uint32 Depth = 0;
385 Если (Context)
387   Объявляет — FWindowsThreadContextWrapper* ContextWrapper = reinterpret_cast<FWindowsThreadContextWrapper*>(Context);
388   Записывает в ContextWrapper->ThreadHandle значение ThreadHandle
389   Вызывает CaptureStackTraceByProcess(BackTrace, MaxDepth, &ContextWrapper->Context, ThreadHandle, &Depth, bExternalProcess)
391 Иначе
393   Объявляет — CONTEXT ThreadContext;
394   Вызывает FMemory::Memzero(ThreadContext)
395   Записывает в ThreadContext.ContextFlags значение CONTEXT_ALL
397   Если (::GetThreadContext(ThreadHandle, &ThreadContext))
399     Вызывает CaptureStackTraceByProcess(BackTrace, MaxDepth, &ThreadContext, ThreadHandle, &Depth, bExternalProcess)
403 Вызывает ResumeThread(ThreadHandle)
405 Вызывает CloseHandle(ThreadHandle)
407 Возвращает Depth
```

<a id="sym-1205375"></a>

## FWindowsPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 418 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FWindowsPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 418–481

```
422 Если (BackTrace == NULL || MaxDepth == 0)
424   Возвращает 0
427 Объявляет — uint32 Depth = 0;
428 Если (Context)
430   Объявляет — FWindowsThreadContextWrapper* Wrapper = reinterpret_cast<FWindowsThreadContextWrapper*>(Context);
431   Вызывает FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(BackTrace, MaxDepth, &Wrapper->Context, Wrapper->ThreadHandle, &Depth)
433 Иначе
435   Ветка препроцессора — #if USE_FAST_STACKTRACE
436     Объявляет — PVOID WinBackTrace[GMaxCallstackDepth];
437     Объявляет — ULONG RequestedDepth = FMath::Min<ULONG>(GMaxCallstackDepth, MaxDepth);
438     Объявляет — uint16 NumFrames = RtlCaptureStackBackTrace(0, RequestedDepth, WinBackTrace, NULL);
439     Если (NumFrames == 0 && RequestedDepth > 0)
443       Записывает в NumFrames значение RtlCaptureStackBackTrace(0, RequestedDepth, WinBackTrace, NULL)
444       Если (NumFrames == 0)
447         Вызывает FPlatformMisc::LocalPrint(TEXT("RtlCaptureStackBackTrace failed; returning an empty backtrace."))
450     Записывает в Depth значение NumFrames
451     Цикл — for (uint16 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
453       Записывает в BackTrace[FrameIndex] значение (uint64)WinBackTrace[FrameIndex]
455     Цикл с условием — while (NumFrames < MaxDepth)
457       Записывает в BackTrace[NumFrames++] значение 0
459     Ветка препроцессора — #elif USE_SLOW_STACKTRACE
461       Объявляет — CONTEXT HelperContext;
462       Вызывает RtlCaptureContext(&HelperContext)
464       Вызывает FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(BackTrace, MaxDepth, &HelperContext, GetCurrentThread(), &Depth)
465       Ветка препроцессора — #else
467         Операция — __try { RaiseException(0, // Application-defined exception code. 0, // Zero indicates continuable exception. 0, // Number of arguments in args array (ignored if args is NULL) NULL); // Array of arguments } // Capture the back trace. __except (FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(BackTrace, MaxDepth, (GetExceptionInformation())->ContextRecord, GetCurrentThread(), &Depth)) { }
480 Возвращает Depth
```

<a id="sym-1205376"></a>

## FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 483 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & OutSymbolInfo)
```

AST · строки 483–487

```
485 Объявляет — const bool bIncludeInlineFrames = false;
486 Вызывает EnumerateSymbolInfosForProgramCounter(ProgramCounter, bIncludeInlineFrames, [&OutSymbolInfo](FProgramCounterSymbolInfo& SymbolInfo) { OutSymbolInfo = SymbolInfo; })
```

<a id="sym-1205377"></a>

## FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo::__anon3d9609fa0202

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 486 · function

```
FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo::__anon3d9609fa0202(FProgramCounterSymbolInfo& SymbolInfo)
```

Лямбда AST · строки 486–486

```
486 Захват лямбды — [&OutSymbolInfo]
486 Записывает в OutSymbolInfo значение SymbolInfo
```

<a id="sym-1205378"></a>

## FWindowsPlatformStackWalk::EnumerateSymbolInfosForProgramCounter

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 489 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::EnumerateSymbolInfosForProgramCounter(uint64 ProgramCounter,bool bIncludeInlineFrames,TFunctionRef<void (FProgramCounterSymbolInfo & OutSymbolInfo)> Callback)
```

AST · строки 489–584

```
491 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
494 Вызывает InitStackWalking()
496 Ветка препроцессора — #if ON_DEMAND_SYMBOL_LOADING
498   Объявляет — bool bShouldReloadModuleMissingDebugSymbols = !FPlatformProperties::IsMonolithicBuild() && FPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds();
499   Вызывает LoadSymbolsForModuleByAddress(ProgramCounter, GetSymbolSearchPath(), bShouldReloadModuleMissingDebugSymbols)
502 Объявляет — FProgramCounterSymbolInfo SymbolInfo;
504 Записывает в SymbolInfo.ProgramCounter значение ProgramCounter
506 Объявляет — HANDLE ProcessHandle = GProcessHandle;
509 Объявляет — ANSICHAR SymbolBuffer[sizeof( SYMBOL_INFO ) + FProgramCounterSymbolInfo::MAX_NAME_LENGTH] = {0};
510 Объявляет — SYMBOL_INFO* Symbol = (SYMBOL_INFO*)SymbolBuffer;
511 Записывает в Symbol->SizeOfStruct значение sizeof(SYMBOL_INFO)
512 Записывает в Symbol->MaxNameLen значение FProgramCounterSymbolInfo::MAX_NAME_LENGTH
515 Объявляет — IMAGEHLP_MODULE64 ImageHelpModule = { 0 };
516 Записывает в ImageHelpModule.SizeOfStruct значение sizeof(ImageHelpModule)
517 Если (SymGetModuleInfo64(ProcessHandle, ProgramCounter, &ImageHelpModule))
520   Вызывает FCStringAnsi::Strncpy(SymbolInfo.ModuleName, ImageHelpModule.ImageName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
523 Если (bIncludeInlineFrames)
526   Объявляет — DWORD NumInlineFrames = SymAddrIncludeInlineTrace(ProcessHandle, ProgramCounter);
527   Если (NumInlineFrames != 0)
529     Объявляет — DWORD InlineContext = 0;
529     Объявляет — DWORD FrameIndex = 0;
530     Если (SymQueryInlineTrace(ProcessHandle, ProgramCounter, 0, ProgramCounter, ProgramCounter, &InlineContext, &FrameIndex))
532       Цикл — for (DWORD Index = 0; Index < NumInlineFrames; ++Index, ++InlineContext)
534         Объявляет — DWORD64 Displacement = 0;
535         Если (SymFromInlineContext(ProcessHandle, ProgramCounter, InlineContext, &Displacement, Symbol))
537           Вызывает FCStringAnsi::Strncpy(SymbolInfo.FunctionName, "[Inline Frame] ", FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
538           Вызывает FCStringAnsi::StrncatTruncateDest(SymbolInfo.FunctionName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH, Symbol->Name)
539           Вызывает FCStringAnsi::StrncatTruncateDest(SymbolInfo.FunctionName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH, "()")
541           Записывает в SymbolInfo.OffsetInModule значение ProgramCounter - Symbol->ModBase
543           Объявляет — IMAGEHLP_LINE64 Line{ 0 };
544           Записывает в Line.SizeOfStruct значение sizeof(IMAGEHLP_LINE64)
545           Если (SymGetLineFromInlineContext(ProcessHandle, ProgramCounter, InlineContext, 0, (::DWORD*)&SymbolInfo.SymbolDisplacement, &Line))
547             Записывает в SymbolInfo.LineNumber значение Line.LineNumber
548             Вызывает FCStringAnsi::Strncpy(SymbolInfo.Filename, Line.FileName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
549             Вызывает Callback(SymbolInfo)
558 Если (SymFromAddr(ProcessHandle, ProgramCounter, nullptr, Symbol))
561   Объявляет — int32 Offset = 0;
562   Цикл с условием — while (Symbol->Name[Offset] < 32 || Symbol->Name[Offset] > 127)
564     Операция — Offset++
567   Записывает в SymbolInfo.OffsetInModule значение ProgramCounter - Symbol->ModBase
570   Вызывает FCStringAnsi::Strncpy(SymbolInfo.FunctionName, Symbol->Name + Offset, FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
571   Вызывает FCStringAnsi::StrncatTruncateDest(SymbolInfo.FunctionName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH, "()")
575 Объявляет — IMAGEHLP_LINE64 ImageHelpLine = {0};
576 Записывает в ImageHelpLine.SizeOfStruct значение sizeof(ImageHelpLine)
577 Если (SymGetLineFromAddr64(ProcessHandle, ProgramCounter, (::DWORD*)&SymbolInfo.SymbolDisplacement, &ImageHelpLine))
579   Вызывает CopyVirtualPathToLocal(SymbolInfo.Filename, FProgramCounterSymbolInfo::MAX_NAME_LENGTH, ImageHelpLine.FileName)
580   Записывает в SymbolInfo.LineNumber значение ImageHelpLine.LineNumber
583 Вызывает Callback(SymbolInfo)
```

<a id="sym-1205379"></a>

## FWindowsPlatformStackWalk::ProgramCounterToSymbolInfoEx

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 586 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FWindowsPlatformStackWalk::ProgramCounterToSymbolInfoEx(uint64 ProgramCounter,FProgramCounterSymbolInfoEx & OutSymbolInfoEx)
```

AST · строки 586–598

```
588 Объявляет — FProgramCounterSymbolInfo SymbolInfo;
589 Вызывает ProgramCounterToSymbolInfo(ProgramCounter, SymbolInfo)
591 Записывает в OutSymbolInfoEx.ProgramCounter значение ProgramCounter
592 Записывает в OutSymbolInfoEx.LineNumber значение SymbolInfo.LineNumber
593 Записывает в OutSymbolInfoEx.SymbolDisplacement значение SymbolInfo.SymbolDisplacement
594 Записывает в OutSymbolInfoEx.OffsetInModule значение SymbolInfo.OffsetInModule
595 Записывает в OutSymbolInfoEx.FunctionName значение StringCast<TCHAR, FProgramCounterSymbolInfo::MAX_NAME_LENGTH>(SymbolInfo.FunctionName)
596 Записывает в OutSymbolInfoEx.ModuleName значение StringCast<TCHAR, FProgramCounterSymbolInfo::MAX_NAME_LENGTH>(SymbolInfo.ModuleName)
597 Записывает в OutSymbolInfoEx.Filename значение StringCast<TCHAR, FProgramCounterSymbolInfo::MAX_NAME_LENGTH>(SymbolInfo.Filename)
```

<a id="sym-1205380"></a>

## GetProcessModules

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 606 · function

```
HMODULE * GetProcessModules(HANDLE ProcessHandle)
```

AST · строки 606–629

```
608 Объявляет — const int32 NumModules = FWindowsPlatformStackWalk::GetProcessModuleCount();
610 Объявляет — uint32 ResultBytes = NumModules * sizeof( HMODULE );
611 Объявляет — HMODULE* ResultData = (HMODULE*)FMemory::Malloc( ResultBytes + sizeof( HMODULE ) );
613 Объявляет — uint32 BytesRequired = 0;
614 Если (!FEnumProcessModules( ProcessHandle, ResultData, ResultBytes, (::DWORD *)&BytesRequired ))
616   Вызывает FMemory::Free( ResultData )
618   Возвращает nullptr
620 Если (BytesRequired <= ResultBytes)
623   Записывает в ResultData[BytesRequired / sizeof( HMODULE )] значение nullptr
624   Возвращает ResultData
628 Возвращает nullptr
```

<a id="sym-1205381"></a>

## FWindowsPlatformStackWalk::UploadLocalSymbols

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 639 · function

```
bool FWindowsPlatformStackWalk::UploadLocalSymbols()
```

AST · строки 639–726

```
641 Вызывает InitStackWalking()
644 Объявляет — FString SymbolStorage;
645 Если (!GConfig->GetString( CrashReporterSettings, TEXT( "UploadSymbolsPath" ), SymbolStorage, GEditorPerProjectIni ) || SymbolStorage.IsEmpty())
648   Возвращает true
650 Если (FParse::Param(FCommandLine::Get(), TEXT("DisableUploadSymbols")))
652   Вызывает UE_LOGF(LogWindows, Log, "Uploading to symbol storage disabled by command line flag")
653   Возвращает true
656 Вызывает SymbolStorage.ReplaceInline( TEXT( "/" ), TEXT( "\\" ), ESearchCase::CaseSensitive )
657 Записывает в SymbolStorage значение TEXT( "SRV*" ) + SymbolStorage
659 Объявляет — int32 ErrorCode = 0;
660 Объявляет — HANDLE ProcessHandle = GProcessHandle;
663 Объявляет — HMODULE* ModuleHandlePointer = GetProcessModules( ProcessHandle );
664 Если (!ModuleHandlePointer)
666   Записывает в ErrorCode значение GetLastError()
667   Возвращает false
670 Ветка препроцессора — #if WITH_EDITOR
672   Объявляет — FString EnginePath = FPaths::ConvertRelativePathToFull( FPaths::EngineDir() );
673   Вызывает FPaths::MakePlatformFilename( EnginePath )
677 Цикл — for (int32 ModuleIndex = 0; ModuleHandlePointer[ModuleIndex]; ModuleIndex++)
679   Объявляет — WCHAR ImageName[MAX_PATH] = {0};
680   Вызывает FGetModuleFileNameEx( ProcessHandle, ModuleHandlePointer[ModuleIndex], ImageName, MAX_PATH )
682   Ветка препроцессора — #if WITH_EDITOR
683     Объявляет — WCHAR RelativePath[MAX_PATH];
685     Если (PathRelativePathTo( RelativePath, *EnginePath, FILE_ATTRIBUTE_DIRECTORY, ImageName, 0 ) && FCString::Strncmp( RelativePath, TEXT( "..\\" ), 3 ))
687       Переходит к следующей итерации — continue;
691   Объявляет — WCHAR DebugName[MAX_PATH];
692   Вызывает FCString::Strcpy( DebugName, ImageName )
694   Если (PathRenameExtensionW( DebugName, L".pdb" ))
697     Если (PathFileExistsW( DebugName ))
700       Вызывает UE_LOGF( LogWindows, Log, "Uploading to symbol storage: %ls", ImageName )
701       Если (!SymSrvStoreFileW( ProcessHandle, *SymbolStorage, ImageName, SYMSTOREOPT_PASS_IF_EXISTS ))
703         Объявляет — HRESULT Result = GetLastError();
704         Объявляет — TCHAR ErrorBuffer[1024];
705         Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, sizeof(ErrorBuffer) / sizeof(ErrorBuffer[0]), Result)
706         Вызывает UE_LOGF(LogWindows, Warning, "Uploading to symbol storage failed. Error Code %u: %ls", Result, ErrorBuffer)
708         Выходит из ближайшего цикла или switch — break;
712       Вызывает UE_LOGF( LogWindows, Log, "Uploading to symbol storage: %ls", DebugName )
713       Если (!SymSrvStoreFileW( ProcessHandle, *SymbolStorage, DebugName, SYMSTOREOPT_PASS_IF_EXISTS ))
715         Объявляет — HRESULT Result = GetLastError();
716         Объявляет — TCHAR ErrorBuffer[1024];
717         Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, sizeof(ErrorBuffer) / sizeof(ErrorBuffer[0]), Result)
718         Вызывает UE_LOGF(LogWindows, Warning, "Uploading to symbol storage failed. Error Code %u: %ls", Result, ErrorBuffer)
720         Выходит из ближайшего цикла или switch — break;
725 Возвращает true
```

<a id="sym-1205382"></a>

## LoadSymbolsForModule

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 728 · function

```
UE_AUTORTFM_ALWAYS_OPEN void LoadSymbolsForModule(HMODULE ModuleHandle,const FString & RemoteStorage)
```

AST · строки 728–780

```
730 Объявляет — HANDLE ProcessHandle = GProcessHandle;
732 Объявляет — int32 ErrorCode = 0;
734 Объявляет — MODULEINFO ModuleInfo = { 0 };
735 Объявляет — WCHAR ModuleName[FProgramCounterSymbolInfo::MAX_NAME_LENGTH] = { 0 };
736 Объявляет — WCHAR ImageName[FProgramCounterSymbolInfo::MAX_NAME_LENGTH] = { 0 };
737 Операция — static_assert(sizeof(MODULEINFO) == 24, "Broken alignment for 64bit Windows include.");
738 Вызывает FGetModuleInformation(ProcessHandle, ModuleHandle, &ModuleInfo, sizeof(ModuleInfo))
739 Вызывает FGetModuleFileNameEx(ProcessHandle, ModuleHandle, ImageName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
740 Вызывает FGetModuleBaseName(ProcessHandle, ModuleHandle, ModuleName, FProgramCounterSymbolInfo::MAX_NAME_LENGTH)
743 Объявляет — WCHAR SearchPath[MAX_PATH] = { 0 };
744 Объявляет — WCHAR* FileName = NULL;
745 Объявляет — const auto Result = GetFullPathNameW(ImageName, MAX_PATH, SearchPath, &FileName);
747 Объявляет — FString SearchPathList;
748 Если (Result != 0 && Result < MAX_PATH)
750   Записывает в *FileName значение 0
751   Записывает в SearchPathList значение SearchPath
753 Если (!RemoteStorage.IsEmpty())
755   Если (!SearchPathList.IsEmpty())
757     Вызывает SearchPathList.AppendChar(TEXT(';'))
759   Вызывает SearchPathList.Append(RemoteStorage)
762 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
764 Вызывает SymSetSearchPathW(ProcessHandle, *SearchPathList)
767 Объявляет — const DWORD64 BaseAddress = SymLoadModuleExW(ProcessHandle, NULL, ImageName, ModuleName, (DWORD64)ModuleInfo.lpBaseOfDll, ModuleInfo.SizeOfImage, NULL, 0);
768 Если (!BaseAddress)
770   Записывает в ErrorCode значение GetLastError()
773   Если (ErrorCode != ERROR_SUCCESS)
775     Объявляет — TCHAR ErrorMsgBuffer[2048];
776     Объявляет — const TCHAR* ErrorMsg = FWindowsPlatformMisc::GetSystemErrorMessage(ErrorMsgBuffer, UE_ARRAY_COUNT(ErrorMsgBuffer), ErrorCode);
777     Вызывает UE_LOGF(LogWindows, Verbose, "Failed to load module '%ls' with SymLoadModuleExW. Error %d: %ls", ModuleName, ErrorCode, ErrorMsg)
```

<a id="sym-1205383"></a>

## LoadSymbolsForProcessModules

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 786 · function

```
void LoadSymbolsForProcessModules(const FString & RemoteStorage)
```

AST · строки 786–807

```
788 Объявляет — int32 ErrorCode = 0;
789 Объявляет — HANDLE ProcessHandle = GProcessHandle;
792 Объявляет — HMODULE* ModuleHandlePointer = GetProcessModules(ProcessHandle);
793 Если (!ModuleHandlePointer)
795   Записывает в ErrorCode значение GetLastError()
796   Завершает вызов без значения
800 Цикл — for (int32 ModuleIndex = 0; ModuleHandlePointer[ModuleIndex]; ModuleIndex++)
802   Вызывает LoadSymbolsForModule(ModuleHandlePointer[ModuleIndex], RemoteStorage)
806 Вызывает FMemory::Free(ModuleHandlePointer)
```

<a id="sym-1205384"></a>

## LoadSymbolsForModuleByAddress

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 809 · function

```
UE_AUTORTFM_ALWAYS_OPEN void LoadSymbolsForModuleByAddress(uint64 Address,const FString & RemoteStorage,bool bShouldReloadModuleMissingDebugSymbols)
```

AST · строки 809–835

```
811 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
813 Объявляет — HMODULE ModuleHandle = NULL;
815 Если (GetModuleHandleEx(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCTSTR)Address, &ModuleHandle))
818   Если (bShouldReloadModuleMissingDebugSymbols)
820     Объявляет — IMAGEHLP_MODULE64 ImageHelpModule = {0};
821     Записывает в ImageHelpModule.SizeOfStruct значение sizeof( ImageHelpModule )
822     Если (SymGetModuleInfo64(GProcessHandle, Address, &ImageHelpModule) && ImageHelpModule.SymType == SymNone)
824       Объявляет — MODULEINFO ModuleInfo = { 0 };
825       Вызывает FGetModuleInformation(GProcessHandle, ModuleHandle, &ModuleInfo, sizeof(ModuleInfo))
829       Вызывает SymUnloadModule(GProcessHandle, (DWORD64)ModuleInfo.lpBaseOfDll)
833   Вызывает LoadSymbolsForModule(ModuleHandle, RemoteStorage)
```

<a id="sym-1205385"></a>

## FWindowsPlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 838 · function

```
int32 FWindowsPlatformStackWalk::GetProcessModuleCount()
```

AST · строки 838–855

```
840 Вызывает FPlatformStackWalk::InitStackWalking()
842 Объявляет — HANDLE ProcessHandle = GProcessHandle;
843 Объявляет — uint32 BytesRequired = 0;
846 Объявляет — bool bEnumProcessModulesSucceeded = FEnumProcessModules( ProcessHandle, NULL, 0, (::DWORD *)&BytesRequired );
847 Если ( !bEnumProcessModulesSucceeded )
849   Возвращает 0
853 Объявляет — const int32 ModuleCount = BytesRequired / sizeof( HMODULE );
854 Возвращает ModuleCount
```

<a id="sym-1205386"></a>

## FWindowsPlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 857 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 FWindowsPlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

AST · строки 857–928

```
859 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
861 Вызывает FPlatformStackWalk::InitStackWalking()
863 Объявляет — HANDLE ProcessHandle = GProcessHandle;
866 Объявляет — HMODULE* ModuleHandlePointer = GetProcessModules(ProcessHandle);
867 Если (!ModuleHandlePointer)
869   Возвращает 0
873 Объявляет — IMAGEHLP_MODULEW64 Img = {0};
874 Записывает в Img.SizeOfStruct значение sizeof(Img)
876 Объявляет — int32 SignatureIndex = 0;
879 Цикл — for( int32 ModuleIndex = 0; ModuleHandlePointer[ModuleIndex] && SignatureIndex < ModuleSignaturesSize; ModuleIndex++ )
881   Объявляет — MODULEINFO ModuleInfo = {0};
882   Объявляет — WCHAR ModuleName[MAX_PATH] = {0};
883   Объявляет — WCHAR ImageName[MAX_PATH] = {0};
884   Операция — static_assert(sizeof( MODULEINFO ) == 24, "Broken alignment for 64bit Windows include.");
885   Вызывает FGetModuleInformation( ProcessHandle, ModuleHandlePointer[ModuleIndex], &ModuleInfo, sizeof( ModuleInfo ) )
886   Вызывает FGetModuleFileNameEx( ProcessHandle, ModuleHandlePointer[ModuleIndex], ImageName, MAX_PATH )
887   Вызывает FGetModuleBaseName( ProcessHandle, ModuleHandlePointer[ModuleIndex], ModuleName, MAX_PATH )
889   Объявляет — FStackWalkModuleInfo Info = { 0 };
892   Если (SymGetModuleInfoW64(ProcessHandle, (DWORD64)ModuleInfo.lpBaseOfDll, &Img))
895     Записывает в Info.BaseOfImage значение Img.BaseOfImage
896     Вызывает FCString::Strcpy(Info.ImageName, Img.ImageName)
897     Записывает в Info.ImageSize значение Img.ImageSize
898     Вызывает FCString::Strcpy(Info.LoadedImageName, Img.LoadedImageName)
899     Вызывает FCString::Strcpy(Info.ModuleName, Img.ModuleName)
900     Записывает в Info.PdbAge значение Img.PdbAge
901     Записывает в Info.PdbSig значение Img.PdbSig
902     Вызывает FMemory::Memcpy(&Info.PdbSig70, &Img.PdbSig70, sizeof(GUID))
903     Записывает в Info.TimeDateStamp значение Img.TimeDateStamp
905   Иначе
908     Записывает в Info.BaseOfImage значение (uint64)ModuleInfo.lpBaseOfDll
909     Вызывает FCString::Strcpy(Info.ImageName, ImageName)
910     Записывает в Info.ImageSize значение ModuleInfo.SizeOfImage
911     Вызывает FCString::Strcpy(Info.LoadedImageName, ImageName)
913     Объявляет — FString BaseModuleName = FPaths::GetBaseFilename(ModuleName);
914     Вызывает FCString::Strncpy(Info.ModuleName, *BaseModuleName, 32)
916     Вызывает UE_LOGF(LogWindows, Verbose, "SymGetModuleInfoW64 failed, rich module information unavailable. Error Code: %u", GetLastError())
919   Записывает в ModuleSignatures[SignatureIndex] значение Info
920   Операция — ++SignatureIndex
925 Вызывает FMemory::Free(ModuleHandlePointer)
927 Возвращает SignatureIndex
```

<a id="sym-1205387"></a>

## OnModulesChanged

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 933 · function

```
void OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 933–948

```
936 Если (ReasonForChange == EModuleChangeReason::PluginDirectoryChanged)
938   Завершает вызов без значения
940 Ветка препроцессора — #if ON_DEMAND_SYMBOL_LOADING
941   Если (ReasonForChange == EModuleChangeReason::ModuleLoaded)
943     Завершает вызов без значения
947 Записывает в GNeedToRefreshSymbols значение true
```

<a id="sym-1205388"></a>

## FWindowsPlatformStackWalk::GetDownstreamStorage

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 953 · function

```
FString FWindowsPlatformStackWalk::GetDownstreamStorage()
```

AST · строки 953–966

```
955 Объявляет — FString DownstreamStorage;
956 Если (GConfig->GetString(CrashReporterSettings, TEXT("DownstreamStorage"), DownstreamStorage, GEditorPerProjectIni) && !DownstreamStorage.IsEmpty())
958   Записывает в DownstreamStorage значение FPaths::ConvertRelativePathToFull(FPaths::RootDir(), DownstreamStorage)
960 Иначе
962   Записывает в DownstreamStorage значение FPaths::ConvertRelativePathToFull(FPaths::EngineIntermediateDir(), TEXT("Symbols"))
964 Вызывает FPaths::MakePlatformFilename(DownstreamStorage)
965 Возвращает DownstreamStorage
```

<a id="sym-1205389"></a>

## FWindowsPlatformStackWalk::MakeThreadContextWrapper

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 968 · function

```
void * FWindowsPlatformStackWalk::MakeThreadContextWrapper(void * Context,void * ThreadHandle)
```

AST · строки 968–974

```
970 Объявляет — FWindowsThreadContextWrapper* ContextWrapper = new FWindowsThreadContextWrapper();
971 Записывает в ContextWrapper->Context значение *((PCONTEXT)Context)
972 Записывает в ContextWrapper->ThreadHandle значение (HANDLE)ThreadHandle
973 Возвращает ContextWrapper
```

<a id="sym-1205390"></a>

## FWindowsPlatformStackWalk::ReleaseThreadContextWrapper

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 976 · function

```
void FWindowsPlatformStackWalk::ReleaseThreadContextWrapper(void * ThreadContext)
```

AST · строки 976–979

```
978 Операция — delete (FWindowsThreadContextWrapper*)ThreadContext
```

<a id="sym-1205391"></a>

## GetRemoteStorage

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 984 · function

```
FString GetRemoteStorage(const FString & DownstreamStorage)
```

AST · строки 984–1008

```
986 Объявляет — TArray<FString> RemoteStorage;
987 Вызывает GConfig->GetArray(CrashReporterSettings, TEXT("RemoteStorage"), RemoteStorage, GEditorPerProjectIni)
988 Если (RemoteStorage.Num() > 0)
990   Объявляет — FString SymbolStorage;
991   Цикл — for (int StorageIndex = 0; StorageIndex < RemoteStorage.Num(); ++StorageIndex)
993     Если (StorageIndex > 0)
995       Вызывает SymbolStorage.AppendChar(TEXT(';'))
997     Вызывает SymbolStorage.Append(TEXT("SRV*"))
998     Вызывает SymbolStorage.Append(DownstreamStorage)
999     Вызывает SymbolStorage.AppendChar(TEXT('*'))
1000     Вызывает SymbolStorage.Append(RemoteStorage[StorageIndex])
1002   Возвращает SymbolStorage
1004 Иначе
1006   Возвращает FString()
```

<a id="sym-1205392"></a>

## GetSymbolSearchPath

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1014 · function

```
FString GetSymbolSearchPath()
```

AST · строки 1014–1040

```
1016 Объявляет — FString SymbolSearchPath = GetRemoteStorage(FWindowsPlatformStackWalk::GetDownstreamStorage());
1017 Если (SymbolSearchPath.IsEmpty())
1022   Объявляет — TCHAR ModulePath[MAX_PATH] = { 0 };
1023   Если (::GetModuleFileName(::GetModuleHandle(NULL), ModulePath, MAX_PATH))
1025     Записывает в SymbolSearchPath значение FPaths::GetPath(ModulePath)
1026     Обновляет SymbolSearchPath операцией += с ";"
1027     Ветка препроцессора — #if ALLOW_UNREAL_ACCESS_TO_NT_SYMBOL_PATH
1028       Объявляет — FString SymbolPathEnvironmentVariable = FPlatformMisc::GetEnvironmentVariable(L"_NT_SYMBOL_PATH");
1029       Если (!SymbolPathEnvironmentVariable.IsEmpty())
1031         Обновляет SymbolSearchPath операцией += с SymbolPathEnvironmentVariable
1032         Обновляет SymbolSearchPath операцией += с ";"
1035     Обновляет SymbolSearchPath операцией += с FPlatformProcess::GetCurrentWorkingDirectory()
1036     Обновляет SymbolSearchPath операцией += с ";"
1039 Возвращает SymbolSearchPath
```

<a id="sym-1205393"></a>

## FWindowsPlatformStackWalk::InitStackWalkingInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1047 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FWindowsPlatformStackWalk::InitStackWalkingInternal(void * Process,bool bForceReinitOnProcessMismatch)
```

AST · строки 1047–1183

```
1049 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
1051 Если (GStackWalkingInitialized)
1053   Если (Process == GProcessHandle && !GNeedToRefreshSymbols)
1055     Возвращает true
1057   Иначе
1057     Если (Process != GProcessHandle)
1059       Если (bForceReinitOnProcessMismatch)
1061         Вызывает SymCleanup(GProcessHandle)
1062         Записывает в GStackWalkingInitialized значение false
1063         Записывает в GNeedToRefreshSymbols значение false
1064         Записывает в GProcessHandle значение Process
1066       Иначе
1068         Возвращает false
1073 Иначе
1075   Записывает в GProcessHandle значение Process
1079 Объявляет — static bool bHasRunOnce = false;
1080 Если (!bHasRunOnce)
1082   Записывает в bHasRunOnce значение true
1083   Объявляет — void* DllHandle = FPlatformProcess::GetDllHandle( TEXT("PSAPI.DLL") );
1084   Если ( DllHandle == NULL )
1086     Возвращает false
1090   Записывает в FEnumProcesses значение (TFEnumProcesses) FPlatformProcess::GetDllExport( DllHandle,TEXT("EnumProcesses"))
1091   Записывает в FEnumProcessModules значение (TFEnumProcessModules) FPlatformProcess::GetDllExport( DllHandle,TEXT("EnumProcessModules"))
1092   Записывает в FGetModuleFileNameEx значение (TFGetModuleFileNameEx) FPlatformProcess::GetDllExport( DllHandle,TEXT("GetModuleFileNameExW"))
1093   Записывает в FGetModuleBaseName значение (TFGetModuleBaseName) FPlatformProcess::GetDllExport( DllHandle,TEXT("GetModuleBaseNameW"))
1094   Записывает в FGetModuleInformation значение (TFGetModuleInformation) FPlatformProcess::GetDllExport( DllHandle,TEXT("GetModuleInformation"))
1098 Если ( !FEnumProcesses || !FEnumProcessModules || !FGetModuleFileNameEx || !FGetModuleBaseName || !FGetModuleInformation )
1100   Возвращает false
1103 Объявляет — auto InitDbgHelp = []() { // Set up the symbol engine. uint32 SymOpts = SymGetOptions(); SymOpts |= SYMOPT_LOAD_LINES; SymOpts |= SYMOPT_FAIL_CRITICAL_ERRORS; SymOpts |= SYMOPT_DEFERRED_LOADS; SymOpts |= SYMOPT_EXACT_SYMBOLS; // This option allows for undecorated names to be handled by the symbol engine. SymOpts |= SYMOPT_UNDNAME; // Disable by default as it can be very spammy/slow. Turn it on if you are debugging symbol look-up! // SymOpts |= SYMOPT_DEBUG; // Not sure these are important or desirable // SymOpts |= SYMOPT_ALLOW_ABSOLUTE_SYMBOLS; // SymOpts |= SYMOPT_CASE_INSENSITIVE; SymSetOptions( SymOpts ); // Initialize the symbol engine. FString SymbolSearchPath = GetSymbolSearchPath(); SymInitializeW( GProcessHandle, SymbolSearchPath.IsEmpty() ? nullptr : *SymbolSearchPath, true ); GNeedToRefreshSymbols = false; GStackWalkingInitialized = true; #if !ON_DEMAND_SYMBOL_LOADING if (!FPlatformProperties::IsMonolithicBuild() && FPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds()) { const FString RemoteStorage = GetRemoteStorage(GetDownstreamStorage()); LoadSymbolsForProcessModules(RemoteStorage); } #endif };
1141 Если (!GStackWalkingInitialized)
1143   Вызывает InitDbgHelp()
1145 Иначе
1145   Если (GNeedToRefreshSymbols)
1147     Ветка препроцессора — #if ON_DEMAND_SYMBOL_LOADING
1164       Вызывает SymCleanup(GProcessHandle)
1165       Вызывает InitDbgHelp()
1166       Ветка препроцессора — #else
1168         Вызывает SymRefreshModuleList(GProcessHandle)
1170         Записывает в GNeedToRefreshSymbols значение false
1172         Если (!FPlatformProperties::IsMonolithicBuild() && FPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds())
1174           Объявляет — const FString RemoteStorage = GetRemoteStorage( GetDownstreamStorage() );
1177           Вызывает LoadSymbolsForProcessModules( RemoteStorage )
1182 Возвращает GStackWalkingInitialized
```

<a id="sym-1205394"></a>

## FWindowsPlatformStackWalk::InitStackWalkingInternal::__anon3d9609fa0302

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1104 · function

```
FWindowsPlatformStackWalk::InitStackWalkingInternal::__anon3d9609fa0302()
```

Лямбда AST · строки 1104–1139

```
1103 Захват лямбды — []
1106 Объявляет — uint32 SymOpts = SymGetOptions();
1108 Обновляет SymOpts операцией |= с SYMOPT_LOAD_LINES
1109 Обновляет SymOpts операцией |= с SYMOPT_FAIL_CRITICAL_ERRORS
1110 Обновляет SymOpts операцией |= с SYMOPT_DEFERRED_LOADS
1111 Обновляет SymOpts операцией |= с SYMOPT_EXACT_SYMBOLS
1114 Обновляет SymOpts операцией |= с SYMOPT_UNDNAME
1123 Вызывает SymSetOptions( SymOpts )
1126 Объявляет — FString SymbolSearchPath = GetSymbolSearchPath();
1127 Вызывает SymInitializeW( GProcessHandle, SymbolSearchPath.IsEmpty() ? nullptr : *SymbolSearchPath, true )
1129 Записывает в GNeedToRefreshSymbols значение false
1130 Записывает в GStackWalkingInitialized значение true
1132 Ветка препроцессора — #if !ON_DEMAND_SYMBOL_LOADING
1133   Если (!FPlatformProperties::IsMonolithicBuild() && FPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds())
1135     Объявляет — const FString RemoteStorage = GetRemoteStorage(GetDownstreamStorage());
1136     Вызывает LoadSymbolsForProcessModules(RemoteStorage)
```

<a id="sym-1205395"></a>

## FWindowsPlatformStackWalk::InitStackWalking

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1186 · function

```
bool FWindowsPlatformStackWalk::InitStackWalking()
```

AST · строки 1186–1192

```
1191 Возвращает FWindowsPlatformStackWalk::InitStackWalkingInternal(GetCurrentProcess(), /*bForceReinitOnProcessMismatch*/false)
```

<a id="sym-1205396"></a>

## FWindowsPlatformStackWalk::InitStackWalkingForProcess

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1194 · function

```
bool FWindowsPlatformStackWalk::InitStackWalkingForProcess(const FProcHandle & Process)
```

AST · строки 1194–1199

```
1198 Возвращает FWindowsPlatformStackWalk::InitStackWalkingInternal(Process.IsValid() ? Process.Get() : GetCurrentProcess(), /*bForceReinitOnProcessMismatch*/true)
```

<a id="sym-1205397"></a>

## FWindowsPlatformStackWalk::RegisterOnModulesChanged

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1201 · function

```
void FWindowsPlatformStackWalk::RegisterOnModulesChanged()
```

AST · строки 1201–1205

```
1204 Вызывает FModuleManager::Get().OnModulesChanged().AddStatic( &OnModulesChanged )
```

<a id="sym-1205398"></a>

## FWindowsPlatformStackWalk::GetFunctionDefinitionLocation

Source/Runtime/Core/Private/Windows/WindowsPlatformStackWalk.cpp, строка 1207 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FWindowsPlatformStackWalk::GetFunctionDefinitionLocation(const FString & FunctionSymbolName,const FString & FunctionModuleName,FString & OutPathname,uint32 & OutLineNumber,uint32 & OutColumnNumber)
```

AST · строки 1207–1274

```
1209 Объявляет — UE::TUniqueLock GlobalLock(GStackWalkingLock);
1211 Ветка препроцессора — #if ON_DEMAND_SYMBOL_LOADING
1212   Объявляет — bool bShouldReloadModuleMissingDebugSymbols = !FPlatformProperties::IsMonolithicBuild() && !FunctionModuleName.IsEmpty();
1213   Если (bShouldReloadModuleMissingDebugSymbols)
1215     Объявляет — HMODULE ModuleHandle = GetModuleHandle(*FunctionModuleName);
1216     Если (!ModuleHandle)
1218       Возвращает false
1221     Объявляет — MODULEINFO ModuleInfo = { 0 };
1222     Вызывает FGetModuleInformation(GProcessHandle, ModuleHandle, &ModuleInfo, sizeof(ModuleInfo))
1225     Объявляет — IMAGEHLP_MODULE64 ImageHelpModule = {0};
1226     Записывает в ImageHelpModule.SizeOfStruct значение sizeof( ImageHelpModule )
1227     Если (!SymGetModuleInfo64(GProcessHandle, (DWORD64)ModuleInfo.EntryPoint, &ImageHelpModule))
1229       Возвращает false
1232     Если (ImageHelpModule.SymType == SymNone)
1236       Вызывает SymUnloadModule(GProcessHandle, (DWORD64)ModuleInfo.lpBaseOfDll)
1239     Если (ImageHelpModule.SymType == SymDeferred || ImageHelpModule.SymType == SymNone)
1242       Вызывает LoadSymbolsForModule(ModuleHandle, GetRemoteStorage(GetDownstreamStorage()))
1247 Объявляет — ANSICHAR SymbolInfoBuffer[sizeof(IMAGEHLP_SYMBOL64) + MAX_SYM_NAME];
1248 Объявляет — PIMAGEHLP_SYMBOL64 SymbolInfoPtr = reinterpret_cast<IMAGEHLP_SYMBOL64*>(SymbolInfoBuffer);
1249 Записывает в SymbolInfoPtr->SizeOfStruct значение sizeof(SymbolInfoBuffer)
1250 Записывает в SymbolInfoPtr->MaxNameLength значение MAX_SYM_NAME
1252 Объявляет — FString FullyQualifiedSymbolName = FunctionSymbolName;
1253 Если (!FunctionModuleName.IsEmpty())
1255   Записывает в FullyQualifiedSymbolName значение FString::Printf(TEXT( "%s!%s" ), *FunctionModuleName, *FunctionSymbolName)
1259 Если (::SymGetSymFromName64(GProcessHandle, TCHAR_TO_ANSI(*FullyQualifiedSymbolName ), SymbolInfoPtr))
1261   Объявляет — IMAGEHLP_LINE64 FileAndLineInfo;
1262   Записывает в FileAndLineInfo.SizeOfStruct значение sizeof(FileAndLineInfo)
1265   Если (::SymGetLineFromAddr64(GProcessHandle, SymbolInfoPtr->Address, (::DWORD*)&OutColumnNumber, &FileAndLineInfo))
1267     Записывает в OutPathname значение (const ANSICHAR*)(FileAndLineInfo.FileName)
1268     Записывает в OutLineNumber значение FileAndLineInfo.LineNumber
1269     Возвращает true
1273 Возвращает false
```

<a id="sym-1205399"></a>

## WindowsPlatformTLS_Private::TIndices::TIndices

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 27 · function

```
WindowsPlatformTLS_Private::TIndices::TIndices()
```

AST · строки 27–35

```
30 Цикл — for (uint32 i = 0; i != Size; ++i)
33   Вызывает Queue.push(i + 1)
```

<a id="sym-1205400"></a>

## WindowsPlatformTLS_Private::TIndices::Alloc

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 37 · function

```
uint32 WindowsPlatformTLS_Private::TIndices::Alloc()
```

AST · строки 37–40

```
39 Возвращает Queue.pop() - 1
```

<a id="sym-1205401"></a>

## WindowsPlatformTLS_Private::TIndices::TryAlloc

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 42 · function

```
bool WindowsPlatformTLS_Private::TIndices::TryAlloc(uint32 & OutIndex)
```

AST · строки 42–50

```
44 Если (!Queue.try_pop(OutIndex))
46   Возвращает false
48 Обновляет OutIndex операцией -= с 1
49 Возвращает true
```

<a id="sym-1205402"></a>

## WindowsPlatformTLS_Private::TIndices::Free

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 52 · function

```
void WindowsPlatformTLS_Private::TIndices::Free(uint32 Value)
```

Передаёт управление Queue.push с аргументами Value + 1. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Queue.push(Value + 1)
```

<a id="sym-1205403"></a>

## WindowsPlatformTLS_Private::FStorage::GetThreadStorage

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 65 · function

```
void ** WindowsPlatformTLS_Private::FStorage::GetThreadStorage(uint32 ThreadIndex)
```

Возвращает результат индексирования Buffer значением ThreadIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

AST · строки 65–68

```
67 Возвращает Buffer[ThreadIndex]
```

<a id="sym-1205404"></a>

## WindowsPlatformTLS_Private::FStorage::GetThreadIndex

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 70 · function

```
uint32 WindowsPlatformTLS_Private::FStorage::GetThreadIndex(void ** ThreadStorage)
```

AST · строки 70–75

```
72 Объявляет — uint32 ThreadIndex = uint32((ThreadStorage - *Buffer) / MaxSlots);
73 Вызывает check(ThreadIndex < MaxThreads)
74 Возвращает ThreadIndex
```

<a id="sym-1205405"></a>

## WindowsPlatformTLS_Private::FStorage::ResetSlot

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 77 · function

```
void WindowsPlatformTLS_Private::FStorage::ResetSlot(uint32 SlotIndex)
```

AST · строки 77–83

```
79 Цикл — for (uint32 ThreadIndex = 0; ThreadIndex != MaxThreads; ++ThreadIndex)
81   Записывает в Buffer[ThreadIndex][SlotIndex] значение nullptr
```

<a id="sym-1205406"></a>

## WindowsPlatformTLS_Private::FStorage::ResetThread

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 85 · function

```
void WindowsPlatformTLS_Private::FStorage::ResetThread(uint32 ThreadIndex)
```

AST · строки 85–88

```
87 Вызывает FMemory::Memzero(Buffer[ThreadIndex], MaxSlots * sizeof(void*))
```

<a id="sym-1205407"></a>

## WindowsPlatformTLS_Private::OnThreadExit

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 96 · prototype

```
void WindowsPlatformTLS_Private::OnThreadExit(void * TlsValue)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205410)

<a id="sym-1205408"></a>

## WindowsPlatformTLS_Private::FSingleton::FSingleton

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 102 · function

```
WindowsPlatformTLS_Private::FSingleton::FSingleton()
```

AST · строки 102–105

```
104 Записывает в PrimarySlot значение Windows::FlsAlloc(&OnThreadExit)
```

<a id="sym-1205409"></a>

## WindowsPlatformTLS_Private::FSingleton::Get

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 108 · function

```
FSingleton & WindowsPlatformTLS_Private::FSingleton::Get()
```

Границы Ctags · строки 108–112

```
110 Объявляет — static FSingleton Singleton;
111 Возвращает Singleton
```

<a id="sym-1205410"></a>

## WindowsPlatformTLS_Private::OnThreadExit

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 120 · function

```
void WindowsPlatformTLS_Private::OnThreadExit(void * TlsValue)
```

AST · строки 120–135

```
122 Вызывает check(PrimarySlot < MaxSlots)
124 Ветка препроцессора — #if DO_CHECK
125   Объявляет — void* TlsValueLocal = Windows::FlsGetValue(PrimarySlot);
126   Вызывает checkf(TlsValue == TlsValueLocal, TEXT("%p - %p"), TlsValue, TlsValueLocal)
129 Вызывает Windows::FlsSetValue(PrimarySlot, nullptr)
131 Объявляет — void** ThreadStorage = (void**)TlsValue;
132 Объявляет — uint32 ThreadIndex = Storage.GetThreadIndex(ThreadStorage);
133 Вызывает Storage.ResetThread(ThreadIndex)
134 Вызывает FSingleton::Get().Threads.Free(ThreadIndex)
```

<a id="sym-1205411"></a>

## WindowsPlatformTLS_Private::AllocThreadStorage

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 137 · function

```
void ** WindowsPlatformTLS_Private::AllocThreadStorage()
```

AST · строки 137–143

```
139 Объявляет — uint32 ThreadIndex = FSingleton::Get().Threads.Alloc();
140 Объявляет — void** ThreadStorage = Storage.GetThreadStorage(ThreadIndex);
141 Вызывает Windows::FlsSetValue(PrimarySlot, ThreadStorage)
142 Возвращает ThreadStorage
```

<a id="sym-1205412"></a>

## FWindowsPlatformTLS::AllocTlsSlot

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 146 · function

```
uint32 FWindowsPlatformTLS::AllocTlsSlot()
```

AST · строки 146–155

```
148 Объявляет — uint32 Result;
149 Если (WindowsPlatformTLS_Private::FSingleton::Get().Slots.TryAlloc(Result))
151   Возвращает Result
153 Вызывает UE_LOGFMT(LogCore, Fatal, "Maximum number of TlsSlots (WINDOWS_MAX_NUM_TLS_SLOTS == {MaxSlots}) exceeded when calling AllocTlsSlot.", WindowsPlatformTLS_Private::MaxSlots)
```

<a id="sym-1205413"></a>

## FWindowsPlatformTLS::FreeTlsSlot

Source/Runtime/Core/Private/Windows/WindowsPlatformTLS.cpp, строка 157 · function

```
void FWindowsPlatformTLS::FreeTlsSlot(uint32 SlotIndex)
```

AST · строки 157–165

```
159 Объявляет — using namespace WindowsPlatformTLS_Private;
161 Вызывает checkf(SlotIndex < MaxSlots, TEXT("Invalid TLS slot index %u"), SlotIndex)
163 Вызывает Storage.ResetSlot(SlotIndex)
164 Вызывает FSingleton::Get().Slots.Free(SlotIndex)
```

<a id="sym-1205414"></a>

## FWindowsPlatformTime::InitTiming

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 27 · function

```
double FWindowsPlatformTime::InitTiming(void)
```

AST · строки 27–42

```
29 Объявляет — LARGE_INTEGER Frequency;
30 Вызывает verify( QueryPerformanceFrequency(&Frequency) )
31 Записывает в SecondsPerCycle значение 1.0 / (double)Frequency.QuadPart
32 Записывает в SecondsPerCycle64 значение 1.0 / (double)Frequency.QuadPart
36 Объявляет — static const float PollingInterval = 1.0f / 4.0f;
39 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateStatic( &FPlatformTime::UpdateCPUTime ), PollingInterval )
41 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1205415"></a>

## FWindowsPlatformTime::SystemTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 45 · function

```
void FWindowsPlatformTime::SystemTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

AST · строки 45–58

```
47 Объявляет — SYSTEMTIME st;
48 Вызывает GetLocalTime( &st )
50 Записывает в Year значение st.wYear
51 Записывает в Month значение st.wMonth
52 Записывает в DayOfWeek значение st.wDayOfWeek
53 Записывает в Day значение st.wDay
54 Записывает в Hour значение st.wHour
55 Записывает в Min значение st.wMinute
56 Записывает в Sec значение st.wSecond
57 Записывает в MSec значение st.wMilliseconds
```

<a id="sym-1205416"></a>

## FWindowsPlatformTime::UtcTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 61 · function

```
void FWindowsPlatformTime::UtcTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

AST · строки 61–74

```
63 Объявляет — SYSTEMTIME st;
64 Вызывает GetSystemTime( &st )
66 Записывает в Year значение st.wYear
67 Записывает в Month значение st.wMonth
68 Записывает в DayOfWeek значение st.wDayOfWeek
69 Записывает в Day значение st.wDay
70 Записывает в Hour значение st.wHour
71 Записывает в Min значение st.wMinute
72 Записывает в Sec значение st.wSecond
73 Записывает в MSec значение st.wMilliseconds
```

<a id="sym-1205417"></a>

## FFiletimeMisc::TicksFromFileTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 83 · function

```
uint64 FFiletimeMisc::TicksFromFileTime(const FILETIME & Filetime)
```

AST · строки 83–87

```
85 Объявляет — const uint64 NumTicks = (uint64(Filetime.dwHighDateTime) << 32) + Filetime.dwLowDateTime;
86 Возвращает NumTicks
```

<a id="sym-1205418"></a>

## FFiletimeMisc::ToSeconds

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 92 · function

```
double FFiletimeMisc::ToSeconds(const FILETIME & Filetime)
```

AST · строки 92–95

```
94 Возвращает double(TicksFromFileTime( Filetime ))/double(ETimespan::TicksPerSecond)
```

<a id="sym-1205419"></a>

## FWindowsPlatformTime::UpdateCPUTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 99 · function

```
bool FWindowsPlatformTime::UpdateCPUTime(float)
```

AST · строки 99–133

```
101 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FWindowsPlatformTime_UpdateCPUTime)
103 Объявляет — static double LastTotalProcessTime = 0.0f;
104 Объявляет — static double LastTotalUserAndKernelTime = 0.0f;
106 Объявляет — FILETIME CreationTime = {0};
107 Объявляет — FILETIME ExitTime = {0};
108 Объявляет — FILETIME KernelTime = {0};
109 Объявляет — FILETIME UserTime = {0};
110 Объявляет — FILETIME CurrentTime = {0};
112 Вызывает ::GetProcessTimes( ::GetCurrentProcess(), &CreationTime, &ExitTime, &KernelTime, &UserTime )
113 Вызывает ::GetSystemTimeAsFileTime( &CurrentTime )
115 Объявляет — const double CurrentTotalUserAndKernelTime = FFiletimeMisc::ToSeconds(KernelTime) + FFiletimeMisc::ToSeconds(UserTime);
116 Объявляет — const double CurrentTotalProcessTime = FFiletimeMisc::ToSeconds(CurrentTime)-FFiletimeMisc::ToSeconds(CreationTime);
118 Объявляет — const double IntervalProcessTime = CurrentTotalProcessTime - LastTotalProcessTime;
119 Объявляет — const double IntervalUserAndKernelTime = CurrentTotalUserAndKernelTime - LastTotalUserAndKernelTime;
123 Если ( IntervalUserAndKernelTime > 0.0 )
125   Записывает в CPUTimePctRelative значение (float)(IntervalUserAndKernelTime/IntervalProcessTime * 100.0)
127   Записывает в LastTotalProcessTime значение CurrentTotalProcessTime
128   Записывает в LastTotalUserAndKernelTime значение CurrentTotalUserAndKernelTime
129   Записывает в LastIntervalCPUTimeInSeconds значение IntervalUserAndKernelTime
132 Возвращает true
```

<a id="sym-1205420"></a>

## FWindowsPlatformTime::UpdateThreadCPUTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 135 · function

```
bool FWindowsPlatformTime::UpdateThreadCPUTime(float)
```

AST · строки 135–173

```
137 Операция — struct FThreadCPUTime { double LastTotalThreadTime = 0.0; double LastTotalThreadUserAndKernelTime = 0.0; }
143 Объявляет — thread_local FThreadCPUTime ThreadTimeInfo = {};
145 Объявляет — FILETIME ThreadCreationTime = {0};
146 Объявляет — FILETIME ThreadExitTime = {0};
147 Объявляет — FILETIME ThreadKernelTime = {0};
148 Объявляет — FILETIME ThreadUserTime = {0};
149 Объявляет — FILETIME CurrentTime = {0};
151 Вызывает ::GetThreadTimes(::GetCurrentThread(), &ThreadCreationTime, &ThreadExitTime, &ThreadKernelTime, &ThreadUserTime)
152 Вызывает ::GetSystemTimeAsFileTime(&CurrentTime)
154 Объявляет — const double CurrentTotalThreadUserAndKernelTime = FFiletimeMisc::ToSeconds(ThreadKernelTime) + FFiletimeMisc::ToSeconds(ThreadUserTime);
155 Объявляет — const double CurrentTotalThreadTime = FFiletimeMisc::ToSeconds(CurrentTime) - FFiletimeMisc::ToSeconds(ThreadCreationTime);
157 Объявляет — const double IntervalThreadTime = CurrentTotalThreadTime - ThreadTimeInfo.LastTotalThreadTime;
158 Объявляет — const double IntervalThreadUserAndKernelTime = CurrentTotalThreadUserAndKernelTime - ThreadTimeInfo.LastTotalThreadUserAndKernelTime;
162 Если (IntervalThreadUserAndKernelTime > 0.0)
164   Записывает в FWindowsTimeInternal::CurrentThreadCPUStats.ThreadCPUTimePctRelative значение (float)((IntervalThreadUserAndKernelTime / IntervalThreadTime) * 100.0)
167   Записывает в ThreadTimeInfo.LastTotalThreadTime значение CurrentTotalThreadTime
168   Записывает в ThreadTimeInfo.LastTotalThreadUserAndKernelTime значение CurrentTotalThreadUserAndKernelTime
169   Записывает в FWindowsTimeInternal::CurrentThreadCPUStats.LastIntervalThreadTime значение IntervalThreadUserAndKernelTime
172 Возвращает true
```

<a id="sym-1205421"></a>

## FWindowsPlatformTime::AutoUpdateGameThreadCPUTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 175 · function

```
void FWindowsPlatformTime::AutoUpdateGameThreadCPUTime(double UpdateInterval)
```

AST · строки 175–185

```
177 Объявляет — static bool bEnabledGameThreadTiming = false;
179 Если (!bEnabledGameThreadTiming)
181   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FPlatformTime::UpdateThreadCPUTime), (float)UpdateInterval)
183   Записывает в bEnabledGameThreadTiming значение true
```

<a id="sym-1205422"></a>

## FWindowsPlatformTime::GetCPUTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 187 · function

```
FCPUTime FWindowsPlatformTime::GetCPUTime()
```

AST · строки 187–190

```
189 Возвращает FCPUTime( CPUTimePctRelative / (float)FPlatformMisc::NumberOfCoresIncludingHyperthreads(), CPUTimePctRelative )
```

<a id="sym-1205423"></a>

## FWindowsPlatformTime::GetThreadCPUTime

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 192 · function

```
FCPUTime FWindowsPlatformTime::GetThreadCPUTime()
```

AST · строки 192–197

```
194 Возвращает FCPUTime(FWindowsTimeInternal::CurrentThreadCPUStats.ThreadCPUTimePctRelative / (float)FPlatformMisc::NumberOfCoresIncludingHyperthreads(), FWindowsTimeInternal::CurrentThreadCPUStats.ThreadCPUTimePctRelative)
```

<a id="sym-1205424"></a>

## FWindowsPlatformTime::GetLastIntervalThreadCPUTimeInSeconds

Source/Runtime/Core/Private/Windows/WindowsPlatformTime.cpp, строка 199 · function

```
double FWindowsPlatformTime::GetLastIntervalThreadCPUTimeInSeconds()
```

AST · строки 199–202

```
201 Возвращает FWindowsTimeInternal::CurrentThreadCPUStats.LastIntervalThreadTime
```

<a id="sym-1205425"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Windows/WindowsRunnableThread.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogThreadingWindows,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1205426"></a>

## FRunnableThreadWin::TranslateThreadPriority

Source/Runtime/Core/Private/Windows/WindowsRunnableThread.cpp, строка 13 · function

```
int FRunnableThreadWin::TranslateThreadPriority(EThreadPriority Priority)
```

AST · строки 13–55

```
16 Операция — static_assert(TPri_Num == 7, "Need to add a case for new TPri_xxx enum value");
18 Выбор ветви — switch (Priority)
20   Ветка TPri_AboveNormal
20     Возвращает THREAD_PRIORITY_ABOVE_NORMAL
21   Ветка TPri_Normal
21     Возвращает THREAD_PRIORITY_NORMAL
22   Ветка TPri_BelowNormal
22     Возвращает THREAD_PRIORITY_BELOW_NORMAL
23   Ветка TPri_Highest
23     Возвращает THREAD_PRIORITY_HIGHEST
24   Ветка TPri_TimeCritical
24     Возвращает THREAD_PRIORITY_HIGHEST
25   Ветка TPri_Lowest
25     Возвращает THREAD_PRIORITY_LOWEST
29   Ветка TPri_SlightlyBelowNormal
29     Возвращает THREAD_PRIORITY_NORMAL
53   Ветка default
53     Вызывает UE_LOGF(LogHAL, Fatal, "Unknown Priority passed to TranslateThreadPriority()")
53     Возвращает THREAD_PRIORITY_NORMAL
```

<a id="sym-1205427"></a>

## FRunnableThreadWin::GuardedRun

Source/Runtime/Core/Private/Windows/WindowsRunnableThread.cpp, строка 57 · function

```
uint32 FRunnableThreadWin::GuardedRun()
```

AST с фрагментами · строки 57–120

```
59 Объявляет — uint32 ExitCode = 0;
61 Вызывает FPlatformProcess::SetThreadAffinityMask(ThreadAffinityMask)
63 Вызывает FPlatformProcess::SetThreadName(*ThreadName)
66 Если (!FApp::bUseFixedSeed)
68   Вызывает FMath::RandInit(FPlatformTime::Cycles())
71 Объявляет — const TCHAR* CmdLine = ::GetCommandLineW();
72 Объявляет — bool bNoExceptionHandler = FParse::Param(::GetCommandLineW(), TEXT("noexceptionhandler"));
73 Ветка препроцессора — #if UE_BUILD_DEBUG
74   Если (true && !GAlwaysReportCrash)
76     Если (bNoExceptionHandler || (FPlatformMisc::IsDebuggerPresent() && !GAlwaysReportCrash))
79       Записывает в ExitCode значение Run()
81     Иначе
83       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
84         Фрагмент с неоднозначным синтаксисом — __try
87       Записывает в ExitCode значение Run()
89       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
90         Вызывает __except (FPlatformMisc::GetCrashHandlingType() == ECrashHandlingType::Default ? ReportCrash(GetExceptionInformation()) : EXCEPTION_CONTINUE_SEARCH)
92         Операция — __try { // Make sure the information which thread crashed makes it into the log. UE_LOGF( LogThreadingWindows, Error, "Runnable thread %ls crashed.", *ThreadName ); GWarn->Flush(); // Append the thread name at the end of the error report. FCString::StrncatTruncateDest( GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT(LINE_TERMINATOR_ANSI "Crash in runnable thread " ) ); FCString::StrncatTruncateDest( GErrorHist, UE_ARRAY_COUNT(GErrorHist), *ThreadName ); // Crashed. ExitCode = 1; GError->HandleError(); FPlatformMisc::RequestExit(true, TEXT("FRunnableThreadWin::GuardedRun.ExceptionHandler")); } __except(EXCEPTION_EXECUTE_HANDLER) { // The crash handler crashed itself, exit with a code which the // out-of-process monitor will be able to pick up and report into // analytics. TerminateProcess(GetCurrentProcess(), (UINT)ECrashExitCodes::CrashHandlerCrashed); }
119   Возвращает ExitCode
```

<a id="sym-1205428"></a>

## FRunnableThreadWin::SetThreadAffinity

Source/Runtime/Core/Private/Windows/WindowsRunnableThread.cpp, строка 122 · function

```
bool FRunnableThreadWin::SetThreadAffinity(const FThreadAffinity & Affinity)
```

AST · строки 122–150

```
129 Если (FWindowsPlatformProcess::IsProcessAffinitySet())
131   Возвращает false
134 Объявляет — const FProcessorGroupDesc& ProcessorGroups = FPlatformMisc::GetProcessorGroupDesc();
135 Объявляет — int32 CpuGroupCount = ProcessorGroups.NumProcessorGroups;
136 Вызывает check(Affinity.ProcessorGroup < CpuGroupCount)
138 Объявляет — GROUP_AFFINITY GroupAffinity = {};
139 Объявляет — GROUP_AFFINITY PreviousGroupAffinity = {};
140 Записывает в GroupAffinity.Mask значение Affinity.ThreadAffinityMask & ProcessorGroups.ThreadAffinities[Affinity.ProcessorGroup]
141 Записывает в GroupAffinity.Group значение Affinity.ProcessorGroup
142 Если (SetThreadGroupAffinity(Thread, &GroupAffinity, &PreviousGroupAffinity) == 0)
144   Объявляет — DWORD LastError = GetLastError();
145   Вызывает UE_LOGF( LogThreadingWindows, Warning, "Runnable thread %ls call to SetThreadAffinity failed with: 0x%x", *ThreadName, LastError)
146   Возвращает false
148 Записывает в ThreadAffinityMask значение Affinity.ThreadAffinityMask
149 Возвращает PreviousGroupAffinity.Mask != GroupAffinity.Mask || PreviousGroupAffinity.Group != GroupAffinity.Group
```

<a id="sym-1205429"></a>

## FRunnableThreadWin::Run

Source/Runtime/Core/Private/Windows/WindowsRunnableThread.cpp, строка 152 · function

```
uint32 FRunnableThreadWin::Run()
```

AST · строки 152–181

```
154 Объявляет — uint32 ExitCode = 1;
155 Вызывает check(Runnable)
157 Если (Runnable->Init() == true)
159   Вызывает ThreadInitSyncEvent->Trigger()
162   Вызывает SetTls()
164   Записывает в ExitCode значение Runnable->Run()
167   Вызывает Runnable->Exit()
169   Ветка препроцессора — #if STATS
170     Вызывает FThreadStats::Shutdown()
172   Вызывает FreeTls()
174 Иначе
177   Вызывает ThreadInitSyncEvent->Trigger()
180 Возвращает ExitCode
```

<a id="sym-1205430"></a>

## TPlus::operator ()

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 14 · function

```
UE_REWRITE T TPlus::operator ()(const T & A,const T & B)
```

AST · строки 14–14

```
14 Возвращает A + B
```

<a id="sym-1205431"></a>

## TPlus::operator ()

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 20 · function

```
decltype(A+B) TPlus::operator ()(U && A,V && B)
```

AST · строки 20–20

```
20 Возвращает A + B
```

<a id="sym-1205432"></a>

## Algo::Accumulate

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 36 · function

```
T Algo::Accumulate(const A & Input,T Init,OpT Op)
```

AST · строки 36–44

```
38 Объявляет — T Result = MoveTemp(Init);
39 Перебор — for (const auto& InputElem : Input)
41   Записывает в Result значение Invoke(Op, MoveTemp(Result), InputElem)
43 Возвращает Result
```

<a id="sym-1205433"></a>

## Algo::Accumulate

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 55 · function

```
UE_REWRITE T Algo::Accumulate(const A & Input,T Init)
```

AST · строки 55–58

```
57 Возвращает Accumulate(Input, MoveTemp(Init), TPlus<>())
```

<a id="sym-1205434"></a>

## Algo::TransformAccumulate

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 71 · function

```
T Algo::TransformAccumulate(const A & Input,MapT MapOp,T Init,OpT Op)
```

AST · строки 71–79

```
73 Объявляет — T Result = MoveTemp(Init);
74 Перебор — for (const auto& InputElem : Input)
76   Записывает в Result значение Invoke(Op, MoveTemp(Result), Invoke(MapOp, InputElem))
78 Возвращает Result
```

<a id="sym-1205435"></a>

## Algo::TransformAccumulate

Source/Runtime/Core/Public/Algo/Accumulate.h, строка 91 · function

```
UE_REWRITE T Algo::TransformAccumulate(const A & Input,MapT MapOp,T Init)
```

AST · строки 91–94

```
93 Возвращает TransformAccumulate(Input, MapOp, MoveTemp(Init), TPlus<>())
```

<a id="sym-1205436"></a>

## Algo::AllOf

Source/Runtime/Core/Public/Algo/AllOf.h, строка 19 · function

```
bool Algo::AllOf(const RangeType & Range)
```

AST · строки 19–30

```
21 Перебор — for (const auto& Element : Range)
23   Если (!Element)
25     Возвращает false
29 Возвращает true
```

<a id="sym-1205437"></a>

## Algo::AllOf

Source/Runtime/Core/Public/Algo/AllOf.h, строка 41 · function

```
bool Algo::AllOf(const RangeType & Range,ProjectionType Projection)
```

AST · строки 41–52

```
43 Перебор — for (const auto& Element : Range)
45   Если (!Invoke(Projection, Element))
47     Возвращает false
51 Возвращает true
```

<a id="sym-1205438"></a>

## Algo::AnyOf

Source/Runtime/Core/Public/Algo/AnyOf.h, строка 20 · function

```
UE_REWRITE bool Algo::AnyOf(const RangeType & Range)
```

AST · строки 20–23

```
22 Возвращает !Algo::NoneOf(Range)
```

<a id="sym-1205439"></a>

## Algo::AnyOf

Source/Runtime/Core/Public/Algo/AnyOf.h, строка 34 · function

```
UE_REWRITE bool Algo::AnyOf(const RangeType & Range,ProjectionType Projection)
```

AST · строки 34–37

```
36 Возвращает !Algo::NoneOf(Range, MoveTemp(Projection))
```

<a id="sym-1205440"></a>

## Algo::AnyOf

Source/Runtime/Core/Public/Algo/AnyOf.h, строка 49 · function

```
UE_REWRITE bool Algo::AnyOf(const RangeType & Range,ProjectionType Projection,ENoRef NoRef)
```

AST · строки 49–52

```
51 Возвращает !Algo::NoneOf(Range, MoveTemp(Projection), NoRef)
```

<a id="sym-1205441"></a>

## AlgoImpl::LowerBoundInternal

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 23 · function

```
SizeType AlgoImpl::LowerBoundInternal(RangeValueType * First,const SizeType Num,const PredicateValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 23–43

```
26 Объявляет — SizeType Start = 0;
28 Объявляет — SizeType Size = Num;
31 Цикл с условием — while (Size > 0)
33   Объявляет — const SizeType LeftoverSize = Size % 2;
34   Записывает в Size значение Size / 2
36   Объявляет — const SizeType CheckIndex = Start + Size;
37   Объявляет — const SizeType StartIfLess = CheckIndex + LeftoverSize;
39   Объявляет — auto&& CheckValue = Invoke(Projection, First[CheckIndex]);
40   Записывает в Start значение SortPredicate(CheckValue, Value) ? StartIfLess : Start
42 Возвращает Start
```

<a id="sym-1205442"></a>

## AlgoImpl::UpperBoundInternal

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 56 · function

```
SizeType AlgoImpl::UpperBoundInternal(RangeValueType * First,const SizeType Num,const PredicateValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 56–77

```
59 Объявляет — SizeType Start = 0;
61 Объявляет — SizeType Size = Num;
64 Цикл с условием — while (Size > 0)
66   Объявляет — const SizeType LeftoverSize = Size % 2;
67   Записывает в Size значение Size / 2
69   Объявляет — const SizeType CheckIndex = Start + Size;
70   Объявляет — const SizeType StartIfLess = CheckIndex + LeftoverSize;
72   Объявляет — auto&& CheckValue = Invoke(Projection, First[CheckIndex]);
73   Записывает в Start значение !SortPredicate(Value, CheckValue) ? StartIfLess : Start
76 Возвращает Start
```

<a id="sym-1205443"></a>

## Algo::LowerBound

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 92 · function

```
decltype(GetNum (Range)) Algo::LowerBound(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 92–95

```
94 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-1205444"></a>

## Algo::LowerBound

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 97 · function

```
decltype(GetNum (Range)) Algo::LowerBound(const RangeType & Range,const ValueType & Value)
```

AST · строки 97–100

```
99 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-1205445"></a>

## Algo::LowerBoundBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 113 · function

```
decltype(GetNum (Range)) Algo::LowerBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 113–116

```
115 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, Projection, SortPredicate)
```

<a id="sym-1205446"></a>

## Algo::LowerBoundBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 118 · function

```
decltype(GetNum (Range)) Algo::LowerBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 118–121

```
120 Возвращает AlgoImpl::LowerBoundInternal(GetData(Range), GetNum(Range), Value, Projection, TLess<>())
```

<a id="sym-1205447"></a>

## Algo::UpperBound

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 133 · function

```
decltype(GetNum (Range)) Algo::UpperBound(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 133–136

```
135 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-1205448"></a>

## Algo::UpperBound

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 138 · function

```
decltype(GetNum (Range)) Algo::UpperBound(const RangeType & Range,const ValueType & Value)
```

AST · строки 138–141

```
140 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-1205449"></a>

## Algo::UpperBoundBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 154 · function

```
decltype(GetNum (Range)) Algo::UpperBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 154–157

```
156 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, Projection, SortPredicate)
```

<a id="sym-1205450"></a>

## Algo::UpperBoundBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 159 · function

```
decltype(GetNum (Range)) Algo::UpperBoundBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 159–162

```
161 Возвращает AlgoImpl::UpperBoundInternal(GetData(Range), GetNum(Range), Value, Projection, TLess<>())
```

<a id="sym-1205451"></a>

## Algo::BinarySearch

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 173 · function

```
decltype(GetNum (Range)) Algo::BinarySearch(const RangeType & Range,const ValueType & Value,SortPredicateType SortPredicate)
```

AST · строки 173–186

```
175 Объявляет — auto CheckIndex = LowerBound(Range, Value, SortPredicate);
176 Если (CheckIndex < GetNum(Range))
178   Объявляет — auto&& CheckValue = GetData(Range)[CheckIndex];
180   Если (!SortPredicate(Value, CheckValue))
182     Возвращает CheckIndex
185 Возвращает INDEX_NONE
```

<a id="sym-1205452"></a>

## Algo::BinarySearch

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 188 · function

```
UE_REWRITE auto Algo::BinarySearch(const RangeType & Range,const ValueType & Value)
```

AST · строки 188–191

```
190 Возвращает BinarySearch(Range, Value, TLess<>())
```

<a id="sym-1205453"></a>

## Algo::BinarySearchBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 203 · function

```
decltype(GetNum (Range)) Algo::BinarySearchBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 203–216

```
205 Объявляет — auto CheckIndex = LowerBoundBy(Range, Value, Projection, SortPredicate);
206 Если (CheckIndex < GetNum(Range))
208   Объявляет — auto&& CheckValue = Invoke(Projection, GetData(Range)[CheckIndex]);
210   Если (!SortPredicate(Value, CheckValue))
212     Возвращает CheckIndex
215 Возвращает INDEX_NONE
```

<a id="sym-1205454"></a>

## Algo::BinarySearchBy

Source/Runtime/Core/Public/Algo/BinarySearch.h, строка 218 · function

```
UE_REWRITE auto Algo::BinarySearchBy(const RangeType & Range,const ValueType & Value,ProjectionType Projection)
```

AST · строки 218–221

```
220 Возвращает BinarySearchBy(Range, Value, Projection, TLess<>())
```

<a id="sym-1205455"></a>

## Algo::Private::Compare

Source/Runtime/Core/Public/Algo/Compare.h, строка 15 · function

```
bool Algo::Private::Compare(const InAT & InputA,const InBT & InputB,ProjectionT Projection,PredicateT Predicate)
```

AST · строки 15–37

```
17 Объявляет — const SIZE_T SizeA = GetNum(InputA);
18 Объявляет — const SIZE_T SizeB = GetNum(InputB);
20 Если (SizeA != SizeB)
22   Возвращает false
25 Объявляет — auto* A = GetData(InputA);
26 Объявляет — auto* B = GetData(InputB);
28 Цикл — for (SIZE_T Count = SizeA; Count; --Count)
30   Если (!Invoke(Predicate, Invoke(Projection, *A++), Invoke(Projection, *B++)))
32     Возвращает false
36 Возвращает true
```

<a id="sym-1205456"></a>

## Algo::Compare

Source/Runtime/Core/Public/Algo/Compare.h, строка 51 · function

```
bool Algo::Compare(const InAT & InputA,const InBT & InputB)
```

AST · строки 51–54

```
53 Возвращает Private::Compare(InputA, InputB, FIdentityFunctor(), TEqualTo<>())
```

<a id="sym-1205457"></a>

## Algo::Compare

Source/Runtime/Core/Public/Algo/Compare.h, строка 66 · function

```
bool Algo::Compare(const InAT & InputA,const InBT & InputB,PredicateT Predicate)
```

AST · строки 66–69

```
68 Возвращает Private::Compare(InputA, InputB, FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205458"></a>

## Algo::CompareBy

Source/Runtime/Core/Public/Algo/Compare.h, строка 81 · function

```
bool Algo::CompareBy(const InAT & InputA,const InBT & InputB,ProjectionT Projection)
```

AST · строки 81–84

```
83 Возвращает Private::Compare(InputA, InputB, MoveTemp(Projection), TEqualTo<>())
```

<a id="sym-1205459"></a>

## Algo::CompareBy

Source/Runtime/Core/Public/Algo/Compare.h, строка 97 · function

```
bool Algo::CompareBy(const InAT & InputA,const InBT & InputB,ProjectionT Projection,PredicateT Predicate)
```

AST · строки 97–100

```
99 Возвращает Private::Compare(InputA, InputB, MoveTemp(Projection), MoveTemp(Predicate))
```

<a id="sym-1205460"></a>

## Algo::CompareMap

Source/Runtime/Core/Public/Algo/Compare.h, строка 125 · function

```
int Algo::CompareMap(const MapType & A,const MapType & B,KeyLessThanType KeyLessThan,ValueLessThanType ValueLessThan)
```

AST · строки 125–191

```
127 Операция — using KeyType = typename MapType::KeyType;
128 Операция — using ValueType = typename MapType::ValueType;
129 Если (A.Num() != B.Num())
131   Возвращает A.Num() < B.Num() ? -1 : 1
133 Если (A.Num() == 0)
135   Возвращает 0
138 Объявляет — bool bAllKeysOfAAreInB = true;
139 Объявляет — const KeyType* MinKeyWithDifference = nullptr;
140 Объявляет — bool bMinKeyIsLessInA = false;
141 Перебор — for (const auto& Pair : A) // TPair<KeyType, ValueType>
143   Объявляет — const ValueType* BValue = B.Find(Pair.Key);
144   Объявляет — int Compare = 0;
145   Если (!BValue)
147     Записывает в bAllKeysOfAAreInB значение false
148     Записывает в Compare значение -1
150   Иначе
150     Если (ValueLessThan(Pair.Value, *BValue))
152       Записывает в Compare значение -1
154     Иначе
154       Если (ValueLessThan(*BValue, Pair.Value))
156         Записывает в Compare значение 1
158   Если (Compare != 0)
160     Если (!MinKeyWithDifference || KeyLessThan(Pair.Key, *MinKeyWithDifference))
162       Записывает в MinKeyWithDifference значение &Pair.Key
163       Записывает в bMinKeyIsLessInA значение Compare < 0
170 Если (!bAllKeysOfAAreInB)
174   Перебор — for (const auto& Pair : B) // TPair<KeyType, ValueType>
176     Если (!A.Contains(Pair.Key))
178       Если (!MinKeyWithDifference || KeyLessThan(Pair.Key, *MinKeyWithDifference))
180         Записывает в MinKeyWithDifference значение &Pair.Key
181         Записывает в bMinKeyIsLessInA значение false
186 Если (MinKeyWithDifference)
188   Возвращает bMinKeyIsLessInA ? -1 : 1
190 Возвращает 0
```

<a id="sym-1205461"></a>

## Algo::CompareMap

Source/Runtime/Core/Public/Algo/Compare.h, строка 194 · function

```
int Algo::CompareMap(const MapType & A,const MapType & B)
```

AST · строки 194–197

```
196 Возвращает CompareMap(A, B, TLess<>(), TLess<>())
```

<a id="sym-1205462"></a>

## Algo::CompareMap

Source/Runtime/Core/Public/Algo/Compare.h, строка 200 · function

```
int Algo::CompareMap(const MapType & A,const MapType & B,KeyLessThanType KeyLessThan)
```

AST · строки 200–203

```
202 Возвращает CompareMap(A, B, MoveTempIfPossible(KeyLessThan), TLess<>())
```

<a id="sym-1205463"></a>

## Algo::CompareSet

Source/Runtime/Core/Public/Algo/Compare.h, строка 224 · function

```
int Algo::CompareSet(const SetType & A,const SetType & B,KeyLessThanType KeyLessThan)
```

AST · строки 224–273

```
226 Операция — using KeyType = typename SetType::ElementType;
227 Если (A.Num() != B.Num())
229   Возвращает A.Num() < B.Num() ? -1 : 1
231 Если (A.Num() == 0)
233   Возвращает 0
236 Объявляет — const KeyType* MinKeyWithDifference = nullptr;
237 Объявляет — bool bMinKeyIsLessInA = false;
238 Перебор — for (const KeyType& AKey : A)
240   Если (!B.Contains(AKey))
242     Если (!MinKeyWithDifference || KeyLessThan(AKey, *MinKeyWithDifference))
244       Записывает в MinKeyWithDifference значение &AKey
245       Записывает в bMinKeyIsLessInA значение true
252 Если (MinKeyWithDifference)
256   Перебор — for (const KeyType& BKey : B)
258     Если (!A.Contains(BKey))
260       Если (!MinKeyWithDifference || KeyLessThan(BKey, *MinKeyWithDifference))
262         Записывает в MinKeyWithDifference значение &BKey
263         Записывает в bMinKeyIsLessInA значение false
268 Если (MinKeyWithDifference)
270   Возвращает bMinKeyIsLessInA ? -1 : 1
272 Возвращает 0
```

<a id="sym-1205464"></a>

## Algo::CompareSet

Source/Runtime/Core/Public/Algo/Compare.h, строка 276 · function

```
int Algo::CompareSet(const SetType & A,const SetType & B)
```

AST · строки 276–279

```
278 Возвращает CompareSet(A, B, TLess<>())
```

<a id="sym-1205465"></a>

## Algo::Contains

Source/Runtime/Core/Public/Algo/Contains.h, строка 19 · function

```
UE_REWRITE bool Algo::Contains(RangeType && Range,const ValueType & Value)
```

AST · строки 19–22

```
21 Возвращает !!Algo::Find(Forward<RangeType>(Range), Value)
```

<a id="sym-1205466"></a>

## Algo::ContainsBy

Source/Runtime/Core/Public/Algo/Contains.h, строка 34 · function

```
UE_REWRITE bool Algo::ContainsBy(RangeType && Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 34–37

```
36 Возвращает !!Algo::FindBy(Forward<RangeType>(Range), Value, MoveTemp(Proj))
```

<a id="sym-1205467"></a>

## Algo::CopyIf

Source/Runtime/Core/Public/Algo/Copy.h, строка 18 · function

```
void Algo::CopyIf(const InT & Input,OutT & Output,PredicateT Predicate)
```

AST · строки 18–27

```
20 Перебор — for (const auto& Value : Input)
22   Если (Invoke(Predicate, Value))
24     Вызывает Output.Add(Value)
```

<a id="sym-1205468"></a>

## Algo::Copy

Source/Runtime/Core/Public/Algo/Copy.h, строка 36 · function

```
void Algo::Copy(const InT & Input,OutT & Output)
```

AST · строки 36–42

```
38 Перебор — for (const auto& Value : Input)
40   Вызывает Output.Add(Value)
```

<a id="sym-1205469"></a>

## Algo::Copy

Source/Runtime/Core/Public/Algo/Copy.h, строка 52 · function

```
void Algo::Copy(const InT & Input,OutT & Output,ENoRef NoRef)
```

AST · строки 52–58

```
54 Перебор — for (const auto Value : Input)
56   Вызывает Output.Add(Value)
```

<a id="sym-1205470"></a>

## Algo::Count

Source/Runtime/Core/Public/Algo/Count.h, строка 16 · function

```
SIZE_T Algo::Count(const InT & Input,const ValueT & InValue)
```

AST · строки 16–27

```
18 Объявляет — SIZE_T Result = 0;
19 Перебор — for (const auto& Value : Input)
21   Если (Value == InValue)
23     Операция — ++Result
26 Возвращает Result
```

<a id="sym-1205471"></a>

## Algo::CountIf

Source/Runtime/Core/Public/Algo/Count.h, строка 36 · function

```
SIZE_T Algo::CountIf(const InT & Input,PredicateT Predicate)
```

AST · строки 36–47

```
38 Объявляет — SIZE_T Result = 0;
39 Перебор — for (const auto& Value : Input)
41   Если (Invoke(Predicate, Value))
43     Операция — ++Result
46 Возвращает Result
```

<a id="sym-1205472"></a>

## Algo::CountBy

Source/Runtime/Core/Public/Algo/Count.h, строка 57 · function

```
SIZE_T Algo::CountBy(const InT & Input,const ValueT & InValue,ProjectionT Proj)
```

AST · строки 57–68

```
59 Объявляет — SIZE_T Result = 0;
60 Перебор — for (const auto& Value : Input)
62   Если (Invoke(Proj, Value) == InValue)
64     Операция — ++Result
67 Возвращает Result
```

<a id="sym-1205473"></a>

## AlgoImpl::FindBy

Source/Runtime/Core/Public/Algo/Find.h, строка 13 · function

```
TRangePointerType<typename TRemoveReference<RangeType>::Type>::Type AlgoImpl::FindBy(RangeType && Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 13–24

```
15 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
17   Если (Invoke(Proj, Elem) == Value)
19     Возвращает &Elem
23 Возвращает nullptr
```

<a id="sym-1205474"></a>

## AlgoImpl::FindByPredicate

Source/Runtime/Core/Public/Algo/Find.h, строка 27 · function

```
TRangePointerType<typename TRemoveReference<RangeType>::Type>::Type AlgoImpl::FindByPredicate(RangeType && Range,PredicateType Pred)
```

AST · строки 27–38

```
29 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
31   Если (Invoke(Pred, Elem))
33     Возвращает &Elem
37 Возвращает nullptr
```

<a id="sym-1205475"></a>

## Algo::Find

Source/Runtime/Core/Public/Algo/Find.h, строка 52 · function

```
decltype(AlgoImpl::FindBy (Forward<RangeType> (Range),Value,FIdentityFunctor ())) Algo::Find(RangeType && Range,const ValueType & Value)
```

AST · строки 52–56

```
55 Возвращает AlgoImpl::FindBy(Forward<RangeType>(Range), Value, FIdentityFunctor())
```

<a id="sym-1205476"></a>

## Algo::FindBy

Source/Runtime/Core/Public/Algo/Find.h, строка 68 · function

```
decltype(AlgoImpl::FindBy (Forward<RangeType> (Range),Value,MoveTemp (Proj))) Algo::FindBy(RangeType && Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 68–72

```
71 Возвращает AlgoImpl::FindBy(Forward<RangeType>(Range), Value, MoveTemp(Proj))
```

<a id="sym-1205477"></a>

## Algo::FindByPredicate

Source/Runtime/Core/Public/Algo/Find.h, строка 83 · function

```
decltype(AlgoImpl::FindByPredicate (Forward<RangeType> (Range),MoveTemp (Pred))) Algo::FindByPredicate(RangeType && Range,PredicateType Pred)
```

AST · строки 83–87

```
86 Возвращает AlgoImpl::FindByPredicate(Forward<RangeType>(Range), MoveTemp(Pred))
```

<a id="sym-1205478"></a>

## AlgoImpl::FindLastBy

Source/Runtime/Core/Public/Algo/FindLast.h, строка 12 · function

```
T * AlgoImpl::FindLastBy(T * First,SIZE_T Num,const ValueType & Value,ProjectionType Proj)
```

AST · строки 12–23

```
14 Цикл — for (T* Last = First + Num; First != Last;)
16   Если (Invoke(Proj, *--Last) == Value)
18     Возвращает Last
22 Возвращает nullptr
```

<a id="sym-1205479"></a>

## AlgoImpl::FindLastByPredicate

Source/Runtime/Core/Public/Algo/FindLast.h, строка 26 · function

```
T * AlgoImpl::FindLastByPredicate(T * First,SIZE_T Num,PredicateType Pred)
```

AST · строки 26–37

```
28 Цикл — for (T* Last = First + Num; First != Last;)
30   Если (Invoke(Pred, *--Last))
32     Возвращает Last
36 Возвращает nullptr
```

<a id="sym-1205480"></a>

## Algo::FindLast

Source/Runtime/Core/Public/Algo/FindLast.h, строка 51 · function

```
decltype(AlgoImpl::FindLastBy (GetData (Range),GetNum (Range),Value,FIdentityFunctor ())) Algo::FindLast(RangeType && Range,const ValueType & Value)
```

AST · строки 51–55

```
54 Возвращает AlgoImpl::FindLastBy(GetData(Range), GetNum(Range), Value, FIdentityFunctor())
```

<a id="sym-1205481"></a>

## Algo::FindLastBy

Source/Runtime/Core/Public/Algo/FindLast.h, строка 67 · function

```
decltype(AlgoImpl::FindLastBy (GetData (Range),GetNum (Range),Value,MoveTemp (Proj))) Algo::FindLastBy(RangeType && Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 67–71

```
70 Возвращает AlgoImpl::FindLastBy(GetData(Range), GetNum(Range), Value, MoveTemp(Proj))
```

<a id="sym-1205482"></a>

## Algo::FindLastByPredicate

Source/Runtime/Core/Public/Algo/FindLast.h, строка 82 · function

```
decltype(AlgoImpl::FindLastByPredicate (GetData (Range),GetNum (Range),MoveTemp (Pred))) Algo::FindLastByPredicate(RangeType && Range,PredicateType Pred)
```

AST · строки 82–86

```
85 Возвращает AlgoImpl::FindLastByPredicate(GetData(Range), GetNum(Range), MoveTemp(Pred))
```

<a id="sym-1205483"></a>

## AlgoImpl::FindSequence

Source/Runtime/Core/Public/Algo/FindSequence.h, строка 10 · function

```
WhereType * AlgoImpl::FindSequence(WhereType * First,WhereType * Last,WhatType * WhatFirst,WhatType * WhatLast)
```

AST · строки 10–31

```
12 Цикл — for (; ; ++First)
14   Объявляет — WhereType* It = First;
15   Цикл — for (WhatType* WhatIt = WhatFirst; ; ++It, ++WhatIt)
17     Если (WhatIt == WhatLast)
19       Возвращает First
21     Если (It == Last)
23       Возвращает nullptr
25     Если (!(*It == *WhatIt))
27       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1205484"></a>

## Algo::FindSequence

Source/Runtime/Core/Public/Algo/FindSequence.h, строка 46 · function

```
decltype(AlgoImpl::FindSequence (GetData (Where),GetData (Where)+GetNum (Where),GetData (What),GetData (What)+GetNum (What))) Algo::FindSequence(const RangeWhereType & Where,const RangeWhatType & What)
```

AST · строки 46–59

```
49 Если (GetNum(What) > GetNum(Where))
51   Возвращает nullptr
53 Иначе
55   Возвращает AlgoImpl::FindSequence( GetData(Where), GetData(Where) + GetNum(Where), GetData(What), GetData(What) + GetNum(What))
```

<a id="sym-1205485"></a>

## Algo::FindSortedStringCaseInsensitive

Source/Runtime/Core/Public/Algo/FindSortedStringCaseInsensitive.h, строка 18 · prototype

```
int32 Algo::FindSortedStringCaseInsensitive(const TCHAR * Str,const TCHAR * const * SortedArray,int32 ArrayCount)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189177)

Комментарий исходника

```
Finds a string in an array of sorted strings, by case-insensitive search, by using binary subdivision of the array.

@param  Str          The string to look for.
@param  SortedArray  The array of strings to search.  The strings must be sorted lexicographically, case-insensitively.
@param  ArrayCount   The number of strings in the array.

@return The index of the found string in the array, or -1 if the string was not found.
```

<a id="sym-1205486"></a>

## Algo::FindSortedStringCaseInsensitive

Source/Runtime/Core/Public/Algo/FindSortedStringCaseInsensitive.h, строка 29 · function

```
UE_REWRITE int32 Algo::FindSortedStringCaseInsensitive(const TCHAR * Str,const TCHAR * const (& SortedArray)[ArraySize])
```

Возвращает результат FindSortedStringCaseInsensitive с аргументами Str, SortedArray, ArraySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FindSortedStringCaseInsensitive(Str, SortedArray, ArraySize)
```

<a id="sym-1205487"></a>

## Algo::ForEachIf

Source/Runtime/Core/Public/Algo/ForEach.h, строка 18 · function

```
void Algo::ForEachIf(InT && Input,PredicateT Predicate,CallableT Callable)
```

AST · строки 18–27

```
20 Перебор — for (auto& Value : Input)
22   Если (Invoke(Predicate, Value))
24     Вызывает Invoke(Callable, Value)
```

<a id="sym-1205488"></a>

## Algo::ForEach

Source/Runtime/Core/Public/Algo/ForEach.h, строка 36 · function

```
void Algo::ForEach(InT && Input,CallableT Callable)
```

AST · строки 36–42

```
38 Перебор — for (auto& Value : Input)
40   Вызывает Invoke(Callable, Value)
```

<a id="sym-1205489"></a>

## Algo::HeapSort

Source/Runtime/Core/Public/Algo/HeapSort.h, строка 18 · function

```
UE_REWRITE void Algo::HeapSort(RangeType && Range)
```

AST · строки 18–21

```
20 Вызывает AlgoImpl::HeapSortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205490"></a>

## Algo::HeapSort

Source/Runtime/Core/Public/Algo/HeapSort.h, строка 30 · function

```
UE_REWRITE void Algo::HeapSort(RangeType && Range,PredicateType Predicate)
```

AST · строки 30–33

```
32 Вызывает AlgoImpl::HeapSortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205491"></a>

## Algo::HeapSortBy

Source/Runtime/Core/Public/Algo/HeapSort.h, строка 42 · function

```
UE_REWRITE void Algo::HeapSortBy(RangeType && Range,ProjectionType Projection)
```

AST · строки 42–45

```
44 Вызывает AlgoImpl::HeapSortInternal(GetData(Range), GetNum(Range), Projection, TLess<>())
```

<a id="sym-1205492"></a>

## Algo::HeapSortBy

Source/Runtime/Core/Public/Algo/HeapSort.h, строка 55 · function

```
UE_REWRITE void Algo::HeapSortBy(RangeType && Range,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 55–58

```
57 Вызывает AlgoImpl::HeapSortInternal(GetData(Range), GetNum(Range), MoveTemp(Projection), MoveTemp(Predicate))
```

<a id="sym-1205493"></a>

## Algo::Heapify

Source/Runtime/Core/Public/Algo/Heapify.h, строка 20 · function

```
UE_REWRITE void Algo::Heapify(RangeType && Range)
```

AST · строки 20–23

```
22 Вызывает AlgoImpl::HeapifyInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205494"></a>

## Algo::Heapify

Source/Runtime/Core/Public/Algo/Heapify.h, строка 32 · function

```
UE_REWRITE void Algo::Heapify(RangeType && Range,PredicateType Predicate)
```

AST · строки 32–35

```
34 Вызывает AlgoImpl::HeapifyInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), Predicate)
```

<a id="sym-1205495"></a>

## Algo::HeapifyBy

Source/Runtime/Core/Public/Algo/Heapify.h, строка 45 · function

```
UE_REWRITE void Algo::HeapifyBy(RangeType && Range,ProjectionType Projection)
```

AST · строки 45–48

```
47 Вызывает AlgoImpl::HeapifyInternal(GetData(Range), GetNum(Range), Projection, TLess<>())
```

<a id="sym-1205496"></a>

## Algo::HeapifyBy

Source/Runtime/Core/Public/Algo/Heapify.h, строка 58 · function

```
UE_REWRITE void Algo::HeapifyBy(RangeType && Range,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 58–61

```
60 Вызывает AlgoImpl::HeapifyInternal(GetData(Range), GetNum(Range), Projection, Predicate)
```

<a id="sym-1205497"></a>

## AlgoImpl::HeapGetLeftChildIndex

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 27 · function

```
IndexType AlgoImpl::HeapGetLeftChildIndex(IndexType Index)
```

AST · строки 27–30

```
29 Возвращает Index * 2 + 1
```

<a id="sym-1205498"></a>

## AlgoImpl::HeapIsLeaf

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 39 · function

```
bool AlgoImpl::HeapIsLeaf(IndexType Index,IndexType Count)
```

AST · строки 39–42

```
41 Возвращает HeapGetLeftChildIndex(Index) >= Count
```

<a id="sym-1205499"></a>

## AlgoImpl::HeapGetParentIndex

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 51 · function

```
IndexType AlgoImpl::HeapGetParentIndex(IndexType Index)
```

AST · строки 51–54

```
53 Возвращает (Index - 1) / 2
```

<a id="sym-1205500"></a>

## AlgoImpl::HeapSiftDown

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 66 · function

```
void AlgoImpl::HeapSiftDown(IteratorType Heap,IndexType Index,const IndexType Count,const ProjectionType & InProj,const PredicateType & Predicate)
```

AST с фрагментами · строки 66–100

```
68 Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
69   Объявляет — const ProjectionType& Proj = InProj;
70   Ветка препроцессора — #else
71     Объявляет — auto&& Proj = Projection(InProj);
73 Цикл с условием — while (!HeapIsLeaf(Index, Count))
75   Объявляет — const IndexType LeftChildIndex = HeapGetLeftChildIndex(Index);
76   Объявляет — const IndexType RightChildIndex = LeftChildIndex + 1;
78   Объявляет — IndexType MinChildIndex = LeftChildIndex;
79   Если (RightChildIndex < Count)
81     Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
82       Записывает в MinChildIndex значение Predicate( Invoke(Proj, Heap[LeftChildIndex]), Invoke(Proj, Heap[RightChildIndex]) ) ? LeftChildIndex : RightChildIndex
83       Ветка препроцессора — #else
84         Записывает в MinChildIndex значение Predicate( Proj(Heap[LeftChildIndex]), Proj(Heap[RightChildIndex]) ) ? LeftChildIndex : RightChildIndex
88   Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
89     Если (!Predicate( Invoke(Proj, Heap[MinChildIndex]), Invoke(Proj, Heap[Index]) ))
91       Если (!Predicate( Proj(Heap[MinChildIndex]), Proj(Heap[Index]) ))
91         Операция — 
94   Выходит из ближайшего цикла или switch — break;
97   Вызывает Swap(Heap[Index], Heap[MinChildIndex])
98   Записывает в Index значение MinChildIndex
```

<a id="sym-1205501"></a>

## AlgoImpl::HeapSiftUp

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 114 · function

```
IndexType AlgoImpl::HeapSiftUp(IteratorType Heap,IndexType RootIndex,IndexType NodeIndex,const ProjectionType & InProj,const PredicateType & Predicate)
```

AST с фрагментами · строки 114–138

```
116 Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
117   Объявляет — const ProjectionType& Proj = InProj;
118   Ветка препроцессора — #else
119     Объявляет — auto&& Proj = Projection(InProj);
121 Цикл с условием — while (NodeIndex > RootIndex)
123   Объявляет — IndexType ParentIndex = HeapGetParentIndex(NodeIndex);
124   Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
125     Если (!Predicate( Invoke(Proj, Heap[NodeIndex]), Invoke(Proj, Heap[ParentIndex]) ))
127       Если (!Predicate( Proj(Heap[NodeIndex]), Proj(Heap[ParentIndex]) ))
127         Операция — 
130   Выходит из ближайшего цикла или switch — break;
133   Вызывает Swap(Heap[NodeIndex], Heap[ParentIndex])
134   Записывает в NodeIndex значение ParentIndex
137 Возвращает NodeIndex
```

<a id="sym-1205502"></a>

## AlgoImpl::HeapifyInternal

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 150 · function

```
void AlgoImpl::HeapifyInternal(IteratorType First,IndexType Num,ProjectionType Proj,PredicateType Predicate)
```

AST · строки 150–172

```
152 Если (std::is_signed_v<IndexType>)
154   Вызывает checkf(Num >= 0, TEXT("Algo::HeapifyInternal called with negative count"))
157 Если (Num < 2)
159   Завершает вызов без значения
162 Объявляет — IndexType Index = HeapGetParentIndex(Num - 1);
163 Цикл — for (;;)
165   Вызывает HeapSiftDown(First, Index, Num, Proj, Predicate)
166   Если (Index == 0)
168     Завершает вызов без значения
170   Операция — --Index
```

<a id="sym-1205503"></a>

## AlgoImpl::HeapSortInternal

Source/Runtime/Core/Public/Algo/Impl/BinaryHeap.h, строка 184 · function

```
void AlgoImpl::HeapSortInternal(IteratorType First,IndexType Num,ProjectionType Proj,PredicateType Predicate)
```

AST · строки 184–205

```
186 Если (std::is_signed_v<IndexType>)
188   Вызывает checkf(Num >= 0, TEXT("Algo::HeapSortInternal called with negative count"))
191 Если (Num < 2)
193   Завершает вызов без значения
196 Объявляет — TReversePredicate< PredicateType > ReversePredicateWrapper(Predicate);
197 Вызывает HeapifyInternal(First, Num, Proj, ReversePredicateWrapper)
199 Цикл — for (IndexType Index = Num - 1; Index > 0; Index--)
201   Вызывает Swap(First[0], First[Index])
203   Вызывает HeapSiftDown(First, (IndexType)0, Index, Proj, ReversePredicateWrapper)
```

<a id="sym-1205504"></a>

## Algo::Private::Includes

Source/Runtime/Core/Public/Algo/Includes.h, строка 14 · function

```
bool Algo::Private::Includes(const DataTypeA * DataA,SizeTypeA NumA,const DataTypeB * DataB,SizeTypeB NumB,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 14–40

```
16 Объявляет — SizeTypeA IndexA = 0;
17 Объявляет — SizeTypeB IndexB = 0;
19 Цикл — for (; IndexB < NumB; ++IndexA)
21   Если (IndexA >= NumA)
23     Возвращает false
26   Объявляет — const auto& RefA = Invoke(Projection, DataA[IndexA]);
27   Объявляет — const auto& RefB = Invoke(Projection, DataB[IndexB]);
29   Если (Invoke(SortPredicate, RefB, RefA))
31     Возвращает false
34   Если (!Invoke(SortPredicate, RefA, RefB))
36     Операция — ++IndexB
39 Возвращает true
```

<a id="sym-1205505"></a>

## Algo::Includes

Source/Runtime/Core/Public/Algo/Includes.h, строка 55 · function

```
bool Algo::Includes(const RangeTypeA & RangeA,const RangeTypeB & RangeB)
```

AST · строки 55–58

```
57 Возвращает Private::Includes(GetData(RangeA), GetNum(RangeA), GetData(RangeB), GetNum(RangeB), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205506"></a>

## Algo::Includes

Source/Runtime/Core/Public/Algo/Includes.h, строка 71 · function

```
bool Algo::Includes(const RangeTypeA & RangeA,const RangeTypeB & RangeB,SortPredicateType SortPredicate)
```

AST · строки 71–74

```
73 Возвращает Private::Includes(GetData(RangeA), GetNum(RangeA), GetData(RangeB), GetNum(RangeB), FIdentityFunctor(), MoveTemp(SortPredicate))
```

<a id="sym-1205507"></a>

## Algo::IncludesBy

Source/Runtime/Core/Public/Algo/Includes.h, строка 87 · function

```
bool Algo::IncludesBy(const RangeTypeA & RangeA,const RangeTypeB & RangeB,ProjectionType Projection)
```

AST · строки 87–90

```
89 Возвращает Private::Includes(GetData(RangeA), GetNum(RangeA), GetData(RangeB), GetNum(RangeB), MoveTemp(Projection), TLess<>())
```

<a id="sym-1205508"></a>

## Algo::IncludesBy

Source/Runtime/Core/Public/Algo/Includes.h, строка 104 · function

```
bool Algo::IncludesBy(const RangeTypeA & RangeA,const RangeTypeB & RangeB,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 104–107

```
106 Возвращает Private::Includes(GetData(RangeA), GetNum(RangeA), GetData(RangeB), GetNum(RangeB), MoveTemp(Projection), MoveTemp(SortPredicate))
```

<a id="sym-1205509"></a>

## AlgoImpl::IndexOfBy

Source/Runtime/Core/Public/Algo/IndexOf.h, строка 12 · function

```
auto AlgoImpl::IndexOfBy(const RangeType & Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 12–27

```
14 Объявляет — auto Num = GetNum(Range);
15 Объявляет — auto Data = GetData(Range);
17 Операция — using SizeType = decltype(Num);
18 Цикл — for (SizeType Index = 0; Index < Num; ++Index)
20   Если (Invoke(Proj, Data[Index]) == Value)
22     Возвращает Index
26 Возвращает (SizeType)-1
```

<a id="sym-1205510"></a>

## AlgoImpl::IndexOfByPredicate

Source/Runtime/Core/Public/Algo/IndexOf.h, строка 30 · function

```
auto AlgoImpl::IndexOfByPredicate(const RangeType & Range,PredicateType Pred)
```

AST · строки 30–45

```
32 Объявляет — auto Num = GetNum(Range);
33 Объявляет — auto Data = GetData(Range);
35 Операция — using SizeType = decltype(Num);
36 Цикл — for (SizeType Index = 0; Index < Num; ++Index)
38   Если (Invoke(Pred, Data[Index]))
40     Возвращает Index
44 Возвращает (SizeType)-1
```

<a id="sym-1205511"></a>

## Algo::IndexOf

Source/Runtime/Core/Public/Algo/IndexOf.h, строка 59 · function

```
UE_REWRITE auto Algo::IndexOf(const RangeType & Range,const ValueType & Value)
```

AST · строки 59–63

```
61 Операция — static_assert(TIsContiguousContainer<RangeType>::Value, "Must only be used with contiguous containers");
62 Возвращает AlgoImpl::IndexOfBy(Range, Value, FIdentityFunctor())
```

<a id="sym-1205512"></a>

## Algo::IndexOfBy

Source/Runtime/Core/Public/Algo/IndexOf.h, строка 75 · function

```
UE_REWRITE auto Algo::IndexOfBy(const RangeType & Range,const ValueType & Value,ProjectionType Proj)
```

AST · строки 75–79

```
77 Операция — static_assert(TIsContiguousContainer<RangeType>::Value, "Must only be used with contiguous containers");
78 Возвращает AlgoImpl::IndexOfBy(Range, Value, MoveTemp(Proj))
```

<a id="sym-1205513"></a>

## Algo::IndexOfByPredicate

Source/Runtime/Core/Public/Algo/IndexOf.h, строка 90 · function

```
UE_REWRITE auto Algo::IndexOfByPredicate(const RangeType & Range,PredicateType Pred)
```

AST · строки 90–94

```
92 Операция — static_assert(TIsContiguousContainer<RangeType>::Value, "Must only be used with contiguous containers");
93 Возвращает AlgoImpl::IndexOfByPredicate(Range, MoveTemp(Pred))
```

<a id="sym-1205514"></a>

## AlgoImpl::IntroSortInternal

Source/Runtime/Core/Public/Algo/IntroSort.h, строка 32 · function

```
void AlgoImpl::IntroSortInternal(IteratorType First,IndexType Num,ProjectionType Proj,PredicateType Predicate)
```

AST с фрагментами · строки 32–144

```
34 Операция — struct FStack { IteratorType Min; IteratorType Max; uint32 MaxDepth; }
41 Если ( Num < 2 )
43   Завершает вызов без значения
46 Объявляет — FStack RecursionStack[32] = { {First, First + (Num - 1), (uint32)(FMath::Loge((float)Num) * 2.f)} };
47 Объявляет — FStack Current;
48 Объявляет — FStack Inner;
49 Цикл — for( FStack* StackTop=RecursionStack; StackTop>=RecursionStack; --StackTop ) //-V625
51   Записывает в Current значение *StackTop
53   Операция — Loop: IndexType Count = (IndexType)(Current.Max - Current.Min + 1);
56   Если ( Current.MaxDepth == 0 )
59     Вызывает HeapSortInternal( Current.Min, Count, Proj, Predicate )
60     Переходит к следующей итерации — continue;
63   Если ( Count <= 8 )
66     Цикл с условием — while( Current.Max > Current.Min )
68       Объявляет — IteratorType Max;
69       Объявляет — IteratorType Item;
70       Цикл — for( Max=Current.Min, Item=Current.Min+1; Item<=Current.Max; ++Item )
72         Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
73           Если ( Invoke( Predicate, Invoke( Proj, *Max ), Invoke( Proj, *Item ) ) )
75             Если ( Predicate( Proj( *Max ), Proj( *Item ) ) )
75               Операция — 
78         Записывает в Max значение Item
81       Вызывает Swap( *Max, *Current.Max-- )
84   Иначе
87     Вызывает Swap( Current.Min[Count/2], Current.Min[0] )
90     Записывает в Inner.Min значение Current.Min
91     Записывает в Inner.Max значение Current.Max+1
92     Цикл — for( ; ; )
94       Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
95         Цикл с условием — while( ++Inner.Min<=Current.Max && !Invoke( Predicate, Invoke( Proj, *Current.Min ), Invoke( Proj, *Inner.Min ) ) )
95           Операция — ;
96         Цикл с условием — while( --Inner.Max> Current.Min && !Invoke( Predicate, Invoke( Proj, *Inner.Max ), Invoke( Proj, *Current.Min ) ) )
96           Операция — ;
97         Ветка препроцессора — #else
98           Цикл с условием — while( ++Inner.Min<=Current.Max && !Predicate( Proj( *Current.Min ), Proj( *Inner.Min ) ) )
98             Операция — ;
99           Цикл с условием — while( --Inner.Max> Current.Min && !Predicate( Proj( *Inner.Max ), Proj( *Current.Min ) ) )
99             Операция — ;
101       Если ( Inner.Min>Inner.Max )
103         Выходит из ближайшего цикла или switch — break;
105       Вызывает Swap( *Inner.Min, *Inner.Max )
107     Вызывает Swap( *Current.Min, *Inner.Max )
109     Операция — --Current.MaxDepth
112     Если ( Inner.Max-1-Current.Min >= Current.Max-Inner.Min )
114       Если ( Current.Min+1 < Inner.Max )
116         Записывает в StackTop->Min значение Current.Min
117         Записывает в StackTop->Max значение Inner.Max - 1
118         Записывает в StackTop->MaxDepth значение Current.MaxDepth
119         Операция — StackTop++
121       Если ( Current.Max>Inner.Min )
123         Записывает в Current.Min значение Inner.Min
124         Переходит к метке — goto Loop;
127     Иначе
129       Если ( Current.Max>Inner.Min )
131         Записывает в StackTop->Min значение Inner .Min
132         Записывает в StackTop->Max значение Current.Max
133         Записывает в StackTop->MaxDepth значение Current.MaxDepth
134         Операция — StackTop++
136       Если ( Current.Min+1<Inner.Max )
138         Записывает в Current.Max значение Inner.Max - 1
139         Переходит к метке — goto Loop;
```

<a id="sym-1205515"></a>

## Algo::IntroSort

Source/Runtime/Core/Public/Algo/IntroSort.h, строка 155 · function

```
UE_REWRITE void Algo::IntroSort(RangeType && Range)
```

AST · строки 155–158

```
157 Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205516"></a>

## Algo::IntroSort

Source/Runtime/Core/Public/Algo/IntroSort.h, строка 167 · function

```
UE_REWRITE void Algo::IntroSort(RangeType && Range,PredicateType Predicate)
```

AST · строки 167–170

```
169 Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205517"></a>

## Algo::IntroSortBy

Source/Runtime/Core/Public/Algo/IntroSort.h, строка 179 · function

```
UE_REWRITE void Algo::IntroSortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 179–186

```
181 Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
182   Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), MoveTemp(Proj), TLess<>())
183   Ветка препроцессора — #else
184     Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), Projection(MoveTemp(Proj)), TLess<>())
```

<a id="sym-1205518"></a>

## Algo::IntroSortBy

Source/Runtime/Core/Public/Algo/IntroSort.h, строка 196 · function

```
UE_REWRITE void Algo::IntroSortBy(RangeType && Range,ProjectionType Proj,PredicateType Predicate)
```

AST · строки 196–203

```
198 Ветка препроцессора — #if UE_VIRTUAL_PROJECTION_WORKAROUND
199   Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), MoveTemp(Proj), MoveTemp(Predicate))
200   Ветка препроцессора — #else
201     Вызывает AlgoImpl::IntroSortInternal(std::begin(Range), std::end(Range) - std::begin(Range), Projection(MoveTemp(Proj)), Projection(MoveTemp(Predicate)))
```

<a id="sym-1205519"></a>

## AlgoImpl::IsHeapInternal

Source/Runtime/Core/Public/Algo/IsHeap.h, строка 25 · function

```
bool AlgoImpl::IsHeapInternal(const RangeValueType * Heap,IndexType Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 25–37

```
27 Цикл — for (IndexType Index = 1; Index < Num; Index++)
29   Объявляет — IndexType ParentIndex = HeapGetParentIndex(Index);
30   Если (Predicate( Invoke(Projection, Heap[Index]), Invoke(Projection, Heap[ParentIndex]) ))
32     Возвращает false
36 Возвращает true
```

<a id="sym-1205520"></a>

## Algo::IsHeap

Source/Runtime/Core/Public/Algo/IsHeap.h, строка 50 · function

```
UE_REWRITE bool Algo::IsHeap(const RangeType & Range)
```

AST · строки 50–53

```
52 Возвращает AlgoImpl::IsHeapInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205521"></a>

## Algo::IsHeap

Source/Runtime/Core/Public/Algo/IsHeap.h, строка 64 · function

```
UE_REWRITE bool Algo::IsHeap(const RangeType & Range,PredicateType Predicate)
```

AST · строки 64–67

```
66 Возвращает AlgoImpl::IsHeapInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205522"></a>

## Algo::IsHeapBy

Source/Runtime/Core/Public/Algo/IsHeap.h, строка 78 · function

```
UE_REWRITE bool Algo::IsHeapBy(const RangeType & Range,ProjectionType Projection)
```

AST · строки 78–81

```
80 Возвращает AlgoImpl::IsHeapInternal(GetData(Range), GetNum(Range), MoveTemp(Projection), TLess<>())
```

<a id="sym-1205523"></a>

## Algo::IsHeapBy

Source/Runtime/Core/Public/Algo/IsHeap.h, строка 93 · function

```
UE_REWRITE bool Algo::IsHeapBy(const RangeType & Range,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 93–96

```
95 Возвращает AlgoImpl::IsHeapInternal(GetData(Range), GetNum(Range), MoveTemp(Projection), MoveTemp(Predicate))
```

<a id="sym-1205524"></a>

## AlgoImpl::IsSortedBy

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 15 · function

```
bool AlgoImpl::IsSortedBy(const T * Range,IndexType RangeSize,ProjectionType Proj,PredType Pred)
```

AST · строки 15–44

```
17 Если (RangeSize == 0)
19   Возвращает true
23 Операция — --RangeSize
25 Объявляет — const T* Next = Range + 1;
26 Цикл — for (;;)
28   Если (RangeSize == 0)
30     Возвращает true
33   Объявляет — auto&& Ref1 = Invoke(Proj, *Next);
34   Объявляет — auto&& Ref2 = Invoke(Proj, *Range);
35   Если (Invoke(Pred, Ref1, Ref2))
37     Возвращает false
40   Операция — ++Range
41   Операция — ++Next
42   Операция — --RangeSize
```

<a id="sym-1205525"></a>

## AlgoImpl::TLess::operator ()

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 49 · function

```
bool AlgoImpl::TLess::operator ()(const T & Lhs,const T & Rhs) const
```

Результат определяет оператор < для левого операнда Lhs и правого операнда Rhs.

AST · строки 49–52

```
51 Возвращает Lhs < Rhs
```

<a id="sym-1205526"></a>

## Algo::IsSorted

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 66 · function

```
UE_REWRITE bool Algo::IsSorted(const RangeType & Range)
```

AST · строки 66–69

```
68 Возвращает AlgoImpl::IsSortedBy(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205527"></a>

## Algo::IsSorted

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 80 · function

```
UE_REWRITE bool Algo::IsSorted(const RangeType & Range,PredType Pred)
```

AST · строки 80–83

```
82 Возвращает AlgoImpl::IsSortedBy(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Pred))
```

<a id="sym-1205528"></a>

## Algo::IsSortedBy

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 93 · function

```
UE_REWRITE bool Algo::IsSortedBy(const RangeType & Range,ProjectionType Projection)
```

AST · строки 93–96

```
95 Возвращает AlgoImpl::IsSortedBy(GetData(Range), GetNum(Range), MoveTemp(Projection), TLess<>())
```

<a id="sym-1205529"></a>

## Algo::IsSortedBy

Source/Runtime/Core/Public/Algo/IsSorted.h, строка 107 · function

```
UE_REWRITE bool Algo::IsSortedBy(const RangeType & Range,ProjectionType Projection,PredType Pred)
```

AST · строки 107–110

```
109 Возвращает AlgoImpl::IsSortedBy(GetData(Range), GetNum(Range), MoveTemp(Projection), MoveTemp(Pred))
```

<a id="sym-1205530"></a>

## AlgoImpl::KahnTopologicalSort_CreateWorkingGraph

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 46 · prototype

```
void AlgoImpl::KahnTopologicalSort_CreateWorkingGraph(FKahnContext & Context,RangeType & UniqueRange,GetElementDependenciesType GetElementDependencies,TSet<FKahnHandle> & OutInitialIndependents)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205534)

Комментарий исходника

```
Helper functions
```

<a id="sym-1205531"></a>

## AlgoImpl::FindMostIndependentMutuallyReachableVertexSet

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 48 · prototype

```
const TSet<FKahnHandle> & AlgoImpl::FindMostIndependentMutuallyReachableVertexSet(FKahnContext & Context)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205535)

<a id="sym-1205532"></a>

## Algo::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 59 · prototype

```
Algo::ENUM_CLASS_FLAGS(ETopologicalSort)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1205533"></a>

## Algo::KahnTopologicalSort

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 63 · function

```
bool Algo::KahnTopologicalSort(RangeType && UniqueRange,GetElementDependenciesType GetElementDependencies,ETopologicalSort Flags)
```

AST · строки 63–157

```
66 Объявляет — using namespace AlgoImpl;
67 Операция — using ElementType = typename TElementType<RangeType>::Type;
69 Объявляет — FKahnContext Context;
70 Объявляет — TSet<FKahnHandle> IndependentVertices;
71 Вызывает KahnTopologicalSort_CreateWorkingGraph(Context, UniqueRange, Forward<GetElementDependenciesType>(GetElementDependencies), IndependentVertices)
75 Операция — TArray<TArray<FKahnHandle>>& Referencers(Context.Referencers)
76 Операция — TArray<TArray<FKahnHandle>>& Dependencies(Context.Dependencies)
77 Операция — TArray<int32>& DependencyCount(Context.DependencyCount)
78 Операция — TSet<FKahnHandle>& RemainingVertices(Context.RemainingVertices)
79 Объявляет — TSet<FKahnHandle> NewIndependentVertices;
80 Объявляет — TArray<FKahnHandle> SortedRange;
81 Объявляет — int32 NumElements = Dependencies.Num();
82 Вызывает SortedRange.Reserve(NumElements)
83 Вызывает RemainingVertices.Reserve(NumElements)
84 Цикл — for (FKahnHandle Vertex = 0; Vertex < NumElements; ++Vertex)
86   Вызывает RemainingVertices.Add(Vertex)
90 Цикл с условием — while (RemainingVertices.Num() > 0)
92   Если (IndependentVertices.Num() == 0)
95     Если (!EnumHasAnyFlags(Flags, ETopologicalSort::AllowCycles))
97       Возвращает false
102     Объявляет — const TSet<FKahnHandle>& MRVS = FindMostIndependentMutuallyReachableVertexSet(Context);
103     Вызывает check(!MRVS.IsEmpty())
104     Перебор — for (FKahnHandle Vertex : MRVS)
107       Вызывает IndependentVertices.Add(Vertex)
110       Записывает в DependencyCount[Vertex] значение INDEX_NONE
114   Вызывает NewIndependentVertices.Reset()
115   Перебор — for (FKahnHandle Vertex : IndependentVertices)
117     Перебор — for (FKahnHandle Referencer : Referencers[Vertex])
119       Объявляет — int32& ReferencerDependencyCount = DependencyCount[Referencer];
120       Если (ReferencerDependencyCount == INDEX_NONE)
123         Переходит к следующей итерации — continue;
125       Вызывает check(ReferencerDependencyCount > 0)
126       Если (--ReferencerDependencyCount == 0)
128         Вызывает NewIndependentVertices.Add(Referencer)
131     Ветка препроцессора — #if DO_CHECK
132       Объявляет — int32 RemainingNum = RemainingVertices.Num();
134     Вызывает RemainingVertices.Remove(Vertex)
135     Ветка препроцессора — #if DO_CHECK
136       Вызывает check(RemainingVertices.Num() == RemainingNum - 1)
138     Вызывает SortedRange.Add(Vertex)
140   Вызывает Swap(NewIndependentVertices, IndependentVertices)
144 Объявляет — TArray<ElementType> CopyOriginal;
145 Вызывает CopyOriginal.Reserve(NumElements)
146 Перебор — for (ElementType& Element : UniqueRange)
148   Вызывает CopyOriginal.Add(MoveTemp(Element))
150 Объявляет — int32 SourceIndex = 0;
151 Перебор — for (ElementType& TargetElement : UniqueRange)
153   Записывает в TargetElement значение MoveTemp(CopyOriginal[SortedRange[SourceIndex++]])
156 Возвращает true
```

<a id="sym-1205534"></a>

## AlgoImpl::KahnTopologicalSort_CreateWorkingGraph

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 167 · function

```
void AlgoImpl::KahnTopologicalSort_CreateWorkingGraph(FKahnContext & Context,RangeType & UniqueRange,GetElementDependenciesType GetElementDependencies,TSet<FKahnHandle> & OutInitialIndependents)
```

AST · строки 167–219

```
170 Операция — using ElementType = typename TElementType<RangeType>::Type;
172 Операция — TArray<TArray<FKahnHandle>>& Referencers(Context.Referencers)
173 Операция — TArray<TArray<FKahnHandle>>& Dependencies(Context.Dependencies)
174 Операция — TArray<int32>& DependencyCount(Context.DependencyCount)
176 Объявляет — int32 NumElements = GetNum(UniqueRange);
177 Объявляет — TMap<ElementType, FKahnHandle> HandleOfElement;
178 Вызывает HandleOfElement.Reserve(NumElements)
179 Объявляет — FKahnHandle Handle = 0;
180 Перебор — for (const ElementType& Element : UniqueRange)
182   Объявляет — FKahnHandle& ExistingHandle = HandleOfElement.FindOrAdd(Element, INDEX_NONE);
183   Вызывает check(ExistingHandle == INDEX_NONE)
184   Записывает в ExistingHandle значение Handle++
187 Вызывает Referencers.SetNum(NumElements)
188 Вызывает Dependencies.SetNum(NumElements)
189 Вызывает DependencyCount.SetNum(NumElements)
190 Записывает в Handle значение 0
191 Перебор — for (const ElementType& Element : UniqueRange)
193   Объявляет — const auto& DependenciesInput = ::Invoke(GetElementDependencies, Element);
194   Объявляет — TArray<FKahnHandle>& UniqueElementDependencies = Dependencies[Handle];
196   Перебор — for (const ElementType& Dependency : DependenciesInput)
198     Объявляет — FKahnHandle* DependencyHandle = HandleOfElement.Find(Dependency);
199     Если (DependencyHandle)
201       Вызывает UniqueElementDependencies.Add(*DependencyHandle)
204   Вызывает Algo::Sort(UniqueElementDependencies)
205   Вызывает UniqueElementDependencies.SetNum(Algo::Unique(UniqueElementDependencies), EAllowShrinking::No)
206   Объявляет — int32 NumUniqueDependencies = UniqueElementDependencies.Num();
207   Записывает в DependencyCount[Handle] значение NumUniqueDependencies
208   Если (NumUniqueDependencies == 0)
210     Вызывает OutInitialIndependents.Add(Handle)
212   Перебор — for (FKahnHandle DependencyHandle : UniqueElementDependencies)
214     Объявляет — TArray<FKahnHandle>& ElementReferencers = Referencers[DependencyHandle];
215     Вызывает ElementReferencers.Add(Handle)
217   Операция — ++Handle
```

<a id="sym-1205535"></a>

## AlgoImpl::FindMostIndependentMutuallyReachableVertexSet

Source/Runtime/Core/Public/Algo/KahnTopologicalSort.h, строка 225 · function

```
const TSet<FKahnHandle> & AlgoImpl::FindMostIndependentMutuallyReachableVertexSet(FKahnContext & Context)
```

Границы Ctags · строки 225–381

```
227 Если (!Context.MRVSContext.IsSet())
229   Объявляет — int32 NumVertices = Context.RemainingVertices.Num();
230   Объявляет — FMutuallyReachableVertexSetContext& InitContext = Context.MRVSContext.Emplace();
231   Вызывает InitContext.VisitedReferences.Reserve(NumVertices)
232   Вызывает InitContext.VisitedDependencies.Reserve(NumVertices)
233   Вызывает InitContext.Culprits.Reserve(NumVertices)
234   Вызывает InitContext.Stack.Reserve(NumVertices)
235   Вызывает InitContext.Cycle.Reserve(NumVertices)
237 Объявляет — const TArray<TArray<FKahnHandle>>& Dependencies = Context.Dependencies;
238 Объявляет — const TArray<TArray<FKahnHandle>>& Referencers = Context.Referencers;
239 Объявляет — FMutuallyReachableVertexSetContext& MRVSContext = *Context.MRVSContext;
240 Объявляет — TSet<FKahnHandle>& VisitedReferences = MRVSContext.VisitedReferences;
241 Объявляет — TSet<FKahnHandle>& VisitedDependencies = MRVSContext.VisitedDependencies;
242 Объявляет — TSet<FKahnHandle>& MaximalMRVS = MRVSContext.MaximalMRVS;
243 Объявляет — TSet<FKahnHandle>& Culprits = MRVSContext.Culprits;
244 Объявляет — TArray<FKahnHandle>& Stack = MRVSContext.Stack;
245 Объявляет — TArray<FKahnHandle>& Cycle = MRVSContext.Cycle;
249 Вызывает Culprits.Reset()
250 Вызывает Culprits.Append(Context.RemainingVertices)
253 Вызывает check(!Culprits.IsEmpty())
254 Объявляет — FKahnHandle StartingVertex = *Culprits.CreateIterator();
256 Объявляет — int32 StartingVertexLoopCount = 0;
257 Цикл с условием — while (StartingVertex != INDEX_NONE)
260   Вызывает VisitedReferences.Reset()
261   Вызывает Stack.Reset()
262   Вызывает VisitedReferences.Add(StartingVertex)
263   Вызывает Stack.Add(StartingVertex)
264   Объявляет — FKahnHandle CycleWitnessVertex = StartingVertex;
265   Объявляет — bool bCycleWitnessWasAlreadyInStack = false;
266   Цикл с условием — while (!bCycleWitnessWasAlreadyInStack)
268     Объявляет — FKahnHandle NextVertex = INDEX_NONE;
269     Перебор — for (FKahnHandle Dependency : Dependencies[CycleWitnessVertex])
271       Если (Culprits.Contains(Dependency))
273         Записывает в NextVertex значение Dependency
274         Выходит из ближайшего цикла или switch — break;
278     Вызывает check(NextVertex != INDEX_NONE)
279     Записывает в CycleWitnessVertex значение NextVertex
280     Вызывает VisitedReferences.Add(CycleWitnessVertex, &bCycleWitnessWasAlreadyInStack)
281     Вызывает Stack.Add(CycleWitnessVertex)
287   Вызывает check(Stack.Num() >= 2)
288   Вызывает Stack.Pop(EAllowShrinking::No)
290   Объявляет — int32 StartIndex = Stack.Num() - 1;
291   Цикл с условием — while (StartIndex >= 0 && Stack[StartIndex] != CycleWitnessVertex)
293     Операция — --StartIndex
295   Вызывает check(StartIndex >= 0)
296   Вызывает Cycle.Reset()
297   Вызывает Cycle.Append(TArrayView<FKahnHandle>(Stack).Mid(StartIndex))
304   Цикл с условием — while (!Stack.IsEmpty())
306     Объявляет — FKahnHandle Vertex = Stack.Pop(EAllowShrinking::No);
307     Перебор — for (FKahnHandle Referencer : Referencers[Vertex])
309       Если (Culprits.Contains(Referencer))
311         Объявляет — bool bAlreadyVisited;
312         Вызывает VisitedReferences.Add(Referencer, &bAlreadyVisited)
313         Если (!bAlreadyVisited)
315           Вызывает Stack.Add(Referencer)
322   Вызывает VisitedDependencies.Reset()
323   Вызывает Stack.Reset()
324   Перебор — for (FKahnHandle Vertex : Cycle)
326     Вызывает VisitedDependencies.Add(Vertex)
327     Вызывает Stack.Add(Vertex)
329   Цикл с условием — while (!Stack.IsEmpty())
331     Объявляет — FKahnHandle Vertex = Stack.Pop(EAllowShrinking::No);
332     Перебор — for (FKahnHandle Dependency : Dependencies[Vertex])
334       Если (Culprits.Contains(Dependency))
336         Объявляет — bool bAlreadyVisited;
337         Вызывает VisitedDependencies.Add(Dependency, &bAlreadyVisited)
338         Если (!bAlreadyVisited)
340           Вызывает Stack.Add(Dependency)
346   Записывает в MaximalMRVS значение VisitedDependencies.Intersect(VisitedReferences)
353   Перебор — for (FKahnHandle Vertex : VisitedReferences)
355     Вызывает Culprits.Remove(Vertex)
358   Записывает в StartingVertex значение INDEX_NONE
359   Перебор — for (FKahnHandle Vertex : MaximalMRVS)
361     Перебор — for (FKahnHandle Dependency : Dependencies[Vertex])
363       Если (Culprits.Contains(Dependency))
365         Записывает в StartingVertex значение Dependency
366         Выходит из ближайшего цикла или switch — break;
369     Если (StartingVertex != INDEX_NONE)
371       Выходит из ближайшего цикла или switch — break;
377   Вызывает checkf(StartingVertexLoopCount++ < Context.RemainingVertices.Num(), TEXT("Infinite loop in FindMostIndependentMutuallyReachableVertexSet"))
380 Возвращает MaximalMRVS
```

<a id="sym-1205536"></a>

## AlgoImpl::LegacySortInternal

Source/Runtime/Core/Public/Algo/LegacySort.h, строка 23 · function

```
void AlgoImpl::LegacySortInternal(T * First,int32 Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 23–108

```
25 Операция — struct FStack { T* Min; T* Max; }
31 Если ( Num < 2 )
33   Завершает вызов без значения
35 Объявляет — FStack RecursionStack[32]={{First,First+Num-1}}, Current, Inner;
36 Цикл — for( FStack* StackTop=RecursionStack; StackTop>=RecursionStack; --StackTop )
38   Записывает в Current значение *StackTop
39   Операция — Loop: PTRINT Count = Current.Max - Current.Min + 1;
41   Если ( Count <= 8 )
44     Цикл с условием — while( Current.Max > Current.Min )
46       Объявляет — T *Max, *Item;
47       Цикл — for( Max=Current.Min, Item=Current.Min+1; Item<=Current.Max; Item++ )
49         Если ( Predicate( Invoke( Projection, *Max ), Invoke( Projection, *Item ) ) )
51           Записывает в Max значение Item
54       Вызывает Swap( *Max, *Current.Max-- )
57   Иначе
60     Вызывает Swap( Current.Min[Count/2], Current.Min[0] )
63     Записывает в Inner.Min значение Current.Min
64     Записывает в Inner.Max значение Current.Max+1
65     Цикл — for( ; ; )
67       Цикл с условием — while( ++Inner.Min<=Current.Max && !Predicate( Invoke( Projection, *Current.Min ), Invoke( Projection, *Inner.Min ) ) )
67         Операция — ;
68       Цикл с условием — while( --Inner.Max> Current.Min && !Predicate( Invoke( Projection, *Inner.Max ), Invoke( Projection, *Current.Min ) ) )
68         Операция — ;
69       Если ( Inner.Min>Inner.Max )
71         Выходит из ближайшего цикла или switch — break;
73       Вызывает Swap( *Inner.Min, *Inner.Max )
75     Вызывает Swap( *Current.Min, *Inner.Max )
78     Если ( Inner.Max-1-Current.Min >= Current.Max-Inner.Min )
80       Если ( Current.Min+1 < Inner.Max )
82         Записывает в StackTop->Min значение Current.Min
83         Записывает в StackTop->Max значение Inner.Max - 1
84         Операция — StackTop++
86       Если ( Current.Max>Inner.Min )
88         Записывает в Current.Min значение Inner.Min
89         Переходит к метке — goto Loop;
92     Иначе
94       Если ( Current.Max>Inner.Min )
96         Записывает в StackTop->Min значение Inner .Min
97         Записывает в StackTop->Max значение Current.Max
98         Операция — StackTop++
100       Если ( Current.Min+1<Inner.Max )
102         Записывает в Current.Max значение Inner.Max - 1
103         Переходит к метке — goto Loop;
```

<a id="sym-1205537"></a>

## Algo::LegacySort

Source/Runtime/Core/Public/Algo/LegacySort.h, строка 120 · function

```
UE_REWRITE void Algo::LegacySort(RangeType && Range)
```

AST · строки 120–123

```
122 Вызывает AlgoImpl::LegacySortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205538"></a>

## Algo::LegacySort

Source/Runtime/Core/Public/Algo/LegacySort.h, строка 133 · function

```
UE_REWRITE void Algo::LegacySort(RangeType && Range,PredicateType Pred)
```

AST · строки 133–136

```
135 Вызывает AlgoImpl::LegacySortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Pred))
```

<a id="sym-1205539"></a>

## Algo::LegacySortBy

Source/Runtime/Core/Public/Algo/LegacySort.h, строка 146 · function

```
UE_REWRITE void Algo::LegacySortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 146–149

```
148 Вызывает AlgoImpl::LegacySortInternal(GetData(Range), GetNum(Range), MoveTemp(Proj), TLess<>())
```

<a id="sym-1205540"></a>

## Algo::LegacySortBy

Source/Runtime/Core/Public/Algo/LegacySort.h, строка 160 · function

```
UE_REWRITE void Algo::LegacySortBy(RangeType && Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 160–163

```
162 Вызывает AlgoImpl::LegacySortInternal(GetData(Range), GetNum(Range), MoveTemp(Proj), MoveTemp(Pred))
```

<a id="sym-1205541"></a>

## Algo::LevenshteinDistance

Source/Runtime/Core/Public/Algo/LevenshteinDistance.h, строка 23 · function

```
int32 Algo::LevenshteinDistance(const RangeAType & RangeA,const RangeBType & RangeB)
```

AST · строки 23–64

```
25 Объявляет — const int32 LenA = GetNum(RangeA);
26 Объявляет — const int32 LenB = GetNum(RangeB);
28 Если (LenA == 0)
30   Возвращает LenB
32 Иначе
32   Если (LenB == 0)
34     Возвращает LenA
37 Объявляет — auto DataA = GetData(RangeA);
38 Объявляет — auto DataB = GetData(RangeB);
40 Объявляет — TArray<int32> OperationCount;
42 Вызывает OperationCount.AddUninitialized(LenB + 1)
43 Цикл — for (int32 IndexB = 0; IndexB <= LenB; ++IndexB)
45   Записывает в OperationCount[IndexB] значение IndexB
48 Цикл — for (int32 IndexA = 0; IndexA < LenA; ++IndexA)
50   Объявляет — int32 LastCount = IndexA + 1;
51   Цикл — for (int32 IndexB = 0; IndexB < LenB; ++IndexB)
53     Объявляет — int32 NewCount = OperationCount[IndexB];
54     Если (DataA[IndexA] != DataB[IndexB])
56       Записывает в NewCount значение FMath::Min3(NewCount, LastCount, OperationCount[IndexB+1]) + 1
58     Записывает в OperationCount[IndexB] значение LastCount
59     Записывает в LastCount значение NewCount
61   Записывает в OperationCount[LenB] значение LastCount
63 Возвращает OperationCount[LenB]
```

<a id="sym-1205542"></a>

## AlgoImpl::MaxElementBy

Source/Runtime/Core/Public/Algo/MaxElement.h, строка 14 · function

```
TRangePointerType<RangeType>::Type AlgoImpl::MaxElementBy(RangeType & Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 14–27

```
16 Объявляет — typename TRangePointerType<RangeType>::Type Result = nullptr;
18 Перебор — for (auto& Elem : Range)
20   Если (!Result || Invoke(Pred, Invoke(Proj, *Result), Invoke(Proj, Elem)))
22     Записывает в Result значение &Elem
26 Возвращает Result
```

<a id="sym-1205543"></a>

## Algo::MaxElement

Source/Runtime/Core/Public/Algo/MaxElement.h, строка 40 · function

```
decltype(AlgoImpl::MaxElementBy (Range,FIdentityFunctor (),TLess<> ())) Algo::MaxElement(RangeType && Range)
```

AST · строки 40–44

```
43 Возвращает AlgoImpl::MaxElementBy(Range, FIdentityFunctor(), TLess<>())
```

<a id="sym-1205544"></a>

## Algo::MaxElement

Source/Runtime/Core/Public/Algo/MaxElement.h, строка 55 · function

```
decltype(AlgoImpl::MaxElementBy (Range,FIdentityFunctor (),MoveTemp (Comp))) Algo::MaxElement(RangeType && Range,ComparatorType Comp)
```

AST · строки 55–59

```
58 Возвращает AlgoImpl::MaxElementBy(Range, FIdentityFunctor(), MoveTemp(Comp))
```

<a id="sym-1205545"></a>

## Algo::MaxElementBy

Source/Runtime/Core/Public/Algo/MaxElement.h, строка 70 · function

```
decltype(AlgoImpl::MaxElementBy (Range,MoveTemp (Proj),TLess<> ())) Algo::MaxElementBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 70–74

```
73 Возвращает AlgoImpl::MaxElementBy(Range, MoveTemp(Proj), TLess<>())
```

<a id="sym-1205546"></a>

## Algo::MaxElementBy

Source/Runtime/Core/Public/Algo/MaxElement.h, строка 86 · function

```
decltype(AlgoImpl::MaxElementBy (Range,MoveTemp (Proj),MoveTemp (Comp))) Algo::MaxElementBy(RangeType && Range,ProjectionType Proj,ComparatorType Comp)
```

AST · строки 86–90

```
89 Возвращает AlgoImpl::MaxElementBy(Range, MoveTemp(Proj), MoveTemp(Comp))
```

<a id="sym-1205547"></a>

## AlgoImpl::MinElementBy

Source/Runtime/Core/Public/Algo/MinElement.h, строка 14 · function

```
TRangePointerType<RangeType>::Type AlgoImpl::MinElementBy(RangeType & Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 14–27

```
16 Объявляет — typename TRangePointerType<RangeType>::Type Result = nullptr;
18 Перебор — for (auto& Elem : Range)
20   Если (!Result || Invoke(Pred, Invoke(Proj, Elem), Invoke(Proj, *Result)))
22     Записывает в Result значение &Elem
26 Возвращает Result
```

<a id="sym-1205548"></a>

## Algo::MinElement

Source/Runtime/Core/Public/Algo/MinElement.h, строка 40 · function

```
decltype(AlgoImpl::MinElementBy (Range,FIdentityFunctor (),TLess<> ())) Algo::MinElement(RangeType && Range)
```

AST · строки 40–44

```
43 Возвращает AlgoImpl::MinElementBy(Range, FIdentityFunctor(), TLess<>())
```

<a id="sym-1205549"></a>

## Algo::MinElement

Source/Runtime/Core/Public/Algo/MinElement.h, строка 55 · function

```
decltype(AlgoImpl::MinElementBy (Range,FIdentityFunctor (),MoveTemp (Comp))) Algo::MinElement(RangeType && Range,ComparatorType Comp)
```

AST · строки 55–59

```
58 Возвращает AlgoImpl::MinElementBy(Range, FIdentityFunctor(), MoveTemp(Comp))
```

<a id="sym-1205550"></a>

## Algo::MinElementBy

Source/Runtime/Core/Public/Algo/MinElement.h, строка 70 · function

```
decltype(AlgoImpl::MinElementBy (Range,MoveTemp (Proj),TLess<> ())) Algo::MinElementBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 70–74

```
73 Возвращает AlgoImpl::MinElementBy(Range, MoveTemp(Proj), TLess<>())
```

<a id="sym-1205551"></a>

## Algo::MinElementBy

Source/Runtime/Core/Public/Algo/MinElement.h, строка 86 · function

```
decltype(AlgoImpl::MinElementBy (Range,MoveTemp (Proj),MoveTemp (Comp))) Algo::MinElementBy(RangeType && Range,ProjectionType Proj,ComparatorType Comp)
```

AST · строки 86–90

```
89 Возвращает AlgoImpl::MinElementBy(Range, MoveTemp(Proj), MoveTemp(Comp))
```

<a id="sym-1205552"></a>

## Algo::Private::Mismatch

Source/Runtime/Core/Public/Algo/Mismatch.h, строка 16 · function

```
auto Algo::Private::Mismatch(const InputAType & InputA,const InputBType & InputB,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 16–44

```
18 Операция — using IndexType = std::common_type_t<decltype(GetNum(InputA)), decltype(GetNum(InputB))>;
20 Объявляет — IndexType Index = 0;
22 Объявляет — const IndexType SizeA = (IndexType)GetNum(InputA);
23 Объявляет — const IndexType SizeB = (IndexType)GetNum(InputB);
25 Объявляет — auto* A = GetData(InputA);
26 Объявляет — auto* B = GetData(InputB);
28 Цикл — for (;;)
30   Если (Index == SizeA || Index == SizeB)
32     Выходит из ближайшего цикла или switch — break;
35   Если (!Invoke(Predicate, Invoke(Projection, *A++), Invoke(Projection, *B++)))
37     Выходит из ближайшего цикла или switch — break;
40   Операция — ++Index
43 Возвращает Index
```

<a id="sym-1205553"></a>

## Algo::Mismatch

Source/Runtime/Core/Public/Algo/Mismatch.h, строка 58 · function

```
std::common_type_t<decltype(GetNum (InputA)) ,decltype(GetNum (InputB)) > Algo::Mismatch(const InputAType & InputA,const InputBType & InputB)
```

AST · строки 58–61

```
60 Возвращает Private::Mismatch(InputA, InputB, FIdentityFunctor(), TEqualTo<>())
```

<a id="sym-1205554"></a>

## Algo::Mismatch

Source/Runtime/Core/Public/Algo/Mismatch.h, строка 73 · function

```
std::common_type_t<decltype(GetNum (InputA)) ,decltype(GetNum (InputB)) > Algo::Mismatch(const InputAType & InputA,const InputBType & InputB,PredicateType Predicate)
```

AST · строки 73–76

```
75 Возвращает Private::Mismatch(InputA, InputB, FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205555"></a>

## Algo::MismatchBy

Source/Runtime/Core/Public/Algo/Mismatch.h, строка 88 · function

```
std::common_type_t<decltype(GetNum (InputA)) ,decltype(GetNum (InputB)) > Algo::MismatchBy(const InputAType & InputA,const InputBType & InputB,ProjectionType Projection)
```

AST · строки 88–91

```
90 Возвращает Private::Mismatch(InputA, InputB, MoveTemp(Projection), TEqualTo<>())
```

<a id="sym-1205556"></a>

## Algo::MismatchBy

Source/Runtime/Core/Public/Algo/Mismatch.h, строка 104 · function

```
std::common_type_t<decltype(GetNum (InputA)) ,decltype(GetNum (InputB)) > Algo::MismatchBy(const InputAType & InputA,const InputBType & InputB,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 104–107

```
106 Возвращает Private::Mismatch(InputA, InputB, MoveTemp(Projection), MoveTemp(Predicate))
```

<a id="sym-1205557"></a>

## Algo::NoneOf

Source/Runtime/Core/Public/Algo/NoneOf.h, строка 20 · function

```
bool Algo::NoneOf(const RangeType & Range)
```

AST · строки 20–31

```
22 Перебор — for (const auto& Element : Range)
24   Если (Element)
26     Возвращает false
30 Возвращает true
```

<a id="sym-1205558"></a>

## Algo::NoneOf

Source/Runtime/Core/Public/Algo/NoneOf.h, строка 42 · function

```
bool Algo::NoneOf(const RangeType & Range,ProjectionType Projection)
```

AST · строки 42–53

```
44 Перебор — for (const auto& Element : Range)
46   Если (Invoke(Projection, Element))
48     Возвращает false
52 Возвращает true
```

<a id="sym-1205559"></a>

## Algo::NoneOf

Source/Runtime/Core/Public/Algo/NoneOf.h, строка 65 · function

```
bool Algo::NoneOf(const RangeType & Range,ProjectionType Projection,ENoRef NoRef)
```

AST · строки 65–76

```
67 Перебор — for (const auto Element : Range)
69   Если (Invoke(Projection, Element))
71     Возвращает false
75 Возвращает true
```

<a id="sym-1205560"></a>

## Algo::Partition

Source/Runtime/Core/Public/Algo/Partition.h, строка 18 · function

```
IndexType Algo::Partition(T * Elements,const IndexType Num,UnaryPredicate Predicate)
```

AST · строки 18–48

```
20 Объявляет — T* First = Elements;
21 Объявляет — T* Last = Elements + Num;
23 Цикл с условием — while (First != Last)
25   Цикл с условием — while (Predicate(*First))
27     Операция — ++First
28     Если (First == Last)
30       Возвращает (IndexType)(First - Elements)
34   Тело цикла — do
36     Операция — --Last
37     Если (First == Last)
39       Возвращает (IndexType)(First - Elements)
34   Условие продолжения — (!Predicate(*Last))
43   Вызывает Exchange(*First, *Last)
44   Операция — ++First
47 Возвращает (IndexType)(First - Elements)
```

<a id="sym-1205561"></a>

## Algo::Partition

Source/Runtime/Core/Public/Algo/Partition.h, строка 58 · function

```
decltype(GetNum (Range)) Algo::Partition(RangeType && Range,UnaryPredicateType Predicate)
```

AST · строки 58–61

```
60 Возвращает Partition(GetData(Range), GetNum(Range), MoveTemp(Predicate))
```

<a id="sym-1205562"></a>

## AlgoImpl::RandomShuffle

Source/Runtime/Core/Public/Algo/RandomShuffle.h, строка 12 · function

```
void AlgoImpl::RandomShuffle(RangeType && Range,RandomFunc Random)
```

AST · строки 12–28

```
14 Объявляет — auto Data = GetData(Range);
16 Операция — using SizeType = decltype(GetNum(Range));
17 Объявляет — const SizeType Num = GetNum(Range);
19 Цикл — for (SizeType Index = 0; Index < Num - 1; ++Index)
22   Объявляет — const SizeType RandomIndex = Index + (SizeType)::Invoke(Random, Num - Index);
23   Если (RandomIndex != Index)
25     Вызывает Swap(Data[Index], Data[RandomIndex])
```

<a id="sym-1205563"></a>

## Algo::RandomShuffle

Source/Runtime/Core/Public/Algo/RandomShuffle.h, строка 39 · function

```
void Algo::RandomShuffle(RangeType && Range)
```

AST · строки 39–43

```
41 Операция — using SizeType = decltype(GetNum(Range));
42 Вызывает AlgoImpl::RandomShuffle(Range, [] (const SizeType MaxIndex) { return FMath::RandHelper64(MaxIndex); })
```

<a id="sym-1205564"></a>

## Algo::RandomShuffle::__anonb50e70740102

Source/Runtime/Core/Public/Algo/RandomShuffle.h, строка 42 · function

```
Algo::RandomShuffle::__anonb50e70740102(const SizeType MaxIndex)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает FMath::RandHelper64(MaxIndex)
```

<a id="sym-1205565"></a>

## Algo::RandomShuffle

Source/Runtime/Core/Public/Algo/RandomShuffle.h, строка 52 · function

```
void Algo::RandomShuffle(RangeType && Range,FRandomStream & RandomStream)
```

AST · строки 52–56

```
54 Операция — using SizeType = decltype(GetNum(Range));
55 Вызывает AlgoImpl::RandomShuffle(Range, [&RandomStream] (const SizeType MaxIndex) { return RandomStream.RandHelper64(MaxIndex); })
```

<a id="sym-1205566"></a>

## Algo::RandomShuffle::__anonb50e70740202

Source/Runtime/Core/Public/Algo/RandomShuffle.h, строка 55 · function

```
Algo::RandomShuffle::__anonb50e70740202(const SizeType MaxIndex)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&RandomStream]
55 Возвращает RandomStream.RandHelper64(MaxIndex)
```

<a id="sym-1205567"></a>

## Algo::RemoveIf

Source/Runtime/Core/Public/Algo/RemoveIf.h, строка 21 · function

```
int32 Algo::RemoveIf(RangeType & Range,Predicate Pred)
```

AST · строки 21–66

```
23 Объявляет — auto* First = GetData(Range);
24 Объявляет — auto* Last = First + GetNum(Range);
26 Объявляет — auto* IterStart = First;
27 Объявляет — auto* IterEnd = Last;
28 Цикл — for (;;)
31   Цикл — for (;;)
33     Если (IterStart == IterEnd)
35       Возвращает UE_PTRDIFF_TO_INT32(IterStart - First)
38     Если (Invoke(Pred, *IterStart))
40       Выходит из ближайшего цикла или switch — break;
43     Операция — ++IterStart
47   Цикл — for (;;)
49     Операция — --IterEnd
51     Если (IterStart == IterEnd)
53       Возвращает UE_PTRDIFF_TO_INT32(IterStart - First)
56     Если (!Invoke(Pred, *IterEnd))
58       Выходит из ближайшего цикла или switch — break;
62   Записывает в *IterStart значение MoveTemp(*IterEnd)
64   Операция — ++IterStart
```

<a id="sym-1205568"></a>

## Algo::StableRemoveIf

Source/Runtime/Core/Public/Algo/RemoveIf.h, строка 79 · function

```
int32 Algo::StableRemoveIf(RangeType && Range,Predicate Pred)
```

AST · строки 79–119

```
81 Объявляет — auto* First = GetData(Range);
82 Объявляет — auto* Last = First + GetNum(Range);
84 Объявляет — auto* IterStart = First;
87 Цикл — for (;;)
89   Если (IterStart == Last)
91     Возвращает UE_PTRDIFF_TO_INT32(IterStart - First)
94   Если (Invoke(Pred, *IterStart))
96     Выходит из ближайшего цикла или switch — break;
99   Операция — ++IterStart
102 Объявляет — auto* IterKeep = IterStart;
103 Операция — ++IterKeep
105 Цикл — for (;;)
107   Если (IterKeep == Last)
109     Возвращает UE_PTRDIFF_TO_INT32(IterStart - First)
112   Если (!Invoke(Pred, *IterKeep))
114     Записывает в *IterStart++ значение MoveTemp(*IterKeep)
117   Операция — ++IterKeep
```

<a id="sym-1205569"></a>

## Algo::Replace

Source/Runtime/Core/Public/Algo/Replace.h, строка 18 · function

```
void Algo::Replace(RangeType && Range,const ValueType & InOld,const ValueType & InNew)
```

AST · строки 18–27

```
20 Перебор — for (auto& Elem : Forward<RangeType>(Range))
22   Если (Elem == InOld)
24     Записывает в Elem значение InNew
```

<a id="sym-1205570"></a>

## Algo::ReplaceIf

Source/Runtime/Core/Public/Algo/Replace.h, строка 37 · function

```
void Algo::ReplaceIf(RangeType && Range,PredicateType InPred,const ValueType & InNew)
```

AST · строки 37–46

```
39 Перебор — for (auto& Elem : Forward<RangeType>(Range))
41   Если (Invoke(InPred, Elem))
43     Записывает в Elem значение InNew
```

<a id="sym-1205571"></a>

## AlgoImpl::Reverse

Source/Runtime/Core/Public/Algo/Reverse.h, строка 11 · function

```
void AlgoImpl::Reverse(T * Array,int32 ArraySize)
```

AST · строки 11–17

```
13 Цикл — for (int32 i = 0, i2 = ArraySize - 1; i < ArraySize / 2 /*rounding down*/; ++i, --i2)
15   Вызывает Swap(Array[i], Array[i2])
```

<a id="sym-1205572"></a>

## Algo::Reverse

Source/Runtime/Core/Public/Algo/Reverse.h, строка 28 · function

```
UE_REWRITE void Algo::Reverse(T (& Array)[ArraySize])
```

AST · строки 28–31

```
30 Возвращает AlgoImpl::Reverse((T*)Array, ArraySize)
```

<a id="sym-1205573"></a>

## Algo::Reverse

Source/Runtime/Core/Public/Algo/Reverse.h, строка 40 · function

```
UE_REWRITE void Algo::Reverse(T * Array,int32 ArraySize)
```

Возвращает результат AlgoImpl::Reverse с аргументами Array, ArraySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает AlgoImpl::Reverse(Array, ArraySize)
```

<a id="sym-1205574"></a>

## Algo::Reverse

Source/Runtime/Core/Public/Algo/Reverse.h, строка 51 · function

```
UE_REWRITE void Algo::Reverse(ContainerType && Container)
```

AST · строки 51–54

```
53 Возвращает AlgoImpl::Reverse(Container.GetData(), Container.Num())
```

<a id="sym-1205575"></a>

## AlgoImpl::RotateInternal

Source/Runtime/Core/Public/Algo/Rotate.h, строка 11 · function

```
int32 AlgoImpl::RotateInternal(T * First,int32 Num,int32 Count)
```

AST · строки 11–45

```
13 Если (Count == 0)
15   Возвращает Num
18 Если (Count >= Num)
20   Возвращает 0
23 Объявляет — T* Iter = First;
24 Объявляет — T* Mid = First + Count;
25 Объявляет — T* End = First + Num;
27 Объявляет — T* OldMid = Mid;
28 Цикл — for (;;)
30   Вызывает Swap(*Iter++, *Mid++)
31   Если (Mid == End)
33     Если (Iter == OldMid)
35       Возвращает Num - Count
38     Записывает в Mid значение OldMid
40   Иначе
40     Если (Iter == OldMid)
42       Записывает в OldMid значение Mid
```

<a id="sym-1205576"></a>

## Algo::Rotate

Source/Runtime/Core/Public/Algo/Rotate.h, строка 59 · function

```
UE_REWRITE int32 Algo::Rotate(RangeType && Range,int32 Count)
```

AST · строки 59–62

```
61 Возвращает AlgoImpl::RotateInternal(GetData(Range), GetNum(Range), Count)
```

<a id="sym-1205577"></a>

## AlgoImpl::SelectRandomWeightedBy

Source/Runtime/Core/Public/Algo/SelectRandomWeighted.h, строка 15 · function

```
TRangePointerType<typename TRemoveReference<RangeType>::Type>::Type AlgoImpl::SelectRandomWeightedBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 15–47

```
17 Операция — using WeightType = std::decay_t<TInvokeResult_T<ProjectionType, TElementType_T<RangeType>>>;
19 Объявляет — const auto SumOfAllDesires = Algo::Accumulate(Range, (WeightType)0, [&Proj](auto Acc, auto&& Elem) { const auto Weight = Invoke(Proj, Elem); // Negative values are invalid and should be ignored return Acc + (Weight < (WeightType)0 ? (WeightType)0 : Weight); });
26 Объявляет — auto RandomWeightedAvg = (WeightType)(FMath::FRand() * SumOfAllDesires);
28 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
30   Объявляет — const auto Weight = Invoke(Proj, Elem);
33   Если (Weight <= (WeightType)0)
35     Переходит к следующей итерации — continue;
38   Если (RandomWeightedAvg < Weight)
40     Возвращает &Elem
43   Обновляет RandomWeightedAvg операцией -= с Weight
46 Возвращает nullptr
```

<a id="sym-1205578"></a>

## AlgoImpl::SelectRandomWeightedBy::__anon69fc35780102

Source/Runtime/Core/Public/Algo/SelectRandomWeighted.h, строка 20 · function

```
AlgoImpl::SelectRandomWeightedBy::__anon69fc35780102(auto Acc, auto&& Elem)
```

Лямбда AST · строки 20–24

```
19 Захват лямбды — [&Proj]
21 Объявляет — const auto Weight = Invoke(Proj, Elem);
23 Возвращает Acc + (Weight < (WeightType)0 ? (WeightType)0 : Weight)
```

<a id="sym-1205579"></a>

## Algo::SelectRandomWeightedBy

Source/Runtime/Core/Public/Algo/SelectRandomWeighted.h, строка 61 · function

```
decltype(AlgoImpl::SelectRandomWeightedBy (Forward<RangeType> (Range),MoveTemp (Proj))) Algo::SelectRandomWeightedBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 61–65

```
64 Возвращает AlgoImpl::SelectRandomWeightedBy(Forward<RangeType>(Range), MoveTemp(Proj))
```

<a id="sym-1205580"></a>

## Algo::Sort

Source/Runtime/Core/Public/Algo/Sort.h, строка 16 · function

```
UE_REWRITE void Algo::Sort(RangeType && Range)
```

AST · строки 16–19

```
18 Вызывает IntroSort(Forward<RangeType>(Range))
```

<a id="sym-1205581"></a>

## Algo::Sort

Source/Runtime/Core/Public/Algo/Sort.h, строка 28 · function

```
UE_REWRITE void Algo::Sort(RangeType && Range,PredicateType Pred)
```

AST · строки 28–31

```
30 Вызывает IntroSort(Forward<RangeType>(Range), MoveTemp(Pred))
```

<a id="sym-1205582"></a>

## Algo::SortBy

Source/Runtime/Core/Public/Algo/Sort.h, строка 40 · function

```
UE_REWRITE void Algo::SortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 40–43

```
42 Вызывает IntroSortBy(Forward<RangeType>(Range), MoveTemp(Proj))
```

<a id="sym-1205583"></a>

## Algo::SortBy

Source/Runtime/Core/Public/Algo/Sort.h, строка 53 · function

```
UE_REWRITE void Algo::SortBy(RangeType && Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 53–56

```
55 Вызывает IntroSortBy(Forward<RangeType>(Range), MoveTemp(Proj), MoveTemp(Pred))
```

<a id="sym-1205584"></a>

## AlgoImpl::Merge

Source/Runtime/Core/Public/Algo/StableSort.h, строка 16 · function

```
void AlgoImpl::Merge(T * First,int32 Mid,int32 Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 16–36

```
18 Объявляет — int32 AStart = 0;
19 Объявляет — int32 BStart = Mid;
21 Цикл с условием — while (AStart < BStart && BStart < Num)
23   Объявляет — int32 NewAOffset = AlgoImpl::UpperBoundInternal(First + AStart, BStart - AStart, Invoke(Projection, First[BStart]), Projection, Predicate);
24   Обновляет AStart операцией += с NewAOffset
26   Если (AStart >= BStart)
28     Завершает вызов без значения
31   Объявляет — int32 NewBOffset = AlgoImpl::LowerBoundInternal(First + BStart, Num - BStart, Invoke(Projection, First[AStart]), Projection, Predicate);
32   Вызывает AlgoImpl::RotateInternal(First + AStart, NewBOffset + BStart - AStart, BStart - AStart)
33   Обновляет BStart операцией += с NewBOffset
34   Обновляет AStart операцией += с NewBOffset + 1
```

<a id="sym-1205585"></a>

## AlgoImpl::StableSortInternal

Source/Runtime/Core/Public/Algo/StableSort.h, строка 50 · function

```
void AlgoImpl::StableSortInternal(T * First,int32 Num,ProjectionType Projection,PredicateType Predicate)
```

AST · строки 50–114

```
52 Объявляет — int32 SubgroupStart = 0;
54 Если (MinMergeSubgroupSize > 1)
56   Если (MinMergeSubgroupSize > 2)
59     Тело цикла — do
61       Объявляет — int32 GroupEnd = SubgroupStart + MinMergeSubgroupSize;
62       Если (Num < GroupEnd)
64         Записывает в GroupEnd значение Num
66       Тело цикла — do
68         Цикл — for (int32 It = SubgroupStart; It < GroupEnd - 1; ++It)
70           Если (Invoke(Predicate, Invoke(Projection, First[It + 1]), Invoke(Projection, First[It])))
72             Вызывает Swap(First[It], First[It + 1])
75         Операция — GroupEnd--
66       Условие продолжения — (GroupEnd - SubgroupStart > 1)
79       Обновляет SubgroupStart операцией += с MinMergeSubgroupSize
59     Условие продолжения — (SubgroupStart < Num)
83   Иначе
85     Цикл — for (int32 Subgroup = 0; Subgroup < Num; Subgroup += 2)
87       Если (Subgroup + 1 < Num && Invoke(Predicate, Invoke(Projection, First[Subgroup + 1]), Invoke(Projection, First[Subgroup])))
89         Вызывает Swap(First[Subgroup], First[Subgroup + 1])
95 Объявляет — int32 SubgroupSize = MinMergeSubgroupSize;
96 Цикл с условием — while (SubgroupSize < Num)
98   Записывает в SubgroupStart значение 0
99   Тело цикла — do
101     Объявляет — int32 MergeNum = SubgroupSize << 1;
102     Если (Num - SubgroupStart < MergeNum)
104       Записывает в MergeNum значение Num - SubgroupStart
107     Вызывает Merge(First + SubgroupStart, SubgroupSize, MergeNum, Projection, Predicate)
108     Обновляет SubgroupStart операцией += с SubgroupSize << 1
99   Условие продолжения — (SubgroupStart < Num)
112   Обновляет SubgroupSize операцией <<= с 1
```

<a id="sym-1205586"></a>

## Algo::StableSort

Source/Runtime/Core/Public/Algo/StableSort.h, строка 125 · function

```
UE_REWRITE void Algo::StableSort(RangeType && Range)
```

AST · строки 125–128

```
127 Вызывает AlgoImpl::StableSortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), TLess<>())
```

<a id="sym-1205587"></a>

## Algo::StableSort

Source/Runtime/Core/Public/Algo/StableSort.h, строка 137 · function

```
UE_REWRITE void Algo::StableSort(RangeType && Range,PredicateType Pred)
```

AST · строки 137–140

```
139 Вызывает AlgoImpl::StableSortInternal(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Pred))
```

<a id="sym-1205588"></a>

## Algo::StableSortBy

Source/Runtime/Core/Public/Algo/StableSort.h, строка 149 · function

```
UE_REWRITE void Algo::StableSortBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 149–152

```
151 Вызывает AlgoImpl::StableSortInternal(GetData(Range), GetNum(Range), MoveTemp(Proj), TLess<>())
```

<a id="sym-1205589"></a>

## Algo::StableSortBy

Source/Runtime/Core/Public/Algo/StableSort.h, строка 162 · function

```
UE_REWRITE void Algo::StableSortBy(RangeType && Range,ProjectionType Proj,PredicateType Pred)
```

AST · строки 162–165

```
164 Вызывает AlgoImpl::StableSortInternal(GetData(Range), GetNum(Range), MoveTemp(Proj), MoveTemp(Pred))
```

<a id="sym-1205590"></a>

## Algo::Private::TTiedTupleAdder::Add

Source/Runtime/Core/Public/Algo/TiedTupleOutput.h, строка 16 · function

```
void Algo::Private::TTiedTupleAdder::Add(TupleType && Values)
```

AST · строки 16–29

```
18 Операция — static_assert(TIsTuple<TupleType>::Value);
19 Операция — static_assert(sizeof...(OutputTypes) == TTupleArity<typename TDecay<TupleType>::Type>::Value, "Wrong length of tuple for output");
21 Вызывает VisitTupleElements( [](auto& Output, auto&& Value) { Output.Add(Forward<decltype(Value)>(Value)); }, Outputs, Forward<TupleType>(Values) )
```

<a id="sym-1205591"></a>

## Algo::Private::TTiedTupleAdder::Add::__anon651605e70102

Source/Runtime/Core/Public/Algo/TiedTupleOutput.h, строка 23 · function

```
Algo::Private::TTiedTupleAdder::Add::__anon651605e70102(auto& Output, auto&& Value)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Вызывает Output.Add(Forward<decltype(Value)>(Value))
```

<a id="sym-1205592"></a>

## Algo::TieTupleAdd

Source/Runtime/Core/Public/Algo/TiedTupleOutput.h, строка 52 · function

```
Private::TTiedTupleAdder<OutputTypes...> Algo::TieTupleAdd(OutputTypes &...Outputs)
```

AST · строки 52–55

```
54 Возвращает { { Outputs... } }
```

<a id="sym-1205593"></a>

## Algo::TopologicalSort

Source/Runtime/Core/Public/Algo/TopologicalSort.h, строка 31 · function

```
UE_REWRITE bool Algo::TopologicalSort(RangeType && UniqueRange,GetElementDependenciesType GetElementDependencies,ETopologicalSort Flags=ETopologicalSort::None)
```

AST · строки 31–35

```
34 Возвращает KahnTopologicalSort(Forward<RangeType>(UniqueRange), Forward<GetElementDependenciesType>(GetElementDependencies), Flags)
```

<a id="sym-1205594"></a>

## Algo::TransformIf

Source/Runtime/Core/Public/Algo/Transform.h, строка 47 · function

```
void Algo::TransformIf(const InT & Input,OutT && Output,PredicateT Predicate,TransformT Trans)
```

AST · строки 47–56

```
49 Перебор — for (const auto& Value : Input)
51   Если (Invoke(Predicate, Value))
53     Вызывает Output.Add(Invoke(Trans, Value))
```

<a id="sym-1205595"></a>

## Algo::Transform

Source/Runtime/Core/Public/Algo/Transform.h, строка 66 · function

```
void Algo::Transform(const InT & Input,OutT && Output,TransformT Trans)
```

AST · строки 66–72

```
68 Перебор — for (const auto& Value : Input)
70   Вызывает Output.Add(Invoke(Trans, Value))
```

<a id="sym-1205596"></a>

## AlgoImpl::Unique

Source/Runtime/Core/Public/Algo/Unique.h, строка 13 · function

```
SizeType AlgoImpl::Unique(T * Array,SizeType ArraySize,ProjectionType Proj,BinaryPredicate Predicate)
```

AST · строки 13–34

```
15 Если (ArraySize <= 1)
17   Возвращает ArraySize
20 Объявляет — T* Result = Array;
21 Цикл — for (T* Iter = Array + 1; Iter != Array + ArraySize; ++Iter)
23   Если (!Invoke(Predicate, Invoke(Proj, *Result), Invoke(Proj, *Iter)))
25     Операция — ++Result
26     Если (Result != Iter)
28       Записывает в *Result значение MoveTemp(*Iter)
33 Возвращает static_cast<SizeType>(Result + 1 - Array)
```

<a id="sym-1205597"></a>

## Algo::Unique

Source/Runtime/Core/Public/Algo/Unique.h, строка 59 · function

```
decltype(AlgoImpl::Unique (GetData (Range),GetNum (Range),FIdentityFunctor (),TEqualTo<>{})) Algo::Unique(RangeType && Range)
```

AST · строки 59–62

```
61 Возвращает AlgoImpl::Unique(GetData(Range), GetNum(Range), FIdentityFunctor(), TEqualTo<>{})
```

<a id="sym-1205598"></a>

## Algo::Unique

Source/Runtime/Core/Public/Algo/Unique.h, строка 65 · function

```
decltype(AlgoImpl::Unique (GetData (Range),GetNum (Range),FIdentityFunctor (),MoveTemp (Predicate))) Algo::Unique(RangeType && Range,BinaryPredicate Predicate)
```

AST · строки 65–68

```
67 Возвращает AlgoImpl::Unique(GetData(Range), GetNum(Range), FIdentityFunctor(), MoveTemp(Predicate))
```

<a id="sym-1205599"></a>

## Algo::UniqueBy

Source/Runtime/Core/Public/Algo/Unique.h, строка 71 · function

```
decltype(AlgoImpl::Unique (GetData (Range),GetNum (Range),MoveTemp (Proj),TEqualTo<>{})) Algo::UniqueBy(RangeType && Range,ProjectionType Proj)
```

AST · строки 71–74

```
73 Возвращает AlgoImpl::Unique(GetData(Range), GetNum(Range), MoveTemp(Proj), TEqualTo<>{})
```

<a id="sym-1205600"></a>

## Algo::UniqueBy

Source/Runtime/Core/Public/Algo/Unique.h, строка 77 · function

```
decltype(AlgoImpl::Unique (GetData (Range),GetNum (Range),MoveTemp (Proj),MoveTemp (Predicate))) Algo::UniqueBy(RangeType && Range,ProjectionType Proj,BinaryPredicate Predicate)
```

AST · строки 77–80

```
79 Возвращает AlgoImpl::Unique(GetData(Range), GetNum(Range), MoveTemp(Proj), MoveTemp(Predicate))
```

<a id="sym-1205601"></a>

## FAndroidErrorOutputDevice::FAndroidErrorOutputDevice

Source/Runtime/Core/Public/Android/AndroidErrorOutputDevice.h, строка 12 · prototype

```
FAndroidErrorOutputDevice::FAndroidErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187344)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1205602"></a>

## FAndroidErrorOutputDevice::Serialize

Source/Runtime/Core/Public/Android/AndroidErrorOutputDevice.h, строка 20 · prototype

```
void FAndroidErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187345)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1205603"></a>

## FAndroidErrorOutputDevice::HandleError

Source/Runtime/Core/Public/Android/AndroidErrorOutputDevice.h, строка 26 · prototype

```
void FAndroidErrorOutputDevice::HandleError()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187346)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1205604"></a>

## FJavaClassObject::GetGameActivity

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 25 · prototype

```
FJavaClassObject FJavaClassObject::GetGameActivity()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187358)

<a id="sym-1205605"></a>

## FJavaClassObject::FJavaClassObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 28 · prototype

```
FJavaClassObject::FJavaClassObject(FName ClassName,const char * CtorSig,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187359)

Комментарий исходника

```
!!  All Java objects returned by JNI functions are local references.
```

<a id="sym-1205606"></a>

## FJavaClassObject::FJavaClassObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 29 · prototype

```
FJavaClassObject::FJavaClassObject(jclass LocalClass,jobject LocalObject)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187360)

<a id="sym-1205607"></a>

## FJavaClassObject::FJavaClassObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 30 · prototype

```
FJavaClassObject::FJavaClassObject(const FJavaClassObject &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1205608"></a>

## FJavaClassObject::~FJavaClassObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 31 · prototype

```
FJavaClassObject::~FJavaClassObject()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187361)

<a id="sym-1205609"></a>

## FJavaClassObject::operator =

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 33 · prototype

```
FJavaClassObject & FJavaClassObject::operator =(const FJavaClassObject &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1205610"></a>

## FJavaClassObject::GetClassMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 35 · prototype

```
FJavaClassMethod FJavaClassObject::GetClassMethod(const char * MethodName,const char * FuncSig)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187362)

<a id="sym-1205611"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 39 · prototype

```
ReturnType FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Комментарий исходника

```
TODO: Define this for extra cases
```

<a id="sym-1205612"></a>

## FJavaClassObject::GetJObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 41 · function

```
UE_FORCEINLINE_HINT jobject FJavaClassObject::GetJObject() const
```

AST · строки 41–44

```
43 Возвращает Object
```

<a id="sym-1205613"></a>

## FJavaClassObject::GetJString

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 46 · prototype

```
FScopedJavaObject<jstring> FJavaClassObject::GetJString(const FString & String)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187371)

<a id="sym-1205614"></a>

## FJavaClassObject::VerifyException

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 48 · prototype

```
void FJavaClassObject::VerifyException()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187372)

<a id="sym-1205615"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 57 · prototype

```
void FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187363)

<a id="sym-1205616"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 60 · prototype

```
bool FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187364)

<a id="sym-1205617"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 63 · prototype

```
int FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187365)

<a id="sym-1205618"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 66 · prototype

```
jobject FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187366)

<a id="sym-1205619"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 69 · prototype

```
jobjectArray FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187367)

<a id="sym-1205620"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 72 · prototype

```
int64 FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187368)

<a id="sym-1205621"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 75 · prototype

```
FString FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187369)

<a id="sym-1205622"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 78 · prototype

```
float FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187370)

<a id="sym-1205623"></a>

## UE::Jni::TClassObject::__anoncd87e3470102

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 88 · function

```
UE::Jni::TClassObject::__anoncd87e3470102
```

Лямбда AST · строки 88–92

```
87 Захват лямбды — [this, &args...]
89 Объявляет — auto LocalObject = T::New(Jni::Class<T>, args...);
90 Вызывает VerifyException()
91 Возвращает LocalObject
```

<a id="sym-1205624"></a>

## UE::Jni::TClassObject::TClassObject

Source/Runtime/Core/Public/Android/AndroidJava.h, строка 86 · function

```
UE::Jni::TClassObject::TClassObject(const TArgs &...args)
```

AST · строки 86–94

```
87 Инициализирует — : FJavaClassObject{Jni::Class<T>, *[this, &args...] { auto LocalObject = T::New(Jni::Class<T>, args...); VerifyException(); return LocalObject; }()}
93 Пустое тело функции.
```

<a id="sym-1205625"></a>

## AndroidJavaEnv::InitializeJavaEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 22 · prototype

```
void AndroidJavaEnv::InitializeJavaEnv(JavaVM * VM,jint Version,jobject GlobalThis)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187373)

Комментарий исходника

```
Returns the java environment
```

<a id="sym-1205626"></a>

## AndroidJavaEnv::InitializeJavaEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 23 · prototype

```
void AndroidJavaEnv::InitializeJavaEnv()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187374)

<a id="sym-1205627"></a>

## AndroidJavaEnv::GetGameActivityThis

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 24 · prototype

```
jobject AndroidJavaEnv::GetGameActivityThis()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205628"></a>

## AndroidJavaEnv::GetClassLoader

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 25 · prototype

```
jobject AndroidJavaEnv::GetClassLoader()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187375)

<a id="sym-1205629"></a>

## AndroidJavaEnv::GetJavaEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 27 · prototype

```
JNIEnv * AndroidJavaEnv::GetJavaEnv(bool bRequireGlobalThis=true)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187376)

Комментарий исходника

```
UE_DEPRECATED(5.7, "Use UE::Jni::Env global instead.")
```

<a id="sym-1205630"></a>

## AndroidJavaEnv::FindJavaClass

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 28 · prototype

```
jclass AndroidJavaEnv::FindJavaClass(const char * name)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187377)

<a id="sym-1205631"></a>

## AndroidJavaEnv::FindJavaClassGlobalRef

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 29 · prototype

```
jclass AndroidJavaEnv::FindJavaClassGlobalRef(const char * name)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187378)

<a id="sym-1205632"></a>

## AndroidJavaEnv::DetachJavaEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 31 · prototype

```
void AndroidJavaEnv::DetachJavaEnv()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187379)

<a id="sym-1205633"></a>

## AndroidJavaEnv::CheckJavaException

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 32 · prototype

```
bool AndroidJavaEnv::CheckJavaException()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187380)

<a id="sym-1205634"></a>

## UE::Jni::TSignature::__anon326d6c100102

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 65 · function

```
UE::Jni::TSignature::__anon326d6c100102
```

Лямбда AST · строки 65–76

```
64 Захват лямбды — []
66 Объявляет — TStaticArray<char, (3 + ... + Signature<TArgs>.Len()) + Signature<TRet>.Len()> Value;
67 Объявляет — auto Iterator = Value.begin();
69 Записывает в *Iterator++ значение '('
70 Операция — ((Iterator = std::ranges::copy(Signature<TArgs>, Iterator).out), ...)
71 Записывает в *Iterator++ значение ')'
72 Записывает в Iterator значение std::ranges::copy(Signature<TRet>, Iterator).out
73 Записывает в *Iterator значение '\0'
75 Возвращает Value
```

<a id="sym-1205635"></a>

## UE::Jni::FMember::FMember

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 113 · function

```
UE::Jni::FMember::FMember(TConstructor<T,TArgs...> & Constructor,const char * =nullptr)
```

AST · строки 113–119

```
114 Инициализирует — : Name{"<init>"} , Signature{Jni::Signature<void (TArgs...)>.GetData()} , Type{Method} , MethodId{&Constructor.Value}
118 Пустое тело функции.
```

<a id="sym-1205636"></a>

## UE::Jni::FMember::FMember

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 122 · function

```
UE::Jni::FMember::FMember(TConstructor<T (TArgs...)> & Constructor,const char * =nullptr)
```

AST · строки 122–128

```
123 Инициализирует — : Name{"<init>"} , Signature{Jni::Signature<void (TArgs...)>.GetData()} , Type{Method} , MethodId{&Constructor.Value}
127 Пустое тело функции.
```

<a id="sym-1205637"></a>

## UE::Jni::FMember::FMember

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 131 · function

```
requires std::is_function_v<U>  UE::Jni::FMember::FMember(TMember<T,U> & Member,const char * _Name)
```

AST · строки 131–137

```
132 Инициализирует — : Name{_Name} , Signature{Jni::Signature<U>.GetData()} , Type{std::is_pointer_v<T> ? Method : StaticMethod} , MethodId{&Member.Value}
136 Пустое тело функции.
```

<a id="sym-1205638"></a>

## UE::Jni::FMember::FMember

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 140 · function

```
UE::Jni::FMember::FMember(TMember<T,U> & Member,const char * _Name)
```

AST · строки 140–146

```
141 Инициализирует — : Name{_Name} , Signature{Jni::Signature<U>.GetData()} , Type{std::is_pointer_v<T> ? Field : StaticField} , FieldId{&Member.Value}
145 Пустое тело функции.
```

<a id="sym-1205639"></a>

## UE::Jni::TTraits::__anon326d6c100302

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 190 · function

```
UE::Jni::TTraits::__anon326d6c100302
```

Лямбда AST · строки 190–200

```
189 Захват лямбды — []
191 Объявляет — TStaticArray<char, 3 + ClassName<T>.Len()> Value;
192 Объявляет — auto Iterator = Value.begin();
194 Записывает в *Iterator++ значение 'L'
195 Записывает в Iterator значение std::ranges::copy(ClassName<T>, Iterator).out
196 Записывает в *Iterator++ значение ';'
197 Записывает в *Iterator значение '\0'
199 Возвращает Value
```

<a id="sym-1205640"></a>

## UE::Jni::TTraits::__anon326d6c100402

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 274 · function

```
UE::Jni::TTraits::__anon326d6c100402
```

Лямбда AST · строки 274–283

```
273 Захват лямбды — []
275 Объявляет — TStaticArray<char, 1 + Rank + Signature<T>.Len()> Value;
276 Объявляет — auto Iterator = Value.begin();
278 Записывает в Iterator значение std::fill_n(Iterator, Rank, '[')
279 Записывает в Iterator значение std::ranges::copy(Signature<T>, Iterator).out
280 Записывает в *Iterator значение '\0'
282 Возвращает Value
```

<a id="sym-1205641"></a>

## UE::Jni::FEnv::FEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 294 · prototype

```
UE::Jni::FEnv::FEnv()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187387)

<a id="sym-1205642"></a>

## UE::Jni::FEnv::FEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 295 · prototype

```
UE::Jni::FEnv::FEnv(const FEnv &)
```

Явное объявление · строки 295–295

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1205643"></a>

## UE::Jni::FEnv::~FEnv

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 296 · prototype

```
UE::Jni::FEnv::~FEnv()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187388)

<a id="sym-1205644"></a>

## UE::Jni::FEnv::operator =

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 298 · prototype

```
FEnv & UE::Jni::FEnv::operator =(const FEnv &)
```

Явное объявление · строки 298–298

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1205645"></a>

## UE::Jni::FEnv::Initialize

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 301 · function

```
void UE::Jni::FEnv::Initialize(Java::Lang::TClass<U> * Class) const
```

AST · строки 301–338

```
303 Вызывает check(Class)
305 Если (requires { T::Members; })
307   Объявляет — bool bResult = Register(Class, T::Members);
309   Если (bIsOptional)
311     Если (!bResult)
313       Завершает вызов без значения
316   Иначе
318     Вызывает checkf(bResult, TEXT("Failed to register members for java class: %s"), StringCast<TCHAR>(U::ClassName.GetData()).Get())
322 Если (requires { T::NativeMethods; })
324   Объявляет — bool bResult = Register(Class, T::NativeMethods);
326   Если (bIsOptional)
328     Если (!bResult)
330       Завершает вызов без значения
333   Иначе
335     Вызывает checkf(bResult, TEXT("Failed to register native methods for java class: %s"), StringCast<TCHAR>(U::ClassName.GetData()).Get())
```

<a id="sym-1205646"></a>

## UE::Jni::FEnv::Initialize

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 341 · function

```
> void UE::Jni::FEnv::Initialize() const
```

AST с фрагментами · строки 341–382

```
343 Если (std::is_base_of_v<Java::Lang::FObject, T>)
345   Если (!Class<T>)
347     Объявляет — FScopedJavaObject<Java::Lang::TClass<T>*> LocalClass = Find<T>();
349     Если (bIsOptional)
351       Если (!LocalClass)
353         Завершает вызов без значения
356     Иначе
358       Вызывает checkf(LocalClass, TEXT("Failed to find java class: %s"), StringCast<TCHAR>(T::ClassName.GetData()).Get())
361     Объявляет — Class<T> = NewGlobalRef(*LocalClass);
364   Вызывает Initialize<T, false>(Class<T>)
366 Иначе
368   Если (!Class<typename T::PartialClass>)
370     Объявляет — FScopedJavaObject<Java::Lang::TClass<typename T::PartialClass>*> LocalClass = Find<typename T::PartialClass>();
372     Если (!LocalClass)
374       Завершает вызов без значения
377     Объявляет — Class<typename T::PartialClass> = NewGlobalRef(*LocalClass);
380   Вызывает Initialize<T, bIsOptional>(Class<typename T::PartialClass>)
```

<a id="sym-1205647"></a>

## UE::Jni::FEnv::NewGlobalRef

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 385 · function

```
T * UE::Jni::FEnv::NewGlobalRef(T * Object) const
```

AST · строки 385–390

```
387 Операция — static_assert(std::is_base_of_v<Java::Lang::FObject, T>);
389 Возвращает reinterpret_cast<T*>(Value->NewGlobalRef(Object))
```

<a id="sym-1205648"></a>

## UE::Jni::FEnv::Find

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 393 · function

```
FScopedJavaObject<Java::Lang::TClass<T> * > UE::Jni::FEnv::Find() const
```

AST · строки 393–396

```
395 Возвращает FScopedJavaObject<Java::Lang::TClass<T>*>{FindClass(ClassName<T>.GetData())}
```

<a id="sym-1205649"></a>

## UE::Jni::FEnv::GetStatic

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 399 · function

```
TMember<T,U> UE::Jni::FEnv::GetStatic(Java::Lang::TClass<T> * Class,const char * Name) const
```

AST · строки 399–423

```
401 Если (std::is_function_v<U>)
403   Объявляет — jmethodID MethodId = Value->GetStaticMethodID(Class, Name, Signature<U>.GetData());
405   Если (!MethodId)
407     Вызывает Value->ExceptionClear()
410   Возвращает {MethodId}
412 Иначе
414   Объявляет — jfieldID FieldId = Value->GetStaticFieldID(Class, Name, Signature<U>.GetData());
416   Если (!FieldId)
418     Вызывает Value->ExceptionClear()
421   Возвращает {FieldId}
```

<a id="sym-1205650"></a>

## UE::Jni::FEnv::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 426 · function

```
TMember<T *,U> UE::Jni::FEnv::Get(Java::Lang::TClass<T> * Class,const char * Name) const
```

AST · строки 426–450

```
428 Если (std::is_function_v<U>)
430   Объявляет — jmethodID MethodId = Value->GetMethodID(Class, Name, Signature<U>.GetData());
432   Если (!MethodId)
434     Вызывает Value->ExceptionClear()
437   Возвращает {MethodId}
439 Иначе
441   Объявляет — jfieldID FieldId = Value->GetFieldID(Class, Name, Signature<U>.GetData());
443   Если (!FieldId)
445     Вызывает Value->ExceptionClear()
448   Возвращает {FieldId}
```

<a id="sym-1205651"></a>

## UE::Jni::FEnv::FindClass

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 452 · prototype

```
FScopedJavaObject<jclass> UE::Jni::FEnv::FindClass(const char * ClassName) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187389)

<a id="sym-1205652"></a>

## UE::Jni::FEnv::Register

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 453 · prototype

```
bool UE::Jni::FEnv::Register(jclass Class,TArrayView<const FMember> Members) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187390)

<a id="sym-1205653"></a>

## UE::Jni::FEnv::Register

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 454 · prototype

```
bool UE::Jni::FEnv::Register(jclass Class,TArrayView<const FNativeMethod> NativeMethods) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187391)

<a id="sym-1205654"></a>

## UE::Jni::FEnv::Marshal

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 457 · function

```
requires (!std::is_convertible_v<const T &,FStringView>)auto UE::Jni::FEnv::Marshal(const T & Params) const
```

AST · строки 457–470

```
459 Операция — using U = decltype(Marshal(Params[0]))::Type;
461 Объявляет — int32 Count = GetNum(Params);
462 Объявляет — FScopedJavaObject<Java::Lang::TArray<U>*> OutArray{reinterpret_cast<Java::Lang::TArray<U>*>(Value->NewObjectArray(Count, Class<std::remove_pointer_t<U>>, nullptr))};
464 Цикл — for (int32 Index = 0; Index < Count; ++Index)
466   Вызывает Value->SetObjectArrayElement(*OutArray, Index, *Marshal(Params[Index]))
469 Возвращает OutArray
```

<a id="sym-1205655"></a>

## UE::Jni::FEnv::Marshal

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 472 · prototype

```
FScopedJavaObject<Java::Lang::FString * > UE::Jni::FEnv::Marshal(FStringView Param) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187392)

<a id="sym-1205656"></a>

## UE::Jni::FEnv::Marshal

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 473 · prototype

```
FString UE::Jni::FEnv::Marshal(Java::Lang::FString * Param) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187393)

<a id="sym-1205657"></a>

## UE::Jni::FEnv::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 475 · function

```
JNIEnv * UE::Jni::FEnv::Get() const
```

AST · строки 475–478

```
477 Возвращает Value
```

<a id="sym-1205658"></a>

## UE::Jni::FEnv::operator ->

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 480 · function

```
JNIEnv * UE::Jni::FEnv::operator ->() const
```

AST · строки 480–483

```
482 Возвращает Value
```

<a id="sym-1205659"></a>

## UE::Jni::FEnv::operator JNIEnv*

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 485 · function

```
UE::Jni::FEnv::operator JNIEnv*() const
```

Границы Ctags · строки 485–488

```
487 Возвращает Value
```

<a id="sym-1205660"></a>

## UE::Jni::FEnv::Initialize

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 496 · prototype

```
void UE::Jni::FEnv::Initialize() const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187394)

<a id="sym-1205661"></a>

## UE::Jni::TConstructor::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 518 · function

```
FScopedJavaObject<T * > UE::Jni::TConstructor::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 518–522

```
520 Вызывает check(Value)
521 Возвращает FScopedJavaObject<T*>{Env->NewObject(Class, Value, args...)}
```

<a id="sym-1205662"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 530 · function

```
FScopedJavaObject<U * > UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 530–535

```
532 Вызывает check(Value)
533 Объявляет — jobject Result = Env->GetStaticObjectField(Class, Value);
534 Возвращает !Env->ExceptionCheck() ? FScopedJavaObject<U*>{Result} : nullptr
```

<a id="sym-1205663"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 536 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,U * arg) const
```

AST · строки 536–540

```
538 Вызывает check(Value)
539 Вызывает Env->SetStaticObjectField(Class, Value, arg)
```

<a id="sym-1205664"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 548 · function

```
jboolean UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 548–552

```
550 Вызывает check(Value)
551 Возвращает Env->GetStaticBooleanField(Class, Value)
```

<a id="sym-1205665"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 553 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jboolean arg) const
```

AST · строки 553–557

```
555 Вызывает check(Value)
556 Вызывает Env->SetStaticBooleanField(Class, Value, arg)
```

<a id="sym-1205666"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 565 · function

```
jbyte UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 565–569

```
567 Вызывает check(Value)
568 Возвращает Env->GetStaticByteField(Class, Value)
```

<a id="sym-1205667"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 570 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jbyte arg) const
```

AST · строки 570–574

```
572 Вызывает check(Value)
573 Вызывает Env->SetStaticByteField(Class, Value, arg)
```

<a id="sym-1205668"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 582 · function

```
jchar UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 582–586

```
584 Вызывает check(Value)
585 Возвращает Env->GetStaticCharField(Class, Value)
```

<a id="sym-1205669"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 587 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jchar arg) const
```

AST · строки 587–591

```
589 Вызывает check(Value)
590 Вызывает Env->SetStaticCharField(Class, Value, arg)
```

<a id="sym-1205670"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 599 · function

```
jshort UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 599–603

```
601 Вызывает check(Value)
602 Возвращает Env->GetStaticShortField(Class, Value)
```

<a id="sym-1205671"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 604 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jshort arg) const
```

AST · строки 604–608

```
606 Вызывает check(Value)
607 Вызывает Env->SetStaticShortField(Class, Value, arg)
```

<a id="sym-1205672"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 616 · function

```
jint UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 616–620

```
618 Вызывает check(Value)
619 Возвращает Env->GetStaticIntField(Class, Value)
```

<a id="sym-1205673"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 621 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jint arg) const
```

AST · строки 621–625

```
623 Вызывает check(Value)
624 Вызывает Env->SetStaticIntField(Class, Value, arg)
```

<a id="sym-1205674"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 633 · function

```
jlong UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 633–637

```
635 Вызывает check(Value)
636 Возвращает Env->GetStaticLongField(Class, Value)
```

<a id="sym-1205675"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 638 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jlong arg) const
```

AST · строки 638–642

```
640 Вызывает check(Value)
641 Вызывает Env->SetStaticLongField(Class, Value, arg)
```

<a id="sym-1205676"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 650 · function

```
jfloat UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 650–654

```
652 Вызывает check(Value)
653 Возвращает Env->GetStaticFloatField(Class, Value)
```

<a id="sym-1205677"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 655 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jfloat arg) const
```

AST · строки 655–659

```
657 Вызывает check(Value)
658 Вызывает Env->SetStaticFloatField(Class, Value, arg)
```

<a id="sym-1205678"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 667 · function

```
jdouble UE::Jni::TMember::Get(Java::Lang::TClass<T> * Class) const
```

AST · строки 667–671

```
669 Вызывает check(Value)
670 Возвращает Env->GetStaticDoubleField(Class, Value)
```

<a id="sym-1205679"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 672 · function

```
void UE::Jni::TMember::Set(Java::Lang::TClass<T> * Class,jdouble arg) const
```

AST · строки 672–676

```
674 Вызывает check(Value)
675 Вызывает Env->SetStaticDoubleField(Class, Value, arg)
```

<a id="sym-1205680"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 684 · function

```
FScopedJavaObject<U * > UE::Jni::TMember::Get(T * Object) const
```

AST · строки 684–689

```
686 Вызывает check(Value)
687 Объявляет — jobject Result = Env->GetObjectField(Object, Value);
688 Возвращает !Env->ExceptionCheck() ? FScopedJavaObject<U*>{Result} : nullptr
```

<a id="sym-1205681"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 690 · function

```
void UE::Jni::TMember::Set(T * Object,U * arg) const
```

AST · строки 690–694

```
692 Вызывает check(Value)
693 Вызывает Env->SetObjectField(Object, Value, arg)
```

<a id="sym-1205682"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 702 · function

```
jboolean UE::Jni::TMember::Get(T * Object) const
```

AST · строки 702–706

```
704 Вызывает check(Value)
705 Возвращает Env->GetBooleanField(Object, Value)
```

<a id="sym-1205683"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 707 · function

```
void UE::Jni::TMember::Set(T * Object,jboolean arg) const
```

AST · строки 707–711

```
709 Вызывает check(Value)
710 Вызывает Env->SetBooleanField(Object, Value, arg)
```

<a id="sym-1205684"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 719 · function

```
jbyte UE::Jni::TMember::Get(T * Object) const
```

AST · строки 719–723

```
721 Вызывает check(Value)
722 Возвращает Env->GetByteField(Object, Value)
```

<a id="sym-1205685"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 724 · function

```
void UE::Jni::TMember::Set(T * Object,jbyte arg) const
```

AST · строки 724–728

```
726 Вызывает check(Value)
727 Вызывает Env->SetByteField(Object, Value, arg)
```

<a id="sym-1205686"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 736 · function

```
jchar UE::Jni::TMember::Get(T * Object) const
```

AST · строки 736–740

```
738 Вызывает check(Value)
739 Возвращает Env->GetCharField(Object, Value)
```

<a id="sym-1205687"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 741 · function

```
void UE::Jni::TMember::Set(T * Object,jchar arg) const
```

AST · строки 741–745

```
743 Вызывает check(Value)
744 Вызывает Env->SetCharField(Object, Value, arg)
```

<a id="sym-1205688"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 753 · function

```
jshort UE::Jni::TMember::Get(T * Object) const
```

AST · строки 753–757

```
755 Вызывает check(Value)
756 Возвращает Env->GetShortField(Object, Value)
```

<a id="sym-1205689"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 758 · function

```
void UE::Jni::TMember::Set(T * Object,jshort arg) const
```

AST · строки 758–762

```
760 Вызывает check(Value)
761 Вызывает Env->SetShortField(Object, Value, arg)
```

<a id="sym-1205690"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 770 · function

```
jint UE::Jni::TMember::Get(T * Object) const
```

AST · строки 770–774

```
772 Вызывает check(Value)
773 Возвращает Env->GetIntField(Object, Value)
```

<a id="sym-1205691"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 775 · function

```
void UE::Jni::TMember::Set(T * Object,jint arg) const
```

AST · строки 775–779

```
777 Вызывает check(Value)
778 Вызывает Env->SetIntField(Object, Value, arg)
```

<a id="sym-1205692"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 787 · function

```
jlong UE::Jni::TMember::Get(T * Object) const
```

AST · строки 787–791

```
789 Вызывает check(Value)
790 Возвращает Env->GetLongField(Object, Value)
```

<a id="sym-1205693"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 792 · function

```
void UE::Jni::TMember::Set(T * Object,jlong arg) const
```

AST · строки 792–796

```
794 Вызывает check(Value)
795 Вызывает Env->SetLongField(Object, Value, arg)
```

<a id="sym-1205694"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 804 · function

```
jfloat UE::Jni::TMember::Get(T * Object) const
```

AST · строки 804–808

```
806 Вызывает check(Value)
807 Возвращает Env->GetFloatField(Object, Value)
```

<a id="sym-1205695"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 809 · function

```
void UE::Jni::TMember::Set(T * Object,jfloat arg) const
```

AST · строки 809–813

```
811 Вызывает check(Value)
812 Вызывает Env->SetFloatField(Object, Value, arg)
```

<a id="sym-1205696"></a>

## UE::Jni::TMember::Get

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 821 · function

```
jdouble UE::Jni::TMember::Get(T * Object) const
```

AST · строки 821–825

```
823 Вызывает check(Value)
824 Возвращает Env->GetDoubleField(Object, Value)
```

<a id="sym-1205697"></a>

## UE::Jni::TMember::Set

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 826 · function

```
void UE::Jni::TMember::Set(T * Object,jdouble arg) const
```

AST · строки 826–830

```
828 Вызывает check(Value)
829 Вызывает Env->SetDoubleField(Object, Value, arg)
```

<a id="sym-1205698"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 838 · function

```
FScopedJavaObject<TRet * > UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 838–843

```
840 Вызывает check(Value)
841 Объявляет — jobject Result = Env->CallStaticObjectMethod(Class, Value, args...);
842 Возвращает !Env->ExceptionCheck() ? FScopedJavaObject<TRet*>{Result} : nullptr
```

<a id="sym-1205699"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 851 · function

```
void UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 851–855

```
853 Вызывает check(Value)
854 Вызывает Env->CallStaticVoidMethod(Class, Value, args...)
```

<a id="sym-1205700"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 863 · function

```
jboolean UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 863–867

```
865 Вызывает check(Value)
866 Возвращает Env->CallStaticBooleanMethod(Class, Value, args...)
```

<a id="sym-1205701"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 875 · function

```
jbyte UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 875–879

```
877 Вызывает check(Value)
878 Возвращает Env->CallStaticByteMethod(Class, Value, args...)
```

<a id="sym-1205702"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 887 · function

```
jchar UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 887–891

```
889 Вызывает check(Value)
890 Возвращает Env->CallStaticCharMethod(Class, Value, args...)
```

<a id="sym-1205703"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 899 · function

```
jshort UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 899–903

```
901 Вызывает check(Value)
902 Возвращает Env->CallStaticShortMethod(Class, Value, args...)
```

<a id="sym-1205704"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 911 · function

```
jint UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 911–915

```
913 Вызывает check(Value)
914 Возвращает Env->CallStaticIntMethod(Class, Value, args...)
```

<a id="sym-1205705"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 923 · function

```
jlong UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 923–927

```
925 Вызывает check(Value)
926 Возвращает Env->CallStaticLongMethod(Class, Value, args...)
```

<a id="sym-1205706"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 935 · function

```
jfloat UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 935–939

```
937 Вызывает check(Value)
938 Возвращает Env->CallStaticFloatMethod(Class, Value, args...)
```

<a id="sym-1205707"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 947 · function

```
jdouble UE::Jni::TMember::operator ()(Java::Lang::TClass<T> * Class,TArgs...args) const
```

AST · строки 947–951

```
949 Вызывает check(Value)
950 Возвращает Env->CallStaticDoubleMethod(Class, Value, args...)
```

<a id="sym-1205708"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 959 · function

```
FScopedJavaObject<TRet * > UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 959–964

```
961 Вызывает check(Value)
962 Объявляет — jobject Result = Env->CallObjectMethod(Object, Value, args...);
963 Возвращает !Env->ExceptionCheck() ? FScopedJavaObject<TRet*>{Result} : nullptr
```

<a id="sym-1205709"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 972 · function

```
void UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 972–976

```
974 Вызывает check(Value)
975 Вызывает Env->CallVoidMethod(Object, Value, args...)
```

<a id="sym-1205710"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 984 · function

```
jboolean UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 984–988

```
986 Вызывает check(Value)
987 Возвращает Env->CallBooleanMethod(Object, Value, args...)
```

<a id="sym-1205711"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 996 · function

```
jbyte UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 996–1000

```
998 Вызывает check(Value)
999 Возвращает Env->CallByteMethod(Object, Value, args...)
```

<a id="sym-1205712"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1008 · function

```
jchar UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1008–1012

```
1010 Вызывает check(Value)
1011 Возвращает Env->CallCharMethod(Object, Value, args...)
```

<a id="sym-1205713"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1020 · function

```
jshort UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1020–1024

```
1022 Вызывает check(Value)
1023 Возвращает Env->CallShortMethod(Object, Value, args...)
```

<a id="sym-1205714"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1032 · function

```
jint UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1032–1036

```
1034 Вызывает check(Value)
1035 Возвращает Env->CallIntMethod(Object, Value, args...)
```

<a id="sym-1205715"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1044 · function

```
jlong UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1044–1048

```
1046 Вызывает check(Value)
1047 Возвращает Env->CallLongMethod(Object, Value, args...)
```

<a id="sym-1205716"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1056 · function

```
jfloat UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1056–1060

```
1058 Вызывает check(Value)
1059 Возвращает Env->CallFloatMethod(Object, Value, args...)
```

<a id="sym-1205717"></a>

## UE::Jni::TMember::operator ()

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1068 · function

```
jdouble UE::Jni::TMember::operator ()(T * Object,TArgs...args) const
```

AST · строки 1068–1072

```
1070 Вызывает check(Value)
1071 Возвращает Env->CallDoubleMethod(Object, Value, args...)
```

<a id="sym-1205718"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1130 · prototype

```
FScopedJavaObject::FScopedJavaObject()
```

Явное объявление · строки 1130–1130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1205719"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1132 · function

```
FScopedJavaObject::FScopedJavaObject(std::nullptr_t)
```

AST · строки 1132–1134

```
1133 Пустое тело функции.
```

<a id="sym-1205720"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1136 · function

```
FScopedJavaObject::FScopedJavaObject(T Object)
```

AST · строки 1136–1139

```
1137 Инициализирует — : ObjRef{Object}
1138 Пустое тело функции.
```

<a id="sym-1205721"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1142 · function

```
requires std::is_base_of_v<U,std::remove_pointer_t<T>>  FScopedJavaObject::FScopedJavaObject(U * Object)
```

AST · строки 1142–1145

```
1143 Инициализирует — : ObjRef{reinterpret_cast<T>(Object)}
1144 Пустое тело функции.
```

<a id="sym-1205722"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1148 · function

```
requires std::is_base_of_v<std::remove_pointer_t<U>,std::remove_pointer_t<T>>  FScopedJavaObject::FScopedJavaObject(FScopedJavaObject<U> && Object)
```

AST · строки 1148–1151

```
1149 Инициализирует — : ObjRef{reinterpret_cast<T>(Object.Leak())}
1150 Пустое тело функции.
```

<a id="sym-1205723"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1154 · function

```
FScopedJavaObject::FScopedJavaObject(JNIEnv * InEnv,T InObjRef)
```

AST · строки 1154–1157

```
1155 Инициализирует — : ObjRef{InObjRef}
1156 Пустое тело функции.
```

<a id="sym-1205724"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1159 · function

```
FScopedJavaObject::FScopedJavaObject(FScopedJavaObject && Other)
```

AST · строки 1159–1162

```
1160 Инициализирует — : ObjRef{std::exchange(Other.ObjRef, nullptr)}
1161 Пустое тело функции.
```

<a id="sym-1205725"></a>

## FScopedJavaObject::FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1164 · prototype

```
FScopedJavaObject::FScopedJavaObject(const FScopedJavaObject &)
```

Явное объявление · строки 1164–1164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1205726"></a>

## FScopedJavaObject::~FScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1166 · function

```
FScopedJavaObject::~FScopedJavaObject()
```

AST · строки 1166–1172

```
1168 Если (*this)
1170   Вызывает UE::Jni::Env->DeleteLocalRef(ObjRef)
```

<a id="sym-1205727"></a>

## FScopedJavaObject::operator =

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1174 · function

```
FScopedJavaObject & FScopedJavaObject::operator =(FScopedJavaObject && Other)
```

Границы Ctags · строки 1174–1178

```
1176 Вызывает Swap(ObjRef, Other.ObjRef)
1177 Возвращает *this
```

<a id="sym-1205728"></a>

## FScopedJavaObject::operator =

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1180 · prototype

```
FScopedJavaObject & FScopedJavaObject::operator =(const FScopedJavaObject &)
```

Явное объявление · строки 1180–1180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1205729"></a>

## FScopedJavaObject::Leak

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1182 · function

```
T FScopedJavaObject::Leak()
```

Возвращает результат std::exchange с аргументами ObjRef, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает std::exchange(ObjRef, nullptr)
```

<a id="sym-1205730"></a>

## FScopedJavaObject::operator *

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1188 · function

```
T FScopedJavaObject::operator *() const
```

AST · строки 1188–1188

```
1188 Возвращает ObjRef
```

<a id="sym-1205731"></a>

## FScopedJavaObject::operator bool

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1190 · function

```
FScopedJavaObject::operator bool() const
```

Границы Ctags · строки 1190–1193

```
1192 Возвращает ObjRef
```

<a id="sym-1205732"></a>

## NewScopedJavaObject

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1206 · function

```
FScopedJavaObject<T> NewScopedJavaObject(JNIEnv * InEnv,const T & InObjRef)
```

AST · строки 1206–1209

```
1208 Возвращает FScopedJavaObject<T>(InEnv, InObjRef)
```

<a id="sym-1205733"></a>

## FJavaHelper::FStringFromLocalRef

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1215 · prototype

```
FString FJavaHelper::FStringFromLocalRef(JNIEnv * Env,jstring JavaString)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187381)

Комментарий исходника

```
Converts the java string to FString and calls DeleteLocalRef on the passed-in java string reference
```

<a id="sym-1205734"></a>

## FJavaHelper::FStringFromGlobalRef

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1218 · prototype

```
FString FJavaHelper::FStringFromGlobalRef(JNIEnv * Env,jstring JavaString)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187382)

Комментарий исходника

```
Converts the java string to FString and calls DeleteGlobalRef on the passed-in java string reference
```

<a id="sym-1205735"></a>

## FJavaHelper::FStringFromParam

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1221 · prototype

```
FString FJavaHelper::FStringFromParam(JNIEnv * Env,jstring JavaString)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187383)

Комментарий исходника

```
Converts the java string to FString, does NOT modify the passed-in java string reference
```

<a id="sym-1205736"></a>

## FJavaHelper::ToJavaString

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1224 · prototype

```
FScopedJavaObject<jstring> FJavaHelper::ToJavaString(JNIEnv * Env,const FString & UnrealString)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187384)

Комментарий исходника

```
Converts FString into a Java string wrapped in FScopedJavaObject
```

<a id="sym-1205737"></a>

## FJavaHelper::ToJavaStringArray

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1227 · prototype

```
FScopedJavaObject<jobjectArray> FJavaHelper::ToJavaStringArray(JNIEnv * Env,const TArray<FStringView> & UnrealStrings)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187385)

Комментарий исходника

```
Converts a TArray<FStringView> into a Java string array wrapped in FScopedJavaObject. FStringView content is expected to be null terminated
```

<a id="sym-1205738"></a>

## FJavaHelper::ObjectArrayToFStringTArray

Source/Runtime/Core/Public/Android/AndroidJavaEnv.h, строка 1230 · prototype

```
TArray<FString> FJavaHelper::ObjectArrayToFStringTArray(JNIEnv * Env,jobjectArray ObjectArray)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187386)

Комментарий исходника

```
Converts the java objectArray to an array of FStrings. jopbjectArray must be a String[] on the Java side
```

<a id="sym-1205739"></a>

## FJavaAndroidMessageBox::FJavaAndroidMessageBox

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 15 · prototype

```
FJavaAndroidMessageBox::FJavaAndroidMessageBox()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187395)

<a id="sym-1205740"></a>

## FJavaAndroidMessageBox::SetCaption

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 16 · prototype

```
void FJavaAndroidMessageBox::SetCaption(const FString & Text)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187396)

<a id="sym-1205741"></a>

## FJavaAndroidMessageBox::SetText

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 17 · prototype

```
void FJavaAndroidMessageBox::SetText(const FString & Text)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187397)

<a id="sym-1205742"></a>

## FJavaAndroidMessageBox::AddButton

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 18 · prototype

```
void FJavaAndroidMessageBox::AddButton(const FString & Text)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187398)

<a id="sym-1205743"></a>

## FJavaAndroidMessageBox::Clear

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 19 · prototype

```
void FJavaAndroidMessageBox::Clear()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187399)

<a id="sym-1205744"></a>

## FJavaAndroidMessageBox::Show

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 20 · prototype

```
int32 FJavaAndroidMessageBox::Show()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187400)

<a id="sym-1205745"></a>

## FJavaAndroidMessageBox::GetClassName

Source/Runtime/Core/Public/Android/AndroidJavaMessageBox.h, строка 23 · prototype

```
FName FJavaAndroidMessageBox::GetClassName()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187401)

<a id="sym-1205746"></a>

## UE::Jni::FGameActivity::Get

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 32 · prototype

```
FGameActivity * UE::Jni::FGameActivity::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205747"></a>

## UE::Jni::FGameActivity::nativeHandleNewIntentData

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 40 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeHandleNewIntentData(JNIEnv * env,jobject thiz,jstring JavaIntent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205748"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardVisible

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 41 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardVisible(JNIEnv * env,jobject thiz,jboolean bShown)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205749"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardShown

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 42 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardShown(JNIEnv * env,jobject thiz,jint left,jint top,jint right,jint bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205750"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardResult

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 43 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardResult(JNIEnv * env,jobject thiz,jboolean update,jstring contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205751"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardDismissed

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 44 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardDismissed(JNIEnv * env,jobject thiz,jboolean update,jstring contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205752"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardChanged

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 45 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardChanged(JNIEnv * env,jobject thiz,jstring contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205753"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 46 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey(JNIEnv * env,jobject thiz,jint keyCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205754"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 47 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection(JNIEnv * jenv,jobject thiz,jint selStart,jint selEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205755"></a>

## UE::Jni::FGameActivity::nativeSetObbFilePaths

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 48 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetObbFilePaths(JNIEnv * env,jobject thiz,jstring OBBMainFilePath,jstring OBBPatchFilePath,jstring OBBOverflow1FilePath,jstring OBBOverflow2FilePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205756"></a>

## UE::Jni::FGameActivity::nativeSetGlobalActivity

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 49 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetGlobalActivity(JNIEnv * env,jobject thiz,jboolean bUseExternalFilesDir,jboolean bPublicLogFiles,jstring internalFilePath,jstring externalFilePath,jboolean bOBBinAPK,jstring APKFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205757"></a>

## UE::Jni::FGameActivity::nativeIsShippingBuild

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 50 · prototype

```
jboolean JNICALL UE::Jni::FGameActivity::nativeIsShippingBuild(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205758"></a>

## UE::Jni::FGameActivity::nativeOnActivityResult

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 51 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnActivityResult(JNIEnv * env,jobject thiz,FGameActivity * activity,jint requestCode,jint resultCode,Android::Content::FIntent * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205759"></a>

## UE::Jni::FGameActivity::nativeHandleSensorEvents

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 52 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeHandleSensorEvents(JNIEnv * env,jobject thiz,Java::Lang::TArray<jfloat> * tilt,Java::Lang::TArray<jfloat> * rotation_rate,Java::Lang::TArray<jfloat> * gravity,Java::Lang::TArray<jfloat> * acceleration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205760"></a>

## UE::Jni::FGameActivity::nativeOnThermalStatusChangedListener

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 53 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnThermalStatusChangedListener(JNIEnv * env,jobject thiz,jint Status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205761"></a>

## UE::Jni::FGameActivity::nativeOnTrimMemory

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 54 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnTrimMemory(JNIEnv * env,jobject thiz,jint MemoryTrimValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205762"></a>

## UE::Jni::FGameActivity::nativeOnOrientationChanged

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 55 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnOrientationChanged(JNIEnv * env,jobject thiz,jint orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205763"></a>

## UE::Jni::FGameActivity::nativeConsoleCommand

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 56 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeConsoleCommand(JNIEnv * env,jobject thiz,jstring commandString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205764"></a>

## UE::Jni::FGameActivity::nativeInitHMDs

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 57 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeInitHMDs(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205765"></a>

## UE::Jni::FGameActivity::nativeSetAndroidVersionInformation

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 58 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetAndroidVersionInformation(JNIEnv * env,jobject thiz,jstring androidVersion,jint targetSDKversion,jstring phoneMake,jstring phoneModel,jstring phoneBuildNumber,jstring osLanguage,jstring productName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205766"></a>

## UE::Jni::FGameActivity::nativeOnInitialDownloadStarted

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 59 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnInitialDownloadStarted(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205767"></a>

## UE::Jni::FGameActivity::nativeOnInitialDownloadCompleted

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 60 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnInitialDownloadCompleted(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205768"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetStringKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 61 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetStringKey(JNIEnv * env,jobject thiz,jstring JavaKey,jstring JavaValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187427)

<a id="sym-1205769"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetBooleanKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 62 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetBooleanKey(JNIEnv * env,jobject thiz,jstring JavaKey,jboolean JavaValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187428)

<a id="sym-1205770"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetIntegerKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 63 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetIntegerKey(JNIEnv * env,jobject thiz,jstring JavaKey,jint JavaValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187429)

<a id="sym-1205771"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetFloatKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 64 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetFloatKey(JNIEnv * env,jobject thiz,jstring JavaKey,jfloat JavaValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187430)

<a id="sym-1205772"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetDoubleKey

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 65 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetDoubleKey(JNIEnv * env,jobject thiz,jstring JavaKey,jdouble JavaValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187431)

<a id="sym-1205773"></a>

## UE::Jni::FGameActivity::nativeSetObbInfo

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 66 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetObbInfo(JNIEnv * env,jobject thiz,jstring ProjectName,jstring PackageName,jint Version,jint PatchVersion,jstring AppType)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187478)

<a id="sym-1205774"></a>

## UE::Jni::FGameActivity::nativeSetAffinityInfo

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 67 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetAffinityInfo(JNIEnv * env,jobject thiz,jboolean bEnableAffinity,jint bigCoreMask,jint littleCoreMask)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187899)

<a id="sym-1205775"></a>

## UE::Jni::FGameActivity::nativeSetConfigRulesVariables

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 68 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetConfigRulesVariables(JNIEnv * env,jobject thiz,Java::Lang::TArray<jstring> * KeyValuePairs,Java::Lang::TArray<jbyte> * Utf8Vars)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187808)

<a id="sym-1205776"></a>

## UE::Jni::FGameActivity::nativeSetAndroidStartupState

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 69 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetAndroidStartupState(JNIEnv * env,jobject thiz,jboolean bDebuggerAttached)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187810)

<a id="sym-1205777"></a>

## UE::Jni::FGameActivity::nativeNetworkChanged

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 70 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeNetworkChanged(JNIEnv * env,jobject thiz)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187834)

<a id="sym-1205778"></a>

## UE::Jni::FGameActivity::nativeResumeMainInit

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 71 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeResumeMainInit(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205779"></a>

## UE::Jni::FGameActivity::nativeGetCPUFamily

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 72 · prototype

```
jint JNICALL UE::Jni::FGameActivity::nativeGetCPUFamily(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205780"></a>

## UE::Jni::FGameActivity::nativeSupportsNEON

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 73 · prototype

```
jboolean JNICALL UE::Jni::FGameActivity::nativeSupportsNEON(JNIEnv * env,jobject thiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205781"></a>

## UE::Jni::FGameActivity::nativeSetWindowInfo

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 74 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetWindowInfo(JNIEnv * env,jobject thiz,jboolean bIsPortrait,jint DepthBufferPreference,jint PropagateAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205782"></a>

## UE::Jni::FGameActivity::nativeSetSurfaceViewInfo

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 75 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetSurfaceViewInfo(JNIEnv * env,jobject thiz,jint width,jint height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205783"></a>

## UE::Jni::FGameActivity::nativeSetSafezoneInfo

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 76 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeSetSafezoneInfo(JNIEnv * env,jobject thiz,jboolean bIsPortrait,jfloat left,jfloat top,jfloat right,jfloat bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205784"></a>

## UE::Jni::FGameActivity::nativeOnAudioFocusChanged

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 77 · prototype

```
void JNICALL UE::Jni::FGameActivity::nativeOnAudioFocusChanged(JNIEnv * env,jobject thiz,jint FocusChange)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187755)

<a id="sym-1205785"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeGetObbComment

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 137 · prototype

```
jstring JNICALL UE::Jni::Asis::FAsisGameActivity::nativeGetObbComment(JNIEnv * env,jclass clazz)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187479)

<a id="sym-1205786"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeMain

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 138 · prototype

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeMain(JNIEnv * env,jclass clazz,jstring projectModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205787"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeSetCommandline

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 139 · prototype

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeSetCommandline(JNIEnv * env,jclass clazz,jstring commandline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205788"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeAppCommand

Source/Runtime/Core/Public/Android/AndroidJniGameActivity.h, строка 140 · prototype

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeAppCommand(JNIEnv * env,jclass clazz,jint cmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205789"></a>

## UE::Jni::FGameControllerManager::nativeOnInputDeviceStateEvent

Source/Runtime/Core/Public/Android/AndroidJniGameControllerManager.h, строка 17 · prototype

```
void JNICALL UE::Jni::FGameControllerManager::nativeOnInputDeviceStateEvent(JNIEnv * env,jobject thiz,jint device_id,jint state,jint type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205790"></a>

## UE::Jni::FNativeCalls::WebViewVisible

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 15 · prototype

```
void JNICALL UE::Jni::FNativeCalls::WebViewVisible(JNIEnv * env,jclass clazz,jboolean bShown)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205791"></a>

## UE::Jni::FNativeCalls::CallNativeToEmbedded

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 16 · prototype

```
void JNICALL UE::Jni::FNativeCalls::CallNativeToEmbedded(JNIEnv * env,jclass clazz,jstring InID,jint Priority,jstring InSubsystem,jstring InCommand,Java::Lang::TArray<jstring> * InParams,jstring InRoutingFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205792"></a>

## UE::Jni::FNativeCalls::SetNamedObject

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 17 · prototype

```
void JNICALL UE::Jni::FNativeCalls::SetNamedObject(JNIEnv * env,jclass clazz,jstring InName,jobject InObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205793"></a>

## UE::Jni::FNativeCalls::KeepAwake

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 18 · prototype

```
void JNICALL UE::Jni::FNativeCalls::KeepAwake(JNIEnv * env,jclass clazz,jstring InRequester,jboolean bIsForRendering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205794"></a>

## UE::Jni::FNativeCalls::AllowSleep

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 19 · prototype

```
void JNICALL UE::Jni::FNativeCalls::AllowSleep(JNIEnv * env,jclass clazz,jstring InRequester)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205795"></a>

## UE::Jni::FNativeCalls::UELogError

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 20 · prototype

```
void JNICALL UE::Jni::FNativeCalls::UELogError(JNIEnv * env,jclass clazz,jstring InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205796"></a>

## UE::Jni::FNativeCalls::UELogWarning

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 21 · prototype

```
void JNICALL UE::Jni::FNativeCalls::UELogWarning(JNIEnv * env,jclass clazz,jstring InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205797"></a>

## UE::Jni::FNativeCalls::UELogLog

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 22 · prototype

```
void JNICALL UE::Jni::FNativeCalls::UELogLog(JNIEnv * env,jclass clazz,jstring InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205798"></a>

## UE::Jni::FNativeCalls::UELogVerbose

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 23 · prototype

```
void JNICALL UE::Jni::FNativeCalls::UELogVerbose(JNIEnv * env,jclass clazz,jstring InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205799"></a>

## UE::Jni::FNativeCalls::ForwardNotification

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 24 · prototype

```
void JNICALL UE::Jni::FNativeCalls::ForwardNotification(JNIEnv * env,jclass clazz,jstring payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205800"></a>

## UE::Jni::FNativeCalls::RouteServiceIntent

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 25 · prototype

```
void JNICALL UE::Jni::FNativeCalls::RouteServiceIntent(JNIEnv * env,jclass clazz,jstring InAction,jstring InPayload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205801"></a>

## UE::Jni::FNativeCalls::HandleCustomTouchEvent

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 26 · prototype

```
void JNICALL UE::Jni::FNativeCalls::HandleCustomTouchEvent(JNIEnv * env,jclass clazz,jint deviceId,jint pointerId,jint action,jint soucre,jfloat x,jfloat y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205802"></a>

## UE::Jni::FNativeCalls::AllowJavaBackButtonEvent

Source/Runtime/Core/Public/Android/AndroidJniNativeCalls.h, строка 27 · prototype

```
void JNICALL UE::Jni::FNativeCalls::AllowJavaBackButtonEvent(JNIEnv * env,jclass clazz,jboolean allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205803"></a>

## FAndroidAffinity::GetLittleCoreMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 15 · prototype

```
uint64 FAndroidAffinity::GetLittleCoreMask()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187900)

<a id="sym-1205804"></a>

## FAndroidAffinity::GetMainGameMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 18 · function

```
const uint64 FAndroidAffinity::GetMainGameMask()
```

AST · строки 18–21

```
20 Возвращает GameThreadMask
```

<a id="sym-1205805"></a>

## FAndroidAffinity::GetRenderingThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 23 · function

```
const uint64 FAndroidAffinity::GetRenderingThreadMask()
```

AST · строки 23–26

```
25 Возвращает RenderingThreadMask
```

<a id="sym-1205806"></a>

## FAndroidAffinity::GetRHIThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 28 · function

```
const uint64 FAndroidAffinity::GetRHIThreadMask()
```

AST · строки 28–31

```
30 Возвращает AllCores
```

<a id="sym-1205807"></a>

## FAndroidAffinity::GetRTHeartBeatMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 33 · function

```
const uint64 FAndroidAffinity::GetRTHeartBeatMask()
```

Возвращает результат GetLittleCoreMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetLittleCoreMask()
```

<a id="sym-1205808"></a>

## FAndroidAffinity::GetPoolThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 38 · function

```
const uint64 FAndroidAffinity::GetPoolThreadMask()
```

AST · строки 38–45

```
40 Ветка препроцессора — #if ANDROID_USE_NICE_VALUE_THREADPRIORITY
41   Возвращает AllCores
42   Ветка препроцессора — #else
43     Возвращает GetLittleCoreMask()
```

<a id="sym-1205809"></a>

## FAndroidAffinity::GetTaskGraphThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 47 · function

```
const uint64 FAndroidAffinity::GetTaskGraphThreadMask()
```

AST · строки 47–50

```
49 Возвращает AllCores
```

<a id="sym-1205810"></a>

## FAndroidAffinity::GetAudioRenderThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 52 · function

```
const uint64 FAndroidAffinity::GetAudioRenderThreadMask()
```

Возвращает результат GetLittleCoreMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GetLittleCoreMask()
```

<a id="sym-1205811"></a>

## FAndroidAffinity::GetTaskGraphBackgroundTaskMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 57 · function

```
const uint64 FAndroidAffinity::GetTaskGraphBackgroundTaskMask()
```

Возвращает результат GetLittleCoreMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GetLittleCoreMask()
```

<a id="sym-1205812"></a>

## FAndroidAffinity::GetTaskGraphHighPriorityTaskMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 62 · function

```
const uint64 FAndroidAffinity::GetTaskGraphHighPriorityTaskMask()
```

AST · строки 62–65

```
64 Возвращает AllCores
```

<a id="sym-1205813"></a>

## FAndroidAffinity::GetAsyncLoadingThreadMask

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 67 · function

```
const uint64 FAndroidAffinity::GetAsyncLoadingThreadMask()
```

AST · строки 67–70

```
69 Возвращает AllCores
```

<a id="sym-1205814"></a>

## FAndroidAffinity::GetRenderingThreadPriority

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 72 · function

```
EThreadPriority FAndroidAffinity::GetRenderingThreadPriority()
```

AST · строки 72–75

```
74 Возвращает TPri_SlightlyBelowNormal
```

<a id="sym-1205815"></a>

## FAndroidAffinity::GetRHIThreadPriority

Source/Runtime/Core/Public/Android/AndroidPlatformAffinity.h, строка 77 · function

```
EThreadPriority FAndroidAffinity::GetRHIThreadPriority()
```

AST · строки 77–80

```
79 Возвращает TPri_Normal
```

<a id="sym-1205816"></a>

## FAndroidCrashContext::FAndroidCrashContext

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 22 · prototype

```
FAndroidCrashContext::FAndroidCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187448)

<a id="sym-1205817"></a>

## FAndroidCrashContext::~FAndroidCrashContext

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 24 · prototype

```
FAndroidCrashContext::~FAndroidCrashContext()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1205818"></a>

## FAndroidCrashContext::InitFromSignal

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 33 · function

```
void FAndroidCrashContext::InitFromSignal(int32 InSignal,siginfo * InInfo,void * InContext,uint32 InCrashingThreadId)
```

AST · строки 33–39

```
35 Записывает в Signal значение InSignal
36 Записывает в CrashingThreadId значение InCrashingThreadId
37 Записывает в Info значение InInfo
38 Записывает в Context значение InContext
```

<a id="sym-1205819"></a>

## FAndroidCrashContext::GetPortableCallStack

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 41 · prototype

```
void FAndroidCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187456)

<a id="sym-1205820"></a>

## FAndroidCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 42 · prototype

```
void FAndroidCrashContext::AddPlatformSpecificProperties() const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187454)

<a id="sym-1205821"></a>

## FAndroidCrashContext::ShouldIncludeInPortableCallStackHash

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 43 · prototype

```
bool FAndroidCrashContext::ShouldIncludeInPortableCallStackHash(const FCrashStackFrame & Frame) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187455)

<a id="sym-1205822"></a>

## FAndroidCrashContext::CaptureCrashInfo

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 45 · prototype

```
void FAndroidCrashContext::CaptureCrashInfo()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187451)

<a id="sym-1205823"></a>

## FAndroidCrashContext::StoreCrashInfo

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 46 · prototype

```
void FAndroidCrashContext::StoreCrashInfo(bool bWriteLog) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187440)

<a id="sym-1205824"></a>

## FAndroidCrashContext::Initialize

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 50 · prototype

```
void FAndroidCrashContext::Initialize()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187447)

<a id="sym-1205825"></a>

## FAndroidCrashContext::GetCurrentReportDirectoryPath

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 52 · function

```
FString FAndroidCrashContext::GetCurrentReportDirectoryPath() const
```

Возвращает результат FString с аргументами ReportDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает FString(ReportDirectory)
```

<a id="sym-1205826"></a>

## FAndroidCrashContext::GetGlobalCrashDirectoryPath

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 55 · prototype

```
const FString FAndroidCrashContext::GetGlobalCrashDirectoryPath()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187435)

Комментарий исходника

```
Returns the main crash directory for this session. This will not be correct for non-fatal reports.
```

<a id="sym-1205827"></a>

## FAndroidCrashContext::GetGlobalCrashDirectoryPath

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 57 · prototype

```
void FAndroidCrashContext::GetGlobalCrashDirectoryPath(char (& DirectoryNameOUT)[CrashReportMaxPathSize])
```

[Разбор связанной реализации](symbols-1188.md#sym-1187436)

Комментарий исходника

```
Fills DirectoryNameOUT with the global crash directory for a fatal crash this session. This will not be correct for non-fatal reports.
```

<a id="sym-1205828"></a>

## FAndroidCrashContext::AddAndroidCrashProperty

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 59 · prototype

```
void FAndroidCrashContext::AddAndroidCrashProperty(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187453)

<a id="sym-1205829"></a>

## FAndroidCrashContext::SetOverrideCallstack

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 61 · prototype

```
void FAndroidCrashContext::SetOverrideCallstack(const FString & OverrideCallstackIN)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187449)

<a id="sym-1205830"></a>

## FAndroidCrashContext::GenerateReportDirectoryName

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 64 · prototype

```
void FAndroidCrashContext::GenerateReportDirectoryName(char (& DirectoryNameOUT)[CrashReportMaxPathSize])
```

[Разбор связанной реализации](symbols-1188.md#sym-1187438)

Комментарий исходника

```
generate an absolute path to a crash report folder.
```

<a id="sym-1205831"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 67 · prototype

```
void FAndroidCrashContext::DumpAllThreadCallstacks(FAsyncThreadBackTrace * BackTrace,int NumThreads) const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187441)

Комментарий исходника

```
expects externally allocated memory for all threads found in FThreadManager + main thread
```

<a id="sym-1205832"></a>

## FAndroidCrashContext::ItoANSI

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 70 · prototype

```
const ANSICHAR * FAndroidCrashContext::ItoANSI(uint64 Val,uint64 Base,uint32 Len=0)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187437)

Комментарий исходника

```
Async-safe ItoA
```

<a id="sym-1205833"></a>

## FAndroidCrashContext::GetPortableCallstack_TEMP

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 73 · function

```
TArray<FCrashStackFrame> & FAndroidCrashContext::GetPortableCallstack_TEMP()
```

Границы Ctags · строки 73–73

```
73 Возвращает CallStack
```

<a id="sym-1205834"></a>

## FAndroidCrashContext::GetCallstackProperty

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 78 · prototype

```
const TCHAR * FAndroidCrashContext::GetCallstackProperty() const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187450)

Комментарий исходника

```
Allow platform implementations to provide a callstack property. Primarily used when non-native code triggers a crash.
```

<a id="sym-1205835"></a>

## FAndroidMemoryWarningContext::FAndroidMemoryWarningContext

Source/Runtime/Core/Public/Android/AndroidPlatformCrashContext.h, строка 91 · function

```
FAndroidMemoryWarningContext::FAndroidMemoryWarningContext()
```

AST · строки 91–91

```
91 Инициализирует — : LastTrimMemoryState(FAndroidPlatformMemory::ETrimValues::Unknown)
91 Пустое тело функции.
```

<a id="sym-1205836"></a>

## IAndroidPlatformFile::FileExists

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 23 · prototype

```
bool IAndroidPlatformFile::FileExists(const TCHAR * Filename,bool bAllowAssets)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205837"></a>

## IAndroidPlatformFile::FileSize

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 24 · prototype

```
int64 IAndroidPlatformFile::FileSize(const TCHAR * Filename,bool bAllowAssets)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205838"></a>

## IAndroidPlatformFile::GetStatData

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 25 · prototype

```
FFileStatData IAndroidPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory,bool bAllowAssets)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205839"></a>

## IAndroidPlatformFile::DirectoryExists

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 26 · prototype

```
bool IAndroidPlatformFile::DirectoryExists(const TCHAR * Directory,bool bAllowAssets)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205840"></a>

## IAndroidPlatformFile::IterateDirectory

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 27 · prototype

```
bool IAndroidPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor,bool bAllowAssets)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205841"></a>

## IAndroidPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 28 · prototype

```
bool IAndroidPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor,bool bAllowAssets)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205842"></a>

## IAndroidPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 37 · prototype

```
IAndroidPlatformFile & IAndroidPlatformFile::GetPlatformPhysical()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187603)

<a id="sym-1205843"></a>

## IAndroidPlatformFile::GetOverrideLogDirectory

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 44 · prototype

```
const FString * IAndroidPlatformFile::GetOverrideLogDirectory()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187604)

Комментарий исходника

```
Get the directory path to write log files to.
This is /temp0 in shipping, or a path inside /data for other configs.
```

<a id="sym-1205844"></a>

## IAndroidPlatformFile::GetAssetManager

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 50 · prototype

```
jobject IAndroidPlatformFile::GetAssetManager()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205845"></a>

## IAndroidPlatformFile::IsAsset

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 57 · prototype

```
bool IAndroidPlatformFile::IsAsset(const TCHAR * Filename)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205846"></a>

## IAndroidPlatformFile::FileStartOffset

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 62 · prototype

```
int64 IAndroidPlatformFile::FileStartOffset(const TCHAR * Filename)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205847"></a>

## IAndroidPlatformFile::FileRootPath

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 67 · prototype

```
FString IAndroidPlatformFile::FileRootPath(const TCHAR * Filename)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1205848"></a>

## IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 69 · prototype

```
FString IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187605)

<a id="sym-1205849"></a>

## IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/Android/AndroidPlatformFile.h, строка 70 · prototype

```
FString IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187606)

<a id="sym-1205850"></a>

## FPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 16 · prototype

```
FGenericPlatformMemoryStats::EMemoryPressureStatus FPlatformMemoryStats::GetMemoryPressureStatus() const
```

[Разбор связанной реализации](symbols-1188.md#sym-1187634)

<a id="sym-1205851"></a>

## FAndroidPlatformMemory::Init

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 28 · prototype

```
void FAndroidPlatformMemory::Init()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187627)

Комментарий исходника

```
~ Begin FGenericPlatformMemory Interface
```

<a id="sym-1205852"></a>

## FAndroidPlatformMemory::GetStats

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 29 · prototype

```
FPlatformMemoryStats FAndroidPlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187633)

<a id="sym-1205853"></a>

## FAndroidPlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 30 · prototype

```
uint64 FAndroidPlatformMemory::GetMemoryUsedFast()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187636)

<a id="sym-1205854"></a>

## FAndroidPlatformMemory::GetConstants

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 31 · prototype

```
const FPlatformMemoryConstants & FAndroidPlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187638)

<a id="sym-1205855"></a>

## FAndroidPlatformMemory::GetMemorySizeBucket

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 32 · prototype

```
EPlatformMemorySizeBucket FAndroidPlatformMemory::GetMemorySizeBucket()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187639)

<a id="sym-1205856"></a>

## FAndroidPlatformMemory::BaseAllocator

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 33 · prototype

```
FMalloc * FAndroidPlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187640)

<a id="sym-1205857"></a>

## FAndroidPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 34 · prototype

```
void * FAndroidPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187641)

<a id="sym-1205858"></a>

## FAndroidPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 35 · prototype

```
void FAndroidPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187642)

<a id="sym-1205859"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 41 · function

```
FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1205860"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 45 · function

```
FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(void * InPtr,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 45–48

```
46 Инициализирует — : FBasicVirtualMemoryBlock(InPtr, InVMSizeDivVirtualSizeAlignment)
47 Пустое тело функции.
```

<a id="sym-1205861"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 49 · prototype

```
FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1205862"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::operator =

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 50 · prototype

```
FPlatformVirtualMemoryBlock & FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::operator =(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1205863"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 52 · prototype

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187647)

<a id="sym-1205864"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 53 · prototype

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187648)

<a id="sym-1205865"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 54 · prototype

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187646)

<a id="sym-1205866"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 56 · function

```
UE_FORCEINLINE_HINT void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 56–59

```
58 Вызывает Commit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1205867"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 61 · function

```
UE_FORCEINLINE_HINT void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 61–64

```
63 Вызывает Decommit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1205868"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 66 · function

```
UE_FORCEINLINE_HINT void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit()
```

AST · строки 66–69

```
68 Вызывает Commit(0, GetActualSize())
```

<a id="sym-1205869"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 71 · function

```
UE_FORCEINLINE_HINT void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit()
```

AST · строки 71–74

```
73 Вызывает Decommit(0, GetActualSize())
```

<a id="sym-1205870"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 76 · function

```
UE_FORCEINLINE_HINT size_t FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize() const
```

AST · строки 76–79

```
78 Возвращает VMSizeDivVirtualSizeAlignment * GetVirtualSizeAlignment()
```

<a id="sym-1205871"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 81 · prototype

```
FPlatformVirtualMemoryBlock FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t Size,size_t InAlignment=FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment ())
```

[Разбор связанной реализации](symbols-1188.md#sym-1187645)

<a id="sym-1205872"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 82 · prototype

```
size_t FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187644)

<a id="sym-1205873"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 83 · prototype

```
size_t FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187643)

<a id="sym-1205874"></a>

## FAndroidPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 86 · prototype

```
bool FAndroidPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187651)

<a id="sym-1205875"></a>

## FAndroidPlatformMemory::UpdateOSMemoryStatus

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 103 · prototype

```
void FAndroidPlatformMemory::UpdateOSMemoryStatus(EOSMemoryStatusCategory OSMemoryStatusCategory,int value)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187637)

<a id="sym-1205876"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStart

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 105 · prototype

```
void FAndroidPlatformMemory::AndroidMemoryProbeStart()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187652) · [вариант 2](symbols-1188.md#sym-1187656)

Употребления имени в той же области · [строка 619](symbols-1188.md#sym-1187695)

<a id="sym-1205877"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStop

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 106 · prototype

```
void FAndroidPlatformMemory::AndroidMemoryProbeStop()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187654) · [вариант 2](symbols-1188.md#sym-1187657)

Употребления имени в той же области · [строка 631](symbols-1188.md#sym-1187697)

<a id="sym-1205878"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeTick

Source/Runtime/Core/Public/Android/AndroidPlatformMemory.h, строка 107 · prototype

```
void FAndroidPlatformMemory::AndroidMemoryProbeTick()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187655) · [вариант 2](symbols-1188.md#sym-1187658)

<a id="sym-1205879"></a>

## FAndroidMisc::RequestExit

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 43 · prototype

```
void FAndroidMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187677)

<a id="sym-1205880"></a>

## FAndroidMisc::RestartApplication

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 44 · prototype

```
bool FAndroidMisc::RestartApplication()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187679)

<a id="sym-1205881"></a>

## FAndroidMisc::LocalPrint

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 45 · prototype

```
void FAndroidMisc::LocalPrint(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187680)

<a id="sym-1205882"></a>

## FAndroidMisc::IsLocalPrintThreadSafe

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 46 · function

```
bool FAndroidMisc::IsLocalPrintThreadSafe()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1205883"></a>

## FAndroidMisc::PlatformPreInit

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 47 · prototype

```
void FAndroidMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187683)

<a id="sym-1205884"></a>

## FAndroidMisc::PlatformInit

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 48 · prototype

```
void FAndroidMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187695)

<a id="sym-1205885"></a>

## FAndroidMisc::PlatformTearDown

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 49 · prototype

```
void FAndroidMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187697)

<a id="sym-1205886"></a>

## FAndroidMisc::PlatformHandleSplashScreen

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 50 · prototype

```
void FAndroidMisc::PlatformHandleSplashScreen(bool ShowSplashScreen)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187700)

<a id="sym-1205887"></a>

## FAndroidMisc::GetDeviceOrientation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 51 · function

```
EDeviceScreenOrientation FAndroidMisc::GetDeviceOrientation()
```

AST · строки 51–51

```
51 Возвращает DeviceOrientation
```

<a id="sym-1205888"></a>

## FAndroidMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 52 · prototype

```
void FAndroidMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187865)

<a id="sym-1205889"></a>

## FAndroidMisc::SetCellularPreference

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 55 · prototype

```
void FAndroidMisc::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187863)

Комментарий исходника

```
Change this to an Enum with Always allow, allow and deny
```

<a id="sym-1205890"></a>

## FAndroidMisc::GetCellularPreference

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 56 · prototype

```
int32 FAndroidMisc::GetCellularPreference()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187864)

<a id="sym-1205891"></a>

## FAndroidMisc::GetMaxPathLength

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 58 · function

```
UE_FORCEINLINE_HINT int32 FAndroidMisc::GetMaxPathLength()
```

AST · строки 58–61

```
60 Возвращает ANDROID_MAX_PATH
```

<a id="sym-1205892"></a>

## FAndroidMisc::GetEnvironmentVariable

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 63 · prototype

```
FString FAndroidMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187701)

<a id="sym-1205893"></a>

## FAndroidMisc::GetSystemErrorMessage

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 64 · prototype

```
const TCHAR * FAndroidMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187702)

<a id="sym-1205894"></a>

## FAndroidMisc::GetLastError

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 65 · prototype

```
uint32 FAndroidMisc::GetLastError()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187703)

<a id="sym-1205895"></a>

## FAndroidMisc::MessageBoxExt

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 66 · prototype

```
EAppReturnType::Type FAndroidMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187704)

<a id="sym-1205896"></a>

## FAndroidMisc::UseRenderThread

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 67 · prototype

```
bool FAndroidMisc::UseRenderThread()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187713)

<a id="sym-1205897"></a>

## FAndroidMisc::HasPlatformFeature

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 68 · prototype

```
bool FAndroidMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187705)

<a id="sym-1205898"></a>

## FAndroidMisc::SupportsES30

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 69 · prototype

```
bool FAndroidMisc::SupportsES30()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205899"></a>

## FAndroidMisc::SetStoredValue

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 70 · prototype

```
bool FAndroidMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187707)

<a id="sym-1205900"></a>

## FAndroidMisc::GetStoredValue

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 71 · prototype

```
bool FAndroidMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187708)

<a id="sym-1205901"></a>

## FAndroidMisc::DeleteStoredValue

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 72 · prototype

```
bool FAndroidMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187709)

<a id="sym-1205902"></a>

## FAndroidMisc::DeleteStoredSection

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 73 · prototype

```
bool FAndroidMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187710)

<a id="sym-1205903"></a>

## FAndroidMisc::GetBillingConfigCountryCode

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 75 · prototype

```
FString FAndroidMisc::GetBillingConfigCountryCode()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187711)

<a id="sym-1205904"></a>

## FAndroidMisc::GetIsAlternativeBillingOnlyAvailable

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 76 · prototype

```
bool FAndroidMisc::GetIsAlternativeBillingOnlyAvailable()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187712)

<a id="sym-1205905"></a>

## FAndroidMisc::AllowThreadHeartBeat

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 80 · prototype

```
bool FAndroidMisc::AllowThreadHeartBeat()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187807)

<a id="sym-1205906"></a>

## FAndroidMisc::GetCPUState

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 107 · prototype

```
FCPUState & FAndroidMisc::GetCPUState()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187716)

<a id="sym-1205907"></a>

## FAndroidMisc::NumberOfCores

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 108 · prototype

```
int32 FAndroidMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187714)

<a id="sym-1205908"></a>

## FAndroidMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 109 · prototype

```
int32 FAndroidMisc::NumberOfCoresIncludingHyperthreads()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187715)

<a id="sym-1205909"></a>

## FAndroidMisc::SupportsLocalCaching

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 110 · prototype

```
bool FAndroidMisc::SupportsLocalCaching()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187717)

<a id="sym-1205910"></a>

## FAndroidMisc::CreateGuid

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 111 · prototype

```
void FAndroidMisc::CreateGuid(struct FGuid & Result)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187719)

<a id="sym-1205911"></a>

## FAndroidMisc::SetCrashHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 112 · prototype

```
void FAndroidMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

[Разбор связанной реализации](symbols-1188.md#sym-1187742)

<a id="sym-1205912"></a>

## FAndroidMisc::GetValidTargetPlatforms

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 114 · prototype

```
void FAndroidMisc::GetValidTargetPlatforms(class TArray<class FString> & TargetPlatformNames)
```

Комментарий исходника

```
NOTE: THIS FUNCTION IS DEFINED IN ANDROIDOPENGL.CPP
```

<a id="sym-1205913"></a>

## FAndroidMisc::GetUseVirtualJoysticks

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 115 · prototype

```
bool FAndroidMisc::GetUseVirtualJoysticks()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187743)

<a id="sym-1205914"></a>

## FAndroidMisc::SupportsTouchInput

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 116 · prototype

```
bool FAndroidMisc::SupportsTouchInput()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187744)

<a id="sym-1205915"></a>

## FAndroidMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 117 · prototype

```
const TCHAR * FAndroidMisc::GetDefaultDeviceProfileName()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187745)

<a id="sym-1205916"></a>

## FAndroidMisc::GetVolumeButtonsHandledBySystem

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 118 · prototype

```
bool FAndroidMisc::GetVolumeButtonsHandledBySystem()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187781)

<a id="sym-1205917"></a>

## FAndroidMisc::SetVolumeButtonsHandledBySystem

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 119 · prototype

```
void FAndroidMisc::SetVolumeButtonsHandledBySystem(bool enabled)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187782)

<a id="sym-1205918"></a>

## FAndroidMisc::GetVolumeState

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 121 · prototype

```
int FAndroidMisc::GetVolumeState(double * OutTimeOfChangeInSec=nullptr)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187817)

Комментарий исходника

```
Returns current volume, 0-15
```

<a id="sym-1205919"></a>

## FAndroidMisc::GetDeviceVolume

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 123 · prototype

```
int32 FAndroidMisc::GetDeviceVolume()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187818)

<a id="sym-1205920"></a>

## FAndroidMisc::GamePersistentDownloadDir

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 126 · prototype

```
const TCHAR * FAndroidMisc::GamePersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187819)

<a id="sym-1205921"></a>

## FAndroidMisc::GetLoginId

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 127 · prototype

```
FString FAndroidMisc::GetLoginId()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187820)

<a id="sym-1205922"></a>

## FAndroidMisc::GetDeviceId

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 130 · prototype

```
FString FAndroidMisc::GetDeviceId()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187821)

<a id="sym-1205923"></a>

## FAndroidMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 131 · prototype

```
FString FAndroidMisc::GetUniqueAdvertisingId()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187822)

<a id="sym-1205924"></a>

## FAndroidMisc::GetCPUVendor

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 133 · prototype

```
FString FAndroidMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187842)

<a id="sym-1205925"></a>

## FAndroidMisc::GetCPUBrand

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 134 · prototype

```
FString FAndroidMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187843)

<a id="sym-1205926"></a>

## FAndroidMisc::GetCPUChipset

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 135 · prototype

```
FString FAndroidMisc::GetCPUChipset()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187844)

<a id="sym-1205927"></a>

## FAndroidMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 136 · prototype

```
FString FAndroidMisc::GetPrimaryGPUBrand()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187845)

<a id="sym-1205928"></a>

## FAndroidMisc::GetOSVersions

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 137 · prototype

```
void FAndroidMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187846)

<a id="sym-1205929"></a>

## FAndroidMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 138 · prototype

```
bool FAndroidMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187848)

<a id="sym-1205930"></a>

## FAndroidMisc::GetBatteryState

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 155 · prototype

```
FBatteryState FAndroidMisc::GetBatteryState()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187823)

<a id="sym-1205931"></a>

## FAndroidMisc::GetBatteryLevel

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 156 · prototype

```
int FAndroidMisc::GetBatteryLevel()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187824)

<a id="sym-1205932"></a>

## FAndroidMisc::IsRunningOnBattery

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 157 · prototype

```
bool FAndroidMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187825)

<a id="sym-1205933"></a>

## FAndroidMisc::IsInLowPowerMode

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 158 · prototype

```
bool FAndroidMisc::IsInLowPowerMode()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187826)

<a id="sym-1205934"></a>

## FAndroidMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 159 · prototype

```
float FAndroidMisc::GetDeviceTemperatureLevel()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187827)

<a id="sym-1205935"></a>

## FAndroidMisc::GetDeviceTemperature

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 160 · prototype

```
float FAndroidMisc::GetDeviceTemperature()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187828)

<a id="sym-1205936"></a>

## FAndroidMisc::GetDeviceThermalState

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 161 · prototype

```
EDeviceThermalState FAndroidMisc::GetDeviceThermalState()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187829)

<a id="sym-1205937"></a>

## FAndroidMisc::AreHeadPhonesPluggedIn

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 162 · prototype

```
bool FAndroidMisc::AreHeadPhonesPluggedIn()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187830)

<a id="sym-1205938"></a>

## FAndroidMisc::GetNetworkConnectionType

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 163 · prototype

```
ENetworkConnectionType FAndroidMisc::GetNetworkConnectionType()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187832)

<a id="sym-1205939"></a>

## FAndroidMisc::HasActiveWiFiConnection

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 165 · prototype

```
bool FAndroidMisc::HasActiveWiFiConnection()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187833)

<a id="sym-1205940"></a>

## FAndroidMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 168 · prototype

```
void FAndroidMisc::RegisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187750)

<a id="sym-1205941"></a>

## FAndroidMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 169 · prototype

```
void FAndroidMisc::UnregisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187751)

<a id="sym-1205942"></a>

## FAndroidMisc::IsAllowedRemoteNotifications

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 170 · prototype

```
bool FAndroidMisc::IsAllowedRemoteNotifications()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187752)

<a id="sym-1205943"></a>

## FAndroidMisc::RegisterAudioFocusChangedEventListener

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 172 · prototype

```
FDelegateHandle FAndroidMisc::RegisterAudioFocusChangedEventListener(const FOnAudioFocusChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187753)

<a id="sym-1205944"></a>

## FAndroidMisc::UnregisterAudioFocusChangedEventListener

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 173 · prototype

```
void FAndroidMisc::UnregisterAudioFocusChangedEventListener(const FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187754)

<a id="sym-1205945"></a>

## FAndroidMisc::HandleNewIntentUri

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 175 · prototype

```
void FAndroidMisc::HandleNewIntentUri(const FString & IntentUri)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187760)

<a id="sym-1205946"></a>

## FAndroidMisc::GetPendingActivationProtocol

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 176 · prototype

```
FString FAndroidMisc::GetPendingActivationProtocol()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187759)

<a id="sym-1205947"></a>

## FAndroidMisc::GetSystemFontBytes

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 179 · prototype

```
TArray<uint8> FAndroidMisc::GetSystemFontBytes()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187762)

Комментарий исходника

```
@return Memory representing a true type or open type font provided by the platform as a default font for unreal to consume; empty array if the default font failed to load.
```

<a id="sym-1205948"></a>

## FAndroidMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 181 · prototype

```
IPlatformChunkInstall * FAndroidMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187763)

<a id="sym-1205949"></a>

## FAndroidMisc::PrepareMobileHaptics

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 183 · prototype

```
void FAndroidMisc::PrepareMobileHaptics(EMobileHapticsType Type)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187764)

<a id="sym-1205950"></a>

## FAndroidMisc::TriggerMobileHaptics

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 184 · prototype

```
void FAndroidMisc::TriggerMobileHaptics()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187765)

<a id="sym-1205951"></a>

## FAndroidMisc::ReleaseMobileHaptics

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 185 · prototype

```
void FAndroidMisc::ReleaseMobileHaptics()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187766)

<a id="sym-1205952"></a>

## FAndroidMisc::ShareURL

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 186 · prototype

```
void FAndroidMisc::ShareURL(const FString & URL,const FText & Description,int32 LocationHintX,int32 LocationHintY)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187767)

<a id="sym-1205953"></a>

## FAndroidMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 188 · prototype

```
FString FAndroidMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187768)

<a id="sym-1205954"></a>

## FAndroidMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 189 · prototype

```
bool FAndroidMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187769)

<a id="sym-1205955"></a>

## FAndroidMisc::SetVersionInfo

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 192 · prototype

```
void FAndroidMisc::SetVersionInfo(FString AndroidVersion,int32 InTargetSDKVersion,FString DeviceMake,FString DeviceModel,FString DeviceBuildNumber,FString OSLanguage,FString ProductName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187770)

Комментарий исходника

```
ANDROID ONLY:
```

<a id="sym-1205956"></a>

## FAndroidMisc::GetAndroidVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 193 · prototype

```
const FString FAndroidMisc::GetAndroidVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187771)

<a id="sym-1205957"></a>

## FAndroidMisc::GetAndroidMajorVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 194 · prototype

```
int32 FAndroidMisc::GetAndroidMajorVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187772)

<a id="sym-1205958"></a>

## FAndroidMisc::GetTargetSDKVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 195 · prototype

```
int32 FAndroidMisc::GetTargetSDKVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187773)

<a id="sym-1205959"></a>

## FAndroidMisc::GetDeviceMake

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 196 · prototype

```
const FString FAndroidMisc::GetDeviceMake()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187774)

<a id="sym-1205960"></a>

## FAndroidMisc::GetDeviceModel

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 197 · prototype

```
const FString FAndroidMisc::GetDeviceModel()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187775)

<a id="sym-1205961"></a>

## FAndroidMisc::GetOSLanguage

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 198 · prototype

```
const FString FAndroidMisc::GetOSLanguage()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187777)

<a id="sym-1205962"></a>

## FAndroidMisc::GetProductName

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 199 · prototype

```
const FString FAndroidMisc::GetProductName()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187778)

<a id="sym-1205963"></a>

## FAndroidMisc::GetDeviceBuildNumber

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 200 · prototype

```
const FString FAndroidMisc::GetDeviceBuildNumber()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187776)

<a id="sym-1205964"></a>

## FAndroidMisc::GetProjectVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 201 · prototype

```
const FString FAndroidMisc::GetProjectVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187779)

<a id="sym-1205965"></a>

## FAndroidMisc::GetDefaultLocale

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 202 · prototype

```
FString FAndroidMisc::GetDefaultLocale()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187780)

<a id="sym-1205966"></a>

## FAndroidMisc::GetGPUFamily

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 203 · prototype

```
FString FAndroidMisc::GetGPUFamily()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3236](symbols-1188.md#sym-1187845)

<a id="sym-1205967"></a>

## FAndroidMisc::GetGLVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 204 · prototype

```
FString FAndroidMisc::GetGLVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205968"></a>

## FAndroidMisc::SupportsFloatingPointRenderTargets

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 205 · prototype

```
bool FAndroidMisc::SupportsFloatingPointRenderTargets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205969"></a>

## FAndroidMisc::SupportsShaderFramebufferFetch

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 206 · prototype

```
bool FAndroidMisc::SupportsShaderFramebufferFetch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205970"></a>

## FAndroidMisc::SupportsShaderIOBlocks

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 207 · prototype

```
bool FAndroidMisc::SupportsShaderIOBlocks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205971"></a>

## FAndroidMisc::GetAndroidBuildVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 209 · prototype

```
int FAndroidMisc::GetAndroidBuildVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1205972"></a>

## FAndroidMisc::IsSupportedAndroidDevice

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 211 · prototype

```
bool FAndroidMisc::IsSupportedAndroidDevice()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187785) · [вариант 2](symbols-1188.md#sym-1187786)

<a id="sym-1205973"></a>

## FAndroidMisc::SetForceUnsupported

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 212 · prototype

```
void FAndroidMisc::SetForceUnsupported(bool bInOverride)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187784)

<a id="sym-1205974"></a>

## FAndroidMisc::GetConfigRuleVars

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 214 · prototype

```
const TMap<FString,FString> & FAndroidMisc::GetConfigRuleVars()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187798)

<a id="sym-1205975"></a>

## FAndroidMisc::GetConfigRulesVariableAsUtf8

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 217 · prototype

```
const FUtf8StringView FAndroidMisc::GetConfigRulesVariableAsUtf8(const FUtf8StringView Key)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187806)

Комментарий исходника

```
return UTF8 versions of the configrules
```

<a id="sym-1205976"></a>

## FAndroidMisc::HasVulkanDriverSupport

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 222 · prototype

```
bool FAndroidMisc::HasVulkanDriverSupport()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187788)

Комментарий исходника

```
HasVulkanDriverSupport
@return true if this Android device supports a Vulkan API Unreal could use
```

<a id="sym-1205977"></a>

## FAndroidMisc::IsVulkanAvailable

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 228 · prototype

```
bool FAndroidMisc::IsVulkanAvailable()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187791)

Комментарий исходника

```
IsVulkanAvailable
@return	true if there is driver support, we have an RHI, we are packaged with Vulkan support,
		and not we are not forcing GLES with a command line switch
```

<a id="sym-1205978"></a>

## FAndroidMisc::IsDesktopVulkanAvailable

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 229 · prototype

```
bool FAndroidMisc::IsDesktopVulkanAvailable()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187790)

<a id="sym-1205979"></a>

## FAndroidMisc::ShouldUseVulkan

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 234 · prototype

```
bool FAndroidMisc::ShouldUseVulkan()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187792)

Комментарий исходника

```
ShouldUseVulkan
@return true if Vulkan is available, and not disabled by device profile cvar
```

<a id="sym-1205980"></a>

## FAndroidMisc::ShouldUseDesktopVulkan

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 235 · prototype

```
bool FAndroidMisc::ShouldUseDesktopVulkan()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187793)

<a id="sym-1205981"></a>

## FAndroidMisc::GetVulkanVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 236 · prototype

```
FString FAndroidMisc::GetVulkanVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187794)

<a id="sym-1205982"></a>

## FAndroidMisc::GetVKQualityRecommendation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 237 · prototype

```
FString FAndroidMisc::GetVKQualityRecommendation()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187796)

<a id="sym-1205983"></a>

## FAndroidMisc::GetVulkanDeviceNameString

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 238 · prototype

```
FString FAndroidMisc::GetVulkanDeviceNameString()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187795)

<a id="sym-1205984"></a>

## FAndroidMisc::IsExternalMemoryAndroidHardwareBufferExtensionLoaded

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 240 · prototype

```
bool FAndroidMisc::IsExternalMemoryAndroidHardwareBufferExtensionLoaded()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187797)

<a id="sym-1205985"></a>

## FAndroidMisc::GetOnReInitWindowCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 242 · prototype

```
ReInitWindowCallbackType FAndroidMisc::GetOnReInitWindowCallback()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187836)

<a id="sym-1205986"></a>

## FAndroidMisc::SetOnReInitWindowCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 243 · prototype

```
void FAndroidMisc::SetOnReInitWindowCallback(ReInitWindowCallbackType InOnReInitWindowCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205987"></a>

## FAndroidMisc::GetOnReleaseWindowCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 245 · prototype

```
ReleaseWindowCallbackType FAndroidMisc::GetOnReleaseWindowCallback()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187838)

<a id="sym-1205988"></a>

## FAndroidMisc::SetOnReleaseWindowCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 246 · prototype

```
void FAndroidMisc::SetOnReleaseWindowCallback(ReleaseWindowCallbackType InOnReleaseWindowCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205989"></a>

## FAndroidMisc::GetOSVersion

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 247 · prototype

```
FString FAndroidMisc::GetOSVersion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187847)

<a id="sym-1205990"></a>

## FAndroidMisc::GetOverrideResolution

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 248 · function

```
bool FAndroidMisc::GetOverrideResolution(int32 & ResX,int32 & ResY)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-1205991"></a>

## FAndroidMisc::GetOnPauseCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 250 · prototype

```
OnPauseCallBackType FAndroidMisc::GetOnPauseCallback()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187840)

<a id="sym-1205992"></a>

## FAndroidMisc::SetOnPauseCallback

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 251 · prototype

```
void FAndroidMisc::SetOnPauseCallback(OnPauseCallBackType InOnPauseCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1205993"></a>

## FAndroidMisc::TriggerCrashHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 252 · prototype

```
void FAndroidMisc::TriggerCrashHandler(ECrashContextType InType,const TCHAR * InErrorMessage,const TCHAR * OverrideCallstack=nullptr)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187741)

<a id="sym-1205994"></a>

## FAndroidMisc::GetFatalSignalMessage

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 255 · prototype

```
FString FAndroidMisc::GetFatalSignalMessage(int Signal,siginfo * Info)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187729)

Комментарий исходника

```
To help track down issues with failing crash handler.
```

<a id="sym-1205995"></a>

## FAndroidMisc::OverrideFatalSignalHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 256 · prototype

```
void FAndroidMisc::OverrideFatalSignalHandler(void (* FatalSignalHandlerOverrideFunc)(int Signal,struct siginfo * Info,void * Context,uint32 CrashingThreadId))
```

[Разбор связанной реализации](symbols-1188.md#sym-1187730)

<a id="sym-1205996"></a>

## FAndroidMisc::IsInSignalHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 259 · prototype

```
bool FAndroidMisc::IsInSignalHandler()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187740)

<a id="sym-1205997"></a>

## FAndroidMisc::IsDebuggerPresent

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 262 · prototype

```
bool FAndroidMisc::IsDebuggerPresent()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187812)

<a id="sym-1205998"></a>

## FAndroidMisc::MemoryBarrier

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 265 · function

```
UE_FORCEINLINE_HINT void FAndroidMisc::MemoryBarrier()
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает __sync_synchronize()
```

<a id="sym-1205999"></a>

## FAndroidMisc::UseNewWindowBehavior

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 272 · prototype

```
bool FAndroidMisc::UseNewWindowBehavior()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187811)

Комментарий исходника

```
If this true the RHI will not be blocked while the app is in the background. Instead the RHI will detach the window and any further draw operations will be made to an offscreen surface.
false, standard blocking background behavior will be used...
```

<a id="sym-1206000"></a>

## FAndroidMisc::BeginNamedEvent

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 276 · prototype

```
void FAndroidMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187814)

Комментарий исходника

```
Override to add Android features when stats are on, otherwise use version on FGenericPlatformMisc.
```

