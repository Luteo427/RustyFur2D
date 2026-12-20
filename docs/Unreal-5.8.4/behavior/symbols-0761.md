# Записи 760001–761000

[По модулям](README.md) · [Предыдущий том](symbols-0760.md) · [Следующий том](symbols-0762.md)

<a id="sym-760001"></a>

## TfAnyUniquePtr::~TfAnyUniquePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 64 · function

```
TfAnyUniquePtr::~TfAnyUniquePtr()
```

Передаёт управление _delete с аргументами _ptr. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает _delete(_ptr)
```

<a id="sym-760002"></a>

## TfAnyUniquePtr::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 69 · function

```
void const * TfAnyUniquePtr::Get() const
```

AST · строки 69–71

```
70 Возвращает _ptr
```

<a id="sym-760003"></a>

## TfAnyUniquePtr::TfAnyUniquePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 75 · function

```
TfAnyUniquePtr::TfAnyUniquePtr(T const * ptr)
```

AST · строки 75–78

```
76 Инициализирует — : _ptr(ptr) , _delete(&_Delete<T>)
78 Пустое тело функции.
```

<a id="sym-760004"></a>

## TfAnyUniquePtr::_Delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyUniquePtr.h, строка 81 · function

```
void TfAnyUniquePtr::_Delete(void const * ptr)
```

AST · строки 81–83

```
82 Операция — delete static_cast<T const *>(ptr)
```

<a id="sym-760005"></a>

## TfAnyWeakPtr::TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 49 · function

```
TfAnyWeakPtr::TfAnyWeakPtr(Ptr const & ptr)
```

AST · строки 49–53

```
50 Операция — static_assert(sizeof(_PointerHolder<Ptr>) <= sizeof(_Data), "Ptr is too big to fit in a TfAnyWeakPtr");
52 Операция — new (&_ptrStorage) _PointerHolder<Ptr>(ptr)
```

<a id="sym-760006"></a>

## TfAnyWeakPtr::TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 56 · function

```
TfAnyWeakPtr::TfAnyWeakPtr()
```

AST · строки 56–60

```
57 Операция — static_assert(sizeof(_EmptyHolder) <= sizeof(_Data), "Ptr is too big to fit in a TfAnyWeakPtr");
59 Операция — new (&_ptrStorage) _EmptyHolder
```

<a id="sym-760007"></a>

## TfAnyWeakPtr::TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 63 · function

```
TfAnyWeakPtr::TfAnyWeakPtr(TfNullPtrType)
```

AST · строки 63–63

```
63 Инициализирует — : TfAnyWeakPtr()
63 Пустое тело функции.
```

<a id="sym-760008"></a>

## TfAnyWeakPtr::TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 66 · function

```
TfAnyWeakPtr::TfAnyWeakPtr(std::nullptr_t)
```

AST · строки 66–66

```
66 Инициализирует — : TfAnyWeakPtr()
66 Пустое тело функции.
```

<a id="sym-760009"></a>

## TfAnyWeakPtr::TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 68 · function

```
TfAnyWeakPtr::TfAnyWeakPtr(TfAnyWeakPtr const & other)
```

AST · строки 68–70

```
69 Вызывает other._Get()->Clone(&_ptrStorage)
```

<a id="sym-760010"></a>

## TfAnyWeakPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 72 · function

```
TfAnyWeakPtr & TfAnyWeakPtr::operator =(TfAnyWeakPtr const & other)
```

Границы Ctags · строки 72–78

```
73 Если (this != &other)
74   Вызывает _Get()->~_PointerHolderBase()
75   Вызывает other._Get()->Clone(&_ptrStorage)
77 Возвращает *this
```

<a id="sym-760011"></a>

## TfAnyWeakPtr::~TfAnyWeakPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 80 · function

```
TfAnyWeakPtr::~TfAnyWeakPtr()
```

AST · строки 80–82

```
81 Вызывает _Get()->~_PointerHolderBase()
```

<a id="sym-760012"></a>

## TfAnyWeakPtr::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 86 · prototype

```
TF_API bool TfAnyWeakPtr::IsInvalid() const
```

Комментарий исходника

```
Return true *only* if this expiry checker is watching a weak pointer
which has expired.
```

<a id="sym-760013"></a>

## TfAnyWeakPtr::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 89 · prototype

```
TF_API void const * TfAnyWeakPtr::GetUniqueIdentifier() const
```

Комментарий исходника

```
Return the unique identifier of the WeakPtr this AnyWeakPtr contains
```

<a id="sym-760014"></a>

## TfAnyWeakPtr::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 92 · prototype

```
TF_API TfWeakBase const * TfAnyWeakPtr::GetWeakBase() const
```

Комментарий исходника

```
Return the TfWeakBase object of the WeakPtr we are holding
```

<a id="sym-760015"></a>

## TfAnyWeakPtr::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 95 · prototype

```
TF_API TfAnyWeakPtr::operator bool() const
```

Комментарий исходника

```
bool operator
```

<a id="sym-760016"></a>

## TfAnyWeakPtr::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 98 · prototype

```
TF_API bool TfAnyWeakPtr::operator !() const
```

Комментарий исходника

```
operator !
```

<a id="sym-760017"></a>

## TfAnyWeakPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 101 · prototype

```
TF_API bool TfAnyWeakPtr::operator ==(const TfAnyWeakPtr & rhs) const
```

Комментарий исходника

```
equality operator
```

<a id="sym-760018"></a>

## TfAnyWeakPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 104 · function

```
bool TfAnyWeakPtr::operator !=(const TfAnyWeakPtr & rhs) const
```

AST · строки 104–106

```
105 Возвращает !(*this == rhs)
```

<a id="sym-760019"></a>

## TfAnyWeakPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 109 · prototype

```
TF_API bool TfAnyWeakPtr::operator <(const TfAnyWeakPtr & rhs) const
```

Комментарий исходника

```
comparison operator
```

<a id="sym-760020"></a>

## TfAnyWeakPtr::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 112 · function

```
bool TfAnyWeakPtr::operator <=(const TfAnyWeakPtr & rhs) const
```

AST · строки 112–114

```
113 Возвращает !(rhs < *this)
```

<a id="sym-760021"></a>

## TfAnyWeakPtr::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 117 · function

```
bool TfAnyWeakPtr::operator >(const TfAnyWeakPtr & rhs) const
```

AST · строки 117–119

```
118 Возвращает rhs < *this
```

<a id="sym-760022"></a>

## TfAnyWeakPtr::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 122 · function

```
bool TfAnyWeakPtr::operator >=(const TfAnyWeakPtr & rhs) const
```

AST · строки 122–124

```
123 Возвращает !(*this < rhs)
```

<a id="sym-760023"></a>

## TfAnyWeakPtr::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 127 · prototype

```
TF_API const std::type_info & TfAnyWeakPtr::GetTypeInfo() const
```

Комментарий исходника

```
returns the type_info of the underlying WeakPtr
```

<a id="sym-760024"></a>

## TfAnyWeakPtr::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 130 · prototype

```
TF_API TfType const & TfAnyWeakPtr::GetType() const
```

Комментарий исходника

```
Returns the TfType of the underlying WeakPtr.
```

<a id="sym-760025"></a>

## TfAnyWeakPtr::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 133 · function

```
size_t TfAnyWeakPtr::GetHash() const
```

AST · строки 133–135

```
134 Возвращает reinterpret_cast<uintptr_t>(GetUniqueIdentifier()) >> 3
```

<a id="sym-760026"></a>

## TfAnyWeakPtr::_GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 147 · prototype

```
TF_API pxr_boost::python::api::object TfAnyWeakPtr::_GetPythonObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760027"></a>

## TfAnyWeakPtr::_PointerHolderBase::~_PointerHolderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 155 · prototype

```
TF_API TfAnyWeakPtr::_PointerHolderBase::~_PointerHolderBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-760028"></a>

## TfAnyWeakPtr::_PointerHolderBase::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 156 · prototype

```
void TfAnyWeakPtr::_PointerHolderBase::Clone(_Data * target) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760029"></a>

## TfAnyWeakPtr::_PointerHolderBase::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 157 · prototype

```
bool TfAnyWeakPtr::_PointerHolderBase::IsInvalid() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760030"></a>

## TfAnyWeakPtr::_PointerHolderBase::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 158 · prototype

```
void const * TfAnyWeakPtr::_PointerHolderBase::GetUniqueIdentifier() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760031"></a>

## TfAnyWeakPtr::_PointerHolderBase::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 159 · prototype

```
TfWeakBase const * TfAnyWeakPtr::_PointerHolderBase::GetWeakBase() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760032"></a>

## TfAnyWeakPtr::_PointerHolderBase::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 160 · prototype

```
TfAnyWeakPtr::_PointerHolderBase::operator bool() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760033"></a>

## TfAnyWeakPtr::_PointerHolderBase::_IsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 161 · prototype

```
bool TfAnyWeakPtr::_PointerHolderBase::_IsConst() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760034"></a>

## TfAnyWeakPtr::_PointerHolderBase::GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 162 · prototype

```
TfPyObjWrapper TfAnyWeakPtr::_PointerHolderBase::GetPythonObject() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760035"></a>

## TfAnyWeakPtr::_PointerHolderBase::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 163 · prototype

```
const std::type_info & TfAnyWeakPtr::_PointerHolderBase::GetTypeInfo() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760036"></a>

## TfAnyWeakPtr::_PointerHolderBase::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 164 · prototype

```
TfType const & TfAnyWeakPtr::_PointerHolderBase::GetType() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760037"></a>

## TfAnyWeakPtr::_PointerHolderBase::_GetMostDerivedPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 165 · prototype

```
const void * TfAnyWeakPtr::_PointerHolderBase::_GetMostDerivedPtr() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760038"></a>

## TfAnyWeakPtr::_PointerHolderBase::_IsPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 166 · prototype

```
bool TfAnyWeakPtr::_PointerHolderBase::_IsPolymorphic() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760039"></a>

## TfAnyWeakPtr::_EmptyHolder::~_EmptyHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 170 · prototype

```
TF_API TfAnyWeakPtr::_EmptyHolder::~_EmptyHolder()
```

Реализация для этой записи пока не установлена.

<a id="sym-760040"></a>

## TfAnyWeakPtr::_EmptyHolder::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 171 · prototype

```
TF_API void TfAnyWeakPtr::_EmptyHolder::Clone(_Data * target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760041"></a>

## TfAnyWeakPtr::_EmptyHolder::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 172 · prototype

```
TF_API bool TfAnyWeakPtr::_EmptyHolder::IsInvalid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760042"></a>

## TfAnyWeakPtr::_EmptyHolder::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 173 · prototype

```
TF_API void const * TfAnyWeakPtr::_EmptyHolder::GetUniqueIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760043"></a>

## TfAnyWeakPtr::_EmptyHolder::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 174 · prototype

```
TF_API TfWeakBase const * TfAnyWeakPtr::_EmptyHolder::GetWeakBase() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760044"></a>

## TfAnyWeakPtr::_EmptyHolder::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 175 · prototype

```
TF_API TfAnyWeakPtr::_EmptyHolder::operator bool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760045"></a>

## TfAnyWeakPtr::_EmptyHolder::_IsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 176 · prototype

```
TF_API bool TfAnyWeakPtr::_EmptyHolder::_IsConst() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760046"></a>

## TfAnyWeakPtr::_EmptyHolder::GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 177 · prototype

```
TF_API TfPyObjWrapper TfAnyWeakPtr::_EmptyHolder::GetPythonObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760047"></a>

## TfAnyWeakPtr::_EmptyHolder::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 178 · prototype

```
TF_API const std::type_info & TfAnyWeakPtr::_EmptyHolder::GetTypeInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760048"></a>

## TfAnyWeakPtr::_EmptyHolder::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 179 · prototype

```
TF_API TfType const & TfAnyWeakPtr::_EmptyHolder::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760049"></a>

## TfAnyWeakPtr::_EmptyHolder::_GetMostDerivedPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 180 · prototype

```
TF_API const void * TfAnyWeakPtr::_EmptyHolder::_GetMostDerivedPtr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760050"></a>

## TfAnyWeakPtr::_EmptyHolder::_IsPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 181 · prototype

```
TF_API bool TfAnyWeakPtr::_EmptyHolder::_IsPolymorphic() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760051"></a>

## TfAnyWeakPtr::_PointerHolder::_PointerHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 186 · function

```
TfAnyWeakPtr::_PointerHolder::_PointerHolder(Ptr const & ptr)
```

AST · строки 186–187

```
186 Инициализирует — : _ptr(ptr)
186 Пустое тело функции.
```

<a id="sym-760052"></a>

## TfAnyWeakPtr::_PointerHolder::~_PointerHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 189 · prototype

```
TfAnyWeakPtr::_PointerHolder::~_PointerHolder()
```

[Разбор связанной реализации](symbols-0761.md#sym-760066)

<a id="sym-760053"></a>

## TfAnyWeakPtr::_PointerHolder::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 190 · prototype

```
void TfAnyWeakPtr::_PointerHolder::Clone(_Data * target) const
```

[Разбор связанной реализации](symbols-0761.md#sym-760067)

<a id="sym-760054"></a>

## TfAnyWeakPtr::_PointerHolder::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 191 · prototype

```
bool TfAnyWeakPtr::_PointerHolder::IsInvalid() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760068)

<a id="sym-760055"></a>

## TfAnyWeakPtr::_PointerHolder::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 192 · prototype

```
void const * TfAnyWeakPtr::_PointerHolder::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760069)

<a id="sym-760056"></a>

## TfAnyWeakPtr::_PointerHolder::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 193 · prototype

```
TfWeakBase const * TfAnyWeakPtr::_PointerHolder::GetWeakBase() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760070)

<a id="sym-760057"></a>

## TfAnyWeakPtr::_PointerHolder::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 194 · prototype

```
TfAnyWeakPtr::_PointerHolder::operator bool() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760071)

<a id="sym-760058"></a>

## TfAnyWeakPtr::_PointerHolder::_IsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 195 · prototype

```
bool TfAnyWeakPtr::_PointerHolder::_IsConst() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760077)

<a id="sym-760059"></a>

## TfAnyWeakPtr::_PointerHolder::GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 196 · prototype

```
TfPyObjWrapper TfAnyWeakPtr::_PointerHolder::GetPythonObject() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760072)

<a id="sym-760060"></a>

## TfAnyWeakPtr::_PointerHolder::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 197 · prototype

```
const std::type_info & TfAnyWeakPtr::_PointerHolder::GetTypeInfo() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760073)

<a id="sym-760061"></a>

## TfAnyWeakPtr::_PointerHolder::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 198 · prototype

```
TfType const & TfAnyWeakPtr::_PointerHolder::GetType() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760074)

<a id="sym-760062"></a>

## TfAnyWeakPtr::_PointerHolder::_GetMostDerivedPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 199 · prototype

```
const void * TfAnyWeakPtr::_PointerHolder::_GetMostDerivedPtr() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760075)

<a id="sym-760063"></a>

## TfAnyWeakPtr::_PointerHolder::_IsPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 200 · prototype

```
bool TfAnyWeakPtr::_PointerHolder::_IsPolymorphic() const
```

