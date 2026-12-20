# Записи 2002001–2003000

[По модулям](README.md) · [Предыдущий том](symbols-2002.md) · [Следующий том](symbols-2004.md)

<a id="sym-2002001"></a>

## base::win::RegistryValueIterator::~RegistryValueIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 177 · prototype

```
base::win::RegistryValueIterator::~RegistryValueIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002002"></a>

## base::win::RegistryValueIterator::ValueCount

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 179 · prototype

```
DWORD base::win::RegistryValueIterator::ValueCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002003"></a>

## base::win::RegistryValueIterator::Valid

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 182 · prototype

```
bool base::win::RegistryValueIterator::Valid() const
```

Комментарий исходника

```
True while the iterator is valid.
```

<a id="sym-2002004"></a>

## base::win::RegistryValueIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 185 · prototype

```
void base::win::RegistryValueIterator::operator ++()
```

Комментарий исходника

```
Advances to the next registry entry.
```

<a id="sym-2002005"></a>

## base::win::RegistryValueIterator::Name

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 187 · function

```
const wchar_t * base::win::RegistryValueIterator::Name() const
```

Возвращает результат name_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает name_.c_str()
```

<a id="sym-2002006"></a>

## base::win::RegistryValueIterator::Value

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 188 · function

```
const wchar_t * base::win::RegistryValueIterator::Value() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает value_.data()
```

<a id="sym-2002007"></a>

## base::win::RegistryValueIterator::ValueSize

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 190 · function

```
DWORD base::win::RegistryValueIterator::ValueSize() const
```

AST · строки 190–190

```
190 Возвращает value_size_
```

<a id="sym-2002008"></a>

## base::win::RegistryValueIterator::Type

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 191 · function

```
DWORD base::win::RegistryValueIterator::Type() const
```

AST · строки 191–191

```
191 Возвращает type_
```

<a id="sym-2002009"></a>

## base::win::RegistryValueIterator::Index

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 193 · function

```
DWORD base::win::RegistryValueIterator::Index() const
```

AST · строки 193–193

```
193 Возвращает index_
```

<a id="sym-2002010"></a>

## base::win::RegistryValueIterator::Read

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 197 · prototype

```
bool base::win::RegistryValueIterator::Read()
```

Комментарий исходника

```
Reads in the current values.
```

<a id="sym-2002011"></a>

## base::win::RegistryValueIterator::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 199 · prototype

```
void base::win::RegistryValueIterator::Initialize(HKEY root_key,const wchar_t * folder_key,REGSAM wow64access)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002012"></a>

## base::win::RegistryKeyIterator::RegistryKeyIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 217 · prototype

```
base::win::RegistryKeyIterator::RegistryKeyIterator(HKEY root_key,const wchar_t * folder_key)
```

Комментарий исходника

```
Constructs a Registry Key Iterator with default WOW64 access.
```

<a id="sym-2002013"></a>

## base::win::RegistryKeyIterator::RegistryKeyIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 224 · prototype

```
base::win::RegistryKeyIterator::RegistryKeyIterator(HKEY root_key,const wchar_t * folder_key,REGSAM wow64access)
```

Комментарий исходника

```
Constructs a Registry Value Iterator with specific WOW64 access, one of
KEY_WOW64_32KEY or KEY_WOW64_64KEY, or 0.
Note: |wow64access| should be the same access used to open |root_key|
previously, or a predefined key (e.g. HKEY_LOCAL_MACHINE).
See http://msdn.microsoft.com/en-us/library/windows/desktop/aa384129.aspx.
```

<a id="sym-2002014"></a>

## base::win::RegistryKeyIterator::RegistryKeyIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 228 · prototype

```
base::win::RegistryKeyIterator::RegistryKeyIterator(const RegistryKeyIterator &)
```

Явное объявление · строки 228–228

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002015"></a>

## base::win::RegistryKeyIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 229 · prototype

```
RegistryKeyIterator & base::win::RegistryKeyIterator::operator =(const RegistryKeyIterator &)
```

Явное объявление · строки 229–229

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002016"></a>

## base::win::RegistryKeyIterator::~RegistryKeyIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 231 · prototype

```
base::win::RegistryKeyIterator::~RegistryKeyIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002017"></a>

## base::win::RegistryKeyIterator::SubkeyCount

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 233 · prototype

```
DWORD base::win::RegistryKeyIterator::SubkeyCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002018"></a>

## base::win::RegistryKeyIterator::Valid

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 236 · prototype

```
bool base::win::RegistryKeyIterator::Valid() const
```

Комментарий исходника

```
True while the iterator is valid.
```

<a id="sym-2002019"></a>

## base::win::RegistryKeyIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 239 · prototype

```
void base::win::RegistryKeyIterator::operator ++()
```

Комментарий исходника

```
Advances to the next entry in the folder.
```

<a id="sym-2002020"></a>

## base::win::RegistryKeyIterator::Name

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 241 · function

```
const wchar_t * base::win::RegistryKeyIterator::Name() const
```

AST · строки 241–241

```
241 Возвращает name_
```

<a id="sym-2002021"></a>

## base::win::RegistryKeyIterator::Index

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 243 · function

```
DWORD base::win::RegistryKeyIterator::Index() const
```

AST · строки 243–243

```
243 Возвращает index_
```

<a id="sym-2002022"></a>

## base::win::RegistryKeyIterator::Read

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 247 · prototype

```
bool base::win::RegistryKeyIterator::Read()
```

Комментарий исходника

```
Reads in the current values.
```

<a id="sym-2002023"></a>

## base::win::RegistryKeyIterator::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 249 · prototype

```
void base::win::RegistryKeyIterator::Initialize(HKEY root_key,const wchar_t * folder_key,REGSAM wow64access)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002024"></a>

## base::win::GetResourceFromModule

Source/ThirdParty/WebRTC/5414/Include/base/win/resource_util.h, строка 23 · prototype

```
bool BASE_EXPORT base::win::GetResourceFromModule(HMODULE module,int resource_id,LPCTSTR resource_type,void ** data,size_t * length)
```

Комментарий исходника

```
Function for getting a data resource of the specified |resource_type| from
a dll.  Some resources are optional, especially in unit tests, so this
returns false but doesn't raise an error if the resource can't be loaded.
```

<a id="sym-2002025"></a>

## base::win::GetDataResourceFromModule

Source/ThirdParty/WebRTC/5414/Include/base/win/resource_util.h, строка 32 · prototype

```
bool BASE_EXPORT base::win::GetDataResourceFromModule(HMODULE module,int resource_id,void ** data,size_t * length)
```

Комментарий исходника

```
Function for getting a data resource (BINDATA) from a dll.  Some
resources are optional, especially in unit tests, so this returns false
but doesn't raise an error if the resource can't be loaded.
```

<a id="sym-2002026"></a>

## base::win::ScopedBstr::ScopedBstr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 24 · prototype

```
base::win::ScopedBstr::ScopedBstr()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002027"></a>

## base::win::ScopedBstr::ScopedBstr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 30 · prototype

```
base::win::ScopedBstr::ScopedBstr(WStringPiece non_bstr)
```

Комментарий исходника

```
Constructor to create a new BSTR.

NOTE: Do not pass a BSTR to this constructor expecting ownership to
be transferred - even though it compiles! ;-)
```

<a id="sym-2002028"></a>

## base::win::ScopedBstr::ScopedBstr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 32 · prototype

