# Записи 1991001–1992000

[По модулям](README.md) · [Предыдущий том](symbols-1991.md) · [Следующий том](symbols-1993.md)

<a id="sym-1991001"></a>

## base::MemoryPressureListener::NotifyMemoryPressure

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 93 · prototype

```
void base::MemoryPressureListener::NotifyMemoryPressure(MemoryPressureLevel memory_pressure_level)
```

Комментарий исходника

```
Intended for use by the platform specific implementation.
```

<a id="sym-1991002"></a>

## base::MemoryPressureListener::AreNotificationsSuppressed

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 98 · prototype

```
bool base::MemoryPressureListener::AreNotificationsSuppressed()
```

Комментарий исходника

```
These methods should not be used anywhere else but in memory measurement
code, where they are intended to maintain stable conditions across
measurements.
```

<a id="sym-1991003"></a>

## base::MemoryPressureListener::SetNotificationsSuppressed

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 99 · prototype

```
void base::MemoryPressureListener::SetNotificationsSuppressed(bool suppressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991004"></a>

## base::MemoryPressureListener::SimulatePressureNotification

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 100 · prototype

```
void base::MemoryPressureListener::SimulatePressureNotification(MemoryPressureLevel memory_pressure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991005"></a>

## base::MemoryPressureListener::Notify

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 103 · prototype

```
void base::MemoryPressureListener::Notify(MemoryPressureLevel memory_pressure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991006"></a>

## base::MemoryPressureListener::SyncNotify

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 104 · prototype

```
void base::MemoryPressureListener::SyncNotify(MemoryPressureLevel memory_pressure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991007"></a>

## base::MemoryPressureListener::DoNotifyMemoryPressure

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 107 · prototype

```
void base::MemoryPressureListener::DoNotifyMemoryPressure(MemoryPressureLevel memory_pressure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991008"></a>

## base::MemoryPressureMonitor::MemoryPressureMonitor

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 30 · prototype

```
base::MemoryPressureMonitor::MemoryPressureMonitor(const MemoryPressureMonitor &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991009"></a>

## base::MemoryPressureMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 31 · prototype

```
MemoryPressureMonitor & base::MemoryPressureMonitor::operator =(const MemoryPressureMonitor &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991010"></a>

## base::MemoryPressureMonitor::~MemoryPressureMonitor

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 33 · prototype

```
base::MemoryPressureMonitor::~MemoryPressureMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991011"></a>

## base::MemoryPressureMonitor::Get

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 36 · prototype

```
MemoryPressureMonitor * base::MemoryPressureMonitor::Get()
```

Комментарий исходника

```
Return the singleton MemoryPressureMonitor.
```

<a id="sym-1991012"></a>

## base::MemoryPressureMonitor::GetCurrentPressureLevel

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 39 · prototype

```
MemoryPressureLevel base::MemoryPressureMonitor::GetCurrentPressureLevel() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991013"></a>

## base::MemoryPressureMonitor::SetDispatchCallback

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 43 · prototype

```
void base::MemoryPressureMonitor::SetDispatchCallback(const DispatchCallback & callback)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991014"></a>

## base::MemoryPressureMonitor::MemoryPressureMonitor

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_monitor.h, строка 46 · prototype

```
base::MemoryPressureMonitor::MemoryPressureMonitor()
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается MemoryPressureMonitor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991015"></a>

## base::internal::NonScannableAllocatorImpl::Instance

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 39 · prototype

```
NonScannableAllocatorImpl & base::internal::NonScannableAllocatorImpl::Instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991016"></a>

## base::internal::NonScannableAllocatorImpl::NonScannableAllocatorImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 41 · prototype

```
base::internal::NonScannableAllocatorImpl::NonScannableAllocatorImpl(const NonScannableAllocatorImpl &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991017"></a>

## base::internal::NonScannableAllocatorImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 42 · prototype

```
NonScannableAllocatorImpl & base::internal::NonScannableAllocatorImpl::operator =(const NonScannableAllocatorImpl &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991018"></a>

## base::internal::NonScannableAllocatorImpl::Alloc

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 45 · prototype

```
void * base::internal::NonScannableAllocatorImpl::Alloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991019"></a>

## base::internal::NonScannableAllocatorImpl::Free

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 46 · prototype

```
void base::internal::NonScannableAllocatorImpl::Free(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991020"></a>

## base::internal::NonScannableAllocatorImpl::root

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 50 · function

```
partition_alloc::ThreadSafePartitionRoot * base::internal::NonScannableAllocatorImpl::root()
```

AST · строки 50–58

```
51 Ветка препроцессора — #if BUILDFLAG(STARSCAN)
52   Если (!allocator_.get())
53     Возвращает nullptr
54   Возвращает allocator_->root()
55   Ветка препроцессора — #else
56     Возвращает nullptr
```

<a id="sym-1991021"></a>

## base::internal::NonScannableAllocatorImpl::NotifyPCScanEnabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 60 · prototype

```
void base::internal::NonScannableAllocatorImpl::NotifyPCScanEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991022"></a>

## base::internal::NonScannableAllocatorImpl::NonScannableAllocatorImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 66 · prototype

```
base::internal::NonScannableAllocatorImpl::NonScannableAllocatorImpl()
```

Вхождение вызова · строки 66–66

```
66 В теле другой функции вызывается NonScannableAllocatorImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991023"></a>

## base::internal::NonScannableAllocatorImpl::~NonScannableAllocatorImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 67 · prototype

```
base::internal::NonScannableAllocatorImpl::~NonScannableAllocatorImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991024"></a>

## base::AllocNonScannable

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 87 · prototype

```
BASE_EXPORT void * base::AllocNonScannable(size_t size)
```

Комментарий исходника

```
Allocate/free non-scannable, but still quarantinable memory.
```

<a id="sym-1991025"></a>

## base::FreeNonScannable

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 88 · prototype

```
BASE_EXPORT void base::FreeNonScannable(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991026"></a>

## base::AllocNonQuarantinable

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 95 · prototype

```
BASE_EXPORT void * base::AllocNonQuarantinable(size_t size)
```

Комментарий исходника

```
Allocate/free non-scannable and non-quarantinable memory. These functions
behave as normal, *Scan-unaware allocation functions. This can be useful for
allocations that are guaranteed to be safe by the user, i.e. allocations that
cannot be referenced from outside and cannot contain dangling references
themselves.
```

<a id="sym-1991027"></a>

## base::FreeNonQuarantinable

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 96 · prototype

```
BASE_EXPORT void base::FreeNonQuarantinable(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991028"></a>

## base::NonScannableDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 100 · function

```
void base::NonScannableDeleter::operator ()(void * ptr) const
```

Передаёт управление FreeNonScannable с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает FreeNonScannable(ptr)
```

<a id="sym-1991029"></a>

## base::NonQuarantinableDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/nonscannable_memory.h, строка 103 · function

```
void base::NonQuarantinableDeleter::operator ()(void * ptr) const
```

Передаёт управление FreeNonQuarantinable с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает FreeNonQuarantinable(ptr)
```

<a id="sym-1991030"></a>

## base::GetPageSize

Source/ThirdParty/WebRTC/5414/Include/base/memory/page_size.h, строка 18 · prototype

```
BASE_EXPORT size_t base::GetPageSize()
```

Комментарий исходника

```
Returns the number of bytes in a memory page. Do not use this to compute
the number of pages in a block of memory for calling mincore(). On some
platforms, e.g. iOS, mincore() uses a different page size from what is
returned by GetPageSize().
```

<a id="sym-1991031"></a>

## base::subtle::ScopedFDPair::ScopedFDPair

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 38 · prototype

```
base::subtle::ScopedFDPair::ScopedFDPair()
```

Вхождение вызова · строки 38–38

```
38 В теле другой функции вызывается ScopedFDPair(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991032"></a>

## base::subtle::ScopedFDPair::ScopedFDPair

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 39 · prototype

```
base::subtle::ScopedFDPair::ScopedFDPair(ScopedFD in_fd,ScopedFD in_readonly_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991033"></a>

## base::subtle::ScopedFDPair::ScopedFDPair

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 40 · prototype

```
base::subtle::ScopedFDPair::ScopedFDPair(ScopedFDPair &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991034"></a>

## base::subtle::ScopedFDPair::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 41 · prototype

```
ScopedFDPair & base::subtle::ScopedFDPair::operator =(ScopedFDPair &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991035"></a>

## base::subtle::ScopedFDPair::~ScopedFDPair

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 42 · prototype

```
base::subtle::ScopedFDPair::~ScopedFDPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991036"></a>

## base::subtle::ScopedFDPair::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_handle.h, строка 44 · prototype

```
FDPair base::subtle::ScopedFDPair::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991037"></a>

## base::PlatformSharedMemoryMapper::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_mapper.h, строка 18 · prototype

```
absl::optional<span<uint8_t>> base::PlatformSharedMemoryMapper::Map(subtle::PlatformSharedMemoryHandle handle,bool write_allowed,uint64_t offset,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991038"></a>

## base::PlatformSharedMemoryMapper::Unmap

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_mapper.h, строка 23 · prototype

```
void base::PlatformSharedMemoryMapper::Unmap(span<uint8_t> mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991039"></a>

## base::subtle::PlatformSharedMemoryRegion::ExecutableRegion::CreateFD

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 100 · prototype

```
ScopedFD base::subtle::PlatformSharedMemoryRegion::ExecutableRegion::CreateFD(size_t size)
```

Комментарий исходника

```
Creates a new shared memory region the unsafe mode (writable and not and
convertible to read-only), and in addition marked executable. A ScopedFD
to this region is returned. Any any mapping will have to be done
manually, including setting executable permissions if necessary

This is only used to support sandbox_ipc_linux.cc, and should not be used
anywhere else in chrome. This is restricted via AllowCreateExecutable.
TODO(crbug.com/982879): remove this when NaCl is unshipped.

Returns an invalid ScopedFD if the call fails.
```

<a id="sym-1991040"></a>

## base::subtle::PlatformSharedMemoryRegion::CreateWritable

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 113 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::CreateWritable(size_t size)
```

Комментарий исходника

```
Creates a new PlatformSharedMemoryRegion with corresponding mode and size.
Creating in kReadOnly mode isn't supported because then there will be no
way to modify memory content.
```

<a id="sym-1991041"></a>

## base::subtle::PlatformSharedMemoryRegion::CreateUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 114 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::CreateUnsafe(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991042"></a>

## base::subtle::PlatformSharedMemoryRegion::Take

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 122 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::Take(ScopedPlatformSharedMemoryHandle handle,Mode mode,size_t size,const UnguessableToken & guid)
```

Комментарий исходника

```
Returns a new PlatformSharedMemoryRegion that takes ownership of the
|handle|. All parameters must be taken from another valid
PlatformSharedMemoryRegion instance, e.g. |size| must be equal to the
actual region size as allocated by the kernel.
Closes the |handle| and returns an invalid instance if passed parameters
are invalid.
```

<a id="sym-1991043"></a>

## base::subtle::PlatformSharedMemoryRegion::Take

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 130 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::Take(ScopedFD handle,Mode mode,size_t size,const UnguessableToken & guid)
```

Комментарий исходника

```
Specialized version of Take() for POSIX that takes only one file descriptor
instead of pair. Cannot be used with kWritable |mode|.
```

<a id="sym-1991044"></a>

## base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 138 · prototype

```
base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion()
```

Комментарий исходника

```
Default constructor initializes an invalid instance, i.e. an instance that
doesn't wrap any valid platform handle.
```

<a id="sym-1991045"></a>

## base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 141 · prototype

```
base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion(PlatformSharedMemoryRegion &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991046"></a>

## base::subtle::PlatformSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 142 · prototype

```
PlatformSharedMemoryRegion & base::subtle::PlatformSharedMemoryRegion::operator =(PlatformSharedMemoryRegion &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991047"></a>

## base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 143 · prototype

```
base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion(const PlatformSharedMemoryRegion &)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991048"></a>

## base::subtle::PlatformSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 144 · prototype

```
PlatformSharedMemoryRegion & base::subtle::PlatformSharedMemoryRegion::operator =(const PlatformSharedMemoryRegion &)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991049"></a>

## base::subtle::PlatformSharedMemoryRegion::~PlatformSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 149 · prototype

```
base::subtle::PlatformSharedMemoryRegion::~PlatformSharedMemoryRegion()
```

Комментарий исходника

```
Destructor closes the platform handle. Does nothing if the handle is
invalid.
```

<a id="sym-1991050"></a>

## base::subtle::PlatformSharedMemoryRegion::PassPlatformHandle

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 155 · prototype

```
ScopedPlatformSharedMemoryHandle base::subtle::PlatformSharedMemoryRegion::PassPlatformHandle()
```

Комментарий исходника

```
Passes ownership of the platform handle to the caller. The current instance
becomes invalid. It's the responsibility of the caller to close the
handle. If the current instance is invalid, ScopedPlatformHandle will also
be invalid.
```

<a id="sym-1991051"></a>

## base::subtle::PlatformSharedMemoryRegion::GetPlatformHandle

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 159 · prototype

```
PlatformSharedMemoryHandle base::subtle::PlatformSharedMemoryRegion::GetPlatformHandle() const
```

Комментарий исходника

```
Returns the platform handle. The current instance keeps ownership of this
handle.
```

<a id="sym-1991052"></a>

## base::subtle::PlatformSharedMemoryRegion::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 162 · prototype

```
bool base::subtle::PlatformSharedMemoryRegion::IsValid() const
```

Комментарий исходника

```
Whether the platform handle is valid.
```

<a id="sym-1991053"></a>

## base::subtle::PlatformSharedMemoryRegion::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 169 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::Duplicate() const
```

Комментарий исходника

```
Duplicates the platform handle and creates a new PlatformSharedMemoryRegion
with the same |mode_|, |size_| and |guid_| that owns this handle. Returns
invalid region on failure, the current instance remains valid.
Can be called only in kReadOnly and kUnsafe modes, CHECK-fails if is
called in kWritable mode.
```

<a id="sym-1991054"></a>

## base::subtle::PlatformSharedMemoryRegion::ConvertToReadOnly

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 175 · prototype

```
bool base::subtle::PlatformSharedMemoryRegion::ConvertToReadOnly()
```

Комментарий исходника

```
Converts the region to read-only. Returns whether the operation succeeded.
Makes the current instance invalid on failure. Can be called only in
kWritable mode, all other modes will CHECK-fail. The object will have
kReadOnly mode after this call on success.
```

<a id="sym-1991055"></a>

## base::subtle::PlatformSharedMemoryRegion::ConvertToReadOnly

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 181 · prototype

```
bool base::subtle::PlatformSharedMemoryRegion::ConvertToReadOnly(void * mapped_addr)
```

Комментарий исходника

```
Same as above, but |mapped_addr| is used as a hint to avoid additional
mapping of the memory object.
|mapped_addr| must be mapped location of |memory_object_|. If the location
is unknown, |mapped_addr| should be |nullptr|.
```

<a id="sym-1991056"></a>

## base::subtle::PlatformSharedMemoryRegion::ConvertToUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 188 · prototype

```
bool base::subtle::PlatformSharedMemoryRegion::ConvertToUnsafe()
```

Комментарий исходника

```
Converts the region to unsafe. Returns whether the operation succeeded.
Makes the current instance invalid on failure. Can be called only in
kWritable mode, all other modes will CHECK-fail. The object will have
kUnsafe mode after this call on success.
```

<a id="sym-1991057"></a>

## base::subtle::PlatformSharedMemoryRegion::MapAt

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 197 · prototype

```
absl::optional<span<uint8_t>> base::subtle::PlatformSharedMemoryRegion::MapAt(uint64_t offset,size_t size,SharedMemoryMapper * mapper) const
```

Комментарий исходника

```
Maps |size| bytes of the shared memory region starting with the given
|offset| into the caller's address space using the provided
|SharedMemoryMapper|. |offset| must be aligned to value of
|SysInfo::VMAllocationGranularity()|. Fails if requested bytes are out of
the region limits. Returns the mapping as span on success, or absl::nullopt
on failure. The mapped address is guaranteed to have an alignment of at
least |kMapMinimumAlignment|.
```

<a id="sym-1991058"></a>

## base::subtle::PlatformSharedMemoryRegion::GetGUID

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 201 · function

```
const UnguessableToken & base::subtle::PlatformSharedMemoryRegion::GetGUID() const
```

Границы Ctags · строки 201–201

```
201 Возвращает guid_
```

<a id="sym-1991059"></a>

## base::subtle::PlatformSharedMemoryRegion::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 203 · function

```
size_t base::subtle::PlatformSharedMemoryRegion::GetSize() const
```

AST · строки 203–203

```
203 Возвращает size_
```

<a id="sym-1991060"></a>

## base::subtle::PlatformSharedMemoryRegion::GetMode

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 205 · function

```
Mode base::subtle::PlatformSharedMemoryRegion::GetMode() const
```

AST · строки 205–205

```
205 Возвращает mode_
```

<a id="sym-1991061"></a>

## base::subtle::PlatformSharedMemoryRegion::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 208 · prototype

```
base::subtle::PlatformSharedMemoryRegion::FRIEND_TEST_ALL_PREFIXES(PlatformSharedMemoryRegionTest,CreateReadOnlyRegionDeathTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1991062"></a>

## base::subtle::PlatformSharedMemoryRegion::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 210 · prototype

```
base::subtle::PlatformSharedMemoryRegion::FRIEND_TEST_ALL_PREFIXES(PlatformSharedMemoryRegionTest,CheckPlatformHandlePermissionsCorrespondToMode)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1991063"></a>

## base::subtle::PlatformSharedMemoryRegion::Create

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 212 · prototype

```
PlatformSharedMemoryRegion base::subtle::PlatformSharedMemoryRegion::Create(Mode mode,size_t size,bool executable=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991064"></a>

## base::subtle::PlatformSharedMemoryRegion::CheckPlatformHandlePermissionsCorrespondToMode

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 220 · prototype

```
bool base::subtle::PlatformSharedMemoryRegion::CheckPlatformHandlePermissionsCorrespondToMode(PlatformSharedMemoryHandle handle,Mode mode,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991065"></a>

## base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/platform_shared_memory_region.h, строка 225 · prototype

```
base::subtle::PlatformSharedMemoryRegion::PlatformSharedMemoryRegion(ScopedPlatformSharedMemoryHandle handle,Mode mode,size_t size,const UnguessableToken & guid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991066"></a>

## base::WrapUnique

Source/ThirdParty/WebRTC/5414/Include/base/memory/ptr_util.h, строка 16 · function

```
std::unique_ptr<T> base::WrapUnique(T * ptr)
```

AST · строки 16–18

```
17 Возвращает std::unique_ptr<T>(ptr)
```

<a id="sym-1991067"></a>

## base::internal::RawPtrNoOpImpl::WrapRawPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 134 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::WrapRawPtr(T * ptr)
```

AST · строки 134–136

```
135 Возвращает ptr
```

<a id="sym-1991068"></a>

## base::internal::RawPtrNoOpImpl::ReleaseWrappedPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 140 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrNoOpImpl::ReleaseWrappedPtr(T *)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1991069"></a>

## base::internal::RawPtrNoOpImpl::SafelyUnwrapPtrForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 145 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::SafelyUnwrapPtrForDereference(T * wrapped_ptr)
```

AST · строки 145–147

```
146 Возвращает wrapped_ptr
```

<a id="sym-1991070"></a>

## base::internal::RawPtrNoOpImpl::SafelyUnwrapPtrForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 152 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::SafelyUnwrapPtrForExtraction(T * wrapped_ptr)
```

AST · строки 152–154

```
153 Возвращает wrapped_ptr
```

<a id="sym-1991071"></a>

## base::internal::RawPtrNoOpImpl::UnsafelyUnwrapPtrForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 159 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::UnsafelyUnwrapPtrForComparison(T * wrapped_ptr)
```

AST · строки 159–161

```
160 Возвращает wrapped_ptr
```

<a id="sym-1991072"></a>

## base::internal::RawPtrNoOpImpl::Upcast

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 165 · function

```
PA_ALWAYS_INLINE To * base::internal::RawPtrNoOpImpl::Upcast(From * wrapped_ptr)
```

AST · строки 165–171

```
166 Операция — static_assert(std::is_convertible<From*, To*>::value, "From must be convertible to To.");
170 Возвращает wrapped_ptr
```

<a id="sym-1991073"></a>

## base::internal::RawPtrNoOpImpl::Advance

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 177 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::Advance(T * wrapped_ptr,Z delta_elems)
```

AST · строки 177–179

```
178 Возвращает wrapped_ptr + delta_elems
```

<a id="sym-1991074"></a>

## base::internal::RawPtrNoOpImpl::GetDeltaElems

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 182 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::internal::RawPtrNoOpImpl::GetDeltaElems(T * wrapped_ptr1,T * wrapped_ptr2)
```

AST · строки 182–185

```
184 Возвращает wrapped_ptr1 - wrapped_ptr2
```

<a id="sym-1991075"></a>

## base::internal::RawPtrNoOpImpl::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 190 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrNoOpImpl::Duplicate(T * wrapped_ptr)
```

AST · строки 190–192

```
191 Возвращает wrapped_ptr
```

<a id="sym-1991076"></a>

## base::internal::RawPtrNoOpImpl::IncrementSwapCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 195 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrNoOpImpl::IncrementSwapCountForTest()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1991077"></a>

## base::internal::RawPtrNoOpImpl::IncrementLessCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 196 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrNoOpImpl::IncrementLessCountForTest()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1991078"></a>

## base::internal::RawPtrNoOpImpl::IncrementPointerToMemberOperatorCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 197 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrNoOpImpl::IncrementPointerToMemberOperatorCountForTest()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1991079"></a>

## base::internal::MTECheckedPtrImplPartitionAllocSupport::EnabledForPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 222 · function

```
PA_ALWAYS_INLINE bool base::internal::MTECheckedPtrImplPartitionAllocSupport::EnabledForPtr(T * ptr)
```

AST · строки 222–227

```
225 Объявляет — auto addr = partition_alloc::UntagPtr(ptr);
226 Возвращает partition_alloc::IsManagedByPartitionAlloc(addr)
```

<a id="sym-1991080"></a>

## base::internal::MTECheckedPtrImplPartitionAllocSupport::TagPointer

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 230 · function

```
PA_ALWAYS_INLINE void * base::internal::MTECheckedPtrImplPartitionAllocSupport::TagPointer(uintptr_t addr)
```

Возвращает результат partition_alloc::PartitionTagPointer с аргументами addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает partition_alloc::PartitionTagPointer(addr)
```

<a id="sym-1991081"></a>

## base::internal::MTECheckedPtrImpl::WrapRawPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 245 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::WrapRawPtr(T * ptr)
```

AST · строки 245–271

```
248 Объявляет — uintptr_t addr = partition_alloc::UntagPtr(ptr);
249 Вызывает PA_BASE_DCHECK(ExtractTag(addr) == 0ull)
253 Если (!PartitionAllocSupport::EnabledForPtr(ptr))
254   Возвращает ptr
260 Операция — static_assert(sizeof(partition_alloc::PartitionTag) * 8 <= kTagBits, "");
261 Объявляет — uintptr_t tag = *(static_cast<volatile partition_alloc::PartitionTag*>( PartitionAllocSupport::TagPointer(addr)));
263 Вызывает PA_BASE_DCHECK(tag)
265 Обновляет tag операцией <<= с kValidAddressBits
266 Обновляет addr операцией |= с tag
270 Возвращает static_cast<T*>(partition_alloc::internal::TagAddr(addr))
```

<a id="sym-1991082"></a>

## base::internal::MTECheckedPtrImpl::ReleaseWrappedPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 276 · function

```
PA_ALWAYS_INLINE void base::internal::MTECheckedPtrImpl::ReleaseWrappedPtr(T *)
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1991083"></a>

## base::internal::MTECheckedPtrImpl::SafelyUnwrapPtrForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 281 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::SafelyUnwrapPtrForDereference(T * wrapped_ptr)
```

AST · строки 281–304

```
284 Объявляет — uintptr_t wrapped_addr = partition_alloc::UntagPtr(wrapped_ptr);
285 Объявляет — uintptr_t tag = ExtractTag(wrapped_addr);
286 Если (tag > 0)
292   Объявляет — uintptr_t read_tag = *static_cast<volatile partition_alloc::PartitionTag*>( PartitionAllocSupport::TagPointer(ExtractAddress(wrapped_addr)));
295   Если (PA_UNLIKELY(tag != read_tag))
296     Вызывает PA_IMMEDIATE_CRASH()
300   Возвращает static_cast<T*>( partition_alloc::internal::TagAddr(ExtractAddress(wrapped_addr)))
303 Возвращает wrapped_ptr
```

<a id="sym-1991084"></a>

## base::internal::MTECheckedPtrImpl::SafelyUnwrapPtrForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 309 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::SafelyUnwrapPtrForExtraction(T * wrapped_ptr)
```

Возвращает результат SafelyUnwrapPtrForDereference с аргументами wrapped_ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает SafelyUnwrapPtrForDereference(wrapped_ptr)
```

<a id="sym-1991085"></a>

## base::internal::MTECheckedPtrImpl::UnsafelyUnwrapPtrForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 317 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::UnsafelyUnwrapPtrForComparison(T * wrapped_ptr)
```

Возвращает результат ExtractPtr с аргументами wrapped_ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает ExtractPtr(wrapped_ptr)
```

<a id="sym-1991086"></a>

## base::internal::MTECheckedPtrImpl::Upcast

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 323 · function

```
PA_ALWAYS_INLINE To * base::internal::MTECheckedPtrImpl::Upcast(From * wrapped_ptr)
```

AST · строки 323–329

```
324 Операция — static_assert(std::is_convertible<From*, To*>::value, "From must be convertible to To.");
328 Возвращает static_cast<To*>(wrapped_ptr)
```

<a id="sym-1991087"></a>

## base::internal::MTECheckedPtrImpl::Advance

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 335 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::Advance(T * wrapped_ptr,Z delta_elems)
```

AST · строки 335–337

```
336 Возвращает wrapped_ptr + delta_elems
```

<a id="sym-1991088"></a>

## base::internal::MTECheckedPtrImpl::GetDeltaElems

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 340 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::internal::MTECheckedPtrImpl::GetDeltaElems(T * wrapped_ptr1,T * wrapped_ptr2)
```

AST · строки 340–365

```
352 Объявляет — const uintptr_t tag1 = ExtractTag(partition_alloc::UntagPtr(wrapped_ptr1));
353 Объявляет — const uintptr_t tag2 = ExtractTag(partition_alloc::UntagPtr(wrapped_ptr2));
354 Если (tag1 && tag2)
355   Вызывает PA_BASE_CHECK(tag1 == tag2)
356   Возвращает wrapped_ptr1 - wrapped_ptr2
361 Возвращает reinterpret_cast<T*>( ExtractAddress(partition_alloc::UntagPtr(wrapped_ptr1))) - reinterpret_cast<T*>( ExtractAddress(partition_alloc::UntagPtr(wrapped_ptr2)))
```

<a id="sym-1991089"></a>

## base::internal::MTECheckedPtrImpl::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 370 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::Duplicate(T * wrapped_ptr)
```

AST · строки 370–372

```
371 Возвращает wrapped_ptr
```

<a id="sym-1991090"></a>

## base::internal::MTECheckedPtrImpl::IncrementSwapCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 375 · function

```
PA_ALWAYS_INLINE void base::internal::MTECheckedPtrImpl::IncrementSwapCountForTest()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1991091"></a>

## base::internal::MTECheckedPtrImpl::IncrementLessCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 376 · function

```
PA_ALWAYS_INLINE void base::internal::MTECheckedPtrImpl::IncrementLessCountForTest()
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-1991092"></a>

## base::internal::MTECheckedPtrImpl::IncrementPointerToMemberOperatorCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 377 · function

```
PA_ALWAYS_INLINE void base::internal::MTECheckedPtrImpl::IncrementPointerToMemberOperatorCountForTest()
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-1991093"></a>

## base::internal::MTECheckedPtrImpl::ExtractAddress

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 380 · function

```
PA_ALWAYS_INLINE uintptr_t base::internal::MTECheckedPtrImpl::ExtractAddress(uintptr_t wrapped_ptr)
```

AST · строки 380–382

```
381 Возвращает wrapped_ptr & kAddressMask
```

<a id="sym-1991094"></a>

## base::internal::MTECheckedPtrImpl::ExtractPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 385 · function

```
PA_ALWAYS_INLINE T * base::internal::MTECheckedPtrImpl::ExtractPtr(T * wrapped_ptr)
```

AST · строки 385–392

```
390 Возвращает static_cast<T*>(partition_alloc::internal::TagAddr( ExtractAddress(partition_alloc::UntagPtr(wrapped_ptr))))
```

<a id="sym-1991095"></a>

## base::internal::MTECheckedPtrImpl::ExtractTag

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 394 · function

```
PA_ALWAYS_INLINE uintptr_t base::internal::MTECheckedPtrImpl::ExtractTag(uintptr_t wrapped_ptr)
```

AST · строки 394–396

```
395 Возвращает (wrapped_ptr & kTagMask) >> kValidAddressBits
```

<a id="sym-1991096"></a>

## base::internal::CheckThatAddressIsntWithinFirstPartitionPage

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 404 · prototype

```
BASE_EXPORT void base::internal::CheckThatAddressIsntWithinFirstPartitionPage(uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991097"></a>

## base::internal::BackupRefPtrImpl::IsSupportedAndNotNull

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 414 · function

```
PA_ALWAYS_INLINE bool base::internal::BackupRefPtrImpl::IsSupportedAndNotNull(uintptr_t address)
```

AST · строки 414–463

```
423 Ветка препроцессора — #if PA_HAS_BUILTIN(__builtin_constant_p)
424   Если (__builtin_constant_p(address == 0) && (address == 0))
425     Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
426       Вызывает PA_BASE_CHECK( !partition_alloc::IsManagedByPartitionAllocBRPPool(address))
430     Возвращает false
436 Объявляет — bool is_in_brp_pool = partition_alloc::IsManagedByPartitionAllocBRPPool(address);
456 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
457   Если (is_in_brp_pool)
458     Вызывает CheckThatAddressIsntWithinFirstPartitionPage(address)
462 Возвращает is_in_brp_pool
```

<a id="sym-1991098"></a>

## base::internal::BackupRefPtrImpl::WrapRawPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 467 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::WrapRawPtr(T * ptr)
```

AST · строки 467–494

```
468 Объявляет — uintptr_t address = partition_alloc::UntagPtr(ptr);
469 Если (IsSupportedAndNotNull(address))
470   Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
471     Вызывает PA_BASE_CHECK(ptr != nullptr)
473   Вызывает AcquireInternal(address)
474 Иначе
475   Ветка препроцессора — #if !defined(PA_HAS_64_BITS_POINTERS)
476     Ветка препроцессора — #if PA_HAS_BUILTIN(__builtin_constant_p)
480       Объявляет — bool known_constant_zero = __builtin_constant_p(address == 0) && (address == 0);
482       Ветка препроцессора — #else // PA_HAS_BUILTIN(__builtin_constant_p)
483         Объявляет — bool known_constant_zero = false;
486     Если (!known_constant_zero)
487       Вызывает partition_alloc::internal::AddressPoolManagerBitmap:: BanSuperPageFromBRPPool(address)
493 Возвращает ptr
```

<a id="sym-1991099"></a>

## base::internal::BackupRefPtrImpl::ReleaseWrappedPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 498 · function

```
PA_ALWAYS_INLINE void base::internal::BackupRefPtrImpl::ReleaseWrappedPtr(T * wrapped_ptr)
```

AST · строки 498–513

```
499 Объявляет — uintptr_t address = partition_alloc::UntagPtr(wrapped_ptr);
500 Если (IsSupportedAndNotNull(address))
501   Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
502     Вызывает PA_BASE_CHECK(wrapped_ptr != nullptr)
504   Вызывает ReleaseInternal(address)
```

<a id="sym-1991100"></a>

## base::internal::BackupRefPtrImpl::SafelyUnwrapPtrForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 518 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::SafelyUnwrapPtrForDereference(T * wrapped_ptr)
```

AST · строки 518–527

```
519 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
520   Объявляет — uintptr_t address = partition_alloc::UntagPtr(wrapped_ptr);
521   Если (IsSupportedAndNotNull(address))
522     Вызывает PA_BASE_CHECK(wrapped_ptr != nullptr)
523     Вызывает PA_BASE_CHECK(IsPointeeAlive(address))
526 Возвращает wrapped_ptr
```

<a id="sym-1991101"></a>

## base::internal::BackupRefPtrImpl::SafelyUnwrapPtrForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 532 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::SafelyUnwrapPtrForExtraction(T * wrapped_ptr)
```

AST · строки 532–534

```
533 Возвращает wrapped_ptr
```

<a id="sym-1991102"></a>

## base::internal::BackupRefPtrImpl::UnsafelyUnwrapPtrForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 539 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::UnsafelyUnwrapPtrForComparison(T * wrapped_ptr)
```

AST · строки 539–541

```
540 Возвращает wrapped_ptr
```

<a id="sym-1991103"></a>

## base::internal::BackupRefPtrImpl::Upcast

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 545 · function

```
PA_ALWAYS_INLINE To * base::internal::BackupRefPtrImpl::Upcast(From * wrapped_ptr)
```

AST · строки 545–551

```
546 Операция — static_assert(std::is_convertible<From*, To*>::value, "From must be convertible to To.");
550 Возвращает wrapped_ptr
```

<a id="sym-1991104"></a>

## base::internal::BackupRefPtrImpl::Advance

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 557 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::Advance(T * wrapped_ptr,Z delta_elems)
```

AST · строки 557–597

```
558 Ветка препроцессора — #if BUILDFLAG(PUT_REF_COUNT_IN_PREVIOUS_SLOT)
564   Объявляет — uintptr_t address = partition_alloc::UntagPtr(wrapped_ptr);
566   Если (IsSupportedAndNotNull(address))
567     Вызывает PA_BASE_CHECK( IsValidDelta(address, delta_elems * static_cast<Z>(sizeof(T))))
569   Возвращает wrapped_ptr + delta_elems
570   Ветка препроцессора — #else
595     Операция — static_assert(false);
```

<a id="sym-1991105"></a>

## base::internal::BackupRefPtrImpl::GetDeltaElems

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 600 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::internal::BackupRefPtrImpl::GetDeltaElems(T * wrapped_ptr1,T * wrapped_ptr2)
```

AST · строки 600–613

```
602 Объявляет — uintptr_t address1 = partition_alloc::UntagPtr(wrapped_ptr1);
603 Объявляет — uintptr_t address2 = partition_alloc::UntagPtr(wrapped_ptr2);
606 Если (IsSupportedAndNotNull(address1))
607   Вызывает PA_BASE_CHECK(IsSupportedAndNotNull(address2))
608   Вызывает PA_BASE_CHECK(IsValidDelta(address2, address1 - address2))
609 Иначе
610   Вызывает PA_BASE_CHECK(!IsSupportedAndNotNull(address2))
612 Возвращает wrapped_ptr1 - wrapped_ptr2
```

<a id="sym-1991106"></a>

## base::internal::BackupRefPtrImpl::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 619 · function

```
PA_ALWAYS_INLINE T * base::internal::BackupRefPtrImpl::Duplicate(T * wrapped_ptr)
```

Возвращает результат WrapRawPtr с аргументами wrapped_ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–621

```
620 Возвращает WrapRawPtr(wrapped_ptr)
```

<a id="sym-1991107"></a>

## base::internal::BackupRefPtrImpl::ReportIfDangling

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 625 · function

```
PA_ALWAYS_INLINE void base::internal::BackupRefPtrImpl::ReportIfDangling(T * wrapped_ptr)
```

AST · строки 625–627

```
626 Вызывает ReportIfDanglingInternal(partition_alloc::UntagPtr(wrapped_ptr))
```

<a id="sym-1991108"></a>

## base::internal::BackupRefPtrImpl::IncrementSwapCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 630 · function

```
PA_ALWAYS_INLINE void base::internal::BackupRefPtrImpl::IncrementSwapCountForTest()
```

AST · строки 630–630

```
630 Пустое тело функции.
```

<a id="sym-1991109"></a>

## base::internal::BackupRefPtrImpl::IncrementLessCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 631 · function

```
PA_ALWAYS_INLINE void base::internal::BackupRefPtrImpl::IncrementLessCountForTest()
```

AST · строки 631–631

```
631 Пустое тело функции.
```

<a id="sym-1991110"></a>

## base::internal::BackupRefPtrImpl::IncrementPointerToMemberOperatorCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 632 · function

```
PA_ALWAYS_INLINE void base::internal::BackupRefPtrImpl::IncrementPointerToMemberOperatorCountForTest()
```

AST · строки 632–632

```
632 Пустое тело функции.
```

<a id="sym-1991111"></a>

## base::internal::BackupRefPtrImpl::AcquireInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 641 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::BackupRefPtrImpl::AcquireInternal(uintptr_t address)
```

Комментарий исходника

```
We've evaluated several strategies (inline nothing, various parts, or
everything in |Wrap()| and |Release()|) using the Speedometer2 benchmark
to measure performance. The best results were obtained when only the
lightweight |IsManagedByPartitionAllocBRPPool()| check was inlined.
Therefore, we've extracted the rest into the functions below and marked
them as PA_NOINLINE to prevent unintended LTO effects.
```

<a id="sym-1991112"></a>

## base::internal::BackupRefPtrImpl::ReleaseInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 642 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::BackupRefPtrImpl::ReleaseInternal(uintptr_t address)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 504](symbols-1992.md#sym-1991099)

<a id="sym-1991113"></a>

## base::internal::BackupRefPtrImpl::IsPointeeAlive

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 643 · prototype

```
BASE_EXPORT PA_NOINLINE bool base::internal::BackupRefPtrImpl::IsPointeeAlive(uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991114"></a>

## base::internal::BackupRefPtrImpl::ReportIfDanglingInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 644 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::BackupRefPtrImpl::ReportIfDanglingInternal(uintptr_t address)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 626](symbols-1992.md#sym-1991107)

<a id="sym-1991115"></a>

## base::internal::BackupRefPtrImpl::IsValidDelta

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 647 · function

```
PA_ALWAYS_INLINE bool base::internal::BackupRefPtrImpl::IsValidDelta(uintptr_t address,Z delta_in_bytes)
```

AST · строки 647–653

```
649 Если (std::is_signed_v<Z>)
650   Возвращает IsValidSignedDelta(address, ptrdiff_t{delta_in_bytes})
651 Иначе
652   Возвращает IsValidUnsignedDelta(address, size_t{delta_in_bytes})
```

<a id="sym-1991116"></a>

## base::internal::BackupRefPtrImpl::IsValidSignedDelta

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 654 · prototype

```
BASE_EXPORT PA_NOINLINE bool base::internal::BackupRefPtrImpl::IsValidSignedDelta(uintptr_t address,ptrdiff_t delta_in_bytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 650](symbols-1992.md#sym-1991115)

<a id="sym-1991117"></a>

## base::internal::BackupRefPtrImpl::IsValidUnsignedDelta

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 657 · prototype

```
BASE_EXPORT PA_NOINLINE bool base::internal::BackupRefPtrImpl::IsValidUnsignedDelta(uintptr_t address,size_t delta_in_bytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 652](symbols-1992.md#sym-1991115)

<a id="sym-1991118"></a>

## base::internal::AsanBackupRefPtrImpl::WrapRawPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 668 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::WrapRawPtr(T * ptr)
```

AST · строки 668–671

```
669 Вызывает AsanCheckIfValidInstantiation(ptr)
670 Возвращает ptr
```

<a id="sym-1991119"></a>

## base::internal::AsanBackupRefPtrImpl::ReleaseWrappedPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 675 · function

```
PA_ALWAYS_INLINE void base::internal::AsanBackupRefPtrImpl::ReleaseWrappedPtr(T *)
```

AST · строки 675–675

```
675 Пустое тело функции.
```

<a id="sym-1991120"></a>

## base::internal::AsanBackupRefPtrImpl::SafelyUnwrapPtrForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 680 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::SafelyUnwrapPtrForDereference(T * wrapped_ptr)
```

AST · строки 680–683

```
681 Вызывает AsanCheckIfValidDereference(wrapped_ptr)
682 Возвращает wrapped_ptr
```

<a id="sym-1991121"></a>

## base::internal::AsanBackupRefPtrImpl::SafelyUnwrapPtrForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 688 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::SafelyUnwrapPtrForExtraction(T * wrapped_ptr)
```

AST · строки 688–691

```
689 Вызывает AsanCheckIfValidExtraction(wrapped_ptr)
690 Возвращает wrapped_ptr
```

<a id="sym-1991122"></a>

## base::internal::AsanBackupRefPtrImpl::UnsafelyUnwrapPtrForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 696 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::UnsafelyUnwrapPtrForComparison(T * wrapped_ptr)
```

AST · строки 696–698

```
697 Возвращает wrapped_ptr
```

<a id="sym-1991123"></a>

## base::internal::AsanBackupRefPtrImpl::Upcast

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 702 · function

```
PA_ALWAYS_INLINE To * base::internal::AsanBackupRefPtrImpl::Upcast(From * wrapped_ptr)
```

AST · строки 702–708

```
703 Операция — static_assert(std::is_convertible<From*, To*>::value, "From must be convertible to To.");
707 Возвращает wrapped_ptr
```

<a id="sym-1991124"></a>

## base::internal::AsanBackupRefPtrImpl::Advance

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 714 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::Advance(T * wrapped_ptr,Z delta_elems)
```

AST · строки 714–716

```
715 Возвращает wrapped_ptr + delta_elems
```

<a id="sym-1991125"></a>

## base::internal::AsanBackupRefPtrImpl::GetDeltaElems

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 719 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::internal::AsanBackupRefPtrImpl::GetDeltaElems(T * wrapped_ptr1,T * wrapped_ptr2)
```

AST · строки 719–722

```
721 Возвращает wrapped_ptr1 - wrapped_ptr2
```

<a id="sym-1991126"></a>

## base::internal::AsanBackupRefPtrImpl::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 727 · function

```
PA_ALWAYS_INLINE T * base::internal::AsanBackupRefPtrImpl::Duplicate(T * wrapped_ptr)
```

AST · строки 727–729

```
728 Возвращает wrapped_ptr
```

<a id="sym-1991127"></a>

## base::internal::AsanBackupRefPtrImpl::IncrementSwapCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 732 · function

```
PA_ALWAYS_INLINE void base::internal::AsanBackupRefPtrImpl::IncrementSwapCountForTest()
```

AST · строки 732–732

```
732 Пустое тело функции.
```

<a id="sym-1991128"></a>

## base::internal::AsanBackupRefPtrImpl::IncrementLessCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 733 · function

```
PA_ALWAYS_INLINE void base::internal::AsanBackupRefPtrImpl::IncrementLessCountForTest()
```

AST · строки 733–733

```
733 Пустое тело функции.
```

<a id="sym-1991129"></a>

## base::internal::AsanBackupRefPtrImpl::IncrementPointerToMemberOperatorCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 734 · function

```
PA_ALWAYS_INLINE void base::internal::AsanBackupRefPtrImpl::IncrementPointerToMemberOperatorCountForTest()
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-1991130"></a>

## base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidInstantiation

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 737 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidInstantiation(void const volatile * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 669](symbols-1992.md#sym-1991118)

<a id="sym-1991131"></a>

## base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 739 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidDereference(void const volatile * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 681](symbols-1992.md#sym-1991120)

<a id="sym-1991132"></a>

## base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 741 · prototype

```
BASE_EXPORT PA_NOINLINE void base::internal::AsanBackupRefPtrImpl::AsanCheckIfValidExtraction(void const volatile * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 689](symbols-1992.md#sym-1991121)

<a id="sym-1991133"></a>

## base::internal::RawPtrCountingImplWrapperForTest::WrapRawPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 750 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrCountingImplWrapperForTest::WrapRawPtr(T * ptr)
```

AST · строки 750–753

```
751 Операция — ++wrap_raw_ptr_cnt
752 Возвращает SuperImpl::WrapRawPtr(ptr)
```

<a id="sym-1991134"></a>

## base::internal::RawPtrCountingImplWrapperForTest::ReleaseWrappedPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 756 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrCountingImplWrapperForTest::ReleaseWrappedPtr(T * ptr)
```

AST · строки 756–759

```
757 Операция — ++release_wrapped_ptr_cnt
758 Вызывает SuperImpl::ReleaseWrappedPtr(ptr)
```

<a id="sym-1991135"></a>

## base::internal::RawPtrCountingImplWrapperForTest::SafelyUnwrapPtrForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 762 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrCountingImplWrapperForTest::SafelyUnwrapPtrForDereference(T * wrapped_ptr)
```

AST · строки 762–765

```
763 Операция — ++get_for_dereference_cnt
764 Возвращает SuperImpl::SafelyUnwrapPtrForDereference(wrapped_ptr)
```

<a id="sym-1991136"></a>

## base::internal::RawPtrCountingImplWrapperForTest::SafelyUnwrapPtrForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 768 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrCountingImplWrapperForTest::SafelyUnwrapPtrForExtraction(T * wrapped_ptr)
```

AST · строки 768–771

```
769 Операция — ++get_for_extraction_cnt
770 Возвращает SuperImpl::SafelyUnwrapPtrForExtraction(wrapped_ptr)
```

<a id="sym-1991137"></a>

## base::internal::RawPtrCountingImplWrapperForTest::UnsafelyUnwrapPtrForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 774 · function

```
PA_ALWAYS_INLINE T * base::internal::RawPtrCountingImplWrapperForTest::UnsafelyUnwrapPtrForComparison(T * wrapped_ptr)
```

AST · строки 774–777

```
775 Операция — ++get_for_comparison_cnt
776 Возвращает SuperImpl::UnsafelyUnwrapPtrForComparison(wrapped_ptr)
```

<a id="sym-1991138"></a>

## base::internal::RawPtrCountingImplWrapperForTest::IncrementSwapCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 779 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrCountingImplWrapperForTest::IncrementSwapCountForTest()
```

AST · строки 779–781

```
780 Операция — ++wrapped_ptr_swap_cnt
```

<a id="sym-1991139"></a>

## base::internal::RawPtrCountingImplWrapperForTest::IncrementLessCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 783 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrCountingImplWrapperForTest::IncrementLessCountForTest()
```

AST · строки 783–785

```
784 Операция — ++wrapped_ptr_less_cnt
```

<a id="sym-1991140"></a>

## base::internal::RawPtrCountingImplWrapperForTest::IncrementPointerToMemberOperatorCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 787 · function

```
PA_ALWAYS_INLINE void base::internal::RawPtrCountingImplWrapperForTest::IncrementPointerToMemberOperatorCountForTest()
```

AST · строки 787–789

```
788 Операция — ++pointer_to_member_operator_cnt
```

<a id="sym-1991141"></a>

## base::internal::RawPtrCountingImplWrapperForTest::ClearCounters

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 791 · function

```
void base::internal::RawPtrCountingImplWrapperForTest::ClearCounters()
```

AST · строки 791–800

```
792 Записывает в wrap_raw_ptr_cnt значение 0
793 Записывает в release_wrapped_ptr_cnt значение 0
794 Записывает в get_for_dereference_cnt значение 0
795 Записывает в get_for_extraction_cnt значение 0
796 Записывает в get_for_comparison_cnt значение 0
797 Записывает в wrapped_ptr_swap_cnt значение 0
798 Записывает в wrapped_ptr_less_cnt значение 0
799 Записывает в pointer_to_member_operator_cnt значение 0
```

<a id="sym-1991142"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 990 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr()
```

Границы Ctags · строки 990–990

```
990 Пустое тело функции.
```

<a id="sym-1991143"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 992 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(const raw_ptr & p)
```

Границы Ctags · строки 992–993

```
993 Пустое тело функции.
```

<a id="sym-1991144"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 995 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(raw_ptr && p)
```

AST · строки 995–998

```
996 Записывает в wrapped_ptr_ значение p.wrapped_ptr_
997 Записывает в p.wrapped_ptr_ значение nullptr
```

<a id="sym-1991145"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1000 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(const raw_ptr & p)
```

Границы Ctags · строки 1000–1012

```
1008 Объявляет — T* new_ptr = Impl::Duplicate(p.wrapped_ptr_);
1009 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1010 Записывает в wrapped_ptr_ значение new_ptr
1011 Возвращает *this
```

<a id="sym-1991146"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1014 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(raw_ptr && p)
```

Границы Ctags · строки 1014–1023

```
1017 Если (PA_LIKELY(this != &p))
1018   Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1019   Записывает в wrapped_ptr_ значение p.wrapped_ptr_
1020   Записывает в p.wrapped_ptr_ значение nullptr
1022 Возвращает *this
```

<a id="sym-1991147"></a>

## base::raw_ptr::~raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1025 · function

```
PA_ALWAYS_INLINE base::raw_ptr::~raw_ptr()
```

AST · строки 1025–1029

```
1026 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1028 Записывает в wrapped_ptr_ значение nullptr
```

<a id="sym-1991148"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1038 · prototype

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr()
```

[Разбор связанной реализации](symbols-1992.md#sym-1991142)

Комментарий исходника

```
raw_ptr can be trivially default constructed (leaving |wrapped_ptr_|
uninitialized).  This is needed for compatibility with raw pointers.

TODO(lukasza): Always initialize |wrapped_ptr_|.  Fix resulting build
errors.  Analyze performance impact.
```

<a id="sym-1991149"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1045 · prototype

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(const raw_ptr &)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991143)

Комментарий исходника

```
In addition to nullptr_t ctor above, raw_ptr needs to have these
as |=default| or |constexpr| to avoid hitting -Wglobal-constructors in
cases like this:
struct SomeStruct { int int_field; raw_ptr<int> ptr_field; };
SomeStruct g_global_var = { 123, nullptr };
```

<a id="sym-1991150"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1046 · prototype

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(raw_ptr &&)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991144)

<a id="sym-1991151"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1047 · prototype

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(const raw_ptr &)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991145)

<a id="sym-1991152"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1048 · prototype

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(raw_ptr &&)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991146)

<a id="sym-1991153"></a>

## base::raw_ptr::~raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1050 · prototype

```
PA_ALWAYS_INLINE base::raw_ptr::~raw_ptr()
```

[Разбор связанной реализации](symbols-1992.md#sym-1991147)

<a id="sym-1991154"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1056 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(std::nullptr_t)
```

Границы Ctags · строки 1056–1057

```
1057 Пустое тело функции.
```

<a id="sym-1991155"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1061 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(T * p)
```

Границы Ctags · строки 1061–1061

```
1061 Пустое тело функции.
```

<a id="sym-1991156"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1069 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(const raw_ptr<U,RawPtrType> & ptr)
```

Границы Ctags · строки 1069–1071

```
1071 Пустое тело функции.
```

<a id="sym-1991157"></a>

## base::raw_ptr::raw_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1078 · function

```
PA_ALWAYS_INLINE base::raw_ptr::raw_ptr(raw_ptr<U,RawPtrType> && ptr)
```

Границы Ctags · строки 1078–1083

```
1080 Ветка препроцессора — #if BUILDFLAG(USE_BACKUP_REF_PTR)
1081   Записывает в ptr.wrapped_ptr_ значение nullptr
```

<a id="sym-1991158"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1085 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 1085–1089

```
1086 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1087 Записывает в wrapped_ptr_ значение nullptr
1088 Возвращает *this
```

<a id="sym-1991159"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1090 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(T * p)
```

Границы Ctags · строки 1090–1094

```
1091 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1092 Записывает в wrapped_ptr_ значение Impl::WrapRawPtr(p)
1093 Возвращает *this
```

<a id="sym-1991160"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1101 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(const raw_ptr<U,RawPtrType> & ptr)
```

Границы Ctags · строки 1101–1113

```
1105 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
1106   Вызывает PA_RAW_PTR_CHECK(reinterpret_cast<uintptr_t>(this) != reinterpret_cast<uintptr_t>(&ptr))
1109 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1110 Записывает в wrapped_ptr_ значение Impl::Duplicate(Impl::template Upcast<T, U>(ptr.wrapped_ptr_))
1112 Возвращает *this
```

<a id="sym-1991161"></a>

## base::raw_ptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1118 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator =(raw_ptr<U,RawPtrType> && ptr)
```

Границы Ctags · строки 1118–1131

```
1121 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON) || BUILDFLAG(ENABLE_BACKUP_REF_PTR_SLOW_CHECKS)
1122   Вызывает PA_RAW_PTR_CHECK(reinterpret_cast<uintptr_t>(this) != reinterpret_cast<uintptr_t>(&ptr))
1125 Вызывает Impl::ReleaseWrappedPtr(wrapped_ptr_)
1126 Записывает в wrapped_ptr_ значение Impl::template Upcast<T, U>(ptr.wrapped_ptr_)
1127 Ветка препроцессора — #if BUILDFLAG(USE_BACKUP_REF_PTR)
1128   Записывает в ptr.wrapped_ptr_ значение nullptr
1130 Возвращает *this
```

<a id="sym-1991162"></a>

## base::raw_ptr::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1135 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::get() const
```

Возвращает результат GetForExtraction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1135

```
1135 Возвращает GetForExtraction()
```

<a id="sym-1991163"></a>

## base::raw_ptr::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1137 · function

```
PA_ALWAYS_INLINE base::raw_ptr::operator bool() const
```

Границы Ctags · строки 1137–1137

```
1137 Возвращает !!wrapped_ptr_
```

<a id="sym-1991164"></a>

## base::raw_ptr::operator *

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1142 · function

```
PA_ALWAYS_INLINE U & base::raw_ptr::operator *() const
```

Границы Ctags · строки 1142–1144

```
1143 Возвращает *GetForDereference()
```

<a id="sym-1991165"></a>

## base::raw_ptr::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1145 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::operator ->() const
```

Возвращает результат GetForDereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1145–1145

```
1145 Возвращает GetForDereference()
```

<a id="sym-1991166"></a>

## base::raw_ptr::operator ->*

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1151 · prototype

```
void base::raw_ptr::operator ->*(PMF) const
```

Явное объявление · строки 1151–1151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991167"></a>

## base::raw_ptr::operator T*

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1155 · function

```
PA_ALWAYS_INLINE base::raw_ptr::operator T*() const
```

Возвращает результат GetForExtraction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1155

```
1155 Возвращает GetForExtraction()
```

<a id="sym-1991168"></a>

## base::raw_ptr::operator U*

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1157 · function

```
PA_ALWAYS_INLINE base::raw_ptr::operator U*() const
```

Границы Ctags · строки 1157–1161

```
1160 Возвращает static_cast<U*>(GetForExtraction())
```

<a id="sym-1991169"></a>

## base::raw_ptr::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1163 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator ++()
```

Границы Ctags · строки 1163–1166

```
1164 Записывает в wrapped_ptr_ значение Impl::Advance(wrapped_ptr_, 1)
1165 Возвращает *this
```

<a id="sym-1991170"></a>

## base::raw_ptr::operator --

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1167 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator --()
```

Границы Ctags · строки 1167–1170

```
1168 Записывает в wrapped_ptr_ значение Impl::Advance(wrapped_ptr_, -1)
1169 Возвращает *this
```

<a id="sym-1991171"></a>

## base::raw_ptr::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1171 · function

```
PA_ALWAYS_INLINE raw_ptr base::raw_ptr::operator ++(int)
```

AST · строки 1171–1175

```
1172 Объявляет — raw_ptr result = *this;
1173 Операция — ++(*this)
1174 Возвращает result
```

<a id="sym-1991172"></a>

## base::raw_ptr::operator --

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1176 · function

```
PA_ALWAYS_INLINE raw_ptr base::raw_ptr::operator --(int)
```

AST · строки 1176–1180

```
1177 Объявляет — raw_ptr result = *this;
1178 Операция — --(*this)
1179 Возвращает result
```

<a id="sym-1991173"></a>

## base::raw_ptr::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1182 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator +=(Z delta_elems)
```

Границы Ctags · строки 1182–1185

```
1183 Записывает в wrapped_ptr_ значение Impl::Advance(wrapped_ptr_, delta_elems)
1184 Возвращает *this
```

<a id="sym-1991174"></a>

## base::raw_ptr::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1187 · function

```
PA_ALWAYS_INLINE raw_ptr & base::raw_ptr::operator -=(Z delta_elems)
```

Границы Ctags · строки 1187–1189

```
1188 Возвращает *this += -delta_elems
```

<a id="sym-1991175"></a>

## base::operator +

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1192 · function

```
PA_ALWAYS_INLINE raw_ptr base::operator +(const raw_ptr & p,Z delta_elems)
```

AST · строки 1192–1195

```
1193 Объявляет — raw_ptr result = p;
1194 Возвращает result += delta_elems
```

<a id="sym-1991176"></a>

## base::operator -

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1197 · function

```
PA_ALWAYS_INLINE raw_ptr base::operator -(const raw_ptr & p,Z delta_elems)
```

AST · строки 1197–1200

```
1198 Объявляет — raw_ptr result = p;
1199 Возвращает result -= delta_elems
```

<a id="sym-1991177"></a>

## base::operator -

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1201 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::operator -(const raw_ptr & p1,const raw_ptr & p2)
```

Возвращает результат Impl::GetDeltaElems с аргументами p1.wrapped_ptr_, p2.wrapped_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1204

```
1203 Возвращает Impl::GetDeltaElems(p1.wrapped_ptr_, p2.wrapped_ptr_)
```

<a id="sym-1991178"></a>

## base::operator -

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1205 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::operator -(T * p1,const raw_ptr & p2)
```

Возвращает результат Impl::GetDeltaElems с аргументами p1, p2.wrapped_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1207

```
1206 Возвращает Impl::GetDeltaElems(p1, p2.wrapped_ptr_)
```

<a id="sym-1991179"></a>

## base::operator -

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1208 · function

```
PA_ALWAYS_INLINE ptrdiff_t base::operator -(const raw_ptr & p1,T * p2)
```

Возвращает результат Impl::GetDeltaElems с аргументами p1.wrapped_ptr_, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1210

```
1209 Возвращает Impl::GetDeltaElems(p1.wrapped_ptr_, p2)
```

<a id="sym-1991180"></a>

## base::raw_ptr::ClearAndDelete

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1216 · function

```
PA_ALWAYS_INLINE void base::raw_ptr::ClearAndDelete()
```

AST · строки 1216–1218

```
1217 Операция — delete GetForExtractionAndReset()
```

<a id="sym-1991181"></a>

## base::raw_ptr::ClearAndDeleteArray

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1219 · function

```
PA_ALWAYS_INLINE void base::raw_ptr::ClearAndDeleteArray()
```

AST · строки 1219–1221

```
1220 Операция — delete[] GetForExtractionAndReset()
```

<a id="sym-1991182"></a>

## base::raw_ptr::ExtractAsDangling

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1239 · function

```
PA_ALWAYS_INLINE DanglingRawPtr base::raw_ptr::ExtractAsDangling()
```

AST с фрагментами · строки 1239–1254

```
1240 Если (std::is_same_v< typename std::remove_reference<decltype(*this)>::type, DanglingRawPtr>)
1243   Объявляет — DanglingRawPtr res(std::move(*this));
1246   Фрагмент с неоднозначным синтаксисом — operator=(nullptr)
1246   Операция — ;
1247   Возвращает res
1248 Иначе
1249   Объявляет — T* ptr = GetForExtraction();
1250   Объявляет — DanglingRawPtr res(ptr);
1251   Фрагмент с неоднозначным синтаксисом — operator=(nullptr)
1251   Операция — ;
1252   Возвращает res
```

<a id="sym-1991183"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1273 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const raw_ptr & lhs,const raw_ptr<U,Impl> & rhs)
```

AST · строки 1273–1276

```
1275 Возвращает !(lhs == rhs)
```

<a id="sym-1991184"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1293 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const raw_ptr & lhs,U * rhs)
```

AST · строки 1293–1295

```
1294 Возвращает lhs.GetForComparison() == rhs
```

<a id="sym-1991185"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1297 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const raw_ptr & lhs,U * rhs)
```

AST · строки 1297–1299

```
1298 Возвращает !(lhs == rhs)
```

<a id="sym-1991186"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1301 · function

```
PA_ALWAYS_INLINE bool base::operator ==(U * lhs,const raw_ptr & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1301–1303

```
1302 Возвращает rhs == lhs
```

<a id="sym-1991187"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1305 · function

```
PA_ALWAYS_INLINE bool base::operator !=(U * lhs,const raw_ptr & rhs)
```

Результат определяет оператор != для левого операнда rhs и правого операнда lhs.

AST · строки 1305–1307

```
1306 Возвращает rhs != lhs
```

<a id="sym-1991188"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1309 · function

```
PA_ALWAYS_INLINE bool base::operator <(const raw_ptr & lhs,U * rhs)
```

AST · строки 1309–1311

```
1310 Возвращает lhs.GetForComparison() < rhs
```

<a id="sym-1991189"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1313 · function

```
PA_ALWAYS_INLINE bool base::operator <=(const raw_ptr & lhs,U * rhs)
```

AST · строки 1313–1315

```
1314 Возвращает lhs.GetForComparison() <= rhs
```

<a id="sym-1991190"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1317 · function

```
PA_ALWAYS_INLINE bool base::operator >(const raw_ptr & lhs,U * rhs)
```

AST · строки 1317–1319

```
1318 Возвращает lhs.GetForComparison() > rhs
```

<a id="sym-1991191"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1321 · function

```
PA_ALWAYS_INLINE bool base::operator >=(const raw_ptr & lhs,U * rhs)
```

AST · строки 1321–1323

```
1322 Возвращает lhs.GetForComparison() >= rhs
```

<a id="sym-1991192"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1325 · function

```
PA_ALWAYS_INLINE bool base::operator <(U * lhs,const raw_ptr & rhs)
```

AST · строки 1325–1327

```
1326 Возвращает lhs < rhs.GetForComparison()
```

<a id="sym-1991193"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1329 · function

```
PA_ALWAYS_INLINE bool base::operator <=(U * lhs,const raw_ptr & rhs)
```

AST · строки 1329–1331

```
1330 Возвращает lhs <= rhs.GetForComparison()
```

<a id="sym-1991194"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1333 · function

```
PA_ALWAYS_INLINE bool base::operator >(U * lhs,const raw_ptr & rhs)
```

AST · строки 1333–1335

```
1334 Возвращает lhs > rhs.GetForComparison()
```

<a id="sym-1991195"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1337 · function

```
PA_ALWAYS_INLINE bool base::operator >=(U * lhs,const raw_ptr & rhs)
```

AST · строки 1337–1339

```
1338 Возвращает lhs >= rhs.GetForComparison()
```

<a id="sym-1991196"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1342 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const raw_ptr & lhs,std::nullptr_t)
```

Возвращает результат применения оператора ! к lhs.

AST · строки 1342–1344

```
1343 Возвращает !lhs
```

<a id="sym-1991197"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1345 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const raw_ptr & lhs,std::nullptr_t)
```

AST · строки 1345–1347

```
1346 Возвращает !!lhs
```

<a id="sym-1991198"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1348 · function

```
PA_ALWAYS_INLINE bool base::operator ==(std::nullptr_t,const raw_ptr & rhs)
```

Возвращает результат применения оператора ! к rhs.

AST · строки 1348–1350

```
1349 Возвращает !rhs
```

<a id="sym-1991199"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1351 · function

```
PA_ALWAYS_INLINE bool base::operator !=(std::nullptr_t,const raw_ptr & rhs)
```

AST · строки 1351–1353

```
1352 Возвращает !!rhs
```

<a id="sym-1991200"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1355 · function

```
PA_ALWAYS_INLINE void base::swap(raw_ptr & lhs,raw_ptr & rhs)
```

AST · строки 1355–1358

```
1356 Вызывает Impl::IncrementSwapCountForTest()
1357 Вызывает std::swap(lhs.wrapped_ptr_, rhs.wrapped_ptr_)
```

<a id="sym-1991201"></a>

## base::raw_ptr::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1364 · function

```
perfetto::check_traced_value_support<U>::type base::raw_ptr::WriteIntoTrace(perfetto::TracedValue && context) const
```

AST · строки 1364–1367

```
1366 Вызывает perfetto::WriteIntoTracedValue(std::move(context), get())
```

<a id="sym-1991202"></a>

## base::raw_ptr::ReportIfDangling

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1370 · function

```
PA_ALWAYS_INLINE void base::raw_ptr::ReportIfDangling() const
```

AST · строки 1370–1374

```
1371 Ветка препроцессора — #if BUILDFLAG(USE_BACKUP_REF_PTR)
1372   Вызывает Impl::ReportIfDangling(wrapped_ptr_)
```

<a id="sym-1991203"></a>

## base::raw_ptr::GetForDereference

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1380 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::GetForDereference() const
```

Возвращает результат Impl::SafelyUnwrapPtrForDereference с аргументами wrapped_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1380–1382

```
1381 Возвращает Impl::SafelyUnwrapPtrForDereference(wrapped_ptr_)
```

<a id="sym-1991204"></a>

## base::raw_ptr::GetForExtraction

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1386 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::GetForExtraction() const
```

Возвращает результат Impl::SafelyUnwrapPtrForExtraction с аргументами wrapped_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1388

```
1387 Возвращает Impl::SafelyUnwrapPtrForExtraction(wrapped_ptr_)
```

<a id="sym-1991205"></a>

## base::raw_ptr::GetForComparison

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1392 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::GetForComparison() const
```

Возвращает результат Impl::UnsafelyUnwrapPtrForComparison с аргументами wrapped_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1394

```
1393 Возвращает Impl::UnsafelyUnwrapPtrForComparison(wrapped_ptr_)
```

<a id="sym-1991206"></a>

## base::raw_ptr::GetForExtractionAndReset

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1396 · function

```
PA_ALWAYS_INLINE T * base::raw_ptr::GetForExtractionAndReset()
```

AST с фрагментами · строки 1396–1400

```
1397 Объявляет — T* ptr = GetForExtraction();
1398 Фрагмент с неоднозначным синтаксисом — operator=(nullptr)
1398 Операция — ;
1399 Возвращает ptr
```

<a id="sym-1991207"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1409 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const raw_ptr<U,I> & lhs,const raw_ptr<V,I> & rhs)
```

AST · строки 1409–1412

```
1411 Возвращает lhs.GetForComparison() == rhs.GetForComparison()
```

<a id="sym-1991208"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1415 · function

```
PA_ALWAYS_INLINE bool base::operator <(const raw_ptr<U,I> & lhs,const raw_ptr<V,I> & rhs)
```

AST · строки 1415–1418

```
1417 Возвращает lhs.GetForComparison() < rhs.GetForComparison()
```

<a id="sym-1991209"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1421 · function

```
PA_ALWAYS_INLINE bool base::operator >(const raw_ptr<U,I> & lhs,const raw_ptr<V,I> & rhs)
```

AST · строки 1421–1424

```
1423 Возвращает lhs.GetForComparison() > rhs.GetForComparison()
```

<a id="sym-1991210"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1427 · function

```
PA_ALWAYS_INLINE bool base::operator <=(const raw_ptr<U,I> & lhs,const raw_ptr<V,I> & rhs)
```

AST · строки 1427–1430

```
1429 Возвращает lhs.GetForComparison() <= rhs.GetForComparison()
```

<a id="sym-1991211"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1433 · function

```
PA_ALWAYS_INLINE bool base::operator >=(const raw_ptr<U,I> & lhs,const raw_ptr<V,I> & rhs)
```

AST · строки 1433–1436

```
1435 Возвращает lhs.GetForComparison() >= rhs.GetForComparison()
```

<a id="sym-1991212"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1543 · function

```
bool std::less::operator ()(const raw_ptr<T,RawPtrType> & lhs,const raw_ptr<T,RawPtrType> & rhs) const
```

AST · строки 1543–1547

```
1545 Вызывает Impl::IncrementLessCountForTest()
1546 Возвращает lhs < rhs
```

<a id="sym-1991213"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1549 · function

```
bool std::less::operator ()(T * lhs,const raw_ptr<T,RawPtrType> & rhs) const
```

AST · строки 1549–1552

```
1550 Вызывает Impl::IncrementLessCountForTest()
1551 Возвращает lhs < rhs
```

<a id="sym-1991214"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr.h, строка 1554 · function

```
bool std::less::operator ()(const raw_ptr<T,RawPtrType> & lhs,T * rhs) const
```

AST · строки 1554–1557

```
1555 Вызывает Impl::IncrementLessCountForTest()
1556 Возвращает lhs < rhs
```

<a id="sym-1991215"></a>

## base::RawPtrAsanBoundArgTracker::GetProtectedArgPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 52 · prototype

```
uintptr_t base::RawPtrAsanBoundArgTracker::GetProtectedArgPtr(uintptr_t ptr)
```

Комментарий исходника

```
Check whether ptr is an address inside an allocation pointed to by one of
the currently protected callback arguments. If it is, then this function
returns the base address of that allocation, otherwise it returns 0.
```

<a id="sym-1991216"></a>

## base::RawPtrAsanBoundArgTracker::Add

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 58 · prototype

```
void base::RawPtrAsanBoundArgTracker::Add(uintptr_t pointer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-1992.md#sym-1991220) · [строка 84](symbols-1992.md#sym-1991221)

<a id="sym-1991217"></a>

## base::RawPtrAsanBoundArgTracker::RawPtrAsanBoundArgTracker

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 60 · prototype

```
base::RawPtrAsanBoundArgTracker::RawPtrAsanBoundArgTracker()
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается RawPtrAsanBoundArgTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991218"></a>

## base::RawPtrAsanBoundArgTracker::~RawPtrAsanBoundArgTracker

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 61 · prototype

```
base::RawPtrAsanBoundArgTracker::~RawPtrAsanBoundArgTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991219"></a>

## base::RawPtrAsanBoundArgTracker::AddArg

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 65 · function

```
void base::RawPtrAsanBoundArgTracker::AddArg(const T & arg)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1991220"></a>

## base::RawPtrAsanBoundArgTracker::AddArg

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 73 · function

```
void base::RawPtrAsanBoundArgTracker::AddArg(const internal::UnretainedWrapper<T,Impl> & arg)
```

AST · строки 73–77

```
74 Если (raw_ptr_traits::IsSupportedType<T>::value)
75   Вызывает Add(reinterpret_cast<uintptr_t>(arg.get()))
```

<a id="sym-1991221"></a>

## base::RawPtrAsanBoundArgTracker::AddArg

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 82 · function

```
void base::RawPtrAsanBoundArgTracker::AddArg(const internal::UnretainedRefWrapper<T,IsSupportedType> & arg)
```

AST · строки 82–86

```
83 Если (IsSupportedType)
84   Вызывает Add(reinterpret_cast<uintptr_t>(&arg.get()))
```

<a id="sym-1991222"></a>

## base::RawPtrAsanBoundArgTracker::AddArgs

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 89 · function

```
void base::RawPtrAsanBoundArgTracker::AddArgs(Args &&...args)
```

AST · строки 89–93

```
90 Если (enabled_)
91   Операция — (AddArg(std::forward<Args>(args)), ...)
```

<a id="sym-1991223"></a>

## base::RawPtrAsanBoundArgTracker::CurrentProtectedArgs

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_bound_arg_tracker.h, строка 97 · prototype

```
ThreadLocalPointer<ProtectedArgsVector> & base::RawPtrAsanBoundArgTracker::CurrentProtectedArgs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991224"></a>

## base::RawPtrAsanService::Configure

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 35 · prototype

```
void base::RawPtrAsanService::Configure(EnableDereferenceCheck,EnableExtractionCheck,EnableInstantiationCheck)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991225"></a>

## base::RawPtrAsanService::IsSupportedAllocation

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 39 · prototype

```
bool base::RawPtrAsanService::IsSupportedAllocation(void *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991226"></a>

## base::RawPtrAsanService::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 41 · function

```
bool base::RawPtrAsanService::IsEnabled() const
```

Результат определяет оператор == для левого операнда mode_ и правого операнда Mode::kEnabled.

AST · строки 41–41

```
41 Возвращает mode_ == Mode::kEnabled
```

<a id="sym-1991227"></a>

## base::RawPtrAsanService::is_dereference_check_enabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 44 · function

```
base::RawPtrAsanService::is_dereference_check_enabled() const
```

AST · строки 44–46

```
45 Возвращает is_dereference_check_enabled_
```

<a id="sym-1991228"></a>

## base::RawPtrAsanService::is_extraction_check_enabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 49 · function

```
base::RawPtrAsanService::is_extraction_check_enabled() const
```

AST · строки 49–51

```
50 Возвращает is_extraction_check_enabled_
```

<a id="sym-1991229"></a>

## base::RawPtrAsanService::is_instantiation_check_enabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 54 · function

```
base::RawPtrAsanService::is_instantiation_check_enabled() const
```

AST · строки 54–56

```
55 Возвращает is_instantiation_check_enabled_
```

<a id="sym-1991230"></a>

## base::RawPtrAsanService::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 58 · function

```
base::RawPtrAsanService::GetInstance()
```

Границы Ctags · строки 58–60

```
59 Возвращает instance_
```

<a id="sym-1991231"></a>

## base::RawPtrAsanService::SetPendingReport

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 62 · prototype

```
void base::RawPtrAsanService::SetPendingReport(ReportType type,const volatile void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991232"></a>

## base::RawPtrAsanService::Log

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 63 · prototype

```
void base::RawPtrAsanService::Log(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991233"></a>

## base::RawPtrAsanService::GetPendingReport

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 78 · prototype

```
PendingReport & base::RawPtrAsanService::GetPendingReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991234"></a>

## base::RawPtrAsanService::GetShadow

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 80 · prototype

```
uint8_t * base::RawPtrAsanService::GetShadow(void * ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991235"></a>

## base::RawPtrAsanService::MallocHook

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 82 · prototype

```
void base::RawPtrAsanService::MallocHook(const volatile void *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991236"></a>

## base::RawPtrAsanService::FreeHook

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 83 · function

```
void base::RawPtrAsanService::FreeHook(const volatile void *)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1991237"></a>

## base::RawPtrAsanService::ErrorReportCallback

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ptr_asan_service.h, строка 84 · prototype

```
void base::RawPtrAsanService::ErrorReportCallback(const char * report)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991238"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 73 · function

```
PA_ALWAYS_INLINE base::raw_ref::raw_ref(T & p)
```

Границы Ctags · строки 73–74

```
74 Пустое тело функции.
```

<a id="sym-1991239"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 76 · function

```
PA_ALWAYS_INLINE raw_ref & base::raw_ref::operator =(T & p)
```

Границы Ctags с фрагментами · строки 76–79

```
77 Вызывает inner_.operator=(&p)
78 Возвращает *this
```

<a id="sym-1991240"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 82 · prototype

```
base::raw_ref::raw_ref(const T && p)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991241"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 83 · prototype

```
raw_ref & base::raw_ref::operator =(const T && p)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991242"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 85 · function

```
PA_ALWAYS_INLINE base::raw_ref::raw_ref(const raw_ref & p)
```

Границы Ctags · строки 85–87

```
86 Вызывает PA_RAW_PTR_CHECK(inner_.get())
```

<a id="sym-1991243"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 89 · function

```
PA_ALWAYS_INLINE base::raw_ref::raw_ref(raw_ref && p)
```

Границы Ctags · строки 89–93

```
90 Вызывает PA_RAW_PTR_CHECK(inner_.get())
91 Если (need_clear_after_move)
92   Записывает в p.inner_ значение nullptr
```

<a id="sym-1991244"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 95 · function

```
PA_ALWAYS_INLINE raw_ref & base::raw_ref::operator =(const raw_ref & p)
```

Границы Ctags с фрагментами · строки 95–99

```
96 Вызывает PA_RAW_PTR_CHECK(p.inner_.get())
97 Вызывает inner_.operator=(p.inner_)
98 Возвращает *this
```

<a id="sym-1991245"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 101 · function

```
PA_ALWAYS_INLINE raw_ref & base::raw_ref::operator =(raw_ref && p)
```

Границы Ctags с фрагментами · строки 101–107

```
102 Вызывает PA_RAW_PTR_CHECK(p.inner_.get())
103 Вызывает inner_.operator=(std::move(p.inner_))
104 Если (need_clear_after_move)
105   Записывает в p.inner_ значение nullptr
106 Возвращает *this
```

<a id="sym-1991246"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 112 · function

```
PA_ALWAYS_INLINE base::raw_ref::raw_ref(const raw_ref<U,RawPtrType> & p)
```

Границы Ctags · строки 112–115

```
114 Вызывает PA_RAW_PTR_CHECK(inner_.get())
```

<a id="sym-1991247"></a>

## base::raw_ref::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 119 · function

```
PA_ALWAYS_INLINE base::raw_ref::raw_ref(raw_ref<U,RawPtrType> && p)
```

Границы Ctags · строки 119–124

```
121 Вызывает PA_RAW_PTR_CHECK(inner_.get())
122 Если (need_clear_after_move)
123   Записывает в p.inner_ значение nullptr
```

<a id="sym-1991248"></a>

## base::raw_ref::from_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 126 · function

```
PA_ALWAYS_INLINE raw_ref base::raw_ref::from_ptr(T * ptr)
```

AST · строки 126–129

```
127 Вызывает PA_RAW_PTR_CHECK(ptr)
128 Возвращает raw_ref(*ptr)
```

<a id="sym-1991249"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 133 · function

```
PA_ALWAYS_INLINE raw_ref & base::raw_ref::operator =(const raw_ref<U,RawPtrType> & p)
```

Границы Ctags с фрагментами · строки 133–138

```
135 Вызывает PA_RAW_PTR_CHECK(p.inner_.get())
136 Вызывает inner_.operator=(p.inner_)
137 Возвращает *this
```

<a id="sym-1991250"></a>

## base::raw_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 140 · function

```
PA_ALWAYS_INLINE raw_ref & base::raw_ref::operator =(raw_ref<U,RawPtrType> && p)
```

Границы Ctags с фрагментами · строки 140–146

```
141 Вызывает PA_RAW_PTR_CHECK(p.inner_.get())
142 Вызывает inner_.operator=(std::move(p.inner_))
143 Если (need_clear_after_move)
144   Записывает в p.inner_ значение nullptr
145 Возвращает *this
```

<a id="sym-1991251"></a>

## base::raw_ref::operator *

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 148 · function

```
PA_ALWAYS_INLINE T & base::raw_ref::operator *() const
```

Границы Ctags с фрагментами · строки 148–151

```
149 Вызывает PA_RAW_PTR_CHECK(inner_.get())
150 Возвращает inner_.operator*()
```

<a id="sym-1991252"></a>

## base::raw_ref::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 157 · function

```
PA_ALWAYS_INLINE T & base::raw_ref::get() const
```

Границы Ctags · строки 157–160

```
158 Вызывает PA_RAW_PTR_CHECK(inner_.get())
159 Возвращает *inner_.get()
```

<a id="sym-1991253"></a>

## base::raw_ref::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 162 · function

```
PA_ALWAYS_INLINE T * base::raw_ref::operator ->() const
```

Границы Ctags с фрагментами · строки 162–165

```
163 Вызывает PA_RAW_PTR_CHECK(inner_.get())
164 Возвращает inner_.operator->()
```

<a id="sym-1991254"></a>

## base::raw_ref::operator &

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 167 · function

```
PA_ALWAYS_INLINE T * base::raw_ref::operator &() const
```

Границы Ctags · строки 167–170

```
168 Вызывает PA_RAW_PTR_CHECK(inner_.get())
169 Возвращает inner_.get()
```

<a id="sym-1991255"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 172 · function

```
PA_ALWAYS_INLINE void base::swap(raw_ref & lhs,raw_ref & rhs)
```

AST · строки 172–176

```
173 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
174 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
175 Вызывает swap(lhs.inner_, rhs.inner_)
```

<a id="sym-1991256"></a>

## base::raw_ref::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 182 · function

```
perfetto::check_traced_value_support<U>::type base::raw_ref::WriteIntoTrace(perfetto::TracedValue && context) const
```

AST · строки 182–186

```
184 Вызывает PA_RAW_PTR_CHECK(inner_.get())
185 Вызывает inner_.WriteIntoTrace(std::move(context))
```

<a id="sym-1991257"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 190 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 190–195

```
192 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
193 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
194 Возвращает lhs.inner_ == rhs.inner_
```

<a id="sym-1991258"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 197 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 197–202

```
199 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
200 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
201 Возвращает lhs.inner_ != rhs.inner_
```

<a id="sym-1991259"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 204 · function

```
PA_ALWAYS_INLINE bool base::operator <(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 204–209

```
206 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
207 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
208 Возвращает lhs.inner_ < rhs.inner_
```

<a id="sym-1991260"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 211 · function

```
PA_ALWAYS_INLINE bool base::operator >(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 211–216

```
213 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
214 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
215 Возвращает lhs.inner_ > rhs.inner_
```

<a id="sym-1991261"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 218 · function

```
PA_ALWAYS_INLINE bool base::operator <=(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 218–223

```
220 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
221 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
222 Возвращает lhs.inner_ <= rhs.inner_
```

<a id="sym-1991262"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 225 · function

```
PA_ALWAYS_INLINE bool base::operator >=(const raw_ref & lhs,const raw_ref<U,RawPtrType> & rhs)
```

AST · строки 225–230

```
227 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
228 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
229 Возвращает lhs.inner_ >= rhs.inner_
```

<a id="sym-1991263"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 233 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const raw_ref & lhs,const U & rhs)
```

AST · строки 233–236

```
234 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
235 Возвращает lhs.inner_ == &rhs
```

<a id="sym-1991264"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 238 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const raw_ref & lhs,const U & rhs)
```

AST · строки 238–241

```
239 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
240 Возвращает lhs.inner_ != &rhs
```

<a id="sym-1991265"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 243 · function

```
PA_ALWAYS_INLINE bool base::operator <(const raw_ref & lhs,const U & rhs)
```

AST · строки 243–246

```
244 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
245 Возвращает lhs.inner_ < &rhs
```

<a id="sym-1991266"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 248 · function

```
PA_ALWAYS_INLINE bool base::operator >(const raw_ref & lhs,const U & rhs)
```

AST · строки 248–251

```
249 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
250 Возвращает lhs.inner_ > &rhs
```

<a id="sym-1991267"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 253 · function

```
PA_ALWAYS_INLINE bool base::operator <=(const raw_ref & lhs,const U & rhs)
```

AST · строки 253–256

```
254 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
255 Возвращает lhs.inner_ <= &rhs
```

<a id="sym-1991268"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 258 · function

```
PA_ALWAYS_INLINE bool base::operator >=(const raw_ref & lhs,const U & rhs)
```

AST · строки 258–261

```
259 Вызывает PA_RAW_PTR_CHECK(lhs.inner_.get())
260 Возвращает lhs.inner_ >= &rhs
```

<a id="sym-1991269"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 264 · function

```
PA_ALWAYS_INLINE bool base::operator ==(const U & lhs,const raw_ref & rhs)
```

AST · строки 264–267

```
265 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
266 Возвращает &lhs == rhs.inner_
```

<a id="sym-1991270"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 269 · function

```
PA_ALWAYS_INLINE bool base::operator !=(const U & lhs,const raw_ref & rhs)
```

AST · строки 269–272

```
270 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
271 Возвращает &lhs != rhs.inner_
```

<a id="sym-1991271"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 274 · function

```
PA_ALWAYS_INLINE bool base::operator <(const U & lhs,const raw_ref & rhs)
```

AST · строки 274–277

```
275 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
276 Возвращает &lhs < rhs.inner_
```

<a id="sym-1991272"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 279 · function

```
PA_ALWAYS_INLINE bool base::operator >(const U & lhs,const raw_ref & rhs)
```

AST · строки 279–282

```
280 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
281 Возвращает &lhs > rhs.inner_
```

<a id="sym-1991273"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 284 · function

```
PA_ALWAYS_INLINE bool base::operator <=(const U & lhs,const raw_ref & rhs)
```

AST · строки 284–287

```
285 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
286 Возвращает &lhs <= rhs.inner_
```

<a id="sym-1991274"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 289 · function

```
PA_ALWAYS_INLINE bool base::operator >=(const U & lhs,const raw_ref & rhs)
```

AST · строки 289–292

```
290 Вызывает PA_RAW_PTR_CHECK(rhs.inner_.get())
291 Возвращает &lhs >= rhs.inner_
```

<a id="sym-1991275"></a>

## base::raw_ref

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 303 · prototype

```
base::raw_ref(T)
```

Комментарий исходника

```
CTAD deduction guide.
```

<a id="sym-1991276"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 342 · function

```
bool std::less::operator ()(const raw_ref<T,RawPtrType> & lhs,const raw_ref<T,RawPtrType> & rhs) const
```

AST · строки 342–346

```
344 Вызывает Impl::IncrementLessCountForTest()
345 Возвращает lhs < rhs
```

<a id="sym-1991277"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 348 · function

```
bool std::less::operator ()(T & lhs,const raw_ref<T,RawPtrType> & rhs) const
```

AST · строки 348–351

```
349 Вызывает Impl::IncrementLessCountForTest()
350 Возвращает lhs < rhs
```

<a id="sym-1991278"></a>

## std::less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/raw_ref.h, строка 353 · function

```
bool std::less::operator ()(const raw_ref<T,RawPtrType> & lhs,T & rhs) const
```

AST · строки 353–356

```
354 Вызывает Impl::IncrementLessCountForTest()
355 Возвращает lhs < rhs
```

<a id="sym-1991279"></a>

## base::ReadOnlySharedMemoryRegion::Create

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 37 · prototype

```
MappedReadOnlyRegion base::ReadOnlySharedMemoryRegion::Create(size_t size,SharedMemoryMapper * mapper=nullptr)
```

Комментарий исходника

```
Creates a new ReadOnlySharedMemoryRegion instance of a given size along
with the WritableSharedMemoryMapping which provides the only way to modify
the content of the newly created region. The returned region and mapping
are guaranteed to either be both valid or both invalid. Use
|MappedReadOnlyRegion::IsValid()| as a shortcut for checking creation
success.

This means that the caller's process is the only process that can modify
the region content. If you need to pass write access to another process,
consider using WritableSharedMemoryRegion or UnsafeSharedMemoryRegion.
```

<a id="sym-1991280"></a>

## base::ReadOnlySharedMemoryRegion::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 47 · prototype

```
ReadOnlySharedMemoryRegion base::ReadOnlySharedMemoryRegion::Deserialize(subtle::PlatformSharedMemoryRegion handle)
```

Комментарий исходника

```
Returns a ReadOnlySharedMemoryRegion built from a platform-specific handle
that was taken from another ReadOnlySharedMemoryRegion instance. Returns an
invalid region iff the |handle| is invalid. CHECK-fails if the |handle|
isn't read-only.
This should be used only by the code passing handles across process
boundaries.
```

<a id="sym-1991281"></a>

## base::ReadOnlySharedMemoryRegion::TakeHandleForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 54 · prototype

```
subtle::PlatformSharedMemoryRegion base::ReadOnlySharedMemoryRegion::TakeHandleForSerialization(ReadOnlySharedMemoryRegion region)
```

Комментарий исходника

```
Extracts a platform handle from the region. Ownership is transferred to the
returned region object.
This should be used only for sending the handle from the current process to
another.
```

<a id="sym-1991282"></a>

## base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 58 · prototype

```
base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991283"></a>

## base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 61 · prototype

```
base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion(ReadOnlySharedMemoryRegion &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991284"></a>

## base::ReadOnlySharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 62 · prototype

```
ReadOnlySharedMemoryRegion & base::ReadOnlySharedMemoryRegion::operator =(ReadOnlySharedMemoryRegion &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991285"></a>

## base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 64 · prototype

```
base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion(const ReadOnlySharedMemoryRegion &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991286"></a>

## base::ReadOnlySharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 65 · prototype

```
ReadOnlySharedMemoryRegion & base::ReadOnlySharedMemoryRegion::operator =(const ReadOnlySharedMemoryRegion &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991287"></a>

## base::ReadOnlySharedMemoryRegion::~ReadOnlySharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 70 · prototype

```
base::ReadOnlySharedMemoryRegion::~ReadOnlySharedMemoryRegion()
```

Комментарий исходника

```
Destructor closes shared memory region if valid.
All created mappings will remain valid.
```

<a id="sym-1991288"></a>

## base::ReadOnlySharedMemoryRegion::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 76 · prototype

```
ReadOnlySharedMemoryRegion base::ReadOnlySharedMemoryRegion::Duplicate() const
```

Комментарий исходника

```
Duplicates the underlying platform handle and creates a new
ReadOnlySharedMemoryRegion instance that owns this handle. Returns a valid
ReadOnlySharedMemoryRegion on success, invalid otherwise. The current
region instance remains valid in any case.
```

<a id="sym-1991289"></a>

## base::ReadOnlySharedMemoryRegion::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 84 · prototype

```
ReadOnlySharedMemoryMapping base::ReadOnlySharedMemoryRegion::Map(SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Maps the shared memory region into the caller's address space with
read-only access. The mapped address is guaranteed to have an alignment of
at least |subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment|.
Returns a valid ReadOnlySharedMemoryMapping instance on success, invalid
otherwise. A custom |SharedMemoryMapper| for mapping (and later unmapping)
the region can be provided using the optional |mapper| parameter.
```

<a id="sym-1991290"></a>

## base::ReadOnlySharedMemoryRegion::MapAt

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 96 · prototype

```
ReadOnlySharedMemoryMapping base::ReadOnlySharedMemoryRegion::MapAt(uint64_t offset,size_t size,SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Similar to `Map()`, but maps only `size` bytes of the shared memory block
at byte `offset`. Returns an invalid mapping if requested bytes are out of
the region limits.

`offset` does not need to be aligned; if `offset` is not a multiple of
`subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment`, then the
returned mapping will not respect alignment either. Internally, `offset`
and `size` are still first adjusted to respect alignment when mapping in
the shared memory region, but the returned mapping will be "unadjusted" to
match the exact `offset` and `size` requested.
```

<a id="sym-1991291"></a>

## base::ReadOnlySharedMemoryRegion::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 101 · prototype

```
bool base::ReadOnlySharedMemoryRegion::IsValid() const
```

Комментарий исходника

```
Whether the underlying platform handle is valid.
```

<a id="sym-1991292"></a>

## base::ReadOnlySharedMemoryRegion::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 104 · function

```
size_t base::ReadOnlySharedMemoryRegion::GetSize() const
```

AST · строки 104–107

```
105 Вызывает DCHECK(IsValid())
106 Возвращает handle_.GetSize()
```

<a id="sym-1991293"></a>

## base::ReadOnlySharedMemoryRegion::GetGUID

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 110 · function

```
const UnguessableToken & base::ReadOnlySharedMemoryRegion::GetGUID() const
```

Границы Ctags · строки 110–113

```
111 Вызывает DCHECK(IsValid())
112 Возвращает handle_.GetGUID()
```

<a id="sym-1991294"></a>

## base::ReadOnlySharedMemoryRegion::GetPlatformHandle

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 117 · function

```
subtle::PlatformSharedMemoryHandle base::ReadOnlySharedMemoryRegion::GetPlatformHandle() const
```

AST · строки 117–120

```
118 Вызывает DCHECK(IsValid())
119 Возвращает handle_.GetPlatformHandle()
```

<a id="sym-1991295"></a>

## base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 125 · prototype

```
base::ReadOnlySharedMemoryRegion::ReadOnlySharedMemoryRegion(subtle::PlatformSharedMemoryRegion handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991296"></a>

## base::ReadOnlySharedMemoryRegion::set_create_hook

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 128 · function

```
void base::ReadOnlySharedMemoryRegion::set_create_hook(CreateFunction * hook)
```

Выполняет присваивание create_hook_ из hook. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в create_hook_ значение hook
```

<a id="sym-1991297"></a>

## base::MappedReadOnlyRegion::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/read_only_shared_memory_region.h, строка 142 · function

```
bool base::MappedReadOnlyRegion::IsValid() const
```

AST · строки 142–145

```
143 Вызывает DCHECK_EQ(region.IsValid(), mapping.IsValid())
144 Возвращает region.IsValid() && mapping.IsValid()
```

<a id="sym-1991298"></a>

## base::subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 31 · prototype

```
base::subtle::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991299"></a>

## base::subtle::RefCountedBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 32 · prototype

```
RefCountedBase & base::subtle::RefCountedBase::operator =(const RefCountedBase &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991300"></a>

## base::subtle::RefCountedBase::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 34 · function

```
bool base::subtle::RefCountedBase::HasOneRef() const
```

Результат определяет оператор == для левого операнда ref_count_ и правого операнда 1.

AST · строки 34–34

```
34 Возвращает ref_count_ == 1
```

<a id="sym-1991301"></a>

## base::subtle::RefCountedBase::HasAtLeastOneRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 35 · function

```
bool base::subtle::RefCountedBase::HasAtLeastOneRef() const
```

Результат определяет оператор >= для левого операнда ref_count_ и правого операнда 1.

AST · строки 35–35

```
35 Возвращает ref_count_ >= 1
```

<a id="sym-1991302"></a>

## base::subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 38 · function

```
base::subtle::RefCountedBase::RefCountedBase(StartRefCountFromZeroTag)
```

AST · строки 38–42

```
39 Ветка препроцессора — #if DCHECK_IS_ON()
40   Вызывает sequence_checker_.DetachFromSequence()
```

<a id="sym-1991303"></a>

## base::subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 44 · function

```
base::subtle::RefCountedBase::RefCountedBase(StartRefCountFromOneTag)
```

AST · строки 44–49

```
44 Инициализирует — : ref_count_(1)
45 Ветка препроцессора — #if DCHECK_IS_ON()
46   Записывает в needs_adopt_ref_ значение true
47   Вызывает sequence_checker_.DetachFromSequence()
```

<a id="sym-1991304"></a>

## base::subtle::RefCountedBase::~RefCountedBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 51 · function

```
base::subtle::RefCountedBase::~RefCountedBase()
```

AST · строки 51–56

```
52 Ветка препроцессора — #if DCHECK_IS_ON()
54   Вызывает DCHECK(in_dtor_)
```

<a id="sym-1991305"></a>

## base::subtle::RefCountedBase::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 58 · function

```
void base::subtle::RefCountedBase::AddRef() const
```

AST · строки 58–71

```
59 Ветка препроцессора — #if DCHECK_IS_ON()
60   Вызывает DCHECK(!in_dtor_)
64   Вызывает DCHECK(!needs_adopt_ref_)
65   Если (ref_count_ >= 1)
66     Вызывает DCHECK(CalledOnValidSequence())
70 Вызывает AddRefImpl()
```

<a id="sym-1991306"></a>

## base::subtle::RefCountedBase::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 74 · function

```
bool base::subtle::RefCountedBase::Release() const
```

AST · строки 74–89

```
75 Вызывает ReleaseImpl()
77 Ветка препроцессора — #if DCHECK_IS_ON()
78   Вызывает DCHECK(!in_dtor_)
79   Если (ref_count_ == 0)
80     Записывает в in_dtor_ значение true
82   Если (ref_count_ >= 1)
83     Вызывает DCHECK(CalledOnValidSequence())
84   Если (ref_count_ == 1)
85     Вызывает sequence_checker_.DetachFromSequence()
88 Возвращает ref_count_ == 0
```

<a id="sym-1991307"></a>

## base::subtle::RefCountedBase::IsOnValidSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 104 · function

```
bool base::subtle::RefCountedBase::IsOnValidSequence() const
```

AST · строки 104–110

```
105 Ветка препроцессора — #if DCHECK_IS_ON()
106   Возвращает ref_count_ <= 1 || CalledOnValidSequence()
107   Ветка препроцессора — #else
108     Возвращает true
```

<a id="sym-1991308"></a>

## base::subtle::RefCountedBase::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 116 · prototype

```
base::subtle::RefCountedBase::FRIEND_TEST_ALL_PREFIXES(RefCountedDeathTest,TestOverflowCheck)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1991309"></a>

## base::subtle::RefCountedBase::Adopted

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 118 · function

```
void base::subtle::RefCountedBase::Adopted() const
```

AST · строки 118–123

```
119 Ветка препроцессора — #if DCHECK_IS_ON()
120   Вызывает DCHECK(needs_adopt_ref_)
121   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1991310"></a>

## base::subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 126 · prototype

```
void base::subtle::RefCountedBase::AddRefImpl() const
```

[Разбор связанной реализации](symbols-1992.md#sym-1991312)

<a id="sym-1991311"></a>

## base::subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 127 · prototype

```
void base::subtle::RefCountedBase::ReleaseImpl() const
```

[Разбор связанной реализации](symbols-1992.md#sym-1991313)

<a id="sym-1991312"></a>

## base::subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 129 · function

```
void base::subtle::RefCountedBase::AddRefImpl() const
```

AST · строки 129–129

```
129 Операция — ++ref_count_
```

<a id="sym-1991313"></a>

## base::subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 130 · function

```
void base::subtle::RefCountedBase::ReleaseImpl() const
```

AST · строки 130–130

```
130 Операция — --ref_count_
```

<a id="sym-1991314"></a>

## base::subtle::RefCountedBase::CalledOnValidSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 134 · prototype

```
bool base::subtle::RefCountedBase::CalledOnValidSequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991315"></a>

## base::subtle::RefCountedBase::DFAKE_MUTEX

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 147 · prototype

```
base::subtle::RefCountedBase::DFAKE_MUTEX(add_release_)
```

[Одноимённые определения макроса](macros.md#macro-466)

<a id="sym-1991316"></a>

## base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 152 · prototype

```
base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991317"></a>

## base::subtle::RefCountedThreadSafeBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 153 · prototype

```
RefCountedThreadSafeBase & base::subtle::RefCountedThreadSafeBase::operator =(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991318"></a>

## base::subtle::RefCountedThreadSafeBase::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 155 · prototype

```
bool base::subtle::RefCountedThreadSafeBase::HasOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991319"></a>

## base::subtle::RefCountedThreadSafeBase::HasAtLeastOneRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 156 · prototype

```
bool base::subtle::RefCountedThreadSafeBase::HasAtLeastOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991320"></a>

## base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 159 · function

```
base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromZeroTag)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1991321"></a>

## base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 160 · function

```
base::subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromOneTag)
```

AST · строки 160–165

```
161 Инициализирует — : ref_count_(1)
162 Ветка препроцессора — #if DCHECK_IS_ON()
163   Записывает в needs_adopt_ref_ значение true
```

<a id="sym-1991322"></a>

## base::subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 168 · prototype

```
base::subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991323"></a>

## base::subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 170 · prototype

```
base::subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991324"></a>

## base::subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 184 · function

```
bool base::subtle::RefCountedThreadSafeBase::Release() const
```

Возвращает результат ReleaseImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает ReleaseImpl()
```

<a id="sym-1991325"></a>

## base::subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 185 · function

```
void base::subtle::RefCountedThreadSafeBase::AddRef() const
```

Передаёт управление AddRefImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает AddRefImpl()
```

<a id="sym-1991326"></a>

## base::subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 186 · function

```
void base::subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Передаёт управление AddRefWithCheckImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–186

```
186 Вызывает AddRefWithCheckImpl()
```

<a id="sym-1991327"></a>

## base::subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 189 · prototype

```
bool base::subtle::RefCountedThreadSafeBase::Release() const
```

[Разбор связанной реализации](symbols-1992.md#sym-1991324)

Комментарий исходника

```
Returns true if the object should self-delete.
```

<a id="sym-1991328"></a>

## base::subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 190 · prototype

```
void base::subtle::RefCountedThreadSafeBase::AddRef() const
```

[Разбор связанной реализации](symbols-1992.md#sym-1991325)

<a id="sym-1991329"></a>

## base::subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 191 · prototype

```
void base::subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

[Разбор связанной реализации](symbols-1992.md#sym-1991326)

<a id="sym-1991330"></a>

## base::subtle::RefCountedThreadSafeBase::Adopted

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 198 · function

```
void base::subtle::RefCountedThreadSafeBase::Adopted() const
```

AST · строки 198–203

```
199 Ветка препроцессора — #if DCHECK_IS_ON()
200   Вызывает DCHECK(needs_adopt_ref_)
201   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1991331"></a>

## base::subtle::RefCountedThreadSafeBase::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 205 · function

```
ALWAYS_INLINE void base::subtle::RefCountedThreadSafeBase::AddRefImpl() const
```

AST · строки 205–214

```
206 Ветка препроцессора — #if DCHECK_IS_ON()
207   Вызывает DCHECK(!in_dtor_)
211   Вызывает DCHECK(!needs_adopt_ref_)
213 Вызывает ref_count_.Increment()
```

<a id="sym-1991332"></a>

## base::subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 216 · function

```
ALWAYS_INLINE void base::subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl() const
```

AST · строки 216–225

```
217 Ветка препроцессора — #if DCHECK_IS_ON()
218   Вызывает DCHECK(!in_dtor_)
222   Вызывает DCHECK(!needs_adopt_ref_)
224 Вызывает CHECK_GT(ref_count_.Increment(), 0)
```

<a id="sym-1991333"></a>

## base::subtle::RefCountedThreadSafeBase::ReleaseImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 227 · function

```
ALWAYS_INLINE bool base::subtle::RefCountedThreadSafeBase::ReleaseImpl() const
```

AST · строки 227–239

```
228 Ветка препроцессора — #if DCHECK_IS_ON()
229   Вызывает DCHECK(!in_dtor_)
230   Вызывает DCHECK(!ref_count_.IsZero())
232 Если (!ref_count_.Decrement())
233   Ветка препроцессора — #if DCHECK_IS_ON()
234     Записывает в in_dtor_ значение true
236   Возвращает true
238 Возвращает false
```

<a id="sym-1991334"></a>

## base::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 263 · prototype

```
base::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess()
```

Вхождение вызова · строки 263–263

```
263 В теле другой функции вызывается ScopedAllowCrossThreadRefCountAccess(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991335"></a>

## base::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 264 · prototype

```
base::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991336"></a>

## base::DefaultRefCountedTraits::Destruct

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 326 · function

```
void base::DefaultRefCountedTraits::Destruct(const T * x)
```

AST · строки 326–328

```
327 Вызывает RefCounted<T, DefaultRefCountedTraits>::DeleteInternal(x)
```

<a id="sym-1991337"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 337 · function

```
base::RefCounted::RefCounted()
```

AST · строки 337–337

```
337 Инициализирует — : subtle::RefCountedBase(T::kRefCountPreference)
337 Пустое тело функции.
```

<a id="sym-1991338"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 339 · prototype

```
base::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991339"></a>

## base::RefCounted::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 340 · prototype

```
RefCounted & base::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 340–340

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991340"></a>

## base::RefCounted::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 342 · function

```
void base::RefCounted::AddRef() const
```

Передаёт управление subtle::RefCountedBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–344

```
343 Вызывает subtle::RefCountedBase::AddRef()
```

<a id="sym-1991341"></a>

## base::RefCounted::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 346 · function

```
void base::RefCounted::Release() const
```

AST · строки 346–355

```
347 Если (subtle::RefCountedBase::Release())
351   Вызывает ANALYZER_SKIP_THIS_PATH()
353   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1991342"></a>

## base::RefCounted::~RefCounted

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 358 · prototype

```
base::RefCounted::~RefCounted()
```

Явное объявление · строки 358–358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991343"></a>

## base::RefCounted::DeleteInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 363 · function

```
void base::RefCounted::DeleteInternal(const U * x)
```

AST · строки 363–365

```
364 Операция — delete x
```

<a id="sym-1991344"></a>

## base::DefaultRefCountedThreadSafeTraits::Destruct

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 375 · function

```
void base::DefaultRefCountedThreadSafeTraits::Destruct(const T * x)
```

AST · строки 375–381

```
379 Вызывает RefCountedThreadSafe<T, DefaultRefCountedThreadSafeTraits>::DeleteInternal(x)
```

<a id="sym-1991345"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 405 · function

```
base::RefCountedThreadSafe::RefCountedThreadSafe()
```

AST · строки 405–406

```
406 Инициализирует — : subtle::RefCountedThreadSafeBase(T::kRefCountPreference)
406 Пустое тело функции.
```

<a id="sym-1991346"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 408 · prototype

```
base::RefCountedThreadSafe::RefCountedThreadSafe(const RefCountedThreadSafe &)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991347"></a>

## base::RefCountedThreadSafe::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 409 · prototype

```
RefCountedThreadSafe & base::RefCountedThreadSafe::operator =(const RefCountedThreadSafe &)
```

Явное объявление · строки 409–409

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991348"></a>

## base::RefCountedThreadSafe::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 411 · function

```
void base::RefCountedThreadSafe::AddRef() const
```

Передаёт управление AddRefImpl с аргументами T::kRefCountPreference. Сам вызов записан как отдельная инструкция.

AST · строки 411–411

```
411 Вызывает AddRefImpl(T::kRefCountPreference)
```

<a id="sym-1991349"></a>

## base::RefCountedThreadSafe::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 413 · function

```
void base::RefCountedThreadSafe::Release() const
```

AST · строки 413–418

```
414 Если (subtle::RefCountedThreadSafeBase::Release())
415   Вызывает ANALYZER_SKIP_THIS_PATH()
416   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1991350"></a>

## base::RefCountedThreadSafe::~RefCountedThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 421 · prototype

```
base::RefCountedThreadSafe::~RefCountedThreadSafe()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991351"></a>

## base::RefCountedThreadSafe::DeleteInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 426 · function

```
void base::RefCountedThreadSafe::DeleteInternal(const U * x)
```

AST · строки 426–428

```
427 Операция — delete x
```

<a id="sym-1991352"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 430 · function

```
void base::RefCountedThreadSafe::AddRefImpl(subtle::StartRefCountFromZeroTag) const
```

Передаёт управление subtle::RefCountedThreadSafeBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–432

```
431 Вызывает subtle::RefCountedThreadSafeBase::AddRef()
```

<a id="sym-1991353"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 434 · function

```
void base::RefCountedThreadSafe::AddRefImpl(subtle::StartRefCountFromOneTag) const
```

Передаёт управление subtle::RefCountedThreadSafeBase::AddRefWithCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 434–436

```
435 Вызывает subtle::RefCountedThreadSafeBase::AddRefWithCheck()
```

<a id="sym-1991354"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 447 · function

```
base::RefCountedData::RefCountedData()
```

AST · строки 447–447

```
447 Инициализирует — : data()
447 Пустое тело функции.
```

<a id="sym-1991355"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 448 · function

```
base::RefCountedData::RefCountedData(const T & in_value)
```

AST · строки 448–448

```
448 Инициализирует — : data(in_value)
448 Пустое тело функции.
```

<a id="sym-1991356"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 449 · function

```
base::RefCountedData::RefCountedData(T && in_value)
```

AST · строки 449–449

```
449 Инициализирует — : data(std::move(in_value))
449 Пустое тело функции.
```

<a id="sym-1991357"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 451 · function

```
base::RefCountedData::RefCountedData(absl::in_place_t,Args &&...args)
```

AST · строки 451–452

```
452 Инициализирует — : data(std::forward<Args>(args)...)
452 Пустое тело функции.
```

<a id="sym-1991358"></a>

## base::RefCountedData::~RefCountedData

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 458 · prototype

```
base::RefCountedData::~RefCountedData()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991359"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 462 · function

```
bool base::operator ==(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

Результат определяет оператор == для левого операнда lhs.data и правого операнда rhs.data.

AST · строки 462–464

```
463 Возвращает lhs.data == rhs.data
```

<a id="sym-1991360"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted.h, строка 467 · function

```
bool base::operator !=(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

AST · строки 467–469

```
468 Возвращает !(lhs == rhs)
```

<a id="sym-1991361"></a>

## base::RefCountedDeleteOnSequence::RefCountedDeleteOnSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 40 · function

```
base::RefCountedDeleteOnSequence::RefCountedDeleteOnSequence(scoped_refptr<SequencedTaskRunner> owning_task_runner)
```

AST · строки 40–45

```
42 Инициализирует — : subtle::RefCountedThreadSafeBase(T::kRefCountPreference), owning_task_runner_(std::move(owning_task_runner))
44 Вызывает DCHECK(owning_task_runner_)
```

<a id="sym-1991362"></a>

## base::RefCountedDeleteOnSequence::RefCountedDeleteOnSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 47 · prototype

```
base::RefCountedDeleteOnSequence::RefCountedDeleteOnSequence(const RefCountedDeleteOnSequence &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991363"></a>

## base::RefCountedDeleteOnSequence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 48 · prototype

```
RefCountedDeleteOnSequence & base::RefCountedDeleteOnSequence::operator =(const RefCountedDeleteOnSequence &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991364"></a>

## base::RefCountedDeleteOnSequence::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 51 · function

```
void base::RefCountedDeleteOnSequence::AddRef() const
```

Передаёт управление AddRefImpl с аргументами T::kRefCountPreference. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает AddRefImpl(T::kRefCountPreference)
```

<a id="sym-1991365"></a>

## base::RefCountedDeleteOnSequence::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 53 · function

```
void base::RefCountedDeleteOnSequence::Release() const
```

AST · строки 53–56

```
54 Если (subtle::RefCountedThreadSafeBase::Release())
55   Вызывает DestructOnSequence()
```

<a id="sym-1991366"></a>

## base::RefCountedDeleteOnSequence::~RefCountedDeleteOnSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 60 · prototype

```
base::RefCountedDeleteOnSequence::~RefCountedDeleteOnSequence()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991367"></a>

## base::RefCountedDeleteOnSequence::owning_task_runner

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 62 · function

```
SequencedTaskRunner * base::RefCountedDeleteOnSequence::owning_task_runner()
```

Возвращает результат owning_task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает owning_task_runner_.get()
```

<a id="sym-1991368"></a>

## base::RefCountedDeleteOnSequence::owning_task_runner

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 65 · function

```
const SequencedTaskRunner * base::RefCountedDeleteOnSequence::owning_task_runner() const
```

Возвращает результат owning_task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает owning_task_runner_.get()
```

<a id="sym-1991369"></a>

## base::RefCountedDeleteOnSequence::DestructOnSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 70 · function

```
void base::RefCountedDeleteOnSequence::DestructOnSequence() const
```

AST · строки 70–76

```
71 Объявляет — const T* t = static_cast<const T*>(this);
72 Если (owning_task_runner_->RunsTasksInCurrentSequence())
73   Операция — delete t
74 Иначе
75   Вызывает owning_task_runner_->DeleteSoon(FROM_HERE, t)
```

<a id="sym-1991370"></a>

## base::RefCountedDeleteOnSequence::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 78 · function

```
void base::RefCountedDeleteOnSequence::AddRefImpl(subtle::StartRefCountFromZeroTag) const
```

Передаёт управление subtle::RefCountedThreadSafeBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–80

```
79 Вызывает subtle::RefCountedThreadSafeBase::AddRef()
```

<a id="sym-1991371"></a>

## base::RefCountedDeleteOnSequence::AddRefImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_delete_on_sequence.h, строка 82 · function

```
void base::RefCountedDeleteOnSequence::AddRefImpl(subtle::StartRefCountFromOneTag) const
```

Передаёт управление subtle::RefCountedThreadSafeBase::AddRefWithCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает subtle::RefCountedThreadSafeBase::AddRefWithCheck()
```

<a id="sym-1991372"></a>

## base::RefCountedMemory::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 31 · prototype

```
const unsigned char * base::RefCountedMemory::front() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991373"></a>

## base::RefCountedMemory::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 34 · prototype

```
size_t base::RefCountedMemory::size() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991374"></a>

## base::RefCountedMemory::Equals

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 37 · prototype

```
bool base::RefCountedMemory::Equals(const scoped_refptr<RefCountedMemory> & other) const
```

Комментарий исходника

```
Returns true if |other| is byte for byte equal.
```

<a id="sym-1991375"></a>

## base::RefCountedMemory::front_as

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 40 · function

```
const T * base::RefCountedMemory::front_as() const
```

AST · строки 40–42

```
41 Возвращает reinterpret_cast<const T*>(front())
```

<a id="sym-1991376"></a>

## base::RefCountedMemory::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 46 · function

```
const unsigned char * base::RefCountedMemory::data() const
```

Возвращает результат front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает front()
```

<a id="sym-1991377"></a>

## base::RefCountedMemory::RefCountedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 50 · prototype

```
base::RefCountedMemory::RefCountedMemory()
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается RefCountedMemory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991378"></a>

## base::RefCountedMemory::~RefCountedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 51 · prototype

```
base::RefCountedMemory::~RefCountedMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991379"></a>

## base::RefCountedStaticMemory::RefCountedStaticMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 58 · function

```
base::RefCountedStaticMemory::RefCountedStaticMemory()
```

AST · строки 58–58

```
58 Инициализирует — : data_(nullptr), length_(0)
58 Пустое тело функции.
```

<a id="sym-1991380"></a>

## base::RefCountedStaticMemory::RefCountedStaticMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 59 · function

```
base::RefCountedStaticMemory::RefCountedStaticMemory(const void * data,size_t length)
```

AST · строки 59–61

```
60 Инициализирует — : data_(static_cast<const unsigned char*>(length ? data : nullptr)), length_(length)
61 Пустое тело функции.
```

<a id="sym-1991381"></a>

## base::RefCountedStaticMemory::RefCountedStaticMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 63 · prototype

```
base::RefCountedStaticMemory::RefCountedStaticMemory(const RefCountedStaticMemory &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991382"></a>

## base::RefCountedStaticMemory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 64 · prototype

```
RefCountedStaticMemory & base::RefCountedStaticMemory::operator =(const RefCountedStaticMemory &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991383"></a>

## base::RefCountedStaticMemory::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 67 · prototype

```
const unsigned char * base::RefCountedStaticMemory::front() const
```

Комментарий исходника

```
RefCountedMemory:
```

<a id="sym-1991384"></a>

## base::RefCountedStaticMemory::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 68 · prototype

```
size_t base::RefCountedStaticMemory::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991385"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 81 · prototype

```
base::RefCountedBytes::RefCountedBytes()
```

Вхождение вызова · строки 81–81

```
81 В теле другой функции вызывается RefCountedBytes(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991386"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 84 · prototype

```
base::RefCountedBytes::RefCountedBytes(const std::vector<unsigned char> & initializer)
```

Комментарий исходника

```
Constructs a RefCountedBytes object by copying from |initializer|.
```

<a id="sym-1991387"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 85 · prototype

```
base::RefCountedBytes::RefCountedBytes(base::span<const unsigned char> initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991388"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 88 · prototype

```
base::RefCountedBytes::RefCountedBytes(const unsigned char * p,size_t size)
```

Комментарий исходника

```
Constructs a RefCountedBytes object by copying |size| bytes from |p|.
```

<a id="sym-1991389"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 92 · prototype

```
base::RefCountedBytes::RefCountedBytes(size_t size)
```

Комментарий исходника

```
Constructs a RefCountedBytes object by zero-initializing a new vector of
|size| bytes.
```

<a id="sym-1991390"></a>

## base::RefCountedBytes::RefCountedBytes

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 94 · prototype

```
base::RefCountedBytes::RefCountedBytes(const RefCountedBytes &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991391"></a>

## base::RefCountedBytes::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 95 · prototype

```
RefCountedBytes & base::RefCountedBytes::operator =(const RefCountedBytes &)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991392"></a>

## base::RefCountedBytes::TakeVector

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 100 · prototype

```
scoped_refptr<RefCountedBytes> base::RefCountedBytes::TakeVector(std::vector<unsigned char> * to_destroy)
```

Комментарий исходника

```
Constructs a RefCountedBytes object by performing a swap. (To non
destructively build a RefCountedBytes, use the constructor that takes a
vector.)
```

<a id="sym-1991393"></a>

## base::RefCountedBytes::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 104 · prototype

```
const unsigned char * base::RefCountedBytes::front() const
```

Комментарий исходника

```
RefCountedMemory:
```

<a id="sym-1991394"></a>

## base::RefCountedBytes::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 105 · prototype

```
size_t base::RefCountedBytes::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991395"></a>

## base::RefCountedBytes::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 107 · function

```
const std::vector<unsigned char> & base::RefCountedBytes::data() const
```

Границы Ctags · строки 107–107

```
107 Возвращает data_
```

<a id="sym-1991396"></a>

## base::RefCountedBytes::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 108 · function

```
std::vector<unsigned char> & base::RefCountedBytes::data()
```

Границы Ctags · строки 108–108

```
108 Возвращает data_
```

<a id="sym-1991397"></a>

## base::RefCountedBytes::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 112 · function

```
unsigned char * base::RefCountedBytes::front()
```

Возвращает результат data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает data_.data()
```

<a id="sym-1991398"></a>

## base::RefCountedBytes::front_as

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 114 · function

```
T * base::RefCountedBytes::front_as()
```

AST · строки 114–116

```
115 Возвращает reinterpret_cast<T*>(front())
```

<a id="sym-1991399"></a>

## base::RefCountedString::RefCountedString

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 128 · prototype

```
base::RefCountedString::RefCountedString()
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается RefCountedString(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991400"></a>

## base::RefCountedString::RefCountedString

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 129 · prototype

```
base::RefCountedString::RefCountedString(std::string value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991401"></a>

## base::RefCountedString::RefCountedString

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 131 · prototype

```
base::RefCountedString::RefCountedString(const RefCountedString &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991402"></a>

## base::RefCountedString::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 132 · prototype

```
RefCountedString & base::RefCountedString::operator =(const RefCountedString &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991403"></a>

## base::RefCountedString::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 135 · prototype

```
const unsigned char * base::RefCountedString::front() const
```

Комментарий исходника

```
RefCountedMemory:
```

<a id="sym-1991404"></a>

## base::RefCountedString::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 136 · prototype

```
size_t base::RefCountedString::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991405"></a>

## base::RefCountedString::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 138 · function

```
const std::string & base::RefCountedString::data() const
```

Границы Ctags · строки 138–138

```
138 Возвращает data_
```

<a id="sym-1991406"></a>

## base::RefCountedString::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 139 · function

```
std::string & base::RefCountedString::data()
```

Границы Ctags · строки 139–139

```
139 Возвращает data_
```

<a id="sym-1991407"></a>

## base::RefCountedString16::RefCountedString16

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 151 · prototype

```
base::RefCountedString16::RefCountedString16()
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается RefCountedString16(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991408"></a>

## base::RefCountedString16::RefCountedString16

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 152 · prototype

```
base::RefCountedString16::RefCountedString16(std::u16string value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991409"></a>

## base::RefCountedString16::RefCountedString16

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 154 · prototype

```
base::RefCountedString16::RefCountedString16(const RefCountedString16 &)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991410"></a>

## base::RefCountedString16::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 155 · prototype

```
RefCountedString16 & base::RefCountedString16::operator =(const RefCountedString16 &)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991411"></a>

## base::RefCountedString16::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 158 · prototype

```
const unsigned char * base::RefCountedString16::front() const
```

Комментарий исходника

```
RefCountedMemory:
```

<a id="sym-1991412"></a>

## base::RefCountedString16::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 159 · prototype

```
size_t base::RefCountedString16::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991413"></a>

## base::RefCountedSharedMemoryMapping::RefCountedSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 174 · prototype

```
base::RefCountedSharedMemoryMapping::RefCountedSharedMemoryMapping(ReadOnlySharedMemoryMapping mapping)
```

Комментарий исходника

```
Constructs a RefCountedMemory object by taking ownership of an already
mapped ReadOnlySharedMemoryMapping object.
```

<a id="sym-1991414"></a>

## base::RefCountedSharedMemoryMapping::RefCountedSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 176 · prototype

```
base::RefCountedSharedMemoryMapping::RefCountedSharedMemoryMapping(const RefCountedSharedMemoryMapping &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991415"></a>

## base::RefCountedSharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 177 · prototype

```
RefCountedSharedMemoryMapping & base::RefCountedSharedMemoryMapping::operator =(const RefCountedSharedMemoryMapping &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991416"></a>

## base::RefCountedSharedMemoryMapping::CreateFromWholeRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 182 · prototype

```
scoped_refptr<RefCountedSharedMemoryMapping> base::RefCountedSharedMemoryMapping::CreateFromWholeRegion(const ReadOnlySharedMemoryRegion & region)
```

Комментарий исходника

```
Convenience method to map all of |region| and take ownership of the
mapping. Returns an empty scoped_refptr if the map operation fails.
```

<a id="sym-1991417"></a>

## base::RefCountedSharedMemoryMapping::front

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 186 · prototype

```
const unsigned char * base::RefCountedSharedMemoryMapping::front() const
```

Комментарий исходника

```
RefCountedMemory:
```

<a id="sym-1991418"></a>

## base::RefCountedSharedMemoryMapping::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/ref_counted_memory.h, строка 187 · prototype

```
size_t base::RefCountedSharedMemoryMapping::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991419"></a>

## base::SafeRef::SafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 53 · function

```
base::SafeRef::SafeRef(const SafeRef & p)
```

AST · строки 53–56

```
53 Инициализирует — : w_(p.w_)
55 Вызывает CHECK(w_)
```

<a id="sym-1991420"></a>

## base::SafeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 57 · function

```
SafeRef & base::SafeRef::operator =(const SafeRef & p)
```

Границы Ctags · строки 57–62

```
58 Записывает в w_ значение p.w_
60 Вызывает CHECK(w_)
61 Возвращает *this
```

<a id="sym-1991421"></a>

## base::SafeRef::SafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 65 · function

```
base::SafeRef::SafeRef(SafeRef && p)
```

AST · строки 65–65

```
65 Инициализирует — : w_(std::move(p.w_))
65 Вызывает CHECK(w_)
```

<a id="sym-1991422"></a>

## base::SafeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 66 · function

```
SafeRef & base::SafeRef::operator =(SafeRef && p)
```

Границы Ctags · строки 66–71

```
67 Записывает в w_ значение std::move(p.w_)
69 Вызывает CHECK(w_)
70 Возвращает *this
```

<a id="sym-1991423"></a>

## base::SafeRef::SafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 76 · function

```
base::SafeRef::SafeRef(const SafeRef<U> & p)
```

AST · строки 76–79

```
76 Инициализирует — : w_(p.w_)
78 Вызывает CHECK(w_)
```

<a id="sym-1991424"></a>

## base::SafeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 81 · function

```
SafeRef & base::SafeRef::operator =(const SafeRef<U> & p)
```

Границы Ctags · строки 81–86

```
82 Записывает в w_ значение p.w_
84 Вызывает CHECK(w_)
85 Возвращает *this
```

<a id="sym-1991425"></a>

## base::SafeRef::SafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 91 · function

```
base::SafeRef::SafeRef(SafeRef<U> && p)
```

AST · строки 91–94

```
91 Инициализирует — : w_(std::move(p.w_))
93 Вызывает CHECK(w_)
```

<a id="sym-1991426"></a>

## base::SafeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 96 · function

```
SafeRef & base::SafeRef::operator =(SafeRef<U> && p)
```

Границы Ctags · строки 96–101

```
97 Записывает в w_ значение std::move(p.w_)
99 Вызывает CHECK(w_)
100 Возвращает *this
```

<a id="sym-1991427"></a>

## base::SafeRef::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 105 · function

```
T * base::SafeRef::operator ->() const
```

AST с фрагментами · строки 105–108

```
107 Возвращает w_.operator->()
```

<a id="sym-1991428"></a>

## base::SafeRef::operator *

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 112 · function

```
T & base::SafeRef::operator *() const
```

Границы Ctags с фрагментами · строки 112–112

```
112 Возвращает *operator->()
```

<a id="sym-1991429"></a>

## base::SafeRef::SafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 124 · function

```
base::SafeRef::SafeRef(WeakPtr<T> w)
```

AST · строки 124–124

```
124 Инициализирует — : w_(std::move(w))
124 Вызывает CHECK(w_)
```

<a id="sym-1991430"></a>

## base::internal::MakeSafeRefFromWeakPtrInternals

Source/ThirdParty/WebRTC/5414/Include/base/memory/safe_ref.h, строка 131 · function

```
SafeRef<T> base::internal::MakeSafeRefFromWeakPtrInternals(const internal::WeakReference & ref,T * ptr)
```

AST · строки 131–135

```
133 Вызывает CHECK(ptr)
134 Возвращает SafeRef<T>(WeakPtr<T>(ref, ptr))
```

<a id="sym-1991431"></a>

## base::AdoptRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 32 · prototype

```
scoped_refptr<T> base::AdoptRef(T * t)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991440)

<a id="sym-1991432"></a>

## base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 51 · function

```
bool base::subtle::IsRefCountPreferenceOverridden(const T *,const RefCounted<U,V> *)
```

AST · строки 51–55

```
53 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1991433"></a>

## base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 58 · function

```
bool base::subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 58–63

```
61 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1991434"></a>

## base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 66 · function

```
bool base::subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedDeleteOnSequence<U> *)
```

AST · строки 66–71

```
69 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1991435"></a>

## base::subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 73 · function

```
bool base::subtle::IsRefCountPreferenceOverridden(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–75

```
74 Возвращает false
```

<a id="sym-1991436"></a>

## base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 78 · function

```
void base::subtle::AssertRefCountBaseMatches(const T *,const RefCounted<U,V> *)
```

AST · строки 78–81

```
79 Операция — static_assert(std::is_base_of_v<U, T>, "T implements RefCounted<U>, but U is not a base of T.");
```

<a id="sym-1991437"></a>

## base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 84 · function

```
void base::subtle::AssertRefCountBaseMatches(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 84–89

```
86 Операция — static_assert( std::is_base_of_v<U, T>, "T implements RefCountedThreadSafe<U>, but U is not a base of T.");
```

<a id="sym-1991438"></a>

## base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 92 · function

```
void base::subtle::AssertRefCountBaseMatches(const T *,const RefCountedDeleteOnSequence<U> *)
```

AST · строки 92–97

```
94 Операция — static_assert( std::is_base_of_v<U, T>, "T implements RefCountedDeleteOnSequence<U>, but U is not a base of T.");
```

<a id="sym-1991439"></a>

## base::subtle::AssertRefCountBaseMatches

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 99 · function

```
void base::subtle::AssertRefCountBaseMatches(...)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1991440"></a>

## base::AdoptRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 107 · function

```
scoped_refptr<T> base::AdoptRef(T * obj)
```

AST · строки 107–116

```
108 Операция — using Tag = std::decay_t<decltype(T::kRefCountPreference)>;
109 Операция — static_assert(std::is_same<subtle::StartRefCountFromOneTag, Tag>::value, "Use AdoptRef only if the reference count starts from one.");
112 Вызывает DCHECK(obj)
113 Вызывает DCHECK(obj->HasOneRef())
114 Вызывает obj->Adopted()
115 Возвращает scoped_refptr<T>(obj, subtle::kAdoptRefTag)
```

<a id="sym-1991441"></a>

## base::subtle::AdoptRefIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 121 · function

```
scoped_refptr<T> base::subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromZeroTag)
```

AST · строки 121–123

```
122 Возвращает scoped_refptr<T>(obj)
```

<a id="sym-1991442"></a>

## base::subtle::AdoptRefIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 126 · function

```
scoped_refptr<T> base::subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromOneTag)
```

Возвращает результат AdoptRef с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает AdoptRef(obj)
```

<a id="sym-1991443"></a>

## base::MakeRefCounted

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 135 · function

```
scoped_refptr<T> base::MakeRefCounted(Args &&...args)
```

AST · строки 135–138

```
136 Объявляет — T* obj = new T(std::forward<Args>(args)...);
137 Возвращает subtle::AdoptRefIfNeeded(obj, T::kRefCountPreference)
```

<a id="sym-1991444"></a>

## base::WrapRefCounted

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 143 · function

```
scoped_refptr<T> base::WrapRefCounted(T * t)
```

AST · строки 143–145

```
144 Возвращает scoped_refptr<T>(t)
```

<a id="sym-1991445"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 216 · prototype

```
scoped_refptr::scoped_refptr()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991446"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 219 · function

```
scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1991447"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 227 · function

```
scoped_refptr::scoped_refptr(T * p)
```

AST · строки 227–230

```
227 Инициализирует — : ptr_(p)
228 Если (ptr_)
229   Вызывает AddRef(ptr_)
```

<a id="sym-1991448"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 234 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr & r)
```

AST · строки 234–234

```
234 Инициализирует — : scoped_refptr(r.ptr_)
234 Пустое тело функции.
```

<a id="sym-1991449"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 240 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 240–240

```
240 Инициализирует — : scoped_refptr(r.ptr_)
240 Пустое тело функции.
```

<a id="sym-1991450"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 244 · function

```
scoped_refptr::scoped_refptr(scoped_refptr && r)
```

AST · строки 244–244

```
244 Инициализирует — : ptr_(r.ptr_)
244 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1991451"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 250 · function

```
scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 250–252

```
250 Инициализирует — : ptr_(r.ptr_)
251 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1991452"></a>

## scoped_refptr::~scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 254 · function

```
scoped_refptr::~scoped_refptr()
```

AST · строки 254–262

```
255 Операция — static_assert(!base::subtle::IsRefCountPreferenceOverridden( static_cast<T*>(nullptr), static_cast<T*>(nullptr)), "It's unsafe to override the ref count preference." " Please remove REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE" " from subclasses.");
260 Если (ptr_)
261   Вызывает Release(ptr_)
```

<a id="sym-1991453"></a>

## scoped_refptr::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 264 · function

```
T * scoped_refptr::get() const
```

AST · строки 264–264

```
264 Возвращает ptr_
```

<a id="sym-1991454"></a>

## scoped_refptr::operator *

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 266 · function

```
T & scoped_refptr::operator *() const
```

Границы Ctags · строки 266–269

```
267 Вызывает DCHECK(ptr_)
268 Возвращает *ptr_
```

<a id="sym-1991455"></a>

## scoped_refptr::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 271 · function

```
T * scoped_refptr::operator ->() const
```

AST · строки 271–274

```
272 Вызывает DCHECK(ptr_)
273 Возвращает ptr_
```

<a id="sym-1991456"></a>

## scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 276 · function

```
scoped_refptr & scoped_refptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 276–279

```
277 Вызывает reset()
278 Возвращает *this
```

<a id="sym-1991457"></a>

## scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 281 · function

```
scoped_refptr & scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 281–281

```
281 Возвращает *this = scoped_refptr(p)
```

<a id="sym-1991458"></a>

## scoped_refptr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 284 · function

```
scoped_refptr & scoped_refptr::operator =(scoped_refptr r)
```

Границы Ctags · строки 284–287

```
285 Вызывает swap(r)
286 Возвращает *this
```

<a id="sym-1991459"></a>

## scoped_refptr::reset

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 291 · function

```
void scoped_refptr::reset()
```

AST · строки 291–291

```
291 Вызывает scoped_refptr().swap(*this)
```

<a id="sym-1991460"></a>

## scoped_refptr::release

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 295 · prototype

```
T * scoped_refptr::release()
```

[Разбор связанной реализации](symbols-1992.md#sym-1991469)

Комментарий исходника

```
Returns the owned pointer (if any), releasing ownership to the caller. The
caller is responsible for managing the lifetime of the reference.
```

<a id="sym-1991461"></a>

## scoped_refptr::swap

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 297 · function

```
void scoped_refptr::swap(scoped_refptr & r)
```

Передаёт управление std::swap с аргументами ptr_, r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 297–297

```
297 Вызывает std::swap(ptr_, r.ptr_)
```

<a id="sym-1991462"></a>

## scoped_refptr::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 299 · function

```
scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 299–299

```
299 Возвращает ptr_ != nullptr
```

<a id="sym-1991463"></a>

## scoped_refptr::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 302 · function

```
bool scoped_refptr::operator ==(const scoped_refptr<U> & rhs) const
```

AST · строки 302–304

```
303 Возвращает ptr_ == rhs.get()
```

<a id="sym-1991464"></a>

## scoped_refptr::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 307 · function

```
bool scoped_refptr::operator !=(const scoped_refptr<U> & rhs) const
```

AST · строки 307–309

```
308 Возвращает !operator==(rhs)
```

<a id="sym-1991465"></a>

## scoped_refptr::operator <

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 312 · function

```
bool scoped_refptr::operator <(const scoped_refptr<U> & rhs) const
```

AST · строки 312–314

```
313 Возвращает ptr_ < rhs.get()
```

<a id="sym-1991466"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 329 · function

```
scoped_refptr::scoped_refptr(T * p,base::subtle::AdoptRefTag)
```

AST · строки 329–329

```
329 Инициализирует — : ptr_(p)
329 Пустое тело функции.
```

<a id="sym-1991467"></a>

## scoped_refptr::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 339 · prototype

```
void scoped_refptr::AddRef(T * ptr)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991470)

Комментарий исходника

```
Non-inline helpers to allow:
class Opaque;
extern template class scoped_refptr<Opaque>;
Otherwise the compiler will complain that Opaque is an incomplete type.
```

<a id="sym-1991468"></a>

## scoped_refptr::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 340 · prototype

```
void scoped_refptr::Release(T * ptr)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991471)

<a id="sym-1991469"></a>

## scoped_refptr::release

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 344 · function

```
T * scoped_refptr::release()
```

AST · строки 344–348

```
345 Объявляет — T* ptr = ptr_;
346 Записывает в ptr_ значение nullptr
347 Возвращает ptr
```

<a id="sym-1991470"></a>

## scoped_refptr::AddRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 352 · function

```
void scoped_refptr::AddRef(T * ptr)
```

AST · строки 352–355

```
353 Вызывает base::subtle::AssertRefCountBaseMatches(ptr, ptr)
354 Вызывает ptr->AddRef()
```

<a id="sym-1991471"></a>

## scoped_refptr::Release

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 359 · function

```
void scoped_refptr::Release(T * ptr)
```

AST · строки 359–362

```
360 Вызывает base::subtle::AssertRefCountBaseMatches(ptr, ptr)
361 Вызывает ptr->Release()
```

<a id="sym-1991472"></a>

## operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 365 · function

```
bool operator ==(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 365–367

```
366 Возвращает lhs.get() == rhs
```

<a id="sym-1991473"></a>

## operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 370 · function

```
bool operator ==(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 370–372

```
371 Возвращает lhs == rhs.get()
```

<a id="sym-1991474"></a>

## operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 375 · function

```
bool operator ==(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 375–377

```
376 Возвращает !static_cast<bool>(lhs)
```

<a id="sym-1991475"></a>

## operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 380 · function

```
bool operator ==(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 380–382

```
381 Возвращает !static_cast<bool>(rhs)
```

<a id="sym-1991476"></a>

## operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 385 · function

```
bool operator !=(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 385–387

```
386 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1991477"></a>

## operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 390 · function

```
bool operator !=(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 390–392

```
391 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1991478"></a>

## operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 395 · function

```
bool operator !=(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 395–397

```
396 Возвращает !operator==(lhs, null)
```

<a id="sym-1991479"></a>

## operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 400 · function

```
bool operator !=(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 400–402

```
401 Возвращает !operator==(null, rhs)
```

<a id="sym-1991480"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 405 · function

```
std::ostream & operator <<(std::ostream & out,const scoped_refptr<T> & p)
```

Границы Ctags · строки 405–407

```
406 Возвращает out << p.get()
```

<a id="sym-1991481"></a>

## swap

Source/ThirdParty/WebRTC/5414/Include/base/memory/scoped_refptr.h, строка 410 · function

```
void swap(scoped_refptr<T> & lhs,scoped_refptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 410–412

```
411 Вызывает lhs.swap(rhs)
```

<a id="sym-1991482"></a>

## base::SharedMemoryHooks::SharedMemoryHooks

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_hooks.h, строка 23 · prototype

```
base::SharedMemoryHooks::SharedMemoryHooks()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991483"></a>

## base::SharedMemoryHooks::SetCreateHooks

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_hooks.h, строка 33 · function

```
void base::SharedMemoryHooks::SetCreateHooks(ReadOnlySharedMemoryRegion::CreateFunction * read_only_hook,UnsafeSharedMemoryRegion::CreateFunction * unsafe_hook,WritableSharedMemoryRegion::CreateFunction * writable_hook)
```

AST · строки 33–40

```
37 Вызывает ReadOnlySharedMemoryRegion::set_create_hook(read_only_hook)
38 Вызывает UnsafeSharedMemoryRegion::set_create_hook(unsafe_hook)
39 Вызывает WritableSharedMemoryRegion::set_create_hook(writable_hook)
```

<a id="sym-1991484"></a>

## base::SharedMemoryMapper::GetDefaultInstance

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapper.h, строка 27 · prototype

```
SharedMemoryMapper * base::SharedMemoryMapper::GetDefaultInstance()
```

Комментарий исходника

```
Returns the default shared memory mapper.
```

<a id="sym-1991485"></a>

## base::SharedMemoryMapper::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapper.h, строка 31 · prototype

```
absl::optional<span<uint8_t>> base::SharedMemoryMapper::Map(subtle::PlatformSharedMemoryHandle handle,bool write_allowed,uint64_t offset,size_t size)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991486"></a>

## base::SharedMemoryMapper::Unmap

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapper.h, строка 39 · prototype

```
void base::SharedMemoryMapper::Unmap(span<uint8_t> mapping)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991487"></a>

## base::SharedMemoryMapping::SharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 34 · prototype

```
base::SharedMemoryMapping::SharedMemoryMapping()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991488"></a>

## base::SharedMemoryMapping::SharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 37 · prototype

```
base::SharedMemoryMapping::SharedMemoryMapping(SharedMemoryMapping && mapping)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991489"></a>

## base::SharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 38 · prototype

```
SharedMemoryMapping & base::SharedMemoryMapping::operator =(SharedMemoryMapping && mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991490"></a>

## base::SharedMemoryMapping::SharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 40 · prototype

```
base::SharedMemoryMapping::SharedMemoryMapping(const SharedMemoryMapping &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991491"></a>

## base::SharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 41 · prototype

```
SharedMemoryMapping & base::SharedMemoryMapping::operator =(const SharedMemoryMapping &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991492"></a>

## base::SharedMemoryMapping::~SharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 44 · prototype

```
base::SharedMemoryMapping::~SharedMemoryMapping()
```

Комментарий исходника

```
Unmaps the region if the mapping is valid.
```

<a id="sym-1991493"></a>

## base::SharedMemoryMapping::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 48 · function

```
bool base::SharedMemoryMapping::IsValid() const
```

AST · строки 48–48

```
48 Возвращает !mapped_span_.empty()
```

<a id="sym-1991494"></a>

## base::SharedMemoryMapping::size

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 53 · function

```
size_t base::SharedMemoryMapping::size() const
```

AST · строки 53–56

```
54 Вызывает DCHECK(IsValid())
55 Возвращает size_
```

<a id="sym-1991495"></a>

## base::SharedMemoryMapping::mapped_size

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 61 · function

```
size_t base::SharedMemoryMapping::mapped_size() const
```

AST · строки 61–64

```
62 Вызывает DCHECK(IsValid())
63 Возвращает mapped_span_.size()
```

<a id="sym-1991496"></a>

## base::SharedMemoryMapping::guid

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 67 · function

```
const UnguessableToken & base::SharedMemoryMapping::guid() const
```

Границы Ctags · строки 67–70

```
68 Вызывает DCHECK(IsValid())
69 Возвращает guid_
```

<a id="sym-1991497"></a>

## base::SharedMemoryMapping::SharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 73 · prototype

```
base::SharedMemoryMapping::SharedMemoryMapping(span<uint8_t> mapped_span,size_t size,const UnguessableToken & guid,SharedMemoryMapper * mapper)
```

Вхождение вызова · строки 73–76

```
73 В теле другой функции вызывается SharedMemoryMapping(span<uint8_t> mapped_span, size_t size, const UnguessableToken& guid, SharedMemoryMapper* mapper). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991498"></a>

## base::SharedMemoryMapping::raw_memory_ptr

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 77 · function

```
void * base::SharedMemoryMapping::raw_memory_ptr() const
```

AST · строки 77–79

```
78 Возвращает reinterpret_cast<void*>(mapped_span_.data())
```

<a id="sym-1991499"></a>

## base::SharedMemoryMapping::Unmap

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 84 · prototype

```
void base::SharedMemoryMapping::Unmap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991500"></a>

## base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 98 · prototype

```
base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991501"></a>

## base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 100 · prototype

```
base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping(const ReadOnlySharedMemoryMapping &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991502"></a>

## base::ReadOnlySharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 101 · prototype

```
ReadOnlySharedMemoryMapping & base::ReadOnlySharedMemoryMapping::operator =(const ReadOnlySharedMemoryMapping &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991503"></a>

## base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 105 · prototype

```
base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping(ReadOnlySharedMemoryMapping &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991504"></a>

## base::ReadOnlySharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 106 · prototype

```
ReadOnlySharedMemoryMapping & base::ReadOnlySharedMemoryMapping::operator =(ReadOnlySharedMemoryMapping &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991505"></a>

## base::ReadOnlySharedMemoryMapping::memory

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 111 · function

```
const void * base::ReadOnlySharedMemoryMapping::memory() const
```

Возвращает результат raw_memory_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает raw_memory_ptr()
```

<a id="sym-1991506"></a>

## base::ReadOnlySharedMemoryMapping::GetMemoryAs

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 116 · function

```
const T * base::ReadOnlySharedMemoryMapping::GetMemoryAs() const
```

AST · строки 116–125

```
117 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
120 Если (!IsValid())
121   Возвращает nullptr
122 Если (sizeof(T) > size())
123   Возвращает nullptr
124 Возвращает static_cast<const T*>(raw_memory_ptr())
```

<a id="sym-1991507"></a>

## base::ReadOnlySharedMemoryMapping::GetMemoryAsSpan

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 134 · function

```
span<const T> base::ReadOnlySharedMemoryMapping::GetMemoryAsSpan() const
```

AST · строки 134–142

```
135 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
138 Если (!IsValid())
139   Возвращает span<const T>()
140 Объявляет — size_t count = size() / sizeof(T);
141 Возвращает GetMemoryAsSpan<T>(count)
```

<a id="sym-1991508"></a>

## base::ReadOnlySharedMemoryMapping::GetMemoryAsSpan

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 148 · function

```
span<const T> base::ReadOnlySharedMemoryMapping::GetMemoryAsSpan(size_t count) const
```

AST · строки 148–157

```
149 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
152 Если (!IsValid())
153   Возвращает span<const T>()
154 Если (size() / sizeof(T) < count)
155   Возвращает span<const T>()
156 Возвращает span<const T>(static_cast<const T*>(raw_memory_ptr()), count)
```

<a id="sym-1991509"></a>

## base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 161 · prototype

```
base::ReadOnlySharedMemoryMapping::ReadOnlySharedMemoryMapping(span<uint8_t> mapped_span,size_t size,const UnguessableToken & guid,SharedMemoryMapper * mapper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991510"></a>

## base::WritableSharedMemoryMapping::WritableSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 173 · prototype

```
base::WritableSharedMemoryMapping::WritableSharedMemoryMapping()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991511"></a>

## base::WritableSharedMemoryMapping::WritableSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 175 · prototype

```
base::WritableSharedMemoryMapping::WritableSharedMemoryMapping(const WritableSharedMemoryMapping &)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991512"></a>

## base::WritableSharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 176 · prototype

```
WritableSharedMemoryMapping & base::WritableSharedMemoryMapping::operator =(const WritableSharedMemoryMapping &)
```

Явное объявление · строки 176–176

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991513"></a>

## base::WritableSharedMemoryMapping::WritableSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 180 · prototype

```
base::WritableSharedMemoryMapping::WritableSharedMemoryMapping(WritableSharedMemoryMapping &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991514"></a>

## base::WritableSharedMemoryMapping::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 181 · prototype

```
WritableSharedMemoryMapping & base::WritableSharedMemoryMapping::operator =(WritableSharedMemoryMapping &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991515"></a>

## base::WritableSharedMemoryMapping::memory

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 186 · function

```
void * base::WritableSharedMemoryMapping::memory() const
```

Возвращает результат raw_memory_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает raw_memory_ptr()
```

<a id="sym-1991516"></a>

## base::WritableSharedMemoryMapping::GetMemoryAs

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 191 · function

```
T * base::WritableSharedMemoryMapping::GetMemoryAs() const
```

AST · строки 191–200

```
192 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
195 Если (!IsValid())
196   Возвращает nullptr
197 Если (sizeof(T) > size())
198   Возвращает nullptr
199 Возвращает static_cast<T*>(raw_memory_ptr())
```

<a id="sym-1991517"></a>

## base::WritableSharedMemoryMapping::GetMemoryAsSpan

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 208 · function

```
span<T> base::WritableSharedMemoryMapping::GetMemoryAsSpan() const
```

AST · строки 208–216

```
209 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
212 Если (!IsValid())
213   Возвращает span<T>()
214 Объявляет — size_t count = size() / sizeof(T);
215 Возвращает GetMemoryAsSpan<T>(count)
```

<a id="sym-1991518"></a>

## base::WritableSharedMemoryMapping::GetMemoryAsSpan

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 222 · function

```
span<T> base::WritableSharedMemoryMapping::GetMemoryAsSpan(size_t count) const
```

AST · строки 222–231

```
223 Операция — static_assert(std::is_trivially_copyable<T>::value, "Copying non-trivially-copyable object across memory spaces " "is dangerous");
226 Если (!IsValid())
227   Возвращает span<T>()
228 Если (size() / sizeof(T) < count)
229   Возвращает span<T>()
230 Возвращает span<T>(static_cast<T*>(raw_memory_ptr()), count)
```

<a id="sym-1991519"></a>

## base::WritableSharedMemoryMapping::WritableSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_mapping.h, строка 241 · prototype

```
base::WritableSharedMemoryMapping::WritableSharedMemoryMapping(span<uint8_t> mapped_span,size_t size,const UnguessableToken & guid,SharedMemoryMapper * mapper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991520"></a>

## base::SharedMemorySecurityPolicy::AcquireReservationForMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_security_policy.h, строка 36 · prototype

```
bool base::SharedMemorySecurityPolicy::AcquireReservationForMapping(size_t size)
```

Комментарий исходника

```
Checks that a mapping with |size| can be created. Returns false if there is
an overflow in internal calculations, or the max limit has been reached.
```

<a id="sym-1991521"></a>

## base::SharedMemorySecurityPolicy::ReleaseReservationForMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_security_policy.h, строка 39 · prototype

```
void base::SharedMemorySecurityPolicy::ReleaseReservationForMapping(size_t size)
```

Комментарий исходника

```
Releases a reservation that was previously acquired.
```

<a id="sym-1991522"></a>

## base::SharedMemoryTracker::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 28 · prototype

```
SharedMemoryTracker * base::SharedMemoryTracker::GetInstance()
```

Комментарий исходника

```
Returns a singleton instance.
```

<a id="sym-1991523"></a>

## base::SharedMemoryTracker::SharedMemoryTracker

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 30 · prototype

```
base::SharedMemoryTracker::SharedMemoryTracker(const SharedMemoryTracker &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991524"></a>

## base::SharedMemoryTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 31 · prototype

```
SharedMemoryTracker & base::SharedMemoryTracker::operator =(const SharedMemoryTracker &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991525"></a>

## base::SharedMemoryTracker::GetDumpNameForTracing

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 33 · prototype

```
std::string base::SharedMemoryTracker::GetDumpNameForTracing(const UnguessableToken & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991526"></a>

## base::SharedMemoryTracker::GetGlobalDumpIdForTracing

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 35 · prototype

```
trace_event::MemoryAllocatorDumpGuid base::SharedMemoryTracker::GetGlobalDumpIdForTracing(const UnguessableToken & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991527"></a>

## base::SharedMemoryTracker::GetOrCreateSharedMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 41 · prototype

```
const trace_event::MemoryAllocatorDump * base::SharedMemoryTracker::GetOrCreateSharedMemoryDump(const SharedMemoryMapping & shared_memory,trace_event::ProcessMemoryDump * pmd)
```

Комментарий исходника

```
Gets or creates if non-existant, a memory dump for the |shared_memory|
inside the given |pmd|. Also adds the necessary edges for the dump when
creating the dump.
```

<a id="sym-1991528"></a>

## base::SharedMemoryTracker::IncrementMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 46 · prototype

```
void base::SharedMemoryTracker::IncrementMemoryUsage(const SharedMemoryMapping & mapping)
```

Комментарий исходника

```
Records shared memory usage on valid mapping.
```

<a id="sym-1991529"></a>

## base::SharedMemoryTracker::DecrementMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 49 · prototype

```
void base::SharedMemoryTracker::DecrementMemoryUsage(const SharedMemoryMapping & mapping)
```

Комментарий исходника

```
Records shared memory usage on unmapping.
```

<a id="sym-1991530"></a>

## base::SharedMemoryTracker::SharedMemoryTracker

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 55 · prototype

```
base::SharedMemoryTracker::SharedMemoryTracker()
```

Вхождение вызова · строки 55–55

```
55 В теле другой функции вызывается SharedMemoryTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991531"></a>

## base::SharedMemoryTracker::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 59 · prototype

```
bool base::SharedMemoryTracker::OnMemoryDump(const trace_event::MemoryDumpArgs & args,trace_event::ProcessMemoryDump * pmd)
```

Комментарий исходника

```
trace_event::MemoryDumpProvider implementation.
```

<a id="sym-1991532"></a>

## base::SharedMemoryTracker::GetOrCreateSharedMemoryDumpInternal

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 63 · prototype

```
const trace_event::MemoryAllocatorDump * base::SharedMemoryTracker::GetOrCreateSharedMemoryDumpInternal(void * mapped_memory,size_t mapped_size,const UnguessableToken & mapped_id,trace_event::ProcessMemoryDump * pmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991533"></a>

## base::SharedMemoryTracker::UsageInfo::UsageInfo

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 70 · function

```
base::SharedMemoryTracker::UsageInfo::UsageInfo(size_t size,const UnguessableToken & id)
```

AST · строки 70–71

```
71 Инициализирует — : mapped_size(size), mapped_id(id)
71 Пустое тело функции.
```

<a id="sym-1991534"></a>

## base::SharedMemoryTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/memory/shared_memory_tracker.h, строка 78 · prototype

```
std::map<void *,UsageInfo> usages_ base::SharedMemoryTracker::GUARDED_BY(usages_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1991535"></a>

## base::DefaultSingletonTraits::New

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 44 · function

```
Type * base::DefaultSingletonTraits::New()
```

AST · строки 44–48

```
47 Возвращает new Type()
```

<a id="sym-1991536"></a>

## base::DefaultSingletonTraits::Delete

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 51 · function

```
void base::DefaultSingletonTraits::Delete(Type * x)
```

AST · строки 51–53

```
52 Операция — delete x
```

<a id="sym-1991537"></a>

## base::StaticMemorySingletonTraits::New

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 103 · function

```
Type * base::StaticMemorySingletonTraits::New()
```

AST · строки 103–109

```
105 Если (dead_.exchange(true, std::memory_order_relaxed))
106   Возвращает nullptr
108 Возвращает new (buffer_) Type()
```

<a id="sym-1991538"></a>

## base::StaticMemorySingletonTraits::Delete

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 111 · function

```
void base::StaticMemorySingletonTraits::Delete(Type * p)
```

AST с фрагментами · строки 111–114

```
112 Если (p)
113   Вызывает p->Type::~Type()
```

<a id="sym-1991539"></a>

## base::StaticMemorySingletonTraits::ResurrectForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 122 · function

```
void base::StaticMemorySingletonTraits::ResurrectForTesting()
```

Передаёт управление dead_.store с аргументами false, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 122–124

```
123 Вызывает dead_.store(false, std::memory_order_relaxed)
```

<a id="sym-1991540"></a>

## base::Singleton::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 234 · function

```
Type * base::Singleton::get()
```

AST · строки 234–243

```
235 Ветка препроцессора — #if DCHECK_IS_ON()
236   Если (!Traits::kAllowedToAccessOnNonjoinableThread)
237     Вызывает internal::AssertSingletonAllowed()
240 Возвращает subtle::GetOrCreateLazyPointer( instance_, &CreatorFunc, nullptr, Traits::kRegisterAtExit ? OnExit : nullptr, nullptr)
```

<a id="sym-1991541"></a>

## base::Singleton::GetIfExists

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 247 · function

```
Type * base::Singleton::GetIfExists()
```

AST · строки 247–259

```
248 Ветка препроцессора — #if DCHECK_IS_ON()
249   Если (!Traits::kAllowedToAccessOnNonjoinableThread)
250     Вызывает internal::AssertSingletonAllowed()
253 Если (!instance_.load(std::memory_order_relaxed))
254   Возвращает nullptr
258 Возвращает get()
```

<a id="sym-1991542"></a>

## base::Singleton::CreatorFunc

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 263 · function

```
Type * base::Singleton::CreatorFunc(void *)
```

Возвращает результат Traits::New без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает Traits::New()
```

<a id="sym-1991543"></a>

## base::Singleton::OnExit

Source/ThirdParty/WebRTC/5414/Include/base/memory/singleton.h, строка 268 · function

```
void base::Singleton::OnExit(void *)
```

AST · строки 268–274

```
271 Вызывает Traits::Delete( reinterpret_cast<Type*>(instance_.load(std::memory_order_relaxed)))
273 Вызывает instance_.store(0, std::memory_order_relaxed)
```

<a id="sym-1991544"></a>

## base::UnsafeSharedMemoryPool::Handle::Handle

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 33 · prototype

```
base::UnsafeSharedMemoryPool::Handle::Handle(PassKey<UnsafeSharedMemoryPool>,UnsafeSharedMemoryRegion region,WritableSharedMemoryMapping mapping,scoped_refptr<UnsafeSharedMemoryPool> pool)
```

Вхождение вызова · строки 33–36

```
33 В теле другой функции вызывается Handle(PassKey<UnsafeSharedMemoryPool>, UnsafeSharedMemoryRegion region, WritableSharedMemoryMapping mapping, scoped_refptr<UnsafeSharedMemoryPool> pool). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991545"></a>

## base::UnsafeSharedMemoryPool::Handle::~Handle

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 38 · prototype

```
base::UnsafeSharedMemoryPool::Handle::~Handle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991546"></a>

## base::UnsafeSharedMemoryPool::Handle::Handle

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 40 · prototype

```
base::UnsafeSharedMemoryPool::Handle::Handle(const Handle &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991547"></a>

## base::UnsafeSharedMemoryPool::Handle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 41 · prototype

```
Handle & base::UnsafeSharedMemoryPool::Handle::operator =(const Handle &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991548"></a>

## base::UnsafeSharedMemoryPool::Handle::GetRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 43 · prototype

```
const UnsafeSharedMemoryRegion & base::UnsafeSharedMemoryPool::Handle::GetRegion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991549"></a>

## base::UnsafeSharedMemoryPool::Handle::GetMapping

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 45 · prototype

```
const WritableSharedMemoryMapping & base::UnsafeSharedMemoryPool::Handle::GetMapping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991550"></a>

## base::UnsafeSharedMemoryPool::UnsafeSharedMemoryPool

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 53 · prototype

```
base::UnsafeSharedMemoryPool::UnsafeSharedMemoryPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991551"></a>

## base::UnsafeSharedMemoryPool::UnsafeSharedMemoryPool

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 55 · prototype

```
base::UnsafeSharedMemoryPool::UnsafeSharedMemoryPool(const UnsafeSharedMemoryPool &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991552"></a>

## base::UnsafeSharedMemoryPool::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 56 · prototype

```
UnsafeSharedMemoryPool & base::UnsafeSharedMemoryPool::operator =(const UnsafeSharedMemoryPool &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991553"></a>

## base::UnsafeSharedMemoryPool::MaybeAllocateBuffer

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 60 · prototype

```
std::unique_ptr<Handle> base::UnsafeSharedMemoryPool::MaybeAllocateBuffer(size_t size)
```

Комментарий исходника

```
Allocates a region of the given |size| or reuses a previous allocation if
possible.
```

<a id="sym-1991554"></a>

## base::UnsafeSharedMemoryPool::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 64 · prototype

```
void base::UnsafeSharedMemoryPool::Shutdown()
```

Комментарий исходника

```
Shuts down the pool, freeing all currently unused allocations and freeing
outstanding ones as they are returned.
```

<a id="sym-1991555"></a>

## base::UnsafeSharedMemoryPool::~UnsafeSharedMemoryPool

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 68 · prototype

```
base::UnsafeSharedMemoryPool::~UnsafeSharedMemoryPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991556"></a>

## base::UnsafeSharedMemoryPool::ReleaseBuffer

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 70 · prototype

```
void base::UnsafeSharedMemoryPool::ReleaseBuffer(UnsafeSharedMemoryRegion region,WritableSharedMemoryMapping mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991557"></a>

## base::UnsafeSharedMemoryPool::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 76 · prototype

```
size_t region_size_ base::UnsafeSharedMemoryPool::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
All shared memory regions cached internally are guaranteed to be
at least `region_size_` bytes in size.
```

<a id="sym-1991558"></a>

## base::UnsafeSharedMemoryPool::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 79 · prototype

```
std::vector<std::pair<UnsafeSharedMemoryRegion,WritableSharedMemoryMapping>> regions_ base::UnsafeSharedMemoryPool::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1991559"></a>

## base::UnsafeSharedMemoryPool::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_pool.h, строка 80 · prototype

```
bool is_shutdown_ base::UnsafeSharedMemoryPool::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1991560"></a>

## base::UnsafeSharedMemoryRegion::Create

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 36 · prototype

```
UnsafeSharedMemoryRegion base::UnsafeSharedMemoryRegion::Create(size_t size)
```

Комментарий исходника

```
Creates a new UnsafeSharedMemoryRegion instance of a given size that can be
used for mapping writable shared memory into the virtual address space.
```

<a id="sym-1991561"></a>

## base::UnsafeSharedMemoryRegion::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 45 · prototype

```
UnsafeSharedMemoryRegion base::UnsafeSharedMemoryRegion::Deserialize(subtle::PlatformSharedMemoryRegion handle)
```

Комментарий исходника

```
Returns an UnsafeSharedMemoryRegion built from a platform-specific handle
that was taken from another UnsafeSharedMemoryRegion instance. Returns an
invalid region iff the |handle| is invalid. CHECK-fails if the |handle|
isn't unsafe.
This should be used only by the code passing a handle across
process boundaries.
```

<a id="sym-1991562"></a>

## base::UnsafeSharedMemoryRegion::TakeHandleForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 52 · prototype

```
subtle::PlatformSharedMemoryRegion base::UnsafeSharedMemoryRegion::TakeHandleForSerialization(UnsafeSharedMemoryRegion region)
```

Комментарий исходника

```
Extracts a platform handle from the region. Ownership is transferred to the
returned region object.
This should be used only for sending the handle from the current
process to another.
```

<a id="sym-1991563"></a>

## base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 56 · prototype

```
base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991564"></a>

## base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 59 · prototype

```
base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion(UnsafeSharedMemoryRegion &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991565"></a>

## base::UnsafeSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 60 · prototype

```
UnsafeSharedMemoryRegion & base::UnsafeSharedMemoryRegion::operator =(UnsafeSharedMemoryRegion &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991566"></a>

## base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 62 · prototype

```
base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion(const UnsafeSharedMemoryRegion &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991567"></a>

## base::UnsafeSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 63 · prototype

```
UnsafeSharedMemoryRegion & base::UnsafeSharedMemoryRegion::operator =(const UnsafeSharedMemoryRegion &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991568"></a>

## base::UnsafeSharedMemoryRegion::~UnsafeSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 67 · prototype

```
base::UnsafeSharedMemoryRegion::~UnsafeSharedMemoryRegion()
```

Комментарий исходника

```
Destructor closes shared memory region if valid.
All created mappings will remain valid.
```

<a id="sym-1991569"></a>

## base::UnsafeSharedMemoryRegion::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 73 · prototype

```
UnsafeSharedMemoryRegion base::UnsafeSharedMemoryRegion::Duplicate() const
```

Комментарий исходника

```
Duplicates the underlying platform handle and creates a new
UnsafeSharedMemoryRegion instance that owns the newly created handle.
Returns a valid UnsafeSharedMemoryRegion on success, invalid otherwise.
The current region instance remains valid in any case.
```

<a id="sym-1991570"></a>

## base::UnsafeSharedMemoryRegion::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 81 · prototype

```
WritableSharedMemoryMapping base::UnsafeSharedMemoryRegion::Map(SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Maps the shared memory region into the caller's address space with write
access. The mapped address is guaranteed to have an alignment of
at least |subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment|.
Returns a valid WritableSharedMemoryMapping instance on success, invalid
otherwise. A custom |SharedMemoryMapper| for mapping (and later unmapping)
the region can be provided using the optional |mapper| parameter.
```

<a id="sym-1991571"></a>

## base::UnsafeSharedMemoryRegion::MapAt

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 93 · prototype

```
WritableSharedMemoryMapping base::UnsafeSharedMemoryRegion::MapAt(uint64_t offset,size_t size,SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Similar to `Map()`, but maps only `size` bytes of the shared memory block
at byte `offset`. Returns an invalid mapping if requested bytes are out of
the region limits.

`offset` does not need to be aligned; if `offset` is not a multiple of
`subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment`, then the
returned mapping will not respect alignment either. Internally, `offset`
and `size` are still first adjusted to respect alignment when mapping in
the shared memory region, but the returned mapping will be "unadjusted" to
match the exact `offset` and `size` requested.
```

<a id="sym-1991572"></a>

## base::UnsafeSharedMemoryRegion::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 98 · prototype

```
bool base::UnsafeSharedMemoryRegion::IsValid() const
```

Комментарий исходника

```
Whether the underlying platform handle is valid.
```

<a id="sym-1991573"></a>

## base::UnsafeSharedMemoryRegion::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 101 · function

```
size_t base::UnsafeSharedMemoryRegion::GetSize() const
```

AST · строки 101–104

```
102 Вызывает DCHECK(IsValid())
103 Возвращает handle_.GetSize()
```

<a id="sym-1991574"></a>

## base::UnsafeSharedMemoryRegion::GetGUID

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 107 · function

```
const UnguessableToken & base::UnsafeSharedMemoryRegion::GetGUID() const
```

Границы Ctags · строки 107–110

```
108 Вызывает DCHECK(IsValid())
109 Возвращает handle_.GetGUID()
```

<a id="sym-1991575"></a>

## base::UnsafeSharedMemoryRegion::GetPlatformHandle

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 114 · function

```
subtle::PlatformSharedMemoryHandle base::UnsafeSharedMemoryRegion::GetPlatformHandle() const
```

AST · строки 114–117

```
115 Вызывает DCHECK(IsValid())
116 Возвращает handle_.GetPlatformHandle()
```

<a id="sym-1991576"></a>

## base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 122 · prototype

```
base::UnsafeSharedMemoryRegion::UnsafeSharedMemoryRegion(subtle::PlatformSharedMemoryRegion handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991577"></a>

## base::UnsafeSharedMemoryRegion::set_create_hook

Source/ThirdParty/WebRTC/5414/Include/base/memory/unsafe_shared_memory_region.h, строка 124 · function

```
void base::UnsafeSharedMemoryRegion::set_create_hook(CreateFunction * hook)
```

Выполняет присваивание create_hook_ из hook. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в create_hook_ значение hook
```

<a id="sym-1991578"></a>

## base::ValuesEquivalent

Source/ThirdParty/WebRTC/5414/Include/base/memory/values_equivalent.h, строка 19 · function

```
bool base::ValuesEquivalent(const T * a,const T * b)
```

AST · строки 19–25

```
20 Если (a == b)
21   Возвращает true
22 Если (!a || !b)
23   Возвращает false
24 Возвращает *a == *b
```

<a id="sym-1991579"></a>

## base::ValuesEquivalent

Source/ThirdParty/WebRTC/5414/Include/base/memory/values_equivalent.h, строка 39 · function

```
bool base::ValuesEquivalent(const T & x,const T & y)
```

AST · строки 39–41

```
40 Возвращает ValuesEquivalent(x.get(), y.get())
```

<a id="sym-1991580"></a>

## base::ValuesEquivalent

Source/ThirdParty/WebRTC/5414/Include/base/memory/values_equivalent.h, строка 58 · function

```
bool base::ValuesEquivalent(const T & x,const T & y)
```

AST · строки 58–60

```
59 Возвращает ValuesEquivalent(x.Get(), y.Get())
```

<a id="sym-1991581"></a>

## base::WeakAutoReset::WeakAutoReset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 26 · prototype

```
base::WeakAutoReset::WeakAutoReset()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991582"></a>

## base::WeakAutoReset::WeakAutoReset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 32 · function

```
base::WeakAutoReset::WeakAutoReset(base::WeakPtr<T> ptr,U T::* field,U new_value)
```

AST · строки 32–35

```
33 Инициализирует — : ptr_(ptr), field_(field), old_value_(std::exchange(ptr.get()->*field, std::move(new_value)))
35 Пустое тело функции.
```

<a id="sym-1991583"></a>

## base::WeakAutoReset::WeakAutoReset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 38 · function

```
base::WeakAutoReset::WeakAutoReset(WeakAutoReset && other)
```

AST · строки 38–41

```
39 Инициализирует — : ptr_(std::move(other.ptr_)), field_(std::exchange(other.field_, nullptr)), old_value_(std::move(other.old_value_))
41 Пустое тело функции.
```

<a id="sym-1991584"></a>

## base::WeakAutoReset::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 44 · function

```
WeakAutoReset & base::WeakAutoReset::operator =(WeakAutoReset && other)
```

Границы Ctags · строки 44–54

```
45 Если (this != &other)
48   Вызывает Reset()
49   Записывает в ptr_ значение std::move(other.ptr_)
50   Записывает в field_ значение std::exchange(other.field_, nullptr)
51   Записывает в old_value_ значение std::move(other.old_value_)
53 Возвращает *this
```

<a id="sym-1991585"></a>

## base::WeakAutoReset::~WeakAutoReset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 56 · function

```
base::WeakAutoReset::~WeakAutoReset()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает Reset()
```

<a id="sym-1991586"></a>

## base::WeakAutoReset::Reset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_auto_reset.h, строка 59 · function

```
void base::WeakAutoReset::Reset()
```

AST с фрагментами · строки 59–62

```
60 Если (ptr_)
61   Записывает в ptr_.get()->*field_ значение std::move(old_value_)
```

<a id="sym-1991587"></a>

## base::internal::WeakReference::Flag::Flag

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 103 · prototype

```
base::internal::WeakReference::Flag::Flag()
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается Flag(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991588"></a>

## base::internal::WeakReference::Flag::Invalidate

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 105 · prototype

```
void base::internal::WeakReference::Flag::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991589"></a>

## base::internal::WeakReference::Flag::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 106 · prototype

```
bool base::internal::WeakReference::Flag::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991590"></a>

## base::internal::WeakReference::Flag::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 108 · prototype

```
bool base::internal::WeakReference::Flag::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991591"></a>

## base::internal::WeakReference::Flag::DetachFromSequence

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 111 · prototype

```
void base::internal::WeakReference::Flag::DetachFromSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991592"></a>

## base::internal::WeakReference::Flag::~Flag

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 117 · prototype

```
base::internal::WeakReference::Flag::~Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991593"></a>

## base::internal::WeakReference::Flag::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 119 · prototype

```
base::internal::WeakReference::Flag::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1991594"></a>

## base::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 123 · prototype

```
base::internal::WeakReference::WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991595"></a>

## base::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 124 · prototype

```
base::internal::WeakReference::WeakReference(const scoped_refptr<Flag> & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991596"></a>

## base::internal::WeakReference::~WeakReference

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 125 · prototype

```
base::internal::WeakReference::~WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991597"></a>

## base::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 127 · prototype

```
base::internal::WeakReference::WeakReference(WeakReference && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991598"></a>

## base::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 128 · prototype

```
base::internal::WeakReference::WeakReference(const WeakReference & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991599"></a>

## base::internal::WeakReference::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 129 · prototype

```
WeakReference & base::internal::WeakReference::operator =(WeakReference && other)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1991600"></a>

## base::internal::WeakReference::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 130 · prototype

```
WeakReference & base::internal::WeakReference::operator =(const WeakReference & other)
```

Явное объявление · строки 130–130

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1991601"></a>

## base::internal::WeakReference::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 132 · prototype

```
bool base::internal::WeakReference::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991602"></a>

## base::internal::WeakReference::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 133 · prototype

```
bool base::internal::WeakReference::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991603"></a>

## base::internal::WeakReferenceOwner::WeakReferenceOwner

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 141 · prototype

```
base::internal::WeakReferenceOwner::WeakReferenceOwner()
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается WeakReferenceOwner(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991604"></a>

## base::internal::WeakReferenceOwner::~WeakReferenceOwner

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 142 · prototype

```
base::internal::WeakReferenceOwner::~WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991605"></a>

## base::internal::WeakReferenceOwner::GetRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 144 · prototype

```
WeakReference base::internal::WeakReferenceOwner::GetRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991606"></a>

## base::internal::WeakReferenceOwner::HasRefs

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 146 · function

```
bool base::internal::WeakReferenceOwner::HasRefs() const
```

AST · строки 146–146

```
146 Возвращает !flag_->HasOneRef()
```

<a id="sym-1991607"></a>

## base::internal::WeakReferenceOwner::Invalidate

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 148 · prototype

```
void base::internal::WeakReferenceOwner::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991608"></a>

## base::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 160 · prototype

```
base::internal::WeakPtrBase::WeakPtrBase()
```

Вхождение вызова · строки 160–160

```
160 В теле другой функции вызывается WeakPtrBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991609"></a>

## base::internal::WeakPtrBase::~WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 161 · prototype

```
base::internal::WeakPtrBase::~WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991610"></a>

## base::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 163 · prototype

```
base::internal::WeakPtrBase::WeakPtrBase(const WeakPtrBase & other)
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991611"></a>

## base::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 164 · prototype

```
base::internal::WeakPtrBase::WeakPtrBase(WeakPtrBase && other)
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991612"></a>

## base::internal::WeakPtrBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 165 · prototype

```
WeakPtrBase & base::internal::WeakPtrBase::operator =(const WeakPtrBase & other)
```

Явное объявление · строки 165–165

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1991613"></a>

## base::internal::WeakPtrBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 166 · prototype

```
WeakPtrBase & base::internal::WeakPtrBase::operator =(WeakPtrBase && other)
```

Явное объявление · строки 166–166

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1991614"></a>

## base::internal::WeakPtrBase::reset

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 168 · function

```
void base::internal::WeakPtrBase::reset()
```

AST · строки 168–171

```
169 Записывает в ref_ значение internal::WeakReference()
170 Записывает в ptr_ значение 0
```

<a id="sym-1991615"></a>

## base::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 174 · prototype

```
base::internal::WeakPtrBase::WeakPtrBase(const WeakReference & ref,uintptr_t ptr)
```

Вхождение вызова · строки 174–174

```
174 В теле другой функции вызывается WeakPtrBase(const WeakReference& ref, uintptr_t ptr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991616"></a>

## base::internal::SupportsWeakPtrBase::StaticAsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 195 · function

```
WeakPtr<Derived> base::internal::SupportsWeakPtrBase::StaticAsWeakPtr(Derived * t)
```

AST · строки 195–200

```
196 Операция — static_assert( std::is_base_of<internal::SupportsWeakPtrBase, Derived>::value, "AsWeakPtr argument must inherit from SupportsWeakPtr");
199 Возвращает AsWeakPtrImpl<Derived>(t)
```

<a id="sym-1991617"></a>

## base::internal::SupportsWeakPtrBase::AsWeakPtrImpl

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 207 · function

```
WeakPtr<Derived> base::internal::SupportsWeakPtrBase::AsWeakPtrImpl(SupportsWeakPtr<Base> * t)
```

AST · строки 207–211

```
208 Объявляет — WeakPtr<Base> ptr = t->AsWeakPtr();
209 Возвращает WeakPtr<Derived>( ptr.ref_, static_cast<Derived*>(reinterpret_cast<Base*>(ptr.ptr_)))
```

<a id="sym-1991618"></a>

## base::internal::MakeSafeRefFromWeakPtrInternals

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 216 · prototype

```
SafeRef<T> base::internal::MakeSafeRefFromWeakPtrInternals(const internal::WeakReference & ref,T * ptr)
```

[Разбор связанной реализации](symbols-1992.md#sym-1991430)

Комментарий исходника

```
Forward declaration from safe_ptr.h.
```

<a id="sym-1991619"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 239 · prototype

```
base::WeakPtr::WeakPtr()
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991620"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 240 · function

```
base::WeakPtr::WeakPtr(std::nullptr_t)
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1991621"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 247 · function

```
base::WeakPtr::WeakPtr(const WeakPtr<U> & other)
```

AST · строки 247–252

```
247 Инициализирует — : WeakPtrBase(other)
250 Объявляет — T* t_ptr = reinterpret_cast<U*>(ptr_);
251 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t_ptr)
```

<a id="sym-1991622"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 256 · function

```
base::WeakPtr::WeakPtr(WeakPtr<U> && other)
```

AST · строки 256–262

```
257 Инициализирует — : WeakPtrBase(std::move(other))
260 Объявляет — T* t_ptr = reinterpret_cast<U*>(ptr_);
261 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t_ptr)
```

<a id="sym-1991623"></a>

## base::WeakPtr::get

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 264 · function

```
T * base::WeakPtr::get() const
```

AST · строки 264–266

```
265 Возвращает ref_.IsValid() ? reinterpret_cast<T*>(ptr_) : nullptr
```

<a id="sym-1991624"></a>

## base::WeakPtr::operator *

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 268 · function

```
T & base::WeakPtr::operator *() const
```

Границы Ctags · строки 268–271

```
269 Вызывает CHECK(ref_.IsValid())
270 Возвращает *reinterpret_cast<T*>(ptr_)
```

<a id="sym-1991625"></a>

## base::WeakPtr::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 272 · function

```
T * base::WeakPtr::operator ->() const
```

AST · строки 272–275

```
273 Вызывает CHECK(ref_.IsValid())
274 Возвращает reinterpret_cast<T*>(ptr_)
```

<a id="sym-1991626"></a>

## base::WeakPtr::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 278 · function

```
base::WeakPtr::operator bool() const
```

Границы Ctags · строки 278–278

```
278 Возвращает get() != nullptr
```

<a id="sym-1991627"></a>

## base::WeakPtr::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 287 · function

```
bool base::WeakPtr::MaybeValid() const
```

Возвращает результат ref_.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает ref_.MaybeValid()
```

<a id="sym-1991628"></a>

## base::WeakPtr::WasInvalidated

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 292 · function

```
bool base::WeakPtr::WasInvalidated() const
```

AST · строки 292–292

```
292 Возвращает ptr_ && !ref_.IsValid()
```

<a id="sym-1991629"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 305 · function

```
base::WeakPtr::WeakPtr(const internal::WeakReference & ref,T * ptr)
```

AST · строки 305–306

```
306 Инициализирует — : WeakPtrBase(ref, reinterpret_cast<uintptr_t>(ptr))
306 Пустое тело функции.
```

<a id="sym-1991630"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 311 · function

```
bool base::operator !=(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 311–313

```
312 Возвращает !(weak_ptr == nullptr)
```

<a id="sym-1991631"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 315 · function

```
bool base::operator !=(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор != для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 315–317

```
316 Возвращает weak_ptr != nullptr
```

<a id="sym-1991632"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 319 · function

```
bool base::operator ==(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 319–321

```
320 Возвращает weak_ptr.get() == nullptr
```

<a id="sym-1991633"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 323 · function

```
bool base::operator ==(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор == для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 323–325

```
324 Возвращает weak_ptr == nullptr
```

<a id="sym-1991634"></a>

## base::internal::WeakPtrFactoryBase::WeakPtrFactoryBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 330 · prototype

```
base::internal::WeakPtrFactoryBase::WeakPtrFactoryBase(uintptr_t ptr)
```

Вхождение вызова · строки 330–330

```
330 В теле другой функции вызывается WeakPtrFactoryBase(uintptr_t ptr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991635"></a>

## base::internal::WeakPtrFactoryBase::~WeakPtrFactoryBase

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 331 · prototype

```
base::internal::WeakPtrFactoryBase::~WeakPtrFactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991636"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 345 · prototype

```
base::WeakPtrFactory::WeakPtrFactory()
```

Явное объявление · строки 345–345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991637"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 347 · function

```
base::WeakPtrFactory::WeakPtrFactory(T * ptr)
```

AST · строки 347–348

```
348 Инициализирует — : WeakPtrFactoryBase(reinterpret_cast<uintptr_t>(ptr))
348 Пустое тело функции.
```

<a id="sym-1991638"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 350 · prototype

```
base::WeakPtrFactory::WeakPtrFactory(const WeakPtrFactory &)
```

Явное объявление · строки 350–350

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991639"></a>

## base::WeakPtrFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 351 · prototype

```
WeakPtrFactory & base::WeakPtrFactory::operator =(const WeakPtrFactory &)
```

Явное объявление · строки 351–351

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991640"></a>

## base::WeakPtrFactory::~WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 353 · prototype

```
base::WeakPtrFactory::~WeakPtrFactory()
```

Явное объявление · строки 353–353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991641"></a>

## base::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 355 · function

```
WeakPtr<const T> base::WeakPtrFactory::GetWeakPtr() const
```

AST · строки 355–358

```
356 Возвращает WeakPtr<const T>(weak_reference_owner_.GetRef(), reinterpret_cast<const T*>(ptr_))
```

<a id="sym-1991642"></a>

## base::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 363 · function

```
WeakPtr<T> base::WeakPtrFactory::GetWeakPtr()
```

AST · строки 363–366

```
364 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1991643"></a>

## base::WeakPtrFactory::GetMutableWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 371 · function

```
WeakPtr<T> base::WeakPtrFactory::GetMutableWeakPtr() const
```

AST · строки 371–374

```
372 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1991644"></a>

## base::WeakPtrFactory::GetSafeRef

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 384 · function

```
SafeRef<T> base::WeakPtrFactory::GetSafeRef() const
```

AST · строки 384–387

```
385 Возвращает internal::MakeSafeRefFromWeakPtrInternals( weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1991645"></a>

## base::WeakPtrFactory::InvalidateWeakPtrs

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 390 · function

```
void base::WeakPtrFactory::InvalidateWeakPtrs()
```

AST · строки 390–393

```
391 Вызывает DCHECK(ptr_)
392 Вызывает weak_reference_owner_.Invalidate()
```

<a id="sym-1991646"></a>

## base::WeakPtrFactory::HasWeakPtrs

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 396 · function

```
bool base::WeakPtrFactory::HasWeakPtrs() const
```

AST · строки 396–399

```
397 Вызывает DCHECK(ptr_)
398 Возвращает weak_reference_owner_.HasRefs()
```

<a id="sym-1991647"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 410 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr()
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991648"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 412 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr(const SupportsWeakPtr &)
```

Явное объявление · строки 412–412

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991649"></a>

## base::SupportsWeakPtr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 413 · prototype

```
SupportsWeakPtr & base::SupportsWeakPtr::operator =(const SupportsWeakPtr &)
```

Явное объявление · строки 413–413

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991650"></a>

## base::SupportsWeakPtr::AsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 415 · function

```
WeakPtr<T> base::SupportsWeakPtr::AsWeakPtr()
```

AST · строки 415–417

```
416 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), static_cast<T*>(this))
```

<a id="sym-1991651"></a>

## base::SupportsWeakPtr::~SupportsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 420 · prototype

```
base::SupportsWeakPtr::~SupportsWeakPtr()
```

Явное объявление · строки 420–420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991652"></a>

## base::AsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/memory/weak_ptr.h, строка 445 · function

```
WeakPtr<Derived> base::AsWeakPtr(Derived * t)
```

AST · строки 445–447

```
446 Возвращает internal::SupportsWeakPtrBase::StaticAsWeakPtr<Derived>(t)
```

<a id="sym-1991653"></a>

## base::WritableSharedMemoryRegion::Create

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 39 · prototype

```
WritableSharedMemoryRegion base::WritableSharedMemoryRegion::Create(size_t size)
```

Комментарий исходника

```
Creates a new WritableSharedMemoryRegion instance of a given
size that can be used for mapping writable shared memory into the virtual
address space.
```

<a id="sym-1991654"></a>

## base::WritableSharedMemoryRegion::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 48 · prototype

```
WritableSharedMemoryRegion base::WritableSharedMemoryRegion::Deserialize(subtle::PlatformSharedMemoryRegion handle)
```

Комментарий исходника

```
Returns a WritableSharedMemoryRegion built from a platform handle that was
taken from another WritableSharedMemoryRegion instance. Returns an invalid
region iff the |handle| is invalid. CHECK-fails if the |handle| isn't
writable.
This should be used only by the code passing handles across process
boundaries.
```

<a id="sym-1991655"></a>

## base::WritableSharedMemoryRegion::TakeHandleForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 55 · prototype

```
subtle::PlatformSharedMemoryRegion base::WritableSharedMemoryRegion::TakeHandleForSerialization(WritableSharedMemoryRegion region)
```

Комментарий исходника

```
Extracts a platform handle from the region. Ownership is transferred to the
returned region object.
This should be used only for sending the handle from the current
process to another.
```

<a id="sym-1991656"></a>

## base::WritableSharedMemoryRegion::ConvertToReadOnly

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 60 · prototype

```
ReadOnlySharedMemoryRegion base::WritableSharedMemoryRegion::ConvertToReadOnly(WritableSharedMemoryRegion region)
```

Комментарий исходника

```
Makes the region read-only. No new writable mappings of the region can be
created after this call. Returns an invalid region on failure.
```

<a id="sym-1991657"></a>

## base::WritableSharedMemoryRegion::ConvertToUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 65 · prototype

```
UnsafeSharedMemoryRegion base::WritableSharedMemoryRegion::ConvertToUnsafe(WritableSharedMemoryRegion region)
```

Комментарий исходника

```
Makes the region unsafe. The region cannot be converted to read-only after
this call. Returns an invalid region on failure.
```

<a id="sym-1991658"></a>

## base::WritableSharedMemoryRegion::WritableSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 69 · prototype

```
base::WritableSharedMemoryRegion::WritableSharedMemoryRegion()
```

Комментарий исходника

```
Default constructor initializes an invalid instance.
```

<a id="sym-1991659"></a>

## base::WritableSharedMemoryRegion::WritableSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 72 · prototype

```
base::WritableSharedMemoryRegion::WritableSharedMemoryRegion(WritableSharedMemoryRegion &&)
```

Комментарий исходника

```
Move operations are allowed.
```

<a id="sym-1991660"></a>

## base::WritableSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 73 · prototype

```
WritableSharedMemoryRegion & base::WritableSharedMemoryRegion::operator =(WritableSharedMemoryRegion &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991661"></a>

## base::WritableSharedMemoryRegion::WritableSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 75 · prototype

```
base::WritableSharedMemoryRegion::WritableSharedMemoryRegion(const WritableSharedMemoryRegion &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991662"></a>

## base::WritableSharedMemoryRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 76 · prototype

```
WritableSharedMemoryRegion & base::WritableSharedMemoryRegion::operator =(const WritableSharedMemoryRegion &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991663"></a>

## base::WritableSharedMemoryRegion::~WritableSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 81 · prototype

```
base::WritableSharedMemoryRegion::~WritableSharedMemoryRegion()
```

Комментарий исходника

```
Destructor closes shared memory region if valid.
All created mappings will remain valid.
```

<a id="sym-1991664"></a>

## base::WritableSharedMemoryRegion::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 89 · prototype

```
WritableSharedMemoryMapping base::WritableSharedMemoryRegion::Map(SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Maps the shared memory region into the caller's address space with write
access. The mapped address is guaranteed to have an alignment of
at least |subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment|.
Returns a valid WritableSharedMemoryMapping instance on success, invalid
otherwise. A custom |SharedMemoryMapper| for mapping (and later unmapping)
the region can be provided using the optional |mapper| parameter.
```

<a id="sym-1991665"></a>

## base::WritableSharedMemoryRegion::MapAt

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 101 · prototype

```
WritableSharedMemoryMapping base::WritableSharedMemoryRegion::MapAt(uint64_t offset,size_t size,SharedMemoryMapper * mapper=nullptr) const
```

Комментарий исходника

```
Similar to `Map()`, but maps only `size` bytes of the shared memory block
at byte `offset`. Returns an invalid mapping if requested bytes are out of
the region limits.

`offset` does not need to be aligned; if `offset` is not a multiple of
`subtle::PlatformSharedMemoryRegion::kMapMinimumAlignment`, then the
returned mapping will not respect alignment either. Internally, `offset`
and `size` are still first adjusted to respect alignment when mapping in
the shared memory region, but the returned mapping will be "unadjusted" to
match the exact `offset` and `size` requested.
```

<a id="sym-1991666"></a>

## base::WritableSharedMemoryRegion::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 106 · prototype

```
bool base::WritableSharedMemoryRegion::IsValid() const
```

Комментарий исходника

```
Whether underlying platform handles are valid.
```

<a id="sym-1991667"></a>

## base::WritableSharedMemoryRegion::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 109 · function

```
size_t base::WritableSharedMemoryRegion::GetSize() const
```

AST · строки 109–112

```
110 Вызывает DCHECK(IsValid())
111 Возвращает handle_.GetSize()
```

<a id="sym-1991668"></a>

## base::WritableSharedMemoryRegion::GetGUID

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 115 · function

```
const UnguessableToken & base::WritableSharedMemoryRegion::GetGUID() const
```

Границы Ctags · строки 115–118

```
116 Вызывает DCHECK(IsValid())
117 Возвращает handle_.GetGUID()
```

<a id="sym-1991669"></a>

## base::WritableSharedMemoryRegion::UnsafeGetPlatformHandle

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 126 · function

```
HANDLE base::WritableSharedMemoryRegion::UnsafeGetPlatformHandle() const
```

Возвращает результат handle_.GetPlatformHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает handle_.GetPlatformHandle()
```

<a id="sym-1991670"></a>

## base::WritableSharedMemoryRegion::WritableSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 132 · prototype

```
base::WritableSharedMemoryRegion::WritableSharedMemoryRegion(subtle::PlatformSharedMemoryRegion handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991671"></a>

## base::WritableSharedMemoryRegion::set_create_hook

Source/ThirdParty/WebRTC/5414/Include/base/memory/writable_shared_memory_region.h, строка 135 · function

```
void base::WritableSharedMemoryRegion::set_create_hook(CreateFunction * hook)
```

Выполняет присваивание create_hook_ из hook. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в create_hook_ значение hook
```

<a id="sym-1991672"></a>

## base::MessagePump::OverrideMessagePumpForUIFactory

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 30 · prototype

```
void base::MessagePump::OverrideMessagePumpForUIFactory(MessagePumpFactory * factory)
```

Комментарий исходника

```
Uses the given base::MessagePumpFactory to override the default MessagePump
implementation for 'MessagePumpType::UI'. May only be called once.
```

<a id="sym-1991673"></a>

## base::MessagePump::IsMessagePumpForUIFactoryOveridden

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 33 · prototype

```
bool base::MessagePump::IsMessagePumpForUIFactoryOveridden()
```

Комментарий исходника

```
Returns true if the MessagePumpForUI has been overidden.
```

<a id="sym-1991674"></a>

## base::MessagePump::Create

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 36 · prototype

```
std::unique_ptr<MessagePump> base::MessagePump::Create(MessagePumpType type)
```

Комментарий исходника

```
Creates the default MessagePump based on |type|. Caller owns return value.
```

<a id="sym-1991675"></a>

## base::MessagePump::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 42 · prototype

```
base::MessagePump::Delegate::~Delegate()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991676"></a>

## base::MessagePump::Delegate::NextWorkInfo::remaining_delay

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 47 · function

```
TimeDelta base::MessagePump::Delegate::NextWorkInfo::remaining_delay() const
```

AST · строки 47–51

```
48 Вызывает DCHECK(!delayed_run_time.is_null() && !delayed_run_time.is_max())
49 Вызывает DCHECK_GE(TimeTicks::Now(), recent_now)
50 Возвращает delayed_run_time - recent_now
```

<a id="sym-1991677"></a>

## base::MessagePump::Delegate::NextWorkInfo::is_immediate

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 54 · function

```
bool base::MessagePump::Delegate::NextWorkInfo::is_immediate() const
```

Возвращает результат delayed_run_time.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает delayed_run_time.is_null()
```

<a id="sym-1991678"></a>

## base::MessagePump::Delegate::DoWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 80 · prototype

```
NextWorkInfo base::MessagePump::Delegate::DoWork()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991679"></a>

## base::MessagePump::Delegate::DoIdleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 85 · prototype

```
bool base::MessagePump::Delegate::DoIdleWork()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991680"></a>

## base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 89 · function

```
base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem()
```

AST · строки 89–89

```
89 Инициализирует — : outer_(nullptr)
89 Пустое тело функции.
```

<a id="sym-1991681"></a>

## base::MessagePump::Delegate::ScopedDoWorkItem::~ScopedDoWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 91 · function

```
base::MessagePump::Delegate::ScopedDoWorkItem::~ScopedDoWorkItem()
```

AST · строки 91–94

```
92 Если (outer_)
93   Вызывает outer_->OnEndWorkItem()
```

<a id="sym-1991682"></a>

## base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 96 · function

```
base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem(ScopedDoWorkItem && rhs)
```

AST · строки 96–97

```
97 Инициализирует — : outer_(std::exchange(rhs.outer_, nullptr))
97 Пустое тело функции.
```

<a id="sym-1991683"></a>

## base::MessagePump::Delegate::ScopedDoWorkItem::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 98 · function

```
ScopedDoWorkItem & base::MessagePump::Delegate::ScopedDoWorkItem::operator =(ScopedDoWorkItem && rhs)
```

Границы Ctags · строки 98–101

```
99 Записывает в outer_ значение std::exchange(rhs.outer_, nullptr)
100 Возвращает *this
```

<a id="sym-1991684"></a>

## base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 106 · function

```
base::MessagePump::Delegate::ScopedDoWorkItem::ScopedDoWorkItem(Delegate * outer)
```

AST · строки 106–108

```
106 Инициализирует — : outer_(outer)
107 Вызывает outer_->OnBeginWorkItem()
```

<a id="sym-1991685"></a>

## base::MessagePump::Delegate::BeginWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 121 · function

```
ScopedDoWorkItem base::MessagePump::Delegate::BeginWorkItem()
```

Возвращает результат ScopedDoWorkItem с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–123

```
122 Возвращает ScopedDoWorkItem(this)
```

<a id="sym-1991686"></a>

## base::MessagePump::Delegate::BeforeWait

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 128 · prototype

```
void base::MessagePump::Delegate::BeforeWait()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991687"></a>

## base::MessagePump::Delegate::OnBeginWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 132 · prototype

```
void base::MessagePump::Delegate::OnBeginWorkItem()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991688"></a>

## base::MessagePump::Delegate::OnEndWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 133 · prototype

```
void base::MessagePump::Delegate::OnEndWorkItem()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991689"></a>

## base::MessagePump::MessagePump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 136 · prototype

```
base::MessagePump::MessagePump()
```

Вхождение вызова · строки 136–136

```
136 В теле другой функции вызывается MessagePump(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991690"></a>

## base::MessagePump::~MessagePump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 137 · prototype

```
base::MessagePump::~MessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991691"></a>

## base::MessagePump::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 204 · prototype

```
void base::MessagePump::Run(Delegate * delegate)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991692"></a>

## base::MessagePump::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 208 · prototype

```
void base::MessagePump::Quit()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991693"></a>

## base::MessagePump::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 219 · prototype

```
void base::MessagePump::ScheduleWork()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991694"></a>

## base::MessagePump::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 230 · prototype

```
void base::MessagePump::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991695"></a>

## base::MessagePump::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump.h, строка 234 · prototype

```
void base::MessagePump::SetTimerSlack(TimerSlack timer_slack)
```

Комментарий исходника

```
Sets the timer slack to the specified value.
```

<a id="sym-1991696"></a>

## base::MessagePumpForUI::MessagePumpForUI

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 31 · prototype

```
base::MessagePumpForUI::MessagePumpForUI()
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается MessagePumpForUI(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991697"></a>

## base::MessagePumpForUI::MessagePumpForUI

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 33 · prototype

```
base::MessagePumpForUI::MessagePumpForUI(const MessagePumpForUI &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991698"></a>

## base::MessagePumpForUI::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 34 · prototype

```
MessagePumpForUI & base::MessagePumpForUI::operator =(const MessagePumpForUI &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991699"></a>

## base::MessagePumpForUI::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 38 · prototype

```
void base::MessagePumpForUI::Run(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991700"></a>

## base::MessagePumpForUI::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 39 · prototype

```
void base::MessagePumpForUI::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991701"></a>

## base::MessagePumpForUI::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 40 · prototype

```
void base::MessagePumpForUI::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991702"></a>

## base::MessagePumpForUI::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 41 · prototype

```
void base::MessagePumpForUI::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991703"></a>

## base::MessagePumpForUI::Attach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 46 · prototype

```
void base::MessagePumpForUI::Attach(Delegate * delegate)
```

Комментарий исходника

```
Attaches |delegate| to this native MessagePump. |delegate| will from then
on be invoked by the native loop to process application tasks.
```

<a id="sym-1991704"></a>

## base::MessagePumpForUI::Abort

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 52 · function

```
void base::MessagePumpForUI::Abort()
```

Выполняет присваивание should_abort_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в should_abort_ значение true
```

<a id="sym-1991705"></a>

## base::MessagePumpForUI::IsAborted

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 53 · function

```
bool base::MessagePumpForUI::IsAborted()
```

AST · строки 53–53

```
53 Возвращает should_abort_
```

<a id="sym-1991706"></a>

## base::MessagePumpForUI::ShouldQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 54 · function

```
bool base::MessagePumpForUI::ShouldQuit() const
```

AST · строки 54–54

```
54 Возвращает should_abort_ || quit_
```

<a id="sym-1991707"></a>

## base::MessagePumpForUI::QuitWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 58 · prototype

```
void base::MessagePumpForUI::QuitWhenIdle(base::OnceClosure callback)
```

Комментарий исходника

```
Tells the RunLoop to quit when idle, calling the callback when it's safe
for the Thread to stop.
```

<a id="sym-1991708"></a>

## base::MessagePumpForUI::OnDelayedLooperCallback

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 62 · prototype

```
void base::MessagePumpForUI::OnDelayedLooperCallback()
```

Комментарий исходника

```
These functions are only public so that the looper callbacks can call them,
and should not be called from outside this class.
```

<a id="sym-1991709"></a>

## base::MessagePumpForUI::OnNonDelayedLooperCallback

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 63 · prototype

```
void base::MessagePumpForUI::OnNonDelayedLooperCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991710"></a>

## base::MessagePumpForUI::OnResumeNonDelayedLooperCallback

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 64 · prototype

```
void base::MessagePumpForUI::OnResumeNonDelayedLooperCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991711"></a>

## base::MessagePumpForUI::SetDelegate

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 67 · prototype

```
Delegate * base::MessagePumpForUI::SetDelegate(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991712"></a>

## base::MessagePumpForUI::SetQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 68 · prototype

```
bool base::MessagePumpForUI::SetQuit(bool quit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991713"></a>

## base::MessagePumpForUI::DoDelayedLooperWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 69 · prototype

```
void base::MessagePumpForUI::DoDelayedLooperWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991714"></a>

## base::MessagePumpForUI::DoNonDelayedLooperWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 70 · prototype

```
void base::MessagePumpForUI::DoNonDelayedLooperWork(bool do_idle_work)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991715"></a>

## base::MessagePumpForUI::ScheduleWorkInternal

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 73 · prototype

```
void base::MessagePumpForUI::ScheduleWorkInternal(bool do_idle_work)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991716"></a>

## base::MessagePumpForUI::ScheduleWorkWithDelay

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 75 · prototype

```
void base::MessagePumpForUI::ScheduleWorkWithDelay()
```

Комментарий исходника

```
Schedules an invocation of OnNonDelayedLoopedWork after |yield_duration_|.
```

<a id="sym-1991717"></a>

## base::MessagePumpForUI::DoIdleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_android.h, строка 76 · prototype

```
void base::MessagePumpForUI::DoIdleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991718"></a>

## base::MessagePumpDefault::MessagePumpDefault

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 18 · prototype

```
base::MessagePumpDefault::MessagePumpDefault()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается MessagePumpDefault(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991719"></a>

## base::MessagePumpDefault::MessagePumpDefault

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 20 · prototype

```
base::MessagePumpDefault::MessagePumpDefault(const MessagePumpDefault &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991720"></a>

## base::MessagePumpDefault::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 21 · prototype

```
MessagePumpDefault & base::MessagePumpDefault::operator =(const MessagePumpDefault &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991721"></a>

## base::MessagePumpDefault::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 26 · prototype

```
void base::MessagePumpDefault::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1991722"></a>

## base::MessagePumpDefault::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 27 · prototype

```
void base::MessagePumpDefault::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991723"></a>

## base::MessagePumpDefault::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 28 · prototype

```
void base::MessagePumpDefault::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991724"></a>

## base::MessagePumpDefault::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 29 · prototype

```
void base::MessagePumpDefault::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991725"></a>

## base::MessagePumpDefault::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_default.h, строка 32 · prototype

```
void base::MessagePumpDefault::SetTimerSlack(TimerSlack timer_slack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991726"></a>

## base::MessagePumpEpoll::MessagePumpEpoll

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 37 · prototype

```
base::MessagePumpEpoll::MessagePumpEpoll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991727"></a>

## base::MessagePumpEpoll::MessagePumpEpoll

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 38 · prototype

```
base::MessagePumpEpoll::MessagePumpEpoll(const MessagePumpEpoll &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991728"></a>

## base::MessagePumpEpoll::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 39 · prototype

```
MessagePumpEpoll & base::MessagePumpEpoll::operator =(const MessagePumpEpoll &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991729"></a>

## base::MessagePumpEpoll::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 42 · prototype

```
bool base::MessagePumpEpoll::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * watcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991730"></a>

## base::MessagePumpEpoll::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 49 · prototype

```
void base::MessagePumpEpoll::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1991731"></a>

## base::MessagePumpEpoll::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 50 · prototype

```
void base::MessagePumpEpoll::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991732"></a>

## base::MessagePumpEpoll::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 51 · prototype

```
void base::MessagePumpEpoll::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991733"></a>

## base::MessagePumpEpoll::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 52 · prototype

```
void base::MessagePumpEpoll::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991734"></a>

## base::MessagePumpEpoll::EpollEventEntry::EpollEventEntry

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 68 · prototype

```
base::MessagePumpEpoll::EpollEventEntry::EpollEventEntry(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991735"></a>

## base::MessagePumpEpoll::EpollEventEntry::EpollEventEntry

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 69 · prototype

```
base::MessagePumpEpoll::EpollEventEntry::EpollEventEntry(const EpollEventEntry &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991736"></a>

## base::MessagePumpEpoll::EpollEventEntry::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 70 · prototype

```
EpollEventEntry & base::MessagePumpEpoll::EpollEventEntry::operator =(const EpollEventEntry &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991737"></a>

## base::MessagePumpEpoll::EpollEventEntry::~EpollEventEntry

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 71 · prototype

```
base::MessagePumpEpoll::EpollEventEntry::~EpollEventEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991738"></a>

## base::MessagePumpEpoll::EpollEventEntry::ComputeActiveEvents

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 79 · prototype

```
uint32_t base::MessagePumpEpoll::EpollEventEntry::ComputeActiveEvents()
```

Комментарий исходника

```
Returns the combined set of epoll event flags which should be monitored
by the epoll instance for `fd`. This is based on a combination of the
parameters of all currently active elements in `interests`. Namely:
- EPOLLIN is set if any active Interest wants to `read`.
- EPOLLOUT is set if any active Interest wants to `write`.
- EPOLLONESHOT is set if all active Interests are one-shot.
```

<a id="sym-1991739"></a>

## base::MessagePumpEpoll::RunState::RunState

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 98 · function

```
base::MessagePumpEpoll::RunState::RunState(Delegate * delegate)
```

AST · строки 98–98

```
98 Инициализирует — : delegate(delegate)
98 Пустое тело функции.
```

<a id="sym-1991740"></a>

## base::MessagePumpEpoll::AddEpollEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 108 · prototype

```
void base::MessagePumpEpoll::AddEpollEvent(EpollEventEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991741"></a>

## base::MessagePumpEpoll::UpdateEpollEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 109 · prototype

```
void base::MessagePumpEpoll::UpdateEpollEvent(EpollEventEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991742"></a>

## base::MessagePumpEpoll::UnregisterInterest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 110 · prototype

```
void base::MessagePumpEpoll::UnregisterInterest(const scoped_refptr<Interest> & interest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991743"></a>

## base::MessagePumpEpoll::WaitForEpollEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 111 · prototype

```
bool base::MessagePumpEpoll::WaitForEpollEvent(TimeDelta timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991744"></a>

## base::MessagePumpEpoll::OnEpollEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 112 · prototype

```
void base::MessagePumpEpoll::OnEpollEvent(const epoll_event & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991745"></a>

## base::MessagePumpEpoll::HandleEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 113 · prototype

```
void base::MessagePumpEpoll::HandleEvent(int fd,bool can_read,bool can_write,FdWatchController * controller)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991746"></a>

## base::MessagePumpEpoll::HandleWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 117 · prototype

```
void base::MessagePumpEpoll::HandleWakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991747"></a>

## base::MessagePumpEpoll::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_epoll.h, строка 137 · prototype

```
base::MessagePumpEpoll::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
WatchFileDescriptor() must be called from this thread, and so must
FdWatchController::StopWatchingFileDescriptor().
```

<a id="sym-1991748"></a>

## base::MessagePumpFuchsia::ZxHandleWatcher::OnZxHandleSignalled

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 31 · prototype

```
void base::MessagePumpFuchsia::ZxHandleWatcher::OnZxHandleSignalled(zx_handle_t handle,zx_signals_t signals)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991749"></a>

## base::MessagePumpFuchsia::ZxHandleWatcher::~ZxHandleWatcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 35 · prototype

```
base::MessagePumpFuchsia::ZxHandleWatcher::~ZxHandleWatcher()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1991750"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::ZxHandleWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 41 · prototype

```
base::MessagePumpFuchsia::ZxHandleWatchController::ZxHandleWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991751"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::ZxHandleWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 43 · prototype

```
base::MessagePumpFuchsia::ZxHandleWatchController::ZxHandleWatchController(const ZxHandleWatchController &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991752"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 44 · prototype

```
ZxHandleWatchController & base::MessagePumpFuchsia::ZxHandleWatchController::operator =(const ZxHandleWatchController &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991753"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::~ZxHandleWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 47 · prototype

```
base::MessagePumpFuchsia::ZxHandleWatchController::~ZxHandleWatchController()
```

Комментарий исходника

```
Deleting the Controller implicitly calls StopWatchingZxHandle.
```

<a id="sym-1991754"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::StopWatchingZxHandle

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 51 · prototype

```
bool base::MessagePumpFuchsia::ZxHandleWatchController::StopWatchingZxHandle()
```

Комментарий исходника

```
Stop watching the handle, always safe to call.  No-op if there's nothing
to do.
```

<a id="sym-1991755"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::created_from_location

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 53 · function

```
const Location & base::MessagePumpFuchsia::ZxHandleWatchController::created_from_location()
```

Границы Ctags · строки 53–53

```
53 Возвращает created_from_location_
```

<a id="sym-1991756"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::WaitBegin

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 58 · prototype

```
bool base::MessagePumpFuchsia::ZxHandleWatchController::WaitBegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991757"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::is_active

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 60 · function

```
bool base::MessagePumpFuchsia::ZxHandleWatchController::is_active() const
```

Результат определяет оператор != для левого операнда async_wait_t::handler и правого операнда nullptr.

AST · строки 60–60

```
60 Возвращает async_wait_t::handler != nullptr
```

<a id="sym-1991758"></a>

## base::MessagePumpFuchsia::ZxHandleWatchController::HandleSignal

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 62 · prototype

```
void base::MessagePumpFuchsia::ZxHandleWatchController::HandleSignal(async_dispatcher_t * async,async_wait_t * wait,zx_status_t status,const zx_packet_signal_t * signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991759"></a>

## base::MessagePumpFuchsia::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 92 · prototype

```
base::MessagePumpFuchsia::FdWatchController::FdWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991760"></a>

## base::MessagePumpFuchsia::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 94 · prototype

```
base::MessagePumpFuchsia::FdWatchController::FdWatchController(const FdWatchController &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991761"></a>

## base::MessagePumpFuchsia::FdWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 95 · prototype

```
FdWatchController & base::MessagePumpFuchsia::FdWatchController::operator =(const FdWatchController &)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991762"></a>

## base::MessagePumpFuchsia::FdWatchController::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 100 · prototype

```
bool base::MessagePumpFuchsia::FdWatchController::StopWatchingFileDescriptor()
```

Комментарий исходника

```
FdWatchControllerInterface:
```

<a id="sym-1991763"></a>

## base::MessagePumpFuchsia::FdWatchController::WaitBegin

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 106 · prototype

```
bool base::MessagePumpFuchsia::FdWatchController::WaitBegin()
```

Комментарий исходника

```
Determines the desires signals, and begins waiting on the handle.
```

<a id="sym-1991764"></a>

## base::MessagePumpFuchsia::FdWatchController::OnZxHandleSignalled

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 109 · prototype

```
void base::MessagePumpFuchsia::FdWatchController::OnZxHandleSignalled(zx_handle_t handle,zx_signals_t signals)
```

Комментарий исходника

```
ZxHandleWatcher interface.
```

<a id="sym-1991765"></a>

## base::MessagePumpFuchsia::MessagePumpFuchsia

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 127 · prototype

```
base::MessagePumpFuchsia::MessagePumpFuchsia()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991766"></a>

## base::MessagePumpFuchsia::MessagePumpFuchsia

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 129 · prototype

```
base::MessagePumpFuchsia::MessagePumpFuchsia(const MessagePumpFuchsia &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991767"></a>

## base::MessagePumpFuchsia::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 130 · prototype

```
MessagePumpFuchsia & base::MessagePumpFuchsia::operator =(const MessagePumpFuchsia &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991768"></a>

## base::MessagePumpFuchsia::WatchZxHandle

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 134 · prototype

```
bool base::MessagePumpFuchsia::WatchZxHandle(zx_handle_t handle,bool persistent,zx_signals_t signals,ZxHandleWatchController * controller,ZxHandleWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991769"></a>

## base::MessagePumpFuchsia::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 139 · prototype

```
bool base::MessagePumpFuchsia::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991770"></a>

## base::MessagePumpFuchsia::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 146 · prototype

```
void base::MessagePumpFuchsia::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump implementation:
```

<a id="sym-1991771"></a>

## base::MessagePumpFuchsia::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 147 · prototype

```
void base::MessagePumpFuchsia::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991772"></a>

## base::MessagePumpFuchsia::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 148 · prototype

```
void base::MessagePumpFuchsia::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991773"></a>

## base::MessagePumpFuchsia::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 149 · prototype

```
void base::MessagePumpFuchsia::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991774"></a>

## base::MessagePumpFuchsia::HandleIoEventsUntil

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_fuchsia.h, строка 155 · prototype

```
bool base::MessagePumpFuchsia::HandleIoEventsUntil(zx_time_t deadline)
```

Комментарий исходника

```
Handles IO events by running |async_dispatcher_| until |deadline|. Returns
true if any events were received or if ScheduleWork() was called.
```

<a id="sym-1991775"></a>

## base::MessagePumpGlib::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 27 · prototype

```
base::MessagePumpGlib::FdWatchController::FdWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991776"></a>

## base::MessagePumpGlib::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 29 · prototype

```
base::MessagePumpGlib::FdWatchController::FdWatchController(const FdWatchController &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991777"></a>

## base::MessagePumpGlib::FdWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 30 · prototype

```
FdWatchController & base::MessagePumpGlib::FdWatchController::operator =(const FdWatchController &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991778"></a>

## base::MessagePumpGlib::FdWatchController::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 35 · prototype

```
bool base::MessagePumpGlib::FdWatchController::StopWatchingFileDescriptor()
```

Комментарий исходника

```
FdWatchControllerInterface:
```

<a id="sym-1991779"></a>

## base::MessagePumpGlib::FdWatchController::InitOrUpdate

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 48 · prototype

```
bool base::MessagePumpGlib::FdWatchController::InitOrUpdate(int fd,int mode,FdWatcher * watcher)
```

Комментарий исходника

```
FdWatchController instances can be reused (unless fd changes), so we
need to keep track of initialization status and taking it into account
when setting up a fd watching. Please refer to
WatchableIOMessagePumpPosix docs for more details. This is called by
WatchFileDescriptor() and sets up a GSource for the input parameters.
The source is not attached here, so the events will not be fired until
Attach() is called.
```

<a id="sym-1991780"></a>

## base::MessagePumpGlib::FdWatchController::IsInitialized

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 50 · prototype

```
bool base::MessagePumpGlib::FdWatchController::IsInitialized() const
```

Комментарий исходника

```
Returns the current initialization status.
```

<a id="sym-1991781"></a>

## base::MessagePumpGlib::FdWatchController::Attach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 55 · prototype

```
bool base::MessagePumpGlib::FdWatchController::Attach(MessagePumpGlib * pump)
```

Комментарий исходника

```
Tries to attach the internal GSource instance to the |pump|'s
GMainContext, so IO events start to be dispatched. Returns false if
|this| is not correctly initialized, otherwise returns true.
```

<a id="sym-1991782"></a>

## base::MessagePumpGlib::FdWatchController::NotifyCanRead

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 60 · prototype

```
void base::MessagePumpGlib::FdWatchController::NotifyCanRead()
```

Комментарий исходника

```
Forward read and write events to |watcher_|. It is a no-op if watcher_
is null, which can happen when controller is suddenly stopped through
StopWatchingFileDescriptor().
```

<a id="sym-1991783"></a>

## base::MessagePumpGlib::FdWatchController::NotifyCanWrite

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 61 · prototype

```
void base::MessagePumpGlib::FdWatchController::NotifyCanWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991784"></a>

## base::MessagePumpGlib::MessagePumpGlib

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 71 · prototype

```
base::MessagePumpGlib::MessagePumpGlib()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991785"></a>

## base::MessagePumpGlib::MessagePumpGlib

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 73 · prototype

```
base::MessagePumpGlib::MessagePumpGlib(const MessagePumpGlib &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991786"></a>

## base::MessagePumpGlib::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 74 · prototype

```
MessagePumpGlib & base::MessagePumpGlib::operator =(const MessagePumpGlib &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991787"></a>

## base::MessagePumpGlib::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 80 · prototype

```
bool base::MessagePumpGlib::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * delegate)
```

Комментарий исходника

```
Part of WatchableIOMessagePumpPosix interface.
Please refer to WatchableIOMessagePumpPosix docs for more details.
```

<a id="sym-1991788"></a>

## base::MessagePumpGlib::HandlePrepare

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 92 · prototype

```
int base::MessagePumpGlib::HandlePrepare()
```

Комментарий исходника

```
Internal methods used for processing the pump callbacks. They are public
for simplicity but should not be used directly. HandlePrepare is called
during the prepare step of glib, and returns a timeout that will be passed
to the poll. HandleCheck is called after the poll has completed, and
returns whether or not HandleDispatch should be called. HandleDispatch is
called if HandleCheck returned true.
```

<a id="sym-1991789"></a>

## base::MessagePumpGlib::HandleCheck

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 93 · prototype

```
bool base::MessagePumpGlib::HandleCheck()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991790"></a>

## base::MessagePumpGlib::HandleDispatch

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 94 · prototype

```
void base::MessagePumpGlib::HandleDispatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991791"></a>

## base::MessagePumpGlib::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 97 · prototype

```
void base::MessagePumpGlib::Run(Delegate * delegate)
```

Комментарий исходника

```
Overridden from MessagePump:
```

<a id="sym-1991792"></a>

## base::MessagePumpGlib::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 98 · prototype

```
void base::MessagePumpGlib::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991793"></a>

## base::MessagePumpGlib::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 99 · prototype

```
void base::MessagePumpGlib::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991794"></a>

## base::MessagePumpGlib::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 100 · prototype

```
void base::MessagePumpGlib::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991795"></a>

## base::MessagePumpGlib::HandleFdWatchCheck

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 106 · prototype

```
bool base::MessagePumpGlib::HandleFdWatchCheck(FdWatchController * controller)
```

Комментарий исходника

```
Internal methods used for processing the FdWatchSource callbacks. As for
main pump callbacks, they are public for simplicity but should not be used
directly.
```

<a id="sym-1991796"></a>

## base::MessagePumpGlib::HandleFdWatchDispatch

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 107 · prototype

```
void base::MessagePumpGlib::HandleFdWatchDispatch(FdWatchController * controller)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991797"></a>

## base::MessagePumpGlib::GMainContextDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 111 · function

```
void base::MessagePumpGlib::GMainContextDeleter::operator ()(GMainContext * context) const
```

AST · строки 111–116

```
112 Если (context)
113   Вызывает g_main_context_pop_thread_default(context)
114   Вызывает g_main_context_unref(context)
```

<a id="sym-1991798"></a>

## base::MessagePumpGlib::GSourceDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 119 · function

```
void base::MessagePumpGlib::GSourceDeleter::operator ()(GSource * source) const
```

AST · строки 119–124

```
120 Если (source)
121   Вызывает g_source_destroy(source)
122   Вызывает g_source_unref(source)
```

<a id="sym-1991799"></a>

## base::MessagePumpGlib::ShouldQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 126 · prototype

```
bool base::MessagePumpGlib::ShouldQuit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1991800"></a>

## base::MessagePumpGlib::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_glib.h, строка 153 · prototype

```
base::MessagePumpGlib::THREAD_CHECKER(watch_fd_caller_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-1991801"></a>

## base::MessagePumpIOSForIO::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 26 · prototype

```
base::MessagePumpIOSForIO::FdWatchController::FdWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991802"></a>

## base::MessagePumpIOSForIO::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 28 · prototype

```
base::MessagePumpIOSForIO::FdWatchController::FdWatchController(const FdWatchController &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991803"></a>

## base::MessagePumpIOSForIO::FdWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 29 · prototype

```
FdWatchController & base::MessagePumpIOSForIO::FdWatchController::operator =(const FdWatchController &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991804"></a>

## base::MessagePumpIOSForIO::FdWatchController::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 35 · prototype

```
bool base::MessagePumpIOSForIO::FdWatchController::StopWatchingFileDescriptor()
```

Комментарий исходника

```
FdWatchControllerInterface:
```

<a id="sym-1991805"></a>

## base::MessagePumpIOSForIO::FdWatchController::Init

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 43 · prototype

```
void base::MessagePumpIOSForIO::FdWatchController::Init(CFFileDescriptorRef fdref,CFOptionFlags callback_types,CFRunLoopSourceRef fd_source,bool is_persistent)
```

Комментарий исходника

```
Called by MessagePumpIOSForIO, ownership of |fdref| and |fd_source|
is transferred to this object.
```

<a id="sym-1991806"></a>

## base::MessagePumpIOSForIO::FdWatchController::set_pump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 48 · function

```
void base::MessagePumpIOSForIO::FdWatchController::set_pump(base::WeakPtr<MessagePumpIOSForIO> pump)
```

Выполняет присваивание pump_ из pump. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в pump_ значение pump
```

<a id="sym-1991807"></a>

## base::MessagePumpIOSForIO::FdWatchController::pump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 49 · function

```
const base::WeakPtr<MessagePumpIOSForIO> & base::MessagePumpIOSForIO::FdWatchController::pump() const
```

Границы Ctags · строки 49–49

```
49 Возвращает pump_
```

<a id="sym-1991808"></a>

## base::MessagePumpIOSForIO::FdWatchController::set_watcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 51 · function

```
void base::MessagePumpIOSForIO::FdWatchController::set_watcher(FdWatcher * watcher)
```

Выполняет присваивание watcher_ из watcher. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в watcher_ значение watcher
```

<a id="sym-1991809"></a>

## base::MessagePumpIOSForIO::FdWatchController::OnFileCanReadWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 53 · prototype

```
void base::MessagePumpIOSForIO::FdWatchController::OnFileCanReadWithoutBlocking(int fd,MessagePumpIOSForIO * pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991810"></a>

## base::MessagePumpIOSForIO::FdWatchController::OnFileCanWriteWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 54 · prototype

```
void base::MessagePumpIOSForIO::FdWatchController::OnFileCanWriteWithoutBlocking(int fd,MessagePumpIOSForIO * pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991811"></a>

## base::MessagePumpIOSForIO::MessagePumpIOSForIO

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 64 · prototype

```
base::MessagePumpIOSForIO::MessagePumpIOSForIO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991812"></a>

## base::MessagePumpIOSForIO::MessagePumpIOSForIO

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 66 · prototype

```
base::MessagePumpIOSForIO::MessagePumpIOSForIO(const MessagePumpIOSForIO &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991813"></a>

## base::MessagePumpIOSForIO::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 67 · prototype

```
MessagePumpIOSForIO & base::MessagePumpIOSForIO::operator =(const MessagePumpIOSForIO &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991814"></a>

## base::MessagePumpIOSForIO::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 71 · prototype

```
bool base::MessagePumpIOSForIO::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991815"></a>

## base::MessagePumpIOSForIO::RemoveRunLoopSource

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 77 · prototype

```
void base::MessagePumpIOSForIO::RemoveRunLoopSource(CFRunLoopSourceRef source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991816"></a>

## base::MessagePumpIOSForIO::HandleFdIOEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_io_ios.h, строка 82 · prototype

```
void base::MessagePumpIOSForIO::HandleFdIOEvent(CFFileDescriptorRef fdref,CFOptionFlags callback_types,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991817"></a>

## base::MessagePumpKqueue::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 32 · prototype

```
base::MessagePumpKqueue::FdWatchController::FdWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991818"></a>

## base::MessagePumpKqueue::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 34 · prototype

```
base::MessagePumpKqueue::FdWatchController::FdWatchController(const FdWatchController &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991819"></a>

## base::MessagePumpKqueue::FdWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 35 · prototype

```
FdWatchController & base::MessagePumpKqueue::FdWatchController::operator =(const FdWatchController &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991820"></a>

## base::MessagePumpKqueue::FdWatchController::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 40 · prototype

```
bool base::MessagePumpKqueue::FdWatchController::StopWatchingFileDescriptor()
```

Комментарий исходника

```
FdWatchControllerInterface:
```

<a id="sym-1991821"></a>

## base::MessagePumpKqueue::FdWatchController::Init

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 45 · prototype

```
void base::MessagePumpKqueue::FdWatchController::Init(WeakPtr<MessagePumpKqueue> pump,int fd,int mode,FdWatcher * watcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991822"></a>

## base::MessagePumpKqueue::FdWatchController::Reset

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 49 · prototype

```
void base::MessagePumpKqueue::FdWatchController::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991823"></a>

## base::MessagePumpKqueue::FdWatchController::fd

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 51 · function

```
int base::MessagePumpKqueue::FdWatchController::fd()
```

AST · строки 51–51

```
51 Возвращает fd_
```

<a id="sym-1991824"></a>

## base::MessagePumpKqueue::FdWatchController::mode

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 52 · function

```
int base::MessagePumpKqueue::FdWatchController::mode()
```

AST · строки 52–52

```
52 Возвращает mode_
```

<a id="sym-1991825"></a>

## base::MessagePumpKqueue::FdWatchController::watcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 53 · function

```
FdWatcher * base::MessagePumpKqueue::FdWatchController::watcher()
```

AST · строки 53–53

```
53 Возвращает watcher_
```

<a id="sym-1991826"></a>

## base::MessagePumpKqueue::MachPortWatcher::~MachPortWatcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 66 · function

```
base::MessagePumpKqueue::MachPortWatcher::~MachPortWatcher()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1991827"></a>

## base::MessagePumpKqueue::MachPortWatcher::OnMachMessageReceived

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 67 · prototype

```
void base::MessagePumpKqueue::MachPortWatcher::OnMachMessageReceived(mach_port_t port)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991828"></a>

## base::MessagePumpKqueue::MachPortWatchController::MachPortWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 74 · prototype

```
base::MessagePumpKqueue::MachPortWatchController::MachPortWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991829"></a>

## base::MessagePumpKqueue::MachPortWatchController::MachPortWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 76 · prototype

```
base::MessagePumpKqueue::MachPortWatchController::MachPortWatchController(const MachPortWatchController &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991830"></a>

## base::MessagePumpKqueue::MachPortWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 77 · prototype

```
MachPortWatchController & base::MessagePumpKqueue::MachPortWatchController::operator =(const MachPortWatchController &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991831"></a>

## base::MessagePumpKqueue::MachPortWatchController::~MachPortWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 79 · prototype

```
base::MessagePumpKqueue::MachPortWatchController::~MachPortWatchController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991832"></a>

## base::MessagePumpKqueue::MachPortWatchController::StopWatchingMachPort

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 81 · prototype

```
bool base::MessagePumpKqueue::MachPortWatchController::StopWatchingMachPort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991833"></a>

## base::MessagePumpKqueue::MachPortWatchController::Init

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 86 · prototype

```
void base::MessagePumpKqueue::MachPortWatchController::Init(WeakPtr<MessagePumpKqueue> pump,mach_port_t port,MachPortWatcher * watcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991834"></a>

## base::MessagePumpKqueue::MachPortWatchController::Reset

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 89 · prototype

```
void base::MessagePumpKqueue::MachPortWatchController::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991835"></a>

## base::MessagePumpKqueue::MachPortWatchController::port

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 91 · function

```
mach_port_t base::MessagePumpKqueue::MachPortWatchController::port()
```

AST · строки 91–91

```
91 Возвращает port_
```

<a id="sym-1991836"></a>

## base::MessagePumpKqueue::MachPortWatchController::watcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 92 · function

```
MachPortWatcher * base::MessagePumpKqueue::MachPortWatchController::watcher()
```

AST · строки 92–92

```
92 Возвращает watcher_
```

<a id="sym-1991837"></a>

## base::MessagePumpKqueue::MessagePumpKqueue

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 101 · prototype

```
base::MessagePumpKqueue::MessagePumpKqueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991838"></a>

## base::MessagePumpKqueue::MessagePumpKqueue

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 103 · prototype

```
base::MessagePumpKqueue::MessagePumpKqueue(const MessagePumpKqueue &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991839"></a>

## base::MessagePumpKqueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 104 · prototype

```
MessagePumpKqueue & base::MessagePumpKqueue::operator =(const MessagePumpKqueue &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991840"></a>

## base::MessagePumpKqueue::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 109 · prototype

```
void base::MessagePumpKqueue::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump:
```

<a id="sym-1991841"></a>

## base::MessagePumpKqueue::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 110 · prototype

```
void base::MessagePumpKqueue::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991842"></a>

## base::MessagePumpKqueue::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 111 · prototype

```
void base::MessagePumpKqueue::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991843"></a>

## base::MessagePumpKqueue::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 112 · prototype

```
void base::MessagePumpKqueue::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991844"></a>

## base::MessagePumpKqueue::WatchMachReceivePort

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 119 · prototype

```
bool base::MessagePumpKqueue::WatchMachReceivePort(mach_port_t port,MachPortWatchController * controller,MachPortWatcher * delegate)
```

Комментарий исходника

```
Begins watching the Mach receive right named by |port|. The |controller|
can be used to stop watching for incoming messages, and new message
notifications are delivered to the |delegate|. Returns true if the watch
was successfully set-up and false on error.
```

<a id="sym-1991845"></a>

## base::MessagePumpKqueue::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 124 · prototype

```
bool base::MessagePumpKqueue::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * delegate)
```

Комментарий исходника

```
WatchableIOMessagePumpPosix:
```

<a id="sym-1991846"></a>

## base::MessagePumpKqueue::StopWatchingMachPort

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 133 · prototype

```
bool base::MessagePumpKqueue::StopWatchingMachPort(MachPortWatchController * controller)
```

Комментарий исходника

```
Called by the watch controller implementations to stop watching the
respective types of handles.
```

<a id="sym-1991847"></a>

## base::MessagePumpKqueue::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 134 · prototype

```
bool base::MessagePumpKqueue::StopWatchingFileDescriptor(FdWatchController * controller)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991848"></a>

## base::MessagePumpKqueue::DoInternalWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 141 · prototype

```
bool base::MessagePumpKqueue::DoInternalWork(Delegate * delegate,Delegate::NextWorkInfo * next_work_info)
```

Комментарий исходника

```
Checks the |kqueue_| for events. If |next_work_info| is null, then the
kqueue will be polled for events. If it is non-null, it will wait for the
amount of time specified by the NextWorkInfo or until an event is
triggered. Returns whether any events were dispatched, with the events
stored in |events_|.
```

<a id="sym-1991849"></a>

## base::MessagePumpKqueue::ProcessEvents

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 147 · prototype

```
bool base::MessagePumpKqueue::ProcessEvents(Delegate * delegate,size_t count)
```

Комментарий исходника

```
Called by DoInternalWork() to dispatch the user events stored in |events_|
that were triggered. |count| is the number of events to process. Returns
true if work was done, or false if no work was done.
```

<a id="sym-1991850"></a>

## base::MessagePumpKqueue::MaybeUpdateWakeupTimer

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 153 · prototype

```
void base::MessagePumpKqueue::MaybeUpdateWakeupTimer(const base::TimeTicks & wakeup_time)
```

Комментарий исходника

```
Updates the wakeup timer to |wakeup_time| if it differs from the currently
scheduled wakeup. Clears the wakeup timer if |wakeup_time| is
base::TimeTicks::Max().
Updates |scheduled_wakeup_time_| to follow.
```

<a id="sym-1991851"></a>

## base::MessagePumpKqueue::SetWakeupTimerEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_kqueue.h, строка 155 · prototype

```
void base::MessagePumpKqueue::SetWakeupTimerEvent(const base::TimeTicks & wakeup_time,kevent64_s * timer_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991852"></a>

## base::MessagePumpLibevent::EpollInterestParams::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 50 · function

```
bool base::MessagePumpLibevent::EpollInterestParams::IsEqual(const EpollInterestParams & rhs) const
```

AST · строки 50–53

```
51 Возвращает std::tie(fd, read, write, one_shot) == std::tie(rhs.fd, rhs.read, rhs.write, rhs.one_shot)
```

<a id="sym-1991853"></a>

## base::MessagePumpLibevent::EpollInterest::EpollInterest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 64 · prototype

```
base::MessagePumpLibevent::EpollInterest::EpollInterest(FdWatchController * controller,const EpollInterestParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991854"></a>

## base::MessagePumpLibevent::EpollInterest::EpollInterest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 66 · prototype

```
base::MessagePumpLibevent::EpollInterest::EpollInterest(const EpollInterest &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991855"></a>

## base::MessagePumpLibevent::EpollInterest::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 67 · prototype

```
EpollInterest & base::MessagePumpLibevent::EpollInterest::operator =(const EpollInterest &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991856"></a>

## base::MessagePumpLibevent::EpollInterest::controller

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 69 · function

```
FdWatchController * base::MessagePumpLibevent::EpollInterest::controller()
```

AST · строки 69–69

```
69 Возвращает controller_
```

<a id="sym-1991857"></a>

## base::MessagePumpLibevent::EpollInterest::params

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 70 · function

```
const EpollInterestParams & base::MessagePumpLibevent::EpollInterest::params() const
```

Границы Ctags · строки 70–70

```
70 Возвращает params_
```

<a id="sym-1991858"></a>

## base::MessagePumpLibevent::EpollInterest::active

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 72 · function

```
bool base::MessagePumpLibevent::EpollInterest::active() const
```

AST · строки 72–72

```
72 Возвращает active_
```

<a id="sym-1991859"></a>

## base::MessagePumpLibevent::EpollInterest::set_active

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 73 · function

```
void base::MessagePumpLibevent::EpollInterest::set_active(bool active)
```

Выполняет присваивание active_ из active. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в active_ значение active
```

<a id="sym-1991860"></a>

## base::MessagePumpLibevent::EpollInterest::was_controller_destroyed

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 77 · function

```
bool base::MessagePumpLibevent::EpollInterest::was_controller_destroyed() const
```

AST · строки 77–77

```
77 Возвращает was_controller_destroyed_
```

<a id="sym-1991861"></a>

## base::MessagePumpLibevent::EpollInterest::WatchForControllerDestruction

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 79 · function

```
void base::MessagePumpLibevent::EpollInterest::WatchForControllerDestruction()
```

AST · строки 79–82

```
80 Вызывает DCHECK(!controller_->was_destroyed_)
81 Записывает в controller_->was_destroyed_ значение &was_controller_destroyed_
```

<a id="sym-1991862"></a>

## base::MessagePumpLibevent::EpollInterest::StopWatchingForControllerDestruction

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 84 · function

```
void base::MessagePumpLibevent::EpollInterest::StopWatchingForControllerDestruction()
```

AST · строки 84–89

```
85 Если (!was_controller_destroyed_)
86   Вызывает DCHECK_EQ(controller_->was_destroyed_, &was_controller_destroyed_)
87   Записывает в controller_->was_destroyed_ значение nullptr
```

<a id="sym-1991863"></a>

## base::MessagePumpLibevent::EpollInterest::~EpollInterest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 93 · prototype

```
base::MessagePumpLibevent::EpollInterest::~EpollInterest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991864"></a>

## base::MessagePumpLibevent::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 109 · prototype

```
base::MessagePumpLibevent::FdWatchController::FdWatchController(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991865"></a>

## base::MessagePumpLibevent::FdWatchController::FdWatchController

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 111 · prototype

```
base::MessagePumpLibevent::FdWatchController::FdWatchController(const FdWatchController &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991866"></a>

## base::MessagePumpLibevent::FdWatchController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 112 · prototype

```
FdWatchController & base::MessagePumpLibevent::FdWatchController::operator =(const FdWatchController &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991867"></a>

## base::MessagePumpLibevent::FdWatchController::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 118 · prototype

```
bool base::MessagePumpLibevent::FdWatchController::StopWatchingFileDescriptor()
```

Комментарий исходника

```
FdWatchControllerInterface:
```

<a id="sym-1991868"></a>

## base::MessagePumpLibevent::FdWatchController::set_watcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 126 · function

```
void base::MessagePumpLibevent::FdWatchController::set_watcher(FdWatcher * watcher)
```

Выполняет присваивание watcher_ из watcher. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в watcher_ значение watcher
```

<a id="sym-1991869"></a>

## base::MessagePumpLibevent::FdWatchController::set_libevent_pump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 129 · function

```
void base::MessagePumpLibevent::FdWatchController::set_libevent_pump(MessagePumpLibevent * pump)
```

Выполняет присваивание libevent_pump_ из pump. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в libevent_pump_ значение pump
```

<a id="sym-1991870"></a>

## base::MessagePumpLibevent::FdWatchController::libevent_pump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 130 · function

```
MessagePumpLibevent * base::MessagePumpLibevent::FdWatchController::libevent_pump() const
```

AST · строки 130–130

```
130 Возвращает libevent_pump_
```

<a id="sym-1991871"></a>

## base::MessagePumpLibevent::FdWatchController::Init

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 132 · prototype

```
void base::MessagePumpLibevent::FdWatchController::Init(std::unique_ptr<event> e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991872"></a>

## base::MessagePumpLibevent::FdWatchController::ReleaseEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 133 · prototype

```
std::unique_ptr<event> base::MessagePumpLibevent::FdWatchController::ReleaseEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991873"></a>

## base::MessagePumpLibevent::FdWatchController::OnFileCanReadWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 135 · prototype

```
void base::MessagePumpLibevent::FdWatchController::OnFileCanReadWithoutBlocking(int fd,MessagePumpLibevent * pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991874"></a>

## base::MessagePumpLibevent::FdWatchController::OnFileCanWriteWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 136 · prototype

```
void base::MessagePumpLibevent::FdWatchController::OnFileCanWriteWithoutBlocking(int fd,MessagePumpLibevent * pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991875"></a>

## base::MessagePumpLibevent::FdWatchController::set_epoll_pump

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 139 · function

```
void base::MessagePumpLibevent::FdWatchController::set_epoll_pump(WeakPtr<MessagePumpEpoll> pump)
```

AST · строки 139–141

```
140 Записывает в epoll_pump_ значение std::move(pump)
```

<a id="sym-1991876"></a>

## base::MessagePumpLibevent::FdWatchController::epoll_interest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 142 · function

```
const scoped_refptr<EpollInterest> & base::MessagePumpLibevent::FdWatchController::epoll_interest() const
```

Границы Ctags · строки 142–144

```
143 Возвращает epoll_interest_
```

<a id="sym-1991877"></a>

## base::MessagePumpLibevent::FdWatchController::AssignEpollInterest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 149 · prototype

```
const scoped_refptr<EpollInterest> & base::MessagePumpLibevent::FdWatchController::AssignEpollInterest(const EpollInterestParams & params)
```

Комментарий исходника

```
Creates a new Interest described by `params` and adopts it as this
controller's exclusive interest. Any prior interest is dropped by the
controller and should be unregistered on the MessagePumpEpoll.
```

<a id="sym-1991878"></a>

## base::MessagePumpLibevent::FdWatchController::OnFdReadable

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 152 · prototype

```
void base::MessagePumpLibevent::FdWatchController::OnFdReadable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991879"></a>

## base::MessagePumpLibevent::FdWatchController::OnFdWritable

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 153 · prototype

```
void base::MessagePumpLibevent::FdWatchController::OnFdWritable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991880"></a>

## base::MessagePumpLibevent::MessagePumpLibevent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 171 · prototype

```
base::MessagePumpLibevent::MessagePumpLibevent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991881"></a>

## base::MessagePumpLibevent::MessagePumpLibevent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 177 · prototype

```
base::MessagePumpLibevent::MessagePumpLibevent(decltype(kUseEpoll) )
```

Реализация для этой записи пока не установлена.

<a id="sym-1991882"></a>

## base::MessagePumpLibevent::MessagePumpLibevent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 180 · prototype

```
base::MessagePumpLibevent::MessagePumpLibevent(const MessagePumpLibevent &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991883"></a>

## base::MessagePumpLibevent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 181 · prototype

```
MessagePumpLibevent & base::MessagePumpLibevent::operator =(const MessagePumpLibevent &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991884"></a>

## base::MessagePumpLibevent::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 188 · prototype

```
void base::MessagePumpLibevent::InitializeFeatures()
```

Комментарий исходника

```
Must be called early in process startup, but after FeatureList
initialization. This allows MessagePumpLibevent to query and cache the
enabled state of any relevant features.
```

<a id="sym-1991885"></a>

## base::MessagePumpLibevent::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 190 · prototype

```
bool base::MessagePumpLibevent::WatchFileDescriptor(int fd,bool persistent,int mode,FdWatchController * controller,FdWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991886"></a>

## base::MessagePumpLibevent::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 197 · prototype

```
void base::MessagePumpLibevent::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1991887"></a>

## base::MessagePumpLibevent::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 198 · prototype

```
void base::MessagePumpLibevent::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991888"></a>

## base::MessagePumpLibevent::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 199 · prototype

```
void base::MessagePumpLibevent::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991889"></a>

## base::MessagePumpLibevent::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 200 · prototype

```
void base::MessagePumpLibevent::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991890"></a>

## base::MessagePumpLibevent::Init

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 207 · prototype

```
bool base::MessagePumpLibevent::Init()
```

Комментарий исходника

```
Risky part of constructor.  Returns true on success.
```

<a id="sym-1991891"></a>

## base::MessagePumpLibevent::OnLibeventNotification

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 210 · prototype

```
void base::MessagePumpLibevent::OnLibeventNotification(int fd,short flags,void * context)
```

Комментарий исходника

```
Called by libevent to tell us a registered FD can be read/written to.
```

<a id="sym-1991892"></a>

## base::MessagePumpLibevent::OnWakeup

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 214 · prototype

```
void base::MessagePumpLibevent::OnWakeup(int socket,short flags,void * context)
```

Комментарий исходника

```
Unix pipe used to implement ScheduleWork()
... callback; called by libevent inside Run() when pipe is ready to read
```

<a id="sym-1991893"></a>

## base::MessagePumpLibevent::RunState::RunState

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 217 · function

```
base::MessagePumpLibevent::RunState::RunState(Delegate * delegate_in)
```

AST · строки 217–217

```
217 Инициализирует — : delegate(delegate_in)
217 Пустое тело функции.
```

<a id="sym-1991894"></a>

## base::MessagePumpLibevent::EventBaseFree::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_libevent.h, строка 241 · function

```
void base::MessagePumpLibevent::EventBaseFree::operator ()(event_base * e) const
```

AST · строки 241–244

```
242 Если (e)
243   Вызывает event_base_free(e)
```

<a id="sym-1991895"></a>

## base::MessagePumpCFRunLoopBase::MessagePumpCFRunLoopBase

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 84 · prototype

```
base::MessagePumpCFRunLoopBase::MessagePumpCFRunLoopBase(const MessagePumpCFRunLoopBase &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991896"></a>

## base::MessagePumpCFRunLoopBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 85 · prototype

```
MessagePumpCFRunLoopBase & base::MessagePumpCFRunLoopBase::operator =(const MessagePumpCFRunLoopBase &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991897"></a>

## base::MessagePumpCFRunLoopBase::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 87 · prototype

```
void base::MessagePumpCFRunLoopBase::InitializeFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991898"></a>

## base::MessagePumpCFRunLoopBase::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 90 · prototype

```
void base::MessagePumpCFRunLoopBase::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump:
```

<a id="sym-1991899"></a>

## base::MessagePumpCFRunLoopBase::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 91 · prototype

```
void base::MessagePumpCFRunLoopBase::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991900"></a>

## base::MessagePumpCFRunLoopBase::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 92 · prototype

```
void base::MessagePumpCFRunLoopBase::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991901"></a>

## base::MessagePumpCFRunLoopBase::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 93 · prototype

```
void base::MessagePumpCFRunLoopBase::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991902"></a>

## base::MessagePumpCFRunLoopBase::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 95 · prototype

```
void base::MessagePumpCFRunLoopBase::SetTimerSlack(TimerSlack timer_slack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991903"></a>

## base::MessagePumpCFRunLoopBase::Attach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 102 · prototype

```
void base::MessagePumpCFRunLoopBase::Attach(Delegate * delegate)
```

Комментарий исходника

```
Some iOS message pumps do not support calling |Run()| to spin the main
message loop directly.  Instead, call |Attach()| to set up a delegate, then
|Detach()| before destroying the message pump.  These methods do nothing if
the message pump supports calling |Run()| and |Quit()|.
```

<a id="sym-1991904"></a>

## base::MessagePumpCFRunLoopBase::Detach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 103 · prototype

```
void base::MessagePumpCFRunLoopBase::Detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991905"></a>

## base::MessagePumpCFRunLoopBase::MessagePumpCFRunLoopBase

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 114 · prototype

```
base::MessagePumpCFRunLoopBase::MessagePumpCFRunLoopBase(int initial_mode_mask)
```

Комментарий исходника

```
Tasks will be pumped in the run loop modes described by
|initial_mode_mask|, which maps bits to the index of an internal array of
run loop mode identifiers.
```

<a id="sym-1991906"></a>

## base::MessagePumpCFRunLoopBase::DoRun

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 121 · prototype

```
void base::MessagePumpCFRunLoopBase::DoRun(Delegate * delegate)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991907"></a>

## base::MessagePumpCFRunLoopBase::DoQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 127 · prototype

```
bool base::MessagePumpCFRunLoopBase::DoQuit()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991908"></a>

## base::MessagePumpCFRunLoopBase::OnDidQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 130 · prototype

```
void base::MessagePumpCFRunLoopBase::OnDidQuit()
```

Комментарий исходника

```
Should be called by subclasses to signal when a deferred quit takes place.
```

<a id="sym-1991909"></a>

## base::MessagePumpCFRunLoopBase::run_loop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 133 · function

```
CFRunLoopRef base::MessagePumpCFRunLoopBase::run_loop() const
```

AST · строки 133–133

```
133 Возвращает run_loop_
```

<a id="sym-1991910"></a>

## base::MessagePumpCFRunLoopBase::nesting_level

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 134 · function

```
int base::MessagePumpCFRunLoopBase::nesting_level() const
```

AST · строки 134–134

```
134 Возвращает nesting_level_
```

<a id="sym-1991911"></a>

## base::MessagePumpCFRunLoopBase::run_nesting_level

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 135 · function

```
int base::MessagePumpCFRunLoopBase::run_nesting_level() const
```

AST · строки 135–135

```
135 Возвращает run_nesting_level_
```

<a id="sym-1991912"></a>

## base::MessagePumpCFRunLoopBase::keep_running

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 136 · function

```
bool base::MessagePumpCFRunLoopBase::keep_running() const
```

AST · строки 136–136

```
136 Возвращает keep_running_
```

<a id="sym-1991913"></a>

## base::MessagePumpCFRunLoopBase::OnAttach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 139 · prototype

```
void base::MessagePumpCFRunLoopBase::OnAttach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991914"></a>

## base::MessagePumpCFRunLoopBase::OnDetach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 140 · prototype

```
void base::MessagePumpCFRunLoopBase::OnDetach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991915"></a>

## base::MessagePumpCFRunLoopBase::SetDelegate

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 145 · prototype

```
void base::MessagePumpCFRunLoopBase::SetDelegate(Delegate * delegate)
```

Комментарий исходника

```
Sets this pump's delegate.  Signals the appropriate sources if
|delegateless_work_| is true.  |delegate| can be NULL.
```

<a id="sym-1991916"></a>

## base::MessagePumpCFRunLoopBase::CreateAutoreleasePool

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 151 · prototype

```
AutoreleasePoolType * base::MessagePumpCFRunLoopBase::CreateAutoreleasePool()
```

Комментарий исходника

```
Return an autorelease pool to wrap around any work being performed.
In some cases, CreateAutoreleasePool may return nil intentionally to
preventing an autorelease pool from being created, allowing any
objects autoreleased by work to fall into the current autorelease pool.
```

<a id="sym-1991917"></a>

## base::MessagePumpCFRunLoopBase::SetModeMask

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 154 · prototype

```
void base::MessagePumpCFRunLoopBase::SetModeMask(int mode_mask)
```

Комментарий исходника

```
Enable and disable entries in |enabled_modes_| to match |mode_mask|.
```

<a id="sym-1991918"></a>

## base::MessagePumpCFRunLoopBase::GetModeMask

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 157 · prototype

```
int base::MessagePumpCFRunLoopBase::GetModeMask() const
```

Комментарий исходника

```
Get the current mode mask from |enabled_modes_|.
```

<a id="sym-1991919"></a>

## base::MessagePumpCFRunLoopBase::RunDelayedWorkTimer

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 168 · prototype

```
void base::MessagePumpCFRunLoopBase::RunDelayedWorkTimer(CFRunLoopTimerRef timer,void * info)
```

Комментарий исходника

```
Timer callback scheduled by ScheduleDelayedWork.  This does not do any
work, but it signals |work_source_| so that delayed work can be performed
within the appropriate priority constraints.
```

<a id="sym-1991920"></a>

## base::MessagePumpCFRunLoopBase::RunWorkSource

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 174 · prototype

```
void base::MessagePumpCFRunLoopBase::RunWorkSource(void * info)
```

Комментарий исходника

```
Perform highest-priority work.  This is associated with |work_source_|
signalled by ScheduleWork or RunDelayedWorkTimer.  The static method calls
the instance method; the instance method returns true if it resignalled
|work_source_| to be called again from the loop.
```

<a id="sym-1991921"></a>

## base::MessagePumpCFRunLoopBase::RunWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 175 · prototype

```
bool base::MessagePumpCFRunLoopBase::RunWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991922"></a>

## base::MessagePumpCFRunLoopBase::RunIdleWorkSource

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 181 · prototype

```
void base::MessagePumpCFRunLoopBase::RunIdleWorkSource(void * info)
```

Комментарий исходника

```
Perform idle-priority work.  This is normally called by PreWaitObserver,
but is also associated with |idle_work_source_|.  When this function
actually does perform idle work, it will resignal that source.  The
static method calls the instance method.
```

<a id="sym-1991923"></a>

## base::MessagePumpCFRunLoopBase::RunIdleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 182 · prototype

```
void base::MessagePumpCFRunLoopBase::RunIdleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991924"></a>

## base::MessagePumpCFRunLoopBase::RunNestingDeferredWorkSource

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 190 · prototype

```
void base::MessagePumpCFRunLoopBase::RunNestingDeferredWorkSource(void * info)
```

Комментарий исходника

```
Perform work that may have been deferred because it was not runnable
within a nested run loop.  This is associated with
|nesting_deferred_work_source_| and is signalled by
MaybeScheduleNestingDeferredWork when returning from a nested loop,
so that an outer loop will be able to perform the necessary tasks if it
permits nestable tasks.
```

<a id="sym-1991925"></a>

## base::MessagePumpCFRunLoopBase::RunNestingDeferredWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 191 · prototype

```
void base::MessagePumpCFRunLoopBase::RunNestingDeferredWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991926"></a>

## base::MessagePumpCFRunLoopBase::BeforeWait

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 194 · prototype

```
void base::MessagePumpCFRunLoopBase::BeforeWait()
```

Комментарий исходника

```
Called before the run loop goes to sleep to notify delegate.
```

<a id="sym-1991927"></a>

## base::MessagePumpCFRunLoopBase::MaybeScheduleNestingDeferredWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 201 · prototype

```
void base::MessagePumpCFRunLoopBase::MaybeScheduleNestingDeferredWork()
```

Комментарий исходника

```
Schedules possible nesting-deferred work to be processed before the run
loop goes to sleep, exits, or begins processing sources at the top of its
loop.  If this function detects that a nested loop had run since the
previous attempt to schedule nesting-deferred work, it will schedule a
call to RunNestingDeferredWorkSource.
```

<a id="sym-1991928"></a>

## base::MessagePumpCFRunLoopBase::PreWaitObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 205 · prototype

```
void base::MessagePumpCFRunLoopBase::PreWaitObserver(CFRunLoopObserverRef observer,CFRunLoopActivity activity,void * info)
```

Комментарий исходника

```
Observer callback responsible for performing idle-priority work, before
the run loop goes to sleep.  Associated with |pre_wait_observer_|.
```

<a id="sym-1991929"></a>

## base::MessagePumpCFRunLoopBase::AfterWaitObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 208 · prototype

```
void base::MessagePumpCFRunLoopBase::AfterWaitObserver(CFRunLoopObserverRef observer,CFRunLoopActivity activity,void * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991930"></a>

## base::MessagePumpCFRunLoopBase::PreSourceObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 214 · prototype

```
void base::MessagePumpCFRunLoopBase::PreSourceObserver(CFRunLoopObserverRef observer,CFRunLoopActivity activity,void * info)
```

Комментарий исходника

```
Observer callback called before the run loop processes any sources.
Associated with |pre_source_observer_|.
```

<a id="sym-1991931"></a>

## base::MessagePumpCFRunLoopBase::EnterExitObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 220 · prototype

```
void base::MessagePumpCFRunLoopBase::EnterExitObserver(CFRunLoopObserverRef observer,CFRunLoopActivity activity,void * info)
```

Комментарий исходника

```
Observer callback called when the run loop starts and stops, at the
beginning and end of calls to CFRunLoopRun.  This is used to maintain
|nesting_level_|.  Associated with |enter_exit_observer_|.
```

<a id="sym-1991932"></a>

## base::MessagePumpCFRunLoopBase::EnterExitRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 226 · prototype

```
void base::MessagePumpCFRunLoopBase::EnterExitRunLoop(CFRunLoopActivity activity)
```

Комментарий исходника

```
Called by EnterExitObserver after performing maintenance on
|nesting_level_|. This allows subclasses an opportunity to perform
additional processing on the basis of run loops starting and stopping.
```

<a id="sym-1991933"></a>

## base::MessagePumpCFRunLoopBase::PopWorkItemScope

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 229 · prototype

```
void base::MessagePumpCFRunLoopBase::PopWorkItemScope()
```

Комментарий исходника

```
Gets rid of the top work item scope.
```

<a id="sym-1991934"></a>

## base::MessagePumpCFRunLoopBase::PushWorkItemScope

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 232 · prototype

```
void base::MessagePumpCFRunLoopBase::PushWorkItemScope()
```

Комментарий исходника

```
Starts tracking a new work item.
```

<a id="sym-1991935"></a>

## base::MessagePumpCFRunLoop::MessagePumpCFRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 295 · prototype

```
base::MessagePumpCFRunLoop::MessagePumpCFRunLoop()
```

Вхождение вызова · строки 295–295

```
295 В теле другой функции вызывается MessagePumpCFRunLoop(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991936"></a>

## base::MessagePumpCFRunLoop::MessagePumpCFRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 297 · prototype

```
base::MessagePumpCFRunLoop::MessagePumpCFRunLoop(const MessagePumpCFRunLoop &)
```

Явное объявление · строки 297–297

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991937"></a>

## base::MessagePumpCFRunLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 298 · prototype

```
MessagePumpCFRunLoop & base::MessagePumpCFRunLoop::operator =(const MessagePumpCFRunLoop &)
```

Явное объявление · строки 298–298

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991938"></a>

## base::MessagePumpCFRunLoop::DoRun

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 302 · prototype

```
void base::MessagePumpCFRunLoop::DoRun(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991939"></a>

## base::MessagePumpCFRunLoop::DoQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 303 · prototype

```
bool base::MessagePumpCFRunLoop::DoQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991940"></a>

## base::MessagePumpCFRunLoop::EnterExitRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 306 · prototype

```
void base::MessagePumpCFRunLoop::EnterExitRunLoop(CFRunLoopActivity activity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991941"></a>

## base::MessagePumpNSRunLoop::MessagePumpNSRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 316 · prototype

```
base::MessagePumpNSRunLoop::MessagePumpNSRunLoop()
```

Вхождение вызова · строки 316–316

```
316 В теле другой функции вызывается MessagePumpNSRunLoop(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991942"></a>

## base::MessagePumpNSRunLoop::MessagePumpNSRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 318 · prototype

```
base::MessagePumpNSRunLoop::MessagePumpNSRunLoop(const MessagePumpNSRunLoop &)
```

Явное объявление · строки 318–318

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991943"></a>

## base::MessagePumpNSRunLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 319 · prototype

```
MessagePumpNSRunLoop & base::MessagePumpNSRunLoop::operator =(const MessagePumpNSRunLoop &)
```

Явное объявление · строки 319–319

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991944"></a>

## base::MessagePumpNSRunLoop::DoRun

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 323 · prototype

```
void base::MessagePumpNSRunLoop::DoRun(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991945"></a>

## base::MessagePumpNSRunLoop::DoQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 324 · prototype

```
bool base::MessagePumpNSRunLoop::DoQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991946"></a>

## base::MessagePumpUIApplication::MessagePumpUIApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 339 · prototype

```
base::MessagePumpUIApplication::MessagePumpUIApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991947"></a>

## base::MessagePumpUIApplication::MessagePumpUIApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 341 · prototype

```
base::MessagePumpUIApplication::MessagePumpUIApplication(const MessagePumpUIApplication &)
```

Явное объявление · строки 341–341

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991948"></a>

## base::MessagePumpUIApplication::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 342 · prototype

```
MessagePumpUIApplication & base::MessagePumpUIApplication::operator =(const MessagePumpUIApplication &)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991949"></a>

## base::MessagePumpUIApplication::DoRun

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 345 · prototype

```
void base::MessagePumpUIApplication::DoRun(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991950"></a>

## base::MessagePumpUIApplication::DoQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 346 · prototype

```
bool base::MessagePumpUIApplication::DoQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991951"></a>

## base::MessagePumpUIApplication::Attach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 352 · prototype

```
void base::MessagePumpUIApplication::Attach(Delegate * delegate)
```

Комментарий исходника

```
MessagePumpCFRunLoopBase.
MessagePumpUIApplication can not spin the main message loop directly.
Instead, call |Attach()| to set up a delegate.  It is an error to call
|Run()|.
```

<a id="sym-1991952"></a>

## base::MessagePumpUIApplication::Detach

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 353 · prototype

```
void base::MessagePumpUIApplication::Detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991953"></a>

## base::ScopedPumpMessagesInPrivateModes::ScopedPumpMessagesInPrivateModes

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 365 · prototype

```
base::ScopedPumpMessagesInPrivateModes::ScopedPumpMessagesInPrivateModes()
```

Вхождение вызова · строки 365–365

```
365 В теле другой функции вызывается ScopedPumpMessagesInPrivateModes(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991954"></a>

## base::ScopedPumpMessagesInPrivateModes::ScopedPumpMessagesInPrivateModes

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 367 · prototype

```
base::ScopedPumpMessagesInPrivateModes::ScopedPumpMessagesInPrivateModes(const ScopedPumpMessagesInPrivateModes &)
```

Явное объявление · строки 367–367

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991955"></a>

## base::ScopedPumpMessagesInPrivateModes::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 369 · prototype

```
ScopedPumpMessagesInPrivateModes & base::ScopedPumpMessagesInPrivateModes::operator =(const ScopedPumpMessagesInPrivateModes &)
```

Явное объявление · строки 369–369

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991956"></a>

## base::ScopedPumpMessagesInPrivateModes::~ScopedPumpMessagesInPrivateModes

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 372 · prototype

```
base::ScopedPumpMessagesInPrivateModes::~ScopedPumpMessagesInPrivateModes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991957"></a>

## base::ScopedPumpMessagesInPrivateModes::GetModeMaskForTest

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 374 · prototype

```
int base::ScopedPumpMessagesInPrivateModes::GetModeMaskForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991958"></a>

## base::MessagePumpNSApplication::MessagePumpNSApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 379 · prototype

```
base::MessagePumpNSApplication::MessagePumpNSApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991959"></a>

## base::MessagePumpNSApplication::MessagePumpNSApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 381 · prototype

```
base::MessagePumpNSApplication::MessagePumpNSApplication(const MessagePumpNSApplication &)
```

Явное объявление · строки 381–381

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991960"></a>

## base::MessagePumpNSApplication::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 382 · prototype

```
MessagePumpNSApplication & base::MessagePumpNSApplication::operator =(const MessagePumpNSApplication &)
```

Явное объявление · строки 382–382

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991961"></a>

## base::MessagePumpNSApplication::DoRun

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 386 · prototype

```
void base::MessagePumpNSApplication::DoRun(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991962"></a>

## base::MessagePumpNSApplication::DoQuit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 387 · prototype

```
bool base::MessagePumpNSApplication::DoQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991963"></a>

## base::MessagePumpNSApplication::EnterExitRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 392 · prototype

```
void base::MessagePumpNSApplication::EnterExitRunLoop(CFRunLoopActivity activity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991964"></a>

## base::MessagePumpCrApplication::MessagePumpCrApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 407 · prototype

```
base::MessagePumpCrApplication::MessagePumpCrApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991965"></a>

## base::MessagePumpCrApplication::MessagePumpCrApplication

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 409 · prototype

```
base::MessagePumpCrApplication::MessagePumpCrApplication(const MessagePumpCrApplication &)
```

Явное объявление · строки 409–409

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991966"></a>

## base::MessagePumpCrApplication::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 410 · prototype

```
MessagePumpCrApplication & base::MessagePumpCrApplication::operator =(const MessagePumpCrApplication &)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991967"></a>

## base::MessagePumpCrApplication::CreateAutoreleasePool

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 417 · prototype

```
AutoreleasePoolType * base::MessagePumpCrApplication::CreateAutoreleasePool()
```

Комментарий исходника

```
Returns nil if NSApp is currently in the middle of calling
-sendEvent.  Requires NSApp implementing CrAppProtocol.
```

<a id="sym-1991968"></a>

## base::MessagePumpMac::MessagePumpMac

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 423 · prototype

```
base::MessagePumpMac::MessagePumpMac()
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991969"></a>

## base::MessagePumpMac::MessagePumpMac

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 424 · prototype

```
base::MessagePumpMac::MessagePumpMac(const MessagePumpMac &)
```

Явное объявление · строки 424–424

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1991970"></a>

## base::MessagePumpMac::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 425 · prototype

```
MessagePumpMac & base::MessagePumpMac::operator =(const MessagePumpMac &)
```

Явное объявление · строки 425–425

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991971"></a>

## base::MessagePumpMac::Create

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 435 · prototype

```
std::unique_ptr<MessagePump> base::MessagePumpMac::Create()
```

Комментарий исходника

```
If not on the main thread, returns a new instance of
MessagePumpNSRunLoop.

On the main thread, if NSApp exists and conforms to
CrAppProtocol, creates an instances of MessagePumpCrApplication.

Otherwise creates an instance of MessagePumpNSApplication using a
default NSApplication.
```

<a id="sym-1991972"></a>

## base::MessagePumpMac::UsingCrApp

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 443 · prototype

```
bool base::MessagePumpMac::UsingCrApp()
```

Комментарий исходника

```
If a pump is created before the required CrAppProtocol is
created, the wrong MessagePump subclass could be used.
UsingCrApp() returns false if the message pump was created before
NSApp was initialized, or if NSApp does not implement
CrAppProtocol.  NSApp must be initialized before calling.
```

<a id="sym-1991973"></a>

## base::MessagePumpMac::IsHandlingSendEvent

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_mac.h, строка 447 · prototype

```
bool base::MessagePumpMac::IsHandlingSendEvent()
```

Комментарий исходника

```
Wrapper to query -[NSApp isHandlingSendEvent] from C++ code.
Requires NSApp to implement CrAppProtocol.
```

<a id="sym-1991974"></a>

## base::MessagePumpWin::MessagePumpWin

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 32 · prototype

```
base::MessagePumpWin::MessagePumpWin()
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается MessagePumpWin(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991975"></a>

## base::MessagePumpWin::Run

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 36 · prototype

```
void base::MessagePumpWin::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1991976"></a>

## base::MessagePumpWin::Quit

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 37 · prototype

```
void base::MessagePumpWin::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991977"></a>

## base::MessagePumpWin::RunState::RunState

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 41 · function

```
base::MessagePumpWin::RunState::RunState(Delegate * delegate_in)
```

AST · строки 41–41

```
41 Инициализирует — : delegate(delegate_in)
41 Пустое тело функции.
```

<a id="sym-1991978"></a>

## base::MessagePumpWin::DoRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 52 · prototype

```
void base::MessagePumpWin::DoRunLoop()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991979"></a>

## base::MessagePumpWin::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 80 · prototype

```
base::MessagePumpWin::THREAD_CHECKER(bound_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-1991980"></a>

## base::MessagePumpForUI::MessagePumpForUI

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 131 · prototype

```
base::MessagePumpForUI::MessagePumpForUI()
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается MessagePumpForUI(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991981"></a>

## base::MessagePumpForUI::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 135 · prototype

```
void base::MessagePumpForUI::ScheduleWork()
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1991982"></a>

## base::MessagePumpForUI::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 136 · prototype

```
void base::MessagePumpForUI::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991983"></a>

## base::MessagePumpForUI::Observer::WillDispatchMSG

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 143 · prototype

```
void base::MessagePumpForUI::Observer::WillDispatchMSG(const MSG & msg)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991984"></a>

## base::MessagePumpForUI::Observer::DidDispatchMSG

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 144 · prototype

```
void base::MessagePumpForUI::Observer::DidDispatchMSG(const MSG & msg)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1991985"></a>

## base::MessagePumpForUI::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 147 · prototype

```
void base::MessagePumpForUI::AddObserver(Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991986"></a>

## base::MessagePumpForUI::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 148 · prototype

```
void base::MessagePumpForUI::RemoveObserver(Observer * obseerver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991987"></a>

## base::MessagePumpForUI::MessageCallback

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 151 · prototype

```
bool base::MessagePumpForUI::MessageCallback(UINT message,WPARAM wparam,LPARAM lparam,LRESULT * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991988"></a>

## base::MessagePumpForUI::DoRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 155 · prototype

```
void base::MessagePumpForUI::DoRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991989"></a>

## base::MessagePumpForUI::WaitForWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 157 · prototype

```
NOINLINE void NOT_TAIL_CALLED base::MessagePumpForUI::WaitForWork(Delegate::NextWorkInfo next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991990"></a>

## base::MessagePumpForUI::HandleWorkMessage

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 158 · prototype

```
void base::MessagePumpForUI::HandleWorkMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991991"></a>

## base::MessagePumpForUI::HandleTimerMessage

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 159 · prototype

```
void base::MessagePumpForUI::HandleTimerMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991992"></a>

## base::MessagePumpForUI::ScheduleNativeTimer

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 160 · prototype

```
void base::MessagePumpForUI::ScheduleNativeTimer(Delegate::NextWorkInfo next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991993"></a>

## base::MessagePumpForUI::KillNativeTimer

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 161 · prototype

```
void base::MessagePumpForUI::KillNativeTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991994"></a>

## base::MessagePumpForUI::ProcessNextWindowsMessage

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 162 · prototype

```
bool base::MessagePumpForUI::ProcessNextWindowsMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991995"></a>

## base::MessagePumpForUI::ProcessMessageHelper

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 163 · prototype

```
bool base::MessagePumpForUI::ProcessMessageHelper(const MSG & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991996"></a>

## base::MessagePumpForUI::ProcessPumpReplacementMessage

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 164 · prototype

```
bool base::MessagePumpForUI::ProcessPumpReplacementMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1991997"></a>

## base::MessagePumpForIO::IOContext::IOContext

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 190 · prototype

```
base::MessagePumpForIO::IOContext::IOContext()
```

Вхождение вызова · строки 190–190

```
190 В теле другой функции вызывается IOContext(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1991998"></a>

## base::MessagePumpForIO::IOHandler::IOHandler

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 232 · prototype

```
base::MessagePumpForIO::IOHandler::IOHandler(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1991999"></a>

## base::MessagePumpForIO::IOHandler::~IOHandler

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 233 · prototype

```
base::MessagePumpForIO::IOHandler::~IOHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992000"></a>

## base::MessagePumpForIO::IOHandler::IOHandler

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 235 · prototype

```
base::MessagePumpForIO::IOHandler::IOHandler(const IOHandler &)
```

Явное объявление · строки 235–235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