[Разбор связанной реализации](symbols-0761.md#sym-760076)

<a id="sym-760064"></a>

## TfAnyWeakPtr::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 205 · function

```
_PointerHolderBase * TfAnyWeakPtr::_Get() const
```

AST · строки 205–207

```
206 Возвращает (_PointerHolderBase*)(&_ptrStorage)
```

<a id="sym-760065"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 220 · function

```
void TfHashAppend(HashState & h,const T & ptr)
```

AST · строки 220–223

```
222 Вызывает h.Append(ptr.GetUniqueIdentifier())
```

<a id="sym-760066"></a>

## TfAnyWeakPtr::_PointerHolder::~_PointerHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 226 · function

```
TfAnyWeakPtr::_PointerHolder::~_PointerHolder()
```

Границы Ctags · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-760067"></a>

## TfAnyWeakPtr::_PointerHolder::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 230 · function

```
void TfAnyWeakPtr::_PointerHolder::Clone(_Data * target) const
```

Границы Ctags · строки 230–233

```
232 Операция — new (target) _PointerHolder<Ptr>(_ptr)
```

<a id="sym-760068"></a>

## TfAnyWeakPtr::_PointerHolder::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 237 · function

```
bool TfAnyWeakPtr::_PointerHolder::IsInvalid() const
```

Возвращает результат _ptr.IsInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает _ptr.IsInvalid()
```

<a id="sym-760069"></a>

## TfAnyWeakPtr::_PointerHolder::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 244 · function

```
void const * TfAnyWeakPtr::_PointerHolder::GetUniqueIdentifier() const
```

Возвращает результат _ptr.GetUniqueIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает _ptr.GetUniqueIdentifier()
```

<a id="sym-760070"></a>

## TfAnyWeakPtr::_PointerHolder::GetWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 251 · function

```
TfWeakBase const * TfAnyWeakPtr::_PointerHolder::GetWeakBase() const
```

Границы Ctags · строки 251–254

```
253 Возвращает &(_ptr->__GetTfWeakBase__())
```

<a id="sym-760071"></a>

## TfAnyWeakPtr::_PointerHolder::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 257 · function

```
TfAnyWeakPtr::_PointerHolder::operator bool() const
```

Возвращает результат bool с аргументами _ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–260

```
259 Возвращает bool(_ptr)
```

<a id="sym-760072"></a>

## TfAnyWeakPtr::_PointerHolder::GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 264 · function

```
TfPyObjWrapper TfAnyWeakPtr::_PointerHolder::GetPythonObject() const
```

Границы Ctags · строки 264–271

```
266 Ветка препроцессора — #ifdef PXR_PYTHON_SUPPORT_ENABLED
267   Возвращает TfPyObject(_ptr)
268   Ветка препроцессора — #else
269     Возвращает {}
```

<a id="sym-760073"></a>

## TfAnyWeakPtr::_PointerHolder::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 274 · function

```
const std::type_info & TfAnyWeakPtr::_PointerHolder::GetTypeInfo() const
```

Возвращает результат TfTypeid с аргументами _ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–277

```
276 Возвращает TfTypeid(_ptr)
```

<a id="sym-760074"></a>

## TfAnyWeakPtr::_PointerHolder::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 281 · function

```
TfType const & TfAnyWeakPtr::_PointerHolder::GetType() const
```

Возвращает результат TfType::Find с аргументами _ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 281–284

```
283 Возвращает TfType::Find(_ptr)
```

<a id="sym-760075"></a>

## TfAnyWeakPtr::_PointerHolder::_GetMostDerivedPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 288 · function

```
const void * TfAnyWeakPtr::_PointerHolder::_GetMostDerivedPtr() const
```

Границы Ctags · строки 288–296

```
290 Если (!_ptr)
291   Возвращает 0
294 Объявляет — typename Ptr::DataType const *rawPtr = get_pointer(_ptr);
295 Возвращает TfCastToMostDerivedType(rawPtr)
```

<a id="sym-760076"></a>

## TfAnyWeakPtr::_PointerHolder::_IsPolymorphic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 300 · function

```
bool TfAnyWeakPtr::_PointerHolder::_IsPolymorphic() const
```

Границы Ctags · строки 300–303

```
302 Возвращает std::is_polymorphic<typename Ptr::DataType>::value
```

<a id="sym-760077"></a>

## TfAnyWeakPtr::_PointerHolder::_IsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/anyWeakPtr.h, строка 307 · function

```
bool TfAnyWeakPtr::_PointerHolder::_IsConst() const
```

Границы Ctags · строки 307–310

```
309 Возвращает std::is_const<typename Ptr::DataType>::value
```

<a id="sym-760078"></a>

## TfAtomicOfstreamWrapper::TfAtomicOfstreamWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 62 · prototype

```
TfAtomicOfstreamWrapper::TfAtomicOfstreamWrapper(const TfAtomicOfstreamWrapper &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-760079"></a>

## TfAtomicOfstreamWrapper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 63 · prototype

```
TfAtomicOfstreamWrapper & TfAtomicOfstreamWrapper::operator =(const TfAtomicOfstreamWrapper &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-760080"></a>

## TfAtomicOfstreamWrapper::TfAtomicOfstreamWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 67 · prototype

```
TF_API TfAtomicOfstreamWrapper::TfAtomicOfstreamWrapper(const std::string & filePath)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-760081"></a>

## TfAtomicOfstreamWrapper::~TfAtomicOfstreamWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 70 · prototype

```
TF_API TfAtomicOfstreamWrapper::~TfAtomicOfstreamWrapper()
```

Комментарий исходника

```
Destructor. Calls Cancel().
```

<a id="sym-760082"></a>

## TfAtomicOfstreamWrapper::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 78 · prototype

```
TF_API bool TfAtomicOfstreamWrapper::Open(std::string * reason=0)
```

Комментарий исходника

```
Opens the temporary file for writing. If the destination directory
does not exist, it is created. If the destination directory exists but
is unwritable, the destination directory cannot be created, or the
temporary file cannot be opened for writing in the destination
directory, this method returns false and \p reason is set to the
reason for failure.
```

<a id="sym-760083"></a>

## TfAtomicOfstreamWrapper::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 85 · prototype

```
TF_API bool TfAtomicOfstreamWrapper::Commit(std::string * reason=0)
```

Комментарий исходника

```
Synchronizes the temporary file contents to disk, and renames the
temporary file into the file path passed to Open. If the file path
passed to the constructor names an existing file, the file, the file
is atomically replaced with the temporary file. If the rename fails,
false is returned and \p reason is set to the reason for failure.
```

<a id="sym-760084"></a>

## TfAtomicOfstreamWrapper::Cancel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 88 · prototype

```
TF_API bool TfAtomicOfstreamWrapper::Cancel(std::string * reason=0)
```

Комментарий исходника

```
Closes the temporary file and removes it from disk, if it exists.
```

<a id="sym-760085"></a>

## TfAtomicOfstreamWrapper::GetStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/atomicOfstreamWrapper.h, строка 93 · function

```
std::ofstream & TfAtomicOfstreamWrapper::GetStream()
```

Границы Ctags · строки 93–93

```
93 Возвращает _stream
```

<a id="sym-760086"></a>

## TfBigRWMutex::TfBigRWMutex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 65 · prototype

```
TF_API TfBigRWMutex::TfBigRWMutex()
```

Комментарий исходника

```
Construct a mutex, initially unlocked.
```

<a id="sym-760087"></a>

## TfBigRWMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 79 · function

```
TfBigRWMutex::ScopedLock::ScopedLock(TfBigRWMutex & m,bool write=true)
```

AST · строки 79–83

```
80 Инициализирует — : _mutex(&m) , _acqState(NotAcquired)
82 Вызывает Acquire(write)
```

<a id="sym-760088"></a>

## TfBigRWMutex::ScopedLock::ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 86 · function

```
TfBigRWMutex::ScopedLock::ScopedLock()
```

AST · строки 86–86

```
86 Инициализирует — : _mutex(nullptr), _acqState(NotAcquired)
86 Пустое тело функции.
```

<a id="sym-760089"></a>

## TfBigRWMutex::ScopedLock::~ScopedLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 90 · function

```
TfBigRWMutex::ScopedLock::~ScopedLock()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–92

```
91 Вызывает Release()
```

<a id="sym-760090"></a>

## TfBigRWMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 97 · function

```
void TfBigRWMutex::ScopedLock::Acquire(TfBigRWMutex & m,bool write=true)
```

AST · строки 97–101

```
98 Вызывает Release()
99 Записывает в _mutex значение &m
100 Вызывает Acquire(write)
```

<a id="sym-760091"></a>

## TfBigRWMutex::ScopedLock::Acquire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 108 · function

```
void TfBigRWMutex::ScopedLock::Acquire(bool write=true)
```

AST · строки 108–115

```
109 Если (write)
110   Вызывает AcquireWrite()
112 Иначе
113   Вызывает AcquireRead()
```

<a id="sym-760092"></a>

## TfBigRWMutex::ScopedLock::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 119 · function

```
void TfBigRWMutex::ScopedLock::Release()
```

AST · строки 119–130

```
120 Выбор ветви — switch (_acqState)
121   Ветка NotAcquired
122     Выходит из ближайшего цикла или switch — break;
123   Ветка WriteAcquired
124     Вызывает _ReleaseWrite()
125     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Вызывает _ReleaseRead()
128     Выходит из ближайшего цикла или switch — break;
129 Операция — ;
```

<a id="sym-760093"></a>

## TfBigRWMutex::ScopedLock::AcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 134 · function

```
void TfBigRWMutex::ScopedLock::AcquireRead()
```

AST · строки 134–137

```
135 Вызывает TF_AXIOM(_acqState == NotAcquired)
136 Записывает в _acqState значение _mutex->_AcquireRead(_GetSeed())
```

<a id="sym-760094"></a>

## TfBigRWMutex::ScopedLock::AcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 141 · function

```
void TfBigRWMutex::ScopedLock::AcquireWrite()
```

AST · строки 141–145

```
142 Вызывает TF_AXIOM(_acqState == NotAcquired)
143 Вызывает _mutex->_AcquireWrite()
144 Записывает в _acqState значение WriteAcquired
```

<a id="sym-760095"></a>

## TfBigRWMutex::ScopedLock::UpgradeToWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 153 · function

```
bool TfBigRWMutex::ScopedLock::UpgradeToWriter()
```

AST · строки 153–158

```
154 Вызывает TF_AXIOM(_acqState >= 0)
155 Вызывает Release()
156 Вызывает AcquireWrite()
157 Возвращает false
```

<a id="sym-760096"></a>

## TfBigRWMutex::ScopedLock::_ReleaseRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 162 · function

```
void TfBigRWMutex::ScopedLock::_ReleaseRead()
```

AST · строки 162–166

```
163 Вызывает TF_AXIOM(_acqState >= 0)
164 Вызывает _mutex->_ReleaseRead(_acqState)
165 Записывает в _acqState значение NotAcquired
```

<a id="sym-760097"></a>

## TfBigRWMutex::ScopedLock::_ReleaseWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 168 · function

```
void TfBigRWMutex::ScopedLock::_ReleaseWrite()
```

AST · строки 168–172

```
169 Вызывает TF_AXIOM(_acqState == WriteAcquired)
170 Вызывает _mutex->_ReleaseWrite()
171 Записывает в _acqState значение NotAcquired
```

<a id="sym-760098"></a>

## TfBigRWMutex::ScopedLock::_GetSeed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 176 · function

```
int TfBigRWMutex::ScopedLock::_GetSeed() const
```

AST · строки 176–179

```
177 Возвращает static_cast<int>( static_cast<unsigned>(TfHash()(this)) >> 8)
```

<a id="sym-760099"></a>

## TfBigRWMutex::_AcquireRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 190 · function

```
int TfBigRWMutex::_AcquireRead(int seed)
```

AST · строки 190–198

```
192 Объявляет — int stateIndex = seed % NumStates;
193 Если (ARCH_UNLIKELY(_writerActive) || !_states[stateIndex].mutex.TryAcquireRead())
195   Вызывает _AcquireReadContended(stateIndex)
197 Возвращает stateIndex
```

<a id="sym-760100"></a>

## TfBigRWMutex::_AcquireReadContended

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 201 · prototype

```
TF_API void TfBigRWMutex::_AcquireReadContended(int stateIndex)
```

Комментарий исходника

```
Contended read-lock helper.
```

<a id="sym-760101"></a>

## TfBigRWMutex::_ReleaseRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 203 · function

```
void TfBigRWMutex::_ReleaseRead(int stateIndex)
```

AST · строки 203–205

```
204 Вызывает _states[stateIndex].mutex.ReleaseRead()
```

<a id="sym-760102"></a>

## TfBigRWMutex::_AcquireWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 207 · prototype

```
TF_API void TfBigRWMutex::_AcquireWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-760103"></a>

## TfBigRWMutex::_ReleaseWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bigRWMutex.h, строка 208 · prototype

```
TF_API void TfBigRWMutex::_ReleaseWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-760104"></a>

## TfBits::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 62 · function

```
size_t TfBits::Hash::operator ()(TfBits const & bits) const
```

Возвращает результат bits.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает bits.GetHash()
```

<a id="sym-760105"></a>

## TfBits::FastHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 73 · function

```
size_t TfBits::FastHash::operator ()(TfBits const & bits) const
```

AST · строки 73–79

```
74 Возвращает TfHash::Combine( bits.GetSize(), bits.GetFirstSet(), bits.GetLastSet(), bits.GetNumSet())
```

<a id="sym-760106"></a>

## TfBits::TfBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 85 · function

```
TfBits::TfBits(size_t num=0)
```

AST · строки 85–91

```
87 Записывает в _bits значение NULL
88 Записывает в _numWords значение 0
89 Вызывает Resize(num)
90 Вызывает ClearAll()
```

<a id="sym-760107"></a>

## TfBits::TfBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 95 · function

```
TfBits::TfBits(size_t num,size_t first,size_t last)
```

AST · строки 95–110

```
97 Записывает в _bits значение NULL
98 Записывает в _numWords значение 0
99 Вызывает Resize(num)
101 Если (num == 0)
102   Вызывает ClearAll()
103 Иначе
103   Если (first == 0 && last >= (num - 1))
104     Вызывает SetAll()
105   Иначе
106     Вызывает ClearAll()
107     Цикл — for (size_t i = first; i <= last; ++i)
108       Вызывает Set(i)
```

<a id="sym-760108"></a>

## TfBits::TfBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 114 · function

```
TfBits::TfBits(const TfBits & rhs)
```

AST · строки 114–126

```
116 Записывает в _num значение rhs._num
117 Вызывает _numSet .Store(rhs._numSet.Load())
118 Вызывает _firstSet .Store(rhs._firstSet.Load())
119 Вызывает _lastSet .Store(rhs._lastSet.Load())
120 Записывает в _numWords значение rhs._numWords
121 Записывает в _bits значение _Alloc(_numWords)
124 Цикл — for (size_t i = 0; i < _numWords; ++i)
125   Записывает в _bits[i] значение rhs._bits[i]
```

<a id="sym-760109"></a>

## TfBits::TfBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 130 · function

```
TfBits::TfBits(TfBits && rhs)
```

AST · строки 130–133

```
130 Инициализирует — : TfBits(0)
132 Вызывает Swap(rhs)
```

<a id="sym-760110"></a>

## TfBits::~TfBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 137 · function

```
TfBits::~TfBits()
```

Передаёт управление _Free с аргументами _bits, _numWords. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает _Free(_bits, _numWords)
```

<a id="sym-760111"></a>

## TfBits::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 144 · function

```
TfBits & TfBits::operator =(const TfBits & rhs)
```

Границы Ctags · строки 144–168

```
147 Если (this == &rhs)
148   Возвращает *this
152 Если (_numWords != rhs._numWords)
153   Вызывает _Free(_bits, _numWords)
154   Записывает в _bits значение _Alloc(rhs._numWords)
157 Записывает в _num значение rhs._num
158 Вызывает _numSet .Store(rhs._numSet.Load())
159 Вызывает _firstSet .Store(rhs._firstSet.Load())
160 Вызывает _lastSet .Store(rhs._lastSet.Load())
161 Записывает в _numWords значение rhs._numWords
164 Цикл — for (size_t i = 0; i < _numWords; ++i)
165   Записывает в _bits[i] значение rhs._bits[i]
167 Возвращает (*this)
```

<a id="sym-760112"></a>

## TfBits::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 172 · function

```
TfBits & TfBits::operator =(TfBits && rhs)
```

Границы Ctags · строки 172–180

```
174 Если (this == &rhs)
175   Возвращает *this
177 Вызывает Swap(rhs)
179 Возвращает *this
```

<a id="sym-760113"></a>

## TfBits::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 185 · function

```
void TfBits::Resize(size_t num)
```

AST · строки 185–204

```
187 Если (_bits && _num == num)
188   Завершает вызов без значения
190 Вызывает _Free(_bits, _numWords)
192 Записывает в _num значение num
193 Вызывает _numSet .Store(-1)
194 Вызывает _firstSet .Store(-1)
195 Вызывает _lastSet .Store(-1)
196 Записывает в _numWords значение (num + 63) >> 6
197 Записывает в _bits значение _Alloc(_numWords)
202 Если (_numWords)
203   Записывает в _bits[_numWords - 1] значение 0
```

<a id="sym-760114"></a>

## TfBits::ResizeKeepContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 208 · function

```
void TfBits::ResizeKeepContent(size_t num)
```

AST · строки 208–250

```
210 Если (num == _num)
211   Завершает вызов без значения
214 Объявляет — TfBits temp(num);
217 Объявляет — size_t numWordsToCopy = TfMin(temp._numWords, _numWords);
219 Цикл — for(size_t i=0; i<numWordsToCopy; ++i)
220   Записывает в temp._bits[i] значение _bits[i]
225 Если (num < _num)
227   Вызывает temp._ClearTrailingBits()
231   Вызывает temp._numSet.Store(-1)
232   Вызывает temp._firstSet.Store(-1)
233   Вызывает temp._lastSet.Store(-1)
235 Иначе
240   Вызывает temp._numSet.Store(_numSet.Load())
241   Объявляет — const size_t firstSet = _firstSet.Load();
242   Вызывает temp._firstSet.Store(firstSet < _num ? firstSet : num)
243   Объявляет — const size_t lastSet = _lastSet.Load();
244   Вызывает temp._lastSet.Store(lastSet < _num ? lastSet : num)
249 Вызывает Swap(temp)
```

<a id="sym-760115"></a>

## TfBits::OrSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 257 · prototype

```
TF_API void TfBits::OrSubset(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760116"></a>

## TfBits::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 261 · function

```
void TfBits::Swap(TfBits & rhs)
```

AST · строки 261–320

```
263 Если (this == &rhs)
264   Завершает вызов без значения
266 Вызывает std::swap(_num, rhs._num)
270 Вызывает _numSet.NonAtomicSwap(rhs._numSet)
271 Вызывает _firstSet.NonAtomicSwap(rhs._firstSet)
272 Вызывает _lastSet.NonAtomicSwap(rhs._lastSet)
274 Если (_numWords == 1 && rhs._numWords == 1)
281   Вызывает std::swap(_inlineData, rhs._inlineData)
283 Иначе
283   Если (_numWords == 1)
291     Записывает в _bits значение rhs._bits
292     Записывает в rhs._inlineData значение _inlineData
293     Записывает в rhs._bits значение &rhs._inlineData
295   Иначе
295     Если (rhs._numWords == 1)
303       Записывает в rhs._bits значение _bits
304       Записывает в _inlineData значение rhs._inlineData
305       Записывает в _bits значение &_inlineData
307     Иначе
313       Вызывает std::swap(_bits, rhs._bits)
319 Вызывает std::swap(_numWords, rhs._numWords)
```

<a id="sym-760117"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 324 · function

```
void swap(TfBits & lhs,TfBits & rhs)
```

Передаёт управление lhs.Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 324–326

```
325 Вызывает lhs.Swap(rhs)
```

<a id="sym-760118"></a>

## TfBits::ClearAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 330 · function

```
void TfBits::ClearAll()
```

AST · строки 330–336

```
332 Вызывает memset(_bits, 0x00, _numWords << 3)
333 Вызывает _numSet.Store(0)
334 Вызывает _firstSet.Store(_num)
335 Вызывает _lastSet.Store(_num)
```

<a id="sym-760119"></a>

## TfBits::SetAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 340 · function

```
void TfBits::SetAll()
```

AST · строки 340–349

```
342 Вызывает memset(_bits, 0xff, _numWords << 3)
343 Вызывает _numSet.Store(_num)
344 Вызывает _firstSet.Store(0)
345 Вызывает _lastSet.Store(_num > 0 ? _num-1 : 0)
348 Вызывает _ClearTrailingBits()
```

<a id="sym-760120"></a>

## TfBits::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 353 · function

```
void TfBits::Clear(size_t index)
```

AST · строки 353–373

```
355 Вызывает TF_AXIOM(index < _num)
357 Объявляет — uint64_t mask = UINT64_C(1) << (index & 63);
359 Если (_bits[index >> 6] & mask)
361   Объявляет — const size_t numSet = _numSet.Load();
362   Вызывает TF_AXIOM(numSet == size_t(-1) || numSet > 0)
364   Если (numSet != size_t(-1))
365     Вызывает _numSet.Decrement()
366   Если (index == _firstSet.Load())
367     Вызывает _firstSet.Store(-1)
368   Если (index == _lastSet.Load())
369     Вызывает _lastSet.Store(-1)
371   Обновляет _bits[index >> 6] операцией ^= с mask
```

<a id="sym-760121"></a>

## TfBits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 377 · function

```
void TfBits::Set(size_t index)
```

AST · строки 377–398

```
379 Вызывает TF_AXIOM(index < _num)
381 Объявляет — uint64_t mask = UINT64_C(1) << (index & 63);
383 Если (!(_bits[index >> 6] & mask))
385   Объявляет — const size_t numSet = _numSet.Load();
386   Вызывает TF_AXIOM(numSet == size_t(-1) || numSet < _num)
388   Если (numSet != size_t(-1))
389     Вызывает _numSet.Increment()
390   Если (index < _firstSet.Load())
391     Вызывает _firstSet.Store(index)
392   Объявляет — const size_t lastSet = _lastSet.Load();
393   Если (index > lastSet || lastSet == _num)
394     Вызывает _lastSet.Store(index)
396   Обновляет _bits[index >> 6] операцией |= с mask
```

<a id="sym-760122"></a>

## TfBits::Assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 402 · function

```
void TfBits::Assign(size_t index,bool val)
```

AST · строки 402–408

```
404 Если (val)
405   Вызывает Set(index)
406 Иначе
407   Вызывает Clear(index)
```

<a id="sym-760123"></a>

## TfBits::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 412 · function

```
bool TfBits::IsSet(size_t index) const
```

AST · строки 412–417

```
414 Вызывает TF_AXIOM(index < _num)
416 Возвращает _bits[index >> 6] & (UINT64_C(1) << (index & 63))
```

<a id="sym-760124"></a>

## TfBits::FindNextSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 422 · function

```
size_t TfBits::FindNextSet(size_t index) const
```

AST · строки 422–435

```
424 Если (ARCH_UNLIKELY(index >= _num))
425   Возвращает _num
428 Объявляет — size_t startBit = index & 63;
431 Если (_bits[index >> 6] & (UINT64_C(1) << startBit))
432   Возвращает index
434 Возвращает _FindNextSet(index, startBit)
```

<a id="sym-760125"></a>

## TfBits::FindPrevSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 440 · function

```
size_t TfBits::FindPrevSet(size_t index) const
```

AST · строки 440–453

```
442 Если (ARCH_UNLIKELY(index >= _num))
443   Возвращает _num
446 Объявляет — size_t startBit = index & 63;
449 Если (_bits[index >> 6] & (UINT64_C(1) << startBit))
450   Возвращает index
452 Возвращает _FindPrevSet(index, startBit)
```

<a id="sym-760126"></a>

## TfBits::FindNextUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 458 · function

```
size_t TfBits::FindNextUnset(size_t index) const
```

AST · строки 458–471

```
460 Если (ARCH_UNLIKELY(index >= _num))
461   Возвращает _num
464 Объявляет — size_t startBit = index & 63;
467 Если (!(_bits[index >> 6] & (UINT64_C(1) << startBit)))
468   Возвращает index
470 Возвращает _FindNextUnset(index, startBit)
```

<a id="sym-760127"></a>

## TfBits::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 475 · function

```
size_t TfBits::GetSize() const
```

AST · строки 475–478

```
477 Возвращает _num
```

<a id="sym-760128"></a>

## TfBits::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 482 · function

```
bool TfBits::IsEmpty() const
```

Результат определяет оператор == для левого операнда _num и правого операнда 0.

AST · строки 482–485

```
484 Возвращает _num == 0
```

<a id="sym-760129"></a>

## TfBits::GetFirstSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 490 · function

```
size_t TfBits::GetFirstSet() const
```

AST · строки 490–500

```
493 Объявляет — size_t firstSet = _firstSet.Load();
494 Если (firstSet == size_t(-1))
495   Записывает в firstSet значение FindNextSet(0)
496   Вызывает _firstSet.Store(firstSet)
499 Возвращает firstSet
```

<a id="sym-760130"></a>

## TfBits::GetLastSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 505 · function

```
size_t TfBits::GetLastSet() const
```

AST · строки 505–516

```
508 Объявляет — size_t lastSet = _lastSet.Load();
509 Если (lastSet == size_t(-1))
511   Записывает в lastSet значение FindPrevSet(_num-1)
512   Вызывает _lastSet.Store(lastSet)
515 Возвращает lastSet
```

<a id="sym-760131"></a>

## TfBits::GetNumSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 520 · function

```
size_t TfBits::GetNumSet() const
```

AST · строки 520–530

```
523 Объявляет — size_t numSet = _numSet.Load();
524 Если (numSet == size_t(-1))
525   Записывает в numSet значение _CountNumSet()
526   Вызывает _numSet.Store(numSet)
529 Возвращает numSet
```

<a id="sym-760132"></a>

## TfBits::AreAllSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 534 · function

```
bool TfBits::AreAllSet() const
```

AST · строки 534–539

```
538 Возвращает GetNumSet() == GetSize()
```

<a id="sym-760133"></a>

## TfBits::AreAllUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 543 · function

```
bool TfBits::AreAllUnset() const
```

AST · строки 543–546

```
545 Возвращает !IsAnySet()
```

<a id="sym-760134"></a>

## TfBits::IsAnySet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 550 · function

```
bool TfBits::IsAnySet() const
```

AST · строки 550–553

```
552 Возвращает GetFirstSet() < GetSize()
```

<a id="sym-760135"></a>

## TfBits::IsAnyUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 557 · function

```
bool TfBits::IsAnyUnset() const
```

AST · строки 557–560

```
559 Возвращает !AreAllSet()
```

<a id="sym-760136"></a>

## TfBits::AreContiguouslySet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 566 · function

```
bool TfBits::AreContiguouslySet() const
```

AST · строки 566–569

```
568 Возвращает GetNumSet() == GetLastSet() - GetFirstSet() + 1
```

<a id="sym-760137"></a>

## TfBits::GetAllocatedSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 573 · function

```
size_t TfBits::GetAllocatedSize() const
```

AST · строки 573–582

```
575 Объявляет — size_t memUsed = sizeof(TfBits);
578 Если (_numWords > 1)
579   Обновляет memUsed операцией += с _numWords << 3
581 Возвращает memUsed
```

<a id="sym-760138"></a>

## TfBits::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 587 · prototype

```
TF_API size_t TfBits::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760139"></a>

## TfBits::GetAsStringLeftToRight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 593 · prototype

```
TF_API std::string TfBits::GetAsStringLeftToRight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760140"></a>

## TfBits::GetAsStringRightToLeft

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 599 · prototype

```
TF_API std::string TfBits::GetAsStringRightToLeft() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760141"></a>

## TfBits::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 607 · prototype

```
TF_API bool TfBits::operator ==(const TfBits & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760142"></a>

## TfBits::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 611 · function

```
bool TfBits::operator !=(const TfBits & rhs) const
```

AST · строки 611–614

```
613 Возвращает !(*this == rhs)
```

<a id="sym-760143"></a>

## TfBits::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 621 · prototype

```
TF_API TfBits & TfBits::operator &=(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760144"></a>

## TfBits::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 625 · function

```
TfBits TfBits::operator &(const TfBits & rhs) const
```

AST · строки 625–630

```
627 Объявляет — TfBits r(*this);
628 Обновляет r операцией &= с rhs
629 Возвращает r
```

<a id="sym-760145"></a>

## TfBits::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 637 · prototype

```
TF_API TfBits & TfBits::operator |=(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760146"></a>

## TfBits::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 641 · function

```
TfBits TfBits::operator |(const TfBits & rhs) const
```

AST · строки 641–646

```
643 Объявляет — TfBits r(*this);
644 Обновляет r операцией |= с rhs
645 Возвращает r
```

<a id="sym-760147"></a>

## TfBits::operator ^=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 654 · prototype

```
TF_API TfBits & TfBits::operator ^=(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760148"></a>

## TfBits::operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 658 · function

```
TfBits TfBits::operator ^(const TfBits & rhs) const
```

AST · строки 658–663

```
660 Объявляет — TfBits r(*this);
661 Обновляет r операцией ^= с rhs
662 Возвращает r
```

<a id="sym-760149"></a>

## TfBits::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 671 · prototype

```
TF_API TfBits & TfBits::operator -=(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760150"></a>

## TfBits::Complement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 678 · prototype

```
TF_API TfBits & TfBits::Complement()
```

Реализация для этой записи пока не установлена.

<a id="sym-760151"></a>

## TfBits::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 682 · function

```
bool TfBits::operator [](size_t index) const
```

Возвращает результат IsSet с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает IsSet(index)
```

<a id="sym-760152"></a>

## TfBits::HasNonEmptyIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 696 · function

```
bool TfBits::HasNonEmptyIntersection(const TfBits & rhs) const
```

AST · строки 696–733

```
698 Вызывает TF_AXIOM(_num == rhs._num)
702 Объявляет — size_t firstSet = GetFirstSet();
703 Объявляет — size_t rhsFirstSet = rhs.GetFirstSet();
706 Если (firstSet < _num && rhsFirstSet < _num)
708   Записывает в firstSet значение TfMax(firstSet, rhsFirstSet)
709   Объявляет — size_t lastSet = TfMin(GetLastSet(), rhs.GetLastSet());
711   Если (firstSet <= lastSet)
713     Объявляет — size_t offset = firstSet >> 6;
714     Объявляет — size_t numWords = (lastSet >> 6) + 1 - offset;
717     Объявляет — uint64_t *p0 = _bits + offset;
718     Объявляет — uint64_t *p1 = rhs._bits + offset;
720     Цикл — for(size_t n=numWords; n>0; n--)
723       Если (uint64_t word = *p0)
724         Если (word & *p1)
725           Возвращает true
726       Операция — p0++
727       Операция — p1++
732 Возвращает false
```

<a id="sym-760153"></a>

## TfBits::HasNonEmptyDifference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 740 · function

```
bool TfBits::HasNonEmptyDifference(const TfBits & rhs) const
```

AST · строки 740–780

```
742 Вызывает TF_AXIOM(_num == rhs._num)
745 Объявляет — size_t firstSet = GetFirstSet();
748 Если (firstSet < _num)
750   Объявляет — size_t lastSet = GetLastSet();
751   Объявляет — size_t rhsFirstSet = rhs.GetFirstSet();
752   Объявляет — size_t rhsLastSet = rhs.GetLastSet();
756   Если (firstSet < rhsFirstSet || lastSet > rhsLastSet || firstSet > rhsLastSet || lastSet < rhsFirstSet || GetNumSet() > rhs.GetNumSet())
759     Возвращает true
761   Объявляет — size_t offset = firstSet >> 6;
762   Объявляет — size_t numWords = (lastSet >> 6) + 1 - offset;
765   Объявляет — uint64_t *p0 = _bits + offset;
766   Объявляет — uint64_t *p1 = rhs._bits + offset;
768   Цикл — for(size_t n=numWords; n>0; n--)
771     Если (uint64_t word = *p0)
772       Если (word & ~*p1)
773         Возвращает true
774     Операция — p0++
775     Операция — p1++
779 Возвращает false
```

<a id="sym-760154"></a>

## TfBits::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 787 · function

```
bool TfBits::Contains(const TfBits & rhs) const
```

AST · строки 787–790

```
789 Возвращает !rhs.HasNonEmptyDifference(*this)
```

<a id="sym-760155"></a>

## TfBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 807 · function

```
TfBits::View::const_iterator::const_iterator()
```

AST · строки 807–808

```
808 Инициализирует — : _bits(NULL), _index(0)
808 Пустое тело функции.
```

<a id="sym-760156"></a>

## TfBits::View::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 810 · function

```
reference TfBits::View::const_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает dereference()
```

<a id="sym-760157"></a>

## TfBits::View::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 811 · function

```
pointer TfBits::View::const_iterator::operator ->() const
```

AST · строки 811–811

```
811 Возвращает &(dereference())
```

<a id="sym-760158"></a>

## TfBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 813 · function

```
const_iterator & TfBits::View::const_iterator::operator ++()
```

Границы Ctags · строки 813–816

```
814 Вызывает increment()
815 Возвращает *this
```

<a id="sym-760159"></a>

## TfBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 818 · function

```
const_iterator TfBits::View::const_iterator::operator ++(int)
```

AST · строки 818–822

```
819 Объявляет — const_iterator r(*this);
820 Вызывает increment()
821 Возвращает r
```

<a id="sym-760160"></a>

## TfBits::View::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 824 · function

```
bool TfBits::View::const_iterator::operator ==(const const_iterator & rhs) const
```

Возвращает результат equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–826

```
825 Возвращает equal(rhs)
```

<a id="sym-760161"></a>

## TfBits::View::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 828 · function

```
bool TfBits::View::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 828–830

```
829 Возвращает !equal(rhs)
```

<a id="sym-760162"></a>

## TfBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 837 · function

```
TfBits::View::const_iterator::const_iterator(const TfBits * bits,size_t index)
```

AST · строки 837–839

```
839 Инициализирует — : _bits(bits), _index(index)
839 Пустое тело функции.
```

<a id="sym-760163"></a>

## TfBits::View::const_iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 841 · function

```
bool TfBits::View::const_iterator::equal(const const_iterator & rhs) const
```

AST · строки 841–843

```
842 Возвращает _bits == rhs._bits && _index == rhs._index
```

<a id="sym-760164"></a>

## TfBits::View::const_iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 845 · function

```
void TfBits::View::const_iterator::increment()
```

AST · строки 845–852

```
846 Операция — ++_index
848 Если (mode == AllSet)
849   Записывает в _index значение _bits->FindNextSet(_index)
850 Иначе
850   Если (mode == AllUnset)
851     Записывает в _index значение _bits->FindNextUnset(_index)
```

<a id="sym-760165"></a>

## TfBits::View::const_iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 854 · function

```
const size_t & TfBits::View::const_iterator::dereference() const
```

Границы Ctags · строки 854–856

```
855 Возвращает _index
```

<a id="sym-760166"></a>

## TfBits::View::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 870 · function

```
const_iterator TfBits::View::begin() const
```

AST · строки 870–878

```
871 Объявляет — size_t start = 0;
872 Если (mode == AllSet)
873   Записывает в start значение _bits->GetFirstSet()
874 Иначе
874   Если (mode == AllUnset)
875     Записывает в start значение _bits->FindNextUnset(0)
877 Возвращает const_iterator(_bits, start)
```

<a id="sym-760167"></a>

## TfBits::View::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 880 · function

```
const_iterator TfBits::View::end() const
```

AST · строки 880–882

```
881 Возвращает const_iterator(_bits, _bits->GetSize())
```

<a id="sym-760168"></a>

## TfBits::View::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 886 · function

```
bool TfBits::View::IsEmpty() const
```

AST · строки 886–888

```
887 Возвращает begin() == end()
```

<a id="sym-760169"></a>

## TfBits::View::View

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 896 · function

```
TfBits::View::View(const TfBits * bits)
```

AST · строки 896–897

```
897 Инициализирует — : _bits(bits)
897 Пустое тело функции.
```

<a id="sym-760170"></a>

## TfBits::GetAllView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 908 · function

```
AllView TfBits::GetAllView() const
```

Возвращает результат AllView с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–910

```
909 Возвращает AllView(this)
```

<a id="sym-760171"></a>

## TfBits::GetAllSetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 914 · function

```
AllSetView TfBits::GetAllSetView() const
```

Возвращает результат AllSetView с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–916

```
915 Возвращает AllSetView(this)
```

<a id="sym-760172"></a>

## TfBits::GetAllUnsetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 920 · function

```
AllUnsetView TfBits::GetAllUnsetView() const
```

Возвращает результат AllUnsetView с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–922

```
921 Возвращает AllUnsetView(this)
```

<a id="sym-760173"></a>

## TfBits::_CountNumSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 930 · prototype

```
TF_API size_t TfBits::_CountNumSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760174"></a>

## TfBits::_FindNextSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 936 · prototype

```
TF_API size_t TfBits::_FindNextSet(size_t index,size_t startBit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760175"></a>

## TfBits::_FindPrevSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 942 · prototype

```
TF_API size_t TfBits::_FindPrevSet(size_t index,size_t startBit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760176"></a>

## TfBits::_FindNextUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 948 · prototype

```
TF_API size_t TfBits::_FindNextUnset(size_t index,size_t startBit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760177"></a>

## TfBits::_ClearTrailingBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 953 · prototype

```
TF_API void TfBits::_ClearTrailingBits()
```

Реализация для этой записи пока не установлена.

<a id="sym-760178"></a>

## TfBits::_Or

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 958 · prototype

```
TF_API void TfBits::_Or(const TfBits & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-760179"></a>

## TfBits::_Alloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 965 · function

```
uint64_t * TfBits::_Alloc(size_t numWords)
```

AST · строки 965–974

```
967 Если (!numWords)
968   Возвращает NULL
970 Если (numWords == 1)
971   Возвращает &_inlineData
973 Возвращает new uint64_t[numWords]
```

<a id="sym-760180"></a>

## TfBits::_Free

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 977 · function

```
void TfBits::_Free(uint64_t * data,size_t numWords)
```

AST · строки 977–981

```
979 Если (numWords > 1)
980   Операция — delete [] data
```

<a id="sym-760181"></a>

## TfBits::_RelaxedAtomicSize_t::_RelaxedAtomicSize_t

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 996 · function

```
TfBits::_RelaxedAtomicSize_t::_RelaxedAtomicSize_t()
```

AST · строки 996–998

```
997 Инициализирует — : _n{}
998 Пустое тело функции.
```

<a id="sym-760182"></a>

## TfBits::_RelaxedAtomicSize_t::_RelaxedAtomicSize_t

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1000 · function

```
TfBits::_RelaxedAtomicSize_t::_RelaxedAtomicSize_t(size_t n)
```

AST · строки 1000–1002

```
1001 Инициализирует — : _n{n}
1002 Пустое тело функции.
```

<a id="sym-760183"></a>

## TfBits::_RelaxedAtomicSize_t::Increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1004 · function

```
void TfBits::_RelaxedAtomicSize_t::Increment()
```

Передаёт управление _n.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1004–1006

```
1005 Вызывает _n.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-760184"></a>

## TfBits::_RelaxedAtomicSize_t::Decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1008 · function

```
void TfBits::_RelaxedAtomicSize_t::Decrement()
```

Передаёт управление _n.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1008–1010

```
1009 Вызывает _n.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-760185"></a>

## TfBits::_RelaxedAtomicSize_t::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1012 · function

```
size_t TfBits::_RelaxedAtomicSize_t::Load() const
```

Возвращает результат _n.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1014

```
1013 Возвращает _n.load(std::memory_order_relaxed)
```

<a id="sym-760186"></a>

## TfBits::_RelaxedAtomicSize_t::Store

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1016 · function

```
void TfBits::_RelaxedAtomicSize_t::Store(size_t n)
```

Передаёт управление _n.store с аргументами n, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1018

```
1017 Вызывает _n.store(n, std::memory_order_relaxed)
```

<a id="sym-760187"></a>

## TfBits::_RelaxedAtomicSize_t::NonAtomicSwap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1023 · function

```
void TfBits::_RelaxedAtomicSize_t::NonAtomicSwap(_RelaxedAtomicSize_t & other)
```

AST · строки 1023–1028

```
1024 Объявляет — const size_t n = _n.load(std::memory_order_relaxed);
1025 Объявляет — const size_t o = other._n.load(std::memory_order_relaxed);
1026 Вызывает _n.store(o, std::memory_order_relaxed)
1027 Вызывает other._n.store(n, std::memory_order_relaxed)
```

<a id="sym-760188"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/bits.h, строка 1075 · prototype

```
TF_API std::ostream & operator <<(std::ostream & out,const TfBits & bits)
```

Комментарий исходника

```
! \brief Output a TfBits, as a stream of 0s and 1s.
\ingroup group_tf_DebuggingOutput
```

<a id="sym-760189"></a>

## TfCallContext::TfCallContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 36 · function

```
TfCallContext::TfCallContext()
```

AST · строки 36–41

```
37 Инициализирует — : _file(nullptr) , _function(nullptr) , _line(0) , _prettyFunction(nullptr) , _hidden(false)
41 Пустое тело функции.
```

<a id="sym-760190"></a>

## TfCallContext::TfCallContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 43 · function

```
TfCallContext::TfCallContext(char const * file,char const * function,size_t line,char const * prettyFunction)
```

AST · строки 43–53

```
46 Инициализирует — : _file(file), _function(function), _line(line), _prettyFunction(prettyFunction), _hidden(false)
52 Пустое тело функции.
```

<a id="sym-760191"></a>

## TfCallContext::GetFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 55 · function

```
char const * TfCallContext::GetFile() const
```

AST · строки 55–57

```
56 Возвращает _file
```

<a id="sym-760192"></a>

## TfCallContext::GetFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 59 · function

```
char const * TfCallContext::GetFunction() const
```

AST · строки 59–61

```
60 Возвращает _function
```

<a id="sym-760193"></a>

## TfCallContext::GetLine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 63 · function

```
size_t TfCallContext::GetLine() const
```

AST · строки 63–65

```
64 Возвращает _line
```

<a id="sym-760194"></a>

## TfCallContext::GetPrettyFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 67 · function

```
char const * TfCallContext::GetPrettyFunction() const
```

AST · строки 67–69

```
68 Возвращает _prettyFunction
```

<a id="sym-760195"></a>

## TfCallContext::Hide

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 71 · function

```
TfCallContext const & TfCallContext::Hide() const
```

Границы Ctags · строки 71–74

```
72 Записывает в _hidden значение true
73 Возвращает *this
```

<a id="sym-760196"></a>

## TfCallContext::IsHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 76 · function

```
bool TfCallContext::IsHidden() const
```

AST · строки 76–78

```
77 Возвращает _hidden
```

<a id="sym-760197"></a>

## TfCallContext::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/callContext.h, строка 80 · function

```
TfCallContext::operator bool() const
```

Границы Ctags · строки 80–82

```
81 Возвращает _file && _function && *_file && *_function
```

<a id="sym-760198"></a>

## TfCompressedBits::_WordArray::_WordArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 77 · function

```
TfCompressedBits::_WordArray::_WordArray()
```

AST · строки 77–80

```
77 Инициализирует — : _data(_local), _numAllocated(LOCAL_SIZE), _num(0)
80 Пустое тело функции.
```

<a id="sym-760199"></a>

## TfCompressedBits::_WordArray::_WordArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 82 · function

```
TfCompressedBits::_WordArray::_WordArray(const _WordArray & rhs)
```

AST · строки 82–87

```
82 Инициализирует — : _data(_local), _numAllocated(LOCAL_SIZE), _num(rhs._num)
86 Вызывает _Duplicate(rhs)
```

<a id="sym-760200"></a>

## TfCompressedBits::_WordArray::~_WordArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 89 · function

```
TfCompressedBits::_WordArray::~_WordArray()
```

Передаёт управление _Deallocate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает _Deallocate()
```

<a id="sym-760201"></a>

## TfCompressedBits::_WordArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 93 · function

```
_WordArray & TfCompressedBits::_WordArray::operator =(const _WordArray & rhs)
```

Границы Ctags · строки 93–100

```
94 Если (this == &rhs)
95   Возвращает *this
98 Вызывает _Duplicate(rhs)
99 Возвращает *this
```

<a id="sym-760202"></a>

## TfCompressedBits::_WordArray::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 103 · function

```
void TfCompressedBits::_WordArray::Clear()
```

Выполняет присваивание _num из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–105

```
104 Записывает в _num значение 0
```

<a id="sym-760203"></a>

## TfCompressedBits::_WordArray::PushBack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 108 · function

```
void TfCompressedBits::_WordArray::PushBack(_WordType value)
```

AST · строки 108–117

```
110 Если (_num >= _numAllocated)
111   Вызывает _Reallocate()
115 Записывает в _data[_num] значение value
116 Операция — ++_num
```

<a id="sym-760204"></a>

## TfCompressedBits::_WordArray::PopBack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 120 · function

```
void TfCompressedBits::_WordArray::PopBack()
```

AST · строки 120–122

```
121 Операция — --_num
```

<a id="sym-760205"></a>

## TfCompressedBits::_WordArray::PopBackNum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 125 · function

```
void TfCompressedBits::_WordArray::PopBackNum(uint32_t popNum)
```

AST · строки 125–127

```
126 Обновляет _num операцией -= с popNum
```

<a id="sym-760206"></a>

## TfCompressedBits::_WordArray::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 131 · function

```
void TfCompressedBits::_WordArray::MoveInto(_WordArray & rhs)
```

AST · строки 131–155

```
132 Записывает в rhs._numAllocated значение _numAllocated
133 Записывает в rhs._num значение _num
135 Вызывает rhs._Deallocate()
138 Если (_IsStoredLocally())
141   Цикл — for (size_t i = 0; i < LOCAL_SIZE; ++i)
142     Записывает в rhs._data[i] значение _data[i]
147 Иначе
148   Записывает в rhs._data значение _data
152   Записывает в _data значение _local
153   Записывает в _numAllocated значение LOCAL_SIZE
```

<a id="sym-760207"></a>

## TfCompressedBits::_WordArray::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 158 · function

```
void TfCompressedBits::_WordArray::Swap(_WordArray & rhs)
```

AST · строки 158–167

```
159 Если (!_IsStoredLocally() && !rhs._IsStoredLocally())
160   Вызывает std::swap(_data, rhs._data)
161   Вызывает std::swap(_numAllocated, rhs._numAllocated)
162   Вызывает std::swap(_num, rhs._num)
163 Иначе
165   Вызывает std::swap(*this, rhs)
```

<a id="sym-760208"></a>

## TfCompressedBits::_WordArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 170 · function

```
_WordType & TfCompressedBits::_WordArray::operator [](size_t index)
```

Возвращает результат индексирования _data значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 170–172

```
171 Возвращает _data[index]
```

<a id="sym-760209"></a>

## TfCompressedBits::_WordArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 174 · function

```
const _WordType & TfCompressedBits::_WordArray::operator [](size_t index) const
```

Возвращает результат индексирования _data значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 174–176

```
175 Возвращает _data[index]
```

<a id="sym-760210"></a>

## TfCompressedBits::_WordArray::GetNum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 179 · function

```
uint32_t TfCompressedBits::_WordArray::GetNum() const
```

AST · строки 179–181

```
180 Возвращает _num
```

<a id="sym-760211"></a>

## TfCompressedBits::_WordArray::GetNumAllocated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 184 · function

```
uint32_t TfCompressedBits::_WordArray::GetNumAllocated() const
```

AST · строки 184–186

```
185 Возвращает _numAllocated
```

<a id="sym-760212"></a>

## TfCompressedBits::_WordArray::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 189 · function

```
const _WordType * TfCompressedBits::_WordArray::Begin() const
```

AST · строки 189–191

```
190 Возвращает _data
```

<a id="sym-760213"></a>

## TfCompressedBits::_WordArray::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 194 · function

```
const _WordType * TfCompressedBits::_WordArray::End() const
```

AST · строки 194–196

```
195 Возвращает _data + _num
```

<a id="sym-760214"></a>

## TfCompressedBits::_WordArray::Front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 199 · function

```
_WordType & TfCompressedBits::_WordArray::Front()
```

Возвращает результат индексирования _data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 199–201

```
200 Возвращает _data[0]
```

<a id="sym-760215"></a>

## TfCompressedBits::_WordArray::Front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 203 · function

```
const _WordType & TfCompressedBits::_WordArray::Front() const
```

Возвращает результат индексирования _data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 203–205

```
204 Возвращает _data[0]
```

<a id="sym-760216"></a>

## TfCompressedBits::_WordArray::Back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 208 · function

```
_WordType & TfCompressedBits::_WordArray::Back()
```

Границы Ctags · строки 208–210

```
209 Возвращает _data[_num - 1]
```

<a id="sym-760217"></a>

## TfCompressedBits::_WordArray::Back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 212 · function

```
const _WordType & TfCompressedBits::_WordArray::Back() const
```

Границы Ctags · строки 212–214

```
213 Возвращает _data[_num - 1]
```

<a id="sym-760218"></a>

## TfCompressedBits::_WordArray::_IsStoredLocally

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 217 · function

```
bool TfCompressedBits::_WordArray::_IsStoredLocally() const
```

Результат определяет оператор == для левого операнда _data и правого операнда _local.

AST · строки 217–219

```
218 Возвращает _data == _local
```

<a id="sym-760219"></a>

## TfCompressedBits::_WordArray::_Deallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 221 · function

```
void TfCompressedBits::_WordArray::_Deallocate()
```

AST · строки 221–226

```
222 Если (!_IsStoredLocally())
223   Операция — delete[] _data
224   Записывает в _data значение _local
```

<a id="sym-760220"></a>

## TfCompressedBits::_WordArray::_Duplicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 228 · function

```
void TfCompressedBits::_WordArray::_Duplicate(const _WordArray & rhs)
```

AST · строки 228–248

```
229 Если (rhs._num > 0)
230   Если (_numAllocated < rhs._num)
231     Вызывает _Deallocate()
232     Записывает в _data значение new _WordType[rhs._numAllocated]
233     Записывает в _numAllocated значение rhs._numAllocated
236   Если (rhs._IsStoredLocally())
239     Цикл — for (size_t i = 0; i < LOCAL_SIZE; ++i)
240       Записывает в _data[i] значение rhs._data[i]
242   Иначе
243     Вызывает memcpy(_data, rhs._data, sizeof(_WordType) * rhs._num)
247 Записывает в _num значение rhs._num
```

<a id="sym-760221"></a>

## TfCompressedBits::_WordArray::_Reallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 250 · function

```
void TfCompressedBits::_WordArray::_Reallocate()
```

AST · строки 250–256

```
251 Обновляет _numAllocated операцией <<= с 1
252 Объявляет — _WordType *newData = new _WordType[_numAllocated];
253 Вызывает memcpy(newData, _data, sizeof(_WordType) * _num)
254 Вызывает _Deallocate()
255 Записывает в _data значение newData
```

<a id="sym-760222"></a>

## TfCompressedBits::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 284 · function

```
size_t TfCompressedBits::Hash::operator ()(const TfCompressedBits & bits) const
```

Возвращает результат bits.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает bits.GetHash()
```

<a id="sym-760223"></a>

## TfCompressedBits::FastHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 296 · function

```
size_t TfCompressedBits::FastHash::operator ()(const TfCompressedBits & bits) const
```

AST · строки 296–316

```
297 Если (bits.GetSize() == 0)
298   Возвращает 0
302 Объявляет — size_t hash = TfHash::Combine( bits.GetSize(), bits._runningBit, bits._platforms.GetNum());
308 Объявляет — const uint32_t n = std::min<uint32_t>( bits._platforms.GetNum(), ARCH_CACHE_LINE_SIZE / sizeof(uint32_t));
311 Цикл — for (uint32_t i = 0; i < n; ++i)
312   Записывает в hash значение TfHash::Combine(hash, bits._platforms[i])
315 Возвращает hash
```

<a id="sym-760224"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 321 · function

```
TfCompressedBits::TfCompressedBits(size_t num=0)
```

AST · строки 321–325

```
321 Инициализирует — : _num(num), _runningBit(0)
324 Вызывает _platforms.PushBack(num)
```

<a id="sym-760225"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 329 · function

```
TfCompressedBits::TfCompressedBits(size_t num,size_t first,size_t last)
```

AST · строки 329–363

```
329 Инициализирует — : _num(num), _runningBit(0)
334 Если (num == 0)
335   Вызывает _platforms.PushBack(0)
336   Завершает вызов без значения
340 Если (!TF_VERIFY(first < num && last < num && first <= last))
341   Вызывает _platforms.PushBack(num)
342   Завершает вызов без значения
345 Объявляет — size_t trailingZeroes = 0;
346 Объявляет — const size_t range = last - first + 1;
347 Если (first == 0)
348   Записывает в _runningBit значение 1
349   Вызывает _platforms.PushBack(range)
350   Записывает в trailingZeroes значение num - range
351 Иначе
352   Вызывает _platforms.PushBack(first)
353   Вызывает _platforms.PushBack(range)
354   Записывает в trailingZeroes значение num - last - 1
360 Если (trailingZeroes != 0)
361   Вызывает _platforms.PushBack(trailingZeroes)
```

<a id="sym-760226"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 367 · function

```
TfCompressedBits::TfCompressedBits(const TfCompressedBits & rhs)
```

AST · строки 367–370

```
367 Инициализирует — : _platforms(rhs._platforms), _num(rhs._num), _runningBit(rhs._runningBit)
370 Пустое тело функции.
```

<a id="sym-760227"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 376 · function

```
TfCompressedBits::TfCompressedBits(const TfCompressedBits & rhs,ComplementTagType)
```

AST · строки 376–383

```
376 Инициализирует — : _platforms(rhs._platforms), _num(rhs._num), _runningBit(1 - rhs._runningBit)
380 Если (_num == 0)
381   Записывает в _runningBit значение 0
```

<a id="sym-760228"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 388 · prototype

```
TF_API TfCompressedBits::TfCompressedBits(const TfBits & bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-760229"></a>

## TfCompressedBits::TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 392 · function

```
TfCompressedBits::TfCompressedBits(TfCompressedBits && rhs)
```

AST · строки 392–399

```
392 Инициализирует — : _num(rhs._num), _runningBit(rhs._runningBit)
395 Вызывает rhs._platforms.MoveInto(_platforms)
396 Вызывает rhs._platforms.Clear()
397 Записывает в rhs._num значение 0
398 Записывает в rhs._runningBit значение 0
```

<a id="sym-760230"></a>

## TfCompressedBits::~TfCompressedBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 403 · function

```
TfCompressedBits::~TfCompressedBits()
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-760231"></a>

## TfCompressedBits::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 407 · function

```
TfCompressedBits & TfCompressedBits::operator =(const TfCompressedBits & rhs)
```

Границы Ctags · строки 407–417

```
408 Если (this == &rhs)
409   Возвращает *this
412 Записывает в _platforms значение rhs._platforms
413 Записывает в _num значение rhs._num
414 Записывает в _runningBit значение rhs._runningBit
416 Возвращает *this
```

<a id="sym-760232"></a>

## TfCompressedBits::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 421 · function

```
TfCompressedBits & TfCompressedBits::operator =(TfCompressedBits && rhs)
```

Границы Ctags · строки 421–434

```
422 Если (this == &rhs)
423   Возвращает *this
426 Записывает в _num значение rhs._num
427 Записывает в _runningBit значение rhs._runningBit
428 Вызывает rhs._platforms.MoveInto(_platforms)
429 Вызывает rhs._platforms.Clear()
430 Записывает в rhs._num значение 0
431 Записывает в rhs._runningBit значение 0
433 Возвращает *this
```

<a id="sym-760233"></a>

## TfCompressedBits::ResizeKeepContents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 438 · function

```
void TfCompressedBits::ResizeKeepContents(size_t num)
```

AST · строки 438–473

```
439 Если (_num == num)
440   Завершает вызов без значения
444 Если (num == 0)
445   Вызывает _platforms.Clear()
446   Вызывает _platforms.PushBack(0)
447   Записывает в _runningBit значение 0
448   Записывает в _num значение 0
449   Завершает вызов без значения
453 Если (_num < num)
454   Если ((UINT32_C(1) - _runningBit) == (_platforms.GetNum() & UINT32_C(1)))
456     Обновляет _platforms.Back() операцией += с (num - _num)
457   Иначе
458     Вызывает _platforms.PushBack(num - _num)
463 Иначе
463   Если (_num > num)
464     Объявляет — uint32_t diff = _num - num;
465     Цикл с условием — while (_platforms.Back() <= diff)
466       Обновляет diff операцией -= с _platforms.Back()
467       Вызывает _platforms.PopBack()
469     Обновляет _platforms.Back() операцией -= с diff
472 Записывает в _num значение num
```

<a id="sym-760234"></a>

## TfCompressedBits::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 477 · function

```
void TfCompressedBits::Swap(TfCompressedBits & rhs)
```

AST · строки 477–481

```
478 Вызывает std::swap(_num, rhs._num)
479 Вызывает std::swap(_runningBit, rhs._runningBit)
480 Вызывает _platforms.Swap(rhs._platforms)
```

<a id="sym-760235"></a>

## TfCompressedBits::ClearAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 485 · function

```
void TfCompressedBits::ClearAll()
```

AST · строки 485–493

```
486 Если (_num <= 0 || (_runningBit == 0 && _platforms.GetNum() == 1))
487   Завершает вызов без значения
490 Записывает в _runningBit значение 0
491 Вызывает _platforms.Clear()
492 Вызывает _platforms.PushBack(_num)
```

<a id="sym-760236"></a>

## TfCompressedBits::SetAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 497 · function

```
void TfCompressedBits::SetAll()
```

AST · строки 497–505

```
498 Если (_num <= 0 || (_runningBit == 1 && _platforms.GetNum() == 1))
499   Завершает вызов без значения
502 Записывает в _runningBit значение 1
503 Вызывает _platforms.Clear()
504 Вызывает _platforms.PushBack(_num)
```

<a id="sym-760237"></a>

## TfCompressedBits::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 511 · function

```
void TfCompressedBits::Clear(size_t index)
```

AST · строки 511–519

```
512 Если (!TF_VERIFY(index < _num))
513   Завершает вызов без значения
516 Объявляет — TfCompressedBits tmp(_num, index, index);
517 Вызывает tmp.Complement()
518 Обновляет *this операцией &= с tmp
```

<a id="sym-760238"></a>

## TfCompressedBits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 525 · function

```
void TfCompressedBits::Set(size_t index)
```

AST · строки 525–532

```
526 Если (!TF_VERIFY(index < _num))
527   Завершает вызов без значения
530 Объявляет — TfCompressedBits tmp(_num, index, index);
531 Обновляет *this операцией |= с tmp
```

<a id="sym-760239"></a>

## TfCompressedBits::SetRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 538 · function

```
void TfCompressedBits::SetRange(size_t first,size_t last)
```

AST · строки 538–542

```
540 Объявляет — TfCompressedBits tmp(_num, first, last);
541 Обновляет *this операцией |= с tmp
```

<a id="sym-760240"></a>

## TfCompressedBits::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 547 · function

```
void TfCompressedBits::Append(size_t num,bool value)
```

AST · строки 547–567

```
548 Если (num == 0)
549   Завершает вызов без значения
552 Если (_num == 0)
553   Записывает в _platforms[0] значение num
554   Записывает в _runningBit значение value
555   Записывает в _num значение num
556   Завершает вызов без значения
559 Объявляет — const bool lastValue = _runningBit == (_platforms.GetNum() & 1);
560 Если (value == lastValue)
561   Обновляет _platforms.Back() операцией += с num
562 Иначе
563   Вызывает _platforms.PushBack(num)
566 Обновляет _num операцией += с num
```

<a id="sym-760241"></a>

## TfCompressedBits::Assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 571 · function

```
void TfCompressedBits::Assign(size_t index,bool value)
```

AST · строки 571–577

```
572 Если (value)
573   Вызывает Set(index)
574 Иначе
575   Вызывает Clear(index)
```

<a id="sym-760242"></a>

## TfCompressedBits::ShiftRight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 582 · function

```
void TfCompressedBits::ShiftRight(size_t bits)
```

AST · строки 582–610

```
583 Если (_num == 0 || bits == 0)
584   Завершает вызов без значения
588 Если (_runningBit == 0)
589   Обновляет _platforms.Front() операцией += с bits
595 Иначе
596   Записывает в _runningBit значение 0
597   Вызывает _platforms.PushBack(0)
598   Цикл — for (size_t i = _platforms.GetNum() - 1; i > 0; --i)
599     Записывает в _platforms[i] значение _platforms[i - 1]
601   Записывает в _platforms[0] значение bits
605 Цикл с условием — while (_platforms.Back() <= bits)
606   Обновляет bits операцией -= с _platforms.Back()
607   Вызывает _platforms.PopBack()
609 Обновляет _platforms.Back() операцией -= с bits
```

<a id="sym-760243"></a>

## TfCompressedBits::ShiftLeft

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 615 · function

```
void TfCompressedBits::ShiftLeft(size_t bits)
```

AST · строки 615–666

```
616 Если (_num == 0 || bits == 0)
617   Завершает вызов без значения
621 Объявляет — size_t trimBits = bits;
622 Объявляет — size_t platformIndex = 0;
623 Цикл с условием — while (platformIndex < _platforms.GetNum() && _platforms[platformIndex] <= trimBits)
625   Обновляет trimBits операцией -= с _platforms[platformIndex]
626   Операция — ++platformIndex
631 Если (platformIndex < _platforms.GetNum())
632   Обновляет _platforms[platformIndex] операцией -= с trimBits
633 Иначе
634   Вызывает _platforms.Clear()
635   Записывает в _runningBit значение 0
636   Записывает в platformIndex значение 0
640 Если (platformIndex > 0)
643   Объявляет — const size_t last = _platforms.GetNum() - platformIndex;
644   Цикл — for (size_t i = 0; i < last; ++i)
645     Записывает в _platforms[i] значение _platforms[i + platformIndex]
647   Вызывает _platforms.PopBackNum(platformIndex)
650   Если (platformIndex & 1)
651     Записывает в _runningBit значение 1 - _runningBit
657 Если ((UINT32_C(1) - _runningBit) == (_platforms.GetNum() & UINT32_C(1)))
659   Обновляет _platforms.Back() операцией += с bits
660   Завершает вызов без значения
665 Вызывает _platforms.PushBack(std::min<_WordType>(_num, bits))
```

<a id="sym-760244"></a>

## TfCompressedBits::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 673 · function

```
bool TfCompressedBits::IsSet(size_t index) const
```

AST · строки 673–680

```
674 Если (!TF_VERIFY(index < _num))
675   Возвращает false
678 Объявляет — size_t platformIndex, bitCount;
679 Возвращает _LinearSearch(index, &platformIndex, &bitCount) == 1
```

<a id="sym-760245"></a>

## TfCompressedBits::FindNthSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 691 · function

```
size_t TfCompressedBits::FindNthSet(size_t nth) const
```

AST · строки 691–717

```
692 Объявляет — size_t index = 0;
693 Объявляет — size_t count = 0;
694 Объявляет — uint8_t bit = _runningBit;
698 Цикл — for (size_t i = 0; i < _platforms.GetNum(); ++i)
699   Объявляет — const _WordType platform = _platforms[i];
706   Если (((count + platform) * bit) > nth)
707     Возвращает index + (nth - count)
710   Обновляет index операцией += с platform
711   Обновляет count операцией += с (platform * bit)
712   Записывает в bit значение 1 - bit
716 Возвращает _num
```

<a id="sym-760246"></a>

## TfCompressedBits::FindNextSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 725 · function

```
size_t TfCompressedBits::FindNextSet(size_t index) const
```

AST · строки 725–739

```
727 Если (index >= _num)
728   Возвращает _num
731 Объявляет — size_t platformIndex, bitCount;
732 Объявляет — const uint8_t bit = _LinearSearch(index, &platformIndex, &bitCount);
734 Если (bit == 1)
735   Возвращает index
738 Возвращает bitCount
```

<a id="sym-760247"></a>

## TfCompressedBits::FindPrevSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 747 · function

```
size_t TfCompressedBits::FindPrevSet(size_t index) const
```

AST · строки 747–766

```
749 Если (index >= _num)
750   Возвращает _num
753 Объявляет — size_t platformIndex, bitCount;
754 Объявляет — const uint8_t bit = _LinearSearch(index, &platformIndex, &bitCount);
756 Если (bit == 1)
757   Возвращает index
760 Объявляет — const size_t first = bitCount - _platforms[platformIndex];
761 Если (first > 0)
762   Возвращает first - 1
765 Возвращает _num
```

<a id="sym-760248"></a>

## TfCompressedBits::FindNextUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 774 · function

```
size_t TfCompressedBits::FindNextUnset(size_t index) const
```

AST · строки 774–788

```
776 Если (index >= _num)
777   Возвращает _num
780 Объявляет — size_t platformIndex, bitCount;
781 Объявляет — const uint8_t bit = _LinearSearch(index, &platformIndex, &bitCount);
783 Если (bit == 0)
784   Возвращает index
787 Возвращает bitCount
```

<a id="sym-760249"></a>

## TfCompressedBits::Count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 792 · function

```
void TfCompressedBits::Count(size_t * numSet,size_t * maxGap) const
```

AST · строки 792–810

```
793 Объявляет — const uint32_t lastIndex = _platforms.GetNum() - 1;
794 Объявляет — uint32_t num = 0;
795 Объявляет — uint32_t max = 0;
796 Объявляет — uint8_t bit = _runningBit;
797 Цикл — for (size_t i = 0; i < _platforms.GetNum(); ++i)
799   Если (bit == 1)
800     Обновляет num операцией += с _platforms[i]
803   Иначе
803     Если (i > 0 && i < lastIndex)
804       Записывает в max значение std::max(max, _platforms[i])
806   Записывает в bit значение 1 - bit
808 Записывает в *numSet значение num
809 Записывает в *maxGap значение max
```

<a id="sym-760250"></a>

## TfCompressedBits::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 814 · function

```
size_t TfCompressedBits::GetSize() const
```

AST · строки 814–816

```
815 Возвращает _num
```

<a id="sym-760251"></a>

## TfCompressedBits::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 820 · function

```
bool TfCompressedBits::IsEmpty() const
```

Результат определяет оператор == для левого операнда _num и правого операнда 0.

AST · строки 820–822

```
821 Возвращает _num == 0
```

<a id="sym-760252"></a>

## TfCompressedBits::GetFirstSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 827 · function

```
size_t TfCompressedBits::GetFirstSet() const
```

AST · строки 827–833

```
828 Если (_num == 0 || _runningBit == 1)
829   Возвращает 0
832 Возвращает _platforms.Front()
```

<a id="sym-760253"></a>

## TfCompressedBits::GetLastSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 838 · function

```
size_t TfCompressedBits::GetLastSet() const
```

AST · строки 838–851

```
840 Если (_num == 0 || (_runningBit == 0 && _platforms.GetNum() == 1))
841   Возвращает _num
846 Если (_runningBit == (_platforms.GetNum() & 1))
847   Возвращает _num - 1
850 Возвращает _num - 1 - _platforms.Back()
```

<a id="sym-760254"></a>

## TfCompressedBits::GetNumSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 855 · function

```
size_t TfCompressedBits::GetNumSet() const
```

AST · строки 855–861

```
856 Объявляет — size_t numSet = 0;
857 Цикл — for (size_t i = 1 - _runningBit; i < _platforms.GetNum(); i += 2)
858   Обновляет numSet операцией += с _platforms[i]
860 Возвращает numSet
```

<a id="sym-760255"></a>

## TfCompressedBits::GetNumPlatforms

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 865 · function

```
size_t TfCompressedBits::GetNumPlatforms() const
```

AST · строки 865–871

```
866 Если (_num == 0)
867   Возвращает 0
870 Возвращает _platforms.GetNum()
```

<a id="sym-760256"></a>

## TfCompressedBits::GetNumSetPlatforms

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 875 · function

```
size_t TfCompressedBits::GetNumSetPlatforms() const
```

AST · строки 875–882

```
876 Если (_num == 0)
877   Возвращает 0
880 Объявляет — const uint32_t numP = _platforms.GetNum();
881 Возвращает (numP / 2) + (numP & _runningBit)
```

<a id="sym-760257"></a>

## TfCompressedBits::GetNumUnsetPlatforms

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 886 · function

```
size_t TfCompressedBits::GetNumUnsetPlatforms() const
```

AST · строки 886–893

```
887 Если (_num == 0)
888   Возвращает 0
891 Объявляет — const uint32_t numP = _platforms.GetNum();
892 Возвращает (numP / 2) + (numP & (1 - _runningBit))
```

<a id="sym-760258"></a>

## TfCompressedBits::AreAllSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 897 · function

```
bool TfCompressedBits::AreAllSet() const
```

AST · строки 897–899

```
898 Возвращает _num == 0 || (_runningBit == 1 && _platforms.GetNum() == 1)
```

<a id="sym-760259"></a>

## TfCompressedBits::AreAllUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 903 · function

```
bool TfCompressedBits::AreAllUnset() const
```

AST · строки 903–905

```
904 Возвращает !IsAnySet()
```

<a id="sym-760260"></a>

## TfCompressedBits::IsAnySet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 909 · function

```
bool TfCompressedBits::IsAnySet() const
```

AST · строки 909–911

```
910 Возвращает _num > 0 && (_runningBit == 1 || _platforms.GetNum() > 1)
```

<a id="sym-760261"></a>

## TfCompressedBits::IsAnyUnset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 915 · function

```
bool TfCompressedBits::IsAnyUnset() const
```

AST · строки 915–917

```
916 Возвращает _num > 0 && (_runningBit == 0 || _platforms.GetNum() > 1)
```

<a id="sym-760262"></a>

## TfCompressedBits::AreContiguouslySet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 923 · function

```
bool TfCompressedBits::AreContiguouslySet() const
```

AST · строки 923–930

```
924 Объявляет — const uint32_t numP = _platforms.GetNum();
925 Возвращает _num > 0 && numP <= 3 && (numP == 2 || (_runningBit == 1 && numP == 1) || (_runningBit == 0 && numP == 3))
```

<a id="sym-760263"></a>

## TfCompressedBits::GetAllocatedSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 934 · function

```
size_t TfCompressedBits::GetAllocatedSize() const
```

AST · строки 934–941

```
936 Объявляет — size_t size = sizeof(TfCompressedBits);
937 Если (_platforms.GetNumAllocated() > _WordArray::LOCAL_SIZE)
938   Обновляет size операцией += с sizeof(_WordType) * _platforms.GetNumAllocated()
940 Возвращает size
```

<a id="sym-760264"></a>

## TfCompressedBits::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 946 · prototype

```
TF_API size_t TfCompressedBits::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760265"></a>

## TfCompressedBits::GetAsStringLeftToRight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 952 · prototype

```
TF_API std::string TfCompressedBits::GetAsStringLeftToRight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760266"></a>

## TfCompressedBits::GetAsStringRightToLeft

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 958 · prototype

```
TF_API std::string TfCompressedBits::GetAsStringRightToLeft() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760267"></a>

## TfCompressedBits::GetAsRLEString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 964 · prototype

```
TF_API std::string TfCompressedBits::GetAsRLEString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760268"></a>

## TfCompressedBits::FromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 980 · prototype

```
TF_API TfCompressedBits TfCompressedBits::FromString(const std::string & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-760269"></a>

## TfCompressedBits::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 987 · function

```
bool TfCompressedBits::operator ==(const TfCompressedBits & rhs) const
```

AST · строки 987–1011

```
988 Если (this == &rhs || (_num == 0 && rhs._num == 0))
989   Возвращает true
993 Если (_num == rhs._num && _runningBit == rhs._runningBit && _platforms.GetNum() == rhs._platforms.GetNum())
998   Цикл — for (size_t i = 0; i < _platforms.GetNum(); ++i)
1000     Если (_platforms[i] != rhs._platforms[i])
1001       Возвращает false
1006   Возвращает true
1010 Возвращает false
```

<a id="sym-760270"></a>

## TfCompressedBits::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1015 · function

```
bool TfCompressedBits::operator !=(const TfCompressedBits & rhs) const
```

AST · строки 1015–1017

```
1016 Возвращает !(*this == rhs)
```

<a id="sym-760271"></a>

## TfCompressedBits::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1023 · function

```
TfCompressedBits & TfCompressedBits::operator &=(const TfCompressedBits & rhs)
```

Границы Ctags · строки 1023–1062

```
1024 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1026   Возвращает *this
1029 Объявляет — const uint32_t numA = _platforms.GetNum();
1030 Объявляет — const uint32_t numB = rhs._platforms.GetNum();
1031 Объявляет — const uint8_t bitA = _runningBit;
1032 Объявляет — const uint8_t bitB = rhs._runningBit;
1035 Если (numA == 1)
1036   Если (bitA == 0)
1037     Возвращает *this
1040   Записывает в _runningBit значение bitB
1041   Записывает в _platforms значение rhs._platforms
1042   Возвращает *this
1046 Если (numB == 1)
1047   Если (bitB == 1)
1048     Возвращает *this
1051   Вызывает ClearAll()
1052   Возвращает *this
1056 Если (_AreBoundsDisjoint(rhs))
1057   Вызывает ClearAll()
1058   Возвращает *this
1061 Возвращает _Logical<_And>(bitB, rhs._platforms)
```

<a id="sym-760272"></a>

## TfCompressedBits::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1066 · function

```
TfCompressedBits TfCompressedBits::operator &(const TfCompressedBits & rhs) const
```

AST · строки 1066–1070

```
1067 Объявляет — TfCompressedBits r(*this);
1068 Обновляет r операцией &= с rhs
1069 Возвращает r
```

<a id="sym-760273"></a>

## TfCompressedBits::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1076 · function

```
TfCompressedBits & TfCompressedBits::operator |=(const TfCompressedBits & rhs)
```

Границы Ctags · строки 1076–1119

```
1077 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1079   Возвращает *this
1082 Объявляет — const uint32_t numA = _platforms.GetNum();
1083 Объявляет — const uint32_t numB = rhs._platforms.GetNum();
1084 Объявляет — const uint8_t bitA = _runningBit;
1085 Объявляет — const uint8_t bitB = rhs._runningBit;
1088 Если (numA == 1)
1089   Если (bitA == 1)
1090     Возвращает *this
1093   Записывает в _runningBit значение bitB
1094   Записывает в _platforms значение rhs._platforms
1095   Возвращает *this
1099 Если (numB == 1)
1100   Если (bitB == 0)
1101     Возвращает *this
1104   Вызывает SetAll()
1105   Возвращает *this
1114 Если (Contains(rhs))
1115   Возвращает *this
1118 Возвращает _Logical<_Or>(bitB, rhs._platforms)
```

<a id="sym-760274"></a>

## TfCompressedBits::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1123 · function

```
TfCompressedBits TfCompressedBits::operator |(const TfCompressedBits & rhs) const
```

AST · строки 1123–1127

```
1124 Объявляет — TfCompressedBits r(*this);
1125 Обновляет r операцией |= с rhs
1126 Возвращает r
```

<a id="sym-760275"></a>

## TfCompressedBits::operator ^=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1134 · function

```
TfCompressedBits & TfCompressedBits::operator ^=(const TfCompressedBits & rhs)
```

Границы Ctags · строки 1134–1152

```
1135 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1137   Возвращает *this
1141 Если (AreAllUnset())
1142   Записывает в *this значение rhs
1143   Возвращает *this
1147 Если (rhs.AreAllUnset())
1148   Возвращает *this
1151 Возвращает _Logical<_Xor>(rhs._runningBit, rhs._platforms)
```

<a id="sym-760276"></a>

## TfCompressedBits::operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1156 · function

```
TfCompressedBits TfCompressedBits::operator ^(const TfCompressedBits & rhs) const
```

AST · строки 1156–1160

```
1157 Объявляет — TfCompressedBits r(*this);
1158 Обновляет r операцией ^= с rhs
1159 Возвращает r
```

<a id="sym-760277"></a>

## TfCompressedBits::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1167 · function

```
TfCompressedBits & TfCompressedBits::operator -=(const TfCompressedBits & rhs)
```

Границы Ctags · строки 1167–1209

```
1168 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1170   Возвращает *this
1173 Объявляет — const uint32_t numA = _platforms.GetNum();
1174 Объявляет — const uint32_t numB = rhs._platforms.GetNum();
1175 Объявляет — const uint8_t bitA = _runningBit;
1176 Объявляет — const uint8_t bitB = rhs._runningBit;
1179 Если (numA == 1)
1180   Если (bitA == 0)
1181     Возвращает *this
1184   Записывает в _runningBit значение 1 - bitB
1185   Записывает в _platforms значение rhs._platforms
1186   Возвращает *this
1190 Если (numB == 1)
1191   Если (bitB == 0)
1192     Возвращает *this
1195   Вызывает ClearAll()
1196   Возвращает *this
1204 Если (_AreBoundsDisjoint(rhs) || !HasNonEmptyIntersection(rhs))
1205   Возвращает *this
1208 Возвращает _Logical<_And>(1 - bitB, rhs._platforms)
```

<a id="sym-760278"></a>

## TfCompressedBits::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1213 · function

```
TfCompressedBits TfCompressedBits::operator -(const TfCompressedBits & rhs) const
```

AST · строки 1213–1217

```
1214 Объявляет — TfCompressedBits r(*this);
1215 Обновляет r операцией -= с rhs
1216 Возвращает r
```

<a id="sym-760279"></a>

## TfCompressedBits::Complement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1223 · function

```
TfCompressedBits & TfCompressedBits::Complement()
```

Границы Ctags · строки 1223–1228

```
1224 Если (_num != 0)
1225   Записывает в _runningBit значение 1 - _runningBit
1227 Возвращает *this
```

<a id="sym-760280"></a>

## TfCompressedBits::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1234 · function

```
bool TfCompressedBits::operator [](size_t index) const
```

Возвращает результат IsSet с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1234–1236

```
1235 Возвращает IsSet(index)
```

<a id="sym-760281"></a>

## TfCompressedBits::operator >>=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1240 · function

```
TfCompressedBits & TfCompressedBits::operator >>=(size_t bits)
```

Границы Ctags · строки 1240–1243

```
1241 Вызывает ShiftRight(bits)
1242 Возвращает *this
```

<a id="sym-760282"></a>

## TfCompressedBits::operator >>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1247 · function

```
TfCompressedBits TfCompressedBits::operator >>(size_t bits) const
```

AST · строки 1247–1251

```
1248 Объявляет — TfCompressedBits r(*this);
1249 Обновляет r операцией >>= с bits
1250 Возвращает r
```

<a id="sym-760283"></a>

## TfCompressedBits::operator <<=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1255 · function

```
TfCompressedBits & TfCompressedBits::operator <<=(size_t bits)
```

Границы Ctags · строки 1255–1258

```
1256 Вызывает ShiftLeft(bits)
1257 Возвращает *this
```

<a id="sym-760284"></a>

## TfCompressedBits::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1262 · function

```
TfCompressedBits TfCompressedBits::operator <<(size_t bits) const
```

AST · строки 1262–1266

```
1263 Объявляет — TfCompressedBits r(*this);
1264 Обновляет r операцией <<= с bits
1265 Возвращает r
```

<a id="sym-760285"></a>

## TfCompressedBits::HasNonEmptyIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1277 · function

```
bool TfCompressedBits::HasNonEmptyIntersection(const TfCompressedBits & rhs) const
```

AST · строки 1277–1313

```
1278 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1280   Возвращает false
1283 Объявляет — uint8_t bitA = _runningBit;
1284 Объявляет — uint8_t bitB = rhs._runningBit;
1285 Если (bitA & bitB)
1286   Возвращает true
1289 Объявляет — const uint32_t numA = _platforms.GetNum();
1290 Объявляет — const uint32_t numB = rhs._platforms.GetNum();
1291 Если (numA == 1)
1292   Если (bitA == 0)
1293     Возвращает false
1296   Возвращает rhs.IsAnySet()
1299 Если (numB == 1)
1300   Если (bitB == 0)
1301     Возвращает false
1304   Возвращает IsAnySet()
1308 Если (_AreBoundsDisjoint(rhs))
1309   Возвращает false
1312 Возвращает _HasLogical<_And>(bitB, rhs._platforms)
```

<a id="sym-760286"></a>

## TfCompressedBits::HasNonEmptyDifference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1320 · function

```
bool TfCompressedBits::HasNonEmptyDifference(const TfCompressedBits & rhs) const
```

AST · строки 1320–1369

```
1321 Если (!TF_VERIFY(_num == rhs._num) || _num == 0 || rhs._num == 0)
1323   Возвращает false
1326 Объявляет — uint8_t bitA = _runningBit;
1327 Объявляет — uint8_t bitB = rhs._runningBit;
1328 Если (bitA && !bitB)
1329   Возвращает true
1332 Объявляет — const uint32_t numA = _platforms.GetNum();
1333 Объявляет — const uint32_t numB = rhs._platforms.GetNum();
1334 Если (numA == 1)
1335   Если (bitA == 0)
1336     Возвращает false
1339   Возвращает rhs.IsAnyUnset()
1342 Если (numB == 1)
1343   Если (bitB == 0)
1344     Возвращает IsAnySet()
1347   Возвращает false
1353 Объявляет — const size_t firstSet = GetFirstSet();
1354 Объявляет — const size_t rhsFirstSet = rhs.GetFirstSet();
1355 Если (firstSet < rhsFirstSet)
1356   Возвращает true
1360 Объявляет — const size_t lastSet = GetLastSet();
1361 Объявляет — const size_t rhsLastSet = rhs.GetLastSet();
1362 Если (lastSet > rhsLastSet || firstSet > rhsLastSet || lastSet < rhsFirstSet)
1365   Возвращает true
1368 Возвращает _HasLogical<_And>(1 - bitB, rhs._platforms)
```

<a id="sym-760287"></a>

## TfCompressedBits::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1376 · function

```
bool TfCompressedBits::Contains(const TfCompressedBits & rhs) const
```

AST · строки 1376–1378

```
1377 Возвращает !rhs.HasNonEmptyDifference(*this)
```

<a id="sym-760288"></a>

## TfCompressedBits::GetEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1382 · function

```
const TfCompressedBits & TfCompressedBits::GetEmpty()
```

Границы Ctags · строки 1382–1385

```
1383 Объявляет — static TfStaticData<TfCompressedBits> emptyBits;
1384 Возвращает *emptyBits
```

<a id="sym-760289"></a>

## TfCompressedBits::Decompress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1390 · prototype

```
TF_API void TfCompressedBits::Decompress(TfBits * bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760290"></a>

## TfCompressedBits::GetAllView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1400 · prototype

```
AllView TfCompressedBits::GetAllView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760291"></a>

## TfCompressedBits::GetAllSetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1405 · prototype

```
AllSetView TfCompressedBits::GetAllSetView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760292"></a>

## TfCompressedBits::GetAllUnsetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1410 · prototype

```
AllUnsetView TfCompressedBits::GetAllUnsetView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760293"></a>

## TfCompressedBits::GetPlatformsView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1415 · prototype

```
PlatformsView TfCompressedBits::GetPlatformsView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760294"></a>

## TfCompressedBits::_And::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1420 · function

```
uint8_t TfCompressedBits::_And::operator () (uint8_t a,uint8_t b)
```

AST · строки 1420–1422

```
1421 Возвращает a & b
```

<a id="sym-760295"></a>

## TfCompressedBits::_Or::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1427 · function

```
uint8_t TfCompressedBits::_Or::operator () (uint8_t a,uint8_t b)
```

AST · строки 1427–1429

```
1428 Возвращает a | b
```

<a id="sym-760296"></a>

## TfCompressedBits::_Xor::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1434 · function

```
uint8_t TfCompressedBits::_Xor::operator () (uint8_t a,uint8_t b)
```

AST · строки 1434–1436

```
1435 Возвращает a ^ b
```

<a id="sym-760297"></a>

## TfCompressedBits::_Logical

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1444 · function

```
TfCompressedBits & TfCompressedBits::_Logical(uint8_t rhsRunningBit,const _WordArray & rhsPlatforms)
```

AST · строки 1444–1545

```
1445 Объявляет — OP op;
1447 Объявляет — const uint32_t numA = _platforms.GetNum();
1448 Объявляет — const uint32_t numB = rhsPlatforms.GetNum();
1449 Объявляет — uint8_t bitA = _runningBit;
1450 Объявляет — uint8_t bitB = rhsRunningBit;
1452 Объявляет — uint8_t b = op(bitA, bitB);
1453 Объявляет — _WordArray result;
1454 Записывает в _runningBit значение b
1456 Объявляет — size_t indexA = 0;
1457 Объявляет — size_t indexB = 0;
1458 Объявляет — _WordType platformA = _platforms[indexA];
1459 Объявляет — _WordType platformB = rhsPlatforms[indexB];
1461 Объявляет — uint32_t newTotal = 0;
1462 Объявляет — _WordType newPlatform = 0;
1464 Цикл с условием — while (true)
1465   Если (platformA < platformB)
1466     Обновляет newTotal операцией += с platformA
1467     Обновляет newPlatform операцией += с platformA
1468     Записывает в bitA значение 1 - bitA
1471     Объявляет — const uint8_t newBit = op(bitA, bitB);
1472     Если (newBit != b)
1473       Вызывает result.PushBack(newPlatform)
1474       Записывает в newPlatform значение 0
1475       Записывает в b значение newBit
1479     Операция — ++indexA
1480     Записывает в platformB значение platformB - platformA
1481     Если (indexA == numA)
1482       Записывает в platformA значение _num - newTotal
1483     Иначе
1483       Если (indexA < numA)
1484         Записывает в platformA значение _platforms[indexA]
1487   Иначе
1487     Если (platformA > platformB)
1488       Обновляет newTotal операцией += с platformB
1489       Обновляет newPlatform операцией += с platformB
1490       Записывает в bitB значение 1 - bitB
1493       Объявляет — const uint8_t newBit = op(bitA, bitB);
1494       Если (newBit != b)
1495         Вызывает result.PushBack(newPlatform)
1496         Записывает в newPlatform значение 0
1497         Записывает в b значение newBit
1501       Операция — ++indexB
1502       Записывает в platformA значение platformA - platformB
1503       Если (indexB == numB)
1504         Записывает в platformB значение _num - newTotal
1505       Иначе
1505         Если (indexB < numB)
1506           Записывает в platformB значение rhsPlatforms[indexB]
1509     Иначе
1510       Обновляет newTotal операцией += с platformA
1511       Обновляет newPlatform операцией += с platformA
1512       Записывает в bitA значение 1 - bitA
1513       Записывает в bitB значение 1 - bitB
1516       Объявляет — const uint8_t newBit = op(bitA, bitB);
1517       Если (newBit != b || newTotal >= _num)
1518         Вызывает result.PushBack(newPlatform)
1519         Записывает в newPlatform значение 0
1520         Записывает в b значение newBit
1523       Если (newTotal >= _num)
1524         Выходит из ближайшего цикла или switch — break;
1527       Операция — ++indexA
1528       Если (indexA == numA)
1529         Записывает в platformA значение _num - newTotal
1530       Иначе
1530         Если (indexA < numA)
1531           Записывает в platformA значение _platforms[indexA]
1534       Операция — ++indexB
1535       Если (indexB == numB)
1536         Записывает в platformB значение _num - newTotal
1537       Иначе
1537         Если (indexB < numB)
1538           Записывает в platformB значение rhsPlatforms[indexB]
1543 Вызывает result.MoveInto(_platforms)
1544 Возвращает *this
```

<a id="sym-760298"></a>

## TfCompressedBits::_HasLogical

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1551 · function

```
bool TfCompressedBits::_HasLogical(uint8_t rhsRunningBit,const _WordArray & rhsPlatforms) const
```

AST · строки 1551–1594

```
1552 Объявляет — OP op;
1554 Объявляет — uint8_t bitA = _runningBit;
1555 Объявляет — uint8_t bitB = rhsRunningBit;
1556 Объявляет — const uint32_t numA = _platforms.GetNum();
1557 Объявляет — const uint32_t numB = rhsPlatforms.GetNum();
1559 Объявляет — size_t indexA = 0;
1560 Объявляет — size_t indexB = 0;
1561 Объявляет — _WordType sumPlatformA = _platforms[indexA];
1562 Объявляет — _WordType sumPlatformB = rhsPlatforms[indexB];
1563 Цикл с условием — while (indexA < numA && indexB < numB)
1564   Если (op(bitA, bitB))
1565     Возвращает true
1568   Если (sumPlatformA < sumPlatformB)
1569     Записывает в bitA значение 1 - bitA
1570     Операция — ++indexA
1571     Обновляет sumPlatformA операцией += с _platforms[indexA]
1573   Иначе
1573     Если (sumPlatformA > sumPlatformB)
1574       Записывает в bitB значение 1 - bitB
1575       Операция — ++indexB
1576       Обновляет sumPlatformB операцией += с rhsPlatforms[indexB]
1578     Иначе
1579       Записывает в bitA значение 1 - bitA
1580       Записывает в bitB значение 1 - bitB
1581       Операция — ++indexA
1582       Операция — ++indexB
1584       Если (indexA >= numA || indexB >= numB)
1585         Возвращает false
1588       Обновляет sumPlatformA операцией += с _platforms[indexA]
1589       Обновляет sumPlatformB операцией += с rhsPlatforms[indexB]
1593 Возвращает false
```

<a id="sym-760299"></a>

## TfCompressedBits::_LinearSearch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1600 · function

```
uint8_t TfCompressedBits::_LinearSearch(size_t index,size_t * platformIndex,size_t * bitCount) const
```

AST · строки 1600–1617

```
1602 Объявляет — uint8_t bit = _runningBit;
1603 Объявляет — size_t count = 0;
1604 Объявляет — size_t i;
1606 Цикл — for (i = 0; i < _platforms.GetNum(); ++i)
1607   Обновляет count операцией += с _platforms[i]
1608   Если (count > index)
1609     Выходит из ближайшего цикла или switch — break;
1611   Записывает в bit значение 1 - bit
1614 Записывает в *platformIndex значение i
1615 Записывает в *bitCount значение count
1616 Возвращает bit
```

<a id="sym-760300"></a>

## TfCompressedBits::_AreBoundsDisjoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1627 · function

```
bool TfCompressedBits::_AreBoundsDisjoint(const TfCompressedBits & rhs) const
```

AST · строки 1627–1631

```
1628 Возвращает GetLastSet() < rhs.GetFirstSet() || GetFirstSet() > rhs.GetLastSet()
```

<a id="sym-760301"></a>

## TfCompressedBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1658 · function

```
TfCompressedBits::View::const_iterator::const_iterator()
```

AST · строки 1658–1664

```
1658 Инициализирует — : _bits(nullptr), _platformIndex(0), _bitIndex(0), _bitCounter(0), _value(0)
1664 Пустое тело функции.
```

<a id="sym-760302"></a>

## TfCompressedBits::View::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1666 · function

```
reference TfCompressedBits::View::const_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1666–1666

```
1666 Возвращает dereference()
```

<a id="sym-760303"></a>

## TfCompressedBits::View::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1667 · function

```
pointer TfCompressedBits::View::const_iterator::operator ->() const
```

AST · строки 1667–1667

```
1667 Возвращает &(dereference())
```

<a id="sym-760304"></a>

## TfCompressedBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1669 · function

```
const_iterator & TfCompressedBits::View::const_iterator::operator ++()
```

Границы Ctags · строки 1669–1672

```
1670 Вызывает increment()
1671 Возвращает *this
```

<a id="sym-760305"></a>

## TfCompressedBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1674 · function

```
const_iterator TfCompressedBits::View::const_iterator::operator ++(int)
```

AST · строки 1674–1678

```
1675 Объявляет — const_iterator r(*this);
1676 Вызывает increment()
1677 Возвращает r
```

<a id="sym-760306"></a>

## TfCompressedBits::View::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1680 · function

```
bool TfCompressedBits::View::const_iterator::operator ==(const const_iterator & rhs) const
```

Возвращает результат equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1682

```
1681 Возвращает equal(rhs)
```

<a id="sym-760307"></a>

## TfCompressedBits::View::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1684 · function

```
bool TfCompressedBits::View::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 1684–1686

```
1685 Возвращает !equal(rhs)
```

<a id="sym-760308"></a>

## TfCompressedBits::View::const_iterator::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1688 · function

```
bool TfCompressedBits::View::const_iterator::IsSet() const
```

Результат определяет оператор == для левого операнда _value и правого операнда 1.

AST · строки 1688–1690

```
1689 Возвращает _value == 1
```

<a id="sym-760309"></a>

## TfCompressedBits::View::const_iterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1692 · function

```
bool TfCompressedBits::View::const_iterator::IsAtEnd() const
```

AST · строки 1692–1697

```
1693 Если (!_bits)
1694   Возвращает true
1696 Возвращает _bitIndex >= _bits->GetSize()
```

<a id="sym-760310"></a>

## TfCompressedBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1702 · function

```
TfCompressedBits::View::const_iterator::const_iterator(const TfCompressedBits * bits,uint32_t platformIndex,uint32_t bitIndex,uint8_t value)
```

AST · строки 1702–1712

```
1706 Инициализирует — : _bits(bits), _platformIndex(platformIndex), _bitIndex(bitIndex), _bitCounter(0), _value(value)
1712 Пустое тело функции.
```

<a id="sym-760311"></a>

## TfCompressedBits::View::const_iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1714 · function

```
bool TfCompressedBits::View::const_iterator::equal(const const_iterator & rhs) const
```

AST · строки 1714–1716

```
1715 Возвращает _bits == rhs._bits && _bitIndex == rhs._bitIndex
```

<a id="sym-760312"></a>

## TfCompressedBits::View::const_iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1718 · function

```
void TfCompressedBits::View::const_iterator::increment()
```

AST · строки 1718–1755

```
1721 Если (!_bits)
1722   Завершает вызов без значения
1726 Операция — ++_bitIndex
1729 Операция — ++_bitCounter
1733 Если (_bitCounter >= _bits->_platforms[_platformIndex])
1737   Объявляет — const uint32_t numP = _bits->_platforms.GetNum();
1739   Если ((mode == Mode::AllSet || mode == Mode::AllUnset) && (_platformIndex + 1) < numP)
1741     Обновляет _bitIndex операцией += с _bits->_platforms[_platformIndex + 1]
1742     Обновляет _platformIndex операцией += с 2
1747   Иначе
1748     Операция — ++_platformIndex
1749     Записывает в _value значение 1 - _value
1753   Записывает в _bitCounter значение 0
```

<a id="sym-760313"></a>

## TfCompressedBits::View::const_iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1757 · function

```
const uint32_t & TfCompressedBits::View::const_iterator::dereference() const
```

Границы Ctags · строки 1757–1759

```
1758 Возвращает _bitIndex
```

<a id="sym-760314"></a>

## TfCompressedBits::View::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1771 · function

```
const_iterator TfCompressedBits::View::begin() const
```

AST · строки 1771–1782

```
1772 Объявляет — const uint8_t bit = _bits->_runningBit;
1776 Если ((mode == Mode::AllSet && bit == 0) || (mode == Mode::AllUnset && bit == 1))
1778   Возвращает const_iterator(_bits, 1, _bits->_platforms[0], 1 - bit)
1781 Возвращает const_iterator(_bits, 0, 0, bit)
```

<a id="sym-760315"></a>

## TfCompressedBits::View::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1784 · function

```
const_iterator TfCompressedBits::View::end() const
```

AST · строки 1784–1786

```
1785 Возвращает const_iterator(_bits, 0, _bits->GetSize(), 0)
```

<a id="sym-760316"></a>

## TfCompressedBits::View::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1790 · function

```
bool TfCompressedBits::View::IsEmpty() const
```

AST · строки 1790–1792

```
1791 Возвращает begin() == end()
```

<a id="sym-760317"></a>

## TfCompressedBits::View::View

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1800 · function

```
TfCompressedBits::View::View(const TfCompressedBits * bits)
```

AST · строки 1800–1802

```
1800 Инициализирует — : _bits(bits)
1802 Пустое тело функции.
```

<a id="sym-760318"></a>

## TfCompressedBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1822 · function

```
TfCompressedBits::View::const_iterator::const_iterator()
```

AST · строки 1822–1826

```
1822 Инициализирует — : _platform(nullptr), _bitIndex(0), _value(0)
1826 Пустое тело функции.
```

<a id="sym-760319"></a>

## TfCompressedBits::View::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1828 · function

```
reference TfCompressedBits::View::const_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1828–1828

```
1828 Возвращает dereference()
```

<a id="sym-760320"></a>

## TfCompressedBits::View::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1829 · function

```
pointer TfCompressedBits::View::const_iterator::operator ->() const
```

AST · строки 1829–1829

```
1829 Возвращает &(dereference())
```

<a id="sym-760321"></a>

## TfCompressedBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1831 · function

```
const_iterator & TfCompressedBits::View::const_iterator::operator ++()
```

Границы Ctags · строки 1831–1834

```
1832 Вызывает increment()
1833 Возвращает *this
```

<a id="sym-760322"></a>

## TfCompressedBits::View::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1836 · function

```
const_iterator TfCompressedBits::View::const_iterator::operator ++(int)
```

AST · строки 1836–1840

```
1837 Объявляет — const_iterator r(*this);
1838 Вызывает increment()
1839 Возвращает r
```

<a id="sym-760323"></a>

## TfCompressedBits::View::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1842 · function

```
bool TfCompressedBits::View::const_iterator::operator ==(const const_iterator & rhs) const
```

Возвращает результат equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1842–1844

```
1843 Возвращает equal(rhs)
```

<a id="sym-760324"></a>

## TfCompressedBits::View::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1846 · function

```
bool TfCompressedBits::View::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 1846–1848

```
1847 Возвращает !equal(rhs)
```

<a id="sym-760325"></a>

## TfCompressedBits::View::const_iterator::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1850 · function

```
bool TfCompressedBits::View::const_iterator::IsSet() const
```

Результат определяет оператор == для левого операнда _value и правого операнда 1.

AST · строки 1850–1852

```
1851 Возвращает _value == 1
```

<a id="sym-760326"></a>

## TfCompressedBits::View::const_iterator::GetPlatformSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1854 · function

```
uint32_t TfCompressedBits::View::const_iterator::GetPlatformSize() const
```

AST · строки 1854–1856

```
1855 Возвращает *_platform
```

<a id="sym-760327"></a>

## TfCompressedBits::View::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1861 · function

```
TfCompressedBits::View::const_iterator::const_iterator(const uint32_t * platform,uint8_t value)
```

AST · строки 1861–1867

```
1864 Инициализирует — : _platform(platform) , _bitIndex(0) , _value(value)
1867 Пустое тело функции.
```

<a id="sym-760328"></a>

## TfCompressedBits::View::const_iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1869 · function

```
bool TfCompressedBits::View::const_iterator::equal(const const_iterator & rhs) const
```

Результат определяет оператор == для левого операнда _platform и правого операнда rhs._platform.

AST · строки 1869–1871

```
1870 Возвращает _platform == rhs._platform
```

<a id="sym-760329"></a>

## TfCompressedBits::View::const_iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1873 · function

```
void TfCompressedBits::View::const_iterator::increment()
```

AST · строки 1873–1877

```
1874 Обновляет _bitIndex операцией += с *_platform
1875 Операция — ++_platform
1876 Записывает в _value значение 1 - _value
```

<a id="sym-760330"></a>

## TfCompressedBits::View::const_iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1879 · function

```
const uint32_t & TfCompressedBits::View::const_iterator::dereference() const
```

Границы Ctags · строки 1879–1881

```
1880 Возвращает _bitIndex
```

<a id="sym-760331"></a>

## TfCompressedBits::View::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1888 · function

```
const_iterator TfCompressedBits::View::begin() const
```

AST · строки 1888–1890

```
1889 Возвращает const_iterator(_bits->_platforms.Begin(), _bits->_runningBit)
```

<a id="sym-760332"></a>

## TfCompressedBits::View::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1892 · function

```
const_iterator TfCompressedBits::View::end() const
```

AST · строки 1892–1894

```
1893 Возвращает const_iterator(_bits->_platforms.End(), 0)
```

<a id="sym-760333"></a>

## TfCompressedBits::View::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1898 · function

```
bool TfCompressedBits::View::IsEmpty() const
```

AST · строки 1898–1900

```
1899 Возвращает begin() == end()
```

<a id="sym-760334"></a>

## TfCompressedBits::View::View

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1908 · function

```
TfCompressedBits::View::View(const TfCompressedBits * bits)
```

AST · строки 1908–1910

```
1908 Инициализирует — : _bits(bits)
1910 Пустое тело функции.
```

<a id="sym-760335"></a>

## TfCompressedBits::GetAllView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1916 · function

```
TfCompressedBits::AllView TfCompressedBits::GetAllView() const
```

AST · строки 1916–1919

```
1918 Возвращает View<Mode::All>(this)
```

<a id="sym-760336"></a>

## TfCompressedBits::GetAllSetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1922 · function

```
TfCompressedBits::AllSetView TfCompressedBits::GetAllSetView() const
```

AST · строки 1922–1925

```
1924 Возвращает View<Mode::AllSet>(this)
```

<a id="sym-760337"></a>

## TfCompressedBits::GetAllUnsetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1928 · function

```
TfCompressedBits::AllUnsetView TfCompressedBits::GetAllUnsetView() const
```

AST · строки 1928–1931

```
1930 Возвращает View<Mode::AllUnset>(this)
```

<a id="sym-760338"></a>

## TfCompressedBits::GetPlatformsView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1934 · function

```
TfCompressedBits::PlatformsView TfCompressedBits::GetPlatformsView() const
```

AST · строки 1934–1937

```
1936 Возвращает View<Mode::Platforms>(this)
```

<a id="sym-760339"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/compressedBits.h, строка 1958 · prototype

```
TF_API std::ostream & operator <<(std::ostream & out,const TfCompressedBits & bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-760340"></a>

## TfCastToMostDerivedType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/cxxCast.h, строка 50 · function

```
std::enable_if<std::is_polymorphic<T>::value,Tf_CopyCV<T,void> * >::type TfCastToMostDerivedType(T * ptr)
```

AST · строки 50–53

```
52 Возвращает dynamic_cast<Tf_CopyCV<T, void>*>(ptr)
```

<a id="sym-760341"></a>

## TfCastToMostDerivedType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/cxxCast.h, строка 58 · function

```
std::enable_if<!std::is_polymorphic<T>::value,Tf_CopyCV<T,void> * >::type TfCastToMostDerivedType(T * ptr)
```

AST · строки 58–61

```
60 Возвращает static_cast<Tf_CopyCV<T, void>*>(ptr)
```

<a id="sym-760342"></a>

## TfDebug::Enable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 134 · function

```
void TfDebug::Enable(T val)
```

AST · строки 134–136

```
135 Вызывает _SetNode(_GetNode(val), Tf_DebugGetEnumName(val), true)
```

<a id="sym-760343"></a>

## TfDebug::Disable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 140 · function

```
void TfDebug::Disable(T val)
```

AST · строки 140–142

```
141 Вызывает _SetNode(_GetNode(val), Tf_DebugGetEnumName(val), false)
```

<a id="sym-760344"></a>

## TfDebug::EnableAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 151 · function

```
void TfDebug::EnableAll()
```

AST · строки 151–157

```
152 Объявляет — const int n = _Traits<T>::NumCodes;
153 Цикл — for (int i = 0; i != n; ++i)
154   Объявляет — T code = static_cast<T>(i);
155   Вызывает _SetNode(_GetNode(code), Tf_DebugGetEnumName(code), true)
```

<a id="sym-760345"></a>

## TfDebug::DisableAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 161 · function

```
void TfDebug::DisableAll()
```

AST · строки 161–167

```
162 Объявляет — const int n = _Traits<T>::NumCodes;
163 Цикл — for (int i = 0; i != n; ++i)
164   Объявляет — T code = static_cast<T>(i);
165   Вызывает _SetNode(_GetNode(code), Tf_DebugGetEnumName(code), false)
```

<a id="sym-760346"></a>

## TfDebug::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 176 · function

```
bool TfDebug::IsEnabled(T val)
```

AST · строки 176–189

```
177 Операция — static_assert(_Traits<T>::IsDeclared, "Must declare debug codes with TF_DEBUG_CODES()");
179 Если (_Traits<T>::CompileTimeEnabled)
180   Объявляет — _Node &node = _GetNode(val);
181   Объявляет — _NodeState curState = node.state.load();
182   Если (ARCH_UNLIKELY(curState == _NodeUninitialized))
183     Вызывает _InitializeNode(_GetNode(val), Tf_DebugGetEnumName(val))
184     Записывает в curState значение node.state.load()
186   Возвращает curState == _NodeEnabled
188 Возвращает false
```

<a id="sym-760347"></a>

## TfDebug::IsCompileTimeEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 194 · function

```
bool TfDebug::IsCompileTimeEnabled()
```

AST · строки 194–198

```
195 Операция — static_assert(_Traits<T>::IsDeclared, "Must declare debug codes with TF_DEBUG_CODES()");
197 Возвращает _Traits<T>::CompileTimeEnabled
```

<a id="sym-760348"></a>

## TfDebug::GetNumDebugCodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 204 · function

```
size_t TfDebug::GetNumDebugCodes()
```

AST · строки 204–208

```
205 Операция — static_assert(_Traits<T>::IsDeclared, "Must declare debug codes with TF_DEBUG_CODES()");
207 Возвращает _Traits<T>::NumCodes
```

<a id="sym-760349"></a>

## TfDebug::Helper::Msg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 212 · prototype

```
TF_API void TfDebug::Helper::Msg(const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760350"></a>

## TfDebug::Helper::Msg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 213 · prototype

```
TF_API void TfDebug::Helper::Msg(const char * msg,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760351"></a>

## TfDebug::ScopeHelper::ScopeHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 219 · function

```
TfDebug::ScopeHelper::ScopeHelper(bool enabled,const char * name)
```

AST · строки 219–226

```
220 Если ((active = enabled))
221   Записывает в str значение name
222   Вызывает TfDebug::_ScopedOutput(true, str)
224 Иначе
225   Записывает в str значение NULL
```

<a id="sym-760352"></a>

## TfDebug::ScopeHelper::~ScopeHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 228 · function

```
TfDebug::ScopeHelper::~ScopeHelper()
```

AST · строки 228–231

```
229 Если (active)
230   Вызывает TfDebug::_ScopedOutput(false, str)
```

<a id="sym-760353"></a>

## TfDebug::TimedScopeHelper::TimedScopeHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 239 · prototype

```
TfDebug::TimedScopeHelper::TimedScopeHelper(bool enabled,const char * fmt,...)
```

[Разбор связанной реализации](symbols-0761.md#sym-760368)

<a id="sym-760354"></a>

## TfDebug::TimedScopeHelper::~TimedScopeHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 241 · prototype

```
TfDebug::TimedScopeHelper::~TimedScopeHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-760355"></a>

## TfDebug::SetDebugSymbolsByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 255 · prototype

```
TF_API std::vector<std::string> TfDebug::SetDebugSymbolsByName(const std::string & pattern,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-760356"></a>

## TfDebug::IsDebugSymbolNameEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 260 · prototype

```
TF_API bool TfDebug::IsDebugSymbolNameEnabled(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-760357"></a>

## TfDebug::GetDebugSymbolDescriptions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 267 · prototype

```
TF_API std::string TfDebug::GetDebugSymbolDescriptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-760358"></a>

## TfDebug::GetDebugSymbolNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 271 · prototype

```
TF_API std::vector<std::string> TfDebug::GetDebugSymbolNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-760359"></a>

## TfDebug::GetDebugSymbolDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 279 · prototype

```
TF_API std::string TfDebug::GetDebugSymbolDescription(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-760360"></a>

## TfDebug::SetOutputFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 288 · prototype

```
TF_API void TfDebug::SetOutputFile(FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-760361"></a>

## TfDebug::_RegisterDebugSymbol

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 295 · function

```
void TfDebug::_RegisterDebugSymbol(T enumVal,char const * name,char const * descrip)
```

AST · строки 295–306

```
297 Операция — static_assert(_Traits<T>::IsDeclared, "Must declare debug codes with TF_DEBUG_CODES()");
299 Объявляет — const int index = static_cast<int>(enumVal);
300 Объявляет — const int numCodes = _Traits<T>::NumCodes;
301 Если (ARCH_UNLIKELY(index < 0 || index >= numCodes))
302   Вызывает _ComplainAboutInvalidSymbol(name)
303   Завершает вызов без значения
305 Вызывает _RegisterDebugSymbolImpl(&_GetNode(enumVal), name, descrip)
```

<a id="sym-760362"></a>

## TfDebug::_RegisterDebugSymbolImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 309 · prototype

```
TF_API void TfDebug::_RegisterDebugSymbolImpl(_Node * addr,char const * enumName,char const * descrip)
```

Реализация для этой записи пока не установлена.

<a id="sym-760363"></a>

## TfDebug::_GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 335 · function

```
_Node & TfDebug::_GetNode(T val)
```

Границы Ctags · строки 335–337

```
336 Возвращает _Data<T>::nodes[static_cast<int>(val)]
```

<a id="sym-760364"></a>

## TfDebug::_InitializeNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 342 · prototype

```
TF_API void TfDebug::_InitializeNode(_Node & node,char const * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-760365"></a>

## TfDebug::_ComplainAboutInvalidSymbol

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 345 · prototype

```
TF_API void TfDebug::_ComplainAboutInvalidSymbol(char const * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-760366"></a>

## TfDebug::_SetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 348 · prototype

```
TF_API void TfDebug::_SetNode(_Node & node,char const * name,bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-760367"></a>

## TfDebug::_ScopedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 351 · prototype

```
TF_API void TfDebug::_ScopedOutput(bool start,char const * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-760368"></a>

## TfDebug::TimedScopeHelper::TimedScopeHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debug.h, строка 359 · function

```
TfDebug::TimedScopeHelper::TimedScopeHelper(bool,const char *,...)
```

Границы Ctags · строки 359–361

```
360 Пустое тело функции.
```

<a id="sym-760369"></a>

## TfDebugSymbolsChangedNotice::TfDebugSymbolsChangedNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debugNotice.h, строка 23 · function

```
TfDebugSymbolsChangedNotice::TfDebugSymbolsChangedNotice()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-760370"></a>

## TfDebugSymbolsChangedNotice::~TfDebugSymbolsChangedNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debugNotice.h, строка 24 · prototype

```
TfDebugSymbolsChangedNotice::~TfDebugSymbolsChangedNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-760371"></a>

## TfDebugSymbolEnableChangedNotice::TfDebugSymbolEnableChangedNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debugNotice.h, строка 33 · function

```
TfDebugSymbolEnableChangedNotice::TfDebugSymbolEnableChangedNotice()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-760372"></a>

## TfDebugSymbolEnableChangedNotice::~TfDebugSymbolEnableChangedNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/debugNotice.h, строка 34 · prototype

```
TfDebugSymbolEnableChangedNotice::~TfDebugSymbolEnableChangedNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-760373"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 99 · prototype

```
TfDelegatedCountPtr::TfDelegatedCountPtr()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760374"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 104 · function

```
TfDelegatedCountPtr::TfDelegatedCountPtr(TfDelegatedCountDoNotIncrementTagType,RawPtrType rawPointer)
```

AST · строки 104–107

```
105 Инициализирует — : _pointer{rawPointer}
106 Пустое тело функции.
```

<a id="sym-760375"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 112 · function

```
TfDelegatedCountPtr::TfDelegatedCountPtr(TfDelegatedCountIncrementTagType,RawPtrType rawPointer)
```

AST · строки 112–117

```
114 Инициализирует — : _pointer{rawPointer}
116 Вызывает _IncrementIfValid()
```

<a id="sym-760376"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 121 · function

```
TfDelegatedCountPtr::TfDelegatedCountPtr(const TfDelegatedCountPtr & ptr)
```

AST · строки 121–125

```
122 Инициализирует — : _pointer{ptr.get()}
124 Вызывает _IncrementIfValid()
```

<a id="sym-760377"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 131 · function

```
TfDelegatedCountPtr::TfDelegatedCountPtr(const TfDelegatedCountPtr<OtherType> & ptr,std::enable_if_t<_IsPtrConvertible<OtherType>::value,int>=0)
```

AST · строки 131–137

```
134 Инициализирует — : _pointer(ptr.get())
136 Вызывает _IncrementIfValid()
```

<a id="sym-760378"></a>

## TfDelegatedCountPtr::TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 142 · function

```
TfDelegatedCountPtr::TfDelegatedCountPtr(TfDelegatedCountPtr && ptr)
```

AST · строки 142–145

```
142 Инициализирует — : _pointer(ptr.get())
144 Записывает в ptr._pointer значение nullptr
```

<a id="sym-760379"></a>

## TfDelegatedCountPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 151 · function

```
TfDelegatedCountPtr & TfDelegatedCountPtr::operator =(const TfDelegatedCountPtr & ptr)
```

Границы Ctags · строки 151–155

```
154 Возвращает (*this = TfDelegatedCountPtr{ptr})
```

<a id="sym-760380"></a>

## TfDelegatedCountPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 161 · function

```
TfDelegatedCountPtr & TfDelegatedCountPtr::operator =(const TfDelegatedCountPtr<OtherType> & ptr)
```

Границы Ctags · строки 161–167

```
164 Операция — static_assert(_IsPtrConvertible<OtherType>::value);
166 Возвращает (*this = TfDelegatedCountPtr{ptr})
```

<a id="sym-760381"></a>

## TfDelegatedCountPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 172 · function

```
TfDelegatedCountPtr & TfDelegatedCountPtr::operator =(TfDelegatedCountPtr && ptr)
```

Границы Ctags · строки 172–178

```
174 Вызывает _DecrementIfValid()
175 Записывает в _pointer значение ptr.get()
176 Записывает в ptr._pointer значение nullptr
177 Возвращает *this
```

<a id="sym-760382"></a>

## TfDelegatedCountPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 181 · function

```
TfDelegatedCountPtr & TfDelegatedCountPtr::operator =(std::nullptr_t)
```

Границы Ctags · строки 181–185

```
183 Вызывает reset()
184 Возвращает *this
```

<a id="sym-760383"></a>

## TfDelegatedCountPtr::~TfDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 191 · function

```
TfDelegatedCountPtr::~TfDelegatedCountPtr()
```

Передаёт управление _DecrementIfValid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–193

```
192 Вызывает _DecrementIfValid()
```

<a id="sym-760384"></a>

## TfDelegatedCountPtr::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 196 · function

```
ReferenceType TfDelegatedCountPtr::operator *() const
```

AST · строки 196–198

```
197 Возвращает *get()
```

<a id="sym-760385"></a>

## TfDelegatedCountPtr::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 201 · function

```
RawPtrType TfDelegatedCountPtr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает get()
```

<a id="sym-760386"></a>

## TfDelegatedCountPtr::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 206 · function

```
TfDelegatedCountPtr::operator bool() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–206

```
206 Возвращает get()
```

<a id="sym-760387"></a>

## TfDelegatedCountPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 210 · function

```
bool TfDelegatedCountPtr::operator ==(const TfDelegatedCountPtr<OtherType> & other) const
```

AST · строки 210–213

```
212 Возвращает get() == other.get()
```

<a id="sym-760388"></a>

## TfDelegatedCountPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 217 · function

```
bool TfDelegatedCountPtr::operator !=(const TfDelegatedCountPtr<OtherType> & other) const
```

AST · строки 217–220

```
219 Возвращает get() != other.get()
```

<a id="sym-760389"></a>

## TfDelegatedCountPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 224 · function

```
bool TfDelegatedCountPtr::operator <(const TfDelegatedCountPtr<OtherType> & other) const
```

AST · строки 224–227

```
226 Возвращает get() < other.get()
```

<a id="sym-760390"></a>

## TfDelegatedCountPtr::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 230 · function

```
RawPtrType TfDelegatedCountPtr::get() const
```

AST · строки 230–230

```
230 Возвращает _pointer
```

<a id="sym-760391"></a>

## TfDelegatedCountPtr::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 234 · function

```
void TfDelegatedCountPtr::reset()
```

AST · строки 234–237

```
235 Вызывает _DecrementIfValid()
236 Записывает в _pointer значение nullptr
```

<a id="sym-760392"></a>

## TfDelegatedCountPtr::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 240 · function

```
void TfDelegatedCountPtr::swap(TfDelegatedCountPtr & other)
```

Передаёт управление std::swap с аргументами other._pointer, _pointer. Сам вызов записан как отдельная инструкция.

AST · строки 240–242

```
241 Вызывает std::swap(other._pointer, _pointer)
```

<a id="sym-760393"></a>

## TfDelegatedCountPtr::_IncrementIfValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 245 · function

```
void TfDelegatedCountPtr::_IncrementIfValid()
```

AST · строки 245–249

```
246 Если (_pointer)
247   Вызывает TfDelegatedCountIncrement(_pointer)
```

<a id="sym-760394"></a>

## TfDelegatedCountPtr::_DecrementIfValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 251 · function

```
void TfDelegatedCountPtr::_DecrementIfValid()
```

AST · строки 251–255

```
252 Если (_pointer)
253   Вызывает TfDelegatedCountDecrement(_pointer)
```

<a id="sym-760395"></a>

## TfMakeDelegatedCountPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/delegatedCountPtr.h, строка 265 · function

```
TfDelegatedCountPtr<ValueType> TfMakeDelegatedCountPtr(Args &&...args)
```

AST · строки 265–270

```
266 Возвращает TfDelegatedCountPtr<ValueType>( TfDelegatedCountIncrementTag, new ValueType(std::forward<Args>(args)...) )
```

<a id="sym-760396"></a>

## TfDenseHashMap::_InternalValueType::_InternalValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 58 · function

```
TfDenseHashMap::_InternalValueType::_InternalValueType()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-760397"></a>

## TfDenseHashMap::_InternalValueType::_InternalValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 60 · function

```
TfDenseHashMap::_InternalValueType::_InternalValueType(const Key & k,const Data & d)
```

AST · строки 60–61

```
61 Инициализирует — : _value(k, d)
61 Пустое тело функции.
```

<a id="sym-760398"></a>

## TfDenseHashMap::_InternalValueType::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 63 · function

```
_InternalValueType & TfDenseHashMap::_InternalValueType::operator =(const _InternalValueType & rhs)
```

Границы Ctags с фрагментами · строки 63–74

```
65 Если (this != &rhs)
69   Вызывает _value.value_type::~value_type()
70   Операция — new (&_value) value_type(rhs.GetValue())
73 Возвращает *this
```

<a id="sym-760399"></a>

## TfDenseHashMap::_InternalValueType::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 76 · function

```
value_type & TfDenseHashMap::_InternalValueType::GetValue()
```

Границы Ctags · строки 76–78

```
77 Возвращает _value
```

<a id="sym-760400"></a>

## TfDenseHashMap::_InternalValueType::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 80 · function

```
const value_type & TfDenseHashMap::_InternalValueType::GetValue() const
```

Границы Ctags · строки 80–82

```
81 Возвращает _value
```

<a id="sym-760401"></a>

## TfDenseHashMap::_InternalValueType::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 84 · function

```
void TfDenseHashMap::_InternalValueType::swap(_InternalValueType & rhs)
```

AST с фрагментами · строки 84–98

```
85 Объявляет — using std::swap;
89 Объявляет — Key tmp = _value.first;
91 Вызывает _value.first.Key::~Key()
92 Операция — new (const_cast<Key *>(&_value.first)) Key(rhs._value.first)
94 Вызывает rhs._value.first.Key::~Key()
95 Операция — new (const_cast<Key *>(&rhs._value.first)) Key(tmp)
97 Вызывает swap(_value.second, rhs._value.second)
```

<a id="sym-760402"></a>

## TfDenseHashMap::_IteratorBase::_IteratorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 134 · prototype

```
TfDenseHashMap::_IteratorBase::_IteratorBase()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760403"></a>

## TfDenseHashMap::_IteratorBase::_IteratorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 138 · function

```
TfDenseHashMap::_IteratorBase::_IteratorBase(const OtherIteratorType & rhs)
```

AST · строки 138–139

```
139 Инициализирует — : _iter(rhs._GetUnderlyingIterator())
139 Пустое тело функции.
```

<a id="sym-760404"></a>

## TfDenseHashMap::_IteratorBase::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 141 · function

```
reference TfDenseHashMap::_IteratorBase::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает dereference()
```

<a id="sym-760405"></a>

## TfDenseHashMap::_IteratorBase::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 142 · function

```
pointer TfDenseHashMap::_IteratorBase::operator ->() const
```

AST · строки 142–142

```
142 Возвращает &(dereference())
```

<a id="sym-760406"></a>

## TfDenseHashMap::_IteratorBase::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 144 · function

```
_IteratorBase & TfDenseHashMap::_IteratorBase::operator ++()
```

Границы Ctags · строки 144–147

```
145 Вызывает increment()
146 Возвращает *this
```

<a id="sym-760407"></a>

## TfDenseHashMap::_IteratorBase::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 149 · function

```
_IteratorBase & TfDenseHashMap::_IteratorBase::operator --()
```

Границы Ctags · строки 149–152

```
150 Вызывает decrement()
151 Возвращает *this
```

<a id="sym-760408"></a>

## TfDenseHashMap::_IteratorBase::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 154 · function

```
_IteratorBase TfDenseHashMap::_IteratorBase::operator ++(int)
```

AST · строки 154–158

```
155 Объявляет — _IteratorBase result(*this);
156 Вызывает increment()
157 Возвращает result
```

<a id="sym-760409"></a>

## TfDenseHashMap::_IteratorBase::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 160 · function

```
_IteratorBase TfDenseHashMap::_IteratorBase::operator --(int)
```

AST · строки 160–164

```
161 Объявляет — _IteratorBase result(*this);
162 Вызывает decrement()
163 Возвращает result
```

<a id="sym-760410"></a>

## TfDenseHashMap::_IteratorBase::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 167 · function

```
bool TfDenseHashMap::_IteratorBase::operator ==(const OtherIteratorType & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает equal(other)
```

<a id="sym-760411"></a>

## TfDenseHashMap::_IteratorBase::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 172 · function

```
bool TfDenseHashMap::_IteratorBase::operator !=(const OtherIteratorType & other) const
```

AST · строки 172–174

```
173 Возвращает !equal(other)
```

<a id="sym-760412"></a>

## TfDenseHashMap::_IteratorBase::_IteratorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 181 · function

```
TfDenseHashMap::_IteratorBase::_IteratorBase(const UnderlyingIterator & iter)
```

AST · строки 181–182

```
182 Инициализирует — : _iter(iter)
182 Пустое тело функции.
```

<a id="sym-760413"></a>

## TfDenseHashMap::_IteratorBase::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 185 · function

```
bool TfDenseHashMap::_IteratorBase::equal(const OtherIteratorType & rhs) const
```

Результат определяет оператор == для левого операнда _iter и правого операнда rhs._iter.

AST · строки 185–187

```
186 Возвращает _iter == rhs._iter
```

<a id="sym-760414"></a>

## TfDenseHashMap::_IteratorBase::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 189 · function

```
void TfDenseHashMap::_IteratorBase::increment()
```

AST · строки 189–191

```
190 Операция — ++_iter
```

<a id="sym-760415"></a>

## TfDenseHashMap::_IteratorBase::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 193 · function

```
void TfDenseHashMap::_IteratorBase::decrement()
```

AST · строки 193–195

```
194 Операция — --_iter
```

<a id="sym-760416"></a>

## TfDenseHashMap::_IteratorBase::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 197 · function

```
ElementType & TfDenseHashMap::_IteratorBase::dereference() const
```

Возвращает результат _iter->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–202

```
201 Возвращает _iter->GetValue()
```

<a id="sym-760417"></a>

## TfDenseHashMap::_IteratorBase::_GetUnderlyingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 204 · function

```
UnderlyingIterator TfDenseHashMap::_IteratorBase::_GetUnderlyingIterator() const
```

AST · строки 204–206

```
205 Возвращает _iter
```

<a id="sym-760418"></a>

## TfDenseHashMap::TfDenseHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 236 · function

```
TfDenseHashMap::TfDenseHashMap(const HashFn & hashFn=HashFn (),const EqualKey & equalKey=EqualKey ())
```

AST · строки 236–242

```
240 Записывает в _hash() значение hashFn
241 Записывает в _equ() значение equalKey
```

<a id="sym-760419"></a>

## TfDenseHashMap::TfDenseHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 247 · function

```
TfDenseHashMap::TfDenseHashMap(Iterator begin,Iterator end)
```

Передаёт управление insert с аргументами begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 247–249

```
248 Вызывает insert(begin, end)
```

<a id="sym-760420"></a>

## TfDenseHashMap::TfDenseHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 253 · function

```
TfDenseHashMap::TfDenseHashMap(std::initializer_list<value_type> l)
```

AST · строки 253–255

```
254 Вызывает insert(l.begin(), l.end())
```

<a id="sym-760421"></a>

## TfDenseHashMap::TfDenseHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 259 · function

```
TfDenseHashMap::TfDenseHashMap(const TfDenseHashMap & rhs)
```

AST · строки 259–264

```
260 Инициализирует — : _storage(rhs._storage)
261 Если (rhs._h)
262   Записывает в _h значение std::make_unique<_HashMap>(*rhs._h)
```

<a id="sym-760422"></a>

## TfDenseHashMap::TfDenseHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 267 · prototype

```
TfDenseHashMap::TfDenseHashMap(TfDenseHashMap && rhs)
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760423"></a>

## TfDenseHashMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 271 · function

```
TfDenseHashMap & TfDenseHashMap::operator =(const TfDenseHashMap & rhs)
```

Границы Ctags · строки 271–277

```
272 Если (this != &rhs)
273   Объявляет — TfDenseHashMap temp(rhs);
274   Вызывает temp.swap(*this)
276 Возвращает *this
```

<a id="sym-760424"></a>

## TfDenseHashMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 281 · prototype

```
TfDenseHashMap & TfDenseHashMap::operator =(TfDenseHashMap && rhs)
```

Явное объявление · строки 281–281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-760425"></a>

## TfDenseHashMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 285 · function

```
TfDenseHashMap & TfDenseHashMap::operator =(std::initializer_list<value_type> l)
```

Границы Ctags · строки 285–289

```
286 Вызывает clear()
287 Вызывает insert(l.begin(), l.end())
288 Возвращает *this
```

<a id="sym-760426"></a>

## TfDenseHashMap::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 293 · function

```
bool TfDenseHashMap::operator ==(const TfDenseHashMap & rhs) const
```

AST · строки 293–310

```
295 Если (size() != rhs.size())
296   Возвращает false
299 Объявляет — const_iterator tend = end(), rend = rhs.end();
301 Цикл — for(const_iterator iter = begin(); iter != tend; ++iter)
302   Объявляет — const_iterator riter = rhs.find(iter->first);
303   Если (riter == rend)
304     Возвращает false
305   Если (iter->second != riter->second)
306     Возвращает false
309 Возвращает true
```

<a id="sym-760427"></a>

## TfDenseHashMap::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 312 · function

```
bool TfDenseHashMap::operator !=(const TfDenseHashMap & rhs) const
```

AST · строки 312–314

```
313 Возвращает !(*this == rhs)
```

<a id="sym-760428"></a>

## TfDenseHashMap::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 318 · function

```
void TfDenseHashMap::clear()
```

AST · строки 318–321

```
319 Вызывает _vec().clear()
320 Вызывает _h.reset()
```

<a id="sym-760429"></a>

## TfDenseHashMap::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 325 · function

```
void TfDenseHashMap::swap(TfDenseHashMap & rhs)
```

AST · строки 325–328

```
326 Вызывает _storage.swap(rhs._storage)
327 Вызывает _h.swap(rhs._h)
```

<a id="sym-760430"></a>

## TfDenseHashMap::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 332 · function

```
bool TfDenseHashMap::empty() const
```

AST · строки 332–334

```
333 Возвращает _vec().empty()
```

<a id="sym-760431"></a>

## TfDenseHashMap::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 338 · function

```
size_t TfDenseHashMap::size() const
```

AST · строки 338–340

```
339 Возвращает _vec().size()
```

<a id="sym-760432"></a>

## TfDenseHashMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 344 · function

```
iterator TfDenseHashMap::begin()
```

AST · строки 344–346

```
345 Возвращает _vec().begin()
```

<a id="sym-760433"></a>

## TfDenseHashMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 350 · function

```
iterator TfDenseHashMap::end()
```

AST · строки 350–352

```
351 Возвращает _vec().end()
```

<a id="sym-760434"></a>

## TfDenseHashMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 356 · function

```
const_iterator TfDenseHashMap::begin() const
```

AST · строки 356–358

```
357 Возвращает _vec().begin()
```

<a id="sym-760435"></a>

## TfDenseHashMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 362 · function

```
const_iterator TfDenseHashMap::end() const
```

AST · строки 362–364

```
363 Возвращает _vec().end()
```

<a id="sym-760436"></a>

## TfDenseHashMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 368 · function

```
iterator TfDenseHashMap::find(const key_type & k)
```

AST · строки 368–378

```
369 Если (_h)
370   Объявляет — typename _HashMap::const_iterator iter = _h->find(k);
371   Если (iter == _h->end())
372     Возвращает end()
374   Возвращает _vec().begin() + iter->second
375 Иначе
376   Возвращает _FindInVec(k)
```

<a id="sym-760437"></a>

## TfDenseHashMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 382 · function

```
const_iterator TfDenseHashMap::find(const key_type & k) const
```

AST · строки 382–392

```
383 Если (_h)
384   Объявляет — typename _HashMap::const_iterator iter = _h->find(k);
385   Если (iter == _h->end())
386     Возвращает end()
388   Возвращает _vec().begin() + iter->second
389 Иначе
390   Возвращает _FindInVec(k)
```

<a id="sym-760438"></a>

## TfDenseHashMap::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 396 · function

```
size_t TfDenseHashMap::count(const key_type & k) const
```

AST · строки 396–398

```
397 Возвращает find(k) != end()
```

<a id="sym-760439"></a>

## TfDenseHashMap::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 403 · function

```
insert_result TfDenseHashMap::insert(const value_type & v)
```

AST · строки 403–424

```
404 Если (_h)
407   Объявляет — std::pair<typename _HashMap::iterator, bool> res = _h->insert(std::make_pair(v.first, size()));
410   Если (!res.second)
411     Возвращает insert_result(_vec().begin() + res.first->second, false)
412 Иначе
414   Объявляет — iterator iter = _FindInVec(v.first);
415   Если (iter != end())
416     Возвращает insert_result(iter, false)
420 Вызывает _vec().push_back(_InternalValueType(v.first, v.second))
421 Вызывает _CreateTableIfNeeded()
423 Возвращает insert_result(std::prev(end()), true)
```

<a id="sym-760440"></a>

## TfDenseHashMap::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 430 · function

```
void TfDenseHashMap::insert(IteratorType i0,IteratorType i1)
```

AST · строки 430–441

```
435 Если (size() + std::distance(i0, i1) >= Threshold)
436   Вызывает _CreateTable()
439 Цикл — for(IteratorType iter = i0; iter != i1; ++iter)
440   Вызывает insert(*iter)
```

<a id="sym-760441"></a>

## TfDenseHashMap::insert_unique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 447 · function

```
void TfDenseHashMap::insert_unique(Iterator begin,Iterator end)
```

AST · строки 447–456

```
449 Если (empty())
450   Вызывает _vec().assign(begin, end)
451   Вызывает _CreateTableIfNeeded()
452 Иначе
454   Вызывает insert(begin, end)
```

<a id="sym-760442"></a>

## TfDenseHashMap::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 463 · function

```
Data & TfDenseHashMap::operator [](const key_type & key)
```

Границы Ctags · строки 463–465

```
464 Возвращает insert(value_type(key, Data())).first->second
```

<a id="sym-760443"></a>

## TfDenseHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 469 · function

```
size_t TfDenseHashMap::erase(const key_type & k)
```

AST · строки 469–477

```
471 Объявляет — iterator iter = find(k);
472 Если (iter != end())
473   Вызывает erase(iter)
474   Возвращает 1
476 Возвращает 0
```

<a id="sym-760444"></a>

## TfDenseHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 481 · function

```
void TfDenseHashMap::erase(const iterator & iter)
```

AST · строки 481–503

```
484 Если (_h)
485   Вызывает _h->erase(iter->first)
488 Если (iter != std::prev(end()))
492   Объявляет — typename _Vector::iterator vi = iter._GetUnderlyingIterator();
495   Вызывает vi->swap(_vec().back())
498   Если (_h)
499     Записывает в (*_h)[vi->GetValue().first] значение vi - _vec().begin()
502 Вызывает _vec().pop_back()
```

<a id="sym-760445"></a>

## TfDenseHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 507 · function

```
void TfDenseHashMap::erase(iterator i0,iterator i1)
```

AST · строки 507–521

```
509 Если (_h)
510   Цикл — for(iterator iter = i0; iter != i1; ++iter)
511     Вызывает _h->erase(iter->first)
514 Объявляет — typename _Vector::const_iterator vremain = _vec().erase( i0._GetUnderlyingIterator(), i1._GetUnderlyingIterator());
517 Если (_h)
518   Цикл — for(; vremain != _vec().end(); ++vremain)
519     Записывает в (*_h)[vremain->GetValue().first] значение vremain - _vec().begin()
```

<a id="sym-760446"></a>

## TfDenseHashMap::shrink_to_fit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 525 · function

```
void TfDenseHashMap::shrink_to_fit()
```

AST · строки 525–547

```
528 Вызывает _vec().shrink_to_fit()
530 Если (!_h)
531   Завершает вызов без значения
533 Объявляет — size_t sz = size();
536 Если (sz < Threshold)
538   Вызывает _h.reset()
540 Иначе
543   Вызывает _h.reset(new _HashMap(sz, _hash(), _equ()))
544   Цикл — for(size_t i=0; i<sz; ++i)
545     Вызывает _h->insert(std::make_pair(_vec()[i].GetValue().first, i))
```

<a id="sym-760447"></a>

## TfDenseHashMap::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 551 · function

```
void TfDenseHashMap::reserve(size_t n)
```

AST · строки 551–553

```
552 Вызывает _vec().reserve(n)
```

<a id="sym-760448"></a>

## TfDenseHashMap::_vec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 560 · function

```
_Vector & TfDenseHashMap::_vec()
```

Границы Ctags · строки 560–562

```
561 Возвращает _storage.vector
```

<a id="sym-760449"></a>

## TfDenseHashMap::_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 565 · function

```
HashFn & TfDenseHashMap::_hash()
```

Границы Ctags · строки 565–567

```
566 Возвращает _storage
```

<a id="sym-760450"></a>

## TfDenseHashMap::_equ

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 570 · function

```
EqualKey & TfDenseHashMap::_equ()
```

Границы Ctags · строки 570–572

```
571 Возвращает _storage
```

<a id="sym-760451"></a>

## TfDenseHashMap::_vec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 575 · function

```
const _Vector & TfDenseHashMap::_vec() const
```

Границы Ctags · строки 575–577

```
576 Возвращает _storage.vector
```

<a id="sym-760452"></a>

## TfDenseHashMap::_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 580 · function

```
const HashFn & TfDenseHashMap::_hash() const
```

Границы Ctags · строки 580–582

```
581 Возвращает _storage
```

<a id="sym-760453"></a>

## TfDenseHashMap::_equ

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 585 · function

```
const EqualKey & TfDenseHashMap::_equ() const
```

Границы Ctags · строки 585–587

```
586 Возвращает _storage
```

<a id="sym-760454"></a>

## TfDenseHashMap::_FindInVec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 590 · function

```
iterator TfDenseHashMap::_FindInVec(const key_type & k)
```

AST · строки 590–599

```
591 Объявляет — _Vector &vec = _vec();
592 Объявляет — EqualKey &equ = _equ();
593 Объявляет — typename _Vector::iterator iter = vec.begin(), end = vec.end();
594 Цикл — for (; iter != end; ++iter)
595   Если (equ(iter->GetValue().first, k))
596     Выходит из ближайшего цикла или switch — break;
598 Возвращает iter
```

<a id="sym-760455"></a>

## TfDenseHashMap::_FindInVec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 602 · function

```
const_iterator TfDenseHashMap::_FindInVec(const key_type & k) const
```

AST · строки 602–611

```
603 Объявляет — _Vector const &vec = _vec();
604 Объявляет — EqualKey const &equ = _equ();
605 Объявляет — typename _Vector::const_iterator iter = vec.begin(), end = vec.end();
606 Цикл — for (; iter != end; ++iter)
607   Если (equ(iter->GetValue().first, k))
608     Выходит из ближайшего цикла или switch — break;
610 Возвращает iter
```

<a id="sym-760456"></a>

## TfDenseHashMap::_CreateTableIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 614 · function

```
void TfDenseHashMap::_CreateTableIfNeeded()
```

AST · строки 614–618

```
615 Если (size() >= Threshold)
616   Вызывает _CreateTable()
```

<a id="sym-760457"></a>

## TfDenseHashMap::_CreateTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 622 · function

```
void TfDenseHashMap::_CreateTable()
```

AST · строки 622–628

```
623 Если (!_h)
624   Вызывает _h.reset(new _HashMap(Threshold, _hash(), _equ()))
625   Цикл — for(size_t i=0; i < size(); ++i)
626     Вызывает _h->insert(std::make_pair(_vec()[i].GetValue().first, i))
```

<a id="sym-760458"></a>

## TfDenseHashMap::_CompressedStorage::_CompressedStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 638 · prototype

```
TfDenseHashMap::_CompressedStorage::_CompressedStorage()
```

Явное объявление · строки 638–638

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760459"></a>

## TfDenseHashMap::_CompressedStorage::_CompressedStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 639 · function

```
TfDenseHashMap::_CompressedStorage::_CompressedStorage(const EqualKey & equalKey,const HashFn & hashFn)
```

AST · строки 639–640

```
640 Инициализирует — : EqualKey(equalKey), HashFn(hashFn)
640 Пустое тело функции.
```

<a id="sym-760460"></a>

## TfDenseHashMap::_CompressedStorage::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashMap.h, строка 642 · function

```
void TfDenseHashMap::_CompressedStorage::swap(_CompressedStorage & other)
```

AST · строки 642–647

```
643 Объявляет — using std::swap;
644 Вызывает vector.swap(other.vector)
645 Вызывает swap(static_cast<EqualKey&>(*this), static_cast<EqualKey&>(other))
646 Вызывает swap(static_cast<HashFn&>(*this), static_cast<HashFn&>(other))
```

<a id="sym-760461"></a>

## TfDenseHashSet::TfDenseHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 73 · function

```
TfDenseHashSet::TfDenseHashSet(const HashFn & hashFn=HashFn (),const EqualElement & equalElement=EqualElement ())
```

AST · строки 73–79

```
77 Записывает в _hash() значение hashFn
78 Записывает в _equ() значение equalElement
```

<a id="sym-760462"></a>

## TfDenseHashSet::TfDenseHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 83 · function

```
TfDenseHashSet::TfDenseHashSet(const TfDenseHashSet & rhs)
```

AST · строки 83–88

```
84 Инициализирует — : _storage(rhs._storage)
85 Если (rhs._h)
86   Записывает в _h значение std::make_unique<_HashMap>(*rhs._h)
```

<a id="sym-760463"></a>

## TfDenseHashSet::TfDenseHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 92 · prototype

```
TfDenseHashSet::TfDenseHashSet(TfDenseHashSet && rhs)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760464"></a>

## TfDenseHashSet::TfDenseHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 97 · function

```
TfDenseHashSet::TfDenseHashSet(Iterator begin,Iterator end)
```

Передаёт управление insert с аргументами begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
98 Вызывает insert(begin, end)
```

<a id="sym-760465"></a>

## TfDenseHashSet::TfDenseHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 103 · function

```
TfDenseHashSet::TfDenseHashSet(std::initializer_list<Element> l)
```

AST · строки 103–105

```
104 Вызывает insert(l.begin(), l.end())
```

<a id="sym-760466"></a>

## TfDenseHashSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 109 · function

```
TfDenseHashSet & TfDenseHashSet::operator =(const TfDenseHashSet & rhs)
```

Границы Ctags · строки 109–115

```
110 Если (this != &rhs)
111   Объявляет — TfDenseHashSet temp(rhs);
112   Вызывает temp.swap(*this)
114 Возвращает *this
```

<a id="sym-760467"></a>

## TfDenseHashSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 119 · prototype

```
TfDenseHashSet & TfDenseHashSet::operator =(TfDenseHashSet && rhs)
```

Явное объявление · строки 119–119

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-760468"></a>

## TfDenseHashSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 123 · function

```
TfDenseHashSet & TfDenseHashSet::operator =(std::initializer_list<Element> l)
```

Границы Ctags · строки 123–127

```
124 Вызывает clear()
125 Вызывает insert(l.begin(), l.end())
126 Возвращает *this
```

<a id="sym-760469"></a>

## TfDenseHashSet::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 131 · function

```
bool TfDenseHashSet::operator ==(const TfDenseHashSet & rhs) const
```

AST · строки 131–145

```
133 Если (size() != rhs.size())
134   Возвращает false
137 Объявляет — const_iterator tend = end();
139 Цикл — for(const_iterator iter = begin(); iter != tend; ++iter)
140   Если (!rhs.count(*iter))
141     Возвращает false
144 Возвращает true
```

<a id="sym-760470"></a>

## TfDenseHashSet::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 147 · function

```
bool TfDenseHashSet::operator !=(const TfDenseHashSet & rhs) const
```

AST · строки 147–149

```
148 Возвращает !(*this == rhs)
```

<a id="sym-760471"></a>

## TfDenseHashSet::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 153 · function

```
void TfDenseHashSet::clear()
```

AST · строки 153–156

```
154 Вызывает _vec().clear()
155 Вызывает _h.reset()
```

<a id="sym-760472"></a>

## TfDenseHashSet::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 160 · function

```
void TfDenseHashSet::swap(TfDenseHashSet & rhs)
```

AST · строки 160–163

```
161 Вызывает _storage.swap(rhs._storage)
162 Вызывает _h.swap(rhs._h)
```

<a id="sym-760473"></a>

## TfDenseHashSet::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 167 · function

```
bool TfDenseHashSet::empty() const
```

AST · строки 167–169

```
168 Возвращает _vec().empty()
```

<a id="sym-760474"></a>

## TfDenseHashSet::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 173 · function

```
size_t TfDenseHashSet::size() const
```

AST · строки 173–175

```
174 Возвращает _vec().size()
```

<a id="sym-760475"></a>

## TfDenseHashSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 179 · function

```
const_iterator TfDenseHashSet::begin() const
```

AST · строки 179–181

```
180 Возвращает _vec().begin()
```

<a id="sym-760476"></a>

## TfDenseHashSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 185 · function

```
const_iterator TfDenseHashSet::end() const
```

AST · строки 185–187

```
186 Возвращает _vec().end()
```

<a id="sym-760477"></a>

## TfDenseHashSet::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 191 · function

```
const_iterator TfDenseHashSet::find(const Element & k) const
```

AST · строки 191–208

```
193 Если (_h)
194   Объявляет — typename _HashMap::const_iterator iter = _h->find(k);
195   Если (iter == _h->end())
196     Возвращает end()
198   Возвращает _vec().begin() + iter->second
201 Объявляет — typename _Vector::const_iterator iter, end = _vec().end();
203 Цикл — for(iter = _vec().begin(); iter != end; ++iter)
204   Если (_equ()(*iter, k))
205     Выходит из ближайшего цикла или switch — break;
207 Возвращает iter
```

<a id="sym-760478"></a>

## TfDenseHashSet::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 212 · function

```
size_t TfDenseHashSet::count(const Element & k) const
```

AST · строки 212–214

```
213 Возвращает find(k) != end()
```

<a id="sym-760479"></a>

## TfDenseHashSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 219 · function

```
insert_result TfDenseHashSet::insert(const value_type & v)
```

AST · строки 219–245

```
221 Если (_h)
226   Объявляет — std::pair<typename _HashMap::iterator, bool> res = _h->insert(std::make_pair(v, size()));
229   Если (!res.second)
230     Возвращает insert_result(_vec().begin() + res.first->second, false)
232 Иначе
235   Объявляет — const_iterator iter = find(v);
236   Если (iter != end())
237     Возвращает insert_result(iter, false)
241 Вызывает _vec().push_back(v)
242 Вызывает _CreateTableIfNeeded()
244 Возвращает insert_result(std::prev(end()), true)
```

<a id="sym-760480"></a>

## TfDenseHashSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 251 · function

```
void TfDenseHashSet::insert(IteratorType i0,IteratorType i1)
```

AST · строки 251–262

```
256 Если (size() + std::distance(i0, i1) >= Threshold)
257   Вызывает _CreateTable()
260 Цикл — for (IteratorType iter = i0; iter != i1; ++iter)
261   Вызывает insert(*iter)
```

<a id="sym-760481"></a>

## TfDenseHashSet::insert_unique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 268 · function

```
void TfDenseHashSet::insert_unique(Iterator begin,Iterator end)
```

AST · строки 268–277

```
270 Если (empty())
271   Вызывает _vec().assign(begin, end)
272   Вызывает _CreateTableIfNeeded()
273 Иначе
275   Вызывает insert(begin, end)
```

<a id="sym-760482"></a>

## TfDenseHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 281 · function

```
size_t TfDenseHashSet::erase(const Element & k)
```

AST · строки 281–289

```
283 Объявляет — const_iterator iter = find(k);
284 Если (iter != end())
285   Вызывает erase(iter)
286   Возвращает 1
288 Возвращает 0
```

<a id="sym-760483"></a>

## TfDenseHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 293 · function

```
void TfDenseHashSet::erase(const iterator & iter)
```

AST · строки 293–314

```
296 Если (_h)
297   Вызывает _h->erase(*iter)
300 Если (iter != std::prev(end()))
301   Объявляет — using std::swap;
306   Вызывает swap(*const_cast<Element *>(&(*iter)), _vec().back())
309   Если (_h)
310     Записывает в (*_h)[*iter] значение iter - _vec().begin()
313 Вызывает _vec().pop_back()
```

<a id="sym-760484"></a>

## TfDenseHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 318 · function

```
void TfDenseHashSet::erase(const iterator & i0,const iterator & i1)
```

AST · строки 318–331

```
320 Если (_h)
321   Цикл — for(const_iterator iter = i0; iter != i1; ++iter)
322     Вызывает _h->erase(iter->first)
325 Объявляет — const_iterator vremain = _vec().erase(i0, i1);
327 Если (_h)
328   Цикл — for(; vremain != _vec().end(); ++vremain)
329     Записывает в (*_h)[*vremain] значение vremain - _vec().begin()
```

<a id="sym-760485"></a>

## TfDenseHashSet::shrink_to_fit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 335 · function

```
void TfDenseHashSet::shrink_to_fit()
```

AST · строки 335–357

```
338 Вызывает _vec().shrink_to_fit()
340 Если (!_h)
341   Завершает вызов без значения
343 Объявляет — size_t sz = size();
346 Если (sz < Threshold)
348   Вызывает _h.reset()
350 Иначе
353   Вызывает _h.reset(new _HashMap(sz, _hash(), _equ()))
354   Цикл — for(size_t i=0; i<sz; ++i)
355     Записывает в (*_h)[_vec()[i]] значение i
```

<a id="sym-760486"></a>

## TfDenseHashSet::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 361 · function

```
const Element & TfDenseHashSet::operator [](size_t index) const
```

Границы Ctags · строки 361–364

```
362 Вызывает TF_VERIFY(index < size())
363 Возвращает _vec()[index]
```

<a id="sym-760487"></a>

## TfDenseHashSet::_vec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 371 · function

```
_Vector & TfDenseHashSet::_vec()
```

Границы Ctags · строки 371–373

```
372 Возвращает _storage.vector
```

<a id="sym-760488"></a>

## TfDenseHashSet::_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 376 · function

```
HashFn & TfDenseHashSet::_hash()
```

Границы Ctags · строки 376–378

```
377 Возвращает _storage
```

<a id="sym-760489"></a>

## TfDenseHashSet::_equ

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 381 · function

```
EqualElement & TfDenseHashSet::_equ()
```

Границы Ctags · строки 381–383

```
382 Возвращает _storage
```

<a id="sym-760490"></a>

## TfDenseHashSet::_vec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 386 · function

```
const _Vector & TfDenseHashSet::_vec() const
```

Границы Ctags · строки 386–388

```
387 Возвращает _storage.vector
```

<a id="sym-760491"></a>

## TfDenseHashSet::_hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 391 · function

```
const HashFn & TfDenseHashSet::_hash() const
```

Границы Ctags · строки 391–393

```
392 Возвращает _storage
```

<a id="sym-760492"></a>

## TfDenseHashSet::_equ

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 396 · function

```
const EqualElement & TfDenseHashSet::_equ() const
```

Границы Ctags · строки 396–398

```
397 Возвращает _storage
```

<a id="sym-760493"></a>

## TfDenseHashSet::_CreateTableIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 401 · function

```
void TfDenseHashSet::_CreateTableIfNeeded()
```

AST · строки 401–405

```
402 Если (size() >= Threshold)
403   Вызывает _CreateTable()
```

<a id="sym-760494"></a>

## TfDenseHashSet::_CreateTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 409 · function

```
void TfDenseHashSet::_CreateTable()
```

AST · строки 409–415

```
410 Если (!_h)
411   Вызывает _h.reset(new _HashMap(Threshold, _hash(), _equ()))
412   Цикл — for(size_t i=0; i < size(); ++i)
413     Записывает в (*_h)[_vec()[i]] значение i
```

<a id="sym-760495"></a>

## TfDenseHashSet::_CompressedStorage::_CompressedStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 425 · prototype

```
TfDenseHashSet::_CompressedStorage::_CompressedStorage()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760496"></a>

## TfDenseHashSet::_CompressedStorage::_CompressedStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 426 · function

```
TfDenseHashSet::_CompressedStorage::_CompressedStorage(const EqualElement & equal,const HashFn & hashFn)
```

AST · строки 426–427

```
427 Инициализирует — : EqualElement(equal), HashFn(hashFn)
427 Пустое тело функции.
```

<a id="sym-760497"></a>

## TfDenseHashSet::_CompressedStorage::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/denseHashSet.h, строка 429 · function

```
void TfDenseHashSet::_CompressedStorage::swap(_CompressedStorage & other)
```

AST · строки 429–435

```
430 Объявляет — using std::swap;
431 Вызывает vector.swap(other.vector)
432 Вызывает swap(static_cast<EqualElement&>(*this), static_cast<EqualElement&>(other))
434 Вызывает swap(static_cast<HashFn&>(*this), static_cast<HashFn&>(other))
```

<a id="sym-760498"></a>

## Tf_TerminateHandler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 295 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE void Tf_TerminateHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-760499"></a>

## Tf_FailedVerifyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 400 · prototype

```
TF_API bool Tf_FailedVerifyHelper(TfCallContext const & context,char const * condition,char const * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760500"></a>

## Tf_VerifyStringFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 405 · function

```
char const * Tf_VerifyStringFormat()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 405–405

```
405 Возвращает nullptr
```

<a id="sym-760501"></a>

## Tf_VerifyStringFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 407 · prototype

```
TF_API char const * Tf_VerifyStringFormat(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760502"></a>

## TfSetProgramNameForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 416 · prototype

```
void TfSetProgramNameForErrors(std::string const & programName)
```

Комментарий исходника

```
Sets program name for reporting errors.

This function simply calls to ArchSetProgramNameForErrors().
```

<a id="sym-760503"></a>

## TfGetProgramNameForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 421 · prototype

```
std::string TfGetProgramNameForErrors()
```

Комментарий исходника

```
Returns currently set program info.

This function simply calls to ArchGetProgramNameForErrors().
```

<a id="sym-760504"></a>

## Tf_DiagnosticHelper::Tf_DiagnosticHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 425 · function

```
Tf_DiagnosticHelper::Tf_DiagnosticHelper(TfCallContext const & context,TfDiagnosticType type)
```

AST · строки 425–430

```
426 Инициализирует — : _context(context), _type(type)
429 Пустое тело функции.
```

<a id="sym-760505"></a>

## Tf_DiagnosticHelper::GetContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 432 · function

```
TfCallContext const & Tf_DiagnosticHelper::GetContext() const
```

Границы Ctags · строки 432–432

```
432 Возвращает _context
```

<a id="sym-760506"></a>

## Tf_DiagnosticHelper::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 433 · function

```
TfDiagnosticType Tf_DiagnosticHelper::GetType() const
```

AST · строки 433–433

```
433 Возвращает _type
```

<a id="sym-760507"></a>

## Tf_DiagnosticHelper::IssueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 435 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueError(std::string const & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760508"></a>

## Tf_DiagnosticHelper::IssueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 436 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueError(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760509"></a>

## Tf_DiagnosticHelper::IssueFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 437 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueFatalError(std::string const & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760510"></a>

## Tf_DiagnosticHelper::IssueFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 438 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueFatalError(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760511"></a>

## Tf_DiagnosticHelper::IssueWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 439 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueWarning(std::string const & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760512"></a>

## Tf_DiagnosticHelper::IssueWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 440 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueWarning(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760513"></a>

## Tf_DiagnosticHelper::IssueStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 441 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueStatus(std::string const & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760514"></a>

## Tf_DiagnosticHelper::IssueStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 442 · prototype

```
TF_API void Tf_DiagnosticHelper::IssueStatus(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760515"></a>

## TfInstallTerminateAndCrashHandlers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnostic.h, строка 460 · prototype

```
TF_API void TfInstallTerminateAndCrashHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-760516"></a>

## TfDiagnosticBase::GetContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 52 · function

```
const TfCallContext & TfDiagnosticBase::GetContext() const
```

Границы Ctags · строки 52–54

```
53 Возвращает _context
```

<a id="sym-760517"></a>

## TfDiagnosticBase::GetSourceFileName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 57 · function

```
std::string TfDiagnosticBase::GetSourceFileName() const
```

AST · строки 57–62

```
58 Если (_context.GetFile())
59   Возвращает _context.GetFile()
61 Возвращает std::string()
```

<a id="sym-760518"></a>

## TfDiagnosticBase::GetSourceLineNumber

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 66 · function

```
size_t TfDiagnosticBase::GetSourceLineNumber() const
```

Возвращает результат _context.GetLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает _context.GetLine()
```

<a id="sym-760519"></a>

## TfDiagnosticBase::GetCommentary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 71 · function

```
std::string const & TfDiagnosticBase::GetCommentary() const
```

Границы Ctags · строки 71–73

```
72 Возвращает _commentary
```

<a id="sym-760520"></a>

## TfDiagnosticBase::GetSourceFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 76 · function

```
std::string TfDiagnosticBase::GetSourceFunction() const
```

AST · строки 76–82

```
77 Если (_context.GetFunction() && _context.GetPrettyFunction())
78   Возвращает ArchGetPrettierFunctionName(_context.GetFunction(), _context.GetPrettyFunction())
81 Возвращает std::string()
```

<a id="sym-760521"></a>

## TfDiagnosticBase::AugmentCommentary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 94 · function

```
void TfDiagnosticBase::AugmentCommentary(const std::string & s)
```

AST · строки 94–101

```
95 Если (_commentary.empty())
96   Записывает в _commentary значение s
97 Иначе
98   Обновляет _commentary операцией += с "\n"
99   Обновляет _commentary операцией += с s
```

<a id="sym-760522"></a>

## TfDiagnosticBase::GetDiagnosticCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 104 · function

```
TfEnum TfDiagnosticBase::GetDiagnosticCode() const
```

AST · строки 104–106

```
105 Возвращает _code
```

<a id="sym-760523"></a>

## TfDiagnosticBase::GetDiagnosticCodeAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 127 · function

```
const std::string & TfDiagnosticBase::GetDiagnosticCodeAsString() const
```

Границы Ctags · строки 127–129

```
128 Возвращает _codeString
```

<a id="sym-760524"></a>

## TfDiagnosticBase::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 151 · function

```
const T * TfDiagnosticBase::GetInfo() const
```

AST · строки 151–153

```
152 Возвращает std::any_cast<T>(&_info)
```

<a id="sym-760525"></a>

## TfDiagnosticBase::SetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 157 · function

```
void TfDiagnosticBase::SetInfo(TfDiagnosticInfo any)
```

Выполняет присваивание _info из any. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–159

```
158 Записывает в _info значение any
```

<a id="sym-760526"></a>

## TfDiagnosticBase::GetQuiet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 167 · function

```
bool TfDiagnosticBase::GetQuiet() const
```

AST · строки 167–169

```
168 Возвращает _quiet
```

<a id="sym-760527"></a>

## TfDiagnosticBase::IsFatal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 173 · prototype

```
TF_API bool TfDiagnosticBase::IsFatal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760528"></a>

## TfDiagnosticBase::IsCodingError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 178 · prototype

```
TF_API bool TfDiagnosticBase::IsCodingError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760529"></a>

## TfDiagnosticBase::TfDiagnosticBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticBase.h, строка 182 · prototype

```
TF_API TfDiagnosticBase::TfDiagnosticBase(TfEnum code,char const * codeString,TfCallContext const & context,const std::string & commentary,TfDiagnosticInfo info,bool quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-760530"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 42 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760531"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 48 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,TfDiagnosticType code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760532"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 54 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760533"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 60 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,TfDiagnosticType code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760534"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 66 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760535"></a>

## Tf_PostErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 73 · prototype

```
TF_API void Tf_PostErrorHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760536"></a>

## Tf_PostQuietlyErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 80 · prototype

```
TF_API void Tf_PostQuietlyErrorHelper(const TfCallContext & context,const TfEnum & code,const TfDiagnosticInfo & info,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760537"></a>

## Tf_PostQuietlyErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 87 · prototype

```
TF_API void Tf_PostQuietlyErrorHelper(const TfCallContext & context,const TfEnum & code,const TfDiagnosticInfo & info,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760538"></a>

## Tf_PostQuietlyErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 94 · prototype

```
TF_API void Tf_PostQuietlyErrorHelper(const TfCallContext & context,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760539"></a>

## Tf_PostQuietlyErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 100 · prototype

```
TF_API void Tf_PostQuietlyErrorHelper(const TfCallContext & context,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760540"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 108 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760541"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 112 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760542"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 116 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760543"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 122 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,TfDiagnosticType code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760544"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 128 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760545"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 134 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,TfDiagnosticType code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760546"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 140 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760547"></a>

## Tf_PostWarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 147 · prototype

```
TF_API void Tf_PostWarningHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760548"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 154 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760549"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 159 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760550"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 165 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760551"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 171 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760552"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 177 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760553"></a>

## Tf_PostStatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticHelper.h, строка 184 · prototype

```
TF_API void Tf_PostStatusHelper(const TfCallContext & context,const TfDiagnosticInfo & info,const TfEnum & code,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-760554"></a>

## Tf_DiagnosticLiteHelper::Tf_DiagnosticLiteHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 54 · function

```
Tf_DiagnosticLiteHelper::Tf_DiagnosticLiteHelper(TfCallContext const & context,TfDiagnosticType type)
```

AST · строки 54–59

```
56 Инициализирует — : _context(context), _type(type)
58 Пустое тело функции.
```

<a id="sym-760555"></a>

## Tf_DiagnosticLiteHelper::IssueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 61 · prototype

```
TF_API void Tf_DiagnosticLiteHelper::IssueError(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760556"></a>

## Tf_DiagnosticLiteHelper::IssueFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 64 · prototype

```
TF_API void Tf_DiagnosticLiteHelper::IssueFatalError(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760557"></a>

## Tf_DiagnosticLiteHelper::IssueWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 66 · prototype

```
TF_API void Tf_DiagnosticLiteHelper::IssueWarning(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760558"></a>

## Tf_DiagnosticLiteHelper::IssueStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 68 · prototype

```
TF_API void Tf_DiagnosticLiteHelper::IssueStatus(char const * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760559"></a>

## Tf_AxiomHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticLite.h, строка 117 · function

```
bool Tf_AxiomHelper(bool val,TfCallContext const & ctx,char const * txt)
```

AST · строки 117–121

```
118 Возвращает (ARCH_LIKELY(val)) ? true : (Tf_DiagnosticLiteHelper(ctx, TF_DIAGNOSTIC_FATAL_ERROR_TYPE). IssueFatalError("Failed axiom: ' %s '", txt), false)
```

<a id="sym-760560"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(TF_LOG_STACK_TRACE_ON_ERROR,TF_LOG_STACK_TRACE_ON_WARNING,TF_ERROR_MARK_TRACKING,TF_PRINT_ALL_POSTED_ERRORS_TO_STDERR)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-760561"></a>

## TfDiagnosticMgr::GetCodeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 83 · prototype

```
TF_API std::string TfDiagnosticMgr::GetCodeName(const TfEnum & code)
```

Реализация для этой записи пока не установлена.

<a id="sym-760562"></a>

## TfDiagnosticMgr::FormatDiagnostic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 90 · prototype

```
TF_API std::string TfDiagnosticMgr::FormatDiagnostic(const TfEnum & code,const TfCallContext & context,const std::string & msg,const TfDiagnosticInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-760563"></a>

## TfDiagnosticMgr::Delegate::~Delegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 114 · prototype

```
TF_API TfDiagnosticMgr::Delegate::~Delegate()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760564"></a>

## TfDiagnosticMgr::Delegate::IssueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 117 · prototype

```
void TfDiagnosticMgr::Delegate::IssueError(TfError const & err)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760565"></a>

## TfDiagnosticMgr::Delegate::IssueFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 121 · prototype

```
void TfDiagnosticMgr::Delegate::IssueFatalError(TfCallContext const & context,std::string const & msg)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760566"></a>

## TfDiagnosticMgr::Delegate::IssueStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 125 · prototype

```
void TfDiagnosticMgr::Delegate::IssueStatus(TfStatus const & status)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760567"></a>

## TfDiagnosticMgr::Delegate::IssueWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 128 · prototype

```
void TfDiagnosticMgr::Delegate::IssueWarning(TfWarning const & warning)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-760568"></a>

## TfDiagnosticMgr::Delegate::_UnhandledAbort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 135 · prototype

```
TF_API void TfDiagnosticMgr::Delegate::_UnhandledAbort() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760569"></a>

## TfDiagnosticMgr::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 139 · function

```
TF_API This & TfDiagnosticMgr::GetInstance()
```

Границы Ctags · строки 139–141

```
140 Возвращает TfSingleton<This>::GetInstance()
```

<a id="sym-760570"></a>

## TfDiagnosticMgr::AddDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 151 · prototype

```
TF_API void TfDiagnosticMgr::AddDelegate(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-760571"></a>

## TfDiagnosticMgr::RemoveDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 157 · prototype

```
TF_API void TfDiagnosticMgr::RemoveDelegate(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-760572"></a>

## TfDiagnosticMgr::SetQuiet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 162 · function

```
TF_API void TfDiagnosticMgr::SetQuiet(bool quiet)
```

Выполняет присваивание _quiet из quiet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в _quiet значение quiet
```

<a id="sym-760573"></a>

## TfDiagnosticMgr::GetErrorBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 165 · function

```
ErrorIterator TfDiagnosticMgr::GetErrorBegin()
```

AST · строки 165–165

```
165 Возвращает _errorList.local().begin()
```

<a id="sym-760574"></a>

## TfDiagnosticMgr::GetErrorEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 168 · function

```
ErrorIterator TfDiagnosticMgr::GetErrorEnd()
```

AST · строки 168–168

```
168 Возвращает _errorList.local().end()
```

<a id="sym-760575"></a>

## TfDiagnosticMgr::EraseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 173 · prototype

```
TF_API ErrorIterator TfDiagnosticMgr::EraseError(ErrorIterator i)
```

Реализация для этой записи пока не установлена.

<a id="sym-760576"></a>

## TfDiagnosticMgr::EraseRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 179 · prototype

```
TF_API ErrorIterator TfDiagnosticMgr::EraseRange(ErrorIterator first,ErrorIterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-760577"></a>

## TfDiagnosticMgr::AppendError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 186 · prototype

```
TF_API void TfDiagnosticMgr::AppendError(TfError const & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-760578"></a>

## TfDiagnosticMgr::PostError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 194 · prototype

```
TF_API void TfDiagnosticMgr::PostError(TfEnum errorCode,const char * errorCodeString,TfCallContext const & context,const std::string & commentary,TfDiagnosticInfo info,bool quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-760579"></a>

## TfDiagnosticMgr::PostError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 205 · prototype

```
TF_API void TfDiagnosticMgr::PostError(const TfDiagnosticBase & diagnostic)
```

Реализация для этой записи пока не установлена.

<a id="sym-760580"></a>

## TfDiagnosticMgr::PostWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 212 · prototype

```
TF_API void TfDiagnosticMgr::PostWarning(TfEnum warningCode,const char * warningCodeString,TfCallContext const & context,std::string const & commentary,TfDiagnosticInfo info,bool quiet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760581"></a>

## TfDiagnosticMgr::PostWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 221 · prototype

```
TF_API void TfDiagnosticMgr::PostWarning(const TfDiagnosticBase & diagnostic) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760582"></a>

## TfDiagnosticMgr::PostStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 228 · prototype

```
TF_API void TfDiagnosticMgr::PostStatus(TfEnum statusCode,const char * statusCodeString,TfCallContext const & context,std::string const & commentary,TfDiagnosticInfo info,bool quiet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760583"></a>

## TfDiagnosticMgr::PostStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 237 · prototype

```
TF_API void TfDiagnosticMgr::PostStatus(const TfDiagnosticBase & diagnostic) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760584"></a>

## TfDiagnosticMgr::PostFatal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 245 · prototype

```
TF_API void TfDiagnosticMgr::PostFatal(TfCallContext const & context,TfEnum statusCode,std::string const & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760585"></a>

## TfDiagnosticMgr::HasActiveErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 250 · function

```
bool TfDiagnosticMgr::HasActiveErrorMark()
```

AST · строки 250–250

```
250 Возвращает _errorMarkCounts.local() > 0
```

<a id="sym-760586"></a>

## TfDiagnosticMgr::ErrorHelper::ErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 259 · function

```
TfDiagnosticMgr::ErrorHelper::ErrorHelper(TfCallContext const & context,TfEnum errorCode,const char * errorCodeString)
```

AST · строки 259–264

```
261 Инициализирует — : _context(context), _errorCode(errorCode), _errorCodeString(errorCodeString)
263 Пустое тело функции.
```

<a id="sym-760587"></a>

## TfDiagnosticMgr::ErrorHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 267 · prototype

```
TF_API void TfDiagnosticMgr::ErrorHelper::Post(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760588"></a>

## TfDiagnosticMgr::ErrorHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 271 · prototype

```
TF_API void TfDiagnosticMgr::ErrorHelper::PostQuietly(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760589"></a>

## TfDiagnosticMgr::ErrorHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 275 · prototype

```
TF_API void TfDiagnosticMgr::ErrorHelper::Post(const std::string & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760590"></a>

## TfDiagnosticMgr::ErrorHelper::PostWithInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 278 · prototype

```
TF_API void TfDiagnosticMgr::ErrorHelper::PostWithInfo(const std::string & msg,TfDiagnosticInfo info=TfDiagnosticInfo ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760591"></a>

## TfDiagnosticMgr::ErrorHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 283 · prototype

```
TF_API void TfDiagnosticMgr::ErrorHelper::PostQuietly(const std::string & msg,TfDiagnosticInfo info=TfDiagnosticInfo ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760592"></a>

## TfDiagnosticMgr::WarningHelper::WarningHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 293 · function

```
TfDiagnosticMgr::WarningHelper::WarningHelper(TfCallContext const & context,TfEnum warningCode,const char * warningCodeString)
```

AST · строки 293–298

```
295 Инициализирует — : _context(context), _warningCode(warningCode), _warningCodeString(warningCodeString)
297 Пустое тело функции.
```

<a id="sym-760593"></a>

## TfDiagnosticMgr::WarningHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 301 · prototype

```
TF_API void TfDiagnosticMgr::WarningHelper::Post(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760594"></a>

## TfDiagnosticMgr::WarningHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 305 · prototype

```
TF_API void TfDiagnosticMgr::WarningHelper::PostQuietly(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760595"></a>

## TfDiagnosticMgr::WarningHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 309 · prototype

```
TF_API void TfDiagnosticMgr::WarningHelper::Post(const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760596"></a>

## TfDiagnosticMgr::WarningHelper::PostWithInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 312 · prototype

```
TF_API void TfDiagnosticMgr::WarningHelper::PostWithInfo(const std::string & msg,TfDiagnosticInfo info=TfDiagnosticInfo ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760597"></a>

## TfDiagnosticMgr::WarningHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 317 · prototype

```
TF_API void TfDiagnosticMgr::WarningHelper::PostQuietly(const std::string & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760598"></a>

## TfDiagnosticMgr::StatusHelper::StatusHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 326 · function

```
TfDiagnosticMgr::StatusHelper::StatusHelper(TfCallContext const & context,TfEnum statusCode,const char * statusCodeString)
```

AST · строки 326–331

```
328 Инициализирует — : _context(context), _statusCode(statusCode), _statusCodeString(statusCodeString)
330 Пустое тело функции.
```

<a id="sym-760599"></a>

## TfDiagnosticMgr::StatusHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 334 · prototype

```
TF_API void TfDiagnosticMgr::StatusHelper::Post(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760600"></a>

## TfDiagnosticMgr::StatusHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 338 · prototype

```
TF_API void TfDiagnosticMgr::StatusHelper::PostQuietly(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760601"></a>

## TfDiagnosticMgr::StatusHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 342 · prototype

```
TF_API void TfDiagnosticMgr::StatusHelper::Post(const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760602"></a>

## TfDiagnosticMgr::StatusHelper::PostWithInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 345 · prototype

```
TF_API void TfDiagnosticMgr::StatusHelper::PostWithInfo(const std::string & msg,TfDiagnosticInfo info=TfDiagnosticInfo ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760603"></a>

## TfDiagnosticMgr::StatusHelper::PostQuietly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 350 · prototype

```
TF_API void TfDiagnosticMgr::StatusHelper::PostQuietly(const std::string & msg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760604"></a>

## TfDiagnosticMgr::FatalHelper::FatalHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 359 · function

```
TfDiagnosticMgr::FatalHelper::FatalHelper(TfCallContext const & context,TfEnum statusCode)
```

AST · строки 359–363

```
360 Инициализирует — : _context(context), _statusCode(statusCode)
362 Пустое тело функции.
```

<a id="sym-760605"></a>

## TfDiagnosticMgr::FatalHelper::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 365 · function

```
void TfDiagnosticMgr::FatalHelper::Post(const std::string & str) const
```

AST · строки 365–367

```
366 Вызывает This::GetInstance().PostFatal(_context, _statusCode, str)
```

<a id="sym-760606"></a>

## TfDiagnosticMgr::TfDiagnosticMgr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 377 · prototype

```
TfDiagnosticMgr::TfDiagnosticMgr()
```

Реализация для этой записи пока не установлена.

<a id="sym-760607"></a>

## TfDiagnosticMgr::~TfDiagnosticMgr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 378 · prototype

```
TfDiagnosticMgr::~TfDiagnosticMgr()
```

Реализация для этой записи пока не установлена.

<a id="sym-760608"></a>

## TfDiagnosticMgr::_GetErrorMarkBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 384 · prototype

```
TF_API ErrorIterator TfDiagnosticMgr::_GetErrorMarkBegin(size_t mark,size_t * nErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-760609"></a>

## TfDiagnosticMgr::_CreateErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 387 · function

```
void TfDiagnosticMgr::_CreateErrorMark()
```

AST · строки 387–387

```
387 Операция — ++_errorMarkCounts.local()
```

<a id="sym-760610"></a>

## TfDiagnosticMgr::_DestroyErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 390 · function

```
bool TfDiagnosticMgr::_DestroyErrorMark()
```

AST · строки 390–390

```
390 Возвращает --_errorMarkCounts.local() == 0
```

<a id="sym-760611"></a>

## TfDiagnosticMgr::_ReportError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 394 · prototype

```
void TfDiagnosticMgr::_ReportError(const TfError & err)
```

Комментарий исходника

```
Report an error, either via delegate or print to stderr, and issue a
notice if this thread of execution is the main thread.
```

<a id="sym-760612"></a>

## TfDiagnosticMgr::_SpliceErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 399 · prototype

```
void TfDiagnosticMgr::_SpliceErrors(ErrorList & src)
```

Комментарий исходника

```
Splice the errors in src into this thread's local list.  Also reassign
serial numbers to all the spliced errors to ensure they work correctly
with local error marks.
```

<a id="sym-760613"></a>

## TfDiagnosticMgr::_AppendErrorsToLogText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 402 · prototype

```
void TfDiagnosticMgr::_AppendErrorsToLogText(ErrorIterator i)
```

Комментарий исходника

```
Helper to append pending error messages to the crash log.
```

<a id="sym-760614"></a>

## TfDiagnosticMgr::_RebuildErrorLogText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 406 · prototype

```
void TfDiagnosticMgr::_RebuildErrorLogText()
```

Комментарий исходника

```
Helper to fully rebuild the crash log error text when errors are erased
from the middle.
```

<a id="sym-760615"></a>

## TfDiagnosticMgr::_SetLogInfoForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 409 · prototype

```
void TfDiagnosticMgr::_SetLogInfoForErrors(std::vector<std::string> const & logText) const
```

Комментарий исходника

```
Helper to actually publish log text into the Arch crash handler.
```

<a id="sym-760616"></a>

## TfDiagnosticMgr::_LogText::AppendAndPublish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 428 · prototype

```
void TfDiagnosticMgr::_LogText::AppendAndPublish(ErrorIterator i,ErrorIterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-760617"></a>

## TfDiagnosticMgr::_LogText::RebuildAndPublish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 429 · prototype

```
void TfDiagnosticMgr::_LogText::RebuildAndPublish(ErrorIterator i,ErrorIterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-760618"></a>

## TfDiagnosticMgr::_LogText::_AppendAndPublishImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 435 · prototype

```
void TfDiagnosticMgr::_LogText::_AppendAndPublishImpl(bool clear,ErrorIterator i,ErrorIterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-760619"></a>

## TF_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/diagnosticMgr.h, строка 453 · prototype

```
TF_API_TEMPLATE_CLASS(TfSingleton<TfDiagnosticMgr>)
```

[Одноимённые определения макроса](macros.md#macro-1861)

<a id="sym-760620"></a>

## TfDlopen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/dl.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API void * TfDlopen(const std::string & filename,int flag,std::string * error=NULL,bool loadScriptBindings=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-760621"></a>

## TfDlclose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/dl.h, строка 48 · prototype

```
TF_API int TfDlclose(void * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-760622"></a>

## Tf_DlOpenIsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/dl.h, строка 52 · prototype

```
TF_API bool Tf_DlOpenIsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-760623"></a>

## Tf_DlCloseIsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/dl.h, строка 55 · prototype

```
TF_API bool Tf_DlCloseIsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-760624"></a>

## TfEnum::TfEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 123 · function

```
TfEnum::TfEnum()
```

AST · строки 123–126

```
124 Инициализирует — : _typeInfo(&typeid(int)), _value(0)
125 Пустое тело функции.
```

<a id="sym-760625"></a>

## TfEnum::TfEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 130 · function

```
TfEnum::TfEnum(T value,std::enable_if_t<std::is_enum<T>::value> * =0)
```

AST · строки 130–134

```
132 Инициализирует — : _typeInfo(&typeid(T)), _value(int(value))
133 Пустое тело функции.
```

<a id="sym-760626"></a>

## TfEnum::TfEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 141 · function

```
TfEnum::TfEnum(const std::type_info & ti,int value)
```

AST · строки 141–144

```
142 Инициализирует — : _typeInfo(&ti), _value(value)
143 Пустое тело функции.
```

<a id="sym-760627"></a>

## TfEnum::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 147 · function

```
bool TfEnum::operator ==(const TfEnum & t) const
```

AST · строки 147–150

```
148 Возвращает t._value == _value && TfSafeTypeCompare(*t._typeInfo, *_typeInfo)
```

<a id="sym-760628"></a>

## TfEnum::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 154 · function

```
bool TfEnum::operator !=(const TfEnum & t) const
```

AST · строки 154–156

```
155 Возвращает !(*this == t)
```

<a id="sym-760629"></a>

## TfEnum::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 162 · function

```
bool TfEnum::operator <(const TfEnum & t) const
```

AST · строки 162–165

```
163 Возвращает _typeInfo->before(*t._typeInfo) || (!t._typeInfo->before(*_typeInfo) && _value < t._value)
```

<a id="sym-760630"></a>

## TfEnum::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 169 · function

```
bool TfEnum::operator <=(const TfEnum & t) const
```

AST · строки 169–171

```
170 Возвращает !(t < *this)
```

<a id="sym-760631"></a>

## TfEnum::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 175 · function

```
bool TfEnum::operator >(const TfEnum & t) const
```

AST · строки 175–177

```
176 Возвращает t < *this
```

<a id="sym-760632"></a>

## TfEnum::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 181 · function

```
bool TfEnum::operator >=(const TfEnum & t) const
```

AST · строки 181–183

```
182 Возвращает !(*this < t)
```

<a id="sym-760633"></a>

## TfEnum::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 188 · function

```
std::enable_if_t<std::is_enum<T>::value,bool> TfEnum::operator ==(T value) const
```

AST · строки 188–190

```
189 Возвращает int(value) == _value && IsA<T>()
```

<a id="sym-760634"></a>

## TfEnum::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 195 · function

```
std::enable_if_t<std::is_enum<T>::value,bool> TfEnum::operator !=(T value) const
```

AST · строки 195–197

```
196 Возвращает int(value) != _value || !IsA<T>()
```

<a id="sym-760635"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 202 · function

```
std::enable_if_t<std::is_enum<T>::value,bool> operator ==(T val,TfEnum const & e)
```

Результат определяет оператор == для левого операнда e и правого операнда val.

AST · строки 202–204

```
203 Возвращает e == val
```

<a id="sym-760636"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 209 · function

```
std::enable_if_t<std::is_enum<T>::value,bool> operator !=(T val,TfEnum const & e)
```

Результат определяет оператор != для левого операнда e и правого операнда val.

AST · строки 209–211

```
210 Возвращает e != val
```

<a id="sym-760637"></a>

## TfEnum::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 215 · function

```
bool TfEnum::IsA() const
```

AST · строки 215–217

```
216 Возвращает TfSafeTypeCompare(*_typeInfo, typeid(T))
```

<a id="sym-760638"></a>

## TfEnum::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 221 · function

```
bool TfEnum::IsA(const std::type_info & t) const
```

Возвращает результат TfSafeTypeCompare с аргументами *_typeInfo, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–223

```
222 Возвращает TfSafeTypeCompare(*_typeInfo, t)
```

<a id="sym-760639"></a>

## TfEnum::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 226 · function

```
const std::type_info & TfEnum::GetType() const
```

Границы Ctags · строки 226–228

```
227 Возвращает *_typeInfo
```

<a id="sym-760640"></a>

## TfEnum::GetValueAsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 231 · function

```
const int & TfEnum::GetValueAsInt() const
```

Границы Ctags · строки 231–233

```
232 Возвращает _value
```

<a id="sym-760641"></a>

## TfEnum::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 247 · function

```
T TfEnum::GetValue() const
```

AST · строки 247–252

```
248 Если (!IsA<T>())
249   Вызывает _FatalGetValueError(typeid(T))
251 Возвращает T(_value)
```

<a id="sym-760642"></a>

## TfEnum::operator T

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 260 · function

```
TfEnum::operator T() const
```

Возвращает результат T с аргументами _value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–263

```
262 Возвращает T(_value)
```

<a id="sym-760643"></a>

## TfEnum::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 276 · prototype

```
TF_API std::string TfEnum::GetName(TfEnum val)
```

Комментарий исходника

```
Returns the name associated with an enumerated value.

If there is no such name registered, an empty string is returned.
```

<a id="sym-760644"></a>

## TfEnum::GetFullName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 283 · prototype

```
TF_API std::string TfEnum::GetFullName(TfEnum val)
```

Комментарий исходника

```
Returns the fully-qualified name for an enumerated value.

This returns a fully-qualified enumerated value name (e.g.,
\c "Season::WINTER") associated with the given value. If there is no
such name registered, an empty string is returned.
```

<a id="sym-760645"></a>

## TfEnum::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 289 · prototype

```
TF_API std::string TfEnum::GetDisplayName(TfEnum val)
```

Комментарий исходника

```
Returns the display name for an enumerated value.

This returns a user interface-suitable string for the given enumerated
value.
```

<a id="sym-760646"></a>

## TfEnum::GetAllNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 299 · function

```
std::vector<std::string> TfEnum::GetAllNames(TfEnum val)
```

AST · строки 299–301

```
300 Возвращает GetAllNames(val.GetType())
```

<a id="sym-760647"></a>

## TfEnum::GetAllNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 304 · prototype

```
TF_API std::vector<std::string> TfEnum::GetAllNames(const std::type_info & ti)
```

Комментарий исходника

```
\overload
```

<a id="sym-760648"></a>

## TfEnum::GetAllNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 315 · function

```
std::vector<std::string> TfEnum::GetAllNames()
```

AST · строки 315–317

```
316 Возвращает GetAllNames(typeid(T))
```

<a id="sym-760649"></a>

## TfEnum::GetTypeFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 325 · prototype

```
TF_API const std::type_info * TfEnum::GetTypeFromName(const std::string & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-760650"></a>

## TfEnum::GetValueFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 333 · function

```
T TfEnum::GetValueFromName(const std::string & name,bool * foundIt=NULL)
```

AST · строки 333–336

```
334 Объявляет — TfEnum e = GetValueFromName(typeid(T), name, foundIt);
335 Возвращает T(e.GetValueAsInt())
```

<a id="sym-760651"></a>

## TfEnum::GetValueFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 342 · prototype

```
TF_API TfEnum TfEnum::GetValueFromName(const std::type_info & ti,const std::string & name,bool * foundIt=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-760652"></a>

## TfEnum::GetValueFromFullName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 356 · prototype

```
TF_API TfEnum TfEnum::GetValueFromFullName(const std::string & fullname,bool * foundIt=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-760653"></a>

## TfEnum::IsKnownEnumType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 364 · prototype

```
TF_API bool TfEnum::IsKnownEnumType(const std::string & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-760654"></a>

## TfEnum::_AddName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 374 · prototype

```
TF_API void TfEnum::_AddName(TfEnum val,char const * valName,char const * displayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-760655"></a>

## TfEnum::_NameIdent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 379 · function

```
char const * TfEnum::_NameIdent(char const * str=nullptr)
```

AST · строки 379–379

```
379 Возвращает str
```

<a id="sym-760656"></a>

## TfEnum::AddName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 383 · function

```
void TfEnum::AddName(TfEnum val,const std::string & valName,const std::string & displayName="")
```

AST · строки 383–387

```
386 Вызывает _AddName(val, valName.c_str(), displayName.c_str())
```

<a id="sym-760657"></a>

## TfEnum::IntegralEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 390 · function

```
TfEnum TfEnum::IntegralEnum(T value)
```

AST · строки 390–395

```
391 Объявляет — TfEnum e;
392 Записывает в e._typeInfo значение &typeid(T)
393 Записывает в e._value значение int(value)
394 Возвращает e
```

<a id="sym-760658"></a>

## TfEnum::TfEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 399 · function

```
TfEnum::TfEnum(int value)
```

AST · строки 399–402

```
400 Инициализирует — : _typeInfo(&typeid(int)), _value(value)
401 Пустое тело функции.
```

<a id="sym-760659"></a>

## TfEnum::TfEnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 405 · function

```
TfEnum::TfEnum(size_t value)
```

AST · строки 405–408

```
406 Инициализирует — : _typeInfo(&typeid(size_t)), _value(static_cast<int>(value))
407 Пустое тело функции.
```

<a id="sym-760660"></a>

## TfEnum::_FatalGetValueError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 411 · prototype

```
TF_API void TfEnum::_FatalGetValueError(std::type_info const & typeInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760661"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 422 · function

```
std::enable_if_t<std::is_same<Enum,TfEnum>::value> TfHashAppend(HashState & h,Enum const & e)
```

AST · строки 422–426

```
424 Вызывает h.Append(TfHashAsCStr(e.GetType().name()))
425 Вызывает h.Append(e.GetValueAsInt())
```

<a id="sym-760662"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/enum.h, строка 430 · prototype

```
TF_API std::ostream & operator <<(std::ostream & out,const TfEnum & e)
```

Комментарий исходника

```
Output a TfEnum value.
\ingroup group_tf_DebuggingOutput
```

<a id="sym-760663"></a>

## Tf_InitializeEnvSetting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/envSetting.h, строка 135 · prototype

```
void Tf_InitializeEnvSetting(TfEnvSetting<T> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-760664"></a>

## TfGetEnvSetting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/envSetting.h, строка 141 · function

```
T const & TfGetEnvSetting(TfEnvSetting<T> & setting)
```

AST · строки 141–148

```
142 Объявляет — T *val = setting._value->load();
143 Если (ARCH_UNLIKELY(!val))
144   Вызывает Tf_InitializeEnvSetting(&setting)
145   Записывает в val значение setting._value->load()
147 Возвращает *val
```

<a id="sym-760665"></a>

## Tf_ChooseEnvSettingType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/envSetting.h, строка 153 · prototype

```
bool Tf_ChooseEnvSettingType(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-760666"></a>

## Tf_ChooseEnvSettingType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/envSetting.h, строка 154 · prototype

```
int Tf_ChooseEnvSettingType(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-760667"></a>

## Tf_ChooseEnvSettingType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/envSetting.h, строка 155 · prototype

```
std::string Tf_ChooseEnvSettingType(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-760668"></a>

## TfError::GetErrorCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/error.h, строка 36 · function

```
TfEnum TfError::GetErrorCode() const
```

Возвращает результат GetDiagnosticCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает GetDiagnosticCode()
```

<a id="sym-760669"></a>

## TfError::GetErrorCodeAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/error.h, строка 41 · function

```
const std::string & TfError::GetErrorCodeAsString() const
```

Возвращает результат GetDiagnosticCodeAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–43

```
42 Возвращает GetDiagnosticCodeAsString()
```

<a id="sym-760670"></a>

## TfError::TfError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/error.h, строка 46 · prototype

```
TfError::TfError(TfEnum errorCode,char const * errCodeString,TfCallContext const & context,const std::string & commentary,TfDiagnosticInfo info,bool quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-760671"></a>

## TfErrorMark::TfErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 49 · prototype

```
TfErrorMark::TfErrorMark(const TfErrorMark &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-760672"></a>

## TfErrorMark::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 50 · prototype

```
TfErrorMark & TfErrorMark::operator =(const TfErrorMark &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-760673"></a>

## TfErrorMark::TfErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 59 · prototype

```
TF_API TfErrorMark::TfErrorMark()
```

Комментарий исходника

```
Default constructor.

The default constructor automatically calls \c SetMark() at the point
of declaration.
```

<a id="sym-760674"></a>

## TfErrorMark::~TfErrorMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 66 · prototype

```
TF_API TfErrorMark::~TfErrorMark()
```

Комментарий исходника

```
Destroy this ErrorMark.

If this is the last ErrorMark on this thread of execution and there
are pending errors, this will report them via the diagnostic delegate
(if one is installed) otherwise by printing to stderr.
```

<a id="sym-760675"></a>

## TfErrorMark::SetMark

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 71 · function

```
void TfErrorMark::SetMark()
```

AST · строки 71–73

```
72 Записывает в _mark значение TfDiagnosticMgr::GetInstance()._nextSerial
```

<a id="sym-760676"></a>

## TfErrorMark::IsClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 82 · function

```
bool TfErrorMark::IsClean() const
```

AST · строки 82–85

```
83 Объявляет — TfDiagnosticMgr &mgr = TfDiagnosticMgr::GetInstance();
84 Возвращает _mark >= mgr._nextSerial || _IsCleanImpl(mgr)
```

<a id="sym-760677"></a>

## TfErrorMark::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 92 · function

```
bool TfErrorMark::Clear() const
```

AST · строки 92–100

```
93 Объявляет — TfDiagnosticMgr &mgr = TfDiagnosticMgr::GetInstance();
94 Объявляет — auto b = GetBegin(), e = mgr.GetErrorEnd();
95 Если (b != e)
96   Вызывает mgr.EraseRange(b, e)
97   Возвращает true
99 Возвращает false
```

<a id="sym-760678"></a>

## TfErrorMark::Transport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 109 · function

```
TfErrorTransport TfErrorMark::Transport() const
```

AST · строки 109–113

```
110 Объявляет — TfDiagnosticMgr &mgr = TfDiagnosticMgr::GetInstance();
111 Возвращает TfErrorTransport(mgr._errorList.local(), GetBegin(), mgr.GetErrorEnd())
```

<a id="sym-760679"></a>

## TfErrorMark::TransportTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 120 · function

```
void TfErrorMark::TransportTo(TfErrorTransport & dest) const
```

AST · строки 120–122

```
121 Вызывает Transport().swap(dest)
```

<a id="sym-760680"></a>

## TfErrorMark::GetBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 139 · function

```
Iterator TfErrorMark::GetBegin(size_t * nErrors=0) const
```

AST · строки 139–142

```
140 Возвращает TfDiagnosticMgr::GetInstance()._GetErrorMarkBegin(_mark, nErrors)
```

<a id="sym-760681"></a>

## TfErrorMark::GetEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 148 · function

```
Iterator TfErrorMark::GetEnd() const
```

AST · строки 148–150

```
149 Возвращает TfDiagnosticMgr::GetInstance().GetErrorEnd()
```

<a id="sym-760682"></a>

## TfErrorMark::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 153 · function

```
Iterator TfErrorMark::begin() const
```

Возвращает результат GetBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает GetBegin()
```

<a id="sym-760683"></a>

## TfErrorMark::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 156 · function

```
Iterator TfErrorMark::end() const
```

Возвращает результат GetEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GetEnd()
```

<a id="sym-760684"></a>

## TfErrorMark::_IsCleanImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 163 · prototype

```
TF_API bool TfErrorMark::_IsCleanImpl(TfDiagnosticMgr & mgr) const
```

Комментарий исходника

```
Helper to check if the _mark identifies any errors present on the
thread-local error list.
```

<a id="sym-760685"></a>

## TfErrorMark::_ReportErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 165 · prototype

```
void TfErrorMark::_ReportErrors(TfDiagnosticMgr & mgr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760686"></a>

## TfReportActiveErrorMarks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorMark.h, строка 197 · prototype

```
TF_API void TfReportActiveErrorMarks()
```

Реализация для этой записи пока не установлена.

<a id="sym-760687"></a>

## TfErrorTransport::TfErrorTransport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 35 · function

```
TfErrorTransport::TfErrorTransport()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-760688"></a>

## TfErrorTransport::Post

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 39 · function

```
void TfErrorTransport::Post()
```

AST · строки 39–42

```
40 Если (ARCH_UNLIKELY(!IsEmpty()))
41   Вызывает _PostImpl()
```

<a id="sym-760689"></a>

## TfErrorTransport::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 46 · function

```
bool TfErrorTransport::IsEmpty() const
```

Возвращает результат _errorList.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает _errorList.empty()
```

<a id="sym-760690"></a>

## TfErrorTransport::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 51 · function

```
void TfErrorTransport::swap(TfErrorTransport & other)
```

Передаёт управление _errorList.swap с аргументами other._errorList. Сам вызов записан как отдельная инструкция.

AST · строки 51–53

```
52 Вызывает _errorList.swap(other._errorList)
```

<a id="sym-760691"></a>

## TfErrorTransport::TfErrorTransport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 58 · function

```
TfErrorTransport::TfErrorTransport(ErrorList & src,ErrorList::iterator first,ErrorList::iterator last)
```

AST · строки 58–62

```
61 Вызывает _errorList.splice(_errorList.begin(), src, first, last)
```

<a id="sym-760692"></a>

## TfErrorTransport::_PostImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 65 · prototype

```
TF_API void TfErrorTransport::_PostImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-760693"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/errorTransport.h, строка 71 · function

```
void swap(TfErrorTransport & l,TfErrorTransport & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает l.swap(r)
```

<a id="sym-760694"></a>

## TfSkipCallerFrames::TfSkipCallerFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 30 · function

```
TfSkipCallerFrames::TfSkipCallerFrames(int n=0)
```

AST · строки 30–30

```
30 Инициализирует — : numToSkip(n)
30 Пустое тело функции.
```

<a id="sym-760695"></a>

## TfBaseException::~TfBaseException

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 50 · prototype

```
TF_API TfBaseException::~TfBaseException()
```

Реализация для этой записи пока не установлена.

<a id="sym-760696"></a>

## TfBaseException::TfBaseException

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 55 · prototype

```
TF_API TfBaseException::TfBaseException(std::string const & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-760697"></a>

## TfBaseException::GetThrowContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 60 · function

```
TfCallContext const & TfBaseException::GetThrowContext() const
```

Границы Ctags · строки 60–62

```
61 Возвращает _callContext
```

<a id="sym-760698"></a>

## TfBaseException::GetThrowStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 66 · function

```
std::vector<uintptr_t> const & TfBaseException::GetThrowStack() const
```

Границы Ctags · строки 66–68

```
67 Возвращает _throwStack
```

<a id="sym-760699"></a>

## TfBaseException::MoveThrowStackTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 72 · function

```
void TfBaseException::MoveThrowStackTo(std::vector<uintptr_t> & out)
```

AST · строки 72–75

```
73 Записывает в out значение std::move(_throwStack)
74 Вызывает _throwStack.clear()
```

<a id="sym-760700"></a>

## TfBaseException::what

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 80 · prototype

```
TF_API const char * TfBaseException::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-760701"></a>

## TfBaseException::_ThrowImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 91 · prototype

```
TF_API void TfBaseException::_ThrowImpl(TfCallContext const & cc,TfBaseException & exc,TfFunctionRef<void ()> thrower,int skipNCallerFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-760702"></a>

## Tf_Throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 104 · function

```
void Tf_Throw(TfCallContext const & cc,TfSkipCallerFrames skipFrames,Args &&...args)
```

AST · строки 104–110

```
107 Объявляет — Exception exc(std::forward<Args>(args)...);
108 Объявляет — auto thrower = [&exc]() { throw std::move(exc); };
109 Вызывает TfBaseException::_ThrowImpl(cc, exc, thrower, skipFrames.numToSkip)
```

<a id="sym-760703"></a>

## Tf_Throw::__anon7fce3f360102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 108 · function

```
Tf_Throw::__anon7fce3f360102()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&exc]
108 Выбрасывает исключение — throw std::move(exc);
```

<a id="sym-760704"></a>

## Tf_Throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/exception.h, строка 114 · function

```
void Tf_Throw(TfCallContext const & cc,Args &&...args)
```

AST · строки 114–116

```
115 Вызывает Tf_Throw<Exception>(cc, TfSkipCallerFrames(), std::forward<Args>(args)...)
```

<a id="sym-760705"></a>

## Tf_ExpiryNotifier::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/expiryNotifier.h, строка 41 · prototype

```
TF_API void Tf_ExpiryNotifier::Invoke(void const * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-760706"></a>

## Tf_ExpiryNotifier::SetNotifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/expiryNotifier.h, строка 42 · prototype

```
TF_API void Tf_ExpiryNotifier::SetNotifier(void (* func)(void const *))
```

Реализация для этой записи пока не установлена.

<a id="sym-760707"></a>

## Tf_ExpiryNotifier::Invoke2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/expiryNotifier.h, строка 44 · prototype

```
TF_API void Tf_ExpiryNotifier::Invoke2(void const * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-760708"></a>

## Tf_ExpiryNotifier::SetNotifier2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/expiryNotifier.h, строка 45 · prototype

```
TF_API void Tf_ExpiryNotifier::SetNotifier2(void (* func)(void const *))
```

Реализация для этой записи пока не установлена.

<a id="sym-760709"></a>

## TfFastCompression::GetMaxInputSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fastCompression.h, строка 27 · prototype

```
TF_API size_t TfFastCompression::GetMaxInputSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-760710"></a>

## TfFastCompression::GetCompressedBufferSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fastCompression.h, строка 33 · prototype

```
TF_API size_t TfFastCompression::GetCompressedBufferSize(size_t inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-760711"></a>

## TfFastCompression::CompressToBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fastCompression.h, строка 41 · prototype

```
TF_API size_t TfFastCompression::CompressToBuffer(char const * input,char * compressed,size_t inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-760712"></a>

## TfFastCompression::DecompressFromBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fastCompression.h, строка 47 · prototype

```
TF_API size_t TfFastCompression::DecompressFromBuffer(char const * compressed,char * output,size_t compressedSize,size_t maxOutputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-760713"></a>

## TfPathExists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 34 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API bool TfPathExists(std::string const & path,bool resolveSymlinks=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760714"></a>

## TfIsDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 47 · prototype

```
TF_API bool TfIsDir(std::string const & path,bool resolveSymlinks=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760715"></a>

## TfIsFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 60 · prototype

```
TF_API bool TfIsFile(std::string const & path,bool resolveSymlinks=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760716"></a>

## TfIsLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 70 · prototype

```
TF_API bool TfIsLink(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-760717"></a>

## TfIsWritable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 80 · prototype

```
TF_API bool TfIsWritable(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-760718"></a>

## TfIsDirEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 84 · prototype

```
TF_API bool TfIsDirEmpty(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-760719"></a>

## TfSymlink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 88 · prototype

```
TF_API bool TfSymlink(std::string const & src,std::string const & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-760720"></a>

## TfDeleteFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 92 · prototype

```
TF_API bool TfDeleteFile(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-760721"></a>

## TfMakeDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 101 · prototype

```
TF_API bool TfMakeDir(std::string const & path,int mode=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-760722"></a>

## TfMakeDirs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 111 · prototype

```
TF_API bool TfMakeDirs(std::string const & path,int mode=-1,bool existOk=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760723"></a>

## TfWalkIgnoreErrorHandler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 143 · prototype

```
TF_API void TfWalkIgnoreErrorHandler(std::string const & path,std::string const & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-760724"></a>

## TfWalkDirs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 184 · prototype

```
TF_API void TfWalkDirs(std::string const & top,TfWalkFunction fn,bool topDown=true,TfWalkErrorHandler onError=0,bool followLinks=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760725"></a>

## TfRmTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 198 · prototype

```
TF_API void TfRmTree(std::string const & path,TfWalkErrorHandler onError=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-760726"></a>

## TfListDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 207 · prototype

```
TF_API std::vector<std::string> TfListDir(std::string const & path,bool recursive=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-760727"></a>

## TfReadDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 222 · prototype

```
TF_API bool TfReadDir(std::string const & dirPath,std::vector<std::string> * dirnames,std::vector<std::string> * filenames,std::vector<std::string> * symlinknames,std::string * errMsg=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-760728"></a>

## TfTouchFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/fileUtils.h, строка 236 · prototype

```
TF_API bool TfTouchFile(std::string const & fileName,bool create=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-760729"></a>

## TfFunctionRef::TfFunctionRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 95 · function

```
TfFunctionRef::TfFunctionRef(Fn & fn)
```

AST · строки 95–97

```
96 Инициализирует — : _fn(static_cast<void const *>(std::addressof(fn))) , _invoke(_InvokeFn<Fn>)
97 Пустое тело функции.
```

<a id="sym-760730"></a>

## TfFunctionRef::TfFunctionRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 101 · prototype

```
TfFunctionRef::TfFunctionRef(TfFunctionRef const & rhs)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760731"></a>

## TfFunctionRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 106 · prototype

```
TfFunctionRef & TfFunctionRef::operator =(TfFunctionRef const & rhs)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-760732"></a>

## TfFunctionRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 112 · function

```
std::enable_if_t<!_IsFunctionRef<Fn>::value,TfFunctionRef &> TfFunctionRef::operator =(Fn & fn)
```

AST · строки 112–115

```
113 Записывает в *this значение TfFunctionRef(fn)
114 Возвращает *this
```

<a id="sym-760733"></a>

## TfFunctionRef::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 119 · function

```
void TfFunctionRef::swap(TfFunctionRef & other)
```

AST · строки 119–122

```
120 Вызывает std::swap(_fn, other._fn)
121 Вызывает std::swap(_invoke, other._invoke)
```

<a id="sym-760734"></a>

## TfFunctionRef::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 125 · function

```
Ret TfFunctionRef::operator ()(Args...args) const
```

AST · строки 125–127

```
126 Возвращает _invoke(_fn, std::forward<Args>(args)...)
```

<a id="sym-760735"></a>

## TfFunctionRef::_InvokeFn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 131 · function

```
Ret TfFunctionRef::_InvokeFn(void const * fn,Args...args)
```

AST · строки 131–135

```
132 Операция — using FnPtr = typename std::add_pointer< typename std::add_const<Fn>::type>::type;
134 Возвращает (*static_cast<FnPtr>(fn))(std::forward<Args>(args)...)
```

<a id="sym-760736"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/functionRef.h, строка 144 · function

```
void swap(TfFunctionRef<Sig> & lhs,TfFunctionRef<Sig> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает lhs.swap(rhs)
```

<a id="sym-760737"></a>

## TfGetenv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/getenv.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API std::string TfGetenv(const std::string & envName,const std::string & defaultValue="")
```

Реализация для этой записи пока не установлена.

<a id="sym-760738"></a>

## TfGetenvInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/getenv.h, строка 41 · prototype

```
TF_API int TfGetenvInt(const std::string & envName,int defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-760739"></a>

## TfGetenvBool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/getenv.h, строка 51 · prototype

```
TF_API bool TfGetenvBool(const std::string &,bool defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-760740"></a>

## TfGetenvDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/getenv.h, строка 62 · prototype

```
TF_API double TfGetenvDouble(const std::string & envName,double defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-760741"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 33 · function

```
PXR_NAMESPACE_OPEN_SCOPE std::enable_if_t<std::is_integral<T>::value> TfHashAppend(HashState & h,T integral)
```

Передаёт управление h.Append с аргументами integral. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает h.Append(integral)
```

<a id="sym-760742"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 49 · function

```
std::enable_if_t<std::is_enum<Enum>::value> TfHashAppend(HashState & h,Enum e)
```

AST · строки 49–52

```
51 Вызывает h.Append(static_cast<std::underlying_type_t<Enum>>(e))
```

<a id="sym-760743"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 57 · function

```
std::enable_if_t<std::is_floating_point<T>::value> TfHashAppend(HashState & h,T fp)
```

AST · строки 57–66

```
61 Объявляет — typename Tf_SizedUnsignedInt<sizeof(T)>::type intbuf = 0;
62 Если (fp != static_cast<T>(0))
63   Вызывает memcpy(&intbuf, &fp, sizeof(T))
65 Вызывает h.Append(intbuf)
```

<a id="sym-760744"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 71 · function

```
void TfHashAppend(HashState & h,std::pair<T,U> const & p)
```

AST · строки 71–75

```
73 Вызывает h.Append(p.first)
74 Вызывает h.Append(p.second)
```

<a id="sym-760745"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 80 · function

```
void TfHashAppend(HashState & h,std::tuple<T...> const & t)
```

AST · строки 80–86

```
85 Вызывает std::apply([&h](auto const&... v) { h.Append(v...); }, t)
```

<a id="sym-760746"></a>

## TfHashAppend::__anon6f1ee64b0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 85 · function

```
TfHashAppend::__anon6f1ee64b0102(auto const&... v)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&h]
85 Вызывает h.Append(v...)
```

<a id="sym-760747"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 91 · function

```
void TfHashAppend(HashState & h,std::vector<T> const & vec)
```

AST · строки 91–97

```
93 Операция — static_assert(!std::is_same_v<std::remove_cv_t<T>, bool>, "Unexpected usage of vector of 'bool'." "Expected explicit overload.");
96 Вызывает h.AppendContiguous(vec.data(), vec.size())
```

<a id="sym-760748"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 102 · function

```
void TfHashAppend(HashState & h,std::vector<bool> const & vec)
```

AST · строки 102–105

```
104 Вызывает h.Append(std::hash<std::vector<bool>>{}(vec))
```

<a id="sym-760749"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 112 · function

```
void TfHashAppend(HashState & h,std::set<T,Compare> const & elements)
```

AST · строки 112–115

```
114 Вызывает h.AppendRange(std::begin(elements), std::end(elements))
```

<a id="sym-760750"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 122 · function

```
void TfHashAppend(HashState & h,std::map<Key,Value,Compare> const & elements)
```

AST · строки 122–125

```
124 Вызывает h.AppendRange(std::begin(elements), std::end(elements))
```

<a id="sym-760751"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 130 · function

```
void TfHashAppend(HashState & h,const std::string & s)
```

AST · строки 130–133

```
132 Возвращает h.AppendContiguous(s.c_str(), s.length())
```

<a id="sym-760752"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 139 · function

```
void TfHashAppend(HashState & h,const T * ptr)
```

AST · строки 139–141

```
140 Возвращает h.Append(reinterpret_cast<uintptr_t>(ptr))
```

<a id="sym-760753"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 150 · prototype

```
void TfHashAppend(HashState & h,char const * ptr)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-760754"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 152 · prototype

```
void TfHashAppend(HashState & h,char * ptr)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-760755"></a>

## TfCStrHashWrapper::TfCStrHashWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 158 · function

```
TfCStrHashWrapper::TfCStrHashWrapper(char const * cstr)
```

AST · строки 158–158

```
158 Инициализирует — : cstr(cstr)
158 Пустое тело функции.
```

<a id="sym-760756"></a>

## TfHashAsCStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 170 · function

```
TfCStrHashWrapper TfHashAsCStr(char const * cstr)
```

Возвращает результат TfCStrHashWrapper с аргументами cstr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает TfCStrHashWrapper(cstr)
```

<a id="sym-760757"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 176 · function

```
void TfHashAppend(HashState & h,TfCStrHashWrapper hcstr)
```

AST · строки 176–179

```
178 Возвращает h.AppendContiguous(hcstr.cstr, std::strlen(hcstr.cstr))
```

<a id="sym-760758"></a>

## Tf_HashImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 189 · function

```
decltype(std::hash<typename std::decay<T>::type> ()(std::forward<T> (obj)),void ()) Tf_HashImpl(HashState & h,T && obj,long)
```

Границы Ctags · строки 189–195

```
193 Вызывает TfHashAppend( h, std::hash<typename std::decay<T>::type>()(std::forward<T>(obj)))
```

<a id="sym-760759"></a>

## Tf_HashImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 199 · function

```
decltype(hash_value (std::forward<T> (obj)),void ()) Tf_HashImpl(HashState & h,T && obj,...)
```

AST · строки 199–203

```
202 Вызывает TfHashAppend(h, hash_value(std::forward<T>(obj)))
```

<a id="sym-760760"></a>

## Tf_HashImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 207 · function

```
decltype(TfHashAppend (h,std::forward<T> (obj)),void ()) Tf_HashImpl(HashState & h,T && obj,int)
```

AST · строки 207–211

```
210 Вызывает TfHashAppend(h, std::forward<T>(obj))
```

<a id="sym-760761"></a>

## Tf_HashStateAPI::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 221 · function

```
void Tf_HashStateAPI::Append(Args &&...args)
```

AST · строки 221–223

```
222 Вызывает _AppendImpl(std::forward<Args>(args)...)
```

<a id="sym-760762"></a>

## Tf_HashStateAPI::AppendContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 227 · function

```
void Tf_HashStateAPI::AppendContiguous(T const * elems,size_t numElems)
```

AST · строки 227–229

```
228 Вызывает this->_AsDerived()._AppendContiguous(elems, numElems)
```

<a id="sym-760763"></a>

## Tf_HashStateAPI::AppendRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 233 · function

```
void Tf_HashStateAPI::AppendRange(Iter f,Iter l)
```

AST · строки 233–235

```
234 Вызывает this->_AsDerived()._AppendRange(f, l)
```

<a id="sym-760764"></a>

## Tf_HashStateAPI::GetCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 238 · function

```
size_t Tf_HashStateAPI::GetCode() const
```

AST · строки 238–240

```
239 Возвращает this->_AsDerived()._GetCode()
```

<a id="sym-760765"></a>

## Tf_HashStateAPI::_AppendImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 244 · function

```
void Tf_HashStateAPI::_AppendImpl(T && obj,Args &&...rest)
```

AST · строки 244–247

```
245 Вызывает this->_AsDerived()._Append(std::forward<T>(obj))
246 Вызывает _AppendImpl(std::forward<Args>(rest)...)
```

<a id="sym-760766"></a>

## Tf_HashStateAPI::_AppendImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 248 · function

```
void Tf_HashStateAPI::_AppendImpl() const
```

AST · строки 248–250

```
248 Пустое тело функции.
```

<a id="sym-760767"></a>

## Tf_HashStateAPI::_AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 252 · function

```
Derived & Tf_HashStateAPI::_AsDerived()
```

Границы Ctags · строки 252–254

```
253 Возвращает *static_cast<Derived *>(this)
```

<a id="sym-760768"></a>

## Tf_HashStateAPI::_AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 256 · function

```
Derived const & Tf_HashStateAPI::_AsDerived() const
```

Границы Ctags · строки 256–258

```
257 Возвращает *static_cast<Derived const *>(this)
```

<a id="sym-760769"></a>

## Tf_HashState::_Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 270 · function

```
std::enable_if_t<!std::is_integral<std::decay_t<T>>::value> Tf_HashState::_Append(T && obj)
```

AST · строки 270–272

```
271 Вызывает Tf_HashImpl(*this, std::forward<T>(obj), 0)
```

<a id="sym-760770"></a>

## Tf_HashState::_Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 277 · function

```
std::enable_if_t<std::is_integral<T>::value> Tf_HashState::_Append(T i)
```

AST · строки 277–285

```
278 Если (!_didOne)
279   Записывает в _state значение i
280   Записывает в _didOne значение true
282 Иначе
283   Записывает в _state значение _Combine(_state, i)
```

<a id="sym-760771"></a>

## Tf_HashState::_AppendContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 290 · function

```
std::enable_if_t<std::is_integral<T>::value> Tf_HashState::_AppendContiguous(T const * elems,size_t numElems)
```

AST · строки 290–293

```
291 Вызывает _AppendBytes(reinterpret_cast<char const *>(elems), numElems * sizeof(T))
```

<a id="sym-760772"></a>

## Tf_HashState::_AppendContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 298 · function

```
std::enable_if_t<!std::is_integral<T>::value> Tf_HashState::_AppendContiguous(T const * elems,size_t numElems)
```

AST · строки 298–302

```
299 Цикл с условием — while (numElems--)
300   Вызывает Append(*elems++)
```

<a id="sym-760773"></a>

## Tf_HashState::_AppendRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 306 · function

```
void Tf_HashState::_AppendRange(Iter f,Iter l)
```

AST · строки 306–310

```
307 Цикл с условием — while (f != l)
308   Вызывает _Append(*f++)
```

<a id="sym-760774"></a>

## Tf_HashState::_AppendBytes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 313 · prototype

```
TF_API void Tf_HashState::_AppendBytes(char const * bytes,size_t numBytes)
```

Комментарий исходника

```
Append a number of bytes to the hash state.
```

<a id="sym-760775"></a>

## Tf_HashState::_GetCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 316 · function

```
size_t Tf_HashState::_GetCode() const
```

Возвращает результат _SwapByteOrder с аргументами _state * 11400714819323198549ULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–325

```
324 Возвращает _SwapByteOrder(_state * 11400714819323198549ULL)
```

<a id="sym-760776"></a>

## Tf_HashState::_SwapByteOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 329 · function

```
uint64_t Tf_HashState::_SwapByteOrder(uint64_t val) const
```

AST · строки 329–340

```
330 Записывает в val значение ((val & 0xFF00000000000000u) >> 56u) | ((val & 0x00FF000000000000u) >> 40u) | ((val & 0x0000FF0000000000u) >> 24u) | ((val & 0x000000FF00000000u) >> 8u) | ((val & 0x00000000FF000000u) << 8u) | ((val & 0x0000000000FF0000u) << 24u) | ((val & 0x000000000000FF00u) << 40u) | ((val & 0x00000000000000FFu) << 56u)
339 Возвращает val
```

<a id="sym-760777"></a>

## Tf_HashState::_Combine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 342 · function

```
size_t Tf_HashState::_Combine(size_t x,size_t y) const
```

AST · строки 342–375

```
373 Обновляет x операцией += с y
374 Возвращает y + x * (x + 1) / 2
```

<a id="sym-760778"></a>

## TfHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 477 · function

```
decltype(Tf_HashImpl (std::declval<Tf_HashState &> (),std::forward<T> (obj),0),size_t ()) TfHash::operator ()(T && obj) const
```

Границы Ctags · строки 477–483

```
480 Объявляет — Tf_HashState h;
481 Вызывает Tf_HashImpl(h, std::forward<T>(obj), 0)
482 Возвращает h.GetCode()
```

<a id="sym-760779"></a>

## TfHash::Combine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 487 · function

```
size_t TfHash::Combine(Args &&...args)
```

AST · строки 487–491

```
488 Объявляет — Tf_HashState h;
489 Вызывает _CombineImpl(h, std::forward<Args>(args)...)
490 Возвращает h.GetCode()
```

<a id="sym-760780"></a>

## TfHash::_CombineImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 495 · function

```
void TfHash::_CombineImpl(HashState & h,T && obj,Args &&...rest)
```

AST · строки 495–498

```
496 Вызывает Tf_HashImpl(h, std::forward<T>(obj), 0)
497 Вызывает _CombineImpl(h, std::forward<Args>(rest)...)
```

<a id="sym-760781"></a>

## TfHash::_CombineImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 501 · function

```
void TfHash::_CombineImpl(HashState & h)
```

AST · строки 501–503

```
501 Пустое тело функции.
```

<a id="sym-760782"></a>

## TfHashCharPtr::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 508 · prototype

```
size_t TfHashCharPtr::operator ()(const char * ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760783"></a>

## TfHashCString::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 513 · prototype

```
size_t TfHashCString::operator ()(const char * ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760784"></a>

## TfEqualCString::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hash.h, строка 518 · prototype

```
bool TfEqualCString::operator ()(const char * lhs,const char * rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-760785"></a>

## TfHashMap::TfHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 54 · function

```
TfHashMap::TfHashMap()
```

AST · строки 54–54

```
54 Инициализирует — : _Base()
54 Пустое тело функции.
```

<a id="sym-760786"></a>

## TfHashMap::TfHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 56 · function

```
TfHashMap::TfHashMap(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 56–59

```
58 Инициализирует — : _Base(n, hf, eql, alloc)
59 Пустое тело функции.
```

<a id="sym-760787"></a>

## TfHashMap::TfHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 61 · function

```
TfHashMap::TfHashMap(const allocator_type & alloc)
```

AST · строки 61–62

```
61 Инициализирует — : _Base(0, hasher(), key_equal(), alloc)
62 Пустое тело функции.
```

<a id="sym-760788"></a>

## TfHashMap::TfHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 64 · function

```
TfHashMap::TfHashMap(InputIterator first,InputIterator last,size_type n=0,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 64–68

```
67 Инициализирует — : _Base(first, last, n, hf, eql, alloc)
68 Пустое тело функции.
```

<a id="sym-760789"></a>

## TfHashMap::TfHashMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 69 · function

```
TfHashMap::TfHashMap(const TfHashMap & other)
```

AST · строки 69–69

```
69 Инициализирует — : _Base(other)
69 Пустое тело функции.
```

<a id="sym-760790"></a>

## TfHashMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 71 · function

```
TfHashMap & TfHashMap::operator =(const TfHashMap & rhs)
```

Границы Ctags · строки 71–74

```
72 Вызывает _Base::operator=(rhs)
73 Возвращает *this
```

<a id="sym-760791"></a>

## TfHashMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 76 · function

```
iterator TfHashMap::begin()
```

Возвращает результат _Base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает _Base::begin()
```

<a id="sym-760792"></a>

## TfHashMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 77 · function

```
const_iterator TfHashMap::begin() const
```

AST · строки 77–77

```
77 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760793"></a>

## TfHashMap::bucket_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 80 · function

```
size_type TfHashMap::bucket_size(size_type n) const
```

Возвращает результат _Base::elems_in_bucket с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает _Base::elems_in_bucket(n)
```

<a id="sym-760794"></a>

## TfHashMap::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 81 · function

```
const_iterator TfHashMap::cbegin() const
```

AST · строки 81–81

```
81 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760795"></a>

## TfHashMap::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 82 · function

```
const_iterator TfHashMap::cend() const
```

AST · строки 82–82

```
82 Возвращает const_iterator(_Base::end())
```

<a id="sym-760796"></a>

## TfHashMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 86 · function

```
iterator TfHashMap::end()
```

Возвращает результат _Base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает _Base::end()
```

<a id="sym-760797"></a>

## TfHashMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 87 · function

```
const_iterator TfHashMap::end() const
```

AST · строки 87–87

```
87 Возвращает const_iterator(_Base::end())
```

<a id="sym-760798"></a>

## TfHashMap::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 88 · function

```
std::pair<iterator,iterator> TfHashMap::equal_range(const key_type & key)
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает _Base::equal_range(key)
```

<a id="sym-760799"></a>

## TfHashMap::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 91 · function

```
std::pair<const_iterator,const_iterator> TfHashMap::equal_range(const key_type & key) const
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает _Base::equal_range(key)
```

<a id="sym-760800"></a>

## TfHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 94 · function

```
size_type TfHashMap::erase(const key_type & key)
```

Возвращает результат _Base::erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает _Base::erase(key)
```

<a id="sym-760801"></a>

## TfHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 95 · function

```
void TfHashMap::erase(const_iterator position)
```

AST · строки 95–97

```
96 Вызывает _Base::erase(_MakeIterator(position))
```

<a id="sym-760802"></a>

## TfHashMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 98 · function

```
void TfHashMap::erase(const_iterator first,const_iterator last)
```

AST · строки 98–100

```
99 Вызывает _Base::erase(_MakeIterator(first), _MakeIterator(last))
```

<a id="sym-760803"></a>

## TfHashMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 101 · function

```
iterator TfHashMap::find(const key_type & key)
```

Возвращает результат _Base::find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает _Base::find(key)
```

<a id="sym-760804"></a>

## TfHashMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 102 · function

```
const_iterator TfHashMap::find(const key_type & key) const
```

AST · строки 102–104

```
103 Возвращает const_iterator(_Base::find(key))
```

<a id="sym-760805"></a>

## TfHashMap::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 106 · function

```
hasher TfHashMap::hash_function() const
```

Возвращает результат _Base::hash_funct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает _Base::hash_funct()
```

<a id="sym-760806"></a>

## TfHashMap::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 108 · function

```
iterator TfHashMap::insert(const_iterator,const value_type & v)
```

AST · строки 108–110

```
109 Возвращает insert(v).first
```

<a id="sym-760807"></a>

## TfHashMap::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 112 · function

```
float TfHashMap::load_factor() const
```

AST · строки 112–114

```
113 Возвращает static_cast<float>(static_cast<double>(size()) / bucket_count())
```

<a id="sym-760808"></a>

## TfHashMap::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 116 · function

```
float TfHashMap::max_load_factor() const
```

AST · строки 116–116

```
116 Возвращает 1.0
```

<a id="sym-760809"></a>

## TfHashMap::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 119 · function

```
void TfHashMap::rehash(size_type n)
```

AST · строки 119–119

```
119 Вызывает _Base::resize(__gnu_cxx::__stl_next_prime(n))
```

<a id="sym-760810"></a>

## TfHashMap::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 120 · function

```
void TfHashMap::reserve(size_type n)
```

Передаёт управление _Base::resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает _Base::resize(n)
```

<a id="sym-760811"></a>

## TfHashMap::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 122 · function

```
void TfHashMap::swap(TfHashMap & other)
```

Передаёт управление _Base::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает _Base::swap(other)
```

<a id="sym-760812"></a>

## TfHashMap::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 123 · function

```
mapped_type & TfHashMap::operator [](const key_type & k)
```

Границы Ctags · строки 123–123

```
123 Возвращает _Base::operator[](k)
```

<a id="sym-760813"></a>

## TfHashMap::_MakeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 133 · function

```
const iterator & TfHashMap::_MakeIterator(const const_iterator & i)
```

Границы Ctags · строки 133–135

```
134 Возвращает reinterpret_cast<const iterator&>(i)
```

<a id="sym-760814"></a>

## TfHashMultiMap::TfHashMultiMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 161 · function

```
TfHashMultiMap::TfHashMultiMap()
```

AST · строки 161–161

```
161 Инициализирует — : _Base()
161 Пустое тело функции.
```

<a id="sym-760815"></a>

## TfHashMultiMap::TfHashMultiMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 163 · function

```
TfHashMultiMap::TfHashMultiMap(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 163–166

```
165 Инициализирует — : _Base(n, hf, eql, alloc)
166 Пустое тело функции.
```

<a id="sym-760816"></a>

## TfHashMultiMap::TfHashMultiMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 168 · function

```
TfHashMultiMap::TfHashMultiMap(const allocator_type & alloc)
```

AST · строки 168–169

```
168 Инициализирует — : _Base(0, hasher(), key_equal(), alloc)
169 Пустое тело функции.
```

<a id="sym-760817"></a>

## TfHashMultiMap::TfHashMultiMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 171 · function

```
TfHashMultiMap::TfHashMultiMap(InputIterator first,InputIterator last,size_type n=0,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 171–175

```
174 Инициализирует — : _Base(first, last, n, hf, eql, alloc)
175 Пустое тело функции.
```

<a id="sym-760818"></a>

## TfHashMultiMap::TfHashMultiMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 176 · function

```
TfHashMultiMap::TfHashMultiMap(const TfHashMultiMap & other)
```

AST · строки 176–176

```
176 Инициализирует — : _Base(other)
176 Пустое тело функции.
```

<a id="sym-760819"></a>

## TfHashMultiMap::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 178 · function

```
TfHashMultiMap & TfHashMultiMap::operator =(const TfHashMultiMap & rhs)
```

Границы Ctags · строки 178–181

```
179 Вызывает _Base::operator=(rhs)
180 Возвращает *this
```

<a id="sym-760820"></a>

## TfHashMultiMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 183 · function

```
iterator TfHashMultiMap::begin()
```

Возвращает результат _Base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает _Base::begin()
```

<a id="sym-760821"></a>

## TfHashMultiMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 184 · function

```
const_iterator TfHashMultiMap::begin() const
```

AST · строки 184–184

```
184 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760822"></a>

## TfHashMultiMap::bucket_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 187 · function

```
size_type TfHashMultiMap::bucket_size(size_type n) const
```

Возвращает результат _Base::elems_in_bucket с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает _Base::elems_in_bucket(n)
```

<a id="sym-760823"></a>

## TfHashMultiMap::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 188 · function

```
const_iterator TfHashMultiMap::cbegin() const
```

AST · строки 188–188

```
188 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760824"></a>

## TfHashMultiMap::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 189 · function

```
const_iterator TfHashMultiMap::cend() const
```

AST · строки 189–189

```
189 Возвращает const_iterator(_Base::end())
```

<a id="sym-760825"></a>

## TfHashMultiMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 193 · function

```
iterator TfHashMultiMap::end()
```

Возвращает результат _Base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает _Base::end()
```

<a id="sym-760826"></a>

## TfHashMultiMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 194 · function

```
const_iterator TfHashMultiMap::end() const
```

AST · строки 194–194

```
194 Возвращает const_iterator(_Base::end())
```

<a id="sym-760827"></a>

## TfHashMultiMap::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 195 · function

```
std::pair<iterator,iterator> TfHashMultiMap::equal_range(const key_type & key)
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает _Base::equal_range(key)
```

<a id="sym-760828"></a>

## TfHashMultiMap::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 198 · function

```
std::pair<const_iterator,const_iterator> TfHashMultiMap::equal_range(const key_type & key) const
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает _Base::equal_range(key)
```

<a id="sym-760829"></a>

## TfHashMultiMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 201 · function

```
size_type TfHashMultiMap::erase(const key_type & key)
```

Возвращает результат _Base::erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает _Base::erase(key)
```

<a id="sym-760830"></a>

## TfHashMultiMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 202 · function

```
void TfHashMultiMap::erase(const_iterator position)
```

AST · строки 202–204

```
203 Вызывает _Base::erase(_MakeIterator(position))
```

<a id="sym-760831"></a>

## TfHashMultiMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 205 · function

```
void TfHashMultiMap::erase(const_iterator first,const_iterator last)
```

AST · строки 205–207

```
206 Вызывает _Base::erase(_MakeIterator(first), _MakeIterator(last))
```

<a id="sym-760832"></a>

## TfHashMultiMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 208 · function

```
iterator TfHashMultiMap::find(const key_type & key)
```

Возвращает результат _Base::find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает _Base::find(key)
```

<a id="sym-760833"></a>

## TfHashMultiMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 209 · function

```
const_iterator TfHashMultiMap::find(const key_type & key) const
```

AST · строки 209–211

```
210 Возвращает const_iterator(_Base::find(key))
```

<a id="sym-760834"></a>

## TfHashMultiMap::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 213 · function

```
hasher TfHashMultiMap::hash_function() const
```

Возвращает результат _Base::hash_funct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает _Base::hash_funct()
```

<a id="sym-760835"></a>

## TfHashMultiMap::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 215 · function

```
iterator TfHashMultiMap::insert(const_iterator,const value_type & v)
```

AST · строки 215–217

```
216 Возвращает insert(v).first
```

<a id="sym-760836"></a>

## TfHashMultiMap::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 219 · function

```
float TfHashMultiMap::load_factor() const
```

AST · строки 219–221

```
220 Возвращает static_cast<float>(static_cast<double>(size()) / bucket_count())
```

<a id="sym-760837"></a>

## TfHashMultiMap::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 223 · function

```
float TfHashMultiMap::max_load_factor() const
```

AST · строки 223–223

```
223 Возвращает 1.0
```

<a id="sym-760838"></a>

## TfHashMultiMap::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 226 · function

```
void TfHashMultiMap::rehash(size_type n)
```

AST · строки 226–226

```
226 Вызывает _Base::resize(__gnu_cxx::__stl_next_prime(n))
```

<a id="sym-760839"></a>

## TfHashMultiMap::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 227 · function

```
void TfHashMultiMap::reserve(size_type n)
```

Передаёт управление _Base::resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 227–227

```
227 Вызывает _Base::resize(n)
```

<a id="sym-760840"></a>

## TfHashMultiMap::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 229 · function

```
void TfHashMultiMap::swap(TfHashMultiMap & other)
```

Передаёт управление _Base::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает _Base::swap(other)
```

<a id="sym-760841"></a>

## TfHashMultiMap::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 230 · function

```
mapped_type & TfHashMultiMap::operator [](const key_type & k)
```

Границы Ctags · строки 230–230

```
230 Возвращает _Base::operator[](k)
```

<a id="sym-760842"></a>

## TfHashMultiMap::_MakeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 240 · function

```
const iterator & TfHashMultiMap::_MakeIterator(const const_iterator & i)
```

Границы Ctags · строки 240–242

```
241 Возвращает reinterpret_cast<const iterator&>(i)
```

<a id="sym-760843"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 437 · function

```
void swap(TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 437–441

```
440 Вызывает lhs.swap(rhs)
```

<a id="sym-760844"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 445 · function

```
bool operator ==(const TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,const TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 445–450

```
448 Операция — typedef typename TfHashMap<Key, Mapped, HashFn, EqualKey, Alloc>::_Base _Base;
449 Возвращает static_cast<const _Base&>(lhs) == static_cast<const _Base&>(rhs)
```

<a id="sym-760845"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 454 · function

```
bool operator !=(const TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,const TfHashMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 454–458

```
457 Возвращает !(lhs == rhs)
```

<a id="sym-760846"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 462 · function

```
void swap(TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 462–466

```
465 Вызывает lhs.swap(rhs)
```

<a id="sym-760847"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 470 · function

```
bool operator ==(const TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,const TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 470–475

```
473 Операция — typedef typename TfHashMultiMap<Key, Mapped, HashFn, EqualKey, Alloc>::_Base _Base;
474 Возвращает static_cast<const _Base&>(lhs) == static_cast<const _Base&>(rhs)
```

<a id="sym-760848"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashmap.h, строка 479 · function

```
bool operator !=(const TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & lhs,const TfHashMultiMap<Key,Mapped,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 479–483

```
482 Возвращает !(lhs == rhs)
```

<a id="sym-760849"></a>

## TfHashSet::TfHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 53 · function

```
TfHashSet::TfHashSet()
```

AST · строки 53–53

```
53 Инициализирует — : _Base()
53 Пустое тело функции.
```

<a id="sym-760850"></a>

## TfHashSet::TfHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 55 · function

```
TfHashSet::TfHashSet(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 55–58

```
57 Инициализирует — : _Base(n, hf, eql, alloc)
58 Пустое тело функции.
```

<a id="sym-760851"></a>

## TfHashSet::TfHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 60 · function

```
TfHashSet::TfHashSet(const allocator_type & alloc)
```

AST · строки 60–61

```
60 Инициализирует — : _Base(0, hasher(), key_equal(), alloc)
61 Пустое тело функции.
```

<a id="sym-760852"></a>

## TfHashSet::TfHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 63 · function

```
TfHashSet::TfHashSet(InputIterator first,InputIterator last,size_type n=0,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 63–67

```
66 Инициализирует — : _Base(first, last, n, hf, eql, alloc)
67 Пустое тело функции.
```

<a id="sym-760853"></a>

## TfHashSet::TfHashSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 68 · function

```
TfHashSet::TfHashSet(const TfHashSet & other)
```

AST · строки 68–68

```
68 Инициализирует — : _Base(other)
68 Пустое тело функции.
```

<a id="sym-760854"></a>

## TfHashSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 70 · function

```
TfHashSet & TfHashSet::operator =(const TfHashSet & rhs)
```

Границы Ctags · строки 70–73

```
71 Вызывает _Base::operator=(rhs)
72 Возвращает *this
```

<a id="sym-760855"></a>

## TfHashSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 75 · function

```
iterator TfHashSet::begin()
```

Возвращает результат _Base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает _Base::begin()
```

<a id="sym-760856"></a>

## TfHashSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 76 · function

```
const_iterator TfHashSet::begin() const
```

AST · строки 76–76

```
76 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760857"></a>

## TfHashSet::bucket_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 79 · function

```
size_type TfHashSet::bucket_size(size_type n) const
```

Возвращает результат _Base::elems_in_bucket с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает _Base::elems_in_bucket(n)
```

<a id="sym-760858"></a>

## TfHashSet::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 80 · function

```
const_iterator TfHashSet::cbegin() const
```

AST · строки 80–80

```
80 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760859"></a>

## TfHashSet::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 81 · function

```
const_iterator TfHashSet::cend() const
```

AST · строки 81–81

```
81 Возвращает const_iterator(_Base::end())
```

<a id="sym-760860"></a>

## TfHashSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 85 · function

```
iterator TfHashSet::end()
```

Возвращает результат _Base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает _Base::end()
```

<a id="sym-760861"></a>

## TfHashSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 86 · function

```
const_iterator TfHashSet::end() const
```

AST · строки 86–86

```
86 Возвращает const_iterator(_Base::end())
```

<a id="sym-760862"></a>

## TfHashSet::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 87 · function

```
std::pair<iterator,iterator> TfHashSet::equal_range(const key_type & key)
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает _Base::equal_range(key)
```

<a id="sym-760863"></a>

## TfHashSet::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 90 · function

```
std::pair<const_iterator,const_iterator> TfHashSet::equal_range(const key_type & key) const
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает _Base::equal_range(key)
```

<a id="sym-760864"></a>

## TfHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 93 · function

```
size_type TfHashSet::erase(const key_type & key)
```

Возвращает результат _Base::erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает _Base::erase(key)
```

<a id="sym-760865"></a>

## TfHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 94 · function

```
void TfHashSet::erase(const_iterator position)
```

AST · строки 94–96

```
95 Вызывает _Base::erase(_MakeIterator(position))
```

<a id="sym-760866"></a>

## TfHashSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 97 · function

```
void TfHashSet::erase(const_iterator first,const_iterator last)
```

AST · строки 97–99

```
98 Вызывает _Base::erase(_MakeIterator(first), _MakeIterator(last))
```

<a id="sym-760867"></a>

## TfHashSet::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 100 · function

```
iterator TfHashSet::find(const key_type & key)
```

Возвращает результат _Base::find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает _Base::find(key)
```

<a id="sym-760868"></a>

## TfHashSet::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 101 · function

```
const_iterator TfHashSet::find(const key_type & key) const
```

AST · строки 101–103

```
102 Возвращает const_iterator(_Base::find(key))
```

<a id="sym-760869"></a>

## TfHashSet::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 105 · function

```
hasher TfHashSet::hash_function() const
```

Возвращает результат _Base::hash_funct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает _Base::hash_funct()
```

<a id="sym-760870"></a>

## TfHashSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 107 · function

```
iterator TfHashSet::insert(const_iterator,const value_type & v)
```

AST · строки 107–109

```
108 Возвращает insert(v).first
```

<a id="sym-760871"></a>

## TfHashSet::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 111 · function

```
float TfHashSet::load_factor() const
```

AST · строки 111–113

```
112 Возвращает static_cast<float>(static_cast<double>(size()) / bucket_count())
```

<a id="sym-760872"></a>

## TfHashSet::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 115 · function

```
float TfHashSet::max_load_factor() const
```

AST · строки 115–115

```
115 Возвращает 1.0
```

<a id="sym-760873"></a>

## TfHashSet::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 118 · function

```
void TfHashSet::rehash(size_type n)
```

AST · строки 118–118

```
118 Вызывает _Base::resize(__gnu_cxx::__stl_next_prime(n))
```

<a id="sym-760874"></a>

## TfHashSet::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 119 · function

```
void TfHashSet::reserve(size_type n)
```

Передаёт управление _Base::resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает _Base::resize(n)
```

<a id="sym-760875"></a>

## TfHashSet::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 121 · function

```
void TfHashSet::swap(TfHashSet & other)
```

Передаёт управление _Base::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает _Base::swap(other)
```

<a id="sym-760876"></a>

## TfHashSet::_MakeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 131 · function

```
const iterator & TfHashSet::_MakeIterator(const const_iterator & i)
```

Границы Ctags · строки 131–133

```
132 Возвращает reinterpret_cast<const iterator&>(i)
```

<a id="sym-760877"></a>

## TfHashMultiSet::TfHashMultiSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 158 · function

```
TfHashMultiSet::TfHashMultiSet()
```

AST · строки 158–158

```
158 Инициализирует — : _Base()
158 Пустое тело функции.
```

<a id="sym-760878"></a>

## TfHashMultiSet::TfHashMultiSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 160 · function

```
TfHashMultiSet::TfHashMultiSet(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 160–163

```
162 Инициализирует — : _Base(n, hf, eql, alloc)
163 Пустое тело функции.
```

<a id="sym-760879"></a>

## TfHashMultiSet::TfHashMultiSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 165 · function

```
TfHashMultiSet::TfHashMultiSet(const allocator_type & alloc)
```

AST · строки 165–166

```
165 Инициализирует — : _Base(0, hasher(), key_equal(), alloc)
166 Пустое тело функции.
```

<a id="sym-760880"></a>

## TfHashMultiSet::TfHashMultiSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 168 · function

```
TfHashMultiSet::TfHashMultiSet(InputIterator first,InputIterator last,size_type n=0,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 168–172

```
171 Инициализирует — : _Base(first, last, n, hf, eql, alloc)
172 Пустое тело функции.
```

<a id="sym-760881"></a>

## TfHashMultiSet::TfHashMultiSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 173 · function

```
TfHashMultiSet::TfHashMultiSet(const TfHashMultiSet & other)
```

AST · строки 173–173

```
173 Инициализирует — : _Base(other)
173 Пустое тело функции.
```

<a id="sym-760882"></a>

## TfHashMultiSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 175 · function

```
TfHashMultiSet & TfHashMultiSet::operator =(const TfHashMultiSet & rhs)
```

Границы Ctags · строки 175–178

```
176 Вызывает _Base::operator=(rhs)
177 Возвращает *this
```

<a id="sym-760883"></a>

## TfHashMultiSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 180 · function

```
iterator TfHashMultiSet::begin()
```

Возвращает результат _Base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает _Base::begin()
```

<a id="sym-760884"></a>

## TfHashMultiSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 181 · function

```
const_iterator TfHashMultiSet::begin() const
```

AST · строки 181–181

```
181 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760885"></a>

## TfHashMultiSet::bucket_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 184 · function

```
size_type TfHashMultiSet::bucket_size(size_type n) const
```

Возвращает результат _Base::elems_in_bucket с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает _Base::elems_in_bucket(n)
```

<a id="sym-760886"></a>

## TfHashMultiSet::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 185 · function

```
const_iterator TfHashMultiSet::cbegin() const
```

AST · строки 185–185

```
185 Возвращает const_iterator(_Base::begin())
```

<a id="sym-760887"></a>

## TfHashMultiSet::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 186 · function

```
const_iterator TfHashMultiSet::cend() const
```

AST · строки 186–186

```
186 Возвращает const_iterator(_Base::end())
```

<a id="sym-760888"></a>

## TfHashMultiSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 190 · function

```
iterator TfHashMultiSet::end()
```

Возвращает результат _Base::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает _Base::end()
```

<a id="sym-760889"></a>

## TfHashMultiSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 191 · function

```
const_iterator TfHashMultiSet::end() const
```

AST · строки 191–191

```
191 Возвращает const_iterator(_Base::end())
```

<a id="sym-760890"></a>

## TfHashMultiSet::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 192 · function

```
std::pair<iterator,iterator> TfHashMultiSet::equal_range(const key_type & key)
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–194

```
193 Возвращает _Base::equal_range(key)
```

<a id="sym-760891"></a>

## TfHashMultiSet::equal_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 195 · function

```
std::pair<const_iterator,const_iterator> TfHashMultiSet::equal_range(const key_type & key) const
```

Возвращает результат _Base::equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает _Base::equal_range(key)
```

<a id="sym-760892"></a>

## TfHashMultiSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 198 · function

```
size_type TfHashMultiSet::erase(const key_type & key)
```

Возвращает результат _Base::erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает _Base::erase(key)
```

<a id="sym-760893"></a>

## TfHashMultiSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 199 · function

```
void TfHashMultiSet::erase(const_iterator position)
```

AST · строки 199–201

```
200 Вызывает _Base::erase(_MakeIterator(position))
```

<a id="sym-760894"></a>

## TfHashMultiSet::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 202 · function

```
void TfHashMultiSet::erase(const_iterator first,const_iterator last)
```

AST · строки 202–204

```
203 Вызывает _Base::erase(_MakeIterator(first), _MakeIterator(last))
```

<a id="sym-760895"></a>

## TfHashMultiSet::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 205 · function

```
iterator TfHashMultiSet::find(const key_type & key)
```

Возвращает результат _Base::find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает _Base::find(key)
```

<a id="sym-760896"></a>

## TfHashMultiSet::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 206 · function

```
const_iterator TfHashMultiSet::find(const key_type & key) const
```

AST · строки 206–208

```
207 Возвращает const_iterator(_Base::find(key))
```

<a id="sym-760897"></a>

## TfHashMultiSet::hash_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 210 · function

```
hasher TfHashMultiSet::hash_function() const
```

Возвращает результат _Base::hash_funct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает _Base::hash_funct()
```

<a id="sym-760898"></a>

## TfHashMultiSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 212 · function

```
iterator TfHashMultiSet::insert(const_iterator,const value_type & v)
```

AST · строки 212–214

```
213 Возвращает insert(v).first
```

<a id="sym-760899"></a>

## TfHashMultiSet::load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 216 · function

```
float TfHashMultiSet::load_factor() const
```

AST · строки 216–218

```
217 Возвращает static_cast<float>(static_cast<double>(size()) / bucket_count())
```

<a id="sym-760900"></a>

## TfHashMultiSet::max_load_factor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 220 · function

```
float TfHashMultiSet::max_load_factor() const
```

AST · строки 220–220

```
220 Возвращает 1.0
```

<a id="sym-760901"></a>

## TfHashMultiSet::rehash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 223 · function

```
void TfHashMultiSet::rehash(size_type n)
```

AST · строки 223–223

```
223 Вызывает _Base::resize(__gnu_cxx::__stl_next_prime(n))
```

<a id="sym-760902"></a>

## TfHashMultiSet::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 224 · function

```
void TfHashMultiSet::reserve(size_type n)
```

Передаёт управление _Base::resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает _Base::resize(n)
```

<a id="sym-760903"></a>

## TfHashMultiSet::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 226 · function

```
void TfHashMultiSet::swap(TfHashMultiSet & other)
```

Передаёт управление _Base::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает _Base::swap(other)
```

<a id="sym-760904"></a>

## TfHashMultiSet::_MakeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 236 · function

```
const iterator & TfHashMultiSet::_MakeIterator(const const_iterator & i)
```

Границы Ctags · строки 236–238

```
237 Возвращает reinterpret_cast<const iterator&>(i)
```

<a id="sym-760905"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 429 · function

```
void swap(TfHashSet<Key,HashFn,EqualKey,Alloc> & lhs,TfHashSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 429–433

```
432 Вызывает lhs.swap(rhs)
```

<a id="sym-760906"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 437 · function

```
bool operator ==(const TfHashSet<Key,HashFn,EqualKey,Alloc> & lhs,const TfHashSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 437–442

```
440 Операция — typedef typename TfHashSet<Key, HashFn, EqualKey, Alloc>::_Base _Base;
441 Возвращает static_cast<const _Base&>(lhs) == static_cast<const _Base&>(rhs)
```

<a id="sym-760907"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 446 · function

```
bool operator !=(const TfHashSet<Key,HashFn,EqualKey,Alloc> & lhs,const TfHashSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 446–450

```
449 Возвращает !(lhs == rhs)
```

<a id="sym-760908"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 454 · function

```
void swap(TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & lhs,TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 454–458

```
457 Вызывает lhs.swap(rhs)
```

<a id="sym-760909"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 462 · function

```
bool operator ==(const TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & lhs,const TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 462–467

```
465 Операция — typedef typename TfHashMultiSet<Key, HashFn, EqualKey, Alloc>::_Base _Base;
466 Возвращает static_cast<const _Base&>(lhs) == static_cast<const _Base&>(rhs)
```

<a id="sym-760910"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/hashset.h, строка 471 · function

```
bool operator !=(const TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & lhs,const TfHashMultiSet<Key,HashFn,EqualKey,Alloc> & rhs)
```

AST · строки 471–475

```
474 Возвращает !(lhs == rhs)
```

<a id="sym-760911"></a>

## Tf_SingletonPyGILDropper::Tf_SingletonPyGILDropper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateSingleton.h, строка 38 · prototype

```
TF_API Tf_SingletonPyGILDropper::Tf_SingletonPyGILDropper()
```

Реализация для этой записи пока не установлена.

<a id="sym-760912"></a>

## Tf_SingletonPyGILDropper::~Tf_SingletonPyGILDropper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateSingleton.h, строка 40 · prototype

```
TF_API Tf_SingletonPyGILDropper::~Tf_SingletonPyGILDropper()
```

Реализация для этой записи пока не установлена.

<a id="sym-760913"></a>

## TfSingleton::SetInstanceConstructed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateSingleton.h, строка 51 · function

```
void TfSingleton::SetInstanceConstructed(T & instance)
```

AST · строки 51–58

```
53 Если (_instance.exchange(&instance) != nullptr)
54   Вызывает TF_FATAL_ERROR("this function may not be called after " "GetInstance() or another SetInstanceConstructed() " "has completed")
```

<a id="sym-760914"></a>

## TfSingleton::_CreateInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateSingleton.h, строка 62 · function

```
T * TfSingleton::_CreateInstance(std::atomic<T * > & instance)
```

AST · строки 62–102

```
64 Объявляет — static std::atomic<bool> isInitializing;
66 Объявляет — TfAutoMallocTag2 tag("Tf", "TfSingleton::_CreateInstance", "Create Singleton " + ArchGetDemangled<T>());
71 Объявляет — Tf_SingletonPyGILDropper dropGIL;
76 Если (isInitializing.exchange(true) == false)
78   Если (!instance)
81     Объявляет — T *newInst = new T;
83     Объявляет — T *curInst = instance.load();
84     Если (curInst)
85       Если (curInst != newInst)
86         Вызывает TF_FATAL_ERROR("race detected setting singleton instance")
89     Иначе
90       Вызывает TF_AXIOM(instance.exchange(newInst) == nullptr)
93   Записывает в isInitializing значение false
95 Иначе
96   Цикл с условием — while (!instance)
97     Вызывает std::this_thread::yield()
101 Возвращает instance.load()
```

<a id="sym-760915"></a>

## TfSingleton::DeleteInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateSingleton.h, строка 106 · function

```
void TfSingleton::DeleteInstance()
```

AST · строки 106–115

```
110 Объявляет — T *instance = _instance.load();
111 Цикл с условием — while (instance && !_instance.compare_exchange_weak(instance, nullptr))
112   Вызывает std::this_thread::yield()
114 Операция — delete instance
```

<a id="sym-760916"></a>

## Tf_TypeFactoryType::FactoryType::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateType.h, строка 28 · function

```
TfRefPtr<T> Tf_TypeFactoryType::FactoryType::New()
```

Возвращает результат T::New без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает T::New()
```

<a id="sym-760917"></a>

## Tf_TypeFactoryType::FactoryType::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateType.h, строка 38 · function

```
T * Tf_TypeFactoryType::FactoryType::New()
```

AST · строки 38–38

```
38 Возвращает new T
```

<a id="sym-760918"></a>

## Tf_MakeTypeManufacturable::Doit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateType.h, строка 45 · function

```
void Tf_MakeTypeManufacturable::Doit(TfType t)
```

AST · строки 45–48

```
46 Операция — typedef typename Tf_TypeFactoryType<T, TF_SUPPORTS_REFPTR(T)>::FactoryType FT;
47 Вызывает t.SetFactory<FT>()
```

<a id="sym-760919"></a>

## Tf_MakeTypeManufacturable::Doit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/instantiateType.h, строка 54 · function

```
void Tf_MakeTypeManufacturable::Doit(TfType)
```

AST · строки 54–55

```
54 Пустое тело функции.
```

<a id="sym-760920"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 38 · function

```
IteratorType Tf_IteratorInterface::Begin(T & c)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает c.begin()
```

<a id="sym-760921"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 39 · function

```
IteratorType Tf_IteratorInterface::End(T & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает c.end()
```

<a id="sym-760922"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 45 · function

```
IteratorType Tf_IteratorInterface::Begin(T const & c)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает c.begin()
```

<a id="sym-760923"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 46 · function

```
IteratorType Tf_IteratorInterface::End(T const & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает c.end()
```

<a id="sym-760924"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 52 · function

```
IteratorType Tf_IteratorInterface::Begin(T & c)
```

Возвращает результат c.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает c.rbegin()
```

<a id="sym-760925"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 53 · function

```
IteratorType Tf_IteratorInterface::End(T & c)
```

Возвращает результат c.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает c.rend()
```

<a id="sym-760926"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 59 · function

```
IteratorType Tf_IteratorInterface::Begin(T const & c)
```

Возвращает результат c.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает c.rbegin()
```

<a id="sym-760927"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 60 · function

```
IteratorType Tf_IteratorInterface::End(T const & c)
```

Возвращает результат c.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает c.rend()
```

<a id="sym-760928"></a>

## TfIterator::TfIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 181 · function

```
TfIterator::TfIterator()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-760929"></a>

## TfIterator::TfIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 186 · function

```
TfIterator::TfIterator(T & container)
```

AST · строки 186–186

```
186 Инициализирует — : _data(container)
186 Пустое тело функции.
```

<a id="sym-760930"></a>

## TfIterator::TfIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 189 · function

```
TfIterator::TfIterator(T && container)
```

AST · строки 189–196

```
190 Инициализирует — : _data(container)
192 Операция — static_assert( Tf_ShouldIterateOverCopy<typename std::decay<T>::type>::value, "TfIterator only allows rvalues that it has been told to copy " "via Tf_ShouldIterateOverCopy");
```

<a id="sym-760931"></a>

## TfIterator::TfIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 203 · function

```
TfIterator::TfIterator(Iterator const & begin,Iterator const & end)
```

AST · строки 203–206

```
204 Инициализирует — : _data(begin, end)
205 Пустое тело функции.
```

<a id="sym-760932"></a>

## TfIterator::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 210 · function

```
bool TfIterator::operator !() const
```

Результат определяет оператор == для левого операнда _data.current и правого операнда _data.end.

AST · строки 210–212

```
211 Возвращает _data.current == _data.end
```

<a id="sym-760933"></a>

## TfIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 218 · function

```
bool TfIterator::operator ==(const TfIterator & iterator) const
```

Результат определяет оператор == для левого операнда _data.current и правого операнда iterator._data.current.

AST · строки 218–220

```
219 Возвращает _data.current == iterator._data.current
```

<a id="sym-760934"></a>

## TfIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 224 · function

```
bool TfIterator::operator !=(const TfIterator & iterator) const
```

AST · строки 224–226

```
225 Возвращает !(*this == iterator)
```

<a id="sym-760935"></a>

## TfIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 231 · function

```
TfIterator & TfIterator::operator ++()
```

Границы Ctags · строки 231–239

```
232 Если (!*this)
233   Вызывает TF_CODING_ERROR("iterator exhausted")
234   Возвращает *this
237 Операция — ++_data.current
238 Возвращает *this
```

<a id="sym-760936"></a>

## TfIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 244 · function

```
TfIterator TfIterator::operator ++(int)
```

AST · строки 244–248

```
245 Объявляет — TfIterator iterator = *this;
246 Операция — ++(*this)
247 Возвращает iterator
```

<a id="sym-760937"></a>

## TfIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 252 · function

```
Reference TfIterator::operator *()
```

AST · строки 252–256

```
253 Если (ARCH_UNLIKELY(!*this))
254   Вызывает TF_FATAL_ERROR("iterator exhausted")
255 Возвращает *_data.current
```

<a id="sym-760938"></a>

## TfIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 260 · function

```
Reference TfIterator::operator *() const
```

AST · строки 260–264

```
261 Если (ARCH_UNLIKELY(!*this))
262   Вызывает TF_FATAL_ERROR("iterator exhausted")
263 Возвращает *_data.current
```

<a id="sym-760939"></a>

## TfIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 268 · function

```
Iterator & TfIterator::operator ->()
```

Границы Ctags · строки 268–272

```
269 Если (ARCH_UNLIKELY(!*this))
270   Вызывает TF_FATAL_ERROR("iterator exhausted")
271 Возвращает _data.current
```

<a id="sym-760940"></a>

## TfIterator::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 276 · function

```
TfIterator::operator bool() const
```

Границы Ctags · строки 276–278

```
277 Возвращает !(_data.current == _data.end)
```

<a id="sym-760941"></a>

## TfIterator::operator Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 283 · function

```
TfIterator::operator Iterator() const
```

Границы Ctags · строки 283–285

```
284 Возвращает _data.current
```

<a id="sym-760942"></a>

## TfIterator::base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 290 · function

```
const Iterator & TfIterator::base() const
```

Границы Ctags · строки 290–292

```
291 Возвращает _data.current
```

<a id="sym-760943"></a>

## TfIterator::GetNext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 297 · function

```
TfIterator TfIterator::GetNext() const
```

AST · строки 297–301

```
298 Объявляет — TfIterator next = *this;
299 Операция — ++next
300 Возвращает next
```

<a id="sym-760944"></a>

## TfIterator::_IteratorPair::_IteratorPair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 307 · function

```
TfIterator::_IteratorPair::_IteratorPair()
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-760945"></a>

## TfIterator::_IteratorPair::_IteratorPair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 308 · function

```
TfIterator::_IteratorPair::_IteratorPair(T & c)
```

AST · строки 308–313

```
311 Записывает в current значение IterInterface::Begin(c)
312 Записывает в end значение IterInterface::End(c)
```

<a id="sym-760946"></a>

## TfIterator::_IteratorPair::_IteratorPair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 314 · function

```
TfIterator::_IteratorPair::_IteratorPair(Iterator const & b,Iterator const & e)
```

AST · строки 314–315

```
314 Инициализирует — : current(b), end(e)
315 Пустое тело функции.
```

<a id="sym-760947"></a>

## TfIterator::_IteratorPairAndCopy::_IteratorPairAndCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 323 · function

```
TfIterator::_IteratorPairAndCopy::_IteratorPairAndCopy()
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-760948"></a>

## TfIterator::_IteratorPairAndCopy::_IteratorPairAndCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 324 · function

```
TfIterator::_IteratorPairAndCopy::_IteratorPairAndCopy(T const & c)
```

AST · строки 324–327

```
324 Инициализирует — : _IteratorPair(), _copy(c)
325 Записывает в current значение IterInterface::Begin(_copy)
326 Записывает в end значение IterInterface::End(_copy)
```

<a id="sym-760949"></a>

## TfMakeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 342 · function

```
TfIterator<typename std::remove_reference<T>::type> TfMakeIterator(T && container)
```

AST · строки 342–346

```
344 Возвращает TfIterator<typename std::remove_reference<T>::type>( std::forward<T>(container))
```

<a id="sym-760950"></a>

## TfMakeReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 350 · function

```
TfIterator<typename std::remove_reference<T>::type,true> TfMakeReverseIterator(T && container)
```

AST · строки 350–354

```
352 Возвращает TfIterator<typename std::remove_reference<T>::type, true>( std::forward<T>(container))
```

<a id="sym-760951"></a>

## TfArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 390 · function

```
size_t TfArraySize(const T (& array)[N])
```

AST · строки 390–393

```
392 Возвращает N
```

<a id="sym-760952"></a>

## Tf_ProxyReferenceReverseIterator::_reverse_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 407 · function

```
const ReverseIterator & Tf_ProxyReferenceReverseIterator::_reverse_iterator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 407–407

```
407 Возвращает *this
```

<a id="sym-760953"></a>

## Tf_ProxyReferenceReverseIterator::_reverse_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 408 · function

```
ReverseIterator & Tf_ProxyReferenceReverseIterator::_reverse_iterator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 408–408

```
408 Возвращает *this
```

<a id="sym-760954"></a>

## Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 409 · function

```
Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator(const ReverseIterator & it)
```

AST · строки 409–410

```
410 Инициализирует — : ReverseIterator(it)
410 Пустое тело функции.
```

<a id="sym-760955"></a>

## Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 411 · function

```
Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator(ReverseIterator && it)
```

AST · строки 411–412

```
412 Инициализирует — : ReverseIterator(it)
412 Пустое тело функции.
```

<a id="sym-760956"></a>

## Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 431 · prototype

```
Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-760957"></a>

## Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 432 · function

```
Tf_ProxyReferenceReverseIterator::Tf_ProxyReferenceReverseIterator(UnderlyingIterator it)
```

AST · строки 432–434

```
432 Инициализирует — : ReverseIterator(it)
433 Пустое тело функции.
```

<a id="sym-760958"></a>

## Tf_ProxyReferenceReverseIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 444 · function

```
pointer Tf_ProxyReferenceReverseIterator::operator ->() const
```

AST с фрагментами · строки 444–444

```
444 Возвращает std::prev(base()).operator->()
```

<a id="sym-760959"></a>

## Tf_ProxyReferenceReverseIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 448 · function

```
Tf_ProxyReferenceReverseIterator & Tf_ProxyReferenceReverseIterator::operator ++()
```

Границы Ctags · строки 448–451

```
449 Операция — ++_reverse_iterator()
450 Возвращает *this
```

<a id="sym-760960"></a>

## Tf_ProxyReferenceReverseIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 453 · function

```
Tf_ProxyReferenceReverseIterator Tf_ProxyReferenceReverseIterator::operator ++(int)
```

AST · строки 453–457

```
454 Объявляет — Tf_ProxyReferenceReverseIterator result{_reverse_iterator()};
455 Операция — ++_reverse_iterator()
456 Возвращает result
```

<a id="sym-760961"></a>

## Tf_ProxyReferenceReverseIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 459 · function

```
Tf_ProxyReferenceReverseIterator & Tf_ProxyReferenceReverseIterator::operator --()
```

Границы Ctags · строки 459–462

```
460 Операция — --_reverse_iterator()
461 Возвращает *this
```

<a id="sym-760962"></a>

## Tf_ProxyReferenceReverseIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 464 · function

```
Tf_ProxyReferenceReverseIterator Tf_ProxyReferenceReverseIterator::operator --(int)
```

AST · строки 464–468

```
465 Объявляет — Tf_ProxyReferenceReverseIterator result{_reverse_iterator()};
466 Операция — --_reverse_iterator()
467 Возвращает result
```

<a id="sym-760963"></a>

## Tf_ProxyReferenceReverseIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 470 · function

```
Tf_ProxyReferenceReverseIterator Tf_ProxyReferenceReverseIterator::operator +(difference_type increment) const
```

AST · строки 470–472

```
471 Возвращает Tf_ProxyReferenceReverseIterator(_reverse_iterator() + increment)
```

<a id="sym-760964"></a>

## Tf_ProxyReferenceReverseIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 474 · function

```
Tf_ProxyReferenceReverseIterator Tf_ProxyReferenceReverseIterator::operator -(difference_type decrement) const
```

AST · строки 474–476

```
475 Возвращает Tf_ProxyReferenceReverseIterator(_reverse_iterator() - decrement)
```

<a id="sym-760965"></a>

## Tf_ProxyReferenceReverseIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 479 · function

```
difference_type Tf_ProxyReferenceReverseIterator::operator -(const Tf_ProxyReferenceReverseIterator<OtherIt> & other) const
```

AST · строки 479–482

```
481 Возвращает _reverse_iterator() - other._reverse_iterator()
```

<a id="sym-760966"></a>

## Tf_ProxyReferenceReverseIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 484 · function

```
Tf_ProxyReferenceReverseIterator & Tf_ProxyReferenceReverseIterator::operator +=(difference_type increment)
```

Границы Ctags · строки 484–487

```
485 Обновляет _reverse_iterator() операцией += с increment
486 Возвращает *this
```

<a id="sym-760967"></a>

## Tf_ProxyReferenceReverseIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 489 · function

```
Tf_ProxyReferenceReverseIterator & Tf_ProxyReferenceReverseIterator::operator -=(difference_type decrement)
```

Границы Ctags · строки 489–492

```
490 Обновляет _reverse_iterator() операцией -= с decrement
491 Возвращает *this
```

<a id="sym-760968"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 495 · function

```
Tf_ProxyReferenceReverseIterator operator +(const difference_type increment,const Tf_ProxyReferenceReverseIterator & iterator)
```

AST · строки 495–499

```
497 Возвращает Tf_ProxyReferenceReverseIterator( increment + iterator._reverse_iterator())
```

<a id="sym-760969"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 503 · function

```
bool operator ==(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 503–506

```
505 Возвращает lhs._reverse_iterator() == rhs._reverse_iterator()
```

<a id="sym-760970"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 509 · function

```
bool operator !=(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 509–512

```
511 Возвращает lhs._reverse_iterator() != rhs._reverse_iterator()
```

<a id="sym-760971"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 515 · function

```
bool operator <(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 515–518

```
517 Возвращает lhs._reverse_iterator() < rhs._reverse_iterator()
```

<a id="sym-760972"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 521 · function

```
bool operator >(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 521–524

```
523 Возвращает lhs._reverse_iterator() > rhs._reverse_iterator()
```

<a id="sym-760973"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 527 · function

```
bool operator <=(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 527–530

```
529 Возвращает lhs._reverse_iterator() <= rhs._reverse_iterator()
```

<a id="sym-760974"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/iterator.h, строка 533 · function

```
bool operator >=(const Tf_ProxyReferenceReverseIterator & lhs,const Tf_ProxyReferenceReverseIterator<OtherIt> & rhs)
```

AST · строки 533–536

```
535 Возвращает lhs._reverse_iterator() >= rhs._reverse_iterator()
```

<a id="sym-760975"></a>

## Tf_MakePyConstructor::InitVisitor::InitVisitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 93 · function

```
Tf_MakePyConstructor::InitVisitor::InitVisitor(const std::string & doc=std::string ())
```

AST · строки 93–93

```
93 Инициализирует — : _doc(doc)
93 Пустое тело функции.
```

<a id="sym-760976"></a>

## Tf_MakePyConstructor::InitVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 96 · function

```
void Tf_MakePyConstructor::InitVisitor::visit(CLS & c) const
```

AST · строки 96–98

```
97 Вызывает c.def("__init__", CTOR::template init_callable<CLS>(), _doc.c_str())
```

<a id="sym-760977"></a>

## Tf_MakePyConstructor::InitVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 101 · function

```
void Tf_MakePyConstructor::InitVisitor::visit(CLS & c,char const * name,Options & options) const
```

AST · строки 101–104

```
103 Вызывает c.def(name, CTOR::template init_callable<CLS>(options), _doc.c_str())
```

<a id="sym-760978"></a>

## Tf_MakePyConstructor::_DummyInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 109 · prototype

```
TF_API bp::object Tf_MakePyConstructor::_DummyInit(bp::tuple const &,bp::dict const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-760979"></a>

## Tf_MakePyConstructor::NewVisitor::NewVisitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 116 · function

```
Tf_MakePyConstructor::NewVisitor::NewVisitor(const std::string & doc=std::string ())
```

AST · строки 116–116

```
116 Инициализирует — : _doc(doc)
116 Пустое тело функции.
```

<a id="sym-760980"></a>

## Tf_MakePyConstructor::NewVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 119 · function

```
void Tf_MakePyConstructor::NewVisitor::visit(CLS & c) const
```

AST · строки 119–139

```
132 Если (PyObject_HasAttrString(c.ptr(), "__new__"))
133   Записывает в c.attr("__new__") значение c.attr("__new__")
134 Вызывает c.def("__new__", CTOR::template __new__<CLS>, _doc.c_str())
135 Вызывает c.staticmethod("__new__")
138 Вызывает c.def("__init__", bp::raw_function(_DummyInit))
```

<a id="sym-760981"></a>

## Tf_MakePyConstructor::NewVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 142 · function

```
void Tf_MakePyConstructor::NewVisitor::visit(CLS & c,char const * name,Options & options) const
```

AST · строки 142–167

```
155 Если (PyObject_HasAttrString(c.ptr(), "__new__"))
156   Записывает в c.attr("__new__") значение c.attr("__new__")
157 Вызывает c.def("__new__", CTOR::template __new__<CLS>, // Note: we ignore options.doc() in favor of _doc _doc.c_str(), options.keywords(), options.policies() )
163 Вызывает c.staticmethod("__new__")
166 Вызывает c.def("__init__", bp::raw_function(_DummyInit))
```

<a id="sym-760982"></a>

## Tf_MakePyConstructor::InstallPolicy::PostInstall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 176 · function

```
void Tf_MakePyConstructor::InstallPolicy::PostInstall(object const & self,T const & t,const void *)
```

AST · строки 176–177

```
177 Пустое тело функции.
```

<a id="sym-760983"></a>

## Tf_MakePyConstructor::InstallPolicy::PostInstall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 185 · function

```
void Tf_MakePyConstructor::InstallPolicy::PostInstall(object const & self,TfRefPtr<T> const & ptr,const void * uniqueId)
```

AST · строки 185–191

```
190 Вызывает Tf_PyAddPythonOwnership(ptr, uniqueId, self.ptr())
```

<a id="sym-760984"></a>

## Tf_MakePyConstructor::Install

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 195 · function

```
void Tf_MakePyConstructor::Install(object const & self,T const & t,TfErrorMark const & m)
```

AST с фрагментами · строки 195–230

```
198 Операция — typedef typename CLS::metadata::holder Holder;
199 Операция — typedef typename bp::objects::instance<Holder> instance_t;
200 Операция — typedef InstallPolicy<T> Policy;
201 Операция — typedef typename CLS::metadata::held_type HeldType;
204 Объявляет — void *memory = Holder:: // CODE_COVERAGE_ON allocate(self.ptr(), offsetof(instance_t, storage), sizeof(Holder));
207 Защищённый блок — try
208   Объявляет — HeldType held(t);
209   Объявляет — Holder *holder = (new (memory) Holder(held));
211   Если (TfPyConvertTfErrorsToPythonException(m))
212     Вызывает bp::throw_error_already_set()
215   Если (!held)
216     Вызывает TfPyThrowRuntimeError("could not construct " + ArchGetDemangled(typeid(HeldType)))
218   Вызывает bp::detail::initialize_wrapper(self.ptr(), &(*(held.operator->())))
219   Вызывает holder->install(self.ptr())
222   Вызывает Tf_PySetPythonIdentity(held, self.ptr())
224   Вызывает Policy::PostInstall(self, t, held.GetUniqueIdentifier())
226   Обработчик исключения — catch(...)
227     Вызывает Holder::deallocate(self.ptr(), memory)
227     Выбрасывает исключение — throw;
```

<a id="sym-760985"></a>

## Tf_MakePyConstructor::_RefPtrFactoryConverter::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 236 · function

```
bool Tf_MakePyConstructor::_RefPtrFactoryConverter::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–242

```
241 Возвращает true
```

<a id="sym-760986"></a>

## Tf_MakePyConstructor::_RefPtrFactoryConverter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 243 · function

```
PyObject * Tf_MakePyConstructor::_RefPtrFactoryConverter::operator ()(Ptr const & p) const
```

AST · строки 243–257

```
244 Операция — typedef InstallPolicy<Ptr> Policy;
245 Объявляет — WeakPtr ptr(static_cast<typename WeakPtr::DataType *> (get_pointer(p)));
249 Если (!ptr)
250   Возвращает bp::incref(Py_None)
253 Объявляет — object result(ptr);
255 Вызывает Policy::PostInstall(result, p, ptr.GetUniqueIdentifier())
256 Возвращает bp::incref(result.ptr())
```

<a id="sym-760987"></a>

## Tf_MakePyConstructor::_RefPtrFactoryConverter::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 260 · function

```
PyTypeObject const * Tf_MakePyConstructor::_RefPtrFactoryConverter::get_pytype() const
```

AST · строки 260–263

```
261 Возвращает pxr_boost::python::objects::registered_class_object( pxr_boost::python::type_id<typename WeakPtr::DataType>()).get()
```

<a id="sym-760988"></a>

## Tf_MakePyConstructor::CtorBase::SetFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 290 · function

```
void Tf_MakePyConstructor::CtorBase::SetFunc(Sig * func)
```

AST · строки 290–300

```
291 Если (!_func)
292   Записывает в _func значение func
293 Иначе
295   Вызывает TF_CODING_ERROR("Ctor with signature '%s' is already registered.  " "Duplicate will be ignored.", ArchGetDemangled(typeid(Sig)).c_str())
```

<a id="sym-760989"></a>

## TfMakePyConstructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 318 · function

```
Tf_MakePyConstructor::InitVisitor<typename Tf_MakePyConstructor::InitCtor<T>> TfMakePyConstructor(T * func,const std::string & doc=std::string ())
```

AST · строки 318–323

```
320 Объявляет — Tf_MakePyConstructor::InitCtor<T> Ctor(func);
321 Возвращает Tf_MakePyConstructor::InitVisitor <Tf_MakePyConstructor::InitCtor<T> >(doc)
```

<a id="sym-760990"></a>

## TfMakePyConstructorWithBackReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 328 · function

```
Tf_MakePyConstructor::InitVisitor<typename Tf_MakePyConstructor::InitCtorWithBackReference<T>> TfMakePyConstructorWithBackReference(T * func,const std::string & doc=std::string ())
```

AST · строки 328–333

```
330 Объявляет — Tf_MakePyConstructor::InitCtorWithBackReference<T> Ctor(func);
331 Возвращает Tf_MakePyConstructor::InitVisitor <Tf_MakePyConstructor::InitCtorWithBackReference<T> >(doc)
```

<a id="sym-760991"></a>

## TfMakePyConstructorWithVarArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 338 · function

```
Tf_MakePyConstructor::InitVisitor<typename Tf_MakePyConstructor::InitCtorWithVarArgs<T>> TfMakePyConstructorWithVarArgs(T * func,const std::string & doc=std::string ())
```

AST · строки 338–343

```
340 Объявляет — Tf_MakePyConstructor::InitCtorWithVarArgs<T> Ctor(func);
341 Возвращает Tf_MakePyConstructor::InitVisitor <Tf_MakePyConstructor::InitCtorWithVarArgs<T> >(doc)
```

<a id="sym-760992"></a>

## TfMakePyNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 348 · function

```
Tf_MakePyConstructor::NewVisitor<typename Tf_MakePyConstructor::NewCtor<T>> TfMakePyNew(T * func,const std::string & doc=std::string ())
```

AST · строки 348–353

```
350 Объявляет — Tf_MakePyConstructor::NewCtor<T> Ctor(func);
351 Возвращает Tf_MakePyConstructor::NewVisitor <Tf_MakePyConstructor::NewCtor<T> >(doc)
```

<a id="sym-760993"></a>

## TfMakePyNewWithClassReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 358 · function

```
Tf_MakePyConstructor::NewVisitor<typename Tf_MakePyConstructor::NewCtorWithClassReference<T>> TfMakePyNewWithClassReference(T * func,const std::string & doc=std::string ())
```

AST · строки 358–363

```
360 Объявляет — Tf_MakePyConstructor::NewCtorWithClassReference<T> Ctor(func);
361 Возвращает Tf_MakePyConstructor::NewVisitor <Tf_MakePyConstructor::NewCtorWithClassReference<T> >(doc)
```

<a id="sym-760994"></a>

## Tf_PySequenceToListConverterRefPtrFactory::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 384 · function

```
bool Tf_PySequenceToListConverterRefPtrFactory::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 384–386

```
385 Возвращает true
```

<a id="sym-760995"></a>

## Tf_PySequenceToListConverterRefPtrFactory::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 387 · function

```
PyObject * Tf_PySequenceToListConverterRefPtrFactory::operator ()(T seq) const
```

AST · строки 387–399

```
388 Объявляет — using namespace pxr_boost::python;
390 Операция — typedef typename Tf_MakePyConstructor::RefPtrFactory<>:: apply<typename SeqType::value_type>::type RefPtrFactory;
393 Объявляет — pxr_boost::python::list l;
394 Цикл — for (typename SeqType::const_iterator i = seq.begin(); i != seq.end(); ++i)
396   Вызывает l.append(object(handle<>(RefPtrFactory()(*i))))
398 Возвращает pxr_boost::python::incref(l.ptr())
```

<a id="sym-760996"></a>

## Tf_PySequenceToListConverterRefPtrFactory::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 402 · function

```
PyTypeObject const * Tf_PySequenceToListConverterRefPtrFactory::get_pytype() const
```

Применяет унарный оператор & к PyList_Type и возвращает результат.

AST · строки 402–404

```
403 Возвращает &PyList_Type
```

<a id="sym-760997"></a>

## Tf_MakePyConstructor::InitCtor::InitCtor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 414 · function

```
Tf_MakePyConstructor::InitCtor::InitCtor(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 414–414

```
414 Вызывает Base::SetFunc(func)
```

<a id="sym-760998"></a>

## Tf_MakePyConstructor::InitCtor::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 417 · function

```
bp::object Tf_MakePyConstructor::InitCtor::init_callable()
```

Возвращает результат bp::make_function с аргументами __init__<CLS>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–419

```
418 Возвращает bp::make_function(__init__<CLS>)
```

<a id="sym-760999"></a>

## Tf_MakePyConstructor::InitCtor::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 422 · function

```
bp::object Tf_MakePyConstructor::InitCtor::init_callable(Options & o)
```

AST · строки 422–424

```
423 Возвращает bp::make_function(__init__<CLS>, o.policies(), o.keywords())
```

<a id="sym-761000"></a>

## Tf_MakePyConstructor::InitCtor::__init__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 427 · function

```
void Tf_MakePyConstructor::InitCtor::__init__(object & self,Args...args)
```

AST · строки 427–430

```
428 Объявляет — TfErrorMark m;
429 Вызывает Install<CLS>(self, Base::_func(args...), m)
```