```
base::win::ScopedBstr::ScopedBstr(const ScopedBstr &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002029"></a>

## base::win::ScopedBstr::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 33 · prototype

```
ScopedBstr & base::win::ScopedBstr::operator =(const ScopedBstr &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002030"></a>

## base::win::ScopedBstr::~ScopedBstr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 35 · prototype

```
base::win::ScopedBstr::~ScopedBstr()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002031"></a>

## base::win::ScopedBstr::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 37 · function

```
BSTR base::win::ScopedBstr::Get() const
```

AST · строки 37–37

```
37 Возвращает bstr_
```

<a id="sym-2002032"></a>

## base::win::ScopedBstr::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 41 · prototype

```
void base::win::ScopedBstr::Reset(BSTR bstr=nullptr)
```

Комментарий исходника

```
Give ScopedBstr ownership over an already allocated BSTR or null.
If you need to allocate a new BSTR instance, use |allocate| instead.
```

<a id="sym-2002033"></a>

## base::win::ScopedBstr::Release

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 44 · prototype

```
BSTR base::win::ScopedBstr::Release()
```

Комментарий исходника

```
Releases ownership of the BSTR to the caller.
```

<a id="sym-2002034"></a>

## base::win::ScopedBstr::Allocate

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 52 · prototype

```
BSTR base::win::ScopedBstr::Allocate(WStringPiece str)
```

Комментарий исходника

```
Creates a new BSTR from a 16-bit C-style string.

If you already have a BSTR and want to transfer ownership to the
ScopedBstr instance, call |reset| instead.

Returns a pointer to the new BSTR.
```

<a id="sym-2002035"></a>

## base::win::ScopedBstr::AllocateBytes

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 56 · prototype

```
BSTR base::win::ScopedBstr::AllocateBytes(size_t bytes)
```

Комментарий исходника

```
Allocates a new BSTR with the specified number of bytes.
Returns a pointer to the new BSTR.
```

<a id="sym-2002036"></a>

## base::win::ScopedBstr::SetByteLen

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 69 · prototype

```
void base::win::ScopedBstr::SetByteLen(size_t bytes)
```

Комментарий исходника

```
Sets the allocated length field of the already-allocated BSTR to be
|bytes|.  This is useful when the BSTR was preallocated with e.g.
SysAllocStringLen or SysAllocStringByteLen (call |AllocateBytes|) and then
not all the bytes are being used.

Note that if you want to set the length to a specific number of
characters, you need to multiply by sizeof(wchar_t).  Oddly, there's no
public API to set the length, so we do this ourselves by hand.

NOTE: The actual allocated size of the BSTR MUST be >= bytes.  That
responsibility is with the caller.
```

<a id="sym-2002037"></a>

## base::win::ScopedBstr::Swap

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 72 · prototype

```
void base::win::ScopedBstr::Swap(ScopedBstr & bstr2)
```

Комментарий исходника

```
Swap values of two ScopedBstr's.
```

<a id="sym-2002038"></a>

## base::win::ScopedBstr::Receive

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 78 · prototype

```
BSTR * base::win::ScopedBstr::Receive()
```

Комментарий исходника

```
Retrieves the pointer address.
Used to receive BSTRs as out arguments (and take ownership).
The function DCHECKs on the current value being null.
Usage: GetBstr(bstr.Receive());
```

<a id="sym-2002039"></a>

## base::win::ScopedBstr::Length

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 81 · prototype

```
size_t base::win::ScopedBstr::Length() const
```

Комментарий исходника

```
Returns number of chars in the BSTR.
```

<a id="sym-2002040"></a>

## base::win::ScopedBstr::ByteLength

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 84 · prototype

```
size_t base::win::ScopedBstr::ByteLength() const
```

Комментарий исходника

```
Returns the number of bytes allocated for the BSTR.
```

<a id="sym-2002041"></a>

## base::win::ScopedBstr::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 88 · prototype

```
bool base::win::ScopedBstr::operator ==(const ScopedBstr & bstr2) const
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002042"></a>

## base::win::ScopedBstr::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_bstr.h, строка 89 · prototype

```
bool base::win::ScopedBstr::operator !=(const ScopedBstr & bstr2) const
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002043"></a>

## base::win::ScopedCoMem::ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 24 · function

```
base::win::ScopedCoMem::ScopedCoMem()
```

AST · строки 24–24

```
24 Инициализирует — : mem_ptr_(nullptr)
24 Пустое тело функции.
```

<a id="sym-2002044"></a>

## base::win::ScopedCoMem::ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 26 · prototype

```
base::win::ScopedCoMem::ScopedCoMem(const ScopedCoMem &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002045"></a>

## base::win::ScopedCoMem::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 27 · prototype

```
ScopedCoMem & base::win::ScopedCoMem::operator =(const ScopedCoMem &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002046"></a>

## base::win::ScopedCoMem::~ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 29 · function

```
base::win::ScopedCoMem::~ScopedCoMem()
```

Передаёт управление Reset с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Reset(nullptr)
```

<a id="sym-2002047"></a>

## base::win::ScopedCoMem::operator &

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 31 · function

```
T ** base::win::ScopedCoMem::operator &()
```

AST · строки 31–34

```
32 Вызывает DCHECK(mem_ptr_ == nullptr)
33 Возвращает &mem_ptr_
```

<a id="sym-2002048"></a>

## base::win::ScopedCoMem::operator T*

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 36 · function

```
base::win::ScopedCoMem::operator T*()
```

Границы Ctags · строки 36–36

```
36 Возвращает mem_ptr_
```

<a id="sym-2002049"></a>

## base::win::ScopedCoMem::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 38 · function

```
T * base::win::ScopedCoMem::operator ->()
```

AST · строки 38–41

```
39 Вызывает DCHECK(mem_ptr_ != NULL)
40 Возвращает mem_ptr_
```

<a id="sym-2002050"></a>

## base::win::ScopedCoMem::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 43 · function

```
const T * base::win::ScopedCoMem::operator ->() const
```

AST · строки 43–46

```
44 Вызывает DCHECK(mem_ptr_ != NULL)
45 Возвращает mem_ptr_
```

<a id="sym-2002051"></a>

## base::win::ScopedCoMem::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 48 · function

```
void base::win::ScopedCoMem::Reset(T * ptr)
```

AST · строки 48–52

```
49 Если (mem_ptr_)
50   Вызывает CoTaskMemFree(mem_ptr_)
51 Записывает в mem_ptr_ значение ptr
```

<a id="sym-2002052"></a>

## base::win::ScopedCoMem::get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_co_mem.h, строка 54 · function

```
T * base::win::ScopedCoMem::get() const
```

AST · строки 54–54

```
54 Возвращает mem_ptr_
```

<a id="sym-2002053"></a>

## base::win::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 46 · prototype

```
base::win::ScopedCOMInitializer::ScopedCOMInitializer(Uninitialization uninitialization=Uninitialization::kAllow)
```

Комментарий исходника

```
Constructors for STA initialization.
```

<a id="sym-2002054"></a>

## base::win::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 50 · prototype

```
base::win::ScopedCOMInitializer::ScopedCOMInitializer(SelectMTA mta,Uninitialization uninitialization=Uninitialization::kAllow)
```

Комментарий исходника

```
Constructors for MTA initialization.
```

<a id="sym-2002055"></a>

## base::win::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 54 · prototype

```
base::win::ScopedCOMInitializer::ScopedCOMInitializer(const ScopedCOMInitializer &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002056"></a>

## base::win::ScopedCOMInitializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 55 · prototype

```
ScopedCOMInitializer & base::win::ScopedCOMInitializer::operator =(const ScopedCOMInitializer &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002057"></a>

## base::win::ScopedCOMInitializer::Succeeded

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 60 · prototype

```
bool base::win::ScopedCOMInitializer::Succeeded() const
```

Комментарий исходника

```
ScopedWindowsThreadEnvironment:
```

<a id="sym-2002058"></a>

## base::win::ScopedCOMInitializer::GetCOMBalancerReferenceCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 63 · prototype

```
DWORD base::win::ScopedCOMInitializer::GetCOMBalancerReferenceCountForTesting() const
```

Комментарий исходника

```
Used for testing. Returns the COM balancer's apartment thread ref count.
```

<a id="sym-2002059"></a>

## base::win::ScopedCOMInitializer::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 66 · prototype

```
void base::win::ScopedCOMInitializer::Initialize(COINIT init,Uninitialization uninitialization)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002060"></a>

## base::win::ScopedCOMInitializer::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_com_initializer.h, строка 70 · prototype

```
base::win::ScopedCOMInitializer::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-2002061"></a>

## base::win::DevInfoScopedTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_devinfo.h, строка 16 · function

```
HDEVINFO base::win::DevInfoScopedTraits::InvalidValue()
```

AST · строки 16–16

```
16 Возвращает INVALID_HANDLE_VALUE
```

<a id="sym-2002062"></a>

## base::win::DevInfoScopedTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_devinfo.h, строка 17 · function

```
void base::win::DevInfoScopedTraits::Free(HDEVINFO h)
```

Передаёт управление SetupDiDestroyDeviceInfoList с аргументами h. Сам вызов записан как отдельная инструкция.

AST · строки 17–17

```
17 Вызывает SetupDiDestroyDeviceInfoList(h)
```

<a id="sym-2002063"></a>

## base::win::internal::ScopedGDIObjectTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_gdi_object.h, строка 19 · function

```
T base::win::internal::ScopedGDIObjectTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-2002064"></a>

## base::win::internal::ScopedGDIObjectTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_gdi_object.h, строка 20 · function

```
void base::win::internal::ScopedGDIObjectTraits::Free(T object)
```

Передаёт управление DeleteObject с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 20–20

```
20 Вызывает DeleteObject(object)
```

<a id="sym-2002065"></a>

## base::win::internal::ScopedGDIObjectTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_gdi_object.h, строка 26 · function

```
void base::win::internal::ScopedGDIObjectTraits::Free(HICON icon)
```

Передаёт управление DestroyIcon с аргументами icon. Сам вызов записан как отдельная инструкция.

AST · строки 26–28

```
27 Вызывает DestroyIcon(icon)
```

<a id="sym-2002066"></a>

## base::win::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 38 · prototype

```
std::ostream & base::win::operator <<(std::ostream & os,HandleOperation operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002067"></a>

## base::win::GenericScopedHandle::GenericScopedHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 54 · function

```
base::win::GenericScopedHandle::GenericScopedHandle()
```

AST · строки 54–54

```
54 Инициализирует — : handle_(Traits::NullHandle())
54 Пустое тело функции.
```

<a id="sym-2002068"></a>

## base::win::GenericScopedHandle::GenericScopedHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 56 · function

```
base::win::GenericScopedHandle::GenericScopedHandle(Handle handle)
```

AST · строки 56–58

```
56 Инициализирует — : handle_(Traits::NullHandle())
57 Вызывает Set(handle)
```

<a id="sym-2002069"></a>

## base::win::GenericScopedHandle::GenericScopedHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 60 · function

```
base::win::GenericScopedHandle::GenericScopedHandle(GenericScopedHandle && other)
```

AST · строки 60–63

```
61 Инициализирует — : handle_(Traits::NullHandle())
62 Вызывает Set(other.Take())
```

<a id="sym-2002070"></a>

## base::win::GenericScopedHandle::GenericScopedHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 65 · prototype

```
base::win::GenericScopedHandle::GenericScopedHandle(const GenericScopedHandle &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002071"></a>

## base::win::GenericScopedHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 66 · prototype

```
GenericScopedHandle & base::win::GenericScopedHandle::operator =(const GenericScopedHandle &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002072"></a>

## base::win::GenericScopedHandle::~GenericScopedHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 68 · function

```
base::win::GenericScopedHandle::~GenericScopedHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает Close()
```

<a id="sym-2002073"></a>

## base::win::GenericScopedHandle::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 70 · function

```
bool base::win::GenericScopedHandle::is_valid() const
```

Возвращает результат Traits::IsHandleValid с аргументами handle_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Traits::IsHandleValid(handle_)
```

<a id="sym-2002074"></a>

## base::win::GenericScopedHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 73 · function

```
bool base::win::GenericScopedHandle::IsValid() const
```

Возвращает результат is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает is_valid()
```

<a id="sym-2002075"></a>

## base::win::GenericScopedHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 75 · function

```
GenericScopedHandle & base::win::GenericScopedHandle::operator =(GenericScopedHandle && other)
```

Границы Ctags · строки 75–79

```
76 Вызывает DCHECK_NE(this, &other)
77 Вызывает Set(other.Take())
78 Возвращает *this
```

<a id="sym-2002076"></a>

## base::win::GenericScopedHandle::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 81 · function

```
void base::win::GenericScopedHandle::Set(Handle handle)
```

AST · строки 81–94

```
82 Если (handle_ != handle)
84   Объявляет — auto last_error = ::GetLastError();
85   Вызывает Close()
87   Если (Traits::IsHandleValid(handle))
88     Записывает в handle_ значение handle
89     Вызывает Verifier::StartTracking(handle, this, BASE_WIN_GET_CALLER, GetProgramCounter())
92   Вызывает ::SetLastError(last_error)
```

<a id="sym-2002077"></a>

## base::win::GenericScopedHandle::get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 96 · function

```
Handle base::win::GenericScopedHandle::get() const
```

AST · строки 96–96

```
96 Возвращает handle_
```

<a id="sym-2002078"></a>

## base::win::GenericScopedHandle::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 99 · function

```
Handle base::win::GenericScopedHandle::Get() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает get()
```

<a id="sym-2002079"></a>

## base::win::GenericScopedHandle::release

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 102 · function

```
Handle base::win::GenericScopedHandle::release()
```

AST · строки 102–110

```
103 Объявляет — Handle temp = handle_;
104 Записывает в handle_ значение Traits::NullHandle()
105 Если (Traits::IsHandleValid(temp))
106   Вызывает Verifier::StopTracking(temp, this, BASE_WIN_GET_CALLER, GetProgramCounter())
109 Возвращает temp
```

<a id="sym-2002080"></a>

## base::win::GenericScopedHandle::Take

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 113 · function

```
Handle base::win::GenericScopedHandle::Take()
```

Возвращает результат release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает release()
```

<a id="sym-2002081"></a>

## base::win::GenericScopedHandle::Close

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 116 · function

```
void base::win::GenericScopedHandle::Close()
```

AST · строки 116–124

```
117 Если (Traits::IsHandleValid(handle_))
118   Вызывает Verifier::StopTracking(handle_, this, BASE_WIN_GET_CALLER, GetProgramCounter())
121   Вызывает Traits::CloseHandle(handle_)
122   Записывает в handle_ значение Traits::NullHandle()
```

<a id="sym-2002082"></a>

## base::win::GenericScopedHandle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 127 · prototype

```
base::win::GenericScopedHandle::FRIEND_TEST_ALL_PREFIXES(ScopedHandleDeathTest,HandleVerifierWrongOwner)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2002083"></a>

## base::win::GenericScopedHandle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 128 · prototype

```
base::win::GenericScopedHandle::FRIEND_TEST_ALL_PREFIXES(ScopedHandleDeathTest,HandleVerifierUntrackedHandle)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2002084"></a>

## base::win::HandleTraits::HandleTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 140 · prototype

```
base::win::HandleTraits::HandleTraits()
```

Явное объявление · строки 140–140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002085"></a>

## base::win::HandleTraits::HandleTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 141 · prototype

```
base::win::HandleTraits::HandleTraits(const HandleTraits &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002086"></a>

## base::win::HandleTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 142 · prototype

```
HandleTraits & base::win::HandleTraits::operator =(const HandleTraits &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002087"></a>

## base::win::HandleTraits::CloseHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 145 · prototype

```
bool BASE_EXPORT base::win::HandleTraits::CloseHandle(HANDLE handle)
```

Комментарий исходника

```
Closes the handle.
```

<a id="sym-2002088"></a>

## base::win::HandleTraits::IsHandleValid

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 148 · function

```
bool base::win::HandleTraits::IsHandleValid(HANDLE handle)
```

AST · строки 148–150

```
149 Возвращает handle != nullptr && handle != INVALID_HANDLE_VALUE
```

<a id="sym-2002089"></a>

## base::win::HandleTraits::NullHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 153 · function

```
HANDLE base::win::HandleTraits::NullHandle()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 153–153

```
153 Возвращает nullptr
```

<a id="sym-2002090"></a>

## base::win::DummyVerifierTraits::DummyVerifierTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 161 · prototype

```
base::win::DummyVerifierTraits::DummyVerifierTraits()
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002091"></a>

## base::win::DummyVerifierTraits::DummyVerifierTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 162 · prototype

```
base::win::DummyVerifierTraits::DummyVerifierTraits(const DummyVerifierTraits &)
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002092"></a>

## base::win::DummyVerifierTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 163 · prototype

```
DummyVerifierTraits & base::win::DummyVerifierTraits::operator =(const DummyVerifierTraits &)
```

Явное объявление · строки 163–163

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002093"></a>

## base::win::DummyVerifierTraits::StartTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 165 · function

```
void base::win::DummyVerifierTraits::StartTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

AST · строки 165–168

```
168 Пустое тело функции.
```

<a id="sym-2002094"></a>

## base::win::DummyVerifierTraits::StopTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 169 · function

```
void base::win::DummyVerifierTraits::StopTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

AST · строки 169–172

```
172 Пустое тело функции.
```

<a id="sym-2002095"></a>

## base::win::VerifierTraits::VerifierTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 180 · prototype

```
base::win::VerifierTraits::VerifierTraits()
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002096"></a>

## base::win::VerifierTraits::VerifierTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 181 · prototype

```
base::win::VerifierTraits::VerifierTraits(const VerifierTraits &)
```

Явное объявление · строки 181–181

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002097"></a>

## base::win::VerifierTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 182 · prototype

```
VerifierTraits & base::win::VerifierTraits::operator =(const VerifierTraits &)
```

Явное объявление · строки 182–182

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002098"></a>

## base::win::VerifierTraits::StartTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 184 · prototype

```
void base::win::VerifierTraits::StartTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002099"></a>

## base::win::VerifierTraits::StopTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 188 · prototype

```
void base::win::VerifierTraits::StopTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002100"></a>

## base::win::DisableHandleVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 207 · prototype

```
BASE_EXPORT void base::win::DisableHandleVerifier()
```

Комментарий исходника

```
This function may be called by the embedder to disable the use of
VerifierTraits at runtime. It has no effect if DummyVerifierTraits is used
for ScopedHandle.
```

<a id="sym-2002101"></a>

## base::win::OnHandleBeingClosed

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle.h, строка 213 · prototype

```
BASE_EXPORT void base::win::OnHandleBeingClosed(HANDLE handle,HandleOperation operation)
```

Комментарий исходника

```
This should be called whenever the OS is closing a handle, if extended
verification of improper handle closing is desired. If |handle| is being
tracked by the handle verifier and ScopedHandle is not the one closing it,
a CHECK is generated.
```

<a id="sym-2002102"></a>

## base::win::internal::HandleHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 25 · function

```
size_t base::win::internal::HandleHash::operator ()(const HANDLE & handle) const
```

AST · строки 25–27

```
26 Возвращает base::FastHash(as_bytes(make_span(&handle, 1)))
```

<a id="sym-2002103"></a>

## base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 31 · prototype

```
base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo(const void * owner,const void * pc1,const void * pc2,std::unique_ptr<debug::StackTrace> stack,DWORD thread_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002104"></a>

## base::win::internal::ScopedHandleVerifierInfo::~ScopedHandleVerifierInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 36 · prototype

```
base::win::internal::ScopedHandleVerifierInfo::~ScopedHandleVerifierInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002105"></a>

## base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 38 · prototype

```
base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo(const ScopedHandleVerifierInfo &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002106"></a>

## base::win::internal::ScopedHandleVerifierInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 39 · prototype

```
ScopedHandleVerifierInfo & base::win::internal::ScopedHandleVerifierInfo::operator =(const ScopedHandleVerifierInfo &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002107"></a>

## base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 40 · prototype

```
base::win::internal::ScopedHandleVerifierInfo::ScopedHandleVerifierInfo(ScopedHandleVerifierInfo &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002108"></a>

## base::win::internal::ScopedHandleVerifierInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 41 · prototype

```
ScopedHandleVerifierInfo & base::win::internal::ScopedHandleVerifierInfo::operator =(ScopedHandleVerifierInfo &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002109"></a>

## base::win::internal::ScopedHandleVerifier::ScopedHandleVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 63 · prototype

```
base::win::internal::ScopedHandleVerifier::ScopedHandleVerifier(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002110"></a>

## base::win::internal::ScopedHandleVerifier::ScopedHandleVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 65 · prototype

```
base::win::internal::ScopedHandleVerifier::ScopedHandleVerifier(const ScopedHandleVerifier &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002111"></a>

## base::win::internal::ScopedHandleVerifier::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 66 · prototype

```
ScopedHandleVerifier & base::win::internal::ScopedHandleVerifier::operator =(const ScopedHandleVerifier &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002112"></a>

## base::win::internal::ScopedHandleVerifier::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 69 · prototype

```
ScopedHandleVerifier * base::win::internal::ScopedHandleVerifier::Get()
```

Комментарий исходника

```
Retrieves the current verifier.
```

<a id="sym-2002113"></a>

## base::win::internal::ScopedHandleVerifier::CloseHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 74 · prototype

```
bool base::win::internal::ScopedHandleVerifier::CloseHandle(HANDLE handle)
```

Комментарий исходника

```
The methods required by HandleTraits. They are virtual because we need to
forward the call execution to another module, instead of letting the
compiler call the version that is linked in the current module.
```

<a id="sym-2002114"></a>

## base::win::internal::ScopedHandleVerifier::StartTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 75 · prototype

```
void base::win::internal::ScopedHandleVerifier::StartTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002115"></a>

## base::win::internal::ScopedHandleVerifier::StopTracking

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 77 · prototype

```
void base::win::internal::ScopedHandleVerifier::StopTracking(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002116"></a>

## base::win::internal::ScopedHandleVerifier::Disable

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 79 · prototype

```
void base::win::internal::ScopedHandleVerifier::Disable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002117"></a>

## base::win::internal::ScopedHandleVerifier::OnHandleBeingClosed

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 80 · prototype

```
void base::win::internal::ScopedHandleVerifier::OnHandleBeingClosed(HANDLE handle,HandleOperation operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002118"></a>

## base::win::internal::ScopedHandleVerifier::GetModule

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 81 · prototype

```
HMODULE base::win::internal::ScopedHandleVerifier::GetModule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002119"></a>

## base::win::internal::ScopedHandleVerifier::~ScopedHandleVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 84 · prototype

```
base::win::internal::ScopedHandleVerifier::~ScopedHandleVerifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002120"></a>

## base::win::internal::ScopedHandleVerifier::StartTrackingImpl

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 86 · prototype

```
void base::win::internal::ScopedHandleVerifier::StartTrackingImpl(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002121"></a>

## base::win::internal::ScopedHandleVerifier::StopTrackingImpl

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 88 · prototype

```
void base::win::internal::ScopedHandleVerifier::StopTrackingImpl(HANDLE handle,const void * owner,const void * pc1,const void * pc2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002122"></a>

## base::win::internal::ScopedHandleVerifier::OnHandleBeingClosedImpl

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 90 · prototype

```
void base::win::internal::ScopedHandleVerifier::OnHandleBeingClosedImpl(HANDLE handle,HandleOperation operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002123"></a>

## base::win::internal::ScopedHandleVerifier::GetLock

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 92 · prototype

```
base::internal::LockImpl * base::win::internal::ScopedHandleVerifier::GetLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002124"></a>

## base::win::internal::ScopedHandleVerifier::InstallVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 93 · prototype

```
void base::win::internal::ScopedHandleVerifier::InstallVerifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002125"></a>

## base::win::internal::ScopedHandleVerifier::ThreadSafeAssignOrCreateScopedHandleVerifier

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 94 · prototype

```
void base::win::internal::ScopedHandleVerifier::ThreadSafeAssignOrCreateScopedHandleVerifier(ScopedHandleVerifier * existing_verifier,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002126"></a>

## base::win::internal::GetHandleVerifierModuleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_handle_verifier.h, строка 106 · prototype

```
BASE_EXPORT HMODULE base::win::internal::GetHandleVerifierModuleForTesting()
```

Комментарий исходника

```
This testing function returns the module that the HandleVerifier concrete
implementation was instantiated in.
```

<a id="sym-2002127"></a>

## base::win::ScopedGetDC::ScopedGetDC

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 21 · function

```
base::win::ScopedGetDC::ScopedGetDC(HWND hwnd)
```

AST · строки 21–32

```
21 Инициализирует — : hwnd_(hwnd), hdc_(GetDC(hwnd))
22 Если (hwnd_)
23   Вызывает DCHECK(IsWindow(hwnd_))
24   Вызывает DCHECK(hdc_)
25 Иначе
29   Если (!hdc_)
30     Вызывает base::debug::CollectGDIUsageAndDie()
```

<a id="sym-2002128"></a>

## base::win::ScopedGetDC::ScopedGetDC

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 34 · prototype

```
base::win::ScopedGetDC::ScopedGetDC(const ScopedGetDC &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002129"></a>

## base::win::ScopedGetDC::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 35 · prototype

```
ScopedGetDC & base::win::ScopedGetDC::operator =(const ScopedGetDC &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002130"></a>

## base::win::ScopedGetDC::~ScopedGetDC

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 37 · function

```
base::win::ScopedGetDC::~ScopedGetDC()
```

AST · строки 37–40

```
38 Если (hdc_)
39   Вызывает ReleaseDC(hwnd_, hdc_)
```

<a id="sym-2002131"></a>

## base::win::ScopedGetDC::operator HDC

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 42 · function

```
base::win::ScopedGetDC::operator HDC()
```

Границы Ctags · строки 42–42

```
42 Возвращает hdc_
```

<a id="sym-2002132"></a>

## base::win::CreateDCTraits::CreateDCTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 55 · prototype

```
base::win::CreateDCTraits::CreateDCTraits()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002133"></a>

## base::win::CreateDCTraits::CreateDCTraits

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 56 · prototype

```
base::win::CreateDCTraits::CreateDCTraits(const CreateDCTraits &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002134"></a>

## base::win::CreateDCTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 57 · prototype

```
CreateDCTraits & base::win::CreateDCTraits::operator =(const CreateDCTraits &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002135"></a>

## base::win::CreateDCTraits::CloseHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 59 · function

```
bool base::win::CreateDCTraits::CloseHandle(HDC handle)
```

AST · строки 59–59

```
59 Возвращает ::DeleteDC(handle) != FALSE
```

<a id="sym-2002136"></a>

## base::win::CreateDCTraits::IsHandleValid

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 61 · function

```
bool base::win::CreateDCTraits::IsHandleValid(HDC handle)
```

Результат определяет оператор != для левого операнда handle и правого операнда NULL.

AST · строки 61–61

```
61 Возвращает handle != NULL
```

<a id="sym-2002137"></a>

## base::win::CreateDCTraits::NullHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hdc.h, строка 63 · function

```
HDC base::win::CreateDCTraits::NullHandle()
```

AST · строки 63–63

```
63 Возвращает NULL
```

<a id="sym-2002138"></a>

## base::win::ScopedHGlobal::ScopedHGlobal

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 19 · function

```
base::win::ScopedHGlobal::ScopedHGlobal(HGLOBAL glob)
```

AST · строки 19–21

```
19 Инициализирует — : glob_(glob)
20 Записывает в data_ значение static_cast<T>(GlobalLock(glob_))
```

<a id="sym-2002139"></a>

## base::win::ScopedHGlobal::ScopedHGlobal

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 23 · prototype

```
base::win::ScopedHGlobal::ScopedHGlobal(const ScopedHGlobal &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002140"></a>

## base::win::ScopedHGlobal::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 24 · prototype

```
ScopedHGlobal & base::win::ScopedHGlobal::operator =(const ScopedHGlobal &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002141"></a>

## base::win::ScopedHGlobal::~ScopedHGlobal

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 26 · function

```
base::win::ScopedHGlobal::~ScopedHGlobal()
```

Передаёт управление GlobalUnlock с аргументами glob_. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает GlobalUnlock(glob_)
```

<a id="sym-2002142"></a>

## base::win::ScopedHGlobal::get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 28 · function

```
T base::win::ScopedHGlobal::get()
```

AST · строки 28–28

```
28 Возвращает data_
```

<a id="sym-2002143"></a>

## base::win::ScopedHGlobal::Size

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 30 · function

```
size_t base::win::ScopedHGlobal::Size() const
```

Возвращает результат GlobalSize с аргументами glob_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GlobalSize(glob_)
```

<a id="sym-2002144"></a>

## base::win::ScopedHGlobal::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 32 · function

```
T base::win::ScopedHGlobal::operator ->() const
```

AST · строки 32–35

```
33 Вызывает assert(data_ != 0)
34 Возвращает data_
```

<a id="sym-2002145"></a>

## base::win::ScopedHGlobal::release

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hglobal.h, строка 37 · function

```
T base::win::ScopedHGlobal::release()
```

AST · строки 37–41

```
38 Объявляет — T data = data_;
39 Записывает в data_ значение NULL
40 Возвращает data
```

<a id="sym-2002146"></a>

## base::internal::ScopedHStringTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 22 · function

```
HSTRING base::internal::ScopedHStringTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-2002147"></a>

## base::internal::ScopedHStringTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 23 · prototype

```
void base::internal::ScopedHStringTraits::Free(HSTRING hstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002148"></a>

## base::win::ScopedHString::ScopedHString

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 60 · prototype

```
base::win::ScopedHString::ScopedHString(HSTRING hstr)
```

Комментарий исходника

```
Constructs a ScopedHString from an HSTRING, and takes ownership of |hstr|.
```

<a id="sym-2002149"></a>

## base::win::ScopedHString::Create

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 62 · prototype

```
ScopedHString base::win::ScopedHString::Create(WStringPiece str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002150"></a>

## base::win::ScopedHString::Create

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 63 · prototype

```
ScopedHString base::win::ScopedHString::Create(StringPiece str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002151"></a>

## base::win::ScopedHString::ResolveCoreWinRTStringDelayload

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 66 · prototype

```
bool base::win::ScopedHString::ResolveCoreWinRTStringDelayload()
```

Комментарий исходника

```
Loads all required HSTRING functions, available from Win8 and onwards.
```

<a id="sym-2002152"></a>

## base::win::ScopedHString::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 71 · prototype

```
WStringPiece base::win::ScopedHString::Get() const
```

Комментарий исходника

```
Returns a view into the memory buffer managed by the instance. The returned
StringPiece is only valid during the lifetime of this ScopedHString
instance.
```

<a id="sym-2002153"></a>

## base::win::ScopedHString::GetAsUTF8

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_hstring.h, строка 74 · prototype

```
std::string base::win::ScopedHString::GetAsUTF8() const
```

Комментарий исходника

```
Returns a copy of the instance as a UTF-8 string.
```

<a id="sym-2002154"></a>

## base::win::LocalAllocDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_localalloc.h, строка 18 · function

```
void base::win::LocalAllocDeleter::operator ()(void * ptr) const
```

AST · строки 18–18

```
18 Вызывает ::LocalFree(ptr)
```

<a id="sym-2002155"></a>

## base::win::TakeLocalAlloc

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_localalloc.h, строка 28 · function

```
ScopedLocalAllocTyped<T> base::win::TakeLocalAlloc(T * & ptr)
```

AST · строки 28–30

```
29 Возвращает ScopedLocalAllocTyped<T>(std::exchange(ptr, nullptr))
```

<a id="sym-2002156"></a>

## base::win::ScopedProcessInformation::ScopedProcessInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 20 · prototype

```
base::win::ScopedProcessInformation::ScopedProcessInformation()
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается ScopedProcessInformation(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002157"></a>

## base::win::ScopedProcessInformation::ScopedProcessInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 21 · prototype

```
base::win::ScopedProcessInformation::ScopedProcessInformation(const PROCESS_INFORMATION & process_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002158"></a>

## base::win::ScopedProcessInformation::ScopedProcessInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 23 · prototype

```
base::win::ScopedProcessInformation::ScopedProcessInformation(const ScopedProcessInformation &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002159"></a>

## base::win::ScopedProcessInformation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 24 · prototype

```
ScopedProcessInformation & base::win::ScopedProcessInformation::operator =(const ScopedProcessInformation &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002160"></a>

## base::win::ScopedProcessInformation::~ScopedProcessInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 26 · prototype

```
base::win::ScopedProcessInformation::~ScopedProcessInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002161"></a>

## base::win::ScopedProcessInformation::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 29 · prototype

```
bool base::win::ScopedProcessInformation::IsValid() const
```

Комментарий исходника

```
Returns true iff this instance is holding a thread and/or process handle.
```

<a id="sym-2002162"></a>

## base::win::ScopedProcessInformation::Close

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 32 · prototype

```
void base::win::ScopedProcessInformation::Close()
```

Комментарий исходника

```
Closes the held thread and process handles, if any.
```

<a id="sym-2002163"></a>

## base::win::ScopedProcessInformation::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 35 · prototype

```
void base::win::ScopedProcessInformation::Set(const PROCESS_INFORMATION & process_info)
```

Комментарий исходника

```
Populates this instance with the provided |process_info|.
```

<a id="sym-2002164"></a>

## base::win::ScopedProcessInformation::DuplicateFrom

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 40 · prototype

```
bool base::win::ScopedProcessInformation::DuplicateFrom(const ScopedProcessInformation & other)
```

Комментарий исходника

```
Populates this instance with duplicate handles and the thread/process IDs
from |other|. Returns false in case of failure, in which case this instance
will be completely unpopulated.
```

<a id="sym-2002165"></a>

## base::win::ScopedProcessInformation::Take

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 44 · prototype

```
PROCESS_INFORMATION base::win::ScopedProcessInformation::Take()
```

Комментарий исходника

```
Transfers ownership of the held PROCESS_INFORMATION, if any, away from this
instance.
```

<a id="sym-2002166"></a>

## base::win::ScopedProcessInformation::TakeProcessHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 48 · prototype

```
HANDLE base::win::ScopedProcessInformation::TakeProcessHandle()
```

Комментарий исходника

```
Transfers ownership of the held process handle, if any, away from this
instance. Note that the related process_id will also be cleared.
```

<a id="sym-2002167"></a>

## base::win::ScopedProcessInformation::TakeThreadHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 52 · prototype

```
HANDLE base::win::ScopedProcessInformation::TakeThreadHandle()
```

Комментарий исходника

```
Transfers ownership of the held thread handle, if any, away from this
instance. Note that the related thread_id will also be cleared.
```

<a id="sym-2002168"></a>

## base::win::ScopedProcessInformation::process_handle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 55 · function

```
HANDLE base::win::ScopedProcessInformation::process_handle() const
```

Возвращает результат process_handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает process_handle_.get()
```

<a id="sym-2002169"></a>

## base::win::ScopedProcessInformation::thread_handle

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 58 · function

```
HANDLE base::win::ScopedProcessInformation::thread_handle() const
```

Возвращает результат thread_handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает thread_handle_.get()
```

<a id="sym-2002170"></a>

## base::win::ScopedProcessInformation::process_id

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 61 · function

```
DWORD base::win::ScopedProcessInformation::process_id() const
```

AST · строки 61–61

```
61 Возвращает process_id_
```

<a id="sym-2002171"></a>

## base::win::ScopedProcessInformation::thread_id

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_process_information.h, строка 64 · function

```
DWORD base::win::ScopedProcessInformation::thread_id() const
```

AST · строки 64–64

```
64 Возвращает thread_id_
```

<a id="sym-2002172"></a>

## base::win::ScopedPropVariant::ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 19 · function

```
base::win::ScopedPropVariant::ScopedPropVariant()
```

Передаёт управление PropVariantInit с аргументами &pv_. Сам вызов записан как отдельная инструкция.

AST · строки 19–19

```
19 Вызывает PropVariantInit(&pv_)
```

<a id="sym-2002173"></a>

## base::win::ScopedPropVariant::ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 21 · prototype

```
base::win::ScopedPropVariant::ScopedPropVariant(const ScopedPropVariant &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002174"></a>

## base::win::ScopedPropVariant::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 22 · prototype

```
ScopedPropVariant & base::win::ScopedPropVariant::operator =(const ScopedPropVariant &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002175"></a>

## base::win::ScopedPropVariant::~ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 24 · function

```
base::win::ScopedPropVariant::~ScopedPropVariant()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Reset()
```

<a id="sym-2002176"></a>

## base::win::ScopedPropVariant::Receive

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 28 · function

```
PROPVARIANT * base::win::ScopedPropVariant::Receive()
```

AST · строки 28–31

```
29 Вызывает DCHECK_EQ(pv_.vt, VT_EMPTY)
30 Возвращает &pv_
```

<a id="sym-2002177"></a>

## base::win::ScopedPropVariant::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 34 · function

```
void base::win::ScopedPropVariant::Reset()
```

AST · строки 34–39

```
35 Если (pv_.vt != VT_EMPTY)
36   Объявляет — HRESULT result = PropVariantClear(&pv_);
37   Вызывает DCHECK_EQ(result, S_OK)
```

<a id="sym-2002178"></a>

## base::win::ScopedPropVariant::get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 41 · function

```
const PROPVARIANT & base::win::ScopedPropVariant::get() const
```

Границы Ctags · строки 41–41

```
41 Возвращает pv_
```

<a id="sym-2002179"></a>

## base::win::ScopedPropVariant::ptr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 42 · function

```
const PROPVARIANT * base::win::ScopedPropVariant::ptr() const
```

Применяет унарный оператор & к pv_ и возвращает результат.

AST · строки 42–42

```
42 Возвращает &pv_
```

<a id="sym-2002180"></a>

## base::win::ScopedPropVariant::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 48 · prototype

```
bool base::win::ScopedPropVariant::operator ==(const ScopedPropVariant &) const
```

Комментарий исходника

```
Comparison operators for ScopedPropVariant are not supported at this point.
```

<a id="sym-2002181"></a>

## base::win::ScopedPropVariant::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_propvariant.h, строка 49 · prototype

```
bool base::win::ScopedPropVariant::operator !=(const ScopedPropVariant &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002182"></a>

## base::win::ScopedSafearray::LockScope::LockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 42 · prototype

```
base::win::ScopedSafearray::LockScope::LockScope()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002183"></a>

## base::win::ScopedSafearray::LockScope::LockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 44 · function

```
base::win::ScopedSafearray::LockScope::LockScope(LockScope<ElementVartype> && other)
```

AST · строки 44–48

```
45 Инициализирует — : safearray_(std::exchange(other.safearray_, nullptr)), vartype_(std::exchange(other.vartype_, VT_EMPTY)), array_(std::exchange(other.array_, nullptr)), array_size_(std::exchange(other.array_size_, 0U))
48 Пустое тело функции.
```

<a id="sym-2002184"></a>

## base::win::ScopedSafearray::LockScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 50 · function

```
LockScope<ElementVartype> & base::win::ScopedSafearray::LockScope::operator =(LockScope<ElementVartype> && other)
```

Границы Ctags · строки 50–58

```
51 Вызывает DCHECK_NE(this, &other)
52 Вызывает Reset()
53 Записывает в safearray_ значение std::exchange(other.safearray_, nullptr)
54 Записывает в vartype_ значение std::exchange(other.vartype_, VT_EMPTY)
55 Записывает в array_ значение std::exchange(other.array_, nullptr)
56 Записывает в array_size_ значение std::exchange(other.array_size_, 0U)
57 Возвращает *this
```

<a id="sym-2002185"></a>

## base::win::ScopedSafearray::LockScope::LockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 60 · prototype

```
base::win::ScopedSafearray::LockScope::LockScope(const LockScope &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002186"></a>

## base::win::ScopedSafearray::LockScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 61 · prototype

```
LockScope & base::win::ScopedSafearray::LockScope::operator =(const LockScope &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002187"></a>

## base::win::ScopedSafearray::LockScope::~LockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 63 · function

```
base::win::ScopedSafearray::LockScope::~LockScope()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает Reset()
```

<a id="sym-2002188"></a>

## base::win::ScopedSafearray::LockScope::Type

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 65 · function

```
VARTYPE base::win::ScopedSafearray::LockScope::Type() const
```

AST · строки 65–65

```
65 Возвращает vartype_
```

<a id="sym-2002189"></a>

## base::win::ScopedSafearray::LockScope::size

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 67 · function

```
size_t base::win::ScopedSafearray::LockScope::size() const
```

AST · строки 67–67

```
67 Возвращает array_size_
```

<a id="sym-2002190"></a>

## base::win::ScopedSafearray::LockScope::begin

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 69 · function

```
pointer base::win::ScopedSafearray::LockScope::begin()
```

AST · строки 69–69

```
69 Возвращает array_
```

<a id="sym-2002191"></a>

## base::win::ScopedSafearray::LockScope::end

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 70 · function

```
pointer base::win::ScopedSafearray::LockScope::end()
```

AST · строки 70–70

```
70 Возвращает array_ + array_size_
```

<a id="sym-2002192"></a>

## base::win::ScopedSafearray::LockScope::begin

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 71 · function

```
const_pointer base::win::ScopedSafearray::LockScope::begin() const
```

AST · строки 71–71

```
71 Возвращает array_
```

<a id="sym-2002193"></a>

## base::win::ScopedSafearray::LockScope::end

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 72 · function

```
const_pointer base::win::ScopedSafearray::LockScope::end() const
```

AST · строки 72–72

```
72 Возвращает array_ + array_size_
```

<a id="sym-2002194"></a>

## base::win::ScopedSafearray::LockScope::data

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 74 · function

```
pointer base::win::ScopedSafearray::LockScope::data()
```

AST · строки 74–74

```
74 Возвращает array_
```

<a id="sym-2002195"></a>

## base::win::ScopedSafearray::LockScope::data

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 75 · function

```
const_pointer base::win::ScopedSafearray::LockScope::data() const
```

AST · строки 75–75

```
75 Возвращает array_
```

<a id="sym-2002196"></a>

## base::win::ScopedSafearray::LockScope::operator []

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 77 · function

```
reference base::win::ScopedSafearray::LockScope::operator [](size_t index)
```

Возвращает результат at с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает at(index)
```

<a id="sym-2002197"></a>

## base::win::ScopedSafearray::LockScope::operator []

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 78 · function

```
const_reference base::win::ScopedSafearray::LockScope::operator [](size_t index) const
```

Возвращает результат at с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает at(index)
```

<a id="sym-2002198"></a>

## base::win::ScopedSafearray::LockScope::at

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 80 · function

```
reference base::win::ScopedSafearray::LockScope::at(size_t index)
```

AST · строки 80–84

```
81 Вызывает DCHECK_NE(array_, nullptr)
82 Вызывает DCHECK_LT(index, array_size_)
83 Возвращает array_[index]
```

<a id="sym-2002199"></a>

## base::win::ScopedSafearray::LockScope::at

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 85 · function

```
const_reference base::win::ScopedSafearray::LockScope::at(size_t index) const
```

AST · строки 85–87

```
86 Возвращает const_cast<LockScope<ElementVartype>*>(this)->at(index)
```

<a id="sym-2002200"></a>

## base::win::ScopedSafearray::LockScope::LockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 90 · function

```
base::win::ScopedSafearray::LockScope::LockScope(SAFEARRAY * safearray,VARTYPE vartype,pointer array,size_t array_size)
```

AST · строки 90–97

```
94 Инициализирует — : safearray_(safearray), vartype_(vartype), array_(array), array_size_(array_size)
97 Пустое тело функции.
```

<a id="sym-2002201"></a>

## base::win::ScopedSafearray::LockScope::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 99 · function

```
void base::win::ScopedSafearray::LockScope::Reset()
```

AST · строки 99–106

```
100 Если (safearray_)
101   Вызывает SafeArrayUnaccessData(safearray_)
102 Записывает в safearray_ значение nullptr
103 Записывает в vartype_ значение VT_EMPTY
104 Записывает в array_ значение nullptr
105 Записывает в array_size_ значение 0U
```

<a id="sym-2002202"></a>

## base::win::ScopedSafearray::ScopedSafearray

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 116 · function

```
base::win::ScopedSafearray::ScopedSafearray(SAFEARRAY * safearray=nullptr)
```

AST · строки 116–117

```
117 Инициализирует — : safearray_(safearray)
117 Пустое тело функции.
```

<a id="sym-2002203"></a>

## base::win::ScopedSafearray::ScopedSafearray

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 119 · prototype

```
base::win::ScopedSafearray::ScopedSafearray(const ScopedSafearray &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002204"></a>

## base::win::ScopedSafearray::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 120 · prototype

```
ScopedSafearray & base::win::ScopedSafearray::operator =(const ScopedSafearray &)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002205"></a>

## base::win::ScopedSafearray::ScopedSafearray

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 123 · function

```
base::win::ScopedSafearray::ScopedSafearray(ScopedSafearray && r)
```

AST · строки 123–125

```
123 Инициализирует — : safearray_(r.safearray_)
124 Записывает в r.safearray_ значение nullptr
```

<a id="sym-2002206"></a>

## base::win::ScopedSafearray::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 128 · function

```
ScopedSafearray & base::win::ScopedSafearray::operator =(ScopedSafearray && rvalue)
```

Границы Ctags · строки 128–131

```
129 Вызывает Reset(rvalue.Release())
130 Возвращает *this
```

<a id="sym-2002207"></a>

## base::win::ScopedSafearray::~ScopedSafearray

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 133 · function

```
base::win::ScopedSafearray::~ScopedSafearray()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает Destroy()
```

<a id="sym-2002208"></a>

## base::win::ScopedSafearray::CreateLockScope

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 138 · function

```
absl::optional<LockScope<ElementVartype>> base::win::ScopedSafearray::CreateLockScope() const
```

AST · строки 138–156

```
139 Если (!safearray_ || SafeArrayGetDim(safearray_) != 1)
140   Возвращает absl::nullopt
142 Объявляет — VARTYPE vartype;
143 Объявляет — HRESULT hr = SafeArrayGetVartype(safearray_, &vartype);
144 Если (FAILED(hr) || !internal::VariantUtil<ElementVartype>::IsConvertibleTo(vartype))
146   Возвращает absl::nullopt
149 Объявляет — typename LockScope<ElementVartype>::pointer array = nullptr;
150 Записывает в hr значение SafeArrayAccessData(safearray_, reinterpret_cast<void**>(&array))
151 Если (FAILED(hr))
152   Возвращает absl::nullopt
154 Объявляет — const size_t array_size = GetCount();
155 Возвращает LockScope<ElementVartype>(safearray_, vartype, array, array_size)
```

<a id="sym-2002209"></a>

## base::win::ScopedSafearray::Destroy

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 158 · function

```
void base::win::ScopedSafearray::Destroy()
```

AST · строки 158–164

```
159 Если (safearray_)
160   Объявляет — HRESULT hr = SafeArrayDestroy(safearray_);
161   Вызывает DCHECK_EQ(S_OK, hr)
162   Записывает в safearray_ значение nullptr
```

<a id="sym-2002210"></a>

## base::win::ScopedSafearray::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 168 · function

```
void base::win::ScopedSafearray::Reset(SAFEARRAY * safearray=nullptr)
```

AST · строки 168–173

```
169 Если (safearray != safearray_)
170   Вызывает Destroy()
171   Записывает в safearray_ значение safearray
```

<a id="sym-2002211"></a>

## base::win::ScopedSafearray::Release

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 176 · function

```
SAFEARRAY * base::win::ScopedSafearray::Release()
```

AST · строки 176–180

```
177 Объявляет — SAFEARRAY* safearray = safearray_;
178 Записывает в safearray_ значение nullptr
179 Возвращает safearray
```

<a id="sym-2002212"></a>

## base::win::ScopedSafearray::Receive

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 187 · function

```
SAFEARRAY ** base::win::ScopedSafearray::Receive()
```

AST · строки 187–190

```
188 Вызывает Destroy()
189 Возвращает &safearray_
```

<a id="sym-2002213"></a>

## base::win::ScopedSafearray::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 193 · function

```
size_t base::win::ScopedSafearray::GetCount(UINT dimension=0) const
```

AST · строки 193–209

```
194 Вызывает DCHECK(safearray_)
198 Объявляет — LONG lower = 0;
199 Объявляет — LONG upper = -1;
200 Вызывает DCHECK_LT(dimension, SafeArrayGetDim(safearray_))
201 Объявляет — HRESULT hr = SafeArrayGetLBound(safearray_, dimension + 1, &lower);
202 Вызывает DCHECK(SUCCEEDED(hr))
203 Записывает в hr значение SafeArrayGetUBound(safearray_, dimension + 1, &upper)
204 Вызывает DCHECK(SUCCEEDED(hr))
205 Объявляет — LONG count = upper - lower + 1;
207 Вызывает DCHECK_GT(count, 0)
208 Возвращает static_cast<size_t>(count)
```

<a id="sym-2002214"></a>

## base::win::ScopedSafearray::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 212 · function

```
SAFEARRAY * base::win::ScopedSafearray::Get() const
```

AST · строки 212–212

```
212 Возвращает safearray_
```

<a id="sym-2002215"></a>

## base::win::ScopedSafearray::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 216 · prototype

```
bool base::win::ScopedSafearray::operator ==(const ScopedSafearray & safearray2) const
```

Явное объявление · строки 216–216

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002216"></a>

## base::win::ScopedSafearray::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_safearray.h, строка 217 · prototype

```
bool base::win::ScopedSafearray::operator !=(const ScopedSafearray & safearray2) const
```

Явное объявление · строки 217–217

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002217"></a>

## base::win::ScopedSelectObject::ScopedSelectObject

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_select_object.h, строка 18 · function

```
base::win::ScopedSelectObject::ScopedSelectObject(HDC hdc,HGDIOBJ object)
```

AST · строки 18–24

```
19 Инициализирует — : hdc_(hdc), oldobj_(SelectObject(hdc, object))
20 Вызывает DCHECK(hdc_)
21 Вызывает DCHECK(object)
22 Вызывает DCHECK(oldobj_)
23 Вызывает DCHECK(oldobj_ != HGDI_ERROR)
```

<a id="sym-2002218"></a>

## base::win::ScopedSelectObject::ScopedSelectObject

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_select_object.h, строка 26 · prototype

```
base::win::ScopedSelectObject::ScopedSelectObject(const ScopedSelectObject &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002219"></a>

## base::win::ScopedSelectObject::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_select_object.h, строка 27 · prototype

```
ScopedSelectObject & base::win::ScopedSelectObject::operator =(const ScopedSelectObject &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002220"></a>

## base::win::ScopedSelectObject::~ScopedSelectObject

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_select_object.h, строка 29 · function

```
base::win::ScopedSelectObject::~ScopedSelectObject()
```

AST · строки 29–33

```
30 Объявляет — HGDIOBJ object = SelectObject(hdc_, oldobj_);
31 Вызывает DCHECK((GetObjectType(oldobj_) != OBJ_REGION && object) || (GetObjectType(oldobj_) == OBJ_REGION && object != HGDI_ERROR))
```

<a id="sym-2002221"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 30 · function

```
base::win::ScopedVariant::ScopedVariant()
```

Выполняет присваивание var_.vt из VT_EMPTY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в var_.vt значение VT_EMPTY
```

<a id="sym-2002222"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 38 · prototype

```
base::win::ScopedVariant::ScopedVariant(const wchar_t * str)
```

Комментарий исходника

```
Constructor to create a new VT_BSTR VARIANT.
NOTE: Do not pass a BSTR to this constructor expecting ownership to
be transferred
```

<a id="sym-2002223"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 41 · prototype

```
base::win::ScopedVariant::ScopedVariant(const wchar_t * str,UINT length)
```

Комментарий исходника

```
Creates a new VT_BSTR variant of a specified length.
```

<a id="sym-2002224"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 45 · prototype

```
base::win::ScopedVariant::ScopedVariant(long value,VARTYPE vt=VT_I4)
```

Комментарий исходника

```
Creates a new integral type variant and assigns the value to
VARIANT.lVal (32 bit sized field).
```

<a id="sym-2002225"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 50 · prototype

```
base::win::ScopedVariant::ScopedVariant(int value)
```

Комментарий исходника

```
Creates a new integral type variant for the int type and assigns the value
to VARIANT.lVal (32 bit sized field).
```

<a id="sym-2002226"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 54 · prototype

```
base::win::ScopedVariant::ScopedVariant(bool value)
```

Комментарий исходника

```
Creates a new boolean (VT_BOOL) variant and assigns the value to
VARIANT.boolVal.
```

<a id="sym-2002227"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 58 · prototype

```
base::win::ScopedVariant::ScopedVariant(double value,VARTYPE vt=VT_R8)
```

Комментарий исходника

```
Creates a new double-precision type variant.  |vt| must be either VT_R8
or VT_DATE.
```

<a id="sym-2002228"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 61 · prototype

```
base::win::ScopedVariant::ScopedVariant(IDispatch * dispatch)
```

Комментарий исходника

```
VT_DISPATCH
```

<a id="sym-2002229"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 64 · prototype

```
base::win::ScopedVariant::ScopedVariant(IUnknown * unknown)
```

Комментарий исходника

```
VT_UNKNOWN
```

<a id="sym-2002230"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 67 · prototype

```
base::win::ScopedVariant::ScopedVariant(SAFEARRAY * safearray)
```

Комментарий исходника

```
SAFEARRAY
```

<a id="sym-2002231"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 70 · prototype

```
base::win::ScopedVariant::ScopedVariant(const VARIANT & var)
```

Комментарий исходника

```
Copies the variant.
```

<a id="sym-2002232"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 73 · prototype

```
base::win::ScopedVariant::ScopedVariant(ScopedVariant && var)
```

Комментарий исходника

```
Moves the wrapped variant into another ScopedVariant.
```

<a id="sym-2002233"></a>

## base::win::ScopedVariant::ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 75 · prototype

```
base::win::ScopedVariant::ScopedVariant(const ScopedVariant &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002234"></a>

## base::win::ScopedVariant::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 76 · prototype

```
ScopedVariant & base::win::ScopedVariant::operator =(const ScopedVariant &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002235"></a>

## base::win::ScopedVariant::~ScopedVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 78 · prototype

```
base::win::ScopedVariant::~ScopedVariant()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002236"></a>

## base::win::ScopedVariant::type

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 80 · function

```
VARTYPE base::win::ScopedVariant::type() const
```

AST · строки 80–80

```
80 Возвращает var_.vt
```

<a id="sym-2002237"></a>

## base::win::ScopedVariant::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 83 · prototype

```
void base::win::ScopedVariant::Reset(const VARIANT & var=kEmptyVariant)
```

Комментарий исходника

```
Give ScopedVariant ownership over an already allocated VARIANT.
```

<a id="sym-2002238"></a>

## base::win::ScopedVariant::Release

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 86 · prototype

```
VARIANT base::win::ScopedVariant::Release()
```

Комментарий исходника

```
Releases ownership of the VARIANT to the caller.
```

<a id="sym-2002239"></a>

## base::win::ScopedVariant::Swap

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 89 · prototype

```
void base::win::ScopedVariant::Swap(ScopedVariant & var)
```

Комментарий исходника

```
Swap two ScopedVariant's.
```

<a id="sym-2002240"></a>

## base::win::ScopedVariant::Copy

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 92 · prototype

```
VARIANT base::win::ScopedVariant::Copy() const
```

Комментарий исходника

```
Returns a copy of the variant.
```

<a id="sym-2002241"></a>

## base::win::ScopedVariant::Compare

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 107 · prototype

```
int base::win::ScopedVariant::Compare(const VARIANT & other,bool ignore_case=false) const
```

Комментарий исходника

```
The return value is 0 if the variants are equal, 1 if this object is
greater than |other|, -1 if it is smaller.
Comparison with an array VARIANT is not supported.
1. VT_NULL and VT_EMPTY is always considered less-than any other VARTYPE.
2. If both VARIANTS have either VT_UNKNOWN or VT_DISPATCH even if the
VARTYPEs do not match, the address of its IID_IUnknown is compared to
guarantee a logical ordering even though it is not a meaningful order.
e.g. (a.Compare(b) != b.Compare(a)) unless (a == b).
3. If the VARTYPEs do not match, then the value of the VARTYPE is compared.
4. Comparing VT_BSTR values is a lexicographical comparison of the contents
of the BSTR, taking into account |ignore_case|.
5. Otherwise returns the lexicographical comparison of the values held by
the two VARIANTS that share the same VARTYPE.
```

<a id="sym-2002242"></a>

## base::win::ScopedVariant::Receive

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 113 · prototype

```
VARIANT * base::win::ScopedVariant::Receive()
```

Комментарий исходника

```
Retrieves the pointer address.
Used to receive a VARIANT as an out argument (and take ownership).
The function DCHECKs on the current value being empty/null.
Usage: GetVariant(var.receive());
```

<a id="sym-2002243"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 115 · prototype

```
void base::win::ScopedVariant::Set(const wchar_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002244"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 118 · prototype

```
void base::win::ScopedVariant::Set(int8_t i8)
```

Комментарий исходника

```
Setters for simple types.
```

<a id="sym-2002245"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 119 · prototype

```
void base::win::ScopedVariant::Set(uint8_t ui8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002246"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 120 · prototype

```
void base::win::ScopedVariant::Set(int16_t i16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002247"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 121 · prototype

```
void base::win::ScopedVariant::Set(uint16_t ui16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002248"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 122 · prototype

```
void base::win::ScopedVariant::Set(int32_t i32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002249"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 123 · prototype

```
void base::win::ScopedVariant::Set(uint32_t ui32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002250"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 124 · prototype

```
void base::win::ScopedVariant::Set(int64_t i64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002251"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 125 · prototype

```
void base::win::ScopedVariant::Set(uint64_t ui64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002252"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 126 · prototype

```
void base::win::ScopedVariant::Set(float r32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002253"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 127 · prototype

```
void base::win::ScopedVariant::Set(double r64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002254"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 128 · prototype

```
void base::win::ScopedVariant::Set(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002255"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 133 · prototype

```
void base::win::ScopedVariant::Set(const VARIANT & var)
```

Комментарий исходника

```
Creates a copy of |var| and assigns as this instance's value.
Note that this is different from the Reset() method that's used to
free the current value and assume ownership.
```

<a id="sym-2002256"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 136 · prototype

```
void base::win::ScopedVariant::Set(IDispatch * disp)
```

Комментарий исходника

```
COM object setters
```

<a id="sym-2002257"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 137 · prototype

```
void base::win::ScopedVariant::Set(IUnknown * unk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002258"></a>

## base::win::ScopedVariant::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 140 · prototype

```
void base::win::ScopedVariant::Set(SAFEARRAY * array)
```

Комментарий исходника

```
SAFEARRAY support
```

<a id="sym-2002259"></a>

## base::win::ScopedVariant::SetDate

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 144 · prototype

```
void base::win::ScopedVariant::SetDate(DATE date)
```

Комментарий исходника

```
Special setter for DATE since DATE is a double and we already have
a setter for double.
```

<a id="sym-2002260"></a>

## base::win::ScopedVariant::ptr

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 150 · function

```
const VARIANT * base::win::ScopedVariant::ptr() const
```

Применяет унарный оператор & к var_ и возвращает результат.

AST · строки 150–150

```
150 Возвращает &var_
```

<a id="sym-2002261"></a>

## base::win::ScopedVariant::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 153 · prototype

```
ScopedVariant & base::win::ScopedVariant::operator =(ScopedVariant && var)
```

Комментарий исходника

```
Moves the ScopedVariant to another instance.
```

<a id="sym-2002262"></a>

## base::win::ScopedVariant::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 158 · prototype

```
ScopedVariant & base::win::ScopedVariant::operator =(const VARIANT & var)
```

Комментарий исходника

```
Like other scoped classes (e.g. scoped_refptr, ScopedBstr,
Microsoft::WRL::ComPtr) we support the assignment operator for the type we
wrap.
```

<a id="sym-2002263"></a>

## base::win::ScopedVariant::AsInput

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 164 · function

```
VARIANT * base::win::ScopedVariant::AsInput() const
```

AST · строки 164–168

```
167 Возвращает const_cast<VARIANT*>(&var_)
```

<a id="sym-2002264"></a>

## base::win::ScopedVariant::operator const VARIANT&

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 172 · function

```
base::win::ScopedVariant::operator const VARIANT&() const
```

Границы Ctags · строки 172–172

```
172 Возвращает var_
```

<a id="sym-2002265"></a>

## base::win::ScopedVariant::IsLeakableVarType

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 175 · prototype

```
bool base::win::ScopedVariant::IsLeakableVarType(VARTYPE vt)
```

Комментарий исходника

```
Used as a debug check to see if we're leaking anything.
```

<a id="sym-2002266"></a>

## base::win::ScopedVariant::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 183 · prototype

```
bool base::win::ScopedVariant::operator ==(const ScopedVariant & var) const
```

Комментарий исходника

```
Comparison operators for ScopedVariant are not supported at this point.
Use the Compare method instead.
```

<a id="sym-2002267"></a>

## base::win::ScopedVariant::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_variant.h, строка 184 · prototype

```
bool base::win::ScopedVariant::operator !=(const ScopedVariant & var) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002268"></a>

## base::win::ScopedWindowsThreadEnvironment::ScopedWindowsThreadEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_windows_thread_environment.h, строка 14 · prototype

```
base::win::ScopedWindowsThreadEnvironment::ScopedWindowsThreadEnvironment()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002269"></a>

## base::win::ScopedWindowsThreadEnvironment::ScopedWindowsThreadEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_windows_thread_environment.h, строка 16 · prototype

```
base::win::ScopedWindowsThreadEnvironment::ScopedWindowsThreadEnvironment(const ScopedWindowsThreadEnvironment &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002270"></a>

## base::win::ScopedWindowsThreadEnvironment::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_windows_thread_environment.h, строка 18 · prototype

```
ScopedWindowsThreadEnvironment & base::win::ScopedWindowsThreadEnvironment::operator =(const ScopedWindowsThreadEnvironment &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002271"></a>

## base::win::ScopedWindowsThreadEnvironment::~ScopedWindowsThreadEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_windows_thread_environment.h, строка 21 · prototype

```
base::win::ScopedWindowsThreadEnvironment::~ScopedWindowsThreadEnvironment()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002272"></a>

## base::win::ScopedWindowsThreadEnvironment::Succeeded

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_windows_thread_environment.h, строка 23 · prototype

```
bool base::win::ScopedWindowsThreadEnvironment::Succeeded() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002273"></a>

## base::win::ScopedWinrtInitializer::ScopedWinrtInitializer

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_winrt_initializer.h, строка 32 · prototype

```
base::win::ScopedWinrtInitializer::ScopedWinrtInitializer()
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается ScopedWinrtInitializer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002274"></a>

## base::win::ScopedWinrtInitializer::ScopedWinrtInitializer

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_winrt_initializer.h, строка 34 · prototype

```
base::win::ScopedWinrtInitializer::ScopedWinrtInitializer(const ScopedWinrtInitializer &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002275"></a>

## base::win::ScopedWinrtInitializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_winrt_initializer.h, строка 35 · prototype

```
ScopedWinrtInitializer & base::win::ScopedWinrtInitializer::operator =(const ScopedWinrtInitializer &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002276"></a>

## base::win::ScopedWinrtInitializer::Succeeded

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_winrt_initializer.h, строка 40 · prototype

```
bool base::win::ScopedWinrtInitializer::Succeeded() const
```

Комментарий исходника

```
ScopedWindowsThreadEnvironment:
```

<a id="sym-2002277"></a>

## base::win::ScopedWinrtInitializer::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/win/scoped_winrt_initializer.h, строка 44 · prototype

```
base::win::ScopedWinrtInitializer::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-2002278"></a>

## base::win::GrantAccessToPath

Source/ThirdParty/WebRTC/5414/Include/base/win/security_util.h, строка 24 · prototype

```
BASE_EXPORT bool base::win::GrantAccessToPath(const FilePath & path,const std::vector<Sid> & sids,DWORD access_mask,DWORD inheritance,bool recursive=true)
```

Комментарий исходника

```
Adds allowed ACE entries to a file or directory |path| from a list of SIDs
with allowed |access_mask| and |inheritance| flags. If |path| is a directory
and |recursive| is true then any inheritable ACEs granted will be propagated
to its children.
```

<a id="sym-2002279"></a>

## base::win::DenyAccessToPath

Source/ThirdParty/WebRTC/5414/Include/base/win/security_util.h, строка 34 · prototype

```
BASE_EXPORT bool base::win::DenyAccessToPath(const FilePath & path,const std::vector<Sid> & sids,DWORD access_mask,DWORD inheritance,bool recursive=true)
```

Комментарий исходника

```
Adds deny ACE entries to a file or directory |path| from a list of SIDs with
allowed |access_mask| and |inheritance| flags. If |path| is a directory and
|recursive| is true then any inheritable ACEs granted will be propagated to
its children.
```

<a id="sym-2002280"></a>

## base::win::CloneSidVector

Source/ThirdParty/WebRTC/5414/Include/base/win/security_util.h, строка 41 · prototype

```
BASE_EXPORT std::vector<Sid> base::win::CloneSidVector(const std::vector<Sid> & sids)
```

Комментарий исходника

```
Clone a vector of Sids.
```

<a id="sym-2002281"></a>

## base::win::AppendSidVector

Source/ThirdParty/WebRTC/5414/Include/base/win/security_util.h, строка 44 · prototype

```
BASE_EXPORT void base::win::AppendSidVector(std::vector<Sid> & base_sids,const std::vector<Sid> & append_sids)
```

Комментарий исходника

```
Append a vector of Sids to an existing vector.
```

<a id="sym-2002282"></a>

## base::win::ShortcutProperties::ShortcutProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 50 · prototype

```
base::win::ShortcutProperties::ShortcutProperties()
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается ShortcutProperties(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002283"></a>

## base::win::ShortcutProperties::ShortcutProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 51 · prototype

```
base::win::ShortcutProperties::ShortcutProperties(const ShortcutProperties & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002284"></a>

## base::win::ShortcutProperties::~ShortcutProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 52 · prototype

```
base::win::ShortcutProperties::~ShortcutProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002285"></a>

## base::win::ShortcutProperties::set_target

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 54 · function

```
void base::win::ShortcutProperties::set_target(const FilePath & target_in)
```

AST · строки 54–57

```
55 Записывает в target значение target_in
56 Обновляет options операцией |= с PROPERTIES_TARGET
```

<a id="sym-2002286"></a>

## base::win::ShortcutProperties::set_working_dir

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 59 · function

```
void base::win::ShortcutProperties::set_working_dir(const FilePath & working_dir_in)
```

AST · строки 59–62

```
60 Записывает в working_dir значение working_dir_in
61 Обновляет options операцией |= с PROPERTIES_WORKING_DIR
```

<a id="sym-2002287"></a>

## base::win::ShortcutProperties::set_arguments

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 64 · function

```
void base::win::ShortcutProperties::set_arguments(const std::wstring & arguments_in)
```

AST · строки 64–67

```
65 Записывает в arguments значение arguments_in
66 Обновляет options операцией |= с PROPERTIES_ARGUMENTS
```

<a id="sym-2002288"></a>

## base::win::ShortcutProperties::set_description

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 69 · prototype

```
void base::win::ShortcutProperties::set_description(const std::wstring & description_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002289"></a>

## base::win::ShortcutProperties::set_icon

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 71 · function

```
void base::win::ShortcutProperties::set_icon(const FilePath & icon_in,int icon_index_in)
```

AST · строки 71–75

```
72 Записывает в icon значение icon_in
73 Записывает в icon_index значение icon_index_in
74 Обновляет options операцией |= с PROPERTIES_ICON
```

<a id="sym-2002290"></a>

## base::win::ShortcutProperties::set_app_id

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 77 · function

```
void base::win::ShortcutProperties::set_app_id(const std::wstring & app_id_in)
```

AST · строки 77–80

```
78 Записывает в app_id значение app_id_in
79 Обновляет options операцией |= с PROPERTIES_APP_ID
```

<a id="sym-2002291"></a>

## base::win::ShortcutProperties::set_dual_mode

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 82 · function

```
void base::win::ShortcutProperties::set_dual_mode(bool dual_mode_in)
```

AST · строки 82–85

```
83 Записывает в dual_mode значение dual_mode_in
84 Обновляет options операцией |= с PROPERTIES_DUAL_MODE
```

<a id="sym-2002292"></a>

## base::win::ShortcutProperties::set_toast_activator_clsid

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 87 · function

```
void base::win::ShortcutProperties::set_toast_activator_clsid(const CLSID & toast_activator_clsid_in)
```

AST · строки 87–90

```
88 Записывает в toast_activator_clsid значение toast_activator_clsid_in
89 Обновляет options операцией |= с PROPERTIES_TOAST_ACTIVATOR_CLSID
```

<a id="sym-2002293"></a>

## base::win::CreateOrUpdateShortcutLink

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 125 · prototype

```
BASE_EXPORT bool base::win::CreateOrUpdateShortcutLink(const FilePath & shortcut_path,const ShortcutProperties & properties,ShortcutOperation operation)
```

Комментарий исходника

```
This method creates (or updates) a shortcut link at `shortcut_path` using the
information given through `properties`.
Ensure you have initialized COM before calling into this function.
`operation`: a choice from the ShortcutOperation enum.
If `operation` is kReplaceExisting or kUpdateExisting and
`shortcut_path` does not exist, this method is a no-op and returns false.
```

<a id="sym-2002294"></a>

## base::win::ResolveShortcutProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 140 · prototype

```
BASE_EXPORT bool base::win::ResolveShortcutProperties(const FilePath & shortcut_path,uint32_t options,ShortcutProperties * properties)
```

Комментарий исходника

```
Resolves Windows shortcut (.LNK file).
This methods tries to resolve selected properties of a shortcut .LNK file.
The path of the shortcut to resolve is in |shortcut_path|. |options| is a bit
field composed of ShortcutProperties::IndividualProperties, to specify which
properties to read. It should be non-0. The resulting data are read into
|properties|, which must not be NULL. Note: PROPERTIES_TARGET will retrieve
the target path as stored in the shortcut but won't attempt to resolve that
path so it may not be valid. The function returns true if all requested
properties are successfully read. Otherwise some reads have failed and
intermediate values written to |properties| should be ignored.
```

<a id="sym-2002295"></a>

## base::win::ResolveShortcut

Source/ThirdParty/WebRTC/5414/Include/base/win/shortcut.h, строка 151 · prototype

```
BASE_EXPORT bool base::win::ResolveShortcut(const FilePath & shortcut_path,FilePath * target_path,std::wstring * args)
```

Комментарий исходника

```
Resolves Windows shortcut (.LNK file).
This is a wrapper to ResolveShortcutProperties() to handle the common use
case of resolving target and arguments. |target_path| and |args| are
optional output variables that are ignored if NULL (but at least one must be
non-NULL). The function returns true if all requested fields are found
successfully. Callers can safely use the same variable for both
|shortcut_path| and |target_path|.
```

<a id="sym-2002296"></a>

## base::win::Sid::FromNamedCapability

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 69 · prototype

```
absl::optional<Sid> base::win::Sid::FromNamedCapability(const wchar_t * capability_name)
```

Комментарий исходника

```
Create a Sid from an AppContainer capability name. The name can be
completely arbitrary. Only available on Windows 10 and above.
```

<a id="sym-2002297"></a>

## base::win::Sid::FromKnownCapability

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 74 · prototype

```
absl::optional<Sid> base::win::Sid::FromKnownCapability(WellKnownCapability capability)
```

Комментарий исходника

```
Create a Sid from a known capability enumeration value. The Sids
match with the list defined in Windows 8.
```

<a id="sym-2002298"></a>

## base::win::Sid::FromKnownSid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 78 · prototype

```
absl::optional<Sid> base::win::Sid::FromKnownSid(WellKnownSid type)
```

Комментарий исходника

```
Create a SID from a well-known type.
```

<a id="sym-2002299"></a>

## base::win::Sid::FromSddlString

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 81 · prototype

```
absl::optional<Sid> base::win::Sid::FromSddlString(const wchar_t * sddl_sid)
```

Комментарий исходника

```
Create a Sid from a SDDL format string, such as S-1-1-0.
```

<a id="sym-2002300"></a>

## base::win::Sid::FromPSID

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 84 · prototype

```
absl::optional<Sid> base::win::Sid::FromPSID(const PSID sid)
```

Комментарий исходника

```
Create a Sid from a PSID pointer.
```

<a id="sym-2002301"></a>

## base::win::Sid::GenerateRandomSid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 87 · prototype

```
absl::optional<Sid> base::win::Sid::GenerateRandomSid()
```

Комментарий исходника

```
Generate a random SID value.
```

<a id="sym-2002302"></a>

## base::win::Sid::FromIntegrityLevel

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 90 · prototype

```
absl::optional<Sid> base::win::Sid::FromIntegrityLevel(DWORD integrity_level)
```

Комментарий исходника

```
Create a SID for an integrity level RID.
```

<a id="sym-2002303"></a>

## base::win::Sid::FromSddlStringVector

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 93 · prototype

```
absl::optional<std::vector<Sid>> base::win::Sid::FromSddlStringVector(const std::vector<const wchar_t * > & sddl_sids)
```

Комментарий исходника

```
Create a vector of SIDs from a vector of SDDL format strings.
```

<a id="sym-2002304"></a>

## base::win::Sid::FromNamedCapabilityVector

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 97 · prototype

```
absl::optional<std::vector<Sid>> base::win::Sid::FromNamedCapabilityVector(const std::vector<const wchar_t * > & capability_names)
```

Комментарий исходника

```
Create a vector of SIDs from a vector of capability names.
```

<a id="sym-2002305"></a>

## base::win::Sid::FromKnownCapabilityVector

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 101 · prototype

```
absl::optional<std::vector<Sid>> base::win::Sid::FromKnownCapabilityVector(const std::vector<WellKnownCapability> & capabilities)
```

Комментарий исходника

```
Create a vector of SIDs from a vector of well-known capability.
```

<a id="sym-2002306"></a>

## base::win::Sid::FromKnownSidVector

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 105 · prototype

```
absl::optional<std::vector<Sid>> base::win::Sid::FromKnownSidVector(const std::vector<WellKnownSid> & sids)
```

Комментарий исходника

```
Create a vector of SIDs from a vector of well-known sids.
```

<a id="sym-2002307"></a>

## base::win::Sid::Sid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 108 · prototype

```
base::win::Sid::Sid(const Sid &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002308"></a>

## base::win::Sid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 109 · prototype

```
Sid & base::win::Sid::operator =(const Sid &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002309"></a>

## base::win::Sid::Sid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 110 · prototype

```
base::win::Sid::Sid(Sid && sid)
```

Вхождение вызова · строки 110–110

```
110 В теле другой функции вызывается Sid(Sid&& sid). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002310"></a>

## base::win::Sid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 111 · prototype

```
Sid & base::win::Sid::operator =(Sid &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002311"></a>

## base::win::Sid::~Sid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 112 · prototype

```
base::win::Sid::~Sid()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002312"></a>

## base::win::Sid::GetPSID

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 116 · prototype

```
PSID base::win::Sid::GetPSID() const
```

Комментарий исходника

```
Returns sid as a PSID. This should only be used temporarily while the Sid
is still within scope.
```

<a id="sym-2002313"></a>

## base::win::Sid::ToSddlString

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 119 · prototype

```
absl::optional<std::wstring> base::win::Sid::ToSddlString() const
```

Комментарий исходника

```
Converts the SID to a SDDL format string.
```

<a id="sym-2002314"></a>

## base::win::Sid::Clone

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 122 · prototype

```
Sid base::win::Sid::Clone() const
```

Комментарий исходника

```
Make a clone of the current Sid object.
```

<a id="sym-2002315"></a>

## base::win::Sid::Equal

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 125 · prototype

```
bool base::win::Sid::Equal(PSID sid) const
```

Комментарий исходника

```
Is this Sid equal to another raw PSID?
```

<a id="sym-2002316"></a>

## base::win::Sid::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 128 · prototype

```
bool base::win::Sid::operator ==(const Sid & sid) const
```

Комментарий исходника

```
Is this Sid equal to another Sid?
```

<a id="sym-2002317"></a>

## base::win::Sid::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 131 · prototype

```
bool base::win::Sid::operator !=(const Sid & sid) const
```

Комментарий исходника

```
Is this Sid not equal to another Sid?
```

<a id="sym-2002318"></a>

## base::win::Sid::Sid

Source/ThirdParty/WebRTC/5414/Include/base/win/sid.h, строка 134 · prototype

```
base::win::Sid::Sid(const void * sid,size_t length)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается Sid(const void* sid, size_t length). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002319"></a>

## base::win::StartupInformation::StartupInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 22 · prototype

```
base::win::StartupInformation::StartupInformation()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается StartupInformation(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002320"></a>

## base::win::StartupInformation::StartupInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 24 · prototype

```
base::win::StartupInformation::StartupInformation(const StartupInformation &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002321"></a>

## base::win::StartupInformation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 25 · prototype

```
StartupInformation & base::win::StartupInformation::operator =(const StartupInformation &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002322"></a>

## base::win::StartupInformation::~StartupInformation

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 27 · prototype

```
base::win::StartupInformation::~StartupInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002323"></a>

## base::win::StartupInformation::InitializeProcThreadAttributeList

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 30 · prototype

```
bool base::win::StartupInformation::InitializeProcThreadAttributeList(DWORD attribute_count)
```

Комментарий исходника

```
Initialize the attribute list for the specified number of entries.
```

<a id="sym-2002324"></a>

## base::win::StartupInformation::UpdateProcThreadAttribute

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 35 · prototype

```
bool base::win::StartupInformation::UpdateProcThreadAttribute(DWORD_PTR attribute,void * value,size_t size)
```

Комментарий исходника

```
Sets one entry in the initialized attribute list.
|value| needs to live at least as long as the StartupInformation object
this is called on.
```

<a id="sym-2002325"></a>

## base::win::StartupInformation::startup_info

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 37 · function

```
LPSTARTUPINFOW base::win::StartupInformation::startup_info()
```

Применяет унарный оператор & к startup_info_.StartupInfo и возвращает результат.

AST · строки 37–37

```
37 Возвращает &startup_info_.StartupInfo
```

<a id="sym-2002326"></a>

## base::win::StartupInformation::startup_info

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 38 · function

```
LPSTARTUPINFOW base::win::StartupInformation::startup_info() const
```

AST · строки 38–40

```
39 Возвращает const_cast<const LPSTARTUPINFOW>(&startup_info_.StartupInfo)
```

<a id="sym-2002327"></a>

## base::win::StartupInformation::has_extended_startup_info

Source/ThirdParty/WebRTC/5414/Include/base/win/startup_information.h, строка 42 · function

```
bool base::win::StartupInformation::has_extended_startup_info() const
```

AST · строки 42–44

```
43 Возвращает !!startup_info_.lpAttributeList
```

<a id="sym-2002328"></a>

## base::win::internal::VarTypeIsConvertibleTo

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_util.h, строка 18 · function

```
bool base::win::internal::VarTypeIsConvertibleTo(VARTYPE self,VARTYPE other)
```

AST · строки 18–22

```
21 Возвращает (self == other) || (self == VT_DISPATCH && other == VT_UNKNOWN)
```

<a id="sym-2002329"></a>

## base::win::internal::VariantUtil::IsConvertibleTo

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_util.h, строка 124 · function

```
bool base::win::internal::VariantUtil::IsConvertibleTo(VARTYPE vartype)
```

Возвращает результат VarTypeIsConvertibleTo с аргументами ElementVartype, vartype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает VarTypeIsConvertibleTo(ElementVartype, vartype)
```

<a id="sym-2002330"></a>

## base::win::internal::VariantUtil::IsConvertibleFrom

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_util.h, строка 127 · function

```
bool base::win::internal::VariantUtil::IsConvertibleFrom(VARTYPE vartype)
```

Возвращает результат VarTypeIsConvertibleTo с аргументами vartype, ElementVartype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает VarTypeIsConvertibleTo(vartype, ElementVartype)
```

<a id="sym-2002331"></a>

## base::win::internal::VariantUtil::RawGet

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_util.h, строка 134 · function

```
Type base::win::internal::VariantUtil::RawGet(const VARIANT & var)
```

AST · строки 134–137

```
135 Вызывает DCHECK(IsConvertibleFrom(V_VT(&var)))
136 Возвращает var.*VartypeToNativeType<ElementVartype>::kMemberOffset
```

<a id="sym-2002332"></a>

## base::win::internal::VariantUtil::RawSet

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_util.h, строка 141 · function

```
void base::win::internal::VariantUtil::RawSet(VARIANT * var,Type value)
```

AST с фрагментами · строки 141–144

```
142 Вызывает DCHECK(IsConvertibleTo(V_VT(var)))
143 Записывает в var->*VartypeToNativeType<ElementVartype>::kMemberOffset значение value
```

<a id="sym-2002333"></a>

## base::win::VariantVector::VariantVector

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 35 · prototype

```
base::win::VariantVector::VariantVector()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается VariantVector(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002334"></a>

## base::win::VariantVector::VariantVector

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 36 · prototype

```
base::win::VariantVector::VariantVector(VariantVector && other)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается VariantVector(VariantVector&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2002335"></a>

## base::win::VariantVector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 37 · prototype

```
VariantVector & base::win::VariantVector::operator =(VariantVector && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002336"></a>

## base::win::VariantVector::VariantVector

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 38 · prototype

```
base::win::VariantVector::VariantVector(const VariantVector &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002337"></a>

## base::win::VariantVector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 39 · prototype

```
VariantVector & base::win::VariantVector::operator =(const VariantVector &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002338"></a>

## base::win::VariantVector::~VariantVector

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 40 · prototype

```
base::win::VariantVector::~VariantVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002339"></a>

## base::win::VariantVector::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 42 · prototype

```
bool base::win::VariantVector::operator ==(const VariantVector & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002340"></a>

## base::win::VariantVector::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 43 · prototype

```
bool base::win::VariantVector::operator !=(const VariantVector & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002341"></a>

## base::win::VariantVector::Type

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 46 · function

```
VARTYPE base::win::VariantVector::Type() const
```

AST · строки 46–46

```
46 Возвращает vartype_
```

<a id="sym-2002342"></a>

## base::win::VariantVector::Size

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 49 · function

```
size_t base::win::VariantVector::Size() const
```

Возвращает результат vector_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает vector_.size()
```

<a id="sym-2002343"></a>

## base::win::VariantVector::Empty

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 52 · function

```
bool base::win::VariantVector::Empty() const
```

Возвращает результат vector_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает vector_.empty()
```

<a id="sym-2002344"></a>

## base::win::VariantVector::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 55 · prototype

```
void base::win::VariantVector::Reset()
```

Комментарий исходника

```
Resets VariantVector to its default state, releasing any managed content.
```

<a id="sym-2002345"></a>

## base::win::VariantVector::Insert

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 61 · function

```
void base::win::VariantVector::Insert(typename internal::VariantUtil<ExpectedVartype>::Type value)
```

AST · строки 61–68

```
62 Если (vartype_ == VT_EMPTY)
63   Записывает в vartype_ значение ExpectedVartype
64 Вызывает AssertVartype<ExpectedVartype>()
65 Объявляет — ScopedVariant scoped_variant;
66 Вызывает scoped_variant.Set(value)
67 Вызывает vector_.push_back(std::move(scoped_variant))
```

<a id="sym-2002346"></a>

## base::win::VariantVector::Insert

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 74 · function

```
void base::win::VariantVector::Insert(bool value)
```

AST · строки 74–81

```
75 Если (vartype_ == VT_EMPTY)
76   Записывает в vartype_ значение ExpectedVartype
77 Вызывает AssertVartype<ExpectedVartype>()
78 Объявляет — ScopedVariant scoped_variant;
79 Вызывает scoped_variant.Set(value)
80 Вызывает vector_.push_back(std::move(scoped_variant))
```

<a id="sym-2002347"></a>

## base::win::VariantVector::Insert

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 86 · function

```
void base::win::VariantVector::Insert(typename internal::VariantUtil<VT_DATE>::Type value)
```

AST · строки 86–93

```
87 Если (vartype_ == VT_EMPTY)
88   Записывает в vartype_ значение VT_DATE
89 Вызывает AssertVartype<VT_DATE>()
90 Объявляет — ScopedVariant scoped_variant;
91 Вызывает scoped_variant.SetDate(value)
92 Вызывает vector_.push_back(std::move(scoped_variant))
```

<a id="sym-2002348"></a>

## base::win::VariantVector::ReleaseAsScalarVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 99 · prototype

```
VARIANT base::win::VariantVector::ReleaseAsScalarVariant()
```

Комментарий исходника

```
Populates a VARIANT based on what is stored, transferring ownership
of managed contents.
This is only valid when the VariantVector is empty or has a single element.
The VariantVector is then reset.
```

<a id="sym-2002349"></a>

## base::win::VariantVector::ReleaseAsSafearrayVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 103 · prototype

```
VARIANT base::win::VariantVector::ReleaseAsSafearrayVariant()
```

Комментарий исходника

```
Populates a VARIANT as a SAFEARRAY, even if there is only one element.
The VariantVector is then reset.
```

<a id="sym-2002350"></a>

## base::win::VariantVector::Compare

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 108 · prototype

```
int base::win::VariantVector::Compare(const VARIANT & other,bool ignore_case=false) const
```

Комментарий исходника

```
Lexicographical comparison between a VariantVector and a VARIANT.
The return value is 0 if the variants are equal, 1 if this object is
greater than |other|, -1 if it is smaller.
```

<a id="sym-2002351"></a>

## base::win::VariantVector::Compare

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 111 · prototype

```
int base::win::VariantVector::Compare(SAFEARRAY * safearray,bool ignore_case=false) const
```

Комментарий исходника

```
Lexicographical comparison between a VariantVector and a SAFEARRAY.
```

<a id="sym-2002352"></a>

## base::win::VariantVector::Compare

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 114 · prototype

```
int base::win::VariantVector::Compare(const VariantVector & other,bool ignore_case=false) const
```

Комментарий исходника

```
Lexicographical comparison between two VariantVectors.
```

<a id="sym-2002353"></a>

## base::win::VariantVector::AssertVartype

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 120 · function

```
void base::win::VariantVector::AssertVartype() const
```

AST · строки 120–124

```
121 Операция — DCHECK(internal::VariantUtil<ExpectedVartype>::IsConvertibleTo(vartype_)) << "Type mismatch, " << ExpectedVartype << " is not convertible to " << Type()
```

<a id="sym-2002354"></a>

## base::win::VariantVector::CreateAndPopulateSafearray

Source/ThirdParty/WebRTC/5414/Include/base/win/variant_vector.h, строка 130 · prototype

```
SAFEARRAY * base::win::VariantVector::CreateAndPopulateSafearray()
```

Комментарий исходника

```
Creates a SAFEARRAY and populates it with teh values held by each VARIANT
in |vector_|, transferring ownership to the new SAFEARRAY.
The VariantVector is reset when successful.
```

<a id="sym-2002355"></a>

## base::win::internal::VectorIterator::VectorIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 58 · function

```
base::win::internal::VectorIterator::VectorIterator(Microsoft::WRL::ComPtr<ABI::Windows::Foundation::Collections::IVectorView<LogicalT>> view)
```

AST · строки 58–61

```
61 Инициализирует — : view_(std::move(view))
61 Пустое тело функции.
```

<a id="sym-2002356"></a>

## base::win::internal::VectorIterator::get_Current

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 64 · function

```
IFACEMETHODIMP base::win::internal::VectorIterator::get_Current(AbiT * current)
```

Возвращает результат view_->GetAt с аргументами current_index_, current. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает view_->GetAt(current_index_, current)
```

<a id="sym-2002357"></a>

## base::win::internal::VectorIterator::get_HasCurrent

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 68 · function

```
IFACEMETHODIMP base::win::internal::VectorIterator::get_HasCurrent(boolean * has_current)
```

AST · строки 68–78

```
69 Записывает в *has_current значение FALSE
70 Объявляет — unsigned size;
71 Объявляет — HRESULT hr = view_->get_Size(&size);
72 Если (SUCCEEDED(hr))
73   Если (current_index_ < size)
74     Записывает в *has_current значение TRUE
77 Возвращает hr
```

<a id="sym-2002358"></a>

## base::win::internal::VectorIterator::MoveNext

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 80 · function

```
IFACEMETHODIMP base::win::internal::VectorIterator::MoveNext(boolean * has_current)
```

AST · строки 80–99

```
81 Записывает в *has_current значение FALSE
82 Объявляет — unsigned size;
83 Объявляет — HRESULT hr = view_->get_Size(&size);
84 Если (FAILED(hr))
85   Возвращает hr
88 Если (current_index_ >= size)
89   Возвращает E_BOUNDS
92 Операция — current_index_++
95 Если (current_index_ < size)
96   Записывает в *has_current значение TRUE
98 Возвращает hr
```

<a id="sym-2002359"></a>

## base::win::internal::VectorIterator::GetMany

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 101 · function

```
IFACEMETHODIMP base::win::internal::VectorIterator::GetMany(unsigned capacity,AbiT * value,unsigned * actual)
```

Возвращает результат view_->GetMany с аргументами current_index_, capacity, value, actual. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–105

```
104 Возвращает view_->GetMany(current_index_, capacity, value, actual)
```

<a id="sym-2002360"></a>

## base::win::internal::VectorChangedEventArgs::VectorChangedEventArgs

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 121 · function

```
base::win::internal::VectorChangedEventArgs::VectorChangedEventArgs(ABI::Windows::Foundation::Collections::CollectionChange change,unsigned int index)
```

AST · строки 121–124

```
124 Инициализирует — : change_(change), index_(index)
124 Пустое тело функции.
```

<a id="sym-2002361"></a>

## base::win::internal::VectorChangedEventArgs::~VectorChangedEventArgs

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 126 · prototype

```
base::win::internal::VectorChangedEventArgs::~VectorChangedEventArgs()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002362"></a>

## base::win::internal::VectorChangedEventArgs::get_CollectionChange

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 129 · prototype

```
IFACEMETHODIMP base::win::internal::VectorChangedEventArgs::get_CollectionChange(ABI::Windows::Foundation::Collections::CollectionChange * value)
```

Комментарий исходника

```
ABI::Windows::Foundation::Collections::IVectorChangedEventArgs:
```

<a id="sym-2002363"></a>

## base::win::internal::VectorChangedEventArgs::get_Index

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 131 · prototype

```
IFACEMETHODIMP base::win::internal::VectorChangedEventArgs::get_Index(unsigned int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002364"></a>

## base::win::internal::VectorView::VectorView

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 151 · function

```
base::win::internal::VectorView::VectorView(Microsoft::WRL::ComPtr<Vector<LogicalT>> vector)
```

AST · строки 151–154

```
152 Инициализирует — : vector_(std::move(vector))
153 Вызывает vector_->add_VectorChanged(this, &vector_changed_token_)
```

<a id="sym-2002365"></a>

## base::win::internal::VectorView::~VectorView

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 156 · function

```
base::win::internal::VectorView::~VectorView()
```

AST · строки 156–159

```
157 Если (vector_)
158   Вызывает vector_->remove_VectorChanged(vector_changed_token_)
```

<a id="sym-2002366"></a>

## base::win::internal::VectorView::GetAt

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 162 · function

```
IFACEMETHODIMP base::win::internal::VectorView::GetAt(unsigned index,AbiT * item)
```

AST · строки 162–164

```
163 Возвращает vector_ ? vector_->GetAt(index, item) : E_CHANGED_STATE
```

<a id="sym-2002367"></a>

## base::win::internal::VectorView::get_Size

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 166 · function

```
IFACEMETHODIMP base::win::internal::VectorView::get_Size(unsigned * size)
```

AST · строки 166–168

```
167 Возвращает vector_ ? vector_->get_Size(size) : E_CHANGED_STATE
```

<a id="sym-2002368"></a>

## base::win::internal::VectorView::IndexOf

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 170 · function

```
IFACEMETHODIMP base::win::internal::VectorView::IndexOf(AbiT value,unsigned * index,boolean * found)
```

AST · строки 170–173

```
171 Возвращает vector_ ? vector_->IndexOf(std::move(value), index, found) : E_CHANGED_STATE
```

<a id="sym-2002369"></a>

## base::win::internal::VectorView::GetMany

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 175 · function

```
IFACEMETHODIMP base::win::internal::VectorView::GetMany(unsigned start_index,unsigned capacity,AbiT * value,unsigned * actual)
```

AST · строки 175–181

```
179 Возвращает vector_ ? vector_->GetMany(start_index, capacity, value, actual) : E_CHANGED_STATE
```

<a id="sym-2002370"></a>

## base::win::internal::VectorView::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 184 · function

```
IFACEMETHODIMP base::win::internal::VectorView::Invoke(ABI::Windows::Foundation::Collections::IObservableVector<LogicalT> * sender,ABI::Windows::Foundation::Collections::IVectorChangedEventArgs * e)
```

AST · строки 184–193

```
189 Вызывает DCHECK_EQ(vector_.Get(), sender)
190 Вызывает vector_.Reset()
191 Вызывает sender->remove_VectorChanged(vector_changed_token_)
192 Возвращает S_OK
```

<a id="sym-2002371"></a>

## base::win::Vector::Vector

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 227 · prototype

```
base::win::Vector::Vector()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002372"></a>

## base::win::Vector::Vector

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 228 · function

```
base::win::Vector::Vector(const std::vector<StorageT> & vector)
```

AST · строки 228–228

```
228 Инициализирует — : vector_(vector)
228 Пустое тело функции.
```

<a id="sym-2002373"></a>

## base::win::Vector::Vector

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 229 · function

```
base::win::Vector::Vector(std::vector<StorageT> && vector)
```

AST · строки 229–230

```
230 Инициализирует — : vector_(std::move(vector))
230 Пустое тело функции.
```

<a id="sym-2002374"></a>

## base::win::Vector::GetAt

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 233 · function

```
IFACEMETHODIMP base::win::Vector::GetAt(unsigned index,AbiT * item)
```

AST · строки 233–237

```
234 Если (index >= vector_.size())
235   Возвращает E_BOUNDS
236 Возвращает internal::CopyTo(vector_[index], item)
```

<a id="sym-2002375"></a>

## base::win::Vector::get_Size

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 239 · function

```
IFACEMETHODIMP base::win::Vector::get_Size(unsigned * size)
```

AST · строки 239–242

```
240 Записывает в *size значение vector_.size()
241 Возвращает S_OK
```

<a id="sym-2002376"></a>

## base::win::Vector::GetView

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 244 · function

```
IFACEMETHODIMP base::win::Vector::GetView(ABI::Windows::Foundation::Collections::IVectorView<LogicalT> ** view)
```

AST · строки 244–249

```
247 Возвращает Microsoft::WRL::Make<internal::VectorView<LogicalT>>(this).CopyTo( view)
```

<a id="sym-2002377"></a>

## base::win::Vector::IndexOf

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 251 · function

```
IFACEMETHODIMP base::win::Vector::IndexOf(AbiT value,unsigned * index,boolean * found)
```

AST · строки 251–258

```
252 Объявляет — auto iter = base::ranges::find_if(vector_, [&value](const StorageT& elem) { return internal::IsEqual(elem, value); });
255 Записывает в *index значение iter != vector_.end() ? std::distance(vector_.begin(), iter) : 0
256 Записывает в *found значение iter != vector_.end()
257 Возвращает S_OK
```

<a id="sym-2002378"></a>

## base::win::Vector::IndexOf::__anon1bf3ae150102

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 252 · function

```
base::win::Vector::IndexOf::__anon1bf3ae150102(const StorageT& elem)
```

Лямбда AST · строки 252–254

```
252 Захват лямбды — [&value]
253 Возвращает internal::IsEqual(elem, value)
```

<a id="sym-2002379"></a>

## base::win::Vector::SetAt

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 260 · function

```
IFACEMETHODIMP base::win::Vector::SetAt(unsigned index,AbiT item)
```

AST · строки 260–269

```
261 Если (index >= vector_.size())
262   Возвращает E_BOUNDS
264 Записывает в vector_[index] значение std::move(item)
265 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemChanged, index)
268 Возвращает S_OK
```

<a id="sym-2002380"></a>

## base::win::Vector::InsertAt

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 271 · function

```
IFACEMETHODIMP base::win::Vector::InsertAt(unsigned index,AbiT item)
```

AST · строки 271–280

```
272 Если (index > vector_.size())
273   Возвращает E_BOUNDS
275 Вызывает vector_.insert(std::next(vector_.begin(), index), std::move(item))
276 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemInserted, index)
279 Возвращает S_OK
```

<a id="sym-2002381"></a>

## base::win::Vector::RemoveAt

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 282 · function

```
IFACEMETHODIMP base::win::Vector::RemoveAt(unsigned index)
```

AST · строки 282–291

```
283 Если (index >= vector_.size())
284   Возвращает E_BOUNDS
286 Вызывает vector_.erase(std::next(vector_.begin(), index))
287 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemRemoved, index)
290 Возвращает S_OK
```

<a id="sym-2002382"></a>

## base::win::Vector::Append

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 293 · function

```
IFACEMETHODIMP base::win::Vector::Append(AbiT item)
```

AST · строки 293–299

```
294 Вызывает vector_.push_back(std::move(item))
295 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemInserted, vector_.size() - 1)
298 Возвращает S_OK
```

<a id="sym-2002383"></a>

## base::win::Vector::RemoveAtEnd

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 301 · function

```
IFACEMETHODIMP base::win::Vector::RemoveAtEnd()
```

AST · строки 301–310

```
302 Если (vector_.empty())
303   Возвращает E_BOUNDS
305 Вызывает vector_.pop_back()
306 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemRemoved, vector_.size())
309 Возвращает S_OK
```

<a id="sym-2002384"></a>

## base::win::Vector::Clear

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 312 · function

```
IFACEMETHODIMP base::win::Vector::Clear()
```

AST · строки 312–317

```
313 Вызывает vector_.clear()
314 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_Reset, 0)
316 Возвращает S_OK
```

<a id="sym-2002385"></a>

## base::win::Vector::GetMany

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 319 · function

```
IFACEMETHODIMP base::win::Vector::GetMany(unsigned start_index,unsigned capacity,AbiT * value,unsigned * actual)
```

AST · строки 319–329

```
323 Если (start_index > vector_.size())
324   Возвращает E_BOUNDS
326 Записывает в *actual значение std::min<unsigned>(vector_.size() - start_index, capacity)
327 Возвращает internal::CopyN(std::next(vector_.begin(), start_index), *actual, value)
```

<a id="sym-2002386"></a>

## base::win::Vector::ReplaceAll

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 331 · function

```
IFACEMETHODIMP base::win::Vector::ReplaceAll(unsigned count,AbiT * value)
```

AST · строки 331–336

```
332 Вызывает vector_.assign(value, std::next(value, count))
333 Вызывает NotifyVectorChanged( ABI::Windows::Foundation::Collections::CollectionChange_Reset, 0)
335 Возвращает S_OK
```

<a id="sym-2002387"></a>

## base::win::Vector::add_VectorChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 339 · function

```
IFACEMETHODIMP base::win::Vector::add_VectorChanged(ABI::Windows::Foundation::Collections::VectorChangedEventHandler<LogicalT> * handler,EventRegistrationToken * token)
```

AST · строки 339–346

```
343 Записывает в token->value значение handler_id_++
344 Вызывает handlers_.emplace_hint(handlers_.end(), token->value, handler)
345 Возвращает S_OK
```

<a id="sym-2002388"></a>

## base::win::Vector::remove_VectorChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 348 · function

```
IFACEMETHODIMP base::win::Vector::remove_VectorChanged(EventRegistrationToken token)
```

AST · строки 348–351

```
349 Вызывает handlers_.erase(token.value)
350 Возвращает S_OK
```

<a id="sym-2002389"></a>

## base::win::Vector::NotifyVectorChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 353 · function

```
void base::win::Vector::NotifyVectorChanged(ABI::Windows::Foundation::Collections::CollectionChange change,unsigned int index)
```

AST · строки 353–364

```
356 Объявляет — auto args = Microsoft::WRL::Make<internal::VectorChangedEventArgs>(change, index);
361 Объявляет — auto handlers = handlers_;
362 Перебор — for (auto& handler : handlers)
363   Вызывает handler.second->Invoke(this, args.Get())
```

<a id="sym-2002390"></a>

## base::win::Vector::First

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 367 · function

```
IFACEMETHODIMP base::win::Vector::First(ABI::Windows::Foundation::Collections::IIterator<LogicalT> ** first)
```

AST · строки 367–380

```
370 Объявляет — Microsoft::WRL::ComPtr< ABI::Windows::Foundation::Collections::IVectorView<LogicalT>> view;
373 Объявляет — HRESULT hr = GetView(&view);
374 Если (SUCCEEDED(hr))
375   Возвращает Microsoft::WRL::Make<internal::VectorIterator<LogicalT>>(view) .CopyTo(first)
377 Иначе
378   Возвращает hr
```

<a id="sym-2002391"></a>

## base::win::Vector::vector_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 382 · function

```
const std::vector<AbiT> & base::win::Vector::vector_for_testing()
```

Границы Ctags · строки 382–382

```
382 Возвращает vector_
```

<a id="sym-2002392"></a>

## base::win::Vector::~Vector

Source/ThirdParty/WebRTC/5414/Include/base/win/vector.h, строка 385 · function

```
base::win::Vector::~Vector()
```

AST · строки 385–390

```
389 Вызывает DCHECK(handlers_.empty())
```

<a id="sym-2002393"></a>

## base::win::HandleToUint32

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 44 · function

```
uint32_t base::win::HandleToUint32(HANDLE h)
```

AST · строки 44–50

```
49 Возвращает static_cast<uint32_t>(reinterpret_cast<uintptr_t>(h))
```

<a id="sym-2002394"></a>

## base::win::Uint32ToHandle

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 52 · function

```
HANDLE base::win::Uint32ToHandle(uint32_t h)
```

AST · строки 52–55

```
53 Возвращает reinterpret_cast<HANDLE>( static_cast<uintptr_t>(static_cast<int32_t>(h)))
```

<a id="sym-2002395"></a>

## base::win::GetUserSidString

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 59 · prototype

```
BASE_EXPORT bool base::win::GetUserSidString(std::wstring * user_sid)
```

Комментарий исходника

```
Returns the string representing the current user sid. Does not modify
|user_sid| on failure.
```

<a id="sym-2002396"></a>

## base::win::UserAccountControlIsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 67 · prototype

```
BASE_EXPORT bool base::win::UserAccountControlIsEnabled()
```

Комментарий исходника

```
Returns false if user account control (UAC) has been disabled with the
EnableLUA registry flag. Returns true if user account control is enabled.
NOTE: The EnableLUA registry flag, which is ignored on Windows XP
machines, might still exist and be set to 0 (UAC disabled), in which case
this function will return false. You should therefore check this flag only
if the OS is Vista or later.
```

<a id="sym-2002397"></a>

## base::win::SetBooleanValueForPropertyStore

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 70 · prototype

```
BASE_EXPORT bool base::win::SetBooleanValueForPropertyStore(IPropertyStore * property_store,const PROPERTYKEY & property_key,bool property_bool_value)
```

Комментарий исходника

```
Sets the boolean value for a given key in given IPropertyStore.
```

<a id="sym-2002398"></a>

## base::win::SetStringValueForPropertyStore

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 76 · prototype

```
BASE_EXPORT bool base::win::SetStringValueForPropertyStore(IPropertyStore * property_store,const PROPERTYKEY & property_key,const wchar_t * property_string_value)
```

Комментарий исходника

```
Sets the string value for a given key in given IPropertyStore.
```

<a id="sym-2002399"></a>

## base::win::SetClsidForPropertyStore

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 82 · prototype

```
BASE_EXPORT bool base::win::SetClsidForPropertyStore(IPropertyStore * property_store,const PROPERTYKEY & property_key,const CLSID & property_clsid_value)
```

Комментарий исходника

```
Sets the CLSID value for a given key in a given IPropertyStore.
```

<a id="sym-2002400"></a>

## base::win::SetAppIdForPropertyStore

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 89 · prototype

```
BASE_EXPORT bool base::win::SetAppIdForPropertyStore(IPropertyStore * property_store,const wchar_t * app_id)
```

Комментарий исходника

```
Sets the application id in given IPropertyStore. The function is intended
for tagging application/chromium shortcut, browser window and jump list for
Win7.
```

<a id="sym-2002401"></a>

## base::win::AddCommandToAutoRun

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 94 · prototype

```
BASE_EXPORT bool base::win::AddCommandToAutoRun(HKEY root_key,const std::wstring & name,const std::wstring & command)
```

Комментарий исходника

```
Adds the specified |command| using the specified |name| to the AutoRun key.
|root_key| could be HKCU or HKLM or the root of any user hive.
```

<a id="sym-2002402"></a>

## base::win::RemoveCommandFromAutoRun

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 99 · prototype

```
BASE_EXPORT bool base::win::RemoveCommandFromAutoRun(HKEY root_key,const std::wstring & name)
```

Комментарий исходника

```
Removes the command specified by |name| from the AutoRun key. |root_key|
could be HKCU or HKLM or the root of any user hive.
```

<a id="sym-2002403"></a>

## base::win::ReadCommandFromAutoRun

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 104 · prototype

```
BASE_EXPORT bool base::win::ReadCommandFromAutoRun(HKEY root_key,const std::wstring & name,std::wstring * command)
```

Комментарий исходника

```
Reads the command specified by |name| from the AutoRun key. |root_key|
could be HKCU or HKLM or the root of any user hive. Used for unit-tests.
```

<a id="sym-2002404"></a>

## base::win::SetShouldCrashOnProcessDetach

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 113 · prototype

```
BASE_EXPORT void base::win::SetShouldCrashOnProcessDetach(bool crash)
```

Комментарий исходника

```
Sets whether to crash the process during exit. This is inspected by DLLMain
and used to intercept unexpected terminations of the process (via calls to
exit(), abort(), _exit(), ExitProcess()) and convert them into crashes.
Note that not all mechanisms for terminating the process are covered by
this. In particular, TerminateProcess() is not caught.
```

<a id="sym-2002405"></a>

## base::win::ShouldCrashOnProcessDetach

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 114 · prototype

```
BASE_EXPORT bool base::win::ShouldCrashOnProcessDetach()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002406"></a>

## base::win::SetAbortBehaviorForCrashReporting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 118 · prototype

```
BASE_EXPORT void base::win::SetAbortBehaviorForCrashReporting()
```

Комментарий исходника

```
Adjusts the abort behavior so that crash reports can be generated when the
process is aborted.
```

<a id="sym-2002407"></a>

## base::win::IsWindows10OrGreaterTabletMode

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 124 · prototype

```
BASE_EXPORT bool base::win::IsWindows10OrGreaterTabletMode(HWND hwnd)
```

Комментарий исходника

```
Checks whether the supplied |hwnd| is in Windows 10 tablet mode. Will return
false on versions below 10.
While tablet mode isn't officially supported in Windows 11, the function will
make an attempt to inspect other signals for tablet mode.
```

<a id="sym-2002408"></a>

## base::win::IsTabletDevice

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 134 · prototype

```
BASE_EXPORT bool base::win::IsTabletDevice(std::string * reason,HWND hwnd)
```

Комментарий исходника

```
A tablet is a device that is touch enabled and also is being used
"like a tablet". This is used by the following:
1. Metrics: To gain insight into how users use Chrome.
2. Physical keyboard presence: If a device is in tablet mode, it means
that there is no physical keyboard attached.
This function optionally sets the |reason| parameter to determine as to why
or why not a device was deemed to be a tablet.
Returns true if the user has set Windows 10 in tablet mode.
```

<a id="sym-2002409"></a>

## base::win::IsDeviceUsedAsATablet

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 147 · prototype

```
BASE_EXPORT bool base::win::IsDeviceUsedAsATablet(std::string * reason)
```

Комментарий исходника

```
Return true if the device is physically used as a tablet independently of
Windows tablet mode. It checks if the device:
- Is running Windows 8 or newer,
- Has a touch digitizer,
- Is not docked,
- Has a supported rotation sensor,
- Is not in laptop mode,
- prefers the mobile or slate power management profile (per OEM choice), and
- Is in slate mode.
This function optionally sets the |reason| parameter to determine as to why
or why not a device was deemed to be a tablet.
```

<a id="sym-2002410"></a>

## base::win::IsKeyboardPresentOnSlate

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 152 · prototype

```
BASE_EXPORT bool base::win::IsKeyboardPresentOnSlate(HWND hwnd,std::string * reason)
```

Комментарий исходника

```
A slate is a touch device that may have a keyboard attached. This function
returns true if a keyboard is attached and optionally will set the |reason|
parameter to the detection method that was used to detect the keyboard.
```

<a id="sym-2002411"></a>

## base::win::IsEnrolledToDomain

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 162 · prototype

```
BASE_EXPORT bool base::win::IsEnrolledToDomain()
```

Комментарий исходника

```
Returns true if the machine is enrolled to a domain.
```

<a id="sym-2002412"></a>

## base::win::IsJoinedToAzureAD

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 167 · prototype

```
BASE_EXPORT bool base::win::IsJoinedToAzureAD()
```

Комментарий исходника

```
Returns true if either the device is joined to Azure Active Directory (AD) or
one or more Azure AD work accounts have been added on the device. This call
trigger some I/O when loading netapi32.dll to determine the management state.
```

<a id="sym-2002413"></a>

## base::win::IsDeviceRegisteredWithManagement

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 170 · prototype

```
BASE_EXPORT bool base::win::IsDeviceRegisteredWithManagement()
```

Комментарий исходника

```
Returns true if the machine is being managed by an MDM system.
```

<a id="sym-2002414"></a>

## base::win::IsUser32AndGdi32Available

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 185 · prototype

```
BASE_EXPORT bool base::win::IsUser32AndGdi32Available()
```

Комментарий исходника

```
Returns true if the current process can make USER32 or GDI32 calls such as
CreateWindow and CreateDC. Windows 8 and above allow the kernel component
of these calls to be disabled (also known as win32k lockdown) which can
cause undefined behaviour such as crashes. This function can be used to
guard areas of code using these calls and provide a fallback path if
necessary.
Because they are not always needed (and not needed at all in processes that
have the win32k lockdown), USER32 and GDI32 are delayloaded. Attempts to
load them in those processes will cause a crash. Any code which uses USER32
or GDI32 and may run in a locked-down process MUST be guarded using this
method. Before the dlls were delayloaded, method calls into USER32 and GDI32
did not work, so adding calls to this method to guard them simply avoids
unnecessary method calls.
```

<a id="sym-2002415"></a>

## base::win::GetLoadedModulesSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 191 · prototype

```
BASE_EXPORT bool base::win::GetLoadedModulesSnapshot(HANDLE process,std::vector<HMODULE> * snapshot)
```

Комментарий исходника

```
Takes a snapshot of the modules loaded in the |process|. The returned
HMODULEs are not add-ref'd, so they should not be closed and may be
invalidated at any time (should a module be unloaded). |process| requires
the PROCESS_QUERY_INFORMATION and PROCESS_VM_READ permissions.
```

<a id="sym-2002416"></a>

## base::win::EnableFlicks

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 197 · prototype

```
BASE_EXPORT void base::win::EnableFlicks(HWND hwnd)
```

Комментарий исходника

```
Adds or removes the MICROSOFT_TABLETPENSERVICE_PROPERTY property with the
TABLET_DISABLE_FLICKS & TABLET_DISABLE_FLICKFALLBACKKEYS flags in order to
disable pen flick gestures for the given HWND.
```

<a id="sym-2002417"></a>

## base::win::DisableFlicks

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 198 · prototype

```
BASE_EXPORT void base::win::DisableFlicks(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002418"></a>

## base::win::IsProcessPerMonitorDpiAware

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 201 · prototype

```
BASE_EXPORT bool base::win::IsProcessPerMonitorDpiAware()
```

Комментарий исходника

```
Returns true if the process is per monitor DPI aware.
```

<a id="sym-2002419"></a>

## base::win::EnableHighDPISupport

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 204 · prototype

```
BASE_EXPORT void base::win::EnableHighDPISupport()
```

Комментарий исходника

```
Enable high-DPI support for the current process.
```

<a id="sym-2002420"></a>

## base::win::WStringFromGUID

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 207 · prototype

```
BASE_EXPORT std::wstring base::win::WStringFromGUID(REFGUID rguid)
```

Комментарий исходника

```
Returns a string representation of |rguid|.
```

<a id="sym-2002421"></a>

## base::win::PinUser32

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 213 · prototype

```
BASE_EXPORT bool base::win::PinUser32(NativeLibraryLoadError * error=nullptr)
```

Комментарий исходника

```
Attempts to pin user32.dll to ensure it remains loaded. If it isn't loaded
yet, the module will first be loaded and then the pin will be attempted. If
pinning is successful, returns true. If the module cannot be loaded and/or
pinned, |error| is set and the method returns false.
```

<a id="sym-2002422"></a>

## base::win::GetUser32FunctionPointer

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 220 · prototype

```
BASE_EXPORT void * base::win::GetUser32FunctionPointer(const char * function_name,NativeLibraryLoadError * error=nullptr)
```

Комментарий исходника

```
Gets a pointer to a function within user32.dll, if available. If user32.dll
cannot be loaded or the function cannot be found, this function returns
nullptr and sets |error|. Once loaded, user32.dll is pinned, and therefore
the function pointer returned by this function will never change and can be
cached.
```

<a id="sym-2002423"></a>

## base::win::GetWindowObjectName

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 225 · prototype

```
BASE_EXPORT std::wstring base::win::GetWindowObjectName(HANDLE handle)
```

Комментарий исходника

```
Returns the name of a desktop or a window station.
```

<a id="sym-2002424"></a>

## base::win::IsRunningUnderDesktopName

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 230 · prototype

```
BASE_EXPORT bool base::win::IsRunningUnderDesktopName(WStringPiece desktop_name)
```

Комментарий исходника

```
Checks if the calling thread is running under a desktop with the name
given by |desktop_name|. |desktop_name| is ASCII case insensitive (non-ASCII
characters will be compared with exact matches).
```

<a id="sym-2002425"></a>

## base::win::IsCurrentSessionRemote

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 233 · prototype

```
BASE_EXPORT bool base::win::IsCurrentSessionRemote()
```

Комментарий исходника

```
Returns true if current session is a remote session.
```

<a id="sym-2002426"></a>

## base::win::IsAppVerifierEnabled

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 239 · prototype

```
BASE_EXPORT bool base::win::IsAppVerifierEnabled(const std::wstring & process_name)
```

Комментарий исходника

```
IsAppVerifierEnabled() indicates whether a newly created process will get
Application Verifier or pageheap injected into it. Only available in
unofficial builds to prevent abuse.
```

<a id="sym-2002427"></a>

## base::win::IsAppVerifierLoaded

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 244 · prototype

```
BASE_EXPORT bool base::win::IsAppVerifierLoaded()
```

Комментарий исходника

```
IsAppVerifierLoaded() indicates whether Application Verifier is *already*
loaded into the current process.
```

<a id="sym-2002428"></a>

## base::win::ScopedDomainStateForTesting::ScopedDomainStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 250 · prototype

```
base::win::ScopedDomainStateForTesting::ScopedDomainStateForTesting(bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002429"></a>

## base::win::ScopedDomainStateForTesting::ScopedDomainStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 252 · prototype

```
base::win::ScopedDomainStateForTesting::ScopedDomainStateForTesting(const ScopedDomainStateForTesting &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002430"></a>

## base::win::ScopedDomainStateForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 253 · prototype

```
ScopedDomainStateForTesting & base::win::ScopedDomainStateForTesting::operator =(const ScopedDomainStateForTesting &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002431"></a>

## base::win::ScopedDomainStateForTesting::~ScopedDomainStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 256 · prototype

```
base::win::ScopedDomainStateForTesting::~ScopedDomainStateForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002432"></a>

## base::win::ScopedDeviceRegisteredWithManagementForTesting::ScopedDeviceRegisteredWithManagementForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 266 · prototype

```
base::win::ScopedDeviceRegisteredWithManagementForTesting::ScopedDeviceRegisteredWithManagementForTesting(bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002433"></a>

## base::win::ScopedDeviceRegisteredWithManagementForTesting::ScopedDeviceRegisteredWithManagementForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 268 · prototype

```
base::win::ScopedDeviceRegisteredWithManagementForTesting::ScopedDeviceRegisteredWithManagementForTesting(const ScopedDeviceRegisteredWithManagementForTesting &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002434"></a>

## base::win::ScopedDeviceRegisteredWithManagementForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 270 · prototype

```
ScopedDeviceRegisteredWithManagementForTesting & base::win::ScopedDeviceRegisteredWithManagementForTesting::operator =(const ScopedDeviceRegisteredWithManagementForTesting &)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002435"></a>

## base::win::ScopedDeviceRegisteredWithManagementForTesting::~ScopedDeviceRegisteredWithManagementForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 273 · prototype

```
base::win::ScopedDeviceRegisteredWithManagementForTesting::~ScopedDeviceRegisteredWithManagementForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002436"></a>

## base::win::ScopedAzureADJoinStateForTesting::ScopedAzureADJoinStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 283 · prototype

```
base::win::ScopedAzureADJoinStateForTesting::ScopedAzureADJoinStateForTesting(bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002437"></a>

## base::win::ScopedAzureADJoinStateForTesting::ScopedAzureADJoinStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 284 · prototype

```
base::win::ScopedAzureADJoinStateForTesting::ScopedAzureADJoinStateForTesting(const ScopedAzureADJoinStateForTesting &)
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002438"></a>

## base::win::ScopedAzureADJoinStateForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 286 · prototype

```
ScopedAzureADJoinStateForTesting & base::win::ScopedAzureADJoinStateForTesting::operator =(const ScopedAzureADJoinStateForTesting &)
```

Явное объявление · строки 286–286

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002439"></a>

## base::win::ScopedAzureADJoinStateForTesting::~ScopedAzureADJoinStateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/win_util.h, строка 288 · prototype

```
base::win::ScopedAzureADJoinStateForTesting::~ScopedAzureADJoinStateForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002440"></a>

## CHROME_LUID::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 152 · function

```
bool CHROME_LUID::operator ==(CHROME_LUID const & that) const
```

AST · строки 152–154

```
153 Возвращает this->LowPart == that.LowPart && this->HighPart == that.HighPart
```

<a id="sym-2002441"></a>

## CHROME_LUID::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 156 · function

```
bool CHROME_LUID::operator !=(CHROME_LUID const & that) const
```

AST · строки 156–156

```
156 Возвращает !(*this == that)
```

<a id="sym-2002442"></a>

## ReleaseSRWLockExclusive

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 279 · prototype

```
ReleaseSRWLockExclusive(_Inout_ PSRWLOCK SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002443"></a>

## TryAcquireSRWLockExclusive

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 280 · prototype

```
WINBASEAPI BOOLEAN WINAPI TryAcquireSRWLockExclusive(_Inout_ PSRWLOCK SRWLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002444"></a>

## GetMessageW

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 283 · prototype

```
WINUSERAPI BOOL WINAPI GetMessageW(_Out_ LPMSG lpMsg,_In_opt_ HWND hWnd,_In_ UINT wMsgFilterMin,_In_ UINT wMsgFilterMax)
```

Комментарий исходника

```
Needed to support protobuf's GetMessage macro magic.
```

<a id="sym-2002445"></a>

## TlsGetValue

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 289 · prototype

```
WINBASEAPI LPVOID WINAPI TlsGetValue(_In_ DWORD dwTlsIndex)
```

Комментарий исходника

```
Needed for thread_local_storage.h
```

<a id="sym-2002446"></a>

## TlsSetValue

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 291 · prototype

```
WINBASEAPI BOOL WINAPI TlsSetValue(_In_ DWORD dwTlsIndex,_In_opt_ LPVOID lpTlsValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002447"></a>

## GetLastError

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 296 · prototype

```
GetLastError(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002448"></a>

## SetLastError

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 298 · prototype

```
WINBASEAPI VOID WINAPI SetLastError(_In_ DWORD dwErrCode)
```

[Одноимённые определения макроса](macros.md#macro-1850)

<a id="sym-2002449"></a>

## TerminateProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 300 · prototype

```
WINBASEAPI BOOL WINAPI TerminateProcess(_In_ HANDLE hProcess,_In_ UINT uExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002450"></a>

## LocalFree

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 304 · prototype

```
WINBASEAPI HLOCAL WINAPI LocalFree(_In_ HLOCAL hMem)
```

Комментарий исходника

```
Support for a deleter for LocalAlloc memory.
```

<a id="sym-2002451"></a>

## ChromeToWindowsType

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 313 · function

```
WIN32_FIND_DATA * ChromeToWindowsType(CHROME_WIN32_FIND_DATA * p)
```

AST · строки 313–315

```
314 Возвращает reinterpret_cast<WIN32_FIND_DATA*>(p)
```

<a id="sym-2002452"></a>

## ChromeToWindowsType

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 317 · function

```
const WIN32_FIND_DATA * ChromeToWindowsType(const CHROME_WIN32_FIND_DATA * p)
```

AST · строки 317–320

```
319 Возвращает reinterpret_cast<const WIN32_FIND_DATA*>(p)
```

<a id="sym-2002453"></a>

## ChromeToWindowsType

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 322 · function

```
FORMATETC * ChromeToWindowsType(CHROME_FORMATETC * p)
```

AST · строки 322–324

```
323 Возвращает reinterpret_cast<FORMATETC*>(p)
```

<a id="sym-2002454"></a>

## ChromeToWindowsType

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 326 · function

```
const FORMATETC * ChromeToWindowsType(const CHROME_FORMATETC * p)
```

AST · строки 326–328

```
327 Возвращает reinterpret_cast<const FORMATETC*>(p)
```

<a id="sym-2002455"></a>

## ChromeToWindowsType

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_types.h, строка 330 · function

```
MSG * ChromeToWindowsType(CHROME_MSG * p)
```

AST · строки 330–332

```
331 Возвращает reinterpret_cast<MSG*>(p)
```

<a id="sym-2002456"></a>

## base::win::OSInfo::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 106 · prototype

```
OSInfo * base::win::OSInfo::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002457"></a>

## base::win::OSInfo::OSInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 108 · prototype

```
base::win::OSInfo::OSInfo(const OSInfo &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002458"></a>

## base::win::OSInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 109 · prototype

```
OSInfo & base::win::OSInfo::operator =(const OSInfo &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002459"></a>

## base::win::OSInfo::GetArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 113 · prototype

```
WindowsArchitecture base::win::OSInfo::GetArchitecture()
```

Комментарий исходника

```
Separate from the rest of OSInfo so it can be used during early process
initialization.
```

<a id="sym-2002460"></a>

## base::win::OSInfo::version

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 116 · function

```
const Version & base::win::OSInfo::version() const
```

Границы Ctags · строки 116–116

```
116 Возвращает version_
```

<a id="sym-2002461"></a>

## base::win::OSInfo::version_number

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 119 · function

```
const VersionNumber & base::win::OSInfo::version_number() const
```

Границы Ctags · строки 119–119

```
119 Возвращает version_number_
```

<a id="sym-2002462"></a>

## base::win::OSInfo::Kernel32Version

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 124 · prototype

```
Version base::win::OSInfo::Kernel32Version() const
```

Комментарий исходника

```
The Kernel32* set of functions return the OS version as determined by a
call to VerQueryValue() on kernel32.dll. This avoids any running App Compat
shims from manipulating the version reported.
```

<a id="sym-2002463"></a>

## base::win::OSInfo::Kernel32VersionNumber

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 125 · prototype

```
VersionNumber base::win::OSInfo::Kernel32VersionNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002464"></a>

## base::win::OSInfo::Kernel32BaseVersion

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 126 · prototype

```
base::Version base::win::OSInfo::Kernel32BaseVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002465"></a>

## base::win::OSInfo::IsWowDisabled

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 130 · prototype

```
bool base::win::OSInfo::IsWowDisabled() const
```

Комментарий исходника

```
These helper functions return information about common scenarios of
interest in regards to WOW emulation.
```

<a id="sym-2002466"></a>

## base::win::OSInfo::IsWowX86OnAMD64

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 131 · prototype

```
bool base::win::OSInfo::IsWowX86OnAMD64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002467"></a>

## base::win::OSInfo::IsWowX86OnARM64

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 132 · prototype

```
bool base::win::OSInfo::IsWowX86OnARM64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002468"></a>

## base::win::OSInfo::IsWowAMD64OnARM64

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 133 · prototype

```
bool base::win::OSInfo::IsWowAMD64OnARM64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002469"></a>

## base::win::OSInfo::IsWowX86OnOther

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 135 · prototype

```
bool base::win::OSInfo::IsWowX86OnOther() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002470"></a>

## base::win::OSInfo::version_type

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 139 · function

```
const VersionType & base::win::OSInfo::version_type() const
```

Границы Ctags · строки 139–139

```
139 Возвращает version_type_
```

<a id="sym-2002471"></a>

## base::win::OSInfo::service_pack

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 140 · function

```
const ServicePack & base::win::OSInfo::service_pack() const
```

Границы Ctags · строки 140–140

```
140 Возвращает service_pack_
```

<a id="sym-2002472"></a>

## base::win::OSInfo::service_pack_str

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 141 · function

```
const std::string & base::win::OSInfo::service_pack_str() const
```

Границы Ctags · строки 141–141

```
141 Возвращает service_pack_str_
```

<a id="sym-2002473"></a>

## base::win::OSInfo::processors

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 144 · function

```
const int & base::win::OSInfo::processors() const
```

Границы Ctags · строки 144–144

```
144 Возвращает processors_
```

<a id="sym-2002474"></a>

## base::win::OSInfo::allocation_granularity

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 148 · function

```
const size_t & base::win::OSInfo::allocation_granularity() const
```

Границы Ctags · строки 148–150

```
149 Возвращает allocation_granularity_
```

<a id="sym-2002475"></a>

## base::win::OSInfo::processor_model_name

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 153 · prototype

```
std::string base::win::OSInfo::processor_model_name()
```

Комментарий исходника

```
Processor name as read from registry.
```

<a id="sym-2002476"></a>

## base::win::OSInfo::release_id

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 156 · function

```
const std::string & base::win::OSInfo::release_id() const
```

Границы Ctags · строки 156–156

```
156 Возвращает release_id_
```

<a id="sym-2002477"></a>

## base::win::OSInfo::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 160 · prototype

```
base::win::OSInfo::FRIEND_TEST_ALL_PREFIXES(OSInfo,MajorMinorBuildToVersion)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2002478"></a>

## base::win::OSInfo::GetInstanceStorage

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 183 · prototype

```
OSInfo ** base::win::OSInfo::GetInstanceStorage()
```

Комментарий исходника

```
This is separate from GetInstance() so that ScopedOSInfoOverride
can override it in tests.
```

<a id="sym-2002479"></a>

## base::win::OSInfo::OSInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 185 · prototype

```
base::win::OSInfo::OSInfo(const _OSVERSIONINFOEXW & version_info,const _SYSTEM_INFO & system_info,DWORD os_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002480"></a>

## base::win::OSInfo::~OSInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 188 · prototype

```
base::win::OSInfo::~OSInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002481"></a>

## base::win::OSInfo::MajorMinorBuildToVersion

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 191 · prototype

```
Version base::win::OSInfo::MajorMinorBuildToVersion(uint32_t major,uint32_t minor,uint32_t build)
```

Комментарий исходника

```
Returns a Version value for a given OS version tuple.
```

<a id="sym-2002482"></a>

## base::win::OSInfo::GetWowProcessMachineArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 196 · prototype

```
WowProcessMachine base::win::OSInfo::GetWowProcessMachineArchitecture(const int process_machine)
```

Комментарий исходника

```
Returns the architecture of the process machine within the WOW emulator.
```

<a id="sym-2002483"></a>

## base::win::OSInfo::GetWowNativeMachineArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 200 · prototype

```
WowNativeMachine base::win::OSInfo::GetWowNativeMachineArchitecture(const int native_machine)
```

Комментарий исходника

```
Returns the architecture of the native (host) machine using the WOW
emulator.
```

<a id="sym-2002484"></a>

## base::win::OSInfo::InitializeWowStatusValuesFromLegacyApi

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 202 · prototype

```
void base::win::OSInfo::InitializeWowStatusValuesFromLegacyApi(HANDLE process_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002485"></a>

## base::win::OSInfo::InitializeWowStatusValuesForProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 204 · prototype

```
void base::win::OSInfo::InitializeWowStatusValuesForProcess(HANDLE process_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002486"></a>

## base::win::GetVersion

Source/ThirdParty/WebRTC/5414/Include/base/win/windows_version.h, строка 234 · prototype

```
BASE_EXPORT Version base::win::GetVersion()
```

Комментарий исходника

```
Because this is by far the most commonly-requested value from the above
singleton, we add a global-scope accessor here as syntactic sugar.
```

<a id="sym-2002487"></a>

## base::win::internal::CopyTo

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 77 · function

```
HRESULT base::win::internal::CopyTo(const T & value,T * ptr)
```

AST · строки 77–80

```
78 Записывает в *ptr значение value
79 Возвращает S_OK
```

<a id="sym-2002488"></a>

## base::win::internal::CopyTo

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 83 · function

```
HRESULT base::win::internal::CopyTo(const Microsoft::WRL::ComPtr<T> & value,T ** ptr)
```

Возвращает результат value.CopyTo с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает value.CopyTo(ptr)
```

<a id="sym-2002489"></a>

## base::win::internal::CopyTo

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 88 · function

```
HRESULT base::win::internal::CopyTo(const absl::optional<T> & value,T * ptr)
```

AST · строки 88–91

```
89 Записывает в *ptr значение *value
90 Возвращает S_OK
```

<a id="sym-2002490"></a>

## base::win::internal::CopyN

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 94 · function

```
HRESULT base::win::internal::CopyN(typename std::vector<T>::const_iterator first,unsigned count,T * result)
```

AST · строки 94–99

```
97 Вызывает std::copy_n(first, count, result)
98 Возвращает S_OK
```

<a id="sym-2002491"></a>

## base::win::internal::CopyN

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 102 · function

```
HRESULT base::win::internal::CopyN(typename std::vector<Microsoft::WRL::ComPtr<T>>::const_iterator first,unsigned count,T ** result)
```

AST · строки 102–109

```
106 Цикл — for (unsigned i = 0; i < count; ++i)
107   Вызывает CopyTo(*first++, result++)
108 Возвращает S_OK
```

<a id="sym-2002492"></a>

## base::win::internal::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 111 · function

```
bool base::win::internal::IsEqual(const HSTRING & lhs,const HSTRING & rhs)
```

AST · строки 111–116

```
112 Объявляет — INT32 result;
113 Объявляет — HRESULT hr = HStringCompare(lhs, rhs, &result);
114 Вызывает DCHECK(SUCCEEDED(hr))
115 Возвращает result == 0
```

<a id="sym-2002493"></a>

## base::win::internal::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 119 · function

```
bool base::win::internal::IsEqual(const T & lhs,const T & rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 119–121

```
120 Возвращает lhs == rhs
```

<a id="sym-2002494"></a>

## base::win::internal::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 124 · function

```
bool base::win::internal::IsEqual(const Microsoft::WRL::ComPtr<T> & com_ptr,const T * ptr)
```

AST · строки 124–126

```
125 Возвращает com_ptr.Get() == ptr
```

<a id="sym-2002495"></a>

## base::win::internal::Less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 129 · function

```
bool base::win::internal::Less::operator ()(const HSTRING & lhs,const HSTRING & rhs) const
```

AST · строки 129–134

```
130 Объявляет — INT32 result;
131 Объявляет — HRESULT hr = HStringCompare(lhs, rhs, &result);
132 Вызывает DCHECK(SUCCEEDED(hr))
133 Возвращает result < 0
```

<a id="sym-2002496"></a>

## base::win::internal::Less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 137 · function

```
bool base::win::internal::Less::operator ()(const Microsoft::WRL::ComPtr<T> & com_ptr,const T * ptr) const
```

AST · строки 137–140

```
139 Возвращает com_ptr.Get() < ptr
```

<a id="sym-2002497"></a>

## base::win::internal::Less::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_foundation_helpers.h, строка 143 · function

```
bool base::win::internal::Less::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 143–145

```
144 Возвращает lhs < rhs
```

<a id="sym-2002498"></a>

## base::win::GetPointerToBufferData

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_storage_util.h, строка 20 · prototype

```
BASE_EXPORT HRESULT base::win::GetPointerToBufferData(ABI::Windows::Storage::Streams::IBuffer * buffer,uint8_t ** out,UINT32 * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002499"></a>

## base::win::CreateIBufferFromData

Source/ThirdParty/WebRTC/5414/Include/base/win/winrt_storage_util.h, строка 26 · prototype

```
BASE_EXPORT HRESULT base::win::CreateIBufferFromData(const uint8_t * data,UINT32 length,Microsoft::WRL::ComPtr<ABI::Windows::Storage::Streams::IBuffer> * buffer)
```

Комментарий исходника

```
Creates stream |buffer| from |data| that represents a array of bytes
and the |length| of bytes.
```

<a id="sym-2002500"></a>

## base::win::RunWmiQuery

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 55 · prototype

```
BASE_EXPORT absl::optional<WmiError> base::win::RunWmiQuery(const std::wstring & server_name,const std::wstring & query,Microsoft::WRL::ComPtr<IEnumWbemClassObject> * enumerator)
```

Комментарий исходника

```
Connects to a server named `server_name` on the local computer through COM
and run the given WQL `query`. Sets `enumerator` with the values returned by
that `query`. Will return a WmiError value if an error occurs, else returns
absl::nullopt.
```

<a id="sym-2002501"></a>

## base::win::CreateLocalWmiConnection

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 66 · prototype

```
BASE_EXPORT bool base::win::CreateLocalWmiConnection(bool set_blanket,Microsoft::WRL::ComPtr<IWbemServices> * wmi_services)
```

Комментарий исходника

```
Creates an instance of the WMI service connected to the local computer and
returns its COM interface. If |set_blanket| is set to true, the basic COM
security blanket is applied to the returned interface. This is almost
always desirable unless you set the parameter to false and apply a custom
COM security blanket.
Returns true if succeeded and |wmi_services|: the pointer to the service.
```

<a id="sym-2002502"></a>

## base::win::CreateWmiConnection

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 76 · prototype

```
BASE_EXPORT Microsoft::WRL::ComPtr<IWbemServices> base::win::CreateWmiConnection(bool set_blanket,const std::wstring & resource)
```

Комментарий исходника

```
Creates an instance of the WMI service connected to the resource and
returns its COM interface. If |set_blanket| is set to true, the basic COM
security blanket is applied to the returned interface. This is almost
always desirable unless you set the parameter to false and apply a custom
COM security blanket.
Returns a valid ComPtr<IWbemServices> on success, nullptr on failure.
```

<a id="sym-2002503"></a>

## base::win::CreateWmiClassMethodObject

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 85 · prototype

```
BASE_EXPORT bool base::win::CreateWmiClassMethodObject(IWbemServices * wmi_services,WStringPiece class_name,WStringPiece method_name,Microsoft::WRL::ComPtr<IWbemClassObject> * class_instance)
```

Комментарий исходника

```
Creates a WMI method using from a WMI class named |class_name| that
contains a method named |method_name|. Only WMI classes that are CIM
classes can be created using this function.
Returns true if succeeded and |class_instance| returns a pointer to the
WMI method that you can fill with parameter values using SetParameter.
```

<a id="sym-2002504"></a>

## base::win::WmiLaunchProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 101 · prototype

```
BASE_EXPORT bool base::win::WmiLaunchProcess(const std::wstring & command_line,int * process_id)
```

Комментарий исходника

```
Creates a new process from |command_line|. The advantage over CreateProcess
is that it allows you to always break out from a Job object that the caller
is attached to even if the Job object flags prevent that.
Returns true and the process id in process_id if the process is launched
successful. False otherwise.
Note that a fully qualified path must be specified in most cases unless
the program is not in the search path of winmgmt.exe.
Processes created this way are children of wmiprvse.exe and run with the
caller credentials.
More info: http://msdn2.microsoft.com/en-us/library/aa394372(VS.85).aspx
```

<a id="sym-2002505"></a>

## base::win::WmiComputerSystemInfo::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 113 · prototype

```
WmiComputerSystemInfo base::win::WmiComputerSystemInfo::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002506"></a>

## base::win::WmiComputerSystemInfo::serial_number

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 115 · function

```
const std::wstring & base::win::WmiComputerSystemInfo::serial_number() const
```

Границы Ctags · строки 115–115

```
115 Возвращает serial_number_
```

<a id="sym-2002507"></a>

## base::win::WmiComputerSystemInfo::PopulateSerialNumber

Source/ThirdParty/WebRTC/5414/Include/base/win/wmi.h, строка 118 · prototype

```
void base::win::WmiComputerSystemInfo::PopulateSerialNumber(const Microsoft::WRL::ComPtr<IEnumWbemClassObject> & enumerator_bios)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002508"></a>

## base::win::SetWinProcExceptionFilter

Source/ThirdParty/WebRTC/5414/Include/base/win/wrapped_window_proc.h, строка 31 · prototype

```
BASE_EXPORT WinProcExceptionFilter base::win::SetWinProcExceptionFilter(WinProcExceptionFilter filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002509"></a>

## base::win::CallExceptionFilter

Source/ThirdParty/WebRTC/5414/Include/base/win/wrapped_window_proc.h, строка 34 · prototype

```
BASE_EXPORT int base::win::CallExceptionFilter(EXCEPTION_POINTERS * info)
```

Комментарий исходника

```
Calls the registered exception filter.
```

<a id="sym-2002510"></a>

## base::win::InitializeWindowClass

Source/ThirdParty/WebRTC/5414/Include/base/win/wrapped_window_proc.h, строка 39 · prototype

```
BASE_EXPORT void base::win::InitializeWindowClass(const wchar_t * class_name,WNDPROC window_proc,UINT style,int class_extra,int window_extra,HCURSOR cursor,HBRUSH background,const wchar_t * menu_name,HICON large_icon,HICON small_icon,WNDCLASSEX * class_out)
```

Комментарий исходника

```
Initializes the WNDCLASSEX structure |*class_out| to be passed to
RegisterClassEx() making sure that it is associated with the module
containing the window procedure.
```

<a id="sym-2002511"></a>

## base::win::WrappedWindowProc

Source/ThirdParty/WebRTC/5414/Include/base/win/wrapped_window_proc.h, строка 71 · function

```
LRESULT CALLBACK base::win::WrappedWindowProc(HWND hwnd,UINT message,WPARAM wparam,LPARAM lparam)
```

AST · строки 71–78

```
72 Объявляет — LRESULT rv = 0;
73 Операция — __try { rv = proc(hwnd, message, wparam, lparam); } __except (CallExceptionFilter(GetExceptionInformation())) { }
77 Возвращает rv
```

<a id="sym-2002512"></a>

## add_two_numbers

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/bindgen_test/lib.h, строка 39 · prototype

```
COMPONENT_EXPORT uint32_t add_two_numbers(uint32_t a,uint32_t b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002513"></a>

## bilingual_math

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_mixed_component/component.h, строка 37 · prototype

```
COMPONENT_EXPORT uint32_t bilingual_math(uint32_t a,uint32_t b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002514"></a>

## bilingual_string

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_mixed_component/component.h, строка 38 · prototype

```
COMPONENT_EXPORT std::string bilingual_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002515"></a>

## get_a_string_from_cpp

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_mixed_component/component.h, строка 41 · prototype

```
rust::String get_a_string_from_cpp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002516"></a>

## cpp_addition

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_mixed_shared_library/test_mixed_shared_library.h, строка 12 · prototype

```
CustomIntType cpp_addition(uint32_t a,uint32_t b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002517"></a>

## cpp_addition

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_mixed_static_library/test_mixed_static_library.h, строка 12 · prototype

```
CustomIntType cpp_addition(uint32_t a,uint32_t b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002518"></a>

## MultiplyViaCc

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_rs_bindings_from_cc/self_contained_target_header1.h, строка 8 · function

```
int MultiplyViaCc(int x,int y)
```

AST · строки 8–10

```
9 Возвращает x * y
```

<a id="sym-2002519"></a>

## AddViaCc

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_rs_bindings_from_cc/self_contained_target_header2.h, строка 8 · prototype

```
int AddViaCc(int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002520"></a>

## CreateCcPodStructFromValue

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_rs_bindings_from_cc/target_depending_on_another.h, строка 10 · function

```
CcPodStruct CreateCcPodStructFromValue(int x)
```

AST · строки 10–12

```
11 Возвращает CcPodStruct{.value = x}
```

<a id="sym-2002521"></a>

## do_something_in_sandbox_or_memory_safe_language

Source/ThirdParty/WebRTC/5414/Include/build/rust/tests/test_variable_static_library/test_variable_static_library.h, строка 10 · prototype

```
void do_something_in_sandbox_or_memory_safe_language(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002522"></a>

## webrtc::AdaptationConstraint::~AdaptationConstraint

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/adaptation_constraint.h, строка 26 · prototype

```
webrtc::AdaptationConstraint::~AdaptationConstraint()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002523"></a>

## webrtc::AdaptationConstraint::Name

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/adaptation_constraint.h, строка 28 · prototype

```
std::string webrtc::AdaptationConstraint::Name() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002524"></a>

## webrtc::AdaptationConstraint::IsAdaptationUpAllowed

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/adaptation_constraint.h, строка 33 · prototype

```
bool webrtc::AdaptationConstraint::IsAdaptationUpAllowed(const VideoStreamInputState & input_state,const VideoSourceRestrictions & restrictions_before,const VideoSourceRestrictions & restrictions_after) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002525"></a>

## webrtc::BroadcastResourceListener::BroadcastResourceListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 38 · prototype

```
webrtc::BroadcastResourceListener::BroadcastResourceListener(rtc::scoped_refptr<Resource> source_resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002526"></a>

## webrtc::BroadcastResourceListener::SourceResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 42 · prototype

```
rtc::scoped_refptr<Resource> webrtc::BroadcastResourceListener::SourceResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002527"></a>

## webrtc::BroadcastResourceListener::StartListening

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 43 · prototype

```
void webrtc::BroadcastResourceListener::StartListening()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002528"></a>

## webrtc::BroadcastResourceListener::StopListening

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 44 · prototype

```
void webrtc::BroadcastResourceListener::StopListening()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002529"></a>

## webrtc::BroadcastResourceListener::CreateAdapterResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 48 · prototype

```
rtc::scoped_refptr<Resource> webrtc::BroadcastResourceListener::CreateAdapterResource()
```

Комментарий исходника

```
Creates a Resource that redirects any resource usage measurements that
BroadcastResourceListener receives to its listener.
```

<a id="sym-2002530"></a>

## webrtc::BroadcastResourceListener::RemoveAdapterResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 53 · prototype

```
void webrtc::BroadcastResourceListener::RemoveAdapterResource(rtc::scoped_refptr<Resource> resource)
```

Комментарий исходника

```
Unregister the adapter from the BroadcastResourceListener; it will no
longer receive resource usage measurement and will no longer be referenced.
Use this to prevent memory leaks of old adapters.
```

<a id="sym-2002531"></a>

## webrtc::BroadcastResourceListener::GetAdapterResources

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 54 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::BroadcastResourceListener::GetAdapterResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002532"></a>

## webrtc::BroadcastResourceListener::OnResourceUsageStateMeasured

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 57 · prototype

```
void webrtc::BroadcastResourceListener::OnResourceUsageStateMeasured(rtc::scoped_refptr<Resource> resource,ResourceUsageState usage_state)
```

Комментарий исходника

```
ResourceListener implementation.
```

<a id="sym-2002533"></a>

## webrtc::BroadcastResourceListener::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 66 · prototype

```
bool is_listening_ webrtc::BroadcastResourceListener::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002534"></a>

## webrtc::BroadcastResourceListener::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/broadcast_resource_listener.h, строка 70 · prototype

```
std::vector<rtc::scoped_refptr<AdapterResource>> adapters_ webrtc::BroadcastResourceListener::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002535"></a>

## webrtc::DegradationPreferenceProvider::~DegradationPreferenceProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/degradation_preference_provider.h, строка 20 · prototype

```
webrtc::DegradationPreferenceProvider::~DegradationPreferenceProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002536"></a>

## webrtc::DegradationPreferenceProvider::degradation_preference

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/degradation_preference_provider.h, строка 22 · prototype

```
DegradationPreference webrtc::DegradationPreferenceProvider::degradation_preference() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002537"></a>

## webrtc::EncoderSettings::EncoderSettings

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 24 · prototype

```
webrtc::EncoderSettings::EncoderSettings(VideoEncoder::EncoderInfo encoder_info,VideoEncoderConfig encoder_config,VideoCodec video_codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002538"></a>

## webrtc::EncoderSettings::EncoderSettings

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 27 · prototype

```
webrtc::EncoderSettings::EncoderSettings(const EncoderSettings & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002539"></a>

## webrtc::EncoderSettings::operator =

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 28 · prototype

```
EncoderSettings & webrtc::EncoderSettings::operator =(const EncoderSettings & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002540"></a>

## webrtc::EncoderSettings::encoder_info

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 31 · prototype

```
const VideoEncoder::EncoderInfo & webrtc::EncoderSettings::encoder_info() const
```

Комментарий исходника

```
Encoder capabilities, implementation info, etc.
```

<a id="sym-2002541"></a>

## webrtc::EncoderSettings::encoder_config

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 33 · prototype

```
const VideoEncoderConfig & webrtc::EncoderSettings::encoder_config() const
```

Комментарий исходника

```
Configuration parameters, ultimately coming from the API and negotiation.
```

<a id="sym-2002542"></a>

## webrtc::EncoderSettings::video_codec

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 35 · prototype

```
const VideoCodec & webrtc::EncoderSettings::video_codec() const
```

Комментарий исходника

```
Lower level config, heavily based on the VideoEncoderConfig.
```

<a id="sym-2002543"></a>

## webrtc::GetVideoCodecTypeOrGeneric

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/encoder_settings.h, строка 43 · prototype

```
VideoCodecType webrtc::GetVideoCodecTypeOrGeneric(const absl::optional<EncoderSettings> & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002544"></a>

## webrtc::ResourceAdaptationProcessor::ResourceAdaptationProcessor

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 58 · prototype

```
webrtc::ResourceAdaptationProcessor::ResourceAdaptationProcessor(VideoStreamAdapter * video_stream_adapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002545"></a>

## webrtc::ResourceAdaptationProcessor::AddResourceLimitationsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 63 · prototype

```
void webrtc::ResourceAdaptationProcessor::AddResourceLimitationsListener(ResourceLimitationsListener * limitations_listener)
```

Комментарий исходника

```
ResourceAdaptationProcessorInterface implementation.
```

<a id="sym-2002546"></a>

## webrtc::ResourceAdaptationProcessor::RemoveResourceLimitationsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 65 · prototype

```
void webrtc::ResourceAdaptationProcessor::RemoveResourceLimitationsListener(ResourceLimitationsListener * limitations_listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002547"></a>

## webrtc::ResourceAdaptationProcessor::AddResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 67 · prototype

```
void webrtc::ResourceAdaptationProcessor::AddResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002548"></a>

## webrtc::ResourceAdaptationProcessor::GetResources

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 68 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::ResourceAdaptationProcessor::GetResources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002549"></a>

## webrtc::ResourceAdaptationProcessor::RemoveResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 69 · prototype

```
void webrtc::ResourceAdaptationProcessor::RemoveResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002550"></a>

## webrtc::ResourceAdaptationProcessor::OnResourceUsageStateMeasured

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 73 · prototype

```
void webrtc::ResourceAdaptationProcessor::OnResourceUsageStateMeasured(rtc::scoped_refptr<Resource> resource,ResourceUsageState usage_state)
```

Комментарий исходника

```
ResourceListener implementation.
Triggers OnResourceUnderuse() or OnResourceOveruse().
```

<a id="sym-2002551"></a>

## webrtc::ResourceAdaptationProcessor::OnVideoSourceRestrictionsUpdated

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 77 · prototype

```
void webrtc::ResourceAdaptationProcessor::OnVideoSourceRestrictionsUpdated(VideoSourceRestrictions restrictions,const VideoAdaptationCounters & adaptation_counters,rtc::scoped_refptr<Resource> reason,const VideoSourceRestrictions & unfiltered_restrictions)
```

Комментарий исходника

```
VideoSourceRestrictionsListener implementation.
```

<a id="sym-2002552"></a>

## webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::ResourceListenerDelegate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 90 · prototype

```
webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::ResourceListenerDelegate(ResourceAdaptationProcessor * processor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002553"></a>

## webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::OnProcessorDestroyed

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 92 · prototype

```
void webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::OnProcessorDestroyed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002554"></a>

## webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::OnResourceUsageStateMeasured

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 95 · prototype

```
void webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::OnResourceUsageStateMeasured(rtc::scoped_refptr<Resource> resource,ResourceUsageState usage_state)
```

Комментарий исходника

```
ResourceListener implementation.
```

<a id="sym-2002555"></a>

## webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 100 · prototype

```
ResourceAdaptationProcessor * processor_ webrtc::ResourceAdaptationProcessor::ResourceListenerDelegate::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002556"></a>

## webrtc::ResourceAdaptationProcessor::MitigationResultAndLogMessage::MitigationResultAndLogMessage

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 111 · prototype

```
webrtc::ResourceAdaptationProcessor::MitigationResultAndLogMessage::MitigationResultAndLogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002557"></a>

## webrtc::ResourceAdaptationProcessor::MitigationResultAndLogMessage::MitigationResultAndLogMessage

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 112 · prototype

```
webrtc::ResourceAdaptationProcessor::MitigationResultAndLogMessage::MitigationResultAndLogMessage(MitigationResult result,absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002558"></a>

## webrtc::ResourceAdaptationProcessor::OnResourceUnderuse

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 121 · prototype

```
MitigationResultAndLogMessage webrtc::ResourceAdaptationProcessor::OnResourceUnderuse(rtc::scoped_refptr<Resource> reason_resource)
```

Комментарий исходника

```
Performs the adaptation by getting the next target, applying it and
informing listeners of the new VideoSourceRestriction and adaptation
counters.
```

<a id="sym-2002559"></a>

## webrtc::ResourceAdaptationProcessor::OnResourceOveruse

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 123 · prototype

```
MitigationResultAndLogMessage webrtc::ResourceAdaptationProcessor::OnResourceOveruse(rtc::scoped_refptr<Resource> reason_resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002560"></a>

## webrtc::ResourceAdaptationProcessor::UpdateResourceLimitations

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 126 · prototype

```
void webrtc::ResourceAdaptationProcessor::UpdateResourceLimitations(rtc::scoped_refptr<Resource> reason_resource,const VideoSourceRestrictions & restrictions,const VideoAdaptationCounters & counters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002561"></a>

## webrtc::ResourceAdaptationProcessor::FindMostLimitedResources

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 138 · prototype

```
std::pair<std::vector<rtc::scoped_refptr<Resource>>,VideoStreamAdapter::RestrictionsWithCounters> webrtc::ResourceAdaptationProcessor::FindMostLimitedResources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002562"></a>

## webrtc::ResourceAdaptationProcessor::RemoveLimitationsImposedByResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 140 · prototype

```
void webrtc::ResourceAdaptationProcessor::RemoveLimitationsImposedByResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002563"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 148 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> resources_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(resources_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002564"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 150 · prototype

```
std::vector<ResourceLimitationsListener * > resource_limitations_listeners_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002565"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 154 · prototype

```
std::map<rtc::scoped_refptr<Resource>,VideoStreamAdapter::RestrictionsWithCounters> adaptation_limits_by_resources_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002566"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 156 · prototype

```
VideoStreamAdapter * const stream_adapter_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Responsible for generating and applying possible adaptations.
```

<a id="sym-2002567"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 158 · prototype

```
VideoSourceRestrictions last_reported_source_restrictions_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002568"></a>

## webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor.h, строка 162 · prototype

```
std::map<Resource *,MitigationResult> previous_mitigation_results_ webrtc::ResourceAdaptationProcessor::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002569"></a>

## webrtc::ResourceLimitationsListener::~ResourceLimitationsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 32 · prototype

```
webrtc::ResourceLimitationsListener::~ResourceLimitationsListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002570"></a>

## webrtc::ResourceLimitationsListener::OnResourceLimitationChanged

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 36 · prototype

```
void webrtc::ResourceLimitationsListener::OnResourceLimitationChanged(rtc::scoped_refptr<Resource> resource,const std::map<rtc::scoped_refptr<Resource>,VideoAdaptationCounters> & resource_limitations)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002571"></a>

## webrtc::ResourceAdaptationProcessorInterface::~ResourceAdaptationProcessorInterface

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 48 · prototype

```
webrtc::ResourceAdaptationProcessorInterface::~ResourceAdaptationProcessorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002572"></a>

## webrtc::ResourceAdaptationProcessorInterface::AddResourceLimitationsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 50 · prototype

```
void webrtc::ResourceAdaptationProcessorInterface::AddResourceLimitationsListener(ResourceLimitationsListener * limitations_listener)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002573"></a>

## webrtc::ResourceAdaptationProcessorInterface::RemoveResourceLimitationsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 52 · prototype

```
void webrtc::ResourceAdaptationProcessorInterface::RemoveResourceLimitationsListener(ResourceLimitationsListener * limitations_listener)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002574"></a>

## webrtc::ResourceAdaptationProcessorInterface::AddResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 60 · prototype

```
void webrtc::ResourceAdaptationProcessorInterface::AddResource(rtc::scoped_refptr<Resource> resource)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002575"></a>

## webrtc::ResourceAdaptationProcessorInterface::GetResources

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 61 · prototype

```
std::vector<rtc::scoped_refptr<Resource>> webrtc::ResourceAdaptationProcessorInterface::GetResources() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002576"></a>

## webrtc::ResourceAdaptationProcessorInterface::RemoveResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/resource_adaptation_processor_interface.h, строка 62 · prototype

```
void webrtc::ResourceAdaptationProcessorInterface::RemoveResource(rtc::scoped_refptr<Resource> resource)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002577"></a>

## webrtc::FakeAdaptationConstraint::FakeAdaptationConstraint

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_adaptation_constraint.h, строка 23 · prototype

```
webrtc::FakeAdaptationConstraint::FakeAdaptationConstraint(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002578"></a>

## webrtc::FakeAdaptationConstraint::set_is_adaptation_up_allowed

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_adaptation_constraint.h, строка 26 · prototype

```
void webrtc::FakeAdaptationConstraint::set_is_adaptation_up_allowed(bool is_adaptation_up_allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002579"></a>

## webrtc::FakeAdaptationConstraint::Name

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_adaptation_constraint.h, строка 29 · prototype

```
std::string webrtc::FakeAdaptationConstraint::Name() const
```

Комментарий исходника

```
AdaptationConstraint implementation.
```

<a id="sym-2002580"></a>

## webrtc::FakeAdaptationConstraint::IsAdaptationUpAllowed

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_adaptation_constraint.h, строка 30 · prototype

```
bool webrtc::FakeAdaptationConstraint::IsAdaptationUpAllowed(const VideoStreamInputState & input_state,const VideoSourceRestrictions & restrictions_before,const VideoSourceRestrictions & restrictions_after) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002581"></a>

## webrtc::FakeFrameRateProvider::FakeFrameRateProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_frame_rate_provider.h, строка 63 · prototype

```
webrtc::FakeFrameRateProvider::FakeFrameRateProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002582"></a>

## webrtc::FakeFrameRateProvider::set_fps

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_frame_rate_provider.h, строка 64 · prototype

```
void webrtc::FakeFrameRateProvider::set_fps(int fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002583"></a>

## webrtc::FakeResource::Create

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_resource.h, строка 27 · prototype

```
rtc::scoped_refptr<FakeResource> webrtc::FakeResource::Create(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002584"></a>

## webrtc::FakeResource::FakeResource

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_resource.h, строка 29 · prototype

```
webrtc::FakeResource::FakeResource(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002585"></a>

## webrtc::FakeResource::SetUsageState

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_resource.h, строка 32 · prototype

```
void webrtc::FakeResource::SetUsageState(ResourceUsageState usage_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002586"></a>

## webrtc::FakeResource::Name

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_resource.h, строка 35 · prototype

```
std::string webrtc::FakeResource::Name() const
```

Комментарий исходника

```
Resource implementation.
```

<a id="sym-2002587"></a>

## webrtc::FakeResource::SetResourceListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_resource.h, строка 36 · prototype

```
void webrtc::FakeResource::SetResourceListener(ResourceListener * listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002588"></a>

## webrtc::FakeVideoStreamInputStateProvider::FakeVideoStreamInputStateProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_video_stream_input_state_provider.h, строка 20 · prototype

```
webrtc::FakeVideoStreamInputStateProvider::FakeVideoStreamInputStateProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002589"></a>

## webrtc::FakeVideoStreamInputStateProvider::~FakeVideoStreamInputStateProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_video_stream_input_state_provider.h, строка 21 · prototype

```
webrtc::FakeVideoStreamInputStateProvider::~FakeVideoStreamInputStateProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002590"></a>

## webrtc::FakeVideoStreamInputStateProvider::SetInputState

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_video_stream_input_state_provider.h, строка 23 · prototype

```
void webrtc::FakeVideoStreamInputStateProvider::SetInputState(int input_pixels,int input_fps,int min_pixels_per_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002591"></a>

## webrtc::FakeVideoStreamInputStateProvider::InputState

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/test/fake_video_stream_input_state_provider.h, строка 24 · prototype

```
VideoStreamInputState webrtc::FakeVideoStreamInputStateProvider::InputState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002592"></a>

## webrtc::VideoSourceRestrictions::VideoSourceRestrictions

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 26 · prototype

```
webrtc::VideoSourceRestrictions::VideoSourceRestrictions()
```

Комментарий исходника

```
Constructs without any restrictions.
```

<a id="sym-2002593"></a>

## webrtc::VideoSourceRestrictions::VideoSourceRestrictions

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 29 · prototype

```
webrtc::VideoSourceRestrictions::VideoSourceRestrictions(absl::optional<size_t> max_pixels_per_frame,absl::optional<size_t> target_pixels_per_frame,absl::optional<double> max_frame_rate)
```

Комментарий исходника

```
All values must be positive or nullopt.
TODO(hbos): Support expressing "disable this stream"?
```

<a id="sym-2002594"></a>

## webrtc::VideoSourceRestrictions::operator ==

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 33 · function

```
bool webrtc::VideoSourceRestrictions::operator ==(const VideoSourceRestrictions & rhs) const
```

AST · строки 33–37

```
34 Возвращает max_pixels_per_frame_ == rhs.max_pixels_per_frame_ && target_pixels_per_frame_ == rhs.target_pixels_per_frame_ && max_frame_rate_ == rhs.max_frame_rate_
```

<a id="sym-2002595"></a>

## webrtc::VideoSourceRestrictions::operator !=

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 38 · function

```
bool webrtc::VideoSourceRestrictions::operator !=(const VideoSourceRestrictions & rhs) const
```

AST · строки 38–40

```
39 Возвращает !(*this == rhs)
```

<a id="sym-2002596"></a>

## webrtc::VideoSourceRestrictions::ToString

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 42 · prototype

```
std::string webrtc::VideoSourceRestrictions::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002597"></a>

## webrtc::VideoSourceRestrictions::max_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 46 · prototype

```
const absl::optional<size_t> & webrtc::VideoSourceRestrictions::max_pixels_per_frame() const
```

Комментарий исходника

```
The source must produce a resolution less than or equal to
max_pixels_per_frame().
```

<a id="sym-2002598"></a>

## webrtc::VideoSourceRestrictions::target_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 55 · prototype

```
const absl::optional<size_t> & webrtc::VideoSourceRestrictions::target_pixels_per_frame() const
```

Комментарий исходника

```
The source should produce a resolution as close to the
target_pixels_per_frame() as possible, provided this does not exceed
max_pixels_per_frame().
The actual pixel count selected depends on the capabilities of the source.
TODO(hbos): Clarify how "target" is used. One possible implementation: open
the camera in the smallest resolution that is greater than or equal to the
target and scale it down to the target if it is greater. Is this an
accurate description of what this does today, or do we do something else?
```

<a id="sym-2002599"></a>

## webrtc::VideoSourceRestrictions::max_frame_rate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 56 · prototype

```
const absl::optional<double> & webrtc::VideoSourceRestrictions::max_frame_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002600"></a>

## webrtc::VideoSourceRestrictions::set_max_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 58 · prototype

```
void webrtc::VideoSourceRestrictions::set_max_pixels_per_frame(absl::optional<size_t> max_pixels_per_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002601"></a>

## webrtc::VideoSourceRestrictions::set_target_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 59 · prototype

```
void webrtc::VideoSourceRestrictions::set_target_pixels_per_frame(absl::optional<size_t> target_pixels_per_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002602"></a>

## webrtc::VideoSourceRestrictions::set_max_frame_rate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 61 · prototype

```
void webrtc::VideoSourceRestrictions::set_max_frame_rate(absl::optional<double> max_frame_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002603"></a>

## webrtc::VideoSourceRestrictions::UpdateMin

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 64 · prototype

```
void webrtc::VideoSourceRestrictions::UpdateMin(const VideoSourceRestrictions & other)
```

Комментарий исходника

```
Update `this` with min(`this`, `other`).
```

<a id="sym-2002604"></a>

## webrtc::DidRestrictionsIncrease

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 74 · prototype

```
bool webrtc::DidRestrictionsIncrease(VideoSourceRestrictions before,VideoSourceRestrictions after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002605"></a>

## webrtc::DidRestrictionsDecrease

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 76 · prototype

```
bool webrtc::DidRestrictionsDecrease(VideoSourceRestrictions before,VideoSourceRestrictions after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002606"></a>

## webrtc::DidIncreaseResolution

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 78 · prototype

```
bool webrtc::DidIncreaseResolution(VideoSourceRestrictions restrictions_before,VideoSourceRestrictions restrictions_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002607"></a>

## webrtc::DidDecreaseResolution

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 80 · prototype

```
bool webrtc::DidDecreaseResolution(VideoSourceRestrictions restrictions_before,VideoSourceRestrictions restrictions_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002608"></a>

## webrtc::DidIncreaseFrameRate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 82 · prototype

```
bool webrtc::DidIncreaseFrameRate(VideoSourceRestrictions restrictions_before,VideoSourceRestrictions restrictions_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002609"></a>

## webrtc::DidDecreaseFrameRate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_source_restrictions.h, строка 84 · prototype

```
bool webrtc::DidDecreaseFrameRate(VideoSourceRestrictions restrictions_before,VideoSourceRestrictions restrictions_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002610"></a>

## webrtc::VideoSourceRestrictionsListener::~VideoSourceRestrictionsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 41 · prototype

```
webrtc::VideoSourceRestrictionsListener::~VideoSourceRestrictionsListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002611"></a>

## webrtc::VideoSourceRestrictionsListener::OnVideoSourceRestrictionsUpdated

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 46 · prototype

```
void webrtc::VideoSourceRestrictionsListener::OnVideoSourceRestrictionsUpdated(VideoSourceRestrictions restrictions,const VideoAdaptationCounters & adaptation_counters,rtc::scoped_refptr<Resource> reason,const VideoSourceRestrictions & unfiltered_restrictions)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002612"></a>

## webrtc::FilterRestrictionsByDegradationPreference

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 57 · prototype

```
VideoSourceRestrictions webrtc::FilterRestrictionsByDegradationPreference(VideoSourceRestrictions source_restrictions,DegradationPreference degradation_preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002613"></a>

## webrtc::GetLowerResolutionThan

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 61 · prototype

```
int webrtc::GetLowerResolutionThan(int pixel_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002614"></a>

## webrtc::GetHigherResolutionThan

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 62 · prototype

```
int webrtc::GetHigherResolutionThan(int pixel_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002615"></a>

## webrtc::Adaptation::StatusToString

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 88 · prototype

```
const char * webrtc::Adaptation::StatusToString(Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002616"></a>

## webrtc::Adaptation::status

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 90 · prototype

```
Status webrtc::Adaptation::status() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002617"></a>

## webrtc::Adaptation::input_state

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 91 · prototype

```
const VideoStreamInputState & webrtc::Adaptation::input_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002618"></a>

## webrtc::Adaptation::restrictions

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 92 · prototype

```
const VideoSourceRestrictions & webrtc::Adaptation::restrictions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002619"></a>

## webrtc::Adaptation::counters

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 93 · prototype

```
const VideoAdaptationCounters & webrtc::Adaptation::counters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002620"></a>

## webrtc::Adaptation::Adaptation

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 99 · prototype

```
webrtc::Adaptation::Adaptation(int validation_id,VideoSourceRestrictions restrictions,VideoAdaptationCounters counters,VideoStreamInputState input_state)
```

Комментарий исходника

```
Constructs with a valid adaptation. Status is kValid.
```

<a id="sym-2002621"></a>

## webrtc::Adaptation::Adaptation

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 104 · prototype

```
webrtc::Adaptation::Adaptation(int validation_id,Status invalid_status)
```

Комментарий исходника

```
Constructor when adaptation is not valid. Status MUST NOT be kValid.
```

<a id="sym-2002622"></a>

## webrtc::VideoStreamAdapter::VideoStreamAdapter

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 126 · prototype

```
webrtc::VideoStreamAdapter::VideoStreamAdapter(VideoStreamInputStateProvider * input_state_provider,VideoStreamEncoderObserver * encoder_stats_observer,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002623"></a>

## webrtc::VideoStreamAdapter::~VideoStreamAdapter

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 129 · prototype

```
webrtc::VideoStreamAdapter::~VideoStreamAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002624"></a>

## webrtc::VideoStreamAdapter::source_restrictions

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 131 · prototype

```
VideoSourceRestrictions webrtc::VideoStreamAdapter::source_restrictions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002625"></a>

## webrtc::VideoStreamAdapter::adaptation_counters

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 132 · prototype

```
const VideoAdaptationCounters & webrtc::VideoStreamAdapter::adaptation_counters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002626"></a>

## webrtc::VideoStreamAdapter::ClearRestrictions

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 133 · prototype

```
void webrtc::VideoStreamAdapter::ClearRestrictions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002627"></a>

## webrtc::VideoStreamAdapter::AddRestrictionsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 135 · prototype

```
void webrtc::VideoStreamAdapter::AddRestrictionsListener(VideoSourceRestrictionsListener * restrictions_listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002628"></a>

## webrtc::VideoStreamAdapter::RemoveRestrictionsListener

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 137 · prototype

```
void webrtc::VideoStreamAdapter::RemoveRestrictionsListener(VideoSourceRestrictionsListener * restrictions_listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002629"></a>

## webrtc::VideoStreamAdapter::AddAdaptationConstraint

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 139 · prototype

```
void webrtc::VideoStreamAdapter::AddAdaptationConstraint(AdaptationConstraint * adaptation_constraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002630"></a>

## webrtc::VideoStreamAdapter::RemoveAdaptationConstraint

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 140 · prototype

```
void webrtc::VideoStreamAdapter::RemoveAdaptationConstraint(AdaptationConstraint * adaptation_constraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002631"></a>

## webrtc::VideoStreamAdapter::SetDegradationPreference

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 145 · prototype

```
void webrtc::VideoStreamAdapter::SetDegradationPreference(DegradationPreference degradation_preference)
```

Комментарий исходника

```
TODO(hbos): Setting the degradation preference should not clear
restrictions! This is not defined in the spec and is unexpected, there is a
tiny risk that people would discover and rely on this behavior.
```

<a id="sym-2002632"></a>

## webrtc::VideoStreamAdapter::GetAdaptationUp

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 149 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptationUp()
```

Комментарий исходника

```
Returns an adaptation that we are guaranteed to be able to apply, or a
status code indicating the reason why we cannot adapt.
```

<a id="sym-2002633"></a>

## webrtc::VideoStreamAdapter::GetAdaptationDown

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 150 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptationDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002634"></a>

## webrtc::VideoStreamAdapter::GetAdaptationTo

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 151 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptationTo(const VideoAdaptationCounters & counters,const VideoSourceRestrictions & restrictions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002635"></a>

## webrtc::VideoStreamAdapter::GetAdaptDownResolution

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 157 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptDownResolution()
```

Комментарий исходника

```
Tries to adapt the resolution one step. This is used for initial frame
dropping. Does nothing if the degradation preference is not BALANCED or
MAINTAIN_FRAMERATE. In the case of BALANCED, it will try twice to reduce
the resolution. If it fails twice it gives up.
```

<a id="sym-2002636"></a>

## webrtc::VideoStreamAdapter::ApplyAdaptation

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 160 · prototype

```
void webrtc::VideoStreamAdapter::ApplyAdaptation(const Adaptation & adaptation,rtc::scoped_refptr<Resource> resource)
```

Комментарий исходника

```
Updates source_restrictions() the Adaptation.
```

<a id="sym-2002637"></a>

## webrtc::VideoStreamAdapter::GetSingleActiveLayerPixels

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 168 · prototype

```
absl::optional<uint32_t> webrtc::VideoStreamAdapter::GetSingleActiveLayerPixels(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002638"></a>

## webrtc::VideoStreamAdapter::BroadcastVideoRestrictionsUpdate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 172 · prototype

```
void webrtc::VideoStreamAdapter::BroadcastVideoRestrictionsUpdate(const VideoStreamInputState & input_state,const rtc::scoped_refptr<Resource> & resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002639"></a>

## webrtc::VideoStreamAdapter::HasSufficientInputForAdaptation

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 176 · prototype

```
bool webrtc::VideoStreamAdapter::HasSufficientInputForAdaptation(const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002640"></a>

## webrtc::VideoStreamAdapter::GetAdaptationUpStep

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 181 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::GetAdaptationUpStep(const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002641"></a>

## webrtc::VideoStreamAdapter::GetAdaptationDownStep

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 184 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::GetAdaptationDownStep(const VideoStreamInputState & input_state,const RestrictionsWithCounters & current_restrictions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002642"></a>

## webrtc::VideoStreamAdapter::GetAdaptDownResolutionStepForBalanced

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 188 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::GetAdaptDownResolutionStepForBalanced(const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002643"></a>

## webrtc::VideoStreamAdapter::AdaptIfFpsDiffInsufficient

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 191 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::AdaptIfFpsDiffInsufficient(const VideoStreamInputState & input_state,const RestrictionsWithCounters & restrictions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002644"></a>

## webrtc::VideoStreamAdapter::GetAdaptationUp

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 196 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptationUp(const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002645"></a>

## webrtc::VideoStreamAdapter::GetAdaptationDown

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 198 · prototype

```
Adaptation webrtc::VideoStreamAdapter::GetAdaptationDown(const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002646"></a>

## webrtc::VideoStreamAdapter::DecreaseResolution

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 201 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::DecreaseResolution(const VideoStreamInputState & input_state,const RestrictionsWithCounters & current_restrictions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002647"></a>

## webrtc::VideoStreamAdapter::IncreaseResolution

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 204 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::IncreaseResolution(const VideoStreamInputState & input_state,const RestrictionsWithCounters & current_restrictions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002648"></a>

## webrtc::VideoStreamAdapter::DecreaseFramerate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 209 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::DecreaseFramerate(const VideoStreamInputState & input_state,const RestrictionsWithCounters & current_restrictions) const
```

Комментарий исходника

```
Framerate methods are member functions because they need internal state
if the degradation preference is BALANCED.
```

<a id="sym-2002649"></a>

## webrtc::VideoStreamAdapter::IncreaseFramerate

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 213 · prototype

```
RestrictionsOrState webrtc::VideoStreamAdapter::IncreaseFramerate(const VideoStreamInputState & input_state,const RestrictionsWithCounters & current_restrictions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002650"></a>

## webrtc::VideoStreamAdapter::RestrictionsOrStateToAdaptation

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 219 · prototype

```
Adaptation webrtc::VideoStreamAdapter::RestrictionsOrStateToAdaptation(RestrictionsOrState step_or_state,const VideoStreamInputState & input_state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002651"></a>

## webrtc::VideoStreamAdapter::AwaitingFrameSizeChange::AwaitingFrameSizeChange

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_adapter.h, строка 248 · prototype

```
webrtc::VideoStreamAdapter::AwaitingFrameSizeChange::AwaitingFrameSizeChange(bool pixels_increased,int frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002652"></a>

## webrtc::VideoStreamInputState::VideoStreamInputState

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 23 · prototype

```
webrtc::VideoStreamInputState::VideoStreamInputState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002653"></a>

## webrtc::VideoStreamInputState::set_has_input

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 25 · prototype

```
void webrtc::VideoStreamInputState::set_has_input(bool has_input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002654"></a>

## webrtc::VideoStreamInputState::set_frame_size_pixels

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 26 · prototype

```
void webrtc::VideoStreamInputState::set_frame_size_pixels(absl::optional<int> frame_size_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002655"></a>

## webrtc::VideoStreamInputState::set_frames_per_second

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 27 · prototype

```
void webrtc::VideoStreamInputState::set_frames_per_second(int frames_per_second)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002656"></a>

## webrtc::VideoStreamInputState::set_video_codec_type

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 28 · prototype

```
void webrtc::VideoStreamInputState::set_video_codec_type(VideoCodecType video_codec_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002657"></a>

## webrtc::VideoStreamInputState::set_min_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 29 · prototype

```
void webrtc::VideoStreamInputState::set_min_pixels_per_frame(int min_pixels_per_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002658"></a>

## webrtc::VideoStreamInputState::set_single_active_stream_pixels

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 30 · prototype

```
void webrtc::VideoStreamInputState::set_single_active_stream_pixels(absl::optional<int> single_active_stream_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002659"></a>

## webrtc::VideoStreamInputState::has_input

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 33 · prototype

```
bool webrtc::VideoStreamInputState::has_input() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002660"></a>

## webrtc::VideoStreamInputState::frame_size_pixels

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 34 · prototype

```
absl::optional<int> webrtc::VideoStreamInputState::frame_size_pixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002661"></a>

## webrtc::VideoStreamInputState::frames_per_second

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 35 · prototype

```
int webrtc::VideoStreamInputState::frames_per_second() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002662"></a>

## webrtc::VideoStreamInputState::video_codec_type

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 36 · prototype

```
VideoCodecType webrtc::VideoStreamInputState::video_codec_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002663"></a>

## webrtc::VideoStreamInputState::min_pixels_per_frame

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 37 · prototype

```
int webrtc::VideoStreamInputState::min_pixels_per_frame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002664"></a>

## webrtc::VideoStreamInputState::single_active_stream_pixels

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 38 · prototype

```
absl::optional<int> webrtc::VideoStreamInputState::single_active_stream_pixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002665"></a>

## webrtc::VideoStreamInputState::HasInputFrameSizeAndFramesPerSecond

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state.h, строка 40 · prototype

```
bool webrtc::VideoStreamInputState::HasInputFrameSizeAndFramesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002666"></a>

## webrtc::VideoStreamInputStateProvider::VideoStreamInputStateProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 23 · prototype

```
webrtc::VideoStreamInputStateProvider::VideoStreamInputStateProvider(VideoStreamEncoderObserver * frame_rate_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002667"></a>

## webrtc::VideoStreamInputStateProvider::~VideoStreamInputStateProvider

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 25 · prototype

```
webrtc::VideoStreamInputStateProvider::~VideoStreamInputStateProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002668"></a>

## webrtc::VideoStreamInputStateProvider::OnHasInputChanged

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 27 · prototype

```
void webrtc::VideoStreamInputStateProvider::OnHasInputChanged(bool has_input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002669"></a>

## webrtc::VideoStreamInputStateProvider::OnFrameSizeObserved

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 28 · prototype

```
void webrtc::VideoStreamInputStateProvider::OnFrameSizeObserved(int frame_size_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002670"></a>

## webrtc::VideoStreamInputStateProvider::OnEncoderSettingsChanged

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 29 · prototype

```
void webrtc::VideoStreamInputStateProvider::OnEncoderSettingsChanged(EncoderSettings encoder_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002671"></a>

## webrtc::VideoStreamInputStateProvider::InputState

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 31 · prototype

```
VideoStreamInputState webrtc::VideoStreamInputStateProvider::InputState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002672"></a>

## webrtc::VideoStreamInputStateProvider::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/adaptation/video_stream_input_state_provider.h, строка 36 · prototype

```
VideoStreamInputState input_state_ webrtc::VideoStreamInputStateProvider::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002673"></a>

## webrtc::AudioReceiveStreamInterface::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 33 · prototype

```
webrtc::AudioReceiveStreamInterface::Stats::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002674"></a>

## webrtc::AudioReceiveStreamInterface::Stats::~Stats

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 34 · prototype

```
webrtc::AudioReceiveStreamInterface::Stats::~Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002675"></a>

## webrtc::AudioReceiveStreamInterface::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 106 · prototype

```
webrtc::AudioReceiveStreamInterface::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002676"></a>

## webrtc::AudioReceiveStreamInterface::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 107 · prototype

```
webrtc::AudioReceiveStreamInterface::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002677"></a>

## webrtc::AudioReceiveStreamInterface::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 109 · prototype

```
std::string webrtc::AudioReceiveStreamInterface::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002678"></a>

## webrtc::AudioReceiveStreamInterface::Config::Rtp::Rtp

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 113 · prototype

```
webrtc::AudioReceiveStreamInterface::Config::Rtp::Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002679"></a>

## webrtc::AudioReceiveStreamInterface::Config::Rtp::~Rtp

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 114 · prototype

```
webrtc::AudioReceiveStreamInterface::Config::Rtp::~Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002680"></a>

## webrtc::AudioReceiveStreamInterface::Config::Rtp::ToString

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 116 · prototype

```
std::string webrtc::AudioReceiveStreamInterface::Config::Rtp::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002681"></a>

## webrtc::AudioReceiveStreamInterface::SetDecoderMap

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 164 · prototype

```
void webrtc::AudioReceiveStreamInterface::SetDecoderMap(std::map<int,SdpAudioFormat> decoder_map)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002682"></a>

## webrtc::AudioReceiveStreamInterface::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 165 · prototype

```
void webrtc::AudioReceiveStreamInterface::SetNackHistory(int history_ms)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002683"></a>

## webrtc::AudioReceiveStreamInterface::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 166 · prototype

```
void webrtc::AudioReceiveStreamInterface::SetNonSenderRttMeasurement(bool enabled)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002684"></a>

## webrtc::AudioReceiveStreamInterface::IsRunning

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 169 · prototype

```
bool webrtc::AudioReceiveStreamInterface::IsRunning() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002685"></a>

## webrtc::AudioReceiveStreamInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 171 · prototype

```
Stats webrtc::AudioReceiveStreamInterface::GetStats(bool get_and_clear_legacy_stats) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002686"></a>

## webrtc::AudioReceiveStreamInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 172 · function

```
Stats webrtc::AudioReceiveStreamInterface::GetStats()
```

Возвращает результат GetStats с аргументами /*get_and_clear_legacy_stats=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает GetStats(/*get_and_clear_legacy_stats=*/true)
```

<a id="sym-2002687"></a>

## webrtc::AudioReceiveStreamInterface::SetSink

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 181 · prototype

```
void webrtc::AudioReceiveStreamInterface::SetSink(AudioSinkInterface * sink)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002688"></a>

## webrtc::AudioReceiveStreamInterface::SetGain

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 185 · prototype

```
void webrtc::AudioReceiveStreamInterface::SetGain(float gain)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002689"></a>

## webrtc::AudioReceiveStreamInterface::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 191 · prototype

```
bool webrtc::AudioReceiveStreamInterface::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002690"></a>

## webrtc::AudioReceiveStreamInterface::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 194 · prototype

```
int webrtc::AudioReceiveStreamInterface::GetBaseMinimumPlayoutDelayMs() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002691"></a>

## webrtc::AudioReceiveStreamInterface::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 199 · prototype

```
uint32_t webrtc::AudioReceiveStreamInterface::remote_ssrc() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002692"></a>

## webrtc::AudioReceiveStreamInterface::GetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 205 · prototype

```
const std::vector<RtpExtension> & webrtc::AudioReceiveStreamInterface::GetRtpExtensions() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002693"></a>

## webrtc::AudioReceiveStreamInterface::~AudioReceiveStreamInterface

Source/ThirdParty/WebRTC/5414/Include/call/audio_receive_stream.h, строка 208 · function

```
webrtc::AudioReceiveStreamInterface::~AudioReceiveStreamInterface()
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-2002694"></a>

## webrtc::AudioSendStream::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 39 · prototype

```
webrtc::AudioSendStream::Stats::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002695"></a>

## webrtc::AudioSendStream::Stats::~Stats

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 40 · prototype

```
webrtc::AudioSendStream::Stats::~Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002696"></a>

## webrtc::AudioSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 78 · prototype

```
webrtc::AudioSendStream::Config::Config()
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002697"></a>

## webrtc::AudioSendStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 79 · prototype

```
webrtc::AudioSendStream::Config::Config(Transport * send_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002698"></a>

## webrtc::AudioSendStream::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 80 · prototype

```
webrtc::AudioSendStream::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002699"></a>

## webrtc::AudioSendStream::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 81 · prototype

```
std::string webrtc::AudioSendStream::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002700"></a>

## webrtc::AudioSendStream::Config::Rtp::Rtp

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 85 · prototype

```
webrtc::AudioSendStream::Config::Rtp::Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002701"></a>

## webrtc::AudioSendStream::Config::Rtp::~Rtp

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 86 · prototype

```
webrtc::AudioSendStream::Config::Rtp::~Rtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002702"></a>

## webrtc::AudioSendStream::Config::Rtp::ToString

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 87 · prototype

```
std::string webrtc::AudioSendStream::Config::Rtp::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002703"></a>

## webrtc::AudioSendStream::Config::SendCodecSpec::SendCodecSpec

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 131 · prototype

```
webrtc::AudioSendStream::Config::SendCodecSpec::SendCodecSpec(int payload_type,const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002704"></a>

## webrtc::AudioSendStream::Config::SendCodecSpec::~SendCodecSpec

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 132 · prototype

```
webrtc::AudioSendStream::Config::SendCodecSpec::~SendCodecSpec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002705"></a>

## webrtc::AudioSendStream::Config::SendCodecSpec::ToString

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 133 · prototype

```
std::string webrtc::AudioSendStream::Config::SendCodecSpec::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002706"></a>

## webrtc::AudioSendStream::Config::SendCodecSpec::operator ==

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 135 · prototype

```
bool webrtc::AudioSendStream::Config::SendCodecSpec::operator ==(const SendCodecSpec & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002707"></a>

## webrtc::AudioSendStream::Config::SendCodecSpec::operator !=

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 136 · function

```
bool webrtc::AudioSendStream::Config::SendCodecSpec::operator !=(const SendCodecSpec & rhs) const
```

AST · строки 136–138

```
137 Возвращает !(*this == rhs)
```

<a id="sym-2002708"></a>

## webrtc::AudioSendStream::~AudioSendStream

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 171 · prototype

```
webrtc::AudioSendStream::~AudioSendStream()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002709"></a>

## webrtc::AudioSendStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 173 · prototype

```
const webrtc::AudioSendStream::Config & webrtc::AudioSendStream::GetConfig() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002710"></a>

## webrtc::AudioSendStream::Reconfigure

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 176 · prototype

```
void webrtc::AudioSendStream::Reconfigure(const Config & config)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002711"></a>

## webrtc::AudioSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 180 · prototype

```
void webrtc::AudioSendStream::Start()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002712"></a>

## webrtc::AudioSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 183 · prototype

```
void webrtc::AudioSendStream::Stop()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002713"></a>

## webrtc::AudioSendStream::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 186 · prototype

```
bool webrtc::AudioSendStream::SendTelephoneEvent(int payload_type,int payload_frequency,int event,int duration_ms)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002714"></a>

## webrtc::AudioSendStream::SetMuted

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 191 · prototype

```
void webrtc::AudioSendStream::SetMuted(bool muted)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002715"></a>

## webrtc::AudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 193 · prototype

```
Stats webrtc::AudioSendStream::GetStats() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002716"></a>

## webrtc::AudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/audio_send_stream.h, строка 194 · prototype

```
Stats webrtc::AudioSendStream::GetStats(bool has_remote_tracks) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002717"></a>

## webrtc::AudioSender::SendAudioData

Source/ThirdParty/WebRTC/5414/Include/call/audio_sender.h, строка 23 · prototype

```
void webrtc::AudioSender::SendAudioData(std::unique_ptr<AudioFrame> audio_frame)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002718"></a>

## webrtc::AudioSender::~AudioSender

Source/ThirdParty/WebRTC/5414/Include/call/audio_sender.h, строка 25 · prototype

```
webrtc::AudioSender::~AudioSender()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002719"></a>

## webrtc::AudioState::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 29 · prototype

```
webrtc::AudioState::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002720"></a>

## webrtc::AudioState::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 30 · prototype

```
webrtc::AudioState::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002721"></a>

## webrtc::AudioState::audio_processing

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 46 · prototype

```
AudioProcessing * webrtc::AudioState::audio_processing()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002722"></a>

## webrtc::AudioState::audio_transport

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 47 · prototype

```
AudioTransport * webrtc::AudioState::audio_transport()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002723"></a>

## webrtc::AudioState::SetPlayout

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 53 · prototype

```
void webrtc::AudioState::SetPlayout(bool enabled)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002724"></a>

## webrtc::AudioState::SetRecording

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 58 · prototype

```
void webrtc::AudioState::SetRecording(bool enabled)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002725"></a>

## webrtc::AudioState::SetStereoChannelSwapping

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 60 · prototype

```
void webrtc::AudioState::SetStereoChannelSwapping(bool enable)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002726"></a>

## webrtc::AudioState::Create

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 62 · prototype

```
rtc::scoped_refptr<AudioState> webrtc::AudioState::Create(const AudioState::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002727"></a>

## webrtc::AudioState::~AudioState

Source/ThirdParty/WebRTC/5414/Include/call/audio_state.h, строка 65 · function

```
webrtc::AudioState::~AudioState()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-2002728"></a>

## webrtc::BitrateAllocatorObserver::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 39 · prototype

```
uint32_t webrtc::BitrateAllocatorObserver::OnBitrateUpdated(BitrateAllocationUpdate update)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002729"></a>

## webrtc::BitrateAllocatorObserver::~BitrateAllocatorObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 42 · function

```
webrtc::BitrateAllocatorObserver::~BitrateAllocatorObserver()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-2002730"></a>

## webrtc::BitrateAllocatorInterface::AddObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 69 · prototype

```
void webrtc::BitrateAllocatorInterface::AddObserver(BitrateAllocatorObserver * observer,MediaStreamAllocationConfig config)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002731"></a>

## webrtc::BitrateAllocatorInterface::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 71 · prototype

```
void webrtc::BitrateAllocatorInterface::RemoveObserver(BitrateAllocatorObserver * observer)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002732"></a>

## webrtc::BitrateAllocatorInterface::GetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 72 · prototype

```
int webrtc::BitrateAllocatorInterface::GetStartBitrate(BitrateAllocatorObserver * observer) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002733"></a>

## webrtc::BitrateAllocatorInterface::~BitrateAllocatorInterface

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 75 · prototype

```
webrtc::BitrateAllocatorInterface::~BitrateAllocatorInterface()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002734"></a>

## webrtc::bitrate_allocator_impl::AllocatableTrack::AllocatableTrack

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 80 · function

```
webrtc::bitrate_allocator_impl::AllocatableTrack::AllocatableTrack(BitrateAllocatorObserver * observer,MediaStreamAllocationConfig allocation_config)
```

AST · строки 80–85

```
82 Инициализирует — : observer(observer), config(allocation_config), allocated_bitrate_bps(-1), media_ratio(1.0)
85 Пустое тело функции.
```

<a id="sym-2002735"></a>

## webrtc::bitrate_allocator_impl::AllocatableTrack::LastAllocatedBitrate

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 91 · prototype

```
uint32_t webrtc::bitrate_allocator_impl::AllocatableTrack::LastAllocatedBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002736"></a>

## webrtc::bitrate_allocator_impl::AllocatableTrack::MinBitrateWithHysteresis

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 94 · prototype

```
uint32_t webrtc::bitrate_allocator_impl::AllocatableTrack::MinBitrateWithHysteresis() const
```

Комментарий исходника

```
The minimum bitrate required by this observer, including
enable-hysteresis if the observer is in a paused state.
```

<a id="sym-2002737"></a>

## webrtc::BitrateAllocator::LimitObserver::OnAllocationLimitsChanged

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 107 · prototype

```
void webrtc::BitrateAllocator::LimitObserver::OnAllocationLimitsChanged(BitrateAllocationLimits limits)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002738"></a>

## webrtc::BitrateAllocator::LimitObserver::~LimitObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 110 · prototype

```
webrtc::BitrateAllocator::LimitObserver::~LimitObserver()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002739"></a>

## webrtc::BitrateAllocator::BitrateAllocator

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 113 · prototype

```
webrtc::BitrateAllocator::BitrateAllocator(LimitObserver * limit_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002740"></a>

## webrtc::BitrateAllocator::UpdateStartRate

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 116 · prototype

```
void webrtc::BitrateAllocator::UpdateStartRate(uint32_t start_rate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002741"></a>

## webrtc::BitrateAllocator::OnNetworkEstimateChanged

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 119 · prototype

```
void webrtc::BitrateAllocator::OnNetworkEstimateChanged(TargetTransferRate msg)
```

Комментарий исходника

```
Allocate target_bitrate across the registered BitrateAllocatorObservers.
```

<a id="sym-2002742"></a>

## webrtc::BitrateAllocator::AddObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 128 · prototype

```
void webrtc::BitrateAllocator::AddObserver(BitrateAllocatorObserver * observer,MediaStreamAllocationConfig config)
```

Комментарий исходника

```
Set the configuration used by the bandwidth management.
`observer` updates bitrates if already in use.
`config` is the configuration to use for allocation.
Note that `observer`->OnBitrateUpdated() will be called
within the scope of this method with the current rtt, fraction_loss and
available bitrate and that the bitrate in OnBitrateUpdated will be zero if
the `observer` is currently not allowed to send data.
```

<a id="sym-2002743"></a>

## webrtc::BitrateAllocator::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 133 · prototype

```
void webrtc::BitrateAllocator::RemoveObserver(BitrateAllocatorObserver * observer)
```

Комментарий исходника

```
Removes a previously added observer, but will not trigger a new bitrate
allocation.
```

<a id="sym-2002744"></a>

## webrtc::BitrateAllocator::GetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 137 · prototype

```
int webrtc::BitrateAllocator::GetStartBitrate(BitrateAllocatorObserver * observer) const
```

Комментарий исходника

```
Returns initial bitrate allocated for `observer`. If `observer` is not in
the list of added observers, a best guess is returned.
```

<a id="sym-2002745"></a>

## webrtc::BitrateAllocator::UpdateAllocationLimits

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 144 · prototype

```
void webrtc::BitrateAllocator::UpdateAllocationLimits()
```

Комментарий исходника

```
Calculates the minimum requested send bitrate and max padding bitrate and
calls LimitObserver::OnAllocationLimitsChanged.
```

<a id="sym-2002746"></a>

## webrtc::BitrateAllocator::GetTransmissionMaxBitrateMultiplier

Source/ThirdParty/WebRTC/5414/Include/call/bitrate_allocator.h, строка 150 · prototype

```
uint8_t webrtc::BitrateAllocator::GetTransmissionMaxBitrateMultiplier()
```

Комментарий исходника

```
Allow packets to be transmitted in up to 2 times max video bitrate if the
bandwidth estimate allows it.
TODO(bugs.webrtc.org/8541): May be worth to refactor to keep this logic in
video send stream.
```

<a id="sym-2002747"></a>

## webrtc::Call::Stats::ToString

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 52 · prototype

```
std::string webrtc::Call::Stats::ToString(int64_t time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002748"></a>

## webrtc::Call::Create

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 61 · prototype

```
Call * webrtc::Call::Create(const Call::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002749"></a>

## webrtc::Call::Create

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 62 · prototype

```
Call * webrtc::Call::Create(const Call::Config & config,Clock * clock,std::unique_ptr<RtpTransportControllerSendInterface> transportControllerSend)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002750"></a>

## webrtc::Call::CreateAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 67 · prototype

```
AudioSendStream * webrtc::Call::CreateAudioSendStream(const AudioSendStream::Config & config)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002751"></a>

## webrtc::Call::DestroyAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 70 · prototype

```
void webrtc::Call::DestroyAudioSendStream(AudioSendStream * send_stream)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002752"></a>

## webrtc::Call::CreateAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 72 · prototype

```
AudioReceiveStreamInterface * webrtc::Call::CreateAudioReceiveStream(const AudioReceiveStreamInterface::Config & config)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002753"></a>

## webrtc::Call::DestroyAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 74 · prototype

```
void webrtc::Call::DestroyAudioReceiveStream(AudioReceiveStreamInterface * receive_stream)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002754"></a>

## webrtc::Call::CreateVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 77 · prototype

```
VideoSendStream * webrtc::Call::CreateVideoSendStream(VideoSendStream::Config config,VideoEncoderConfig encoder_config)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002755"></a>

## webrtc::Call::CreateVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 80 · prototype

```
VideoSendStream * webrtc::Call::CreateVideoSendStream(VideoSendStream::Config config,VideoEncoderConfig encoder_config,std::unique_ptr<FecController> fec_controller)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002756"></a>

## webrtc::Call::DestroyVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 84 · prototype

```
void webrtc::Call::DestroyVideoSendStream(VideoSendStream * send_stream)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002757"></a>

## webrtc::Call::CreateVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 86 · prototype

```
VideoReceiveStreamInterface * webrtc::Call::CreateVideoReceiveStream(VideoReceiveStreamInterface::Config configuration)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002758"></a>

## webrtc::Call::DestroyVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 88 · prototype

```
void webrtc::Call::DestroyVideoReceiveStream(VideoReceiveStreamInterface * receive_stream)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002759"></a>

## webrtc::Call::CreateFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 94 · prototype

```
FlexfecReceiveStream * webrtc::Call::CreateFlexfecReceiveStream(const FlexfecReceiveStream::Config config)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002760"></a>

## webrtc::Call::DestroyFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 96 · prototype

```
void webrtc::Call::DestroyFlexfecReceiveStream(FlexfecReceiveStream * receive_stream)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002761"></a>

## webrtc::Call::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 102 · prototype

```
void webrtc::Call::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002762"></a>

## webrtc::Call::Receiver

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 107 · prototype

```
PacketReceiver * webrtc::Call::Receiver()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002763"></a>

## webrtc::Call::GetTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 114 · prototype

```
RtpTransportControllerSendInterface * webrtc::Call::GetTransportControllerSend()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002764"></a>

## webrtc::Call::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 118 · prototype

```
Stats webrtc::Call::GetStats() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002765"></a>

## webrtc::Call::SignalChannelNetworkState

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 123 · prototype

```
void webrtc::Call::SignalChannelNetworkState(MediaType media,NetworkState state)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002766"></a>

## webrtc::Call::OnAudioTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 126 · prototype

```
void webrtc::Call::OnAudioTransportOverheadChanged(int transport_overhead_per_packet)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002767"></a>

## webrtc::Call::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 131 · prototype

```
void webrtc::Call::OnLocalSsrcUpdated(AudioReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002768"></a>

## webrtc::Call::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 133 · prototype

```
void webrtc::Call::OnLocalSsrcUpdated(VideoReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002769"></a>

## webrtc::Call::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 135 · prototype

```
void webrtc::Call::OnLocalSsrcUpdated(FlexfecReceiveStream & stream,uint32_t local_ssrc)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002770"></a>

## webrtc::Call::OnUpdateSyncGroup

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 138 · prototype

```
void webrtc::Call::OnUpdateSyncGroup(AudioReceiveStreamInterface & stream,absl::string_view sync_group)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002771"></a>

## webrtc::Call::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 141 · prototype

```
void webrtc::Call::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002772"></a>

## webrtc::Call::SetClientBitratePreferences

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 143 · prototype

```
void webrtc::Call::SetClientBitratePreferences(const BitrateSettings & preferences)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002773"></a>

## webrtc::Call::trials

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 146 · prototype

```
const FieldTrialsView & webrtc::Call::trials() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002774"></a>

## webrtc::Call::network_thread

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 148 · prototype

```
TaskQueueBase * webrtc::Call::network_thread() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002775"></a>

## webrtc::Call::worker_thread

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 149 · prototype

```
TaskQueueBase * webrtc::Call::worker_thread() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002776"></a>

## webrtc::Call::~Call

Source/ThirdParty/WebRTC/5414/Include/call/call.h, строка 151 · function

```
webrtc::Call::~Call()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-2002777"></a>

## webrtc::CallConfig::CallConfig

Source/ThirdParty/WebRTC/5414/Include/call/call_config.h, строка 35 · prototype

```
webrtc::CallConfig::CallConfig(RtcEventLog * event_log,TaskQueueBase * network_task_queue=nullptr)
```

Комментарий исходника

```
If `network_task_queue` is set to nullptr, Call will assume that network
related callbacks will be made on the same TQ as the Call instance was
constructed on.
```

<a id="sym-2002778"></a>

## webrtc::CallConfig::CallConfig

Source/ThirdParty/WebRTC/5414/Include/call/call_config.h, строка 37 · prototype

```
webrtc::CallConfig::CallConfig(const CallConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002779"></a>

## webrtc::CallConfig::ExtractTransportConfig

Source/ThirdParty/WebRTC/5414/Include/call/call_config.h, строка 38 · prototype

```
RtpTransportConfig webrtc::CallConfig::ExtractTransportConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002780"></a>

## webrtc::CallConfig::~CallConfig

Source/ThirdParty/WebRTC/5414/Include/call/call_config.h, строка 39 · prototype

```
webrtc::CallConfig::~CallConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002781"></a>

## webrtc::CallFactory::CallFactory

Source/ThirdParty/WebRTC/5414/Include/call/call_factory.h, строка 24 · prototype

```
webrtc::CallFactory::CallFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002782"></a>

## webrtc::CallFactory::~CallFactory

Source/ThirdParty/WebRTC/5414/Include/call/call_factory.h, строка 27 · function

```
webrtc::CallFactory::~CallFactory()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2002783"></a>

## webrtc::CallFactory::CreateCall

Source/ThirdParty/WebRTC/5414/Include/call/call_factory.h, строка 29 · prototype

```
Call * webrtc::CallFactory::CreateCall(const CallConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002784"></a>

## webrtc::DegradedCall::DegradedCall

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 53 · prototype

```
webrtc::DegradedCall::DegradedCall(std::unique_ptr<Call> call,const std::vector<TimeScopedNetworkConfig> & send_configs,const std::vector<TimeScopedNetworkConfig> & receive_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002785"></a>

## webrtc::DegradedCall::CreateAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 60 · prototype

```
AudioSendStream * webrtc::DegradedCall::CreateAudioSendStream(const AudioSendStream::Config & config)
```

Комментарий исходника

```
Implements Call.
```

<a id="sym-2002786"></a>

## webrtc::DegradedCall::DestroyAudioSendStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 62 · prototype

```
void webrtc::DegradedCall::DestroyAudioSendStream(AudioSendStream * send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002787"></a>

## webrtc::DegradedCall::CreateAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 64 · prototype

```
AudioReceiveStreamInterface * webrtc::DegradedCall::CreateAudioReceiveStream(const AudioReceiveStreamInterface::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002788"></a>

## webrtc::DegradedCall::DestroyAudioReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 66 · prototype

```
void webrtc::DegradedCall::DestroyAudioReceiveStream(AudioReceiveStreamInterface * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002789"></a>

## webrtc::DegradedCall::CreateVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 69 · prototype

```
VideoSendStream * webrtc::DegradedCall::CreateVideoSendStream(VideoSendStream::Config config,VideoEncoderConfig encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002790"></a>

## webrtc::DegradedCall::CreateVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 72 · prototype

```
VideoSendStream * webrtc::DegradedCall::CreateVideoSendStream(VideoSendStream::Config config,VideoEncoderConfig encoder_config,std::unique_ptr<FecController> fec_controller)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002791"></a>

## webrtc::DegradedCall::DestroyVideoSendStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 76 · prototype

```
void webrtc::DegradedCall::DestroyVideoSendStream(VideoSendStream * send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002792"></a>

## webrtc::DegradedCall::CreateVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 78 · prototype

```
VideoReceiveStreamInterface * webrtc::DegradedCall::CreateVideoReceiveStream(VideoReceiveStreamInterface::Config configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002793"></a>

## webrtc::DegradedCall::DestroyVideoReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 80 · prototype

```
void webrtc::DegradedCall::DestroyVideoReceiveStream(VideoReceiveStreamInterface * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002794"></a>

## webrtc::DegradedCall::CreateFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 83 · prototype

```
FlexfecReceiveStream * webrtc::DegradedCall::CreateFlexfecReceiveStream(const FlexfecReceiveStream::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002795"></a>

## webrtc::DegradedCall::DestroyFlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 85 · prototype

```
void webrtc::DegradedCall::DestroyFlexfecReceiveStream(FlexfecReceiveStream * receive_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002796"></a>

## webrtc::DegradedCall::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 88 · prototype

```
void webrtc::DegradedCall::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002797"></a>

## webrtc::DegradedCall::Receiver

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 90 · prototype

```
PacketReceiver * webrtc::DegradedCall::Receiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002798"></a>

## webrtc::DegradedCall::GetTransportControllerSend

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 92 · prototype

```
RtpTransportControllerSendInterface * webrtc::DegradedCall::GetTransportControllerSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002799"></a>

## webrtc::DegradedCall::GetStats

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 94 · prototype

```
Stats webrtc::DegradedCall::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002800"></a>

## webrtc::DegradedCall::trials

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 96 · prototype

```
const FieldTrialsView & webrtc::DegradedCall::trials() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002801"></a>

## webrtc::DegradedCall::network_thread

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 98 · prototype

```
TaskQueueBase * webrtc::DegradedCall::network_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002802"></a>

## webrtc::DegradedCall::worker_thread

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 99 · prototype

```
TaskQueueBase * webrtc::DegradedCall::worker_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002803"></a>

## webrtc::DegradedCall::SignalChannelNetworkState

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 101 · prototype

```
void webrtc::DegradedCall::SignalChannelNetworkState(MediaType media,NetworkState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002804"></a>

## webrtc::DegradedCall::OnAudioTransportOverheadChanged

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 102 · prototype

```
void webrtc::DegradedCall::OnAudioTransportOverheadChanged(int transport_overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002805"></a>

## webrtc::DegradedCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 104 · prototype

```
void webrtc::DegradedCall::OnLocalSsrcUpdated(AudioReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002806"></a>

## webrtc::DegradedCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 106 · prototype

```
void webrtc::DegradedCall::OnLocalSsrcUpdated(VideoReceiveStreamInterface & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002807"></a>

## webrtc::DegradedCall::OnLocalSsrcUpdated

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 108 · prototype

```
void webrtc::DegradedCall::OnLocalSsrcUpdated(FlexfecReceiveStream & stream,uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002808"></a>

## webrtc::DegradedCall::OnUpdateSyncGroup

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 110 · prototype

```
void webrtc::DegradedCall::OnUpdateSyncGroup(AudioReceiveStreamInterface & stream,absl::string_view sync_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002809"></a>

## webrtc::DegradedCall::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 112 · prototype

```
void webrtc::DegradedCall::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002810"></a>

## webrtc::DegradedCall::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 116 · prototype

```
DeliveryStatus webrtc::DegradedCall::DeliverPacket(MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Комментарий исходника

```
Implements PacketReceiver.
```

<a id="sym-2002811"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::FakeNetworkPipeOnTaskQueue

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 123 · prototype

```
webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::FakeNetworkPipeOnTaskQueue(TaskQueueBase * task_queue,rtc::scoped_refptr<PendingTaskSafetyFlag> call_alive,Clock * clock,std::unique_ptr<NetworkBehaviorInterface> network_behavior)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002812"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::SendRtp

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 129 · prototype

```
void webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options,Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002813"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 133 · prototype

```
void webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::SendRtcp(const uint8_t * packet,size_t length,Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002814"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::AddActiveTransport

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 135 · prototype

```
void webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::AddActiveTransport(Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002815"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::RemoveActiveTransport

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 136 · prototype

```
void webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::RemoveActiveTransport(Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002816"></a>

## webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::Process

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 141 · prototype

```
bool webrtc::DegradedCall::FakeNetworkPipeOnTaskQueue::Process()
```

Комментарий исходника

```
Try to process packets on the fake network queue.
Returns true if call resulted in a delayed process, false if queue empty.
```

<a id="sym-2002817"></a>

## webrtc::DegradedCall::ThreadedPacketReceiver::ThreadedPacketReceiver

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 152 · prototype

```
webrtc::DegradedCall::ThreadedPacketReceiver::ThreadedPacketReceiver(webrtc::TaskQueueBase * worker_thread,webrtc::TaskQueueBase * network_thread,rtc::scoped_refptr<PendingTaskSafetyFlag> call_alive,PacketReceiver * receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002818"></a>

## webrtc::DegradedCall::ThreadedPacketReceiver::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 158 · prototype

```
DeliveryStatus webrtc::DegradedCall::ThreadedPacketReceiver::DeliverPacket(MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002819"></a>

## webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::FakeNetworkPipeTransportAdapter

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 175 · prototype

```
webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::FakeNetworkPipeTransportAdapter(FakeNetworkPipeOnTaskQueue * fake_network,Call * call,Clock * clock,Transport * real_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002820"></a>

## webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::~FakeNetworkPipeTransportAdapter

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 179 · prototype

```
webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::~FakeNetworkPipeTransportAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002821"></a>

## webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::SendRtp

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 181 · prototype

```
bool webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002822"></a>

## webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 184 · prototype

```
bool webrtc::DegradedCall::FakeNetworkPipeTransportAdapter::SendRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002823"></a>

## webrtc::DegradedCall::SetClientBitratePreferences

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 193 · prototype

```
void webrtc::DegradedCall::SetClientBitratePreferences(const webrtc::BitrateSettings & preferences)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002824"></a>

## webrtc::DegradedCall::UpdateSendNetworkConfig

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 195 · prototype

```
void webrtc::DegradedCall::UpdateSendNetworkConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002825"></a>

## webrtc::DegradedCall::UpdateReceiveNetworkConfig

Source/ThirdParty/WebRTC/5414/Include/call/degraded_call.h, строка 196 · prototype

```
void webrtc::DegradedCall::UpdateReceiveNetworkConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002826"></a>

## webrtc::NetworkPacket::NetworkPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 37 · prototype

```
webrtc::NetworkPacket::NetworkPacket(rtc::CopyOnWriteBuffer packet,int64_t send_time,int64_t arrival_time,absl::optional<PacketOptions> packet_options,bool is_rtcp,MediaType media_type,absl::optional<int64_t> packet_time_us,Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002827"></a>

## webrtc::NetworkPacket::NetworkPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 47 · prototype

```
webrtc::NetworkPacket::NetworkPacket(const NetworkPacket &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002828"></a>

## webrtc::NetworkPacket::~NetworkPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 48 · prototype

```
webrtc::NetworkPacket::~NetworkPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002829"></a>

## webrtc::NetworkPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 49 · prototype

```
NetworkPacket & webrtc::NetworkPacket::operator =(const NetworkPacket &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002830"></a>

## webrtc::NetworkPacket::NetworkPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 51 · prototype

```
webrtc::NetworkPacket::NetworkPacket(NetworkPacket &&)
```

Комментарий исходника

```
Allow move constructor/assignment, so that we can use in stl containers.
```

<a id="sym-2002831"></a>

## webrtc::NetworkPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 52 · prototype

```
NetworkPacket & webrtc::NetworkPacket::operator =(NetworkPacket &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002832"></a>

## webrtc::NetworkPacket::data

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 54 · function

```
const uint8_t * webrtc::NetworkPacket::data() const
```

Возвращает результат packet_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает packet_.data()
```

<a id="sym-2002833"></a>

## webrtc::NetworkPacket::data_length

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 55 · function

```
size_t webrtc::NetworkPacket::data_length() const
```

Возвращает результат packet_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает packet_.size()
```

<a id="sym-2002834"></a>

## webrtc::NetworkPacket::raw_packet

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 56 · function

```
rtc::CopyOnWriteBuffer * webrtc::NetworkPacket::raw_packet()
```

Применяет унарный оператор & к packet_ и возвращает результат.

AST · строки 56–56

```
56 Возвращает &packet_
```

<a id="sym-2002835"></a>

## webrtc::NetworkPacket::send_time

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 57 · function

```
int64_t webrtc::NetworkPacket::send_time() const
```

AST · строки 57–57

```
57 Возвращает send_time_
```

<a id="sym-2002836"></a>

## webrtc::NetworkPacket::arrival_time

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 58 · function

```
int64_t webrtc::NetworkPacket::arrival_time() const
```

AST · строки 58–58

```
58 Возвращает arrival_time_
```

<a id="sym-2002837"></a>

## webrtc::NetworkPacket::IncrementArrivalTime

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 59 · function

```
void webrtc::NetworkPacket::IncrementArrivalTime(int64_t extra_delay)
```

AST · строки 59–61

```
60 Обновляет arrival_time_ операцией += с extra_delay
```

<a id="sym-2002838"></a>

## webrtc::NetworkPacket::packet_options

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 62 · function

```
PacketOptions webrtc::NetworkPacket::packet_options() const
```

AST · строки 62–64

```
63 Возвращает packet_options_.value_or(PacketOptions())
```

<a id="sym-2002839"></a>

## webrtc::NetworkPacket::is_rtcp

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 65 · function

```
bool webrtc::NetworkPacket::is_rtcp() const
```

AST · строки 65–65

```
65 Возвращает is_rtcp_
```

<a id="sym-2002840"></a>

## webrtc::NetworkPacket::media_type

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 66 · function

```
MediaType webrtc::NetworkPacket::media_type() const
```

AST · строки 66–66

```
66 Возвращает media_type_
```

<a id="sym-2002841"></a>

## webrtc::NetworkPacket::packet_time_us

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 67 · function

```
absl::optional<int64_t> webrtc::NetworkPacket::packet_time_us() const
```

AST · строки 67–67

```
67 Возвращает packet_time_us_
```

<a id="sym-2002842"></a>

## webrtc::NetworkPacket::transport

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 68 · function

```
Transport * webrtc::NetworkPacket::transport() const
```

AST · строки 68–68

```
68 Возвращает transport_
```

<a id="sym-2002843"></a>

## webrtc::FakeNetworkPipe::FakeNetworkPipe

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 94 · prototype

```
webrtc::FakeNetworkPipe::FakeNetworkPipe(Clock * clock,std::unique_ptr<NetworkBehaviorInterface> network_behavior)
```

Комментарий исходника

```
Will keep `network_behavior` alive while pipe is alive itself.
```

<a id="sym-2002844"></a>

## webrtc::FakeNetworkPipe::FakeNetworkPipe

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 96 · prototype

```
webrtc::FakeNetworkPipe::FakeNetworkPipe(Clock * clock,std::unique_ptr<NetworkBehaviorInterface> network_behavior,PacketReceiver * receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002845"></a>

## webrtc::FakeNetworkPipe::FakeNetworkPipe

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 99 · prototype

```
webrtc::FakeNetworkPipe::FakeNetworkPipe(Clock * clock,std::unique_ptr<NetworkBehaviorInterface> network_behavior,PacketReceiver * receiver,uint64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002846"></a>

## webrtc::FakeNetworkPipe::FakeNetworkPipe

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 105 · prototype

```
webrtc::FakeNetworkPipe::FakeNetworkPipe(Clock * clock,std::unique_ptr<NetworkBehaviorInterface> network_behavior,Transport * transport)
```

Комментарий исходника

```
Use this constructor if you plan to insert packets using SendRt[c?]p().
```

<a id="sym-2002847"></a>

## webrtc::FakeNetworkPipe::FakeNetworkPipe

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 111 · prototype

```
webrtc::FakeNetworkPipe::FakeNetworkPipe(const FakeNetworkPipe &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002848"></a>

## webrtc::FakeNetworkPipe::operator =

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 112 · prototype

```
FakeNetworkPipe & webrtc::FakeNetworkPipe::operator =(const FakeNetworkPipe &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002849"></a>

## webrtc::FakeNetworkPipe::SetClockOffset

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 114 · prototype

```
void webrtc::FakeNetworkPipe::SetClockOffset(int64_t offset_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002850"></a>

## webrtc::FakeNetworkPipe::SetReceiver

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 117 · prototype

```
void webrtc::FakeNetworkPipe::SetReceiver(PacketReceiver * receiver)
```

Комментарий исходника

```
Must not be called in parallel with DeliverPacket or Process.
```

<a id="sym-2002851"></a>

## webrtc::FakeNetworkPipe::AddActiveTransport

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 122 · prototype

```
void webrtc::FakeNetworkPipe::AddActiveTransport(Transport * transport)
```

Комментарий исходника

```
Adds/subtracts references to Transport instances. If a Transport is
destroyed we cannot use to forward a potential delayed packet, these
methods are used to maintain a map of which instances are live.
```

<a id="sym-2002852"></a>

## webrtc::FakeNetworkPipe::RemoveActiveTransport

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 123 · prototype

```
void webrtc::FakeNetworkPipe::RemoveActiveTransport(Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002853"></a>

## webrtc::FakeNetworkPipe::SendRtp

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 129 · prototype

```
bool webrtc::FakeNetworkPipe::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options)
```

Комментарий исходника

```
Implements Transport interface. When/if packets are delivered, they will
be passed to the transport instance given in SetReceiverTransport(). These
methods should only be called if a Transport instance was provided in the
constructor.
```

<a id="sym-2002854"></a>

## webrtc::FakeNetworkPipe::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 132 · prototype

```
bool webrtc::FakeNetworkPipe::SendRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002855"></a>

## webrtc::FakeNetworkPipe::SendRtp

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 137 · prototype

```
bool webrtc::FakeNetworkPipe::SendRtp(const uint8_t * packet,size_t length,const PacketOptions & options,Transport * transport)
```

Комментарий исходника

```
Methods for use with Transport interface. When/if packets are delivered,
they will be passed to the instance specified by the `transport` parameter.
Note that that instance must be in the map of active transports.
```

<a id="sym-2002856"></a>

## webrtc::FakeNetworkPipe::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 141 · prototype

```
bool webrtc::FakeNetworkPipe::SendRtcp(const uint8_t * packet,size_t length,Transport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002857"></a>

## webrtc::FakeNetworkPipe::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 148 · prototype

```
PacketReceiver::DeliveryStatus webrtc::FakeNetworkPipe::DeliverPacket(MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Комментарий исходника

```
Implements the PacketReceiver interface. When/if packets are delivered,
they will be passed directly to the receiver instance given in
SetReceiver(), without passing through a Demuxer. The receive time
will be increased by the amount of time the packet spent in the
fake network pipe.
```

<a id="sym-2002858"></a>

## webrtc::FakeNetworkPipe::Process

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 158 · prototype

```
void webrtc::FakeNetworkPipe::Process()
```

Комментарий исходника

```
Processes the network queues and trigger PacketReceiver::IncomingPacket for
packets ready to be delivered.
```

<a id="sym-2002859"></a>

## webrtc::FakeNetworkPipe::TimeUntilNextProcess

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 159 · prototype

```
absl::optional<int64_t> webrtc::FakeNetworkPipe::TimeUntilNextProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002860"></a>

## webrtc::FakeNetworkPipe::PercentageLoss

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 162 · prototype

```
float webrtc::FakeNetworkPipe::PercentageLoss()
```

Комментарий исходника

```
Get statistics.
```

<a id="sym-2002861"></a>

## webrtc::FakeNetworkPipe::AverageDelay

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 163 · prototype

```
int webrtc::FakeNetworkPipe::AverageDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002862"></a>

## webrtc::FakeNetworkPipe::DroppedPackets

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 164 · prototype

```
size_t webrtc::FakeNetworkPipe::DroppedPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002863"></a>

## webrtc::FakeNetworkPipe::SentPackets

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 165 · prototype

```
size_t webrtc::FakeNetworkPipe::SentPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002864"></a>

## webrtc::FakeNetworkPipe::ResetStats

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 166 · prototype

```
void webrtc::FakeNetworkPipe::ResetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002865"></a>

## webrtc::FakeNetworkPipe::DeliverPacketWithLock

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 169 · prototype

```
void webrtc::FakeNetworkPipe::DeliverPacketWithLock(NetworkPacket * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002866"></a>

## webrtc::FakeNetworkPipe::GetTimeInMicroseconds

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 170 · prototype

```
int64_t webrtc::FakeNetworkPipe::GetTimeInMicroseconds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002867"></a>

## webrtc::FakeNetworkPipe::ShouldProcess

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 171 · prototype

```
bool webrtc::FakeNetworkPipe::ShouldProcess(int64_t time_now_us) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002868"></a>

## webrtc::FakeNetworkPipe::SetTimeToNextProcess

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 172 · prototype

```
void webrtc::FakeNetworkPipe::SetTimeToNextProcess(int64_t skip_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002869"></a>

## webrtc::FakeNetworkPipe::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 178 · prototype

```
webrtc::FakeNetworkPipe::StoredPacket::StoredPacket(NetworkPacket && packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002870"></a>

## webrtc::FakeNetworkPipe::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 179 · prototype

```
webrtc::FakeNetworkPipe::StoredPacket::StoredPacket(StoredPacket &&)
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002871"></a>

## webrtc::FakeNetworkPipe::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 180 · prototype

```
webrtc::FakeNetworkPipe::StoredPacket::StoredPacket(const StoredPacket &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002872"></a>

## webrtc::FakeNetworkPipe::StoredPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 181 · prototype

```
StoredPacket & webrtc::FakeNetworkPipe::StoredPacket::operator =(const StoredPacket &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002873"></a>

## webrtc::FakeNetworkPipe::StoredPacket::StoredPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 182 · prototype

```
webrtc::FakeNetworkPipe::StoredPacket::StoredPacket()
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002874"></a>

## webrtc::FakeNetworkPipe::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 187 · prototype

```
bool webrtc::FakeNetworkPipe::EnqueuePacket(rtc::CopyOnWriteBuffer packet,absl::optional<PacketOptions> options,bool is_rtcp,MediaType media_type,absl::optional<int64_t> packet_time_us)
```

Комментарий исходника

```
Returns true if enqueued, or false if packet was dropped. Use this method
when enqueueing packets that should be received by PacketReceiver instance.
```

<a id="sym-2002875"></a>

## webrtc::FakeNetworkPipe::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 195 · prototype

```
bool webrtc::FakeNetworkPipe::EnqueuePacket(rtc::CopyOnWriteBuffer packet,absl::optional<PacketOptions> options,bool is_rtcp,Transport * transport)
```

Комментарий исходника

```
Returns true if enqueued, or false if packet was dropped. Use this method
when enqueueing packets that should be received by Transport instance.
```

<a id="sym-2002876"></a>

## webrtc::FakeNetworkPipe::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 200 · prototype

```
bool webrtc::FakeNetworkPipe::EnqueuePacket(NetworkPacket && net_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002877"></a>

## webrtc::FakeNetworkPipe::DeliverNetworkPacket

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 203 · prototype

```
void webrtc::FakeNetworkPipe::DeliverNetworkPacket(NetworkPacket * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002878"></a>

## webrtc::FakeNetworkPipe::HasReceiver

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 205 · prototype

```
bool webrtc::FakeNetworkPipe::HasReceiver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002879"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 211 · prototype

```
PacketReceiver * receiver_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(config_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002880"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 222 · prototype

```
std::deque<StoredPacket> packets_in_flight_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(process_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Packets  are added at the back of the deque, this makes the deque ordered
by increasing send time. The common case when removing packets from the
deque is removing early packets, which will be close to the front of the
deque. This makes finding the packets in the deque efficient in the common
case.
```

<a id="sym-2002881"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 224 · prototype

```
int64_t clock_offset_ms_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(config_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002882"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 227 · prototype

```
size_t dropped_packets_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(process_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Statistics.
```

<a id="sym-2002883"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 228 · prototype

```
size_t sent_packets_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(process_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002884"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 229 · prototype

```
int64_t total_packet_delay_us_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(process_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002885"></a>

## webrtc::FakeNetworkPipe::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/fake_network_pipe.h, строка 232 · prototype

```
std::map<Transport *,size_t> active_transports_ webrtc::FakeNetworkPipe::RTC_GUARDED_BY(config_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002886"></a>

## webrtc::FlexfecReceiveStream::~FlexfecReceiveStream

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 30 · prototype

```
webrtc::FlexfecReceiveStream::~FlexfecReceiveStream()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2002887"></a>

## webrtc::FlexfecReceiveStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 33 · prototype

```
webrtc::FlexfecReceiveStream::Config::Config(Transport * rtcp_send_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002888"></a>

## webrtc::FlexfecReceiveStream::Config::Config

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 34 · prototype

```
webrtc::FlexfecReceiveStream::Config::Config(const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002889"></a>

## webrtc::FlexfecReceiveStream::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 35 · prototype

```
webrtc::FlexfecReceiveStream::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002890"></a>

## webrtc::FlexfecReceiveStream::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 37 · prototype

```
std::string webrtc::FlexfecReceiveStream::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002891"></a>

## webrtc::FlexfecReceiveStream::Config::IsCompleteAndEnabled

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 41 · prototype

```
bool webrtc::FlexfecReceiveStream::Config::IsCompleteAndEnabled() const
```

Комментарий исходника

```
Returns true if all RTP information is available in order to
enable receiving FlexFEC.
```

<a id="sym-2002892"></a>

## webrtc::FlexfecReceiveStream::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 67 · prototype

```
void webrtc::FlexfecReceiveStream::SetRtcpMode(RtcpMode mode)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002893"></a>

## webrtc::FlexfecReceiveStream::SetPayloadType

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 70 · prototype

```
void webrtc::FlexfecReceiveStream::SetPayloadType(int payload_type)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002894"></a>

## webrtc::FlexfecReceiveStream::payload_type

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream.h, строка 71 · prototype

```
int webrtc::FlexfecReceiveStream::payload_type() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002895"></a>

## webrtc::FlexfecReceiveStreamImpl::FlexfecReceiveStreamImpl

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 36 · prototype

```
webrtc::FlexfecReceiveStreamImpl::FlexfecReceiveStreamImpl(Clock * clock,Config config,RecoveredPacketReceiver * recovered_packet_receiver,RtcpRttStats * rtt_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002896"></a>

## webrtc::FlexfecReceiveStreamImpl::RegisterWithTransport

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 49 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::RegisterWithTransport(RtpStreamReceiverControllerInterface * receiver_controller)
```

Комментарий исходника

```
Called on the network thread to register/unregister with the network
transport.
```

<a id="sym-2002897"></a>

## webrtc::FlexfecReceiveStreamImpl::UnregisterFromTransport

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 54 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::UnregisterFromTransport()
```

Комментарий исходника

```
If registration has previously been done (via `RegisterWithTransport`) then
`UnregisterFromTransport` must be called prior to destruction, on the
network thread.
```

<a id="sym-2002898"></a>

## webrtc::FlexfecReceiveStreamImpl::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 57 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
RtpPacketSinkInterface.
```

<a id="sym-2002899"></a>

## webrtc::FlexfecReceiveStreamImpl::SetPayloadType

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 59 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::SetPayloadType(int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002900"></a>

## webrtc::FlexfecReceiveStreamImpl::payload_type

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 60 · prototype

```
int webrtc::FlexfecReceiveStreamImpl::payload_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002901"></a>

## webrtc::FlexfecReceiveStreamImpl::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 63 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::SetRtpExtensions(std::vector<RtpExtension> extensions)
```

Комментарий исходника

```
ReceiveStreamInterface impl.
```

<a id="sym-2002902"></a>

## webrtc::FlexfecReceiveStreamImpl::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 64 · prototype

```
RtpHeaderExtensionMap webrtc::FlexfecReceiveStreamImpl::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002903"></a>

## webrtc::FlexfecReceiveStreamImpl::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 68 · prototype

```
void webrtc::FlexfecReceiveStreamImpl::SetLocalSsrc(uint32_t local_ssrc)
```

Комментарий исходника

```
Updates the `rtp_video_stream_receiver_`'s `local_ssrc` when the default
sender has been created, changed or removed.
```

<a id="sym-2002904"></a>

## webrtc::FlexfecReceiveStreamImpl::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 70 · function

```
uint32_t webrtc::FlexfecReceiveStreamImpl::remote_ssrc() const
```

AST · строки 70–70

```
70 Возвращает remote_ssrc_
```

<a id="sym-2002905"></a>

## webrtc::FlexfecReceiveStreamImpl::transport_cc

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 72 · function

```
bool webrtc::FlexfecReceiveStreamImpl::transport_cc() const
```

AST · строки 72–75

```
73 Вызывает RTC_DCHECK_RUN_ON(&packet_sequence_checker_)
74 Возвращает transport_cc_
```

<a id="sym-2002906"></a>

## webrtc::FlexfecReceiveStreamImpl::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 77 · function

```
void webrtc::FlexfecReceiveStreamImpl::SetTransportCc(bool transport_cc)
```

AST · строки 77–80

```
78 Вызывает RTC_DCHECK_RUN_ON(&packet_sequence_checker_)
79 Записывает в transport_cc_ значение transport_cc
```

<a id="sym-2002907"></a>

## webrtc::FlexfecReceiveStreamImpl::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 82 · function

```
void webrtc::FlexfecReceiveStreamImpl::SetRtcpMode(RtcpMode mode)
```

AST · строки 82–85

```
83 Вызывает RTC_DCHECK_RUN_ON(&packet_sequence_checker_)
84 Вызывает rtp_rtcp_->SetRTCPStatus(mode)
```

<a id="sym-2002908"></a>

## webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 93 · prototype

```
bool transport_cc_ webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002909"></a>

## webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 97 · prototype

```
int payload_type_ webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
`payload_type_` is initially set to -1, indicating that FlexFec is
disabled.
```

<a id="sym-2002910"></a>

## webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/call/flexfec_receive_stream_impl.h, строка 107 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> rtp_stream_receiver_ webrtc::FlexfecReceiveStreamImpl::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2002911"></a>

## webrtc::PacketReceiver::DeliverPacket

Source/ThirdParty/WebRTC/5414/Include/call/packet_receiver.h, строка 26 · prototype

```
DeliveryStatus webrtc::PacketReceiver::DeliverPacket(MediaType media_type,rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002912"></a>

## webrtc::PacketReceiver::~PacketReceiver

Source/ThirdParty/WebRTC/5414/Include/call/packet_receiver.h, строка 31 · function

```
webrtc::PacketReceiver::~PacketReceiver()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-2002913"></a>

## webrtc::RampUpTester::RampUpTester

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 42 · prototype

```
webrtc::RampUpTester::RampUpTester(size_t num_video_streams,size_t num_audio_streams,size_t num_flexfec_streams,unsigned int start_bitrate_bps,int64_t min_run_time_ms,absl::string_view extension_type,bool rtx,bool red,bool report_perf_stats,TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002914"></a>

## webrtc::RampUpTester::GetNumVideoStreams

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 54 · prototype

```
size_t webrtc::RampUpTester::GetNumVideoStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002915"></a>

## webrtc::RampUpTester::GetNumAudioStreams

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 55 · prototype

```
size_t webrtc::RampUpTester::GetNumAudioStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002916"></a>

## webrtc::RampUpTester::GetNumFlexfecStreams

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 56 · prototype

```
size_t webrtc::RampUpTester::GetNumFlexfecStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002917"></a>

## webrtc::RampUpTester::PerformTest

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 58 · prototype

```
void webrtc::RampUpTester::PerformTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002918"></a>

## webrtc::RampUpTester::PollStats

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 61 · prototype

```
void webrtc::RampUpTester::PollStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002919"></a>

## webrtc::RampUpTester::AccumulateStats

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 63 · prototype

```
void webrtc::RampUpTester::AccumulateStats(const VideoSendStream::StreamStats & stream,size_t * total_packets_sent,size_t * total_sent,size_t * padding_sent,size_t * media_sent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002920"></a>

## webrtc::RampUpTester::ReportResult

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 69 · prototype

```
void webrtc::RampUpTester::ReportResult(absl::string_view measurement,size_t value,test::Unit unit,test::ImprovementDirection improvement_direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002921"></a>

## webrtc::RampUpTester::TriggerTestDone

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 73 · prototype

```
void webrtc::RampUpTester::TriggerTestDone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002922"></a>

## webrtc::RampUpTester::ModifySenderBitrateConfig

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 92 · prototype

```
void webrtc::RampUpTester::ModifySenderBitrateConfig(BitrateConstraints * bitrate_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002923"></a>

## webrtc::RampUpTester::OnVideoStreamsCreated

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 93 · prototype

```
void webrtc::RampUpTester::OnVideoStreamsCreated(VideoSendStream * send_stream,const std::vector<VideoReceiveStreamInterface * > & receive_streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002924"></a>

## webrtc::RampUpTester::CreateSendTransport

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 96 · prototype

```
std::unique_ptr<test::PacketTransport> webrtc::RampUpTester::CreateSendTransport(TaskQueueBase * task_queue,Call * sender_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002925"></a>

## webrtc::RampUpTester::ModifyVideoConfigs

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 99 · prototype

```
void webrtc::RampUpTester::ModifyVideoConfigs(VideoSendStream::Config * send_config,std::vector<VideoReceiveStreamInterface::Config> * receive_configs,VideoEncoderConfig * encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002926"></a>

## webrtc::RampUpTester::ModifyAudioConfigs

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 103 · prototype

```
void webrtc::RampUpTester::ModifyAudioConfigs(AudioSendStream::Config * send_config,std::vector<AudioReceiveStreamInterface::Config> * receive_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002927"></a>

## webrtc::RampUpTester::ModifyFlexfecConfigs

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 106 · prototype

```
void webrtc::RampUpTester::ModifyFlexfecConfigs(std::vector<FlexfecReceiveStream::Config> * receive_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002928"></a>

## webrtc::RampUpTester::OnCallsCreated

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 108 · prototype

```
void webrtc::RampUpTester::OnCallsCreated(Call * sender_call,Call * receiver_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002929"></a>

## webrtc::RampUpDownUpTester::RampUpDownUpTester

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 128 · prototype

```
webrtc::RampUpDownUpTester::RampUpDownUpTester(size_t num_video_streams,size_t num_audio_streams,size_t num_flexfec_streams,unsigned int start_bitrate_bps,absl::string_view extension_type,bool rtx,bool red,const std::vector<int> & loss_rates,bool report_perf_stats,TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002930"></a>

## webrtc::RampUpDownUpTester::PollStats

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 141 · prototype

```
void webrtc::RampUpDownUpTester::PollStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002931"></a>

## webrtc::RampUpDownUpTester::ModifyReceiverBitrateConfig

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 152 · prototype

```
void webrtc::RampUpDownUpTester::ModifyReceiverBitrateConfig(BitrateConstraints * bitrate_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002932"></a>

## webrtc::RampUpDownUpTester::GetModifierString

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 154 · prototype

```
std::string webrtc::RampUpDownUpTester::GetModifierString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002933"></a>

## webrtc::RampUpDownUpTester::GetExpectedHighBitrate

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 155 · prototype

```
int webrtc::RampUpDownUpTester::GetExpectedHighBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002934"></a>

## webrtc::RampUpDownUpTester::GetHighLinkCapacity

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 156 · prototype

```
int webrtc::RampUpDownUpTester::GetHighLinkCapacity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002935"></a>

## webrtc::RampUpDownUpTester::GetFecBytes

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 157 · prototype

```
size_t webrtc::RampUpDownUpTester::GetFecBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002936"></a>

## webrtc::RampUpDownUpTester::ExpectingFec

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 158 · prototype

```
bool webrtc::RampUpDownUpTester::ExpectingFec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002937"></a>

## webrtc::RampUpDownUpTester::EvolveTestState

Source/ThirdParty/WebRTC/5414/Include/call/rampup_tests.h, строка 159 · prototype

```
void webrtc::RampUpDownUpTester::EvolveTestState(int bitrate_bps,bool suspended)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002938"></a>

## webrtc::ReceiveStreamInterface::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 59 · prototype

```
void webrtc::ReceiveStreamInterface::SetRtpExtensions(std::vector<RtpExtension> extensions)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002939"></a>

## webrtc::ReceiveStreamInterface::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 60 · prototype

```
RtpHeaderExtensionMap webrtc::ReceiveStreamInterface::GetRtpExtensionMap() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002940"></a>

## webrtc::ReceiveStreamInterface::transport_cc

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 68 · prototype

```
bool webrtc::ReceiveStreamInterface::transport_cc() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002941"></a>

## webrtc::ReceiveStreamInterface::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 70 · prototype

```
void webrtc::ReceiveStreamInterface::SetTransportCc(bool transport_cc)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002942"></a>

## webrtc::ReceiveStreamInterface::~ReceiveStreamInterface

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 73 · function

```
webrtc::ReceiveStreamInterface::~ReceiveStreamInterface()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2002943"></a>

## webrtc::MediaReceiveStreamInterface::Start

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 81 · prototype

```
void webrtc::MediaReceiveStreamInterface::Start()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002944"></a>

## webrtc::MediaReceiveStreamInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 87 · prototype

```
void webrtc::MediaReceiveStreamInterface::Stop()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002945"></a>

## webrtc::MediaReceiveStreamInterface::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 89 · prototype

```
void webrtc::MediaReceiveStreamInterface::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002946"></a>

## webrtc::MediaReceiveStreamInterface::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 93 · prototype

```
void webrtc::MediaReceiveStreamInterface::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002947"></a>

## webrtc::MediaReceiveStreamInterface::GetSources

Source/ThirdParty/WebRTC/5414/Include/call/receive_stream.h, строка 96 · prototype

```
std::vector<RtpSource> webrtc::MediaReceiveStreamInterface::GetSources() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2002948"></a>

## webrtc::ReceiveTimeCalculatorConfig::ReceiveTimeCalculatorConfig

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 24 · prototype

```
webrtc::ReceiveTimeCalculatorConfig::ReceiveTimeCalculatorConfig(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002949"></a>

## webrtc::ReceiveTimeCalculatorConfig::ReceiveTimeCalculatorConfig

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 25 · prototype

```
webrtc::ReceiveTimeCalculatorConfig::ReceiveTimeCalculatorConfig(const ReceiveTimeCalculatorConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002950"></a>

## webrtc::ReceiveTimeCalculatorConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 26 · prototype

```
ReceiveTimeCalculatorConfig & webrtc::ReceiveTimeCalculatorConfig::operator =(const ReceiveTimeCalculatorConfig &)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2002951"></a>

## webrtc::ReceiveTimeCalculatorConfig::~ReceiveTimeCalculatorConfig

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 28 · prototype

```
webrtc::ReceiveTimeCalculatorConfig::~ReceiveTimeCalculatorConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002952"></a>

## webrtc::ReceiveTimeCalculator::CreateFromFieldTrial

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 45 · prototype

```
std::unique_ptr<ReceiveTimeCalculator> webrtc::ReceiveTimeCalculator::CreateFromFieldTrial(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002953"></a>

## webrtc::ReceiveTimeCalculator::ReceiveTimeCalculator

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 47 · prototype

```
webrtc::ReceiveTimeCalculator::ReceiveTimeCalculator(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002954"></a>

## webrtc::ReceiveTimeCalculator::ReconcileReceiveTimes

Source/ThirdParty/WebRTC/5414/Include/call/receive_time_calculator.h, строка 48 · prototype

```
int64_t webrtc::ReceiveTimeCalculator::ReconcileReceiveTimes(int64_t packet_time_us_,int64_t system_time_us_,int64_t safe_time_us_)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002955"></a>

## webrtc::RtpBitrateConfigurator::RtpBitrateConfigurator

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 24 · prototype

```
webrtc::RtpBitrateConfigurator::RtpBitrateConfigurator(const BitrateConstraints & bitrate_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002956"></a>

## webrtc::RtpBitrateConfigurator::~RtpBitrateConfigurator

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 25 · prototype

```
webrtc::RtpBitrateConfigurator::~RtpBitrateConfigurator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002957"></a>

## webrtc::RtpBitrateConfigurator::RtpBitrateConfigurator

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 27 · prototype

```
webrtc::RtpBitrateConfigurator::RtpBitrateConfigurator(const RtpBitrateConfigurator &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002958"></a>

## webrtc::RtpBitrateConfigurator::operator =

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 28 · prototype

```
RtpBitrateConfigurator & webrtc::RtpBitrateConfigurator::operator =(const RtpBitrateConfigurator &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2002959"></a>

## webrtc::RtpBitrateConfigurator::GetConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 30 · prototype

```
BitrateConstraints webrtc::RtpBitrateConfigurator::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002960"></a>

## webrtc::RtpBitrateConfigurator::UpdateWithSdpParameters

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 39 · prototype

```
absl::optional<BitrateConstraints> webrtc::RtpBitrateConfigurator::UpdateWithSdpParameters(const BitrateConstraints & bitrate_config_)
```

Комментарий исходника

```
The greater min and smaller max set by this and SetClientBitratePreferences
will be used. The latest non-negative start value from either call will be
used. Specifying a start bitrate (>0) will reset the current bitrate
estimate. This is due to how the 'x-google-start-bitrate' flag is currently
implemented. Passing -1 leaves the start bitrate unchanged. Behavior is not
guaranteed for other negative values or 0.
The optional return value is set with new configuration if it was updated.
```

<a id="sym-2002961"></a>

## webrtc::RtpBitrateConfigurator::UpdateWithClientPreferences

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 48 · prototype

```
absl::optional<BitrateConstraints> webrtc::RtpBitrateConfigurator::UpdateWithClientPreferences(const BitrateSettings & bitrate_mask)
```

Комментарий исходника

```
The greater min and smaller max set by this and SetSdpBitrateParameters
will be used. The latest non-negative start value form either call will be
used. Specifying a start bitrate will reset the current bitrate estimate.
Assumes 0 <= min <= start <= max holds for set parameters.
Update the bitrate configuration
The optional return value is set with new configuration if it was updated.
```

<a id="sym-2002962"></a>

## webrtc::RtpBitrateConfigurator::UpdateWithRelayCap

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 52 · prototype

```
absl::optional<BitrateConstraints> webrtc::RtpBitrateConfigurator::UpdateWithRelayCap(DataRate cap)
```

Комментарий исходника

```
Apply a cap for relayed calls.
```

<a id="sym-2002963"></a>

## webrtc::RtpBitrateConfigurator::UpdateConstraints

Source/ThirdParty/WebRTC/5414/Include/call/rtp_bitrate_configurator.h, строка 57 · prototype

```
absl::optional<BitrateConstraints> webrtc::RtpBitrateConfigurator::UpdateConstraints(const absl::optional<int> & new_start)
```

Комментарий исходника

```
Applies update to the BitrateConstraints cached in `config_`, resetting
with `new_start` if set.
```

<a id="sym-2002964"></a>

## webrtc::LntfConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 34 · prototype

```
std::string webrtc::LntfConfig::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002965"></a>

## webrtc::NackConfig::NackConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 41 · function

```
webrtc::NackConfig::NackConfig()
```

AST · строки 41–41

```
41 Инициализирует — : rtp_history_ms(0)
41 Пустое тело функции.
```

<a id="sym-2002966"></a>

## webrtc::NackConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 42 · prototype

```
std::string webrtc::NackConfig::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002967"></a>

## webrtc::UlpfecConfig::UlpfecConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 53 · function

```
webrtc::UlpfecConfig::UlpfecConfig()
```

AST · строки 53–56

```
54 Инициализирует — : ulpfec_payload_type(-1), red_payload_type(-1), red_rtx_payload_type(-1)
56 Пустое тело функции.
```

<a id="sym-2002968"></a>

## webrtc::UlpfecConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 57 · prototype

```
std::string webrtc::UlpfecConfig::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002969"></a>

## webrtc::UlpfecConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 58 · prototype

```
bool webrtc::UlpfecConfig::operator ==(const UlpfecConfig & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002970"></a>

## webrtc::RtpConfig::RtpConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 72 · prototype

```
webrtc::RtpConfig::RtpConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002971"></a>

## webrtc::RtpConfig::RtpConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 73 · prototype

```
webrtc::RtpConfig::RtpConfig(const RtpConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002972"></a>

## webrtc::RtpConfig::~RtpConfig

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 74 · prototype

```
webrtc::RtpConfig::~RtpConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002973"></a>

## webrtc::RtpConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 75 · prototype

```
std::string webrtc::RtpConfig::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002974"></a>

## webrtc::RtpConfig::Flexfec::Flexfec

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 127 · prototype

```
webrtc::RtpConfig::Flexfec::Flexfec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002975"></a>

## webrtc::RtpConfig::Flexfec::Flexfec

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 128 · prototype

```
webrtc::RtpConfig::Flexfec::Flexfec(const Flexfec &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002976"></a>

## webrtc::RtpConfig::Flexfec::~Flexfec

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 129 · prototype

```
webrtc::RtpConfig::Flexfec::~Flexfec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002977"></a>

## webrtc::RtpConfig::Rtx::Rtx

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 148 · prototype

```
webrtc::RtpConfig::Rtx::Rtx()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002978"></a>

## webrtc::RtpConfig::Rtx::Rtx

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 149 · prototype

```
webrtc::RtpConfig::Rtx::Rtx(const Rtx &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2002979"></a>

## webrtc::RtpConfig::Rtx::~Rtx

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 150 · prototype

```
webrtc::RtpConfig::Rtx::~Rtx()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002980"></a>

## webrtc::RtpConfig::Rtx::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 151 · prototype

```
std::string webrtc::RtpConfig::Rtx::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002981"></a>

## webrtc::RtpConfig::IsMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 162 · prototype

```
bool webrtc::RtpConfig::IsMediaSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002982"></a>

## webrtc::RtpConfig::IsRtxSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 163 · prototype

```
bool webrtc::RtpConfig::IsRtxSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002983"></a>

## webrtc::RtpConfig::IsFlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 164 · prototype

```
bool webrtc::RtpConfig::IsFlexfecSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002984"></a>

## webrtc::RtpConfig::GetRtxSsrcAssociatedWithMediaSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 165 · prototype

```
absl::optional<uint32_t> webrtc::RtpConfig::GetRtxSsrcAssociatedWithMediaSsrc(uint32_t media_ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002985"></a>

## webrtc::RtpConfig::GetMediaSsrcAssociatedWithRtxSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 167 · prototype

```
uint32_t webrtc::RtpConfig::GetMediaSsrcAssociatedWithRtxSsrc(uint32_t rtx_ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002986"></a>

## webrtc::RtpConfig::GetMediaSsrcAssociatedWithFlexfecSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 168 · prototype

```
uint32_t webrtc::RtpConfig::GetMediaSsrcAssociatedWithFlexfecSsrc(uint32_t flexfec_ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002987"></a>

## webrtc::RtpConfig::GetRidForSsrc

Source/ThirdParty/WebRTC/5414/Include/call/rtp_config.h, строка 169 · prototype

```
absl::optional<std::string> webrtc::RtpConfig::GetRidForSsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002988"></a>

## webrtc::RtpDemuxerCriteria::RtpDemuxerCriteria

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 32 · prototype

```
webrtc::RtpDemuxerCriteria::RtpDemuxerCriteria(absl::string_view mid,absl::string_view rsid=absl::string_view ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2002989"></a>

## webrtc::RtpDemuxerCriteria::RtpDemuxerCriteria

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 34 · prototype

```
webrtc::RtpDemuxerCriteria::RtpDemuxerCriteria()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002990"></a>

## webrtc::RtpDemuxerCriteria::~RtpDemuxerCriteria

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 35 · prototype

```
webrtc::RtpDemuxerCriteria::~RtpDemuxerCriteria()
```

Реализация для этой записи пока не установлена.

<a id="sym-2002991"></a>

## webrtc::RtpDemuxerCriteria::operator ==

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 37 · prototype

```
bool webrtc::RtpDemuxerCriteria::operator ==(const RtpDemuxerCriteria & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002992"></a>

## webrtc::RtpDemuxerCriteria::operator !=

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 38 · prototype

```
bool webrtc::RtpDemuxerCriteria::operator !=(const RtpDemuxerCriteria & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2002993"></a>

## webrtc::RtpDemuxerCriteria::mid

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 41 · function

```
const std::string & webrtc::RtpDemuxerCriteria::mid() const
```

Границы Ctags · строки 41–41

```
41 Возвращает mid_
```

<a id="sym-2002994"></a>

## webrtc::RtpDemuxerCriteria::ToString

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 44 · prototype

```
std::string webrtc::RtpDemuxerCriteria::ToString() const
```

Комментарий исходника

```
Return string representation of demux criteria to facilitate logging
```

<a id="sym-2002995"></a>

## webrtc::RtpDemuxerCriteria::rsid

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 51 · function

```
const std::string & webrtc::RtpDemuxerCriteria::rsid() const
```

Границы Ctags · строки 51–51

```
51 Возвращает rsid_
```

<a id="sym-2002996"></a>

## webrtc::RtpDemuxerCriteria::ssrcs

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 54 · function

```
const flat_set<uint32_t> & webrtc::RtpDemuxerCriteria::ssrcs() const
```

Границы Ctags · строки 54–54

```
54 Возвращает ssrcs_
```

<a id="sym-2002997"></a>

## webrtc::RtpDemuxerCriteria::ssrcs

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 57 · function

```
flat_set<uint32_t> & webrtc::RtpDemuxerCriteria::ssrcs()
```

Границы Ctags · строки 57–57

```
57 Возвращает ssrcs_
```

<a id="sym-2002998"></a>

## webrtc::RtpDemuxerCriteria::payload_types

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 60 · function

```
const flat_set<uint8_t> & webrtc::RtpDemuxerCriteria::payload_types() const
```

Границы Ctags · строки 60–60

```
60 Возвращает payload_types_
```

<a id="sym-2002999"></a>

## webrtc::RtpDemuxerCriteria::payload_types

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 63 · function

```
flat_set<uint8_t> & webrtc::RtpDemuxerCriteria::payload_types()
```

Границы Ctags · строки 63–63

```
63 Возвращает payload_types_
```

<a id="sym-2003000"></a>

## webrtc::RtpDemuxer::DescribePacket

Source/ThirdParty/WebRTC/5414/Include/call/rtp_demuxer.h, строка 118 · prototype

```
std::string webrtc::RtpDemuxer::DescribePacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Returns a string that contains all the attributes of the given packet
relevant for demuxing.
```

