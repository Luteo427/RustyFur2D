# Записи 1774001–1775000

[По модулям](README.md) · [Предыдущий том](symbols-1774.md) · [Следующий том](symbols-1776.md)

<a id="sym-1774001"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 699 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const ErrnoLogMessage &)
```

Явное объявление · строки 699–699

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774002"></a>

## cef::logging::ErrnoLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 700 · prototype

```
ErrnoLogMessage & cef::logging::ErrnoLogMessage::operator =(const ErrnoLogMessage &)
```

Явное объявление · строки 700–700

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774003"></a>

## cef::logging::ErrnoLogMessage::~ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 703 · prototype

```
cef::logging::ErrnoLogMessage::~ErrnoLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1774004"></a>

## cef::logging::ErrnoLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 705 · function

```
std::ostream & cef::logging::ErrnoLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 705–705

```
705 Возвращает log_message_.stream()
```

<a id="sym-1774005"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 722 · prototype

```
std::ostream & operator <<(std::ostream & out,const wchar_t * wstr)
```

Комментарий исходника

```
These functions are provided as a convenience for logging, which is where we
use streams (it is against Google style to use streams in other places). It
is designed to allow you to emit non-ASCII Unicode strings to the log file,
which is normally ASCII. It is relatively slow, so try not to use it for
common cases. Non-ASCII characters will be converted to UTF-8 by these
operators.
```

<a id="sym-1774006"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 723 · function

```
std::ostream & operator <<(std::ostream & out,const std::wstring & wstr)
```

Границы Ctags · строки 723–725

```
724 Возвращает out << wstr.c_str()
```

<a id="sym-1774007"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 727 · prototype

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

[Разбор связанной реализации](symbols-1775.md#sym-1774008)

<a id="sym-1774008"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 729 · function

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

Границы Ctags · строки 729–731

```
730 Возвращает operator<<(out, reinterpret_cast<const wchar_t*>(wstr))
```

<a id="sym-1774009"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 70 · function

```
base::PlatformThreadRef::PlatformThreadRef()
```

AST · строки 70–70

```
70 Инициализирует — : id_(0)
70 Пустое тело функции.
```

<a id="sym-1774010"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 72 · function

```
base::PlatformThreadRef::PlatformThreadRef(RefType id)
```

AST · строки 72–72

```
72 Инициализирует — : id_(id)
72 Пустое тело функции.
```

<a id="sym-1774011"></a>

## base::PlatformThreadRef::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 74 · function

```
bool base::PlatformThreadRef::operator ==(PlatformThreadRef other) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда other.id_.

AST · строки 74–74

```
74 Возвращает id_ == other.id_
```

<a id="sym-1774012"></a>

## base::PlatformThreadRef::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 76 · function

```
bool base::PlatformThreadRef::is_null() const
```

Результат определяет оператор == для левого операнда id_ и правого операнда 0.

AST · строки 76–76

```
76 Возвращает id_ == 0
```

<a id="sym-1774013"></a>

## base::PlatformThread::CurrentId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 92 · function

```
PlatformThreadId base::PlatformThread::CurrentId()
```

Возвращает результат cef_get_current_platform_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает cef_get_current_platform_thread_id()
```

<a id="sym-1774014"></a>

## base::PlatformThread::CurrentRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_platform_thread.h, строка 100 · function

```
PlatformThreadRef base::PlatformThread::CurrentRef()
```

AST · строки 100–102

```
101 Возвращает PlatformThreadRef(cef_get_current_platform_thread_handle())
```

<a id="sym-1774015"></a>

## base::cef_subtle::RefCountedBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 60 · function

```
bool base::cef_subtle::RefCountedBase::HasOneRef() const
```

Результат определяет оператор == для левого операнда ref_count_ и правого операнда 1.

AST · строки 60–60

```
60 Возвращает ref_count_ == 1
```

<a id="sym-1774016"></a>

## base::cef_subtle::RefCountedBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 61 · function

```
bool base::cef_subtle::RefCountedBase::HasAtLeastOneRef() const
```

Результат определяет оператор >= для левого операнда ref_count_ и правого операнда 1.

AST · строки 61–61

```
61 Возвращает ref_count_ >= 1
```

<a id="sym-1774017"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 64 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromZeroTag)
```

AST · строки 64–68

```
65 Ветка препроцессора — #if DCHECK_IS_ON()
66   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1774018"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 70 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromOneTag)
```

AST · строки 70–75

```
70 Инициализирует — : ref_count_(1)
71 Ветка препроцессора — #if DCHECK_IS_ON()
72   Записывает в needs_adopt_ref_ значение true
73   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1774019"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 77 · prototype

```
base::cef_subtle::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774020"></a>

## base::cef_subtle::RefCountedBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 78 · prototype

```
RefCountedBase & base::cef_subtle::RefCountedBase::operator =(const RefCountedBase &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774021"></a>

## base::cef_subtle::RefCountedBase::~RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 80 · function

```
base::cef_subtle::RefCountedBase::~RefCountedBase()
```

AST · строки 80–84

```
81 Ветка препроцессора — #if DCHECK_IS_ON()
82   Операция — DCHECK(in_dtor_) << "RefCounted object deleted without calling Release()"
```

<a id="sym-1774022"></a>

## base::cef_subtle::RefCountedBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 86 · function

```
void base::cef_subtle::RefCountedBase::AddRef() const
```

AST · строки 86–99

```
87 Ветка препроцессора — #if DCHECK_IS_ON()
88   Вызывает DCHECK(!in_dtor_)
89   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
93   Если (ref_count_ >= 1)
94     Вызывает DCHECK(CalledOnValidThread())
98 Вызывает AddRefImpl()
```

<a id="sym-1774023"></a>

## base::cef_subtle::RefCountedBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 102 · function

```
bool base::cef_subtle::RefCountedBase::Release() const
```

AST · строки 102–120

```
103 Вызывает ReleaseImpl()
105 Ветка препроцессора — #if DCHECK_IS_ON()
106   Вызывает DCHECK(!in_dtor_)
107   Если (ref_count_ == 0)
108     Записывает в in_dtor_ значение true
111   Если (ref_count_ >= 1)
112     Вызывает DCHECK(CalledOnValidThread())
114   Если (ref_count_ == 1)
115     Вызывает thread_checker_.DetachFromThread()
119 Возвращает ref_count_ == 0
```

<a id="sym-1774024"></a>

## base::cef_subtle::RefCountedBase::IsOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 135 · function

```
bool base::cef_subtle::RefCountedBase::IsOnValidThread() const
```

AST · строки 135–141

```
136 Ветка препроцессора — #if DCHECK_IS_ON()
137   Возвращает ref_count_ <= 1 || CalledOnValidThread()
138   Ветка препроцессора — #else
139     Возвращает true
```

<a id="sym-1774025"></a>

## base::cef_subtle::RefCountedBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 147 · function

```
void base::cef_subtle::RefCountedBase::Adopted() const
```

AST · строки 147–152

```
148 Ветка препроцессора — #if DCHECK_IS_ON()
149   Вызывает DCHECK(needs_adopt_ref_)
150   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1774026"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 155 · prototype

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771234) · [вариант 2](symbols-1775.md#sym-1774028) · [вариант 3](symbols-1777.md#sym-1776811)

Употребления имени в той же области · [строка 98](symbols-1772.md#sym-1771228) · [строка 98](symbols-1775.md#sym-1774022) · [строка 98](symbols-1777.md#sym-1776805)

<a id="sym-1774027"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 156 · prototype

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771235) · [вариант 2](symbols-1775.md#sym-1774029) · [вариант 3](symbols-1777.md#sym-1776812)

Употребления имени в той же области · [строка 103](symbols-1772.md#sym-1771229) · [строка 103](symbols-1775.md#sym-1774023) · [строка 103](symbols-1777.md#sym-1776806)

<a id="sym-1774028"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 158 · function

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 158–158

```
158 Операция — ++ref_count_
```

<a id="sym-1774029"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 159 · function

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 159–159

```
159 Операция — --ref_count_
```

<a id="sym-1774030"></a>

## base::cef_subtle::RefCountedBase::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 163 · prototype

```
bool base::cef_subtle::RefCountedBase::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774031"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 179 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774032"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 180 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774033"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 183 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromZeroTag)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1774034"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 184 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromOneTag)
```

AST · строки 184–189

```
185 Инициализирует — : ref_count_(1)
186 Ветка препроцессора — #if DCHECK_IS_ON()
187   Записывает в needs_adopt_ref_ значение true
```

<a id="sym-1774035"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 191 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 191–191

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774036"></a>

## base::cef_subtle::RefCountedThreadSafeBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 192 · prototype

```
RefCountedThreadSafeBase & base::cef_subtle::RefCountedThreadSafeBase::operator =(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 192–192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774037"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 195 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774038"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 197 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774039"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 205 · function

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Возвращает результат ReleaseImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает ReleaseImpl()
```

<a id="sym-1774040"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 206 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает AddRefImpl()
```

<a id="sym-1774041"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 207 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefWithCheckImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает AddRefWithCheckImpl()
```

<a id="sym-1774042"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 210 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771245) · [вариант 2](symbols-1775.md#sym-1774039) · [вариант 3](symbols-1777.md#sym-1776822)

Комментарий исходника

```
Returns true if the object should self-delete.
```

<a id="sym-1774043"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 211 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771246) · [вариант 2](symbols-1775.md#sym-1774040) · [вариант 3](symbols-1777.md#sym-1776823)

<a id="sym-1774044"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 212 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771247) · [вариант 2](symbols-1775.md#sym-1774041) · [вариант 3](symbols-1777.md#sym-1776824)

<a id="sym-1774045"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 219 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::Adopted() const
```

AST · строки 219–224

```
220 Ветка препроцессора — #if DCHECK_IS_ON()
221   Вызывает DCHECK(needs_adopt_ref_)
222   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1774046"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 226 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl() const
```

AST · строки 226–235

```
227 Ветка препроцессора — #if DCHECK_IS_ON()
228   Вызывает DCHECK(!in_dtor_)
229   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
234 Вызывает ref_count_.Increment()
```

<a id="sym-1774047"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 237 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl() const
```

AST · строки 237–246

```
238 Ветка препроцессора — #if DCHECK_IS_ON()
239   Вызывает DCHECK(!in_dtor_)
240   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
245 Вызывает CHECK(ref_count_.Increment() > 0)
```

<a id="sym-1774048"></a>

## base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 248 · function

```
ALWAYS_INLINE bool base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl() const
```

AST · строки 248–260

```
249 Ветка препроцессора — #if DCHECK_IS_ON()
250   Вызывает DCHECK(!in_dtor_)
251   Вызывает DCHECK(!ref_count_.IsZero())
253 Если (!ref_count_.Decrement())
254   Ветка препроцессора — #if DCHECK_IS_ON()
255     Записывает в in_dtor_ значение true
257   Возвращает true
259 Возвращает false
```

<a id="sym-1774049"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 282 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774050"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 283 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774051"></a>

## base::DefaultRefCountedTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 328 · function

```
void base::DefaultRefCountedTraits::Destruct(const T * x)
```

AST · строки 328–330

```
329 Вызывает RefCounted<T, DefaultRefCountedTraits>::DeleteInternal(x)
```

<a id="sym-1774052"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 367 · function

```
base::RefCounted::RefCounted()
```

AST · строки 367–367

```
367 Инициализирует — : cef_subtle::RefCountedBase(T::kRefCountPreference)
367 Пустое тело функции.
```

<a id="sym-1774053"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 369 · prototype

```
base::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 369–369

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774054"></a>

## base::RefCounted::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 370 · prototype

```
RefCounted & base::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774055"></a>

## base::RefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 372 · function

```
void base::RefCounted::AddRef() const
```

Передаёт управление cef_subtle::RefCountedBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–372

```
372 Вызывает cef_subtle::RefCountedBase::AddRef()
```

<a id="sym-1774056"></a>

## base::RefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 374 · function

```
void base::RefCounted::Release() const
```

AST · строки 374–383

```
375 Если (cef_subtle::RefCountedBase::Release())
379   Вызывает ANALYZER_SKIP_THIS_PATH()
381   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1774057"></a>

## base::RefCounted::~RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 386 · prototype

```
base::RefCounted::~RefCounted()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774058"></a>

## base::RefCounted::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 391 · function

```
void base::RefCounted::DeleteInternal(const U * x)
```

AST · строки 391–393

```
392 Операция — delete x
```

<a id="sym-1774059"></a>

## base::DefaultRefCountedThreadSafeTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 406 · function

```
void base::DefaultRefCountedThreadSafeTraits::Destruct(const T * x)
```

AST · строки 406–412

```
410 Вызывает RefCountedThreadSafe<T, DefaultRefCountedThreadSafeTraits>::DeleteInternal( x)
```

<a id="sym-1774060"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 441 · function

```
base::RefCountedThreadSafe::RefCountedThreadSafe()
```

AST · строки 441–442

```
442 Инициализирует — : cef_subtle::RefCountedThreadSafeBase(T::kRefCountPreference)
442 Пустое тело функции.
```

<a id="sym-1774061"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 444 · prototype

```
base::RefCountedThreadSafe::RefCountedThreadSafe(const RefCountedThreadSafe &)
```

Явное объявление · строки 444–444

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774062"></a>

## base::RefCountedThreadSafe::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 445 · prototype

```
RefCountedThreadSafe & base::RefCountedThreadSafe::operator =(const RefCountedThreadSafe &)
```

Явное объявление · строки 445–445

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774063"></a>

## base::RefCountedThreadSafe::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 447 · function

```
void base::RefCountedThreadSafe::AddRef() const
```

Передаёт управление AddRefImpl с аргументами T::kRefCountPreference. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает AddRefImpl(T::kRefCountPreference)
```

<a id="sym-1774064"></a>

## base::RefCountedThreadSafe::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 449 · function

```
void base::RefCountedThreadSafe::Release() const
```

AST · строки 449–454

```
450 Если (cef_subtle::RefCountedThreadSafeBase::Release())
451   Вызывает ANALYZER_SKIP_THIS_PATH()
452   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1774065"></a>

## base::RefCountedThreadSafe::~RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 457 · prototype

```
base::RefCountedThreadSafe::~RefCountedThreadSafe()
```

Явное объявление · строки 457–457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774066"></a>

## base::RefCountedThreadSafe::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 462 · function

```
void base::RefCountedThreadSafe::DeleteInternal(const U * x)
```

AST · строки 462–464

```
463 Операция — delete x
```

<a id="sym-1774067"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 466 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromZeroTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 466–468

```
467 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRef()
```

<a id="sym-1774068"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 470 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromOneTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–472

```
471 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck()
```

<a id="sym-1774069"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 483 · function

```
base::RefCountedData::RefCountedData()
```

AST · строки 483–483

```
483 Инициализирует — : data()
483 Пустое тело функции.
```

<a id="sym-1774070"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 484 · function

```
base::RefCountedData::RefCountedData(const T & in_value)
```

AST · строки 484–484

```
484 Инициализирует — : data(in_value)
484 Пустое тело функции.
```

<a id="sym-1774071"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 485 · function

```
base::RefCountedData::RefCountedData(T && in_value)
```

AST · строки 485–485

```
485 Инициализирует — : data(std::move(in_value))
485 Пустое тело функции.
```

<a id="sym-1774072"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 487 · function

```
base::RefCountedData::RefCountedData(std::in_place_t,Args &&...args)
```

AST · строки 487–488

```
488 Инициализирует — : data(std::forward<Args>(args)...)
488 Пустое тело функции.
```

<a id="sym-1774073"></a>

## base::RefCountedData::~RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 494 · prototype

```
base::RefCountedData::~RefCountedData()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774074"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 498 · function

```
bool base::operator ==(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

Результат определяет оператор == для левого операнда lhs.data и правого операнда rhs.data.

AST · строки 498–500

```
499 Возвращает lhs.data == rhs.data
```

<a id="sym-1774075"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_ref_counted.h, строка 503 · function

```
bool base::operator !=(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

AST · строки 503–505

```
504 Возвращает !(lhs == rhs)
```

<a id="sym-1774076"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 64 · prototype

```
scoped_refptr<T> base::AdoptRef(T * t)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771286) · [вариант 2](symbols-1775.md#sym-1774080) · [вариант 3](symbols-1777.md#sym-1776863)

<a id="sym-1774077"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 79 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCounted<U,V> *)
```

AST · строки 79–83

```
81 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1774078"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 86 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 86–91

```
89 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1774079"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 93 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–95

```
94 Возвращает false
```

<a id="sym-1774080"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 103 · function

```
scoped_refptr<T> base::AdoptRef(T * obj)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 103–112

```
104 Операция — using Tag = std::decay_t<decltype(T::kRefCountPreference)>;
105 Операция — static_assert(std::is_same<cef_subtle::StartRefCountFromOneTag, Tag>::value, "Use AdoptRef only if the reference count starts from one.");
108 Вызывает DCHECK(obj)
109 Вызывает DCHECK(obj->HasOneRef())
110 Вызывает obj->Adopted()
111 Возвращает scoped_refptr<T>(obj, cef_subtle::kAdoptRefTag)
```

<a id="sym-1774081"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 117 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromZeroTag)
```

AST · строки 117–119

```
118 Возвращает scoped_refptr<T>(obj)
```

<a id="sym-1774082"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 122 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromOneTag)
```

Возвращает результат AdoptRef с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает AdoptRef(obj)
```

<a id="sym-1774083"></a>

## base::MakeRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 131 · function

```
scoped_refptr<T> base::MakeRefCounted(Args &&...args)
```

AST · строки 131–134

```
132 Объявляет — T* obj = new T(std::forward<Args>(args)...);
133 Возвращает cef_subtle::AdoptRefIfNeeded(obj, T::kRefCountPreference)
```

<a id="sym-1774084"></a>

## base::WrapRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 139 · function

```
scoped_refptr<T> base::WrapRefCounted(T * t)
```

AST · строки 139–141

```
140 Возвращает scoped_refptr<T>(t)
```

<a id="sym-1774085"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 220 · prototype

```
scoped_refptr::scoped_refptr()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774086"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 223 · function

```
scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1774087"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 231 · function

```
scoped_refptr::scoped_refptr(T * p)
```

AST · строки 231–235

```
231 Инициализирует — : ptr_(p)
232 Если (ptr_)
233   Вызывает AddRef(ptr_)
```

<a id="sym-1774088"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 239 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr & r)
```

AST · строки 239–239

```
239 Инициализирует — : scoped_refptr(r.ptr_)
239 Пустое тело функции.
```

<a id="sym-1774089"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 245 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 245–245

```
245 Инициализирует — : scoped_refptr(r.ptr_)
245 Пустое тело функции.
```

<a id="sym-1774090"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 249 · function

```
scoped_refptr::scoped_refptr(scoped_refptr && r)
```

AST · строки 249–249

```
249 Инициализирует — : ptr_(r.ptr_)
249 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1774091"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 255 · function

```
scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 255–257

```
255 Инициализирует — : ptr_(r.ptr_)
256 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1774092"></a>

## scoped_refptr::~scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 259 · function

```
scoped_refptr::~scoped_refptr()
```

AST · строки 259–268

```
260 Операция — static_assert(!base::cef_subtle::IsRefCountPreferenceOverridden( static_cast<T*>(nullptr), static_cast<T*>(nullptr)), "It's unsafe to override the ref count preference." " Please remove REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE" " from subclasses.");
265 Если (ptr_)
266   Вызывает Release(ptr_)
```

<a id="sym-1774093"></a>

## scoped_refptr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 270 · function

```
T * scoped_refptr::get() const
```

AST · строки 270–270

```
270 Возвращает ptr_
```

<a id="sym-1774094"></a>

## scoped_refptr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 272 · function

```
T & scoped_refptr::operator *() const
```

Границы Ctags · строки 272–275

```
273 Вызывает DCHECK(ptr_)
274 Возвращает *ptr_
```

<a id="sym-1774095"></a>

## scoped_refptr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 277 · function

```
T * scoped_refptr::operator ->() const
```

AST · строки 277–280

```
278 Вызывает DCHECK(ptr_)
279 Возвращает ptr_
```

<a id="sym-1774096"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 282 · function

```
scoped_refptr & scoped_refptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 282–285

```
283 Вызывает reset()
284 Возвращает *this
```

<a id="sym-1774097"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 287 · function

```
scoped_refptr & scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 287–287

```
287 Возвращает *this = scoped_refptr(p)
```

<a id="sym-1774098"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 290 · function

```
scoped_refptr & scoped_refptr::operator =(scoped_refptr r)
```

Границы Ctags · строки 290–293

```
291 Вызывает swap(r)
292 Возвращает *this
```

<a id="sym-1774099"></a>

## scoped_refptr::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 297 · function

```
void scoped_refptr::reset()
```

AST · строки 297–297

```
297 Вызывает scoped_refptr().swap(*this)
```

<a id="sym-1774100"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 301 · prototype

```
T * scoped_refptr::release()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771315) · [вариант 2](symbols-1775.md#sym-1774109) · [вариант 3](symbols-1777.md#sym-1776892)

Комментарий исходника

```
Returns the owned pointer (if any), releasing ownership to the caller. The
caller is responsible for managing the lifetime of the reference.
```

<a id="sym-1774101"></a>

## scoped_refptr::swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 303 · function

```
void scoped_refptr::swap(scoped_refptr & r)
```

Передаёт управление std::swap с аргументами ptr_, r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает std::swap(ptr_, r.ptr_)
```

<a id="sym-1774102"></a>

## scoped_refptr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 305 · function

```
scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 305–305

```
305 Возвращает ptr_ != nullptr
```

<a id="sym-1774103"></a>

## scoped_refptr::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 308 · function

```
bool scoped_refptr::operator ==(const scoped_refptr<U> & rhs) const
```

AST · строки 308–310

```
309 Возвращает ptr_ == rhs.get()
```

<a id="sym-1774104"></a>

## scoped_refptr::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 313 · function

```
bool scoped_refptr::operator !=(const scoped_refptr<U> & rhs) const
```

AST · строки 313–315

```
314 Возвращает !operator==(rhs)
```

<a id="sym-1774105"></a>

## scoped_refptr::operator <

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 318 · function

```
bool scoped_refptr::operator <(const scoped_refptr<U> & rhs) const
```

AST · строки 318–320

```
319 Возвращает ptr_ < rhs.get()
```

<a id="sym-1774106"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 335 · function

```
scoped_refptr::scoped_refptr(T * p,base::cef_subtle::AdoptRefTag)
```

AST · строки 335–335

```
335 Инициализирует — : ptr_(p)
335 Пустое тело функции.
```

<a id="sym-1774107"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 345 · prototype

```
void scoped_refptr::AddRef(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771316) · [вариант 2](symbols-1775.md#sym-1774110) · [вариант 3](symbols-1777.md#sym-1776893)

Комментарий исходника

```
Non-inline helpers to allow:
class Opaque;
extern template class scoped_refptr<Opaque>;
Otherwise the compiler will complain that Opaque is an incomplete type.
```

<a id="sym-1774108"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 346 · prototype

```
void scoped_refptr::Release(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771317) · [вариант 2](symbols-1775.md#sym-1774111) · [вариант 3](symbols-1777.md#sym-1776894)

Употребления имени в той же области · [строка 266](symbols-1772.md#sym-1771298) · [строка 266](symbols-1775.md#sym-1774092) · [строка 266](symbols-1777.md#sym-1776875)

<a id="sym-1774109"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 350 · function

```
T * scoped_refptr::release()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 350–354

```
351 Объявляет — T* ptr = ptr_;
352 Записывает в ptr_ значение nullptr
353 Возвращает ptr
```

<a id="sym-1774110"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 358 · function

```
void scoped_refptr::AddRef(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает ptr->AddRef()
```

<a id="sym-1774111"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 364 · function

```
void scoped_refptr::Release(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 364–366

```
365 Вызывает ptr->Release()
```

<a id="sym-1774112"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 369 · function

```
bool operator ==(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 369–371

```
370 Возвращает lhs.get() == rhs
```

<a id="sym-1774113"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 374 · function

```
bool operator ==(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 374–376

```
375 Возвращает lhs == rhs.get()
```

<a id="sym-1774114"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 379 · function

```
bool operator ==(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 379–381

```
380 Возвращает !static_cast<bool>(lhs)
```

<a id="sym-1774115"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 384 · function

```
bool operator ==(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 384–386

```
385 Возвращает !static_cast<bool>(rhs)
```

<a id="sym-1774116"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 389 · function

```
bool operator !=(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 389–391

```
390 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1774117"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 394 · function

```
bool operator !=(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 394–396

```
395 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1774118"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 399 · function

```
bool operator !=(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 399–401

```
400 Возвращает !operator==(lhs, null)
```

<a id="sym-1774119"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 404 · function

```
bool operator !=(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 404–406

```
405 Возвращает !operator==(null, rhs)
```

<a id="sym-1774120"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 409 · function

```
std::ostream & operator <<(std::ostream & out,const scoped_refptr<T> & p)
```

Границы Ctags · строки 409–411

```
410 Возвращает out << p.get()
```

<a id="sym-1774121"></a>

## swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_scoped_refptr.h, строка 414 · function

```
void swap(scoped_refptr<T> & lhs,scoped_refptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 414–416

```
415 Вызывает lhs.swap(rhs)
```

<a id="sym-1774122"></a>

## base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_thread_checker.h, строка 70 · function

```
bool base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1774123"></a>

## base::cef_internal::ThreadCheckerDoNothing::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_thread_checker.h, строка 72 · function

```
void base::cef_internal::ThreadCheckerDoNothing::DetachFromThread()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1774124"></a>

## cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_trace_event.h, строка 369 · function

```
cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose(const char * category,const char * name)
```

AST · строки 369–370

```
370 Инициализирует — : category_(category), name_(name)
370 Пустое тело функции.
```

<a id="sym-1774125"></a>

## cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_trace_event.h, строка 371 · function

```
cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose()
```

Передаёт управление cef_trace_event_end с аргументами category_, name_, NULL, 0, NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 371–373

```
372 Вызывает cef_trace_event_end(category_, name_, NULL, 0, NULL, 0)
```

<a id="sym-1774126"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 89 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,Tuple && args,std::index_sequence<Ns...>)
```

AST с фрагментами · строки 89–94

```
93 Вызывает (obj->*method)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1774127"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 97 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,Tuple && args)
```

AST · строки 97–101

```
98 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
99 Вызывает DispatchToMethodImpl(obj, method, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1774128"></a>

## base::DispatchToFunctionImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 106 · function

```
void base::DispatchToFunctionImpl(Function function,Tuple && args,std::index_sequence<Ns...>)
```

AST · строки 106–110

```
109 Вызывает (*function)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1774129"></a>

## base::DispatchToFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 113 · function

```
void base::DispatchToFunction(Function function,Tuple && args)
```

AST · строки 113–117

```
114 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
115 Вызывает DispatchToFunctionImpl(function, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1774130"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 127 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,InTuple && in,OutTuple * out,std::index_sequence<InNs...>,std::index_sequence<OutNs...>)
```

AST с фрагментами · строки 127–135

```
133 Вызывает (obj->*method)(std::get<InNs>(std::forward<InTuple>(in))..., &std::get<OutNs>(*out)...)
```

<a id="sym-1774131"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_tuple.h, строка 138 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,InTuple && in,OutTuple * out)
```

AST · строки 138–147

```
142 Объявляет — constexpr size_t in_size = std::tuple_size<std::decay_t<InTuple>>::value;
143 Объявляет — constexpr size_t out_size = std::tuple_size<OutTuple>::value;
144 Вызывает DispatchToMethodImpl(obj, method, std::forward<InTuple>(in), out, std::make_index_sequence<in_size>(), std::make_index_sequence<out_size>())
```

<a id="sym-1774132"></a>

## base::cef_internal::WeakReference::Flag::Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 136 · prototype

```
base::cef_internal::WeakReference::Flag::Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774133"></a>

## base::cef_internal::WeakReference::Flag::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 138 · prototype

```
void base::cef_internal::WeakReference::Flag::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774134"></a>

## base::cef_internal::WeakReference::Flag::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 139 · prototype

```
bool base::cef_internal::WeakReference::Flag::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774135"></a>

## base::cef_internal::WeakReference::Flag::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 141 · prototype

```
bool base::cef_internal::WeakReference::Flag::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774136"></a>

## base::cef_internal::WeakReference::Flag::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 143 · prototype

```
void base::cef_internal::WeakReference::Flag::DetachFromThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774137"></a>

## base::cef_internal::WeakReference::Flag::~Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 148 · prototype

```
base::cef_internal::WeakReference::Flag::~Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774138"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 154 · prototype

```
base::cef_internal::WeakReference::WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774139"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 155 · prototype

```
base::cef_internal::WeakReference::WeakReference(const scoped_refptr<Flag> & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774140"></a>

## base::cef_internal::WeakReference::~WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 156 · prototype

```
base::cef_internal::WeakReference::~WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774141"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 158 · prototype

```
base::cef_internal::WeakReference::WeakReference(WeakReference && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774142"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 159 · prototype

```
base::cef_internal::WeakReference::WeakReference(const WeakReference & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774143"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 160 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(WeakReference && other)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1774144"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 161 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(const WeakReference & other)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1774145"></a>

## base::cef_internal::WeakReference::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 163 · prototype

```
bool base::cef_internal::WeakReference::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774146"></a>

## base::cef_internal::WeakReference::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 164 · prototype

```
bool base::cef_internal::WeakReference::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774147"></a>

## base::cef_internal::WeakReferenceOwner::WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 172 · prototype

```
base::cef_internal::WeakReferenceOwner::WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774148"></a>

## base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 173 · prototype

```
base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774149"></a>

## base::cef_internal::WeakReferenceOwner::GetRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 175 · prototype

```
WeakReference base::cef_internal::WeakReferenceOwner::GetRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774150"></a>

## base::cef_internal::WeakReferenceOwner::HasRefs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 177 · function

```
bool base::cef_internal::WeakReferenceOwner::HasRefs() const
```

AST · строки 177–177

```
177 Возвращает !flag_->HasOneRef()
```

<a id="sym-1774151"></a>

## base::cef_internal::WeakReferenceOwner::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 179 · prototype

```
void base::cef_internal::WeakReferenceOwner::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774152"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 191 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774153"></a>

## base::cef_internal::WeakPtrBase::~WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 192 · prototype

```
base::cef_internal::WeakPtrBase::~WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774154"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 194 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakPtrBase & other)
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774155"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 195 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(WeakPtrBase && other)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774156"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 196 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(const WeakPtrBase & other)
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1774157"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 197 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(WeakPtrBase && other)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1774158"></a>

## base::cef_internal::WeakPtrBase::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 199 · function

```
void base::cef_internal::WeakPtrBase::reset()
```

AST · строки 199–202

```
200 Записывает в ref_ значение cef_internal::WeakReference()
201 Записывает в ptr_ значение 0
```

<a id="sym-1774159"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 205 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakReference & ref,uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774160"></a>

## base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 226 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr(Derived * t)
```

AST · строки 226–231

```
227 Операция — static_assert( std::is_base_of<cef_internal::SupportsWeakPtrBase, Derived>::value, "AsWeakPtr argument must inherit from SupportsWeakPtr");
230 Возвращает AsWeakPtrImpl<Derived>(t)
```

<a id="sym-1774161"></a>

## base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 238 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl(SupportsWeakPtr<Base> * t)
```

AST · строки 238–242

```
239 Объявляет — WeakPtr<Base> ptr = t->AsWeakPtr();
240 Возвращает WeakPtr<Derived>( ptr.ref_, static_cast<Derived*>(reinterpret_cast<Base*>(ptr.ptr_)))
```

<a id="sym-1774162"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 269 · prototype

```
base::WeakPtr::WeakPtr()
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774163"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 270 · function

```
base::WeakPtr::WeakPtr(std::nullptr_t)
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1774164"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 277 · function

```
base::WeakPtr::WeakPtr(const WeakPtr<U> & other)
```

AST · строки 277–282

```
277 Инициализирует — : WeakPtrBase(other)
280 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
281 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1774165"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 284 · function

```
base::WeakPtr::WeakPtr(WeakPtr<U> && other)
```

AST · строки 284–289

```
284 Инициализирует — : WeakPtrBase(std::move(other))
287 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
288 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1774166"></a>

## base::WeakPtr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 291 · function

```
T * base::WeakPtr::get() const
```

AST · строки 291–293

```
292 Возвращает ref_.IsValid() ? reinterpret_cast<T*>(ptr_) : nullptr
```

<a id="sym-1774167"></a>

## base::WeakPtr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 295 · function

```
T & base::WeakPtr::operator *() const
```

Границы Ctags · строки 295–298

```
296 Вызывает CHECK(ref_.IsValid())
297 Возвращает *get()
```

<a id="sym-1774168"></a>

## base::WeakPtr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 299 · function

```
T * base::WeakPtr::operator ->() const
```

AST · строки 299–302

```
300 Вызывает CHECK(ref_.IsValid())
301 Возвращает get()
```

<a id="sym-1774169"></a>

## base::WeakPtr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 307 · function

```
base::WeakPtr::operator bool() const
```

Границы Ctags · строки 307–307

```
307 Возвращает get() != nullptr
```

<a id="sym-1774170"></a>

## base::WeakPtr::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 318 · function

```
bool base::WeakPtr::MaybeValid() const
```

Возвращает результат ref_.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает ref_.MaybeValid()
```

<a id="sym-1774171"></a>

## base::WeakPtr::WasInvalidated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 325 · function

```
bool base::WeakPtr::WasInvalidated() const
```

AST · строки 325–325

```
325 Возвращает ptr_ && !ref_.IsValid()
```

<a id="sym-1774172"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 334 · function

```
base::WeakPtr::WeakPtr(const cef_internal::WeakReference & ref,T * ptr)
```

AST · строки 334–335

```
335 Инициализирует — : WeakPtrBase(ref, reinterpret_cast<uintptr_t>(ptr))
335 Пустое тело функции.
```

<a id="sym-1774173"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 342 · function

```
bool base::operator !=(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 342–344

```
343 Возвращает !(weak_ptr == nullptr)
```

<a id="sym-1774174"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 346 · function

```
bool base::operator !=(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор != для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 346–348

```
347 Возвращает weak_ptr != nullptr
```

<a id="sym-1774175"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 350 · function

```
bool base::operator ==(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 350–352

```
351 Возвращает weak_ptr.get() == nullptr
```

<a id="sym-1774176"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 354 · function

```
bool base::operator ==(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор == для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 354–356

```
355 Возвращает weak_ptr == nullptr
```

<a id="sym-1774177"></a>

## base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 361 · prototype

```
base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase(uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774178"></a>

## base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 362 · prototype

```
base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774179"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 379 · prototype

```
base::WeakPtrFactory::WeakPtrFactory()
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774180"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 381 · function

```
base::WeakPtrFactory::WeakPtrFactory(T * ptr)
```

AST · строки 381–382

```
382 Инициализирует — : WeakPtrFactoryBase(reinterpret_cast<uintptr_t>(ptr))
382 Пустое тело функции.
```

<a id="sym-1774181"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 384 · prototype

```
base::WeakPtrFactory::WeakPtrFactory(const WeakPtrFactory &)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774182"></a>

## base::WeakPtrFactory::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 385 · prototype

```
WeakPtrFactory & base::WeakPtrFactory::operator =(const WeakPtrFactory &)
```

Явное объявление · строки 385–385

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774183"></a>

## base::WeakPtrFactory::~WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 387 · prototype

```
base::WeakPtrFactory::~WeakPtrFactory()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774184"></a>

## base::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 389 · function

```
WeakPtr<T> base::WeakPtrFactory::GetWeakPtr() const
```

AST · строки 389–392

```
390 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1774185"></a>

## base::WeakPtrFactory::InvalidateWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 397 · function

```
void base::WeakPtrFactory::InvalidateWeakPtrs()
```

AST · строки 397–400

```
398 Вызывает DCHECK(ptr_)
399 Вызывает weak_reference_owner_.Invalidate()
```

<a id="sym-1774186"></a>

## base::WeakPtrFactory::HasWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 405 · function

```
bool base::WeakPtrFactory::HasWeakPtrs() const
```

AST · строки 405–408

```
406 Вызывает DCHECK(ptr_)
407 Возвращает weak_reference_owner_.HasRefs()
```

<a id="sym-1774187"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 421 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774188"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 423 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr(const SupportsWeakPtr &)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774189"></a>

## base::SupportsWeakPtr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 424 · prototype

```
SupportsWeakPtr & base::SupportsWeakPtr::operator =(const SupportsWeakPtr &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774190"></a>

## base::SupportsWeakPtr::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 426 · function

```
WeakPtr<T> base::SupportsWeakPtr::AsWeakPtr()
```

AST · строки 426–428

```
427 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), static_cast<T*>(this))
```

<a id="sym-1774191"></a>

## base::SupportsWeakPtr::~SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 431 · prototype

```
base::SupportsWeakPtr::~SupportsWeakPtr()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774192"></a>

## base::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_weak_ptr.h, строка 461 · function

```
WeakPtr<Derived> base::AsWeakPtr(Derived * t)
```

AST · строки 461–463

```
462 Возвращает cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr<Derived>(t)
```

<a id="sym-1774193"></a>

## base::cef_internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 107 · function

```
base::cef_internal::UnretainedWrapper::UnretainedWrapper(T * o)
```

AST · строки 107–107

```
107 Инициализирует — : ptr_(o)
107 Пустое тело функции.
```

<a id="sym-1774194"></a>

## base::cef_internal::UnretainedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 108 · function

```
T * base::cef_internal::UnretainedWrapper::get() const
```

AST · строки 108–108

```
108 Возвращает ptr_
```

<a id="sym-1774195"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 117 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(T * o)
```

AST · строки 117–117

```
117 Инициализирует — : ptr_(o)
117 Пустое тело функции.
```

<a id="sym-1774196"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 118 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(scoped_refptr<T> o)
```

AST · строки 118–118

```
118 Инициализирует — : ptr_(std::move(o))
118 Пустое тело функции.
```

<a id="sym-1774197"></a>

## base::cef_internal::RetainedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 119 · function

```
T * base::cef_internal::RetainedRefWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает ptr_.get()
```

<a id="sym-1774198"></a>

## base::cef_internal::IgnoreResultHelper::IgnoreResultHelper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 127 · function

```
base::cef_internal::IgnoreResultHelper::IgnoreResultHelper(T functor)
```

AST · строки 127–127

```
127 Инициализирует — : functor_(std::move(functor))
127 Пустое тело функции.
```

<a id="sym-1774199"></a>

## base::cef_internal::IgnoreResultHelper::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 128 · function

```
base::cef_internal::IgnoreResultHelper::operator bool() const
```

Границы Ctags · строки 128–128

```
128 Возвращает !!functor_
```

<a id="sym-1774200"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 136 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(T * o)
```

AST · строки 136–136

```
136 Инициализирует — : ptr_(o)
136 Пустое тело функции.
```

<a id="sym-1774201"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 137 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 137–138

```
138 Инициализирует — : ptr_(std::move(ptr))
138 Пустое тело функции.
```

<a id="sym-1774202"></a>

## base::cef_internal::OwnedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 139 · function

```
T * base::cef_internal::OwnedWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает ptr_.get()
```

<a id="sym-1774203"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 148 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(const T & t)
```

AST · строки 148–148

```
148 Инициализирует — : t_(t)
148 Пустое тело функции.
```

<a id="sym-1774204"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 149 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(T && t)
```

AST · строки 149–149

```
149 Инициализирует — : t_(std::move(t))
149 Пустое тело функции.
```

<a id="sym-1774205"></a>

## base::cef_internal::OwnedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 150 · function

```
T & base::cef_internal::OwnedRefWrapper::get() const
```

Границы Ctags · строки 150–150

```
150 Возвращает t_
```

<a id="sym-1774206"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 182 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(T && scoper)
```

AST · строки 182–183

```
183 Инициализирует — : is_valid_(true), scoper_(std::move(scoper))
183 Пустое тело функции.
```

<a id="sym-1774207"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 184 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(PassedWrapper && other)
```

AST · строки 184–185

```
185 Инициализирует — : is_valid_(other.is_valid_), scoper_(std::move(other.scoper_))
185 Пустое тело функции.
```

<a id="sym-1774208"></a>

## base::cef_internal::PassedWrapper::Take

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 186 · function

```
T base::cef_internal::PassedWrapper::Take() const
```

AST · строки 186–190

```
187 Вызывает CHECK(is_valid_)
188 Записывает в is_valid_ значение false
189 Возвращает std::move(scoper_)
```

<a id="sym-1774209"></a>

## base::cef_internal::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 201 · function

```
decltype(auto) base::cef_internal::Unwrap(T && o)
```

AST · строки 201–203

```
202 Возвращает Unwrapper<T>::Unwrap(std::forward<T>(o))
```

<a id="sym-1774210"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 412 · function

```
ExtractReturnType<RunType> base::cef_internal::FunctorTraits::Invoke(RunFunctor && functor,RunArgs &&...args)
```

AST · строки 412–415

```
414 Возвращает std::forward<RunFunctor>(functor)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774211"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 427 · function

```
R base::cef_internal::FunctorTraits::Invoke(Function && function,RunArgs &&...args)
```

AST · строки 427–429

```
428 Возвращает std::forward<Function>(function)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774212"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 443 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__stdcall * function)(Args...),RunArgs &&...args)
```

AST · строки 443–445

```
444 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1774213"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 457 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__fastcall * function)(Args...),RunArgs &&...args)
```

AST · строки 457–459

```
458 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1774214"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 487 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 487–496

```
494 Объявляет — __attribute__((objc_precise_lifetime)) R (^scoped_block)(Args...) = block;
495 Возвращает scoped_block(std::forward<RunArgs>(args)...)
```

<a id="sym-1774215"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 509 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 509–515

```
513 Объявляет — base::mac::ScopedBlock<R (^)(Args...)> scoped_block(block);
514 Возвращает scoped_block.get()(std::forward<RunArgs>(args)...)
```

<a id="sym-1774216"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 530 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 530–534

```
533 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774217"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 546 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 546–550

```
549 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774218"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 564 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 564–568

```
567 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774219"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 580 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 580–584

```
583 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1774220"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 613 · function

```
void base::cef_internal::FunctorTraits::Invoke(IgnoreResultType && ignore_result_helper,RunArgs &&...args)
```

AST · строки 613–618

```
615 Вызывает FunctorTraits<T>::Invoke( std::forward<IgnoreResultType>(ignore_result_helper).functor_, std::forward<RunArgs>(args)...)
```

<a id="sym-1774221"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 630 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 630–634

```
631 Вызывает DCHECK(!callback.is_null())
632 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1774222"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 646 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 646–650

```
647 Вызывает DCHECK(!callback.is_null())
648 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1774223"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 670 · function

```
ReturnType base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,RunArgs &&...args)
```

AST · строки 670–674

```
671 Операция — using Traits = MakeFunctorTraits<Functor>;
672 Возвращает Traits::Invoke(std::forward<Functor>(functor), std::forward<RunArgs>(args)...)
```

<a id="sym-1774224"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 686 · function

```
void base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,BoundWeakPtr && weak_ptr,RunArgs &&...args)
```

AST · строки 686–696

```
689 Если (!weak_ptr)
690   Завершает вызов без значения
692 Операция — using Traits = MakeFunctorTraits<Functor>;
693 Вызывает Traits::Invoke(std::forward<Functor>(functor), std::forward<BoundWeakPtr>(weak_ptr), std::forward<RunArgs>(args)...)
```

<a id="sym-1774225"></a>

## base::cef_internal::Invoker::RunOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 707 · function

```
R base::cef_internal::Invoker::RunOnce(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 707–719

```
712 Объявляет — StorageType* storage = static_cast<StorageType*>(base);
713 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
715 Возвращает RunImpl(std::move(storage->functor_), std::move(storage->bound_args_), std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1774226"></a>

## base::cef_internal::Invoker::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 721 · function

```
R base::cef_internal::Invoker::Run(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 721–731

```
725 Объявляет — const StorageType* storage = static_cast<StorageType*>(base);
726 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
728 Возвращает RunImpl(storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1774227"></a>

## base::cef_internal::Invoker::RunImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 735 · function

```
R base::cef_internal::Invoker::RunImpl(Functor && functor,BoundArgsTuple && bound,std::index_sequence<indices...>,UnboundArgs &&...unbound_args)
```

AST · строки 735–750

```
739 Объявляет — static constexpr bool is_method = MakeFunctorTraits<Functor>::is_method;
741 Операция — using DecayedArgsTuple = std::decay_t<BoundArgsTuple>;
742 Объявляет — static constexpr bool is_weak_call = IsWeakMethod<is_method, std::tuple_element_t<indices, DecayedArgsTuple>...>();
746 Возвращает InvokeHelper<is_weak_call, R>::MakeItSo( std::forward<Functor>(functor), Unwrap(std::get<indices>(std::forward<BoundArgsTuple>(bound)))..., std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1774228"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 783 · function

```
std::enable_if_t<FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor & functor)
```

Возвращает результат применения оператора ! к functor.

AST · строки 783–786

```
785 Возвращает !functor
```

<a id="sym-1774229"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 789 · function

```
std::enable_if_t<!FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 789–792

```
791 Возвращает false
```

<a id="sym-1774230"></a>

## base::cef_internal::QueryCancellationTraitsImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 796 · function

```
bool base::cef_internal::QueryCancellationTraitsImpl(BindStateBase::CancellationQueryMode mode,const Functor & functor,const BoundArgsTuple & bound_args,std::index_sequence<indices...>)
```

AST · строки 796–810

```
800 Выбор ветви — switch (mode)
801   Ветка BindStateBase::IS_CANCELLED
802     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::IsCancelled( functor, std::get<indices>(bound_args)...)
804   Ветка BindStateBase::MAYBE_VALID
805     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::MaybeValid( functor, std::get<indices>(bound_args)...)
808 Вызывает NOTREACHED()
809 Возвращает false
```

<a id="sym-1774231"></a>

## base::cef_internal::QueryCancellationTraits

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 815 · function

```
bool base::cef_internal::QueryCancellationTraits(const BindStateBase * base,BindStateBase::CancellationQueryMode mode)
```

AST · строки 815–823

```
817 Объявляет — const BindStateType* storage = static_cast<const BindStateType*>(base);
818 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
820 Возвращает QueryCancellationTraitsImpl( mode, storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>())
```

<a id="sym-1774232"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 831 · function

```
std::enable_if_t<!(MakeFunctorTraits<Functor>::is_method && std::is_pointer<std::decay_t<Receiver>>::value && IsRefCountedType<std::remove_pointer_t<std::decay_t<Receiver>>>::value)> base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 831–831

```
831 Пустое тело функции.
```

<a id="sym-1774233"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 834 · function

```
void base::cef_internal::BanUnconstructedRefCountedReceiver()
```

AST · строки 834–834

```
834 Пустое тело функции.
```

<a id="sym-1774234"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 842 · function

```
base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 842–873

```
843 Вызывает DCHECK(receiver)
868 Операция — DCHECK(receiver->HasAtLeastOneRef()) << "base::Bind{Once,Repeating}() refuses to create the first reference " "to ref-counted objects. That typically happens around PostTask() in " "their constructor, and such objects can be destroyed before `new` " "returns if the task resolves fast enough."
```

<a id="sym-1774235"></a>

## base::cef_internal::BindState::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 884 · function

```
BindState * base::cef_internal::BindState::Create(BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 884–897

```
889 Вызывает BanUnconstructedRefCountedReceiver<ForwardFunctor>(bound_args...)
894 Возвращает new BindState(IsCancellable{}, invoke_func, std::forward<ForwardFunctor>(functor), std::forward<ForwardBoundArgs>(bound_args)...)
```

<a id="sym-1774236"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 907 · function

```
base::cef_internal::BindState::BindState(std::true_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 907–925

```
911 Инициализирует — : BindStateBase(invoke_func, &Destroy, &QueryCancellationTraits<BindState>), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
920 Если (is_nested_callback)
921   Вызывает CHECK(!IsNull(functor_))
922 Иначе
923   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1774237"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 928 · function

```
base::cef_internal::BindState::BindState(std::false_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 928–941

```
932 Инициализирует — : BindStateBase(invoke_func, &Destroy), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
936 Если (is_nested_callback)
937   Вызывает CHECK(!IsNull(functor_))
938 Иначе
939   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1774238"></a>

## base::cef_internal::BindState::~BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 943 · prototype

```
base::cef_internal::BindState::~BindState()
```

Явное объявление · строки 943–943

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774239"></a>

## base::cef_internal::BindState::Destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 945 · function

```
void base::cef_internal::BindState::Destroy(const BindStateBase * self)
```

AST · строки 945–947

```
946 Операция — delete static_cast<const BindState*>(self)
```

<a id="sym-1774240"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1215 · function

```
auto base::cef_internal::GetInvokeFunc(std::true_type)
```

AST · строки 1215–1217

```
1216 Возвращает Invoker::RunOnce
```

<a id="sym-1774241"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1220 · function

```
auto base::cef_internal::GetInvokeFunc(std::false_type)
```

AST · строки 1220–1222

```
1221 Возвращает Invoker::Run
```

<a id="sym-1774242"></a>

## base::cef_internal::BindImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1227 · function

```
decltype(auto) base::cef_internal::BindImpl(Functor && functor,Args &&...args)
```

AST · строки 1227–1260

```
1231 Объявляет — static constexpr bool kIsOnce = IsOnceCallback<CallbackT<void()>>::value;
1232 Операция — using Helper = BindTypeHelper<Functor, Args...>;
1233 Операция — using FunctorTraits = typename Helper::FunctorTraits;
1234 Операция — using BoundArgsList = typename Helper::BoundArgsList;
1235 Операция — using UnwrappedArgsList = MakeUnwrappedTypeList<kIsOnce, FunctorTraits::is_method, Args&&...>;
1237 Операция — using BoundParamsList = typename Helper::BoundParamsList;
1238 Операция — static_assert( AssertBindArgsValidity<std::make_index_sequence<Helper::num_bounds>, BoundArgsList, UnwrappedArgsList, BoundParamsList>::ok, "The bound args need to be convertible to the target params.");
1244 Операция — using BindState = MakeBindStateType<Functor, Args...>;
1245 Операция — using UnboundRunType = MakeUnboundRunType<Functor, Args...>;
1246 Операция — using Invoker = Invoker<BindState, UnboundRunType>;
1247 Операция — using CallbackType = CallbackT<UnboundRunType>;
1252 Операция — using PolymorphicInvoke = typename CallbackType::PolymorphicInvoke;
1253 Объявляет — PolymorphicInvoke invoke_func = GetInvokeFunc<Invoker>(std::bool_constant<kIsOnce>());
1256 Операция — using InvokeFuncStorage = BindStateBase::InvokeFuncStorage;
1257 Возвращает CallbackType(BindState::Create( reinterpret_cast<InvokeFuncStorage>(invoke_func), std::forward<Functor>(functor), std::forward<Args>(args)...))
```

<a id="sym-1774243"></a>

## base::MaybeValidTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1289 · function

```
bool base::MaybeValidTraits::MaybeValid(const T & o)
```

Возвращает результат o.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1291

```
1290 Возвращает o.MaybeValid()
```

<a id="sym-1774244"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1300 · function

```
T && base::BindUnwrapTraits::Unwrap(T && o)
```

Границы Ctags · строки 1300–1302

```
1301 Возвращает std::forward<T>(o)
```

<a id="sym-1774245"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1307 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::UnretainedWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1309

```
1308 Возвращает o.get()
```

<a id="sym-1774246"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1314 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::RetainedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1316

```
1315 Возвращает o.get()
```

<a id="sym-1774247"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1321 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedWrapper<T,Deleter> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1323

```
1322 Возвращает o.get()
```

<a id="sym-1774248"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1328 · function

```
T & base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1328–1330

```
1329 Возвращает o.get()
```

<a id="sym-1774249"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1335 · function

```
T base::BindUnwrapTraits::Unwrap(const cef_internal::PassedWrapper<T> & o)
```

Возвращает результат o.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает o.Take()
```

<a id="sym-1774250"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1341 · function

```
T * base::BindUnwrapTraits::Unwrap(const Microsoft::WRL::ComPtr<T> & ptr)
```

Возвращает результат ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает ptr.Get()
```

<a id="sym-1774251"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1365 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor &,const Receiver & receiver,const Args &...)
```

Возвращает результат применения оператора ! к receiver.

AST · строки 1365–1369

```
1368 Возвращает !receiver
```

<a id="sym-1774252"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1372 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor &,const Receiver & receiver,const Args &...)
```

AST · строки 1372–1376

```
1375 Возвращает MaybeValidTraits<Receiver>::MaybeValid(receiver)
```

<a id="sym-1774253"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1386 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1388

```
1387 Возвращает functor.IsCancelled()
```

<a id="sym-1774254"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1391 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1391–1393

```
1392 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1774255"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1402 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1404

```
1403 Возвращает functor.IsCancelled()
```

<a id="sym-1774256"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_bind_internal.h, строка 1407 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1407–1409

```
1408 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1774257"></a>

## base::cef_internal::BindStateBaseRefCountTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 62 · prototype

```
void base::cef_internal::BindStateBaseRefCountTraits::Destruct(const BindStateBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774258"></a>

## base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 81 · prototype

```
base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE()
```

[Одноимённые определения макроса](macros.md#macro-1730)

<a id="sym-1774259"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 90 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(const BindStateBase &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774260"></a>

## base::cef_internal::BindStateBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 91 · prototype

```
BindStateBase & base::cef_internal::BindStateBase::operator =(const BindStateBase &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774261"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 94 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1774262"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 96 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *),bool (* query_cancellation_traits)(const BindStateBase *,CancellationQueryMode mode))
```

Реализация для этой записи пока не установлена.

<a id="sym-1774263"></a>

## base::cef_internal::BindStateBase::~BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 101 · prototype

```
base::cef_internal::BindStateBase::~BindStateBase()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774264"></a>

## base::cef_internal::BindStateBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 114 · function

```
bool base::cef_internal::BindStateBase::IsCancelled() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, IS_CANCELLED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает query_cancellation_traits_(this, IS_CANCELLED)
```

<a id="sym-1774265"></a>

## base::cef_internal::BindStateBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 118 · function

```
bool base::cef_internal::BindStateBase::MaybeValid() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, MAYBE_VALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает query_cancellation_traits_(this, MAYBE_VALID)
```

<a id="sym-1774266"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 140 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774267"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 141 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774268"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 143 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774269"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 144 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774270"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 146 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774271"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 147 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774272"></a>

## base::cef_internal::CallbackBase::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 150 · function

```
bool base::cef_internal::CallbackBase::is_null() const
```

Возвращает результат применения оператора ! к bind_state_.

AST · строки 150–150

```
150 Возвращает !bind_state_
```

<a id="sym-1774273"></a>

## base::cef_internal::CallbackBase::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 151 · function

```
base::cef_internal::CallbackBase::operator bool() const
```

Границы Ctags · строки 151–151

```
151 Возвращает !is_null()
```

<a id="sym-1774274"></a>

## base::cef_internal::CallbackBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 157 · prototype

```
bool base::cef_internal::CallbackBase::IsCancelled() const
```

Комментарий исходника

```
Returns true if the callback invocation will be nop due to an cancellation.
It's invalid to call this on uninitialized callback.

Must be called on the Callback's destination sequence.
```

<a id="sym-1774275"></a>

## base::cef_internal::CallbackBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 163 · prototype

```
bool base::cef_internal::CallbackBase::MaybeValid() const
```

Комментарий исходника

```
If this returns false, the callback invocation will be a nop due to a
cancellation. This may(!) still return true, even on a cancelled callback.

This function is thread-safe.
```

<a id="sym-1774276"></a>

## base::cef_internal::CallbackBase::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 166 · prototype

```
void base::cef_internal::CallbackBase::Reset()
```

Комментарий исходника

```
Returns the Callback into an uninitialized state.
```

<a id="sym-1774277"></a>

## base::cef_internal::CallbackBase::EqualsInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 178 · prototype

```
bool base::cef_internal::CallbackBase::EqualsInternal(const CallbackBase & other) const
```

Комментарий исходника

```
Returns true if this callback equals |other|. |other| may be null.
```

<a id="sym-1774278"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 180 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774279"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 184 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771490) · [вариант 2](symbols-1775.md#sym-1774284) · [вариант 3](symbols-1778.md#sym-1777067)

Комментарий исходника

```
Allow initializing of |bind_state_| via the constructor to avoid default
initialization of the scoped_refptr.
```

<a id="sym-1774280"></a>

## base::cef_internal::CallbackBase::polymorphic_invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 186 · function

```
InvokeFuncStorage base::cef_internal::CallbackBase::polymorphic_invoke() const
```

AST · строки 186–188

```
187 Возвращает bind_state_->polymorphic_invoke_
```

<a id="sym-1774281"></a>

## base::cef_internal::CallbackBase::~CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 193 · prototype

```
base::cef_internal::CallbackBase::~CallbackBase()
```

Комментарий исходника

```
Force the destructor to be instantiated inside this translation unit so
that our subclasses will not get inlined versions.  Avoids more template
bloat.
```

<a id="sym-1774282"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 198 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774283"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 199 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774284"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 200 · function

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_INTERNAL_CEF_CALLBACK_INTERNAL_H_
```

AST · строки 200–201

```
201 Инициализирует — : bind_state_(AdoptRef(bind_state))
201 Пустое тело функции.
```

<a id="sym-1774285"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 206 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774286"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 207 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(CallbackBaseCopyable && c)
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774287"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 208 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774288"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 209 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774289"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 212 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774290"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 213 · function

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(BindStateBase * bind_state)
```

AST · строки 213–214

```
214 Инициализирует — : CallbackBase(bind_state)
214 Пустое тело функции.
```

<a id="sym-1774291"></a>

## base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 215 · prototype

```
base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774292"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 235 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 235–241

```
236 Возвращает [](OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...); return std::move(c2).Run(); }
```

<a id="sym-1774293"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anond3999a500102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 237 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anond3999a500102(OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — []
238 Вызывает std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)
239 Возвращает std::move(c2).Run()
```

<a id="sym-1774294"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 263 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 263–269

```
264 Возвращает [](OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { return std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)); }
```

<a id="sym-1774295"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anond3999a500202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_callback_internal.h, строка 265 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anond3999a500202(OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — []
266 Возвращает std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...))
```

<a id="sym-1774296"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 57 · prototype

```
base::cef_internal::LockImpl::LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774297"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 59 · prototype

```
base::cef_internal::LockImpl::LockImpl(const LockImpl &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774298"></a>

## base::cef_internal::LockImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 60 · prototype

```
LockImpl & base::cef_internal::LockImpl::operator =(const LockImpl &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774299"></a>

## base::cef_internal::LockImpl::~LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 62 · prototype

```
base::cef_internal::LockImpl::~LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774300"></a>

## base::cef_internal::LockImpl::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 66 · prototype

```
bool base::cef_internal::LockImpl::Try()
```

Комментарий исходника

```
If the lock is not held, take it and return true.  If the lock is already
held by something else, immediately return false.
```

<a id="sym-1774301"></a>

## base::cef_internal::LockImpl::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 69 · prototype

```
void base::cef_internal::LockImpl::Lock()
```

Комментарий исходника

```
Take the lock, blocking until it is available if necessary.
```

<a id="sym-1774302"></a>

## base::cef_internal::LockImpl::Unlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 73 · prototype

```
void base::cef_internal::LockImpl::Unlock()
```

Комментарий исходника

```
Release the lock.  This must only be called by the lock's holder: after
a successful call to Try, or a call to Lock.
```

<a id="sym-1774303"></a>

## base::cef_internal::LockImpl::native_handle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_lock_impl.h, строка 78 · function

```
NativeHandle * base::cef_internal::LockImpl::native_handle()
```

Применяет унарный оператор & к native_handle_ и возвращает результат.

AST · строки 78–78

```
78 Возвращает &native_handle_
```

<a id="sym-1774304"></a>

## base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_thread_checker_impl.h, строка 50 · prototype

```
base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774305"></a>

## base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_thread_checker_impl.h, строка 51 · prototype

```
base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1774306"></a>

## base::cef_internal::ThreadCheckerImpl::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_thread_checker_impl.h, строка 53 · prototype

```
bool base::cef_internal::ThreadCheckerImpl::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774307"></a>

## base::cef_internal::ThreadCheckerImpl::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_thread_checker_impl.h, строка 58 · prototype

```
void base::cef_internal::ThreadCheckerImpl::DetachFromThread()
```

Комментарий исходника

```
Changes the thread that is checked for in CalledOnValidThread.  This may
be useful when an object may be created on one thread and then used
exclusively on another thread.
```

<a id="sym-1774308"></a>

## base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/internal/cef_thread_checker_impl.h, строка 61 · prototype

```
void base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1774309"></a>

## cef_execute_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 128 · prototype

```
CEF_EXPORT int cef_execute_process(const cef_main_args_t * args,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called from the application entry point function to
execute a secondary process. It can be used to run secondary processes from
the browser client executable (default behavior) or from a separate
executable specified by the cef_settings_t.browser_subprocess_path value. If
called for the browser process (identified by no "type" command-line value)
it will return immediately with a value of -1. If called for a recognized
secondary process it will block until the process should exit and then
return the process exit code. The |application| parameter may be NULL. The
|windows_sandbox_info| parameter is only used on Windows and may be NULL
(see cef_sandbox_win.h for details).
```

<a id="sym-1774310"></a>

## cef_initialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_initialize(const cef_main_args_t * args,const struct _cef_settings_t * settings,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called on the main application thread to initialize
the CEF browser process. The |application| parameter may be NULL. Returns
true (1) if initialization succeeds. Returns false (0) if initialization
fails or if early exit is desired (for example, due to process singleton
relaunch behavior). If this function returns false (0) then the application
should exit immediately without calling any other CEF functions except,
optionally, CefGetErrorCode. The |windows_sandbox_info| parameter is only
used on Windows and may be NULL (see cef_sandbox_win.h for details).
```

<a id="sym-1774311"></a>

## cef_get_exit_code

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_get_exit_code(void)
```

Комментарий исходника

```

This function can optionally be called on the main application thread after
CefInitialize to retrieve the initialization exit code. When CefInitialize
returns true (1) the exit code will be 0 (CEF_RESULT_CODE_NORMAL_EXIT).
Otherwise, see cef_resultcode_t for possible exit code values including
browser process initialization errors and normal early exit conditions (such
as CEF_RESULT_CODE_NORMAL_EXIT_PROCESS_NOTIFIED for process singleton
relaunch behavior).
```

<a id="sym-1774312"></a>

## cef_shutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 163 · prototype

```
CEF_EXPORT void cef_shutdown(void)
```

Комментарий исходника

```

This function should be called on the main application thread to shut down
the CEF browser process before the application exits. Do not call any other
CEF functions after calling this function.
```

<a id="sym-1774313"></a>

## cef_do_message_loop_work

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 180 · prototype

```
CEF_EXPORT void cef_do_message_loop_work(void)
```

Комментарий исходника

```

Perform a single iteration of CEF message loop processing. This function is
provided for cases where the CEF message loop must be integrated into an
existing application message loop. Use of this function is not recommended
for most users; use either the cef_run_message_loop() function or
cef_settings_t.multi_threaded_message_loop if possible. When using this
function care must be taken to balance performance against excessive CPU
usage. It is recommended to enable the cef_settings_t.external_message_pump
option when using this function so that
cef_browser_process_handler_t::on_schedule_message_pump_work() callbacks can
facilitate the scheduling process. This function should only be called on
the main application thread and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will not block.
```

<a id="sym-1774314"></a>

## cef_run_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 190 · prototype

```
CEF_EXPORT void cef_run_message_loop(void)
```

Комментарий исходника

```

Run the CEF message loop. Use this function instead of an application-
provided message loop to get the best balance between performance and CPU
usage. This function should only be called on the main application thread
and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will block until a quit message is received by the system.
```

<a id="sym-1774315"></a>

## cef_quit_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_app_capi.h, строка 197 · prototype

```
CEF_EXPORT void cef_quit_message_loop(void)
```

Комментарий исходника

```

Quit the CEF message loop that was started by calling
cef_run_message_loop(). This function should only be called on the main
application thread and only if cef_run_message_loop() was used.
```

<a id="sym-1774316"></a>

## _cef_browser_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 182 · prototype

```
_cef_browser_t::size_t(CEF_CALLBACK * get_frame_count)
```

Комментарий исходника

```

Returns the number of frames that currently exist.
```

<a id="sym-1774317"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 338 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) for this browser. If this browser is
wrapped in a cef_browser_view_t this function should be called on the
browser process UI thread and it will return the handle for the top-level
native window.
```

<a id="sym-1774318"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 347 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_opener_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) of the browser that opened this
browser. Will return NULL for non-popup browsers or if this browser is
wrapped in a cef_browser_view_t. This function can be used in combination
with custom handling of modal windows.
```

<a id="sym-1774319"></a>

## _cef_browser_host_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 978 · prototype

```
_cef_browser_host_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this browser (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1774320"></a>

## cef_browser_host_create_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 992 · prototype

```
CEF_EXPORT int cef_browser_host_create_browser(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
All values will be copied internally and the actual window (if any) will be
created on the UI thread. If |request_context| is NULL the global request
context will be used. This function can be called on any browser process
thread and will not block. The optional |extra_info| parameter provides an
opportunity to specify extra information specific to the created browser
that will be passed to cef_render_process_handler_t::on_browser_created() in
the render process.
```

<a id="sym-1774321"></a>

## cef_browser_host_create_browser_sync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_browser_capi.h, строка 1008 · prototype

```
CEF_EXPORT cef_browser_t * cef_browser_host_create_browser_sync(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
If |request_context| is NULL the global request context will be used. This
function can only be called on the browser process UI thread. The optional
|extra_info| parameter provides an opportunity to specify extra information
specific to the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1774322"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_command_line_capi.h, строка 118 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_command_line_string)
```

Комментарий исходника

```

Constructs and returns the represented command line string. Use this
function cautiously because quoting behavior is unclear.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774323"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_command_line_capi.h, строка 125 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_program)
```

Комментарий исходника

```

Get the program part of the command line string (the first item).

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774324"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_command_line_capi.h, строка 150 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_switch_value)
```

Комментарий исходника

```

Returns the value associated with the given switch. If the switch has no
value or isn't present this function returns the NULL string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774325"></a>

## cef_command_line_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_command_line_capi.h, строка 203 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_create(void)
```

Комментарий исходника

```

Create a new cef_command_line_t instance.
```

<a id="sym-1774326"></a>

## cef_command_line_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_command_line_capi.h, строка 209 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_get_global(void)
```

Комментарий исходника

```

Returns the singleton global cef_command_line_t object. The returned object
will be read-only.
```

<a id="sym-1774327"></a>

## _cef_context_menu_params_t::cef_context_menu_type_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 233 · prototype

```
_cef_context_menu_params_t::cef_context_menu_type_flags_t(CEF_CALLBACK * get_type_flags)
```

Комментарий исходника

```

Returns flags representing the type of node that the context menu was
invoked on.
```

<a id="sym-1774328"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 241 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Returns the URL of the link, if any, that encloses the node that the
context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774329"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 249 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_unfiltered_link_url)
```

Комментарий исходника

```

Returns the link URL, if any, to be used ONLY for "copy link address". We
don't validate this field in the frontend process.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774330"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 258 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_source_url)
```

Комментарий исходника

```

Returns the source URL, if any, for the element that the context menu was
invoked on. Example of elements with source URLs are img, audio, and
video.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774331"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 273 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_title_text)
```

Комментарий исходника

```

Returns the title text or the alt text if the context menu was invoked on
an image.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774332"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 281 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_page_url)
```

Комментарий исходника

```

Returns the URL of the top level page that the context menu was invoked
on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774333"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 288 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_url)
```

Комментарий исходника

```

Returns the URL of the subframe that the context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774334"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 296 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_charset)
```

Комментарий исходника

```

Returns the character encoding of the subframe that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774335"></a>

## _cef_context_menu_params_t::cef_context_menu_media_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 302 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_type_t(CEF_CALLBACK * get_media_type)
```

Комментарий исходника

```

Returns the type of context node that the context menu was invoked on.
```

<a id="sym-1774336"></a>

## _cef_context_menu_params_t::cef_context_menu_media_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 309 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_state_flags_t(CEF_CALLBACK * get_media_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the media element, if
any, that the context menu was invoked on.
```

<a id="sym-1774337"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 317 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_text)
```

Комментарий исходника

```

Returns the text of the selection, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774338"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 325 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_misspelled_word)
```

Комментарий исходника

```

Returns the text of the misspelled word, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774339"></a>

## _cef_context_menu_params_t::cef_context_menu_edit_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_context_menu_handler_capi.h, строка 353 · prototype

```
_cef_context_menu_params_t::cef_context_menu_edit_state_flags_t(CEF_CALLBACK * get_edit_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the editable node, if
any, that the context menu was invoked on.
```

<a id="sym-1774340"></a>

## cef_cookie_manager_get_global_manager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_cookie_capi.h, строка 132 · prototype

```
CEF_EXPORT cef_cookie_manager_t * cef_cookie_manager_get_global_manager(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the global cookie manager. By default data will be stored at
cef_settings_t.cache_path if specified or in memory otherwise. If |callback|
is non-NULL it will be executed asnychronously on the UI thread after the
manager's storage has been initialized. Using this function is equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>GetDefaultCookieManager().
```

<a id="sym-1774341"></a>

## cef_crash_reporting_enabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_crash_util_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_crash_reporting_enabled(void)
```

Комментарий исходника

```

Crash reporting is configured using an INI-style config file named
"crash_reporter.cfg". On Windows and Linux this file must be placed next to
the main application executable. On macOS this file must be placed in the
top-level app bundle Resources directory (e.g.
"<appname>.app/Contents/Resources"). File contents are as follows:

<pre>
# Comments start with a hash character and must be on their own line.

[Config]
ProductName=<Value of the "prod" crash key; defaults to "cef">
ProductVersion=<Value of the "ver" crash key; defaults to the CEF version>
AppName=<Windows only; App-specific folder name component for storing crash
information; default to "CEF">
ExternalHandler=<Windows only; Name of the external handler exe to use
instead of re-launching the main exe; default to empty>
BrowserCrashForwardingEnabled=<macOS only; True if browser process crashes
should be forwarded to the system crash
reporter; default to false>
ServerURL=<crash server URL; default to empty>
RateLimitEnabled=<True if uploads should be rate limited; default to true>
MaxUploadsPerDay=<Max uploads per 24 hours, used if rate limit is enabled;
default to 5>
MaxDatabaseSizeInMb=<Total crash report disk usage greater than this value
will cause older reports to be deleted; default to 20>
MaxDatabaseAgeInDays=<Crash reports older than this value will be deleted;
default to 5>

[CrashKeys]
my_key1=<small|medium|large>
my_key2=<small|medium|large>
</pre>

<b>Config section:</b>

If "ProductName" and/or "ProductVersion" are set then the specified values
will be included in the crash dump metadata. On macOS if these values are
set to NULL then they will be retrieved from the Info.plist file using the
"CFBundleName" and "CFBundleShortVersionString" keys respectively.

If "AppName" is set on Windows then crash report information (metrics,
database and dumps) will be stored locally on disk under the
"C:\Users\[CurrentUser]\AppData\Local\[AppName]\User Data" folder. On other
platforms the cef_settings_t.root_cache_path value will be used.

If "ExternalHandler" is set on Windows then the specified exe will be
launched as the crashpad-handler instead of re-launching the main process
exe. The value can be an absolute path or a path relative to the main exe
directory. On Linux the cef_settings_t.browser_subprocess_path value will be
used. On macOS the existing subprocess app bundle will be used.

If "BrowserCrashForwardingEnabled" is set to true (1) on macOS then browser
process crashes will be forwarded to the system crash reporter. This results
in the crash UI dialog being displayed to the user and crash reports being
logged under "~/Library/Logs/DiagnosticReports". Forwarding of crash reports
from non-browser processes and Debug builds is always disabled.

If "ServerURL" is set then crashes will be uploaded as a multi-part POST
request to the specified URL. Otherwise, reports will only be stored locally
on disk.

If "RateLimitEnabled" is set to true (1) then crash report uploads will be
rate limited as follows:
1. If "MaxUploadsPerDay" is set to a positive value then at most the
specified number of crashes will be uploaded in each 24 hour period.
2. If crash upload fails due to a network or server error then an
incremental backoff delay up to a maximum of 24 hours will be applied
for retries.
3. If a backoff delay is applied and "MaxUploadsPerDay" is > 1 then the
"MaxUploadsPerDay" value will be reduced to 1 until the client is
restarted. This helps to avoid an upload flood when the network or
server error is resolved.
Rate limiting is not supported on Linux.

If "MaxDatabaseSizeInMb" is set to a positive value then crash report
storage on disk will be limited to that size in megabytes. For example, on
Windows each dump is about 600KB so a "MaxDatabaseSizeInMb" value of 20
equates to about 34 crash reports stored on disk. Not supported on Linux.

If "MaxDatabaseAgeInDays" is set to a positive value then crash reports
older than the specified age in days will be deleted. Not supported on
Linux.

<b>CrashKeys section:</b>

A maximum of 26 crash keys of each size can be specified for use by the
application. Crash key values will be truncated based on the specified size
(small = 64 bytes, medium = 256 bytes, large = 1024 bytes). The value of
crash keys can be set from any thread or process using the
CefSetCrashKeyValue function. These key/value pairs will be sent to the
crash server along with the crash dump file.
```

<a id="sym-1774342"></a>

## cef_set_crash_key_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_crash_util_capi.h, строка 147 · prototype

```
CEF_EXPORT void cef_set_crash_key_value(const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Sets or clears a specific key-value pair from the crash metadata.
```

<a id="sym-1774343"></a>

## _cef_domdocument_t::cef_dom_document_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 86 · prototype

```
_cef_domdocument_t::cef_dom_document_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the document type.
```

<a id="sym-1774344"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 111 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title of an HTML document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774345"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 147 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_markup)
```

Комментарий исходника

```

Returns the contents of this selection as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774346"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 154 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_text)
```

Комментарий исходника

```

Returns the contents of this selection as text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774347"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 161 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_base_url)
```

Комментарий исходника

```

Returns the base URL for the document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774348"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 169 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_complete_url)
```

Комментарий исходника

```

Returns a complete URL based on the document base URL and the specified
partial URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774349"></a>

## _cef_domnode_t::cef_dom_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 187 · prototype

```
_cef_domnode_t::cef_dom_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the type for this node.
```

<a id="sym-1774350"></a>

## _cef_domnode_t::cef_dom_form_control_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 212 · prototype

```
_cef_domnode_t::cef_dom_form_control_type_t(CEF_CALLBACK * get_form_control_element_type)
```

Комментарий исходника

```

Returns the type of this form control element node.
```

<a id="sym-1774351"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 226 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774352"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 232 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the value of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774353"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 244 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_as_markup)
```

Комментарий исходника

```

Returns the contents of this node as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774354"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 291 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_tag_name)
```

Комментарий исходника

```

Returns the tag name of this element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774355"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 309 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_attribute)
```

Комментарий исходника

```

Returns the element attribute named |attrName|.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774356"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 331 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_inner_text)
```

Комментарий исходника

```

Returns the inner text of the element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774357"></a>

## _cef_domnode_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_dom_capi.h, строка 338 · prototype

```
_cef_domnode_t::cef_rect_t(CEF_CALLBACK * get_element_bounds)
```

Комментарий исходника

```

Returns the bounds of the element in device pixels. Use
"window.devicePixelRatio" to convert to/from CSS pixels.
```

<a id="sym-1774358"></a>

## _cef_download_item_t::cef_download_interrupt_reason_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 87 · prototype

```
_cef_download_item_t::cef_download_interrupt_reason_t(CEF_CALLBACK * get_interrupt_reason)
```

Комментарий исходника

```

Returns the most recent interrupt reason.
```

<a id="sym-1774359"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 93 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_current_speed)
```

Комментарий исходника

```

Returns a simple speed estimate in bytes/s.
```

<a id="sym-1774360"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 104 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_total_bytes)
```

Комментарий исходника

```

Returns the total number of bytes.
```

<a id="sym-1774361"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 109 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_received_bytes)
```

Комментарий исходника

```

Returns the number of received bytes.
```

<a id="sym-1774362"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 114 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_start_time)
```

Комментарий исходника

```

Returns the time that the download started.
```

<a id="sym-1774363"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 120 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_end_time)
```

Комментарий исходника

```

Returns the time that the download ended.
```

<a id="sym-1774364"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 126 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_full_path)
```

Комментарий исходника

```

Returns the full path to the downloaded or downloading file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774365"></a>

## _cef_download_item_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 132 · prototype

```
_cef_download_item_t::uint32_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this download.
```

<a id="sym-1774366"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 138 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774367"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 145 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL before any redirections.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774368"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 152 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_suggested_file_name)
```

Комментарий исходника

```

Returns the suggested file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774369"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 159 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_content_disposition)
```

Комментарий исходника

```

Returns the content disposition.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774370"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_download_item_capi.h, строка 166 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Returns the mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774371"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 90 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Return the link URL that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774372"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 97 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_title)
```

Комментарий исходника

```

Return the title associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774373"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 104 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_metadata)
```

Комментарий исходника

```

Return the metadata, if any, associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774374"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 111 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_text)
```

Комментарий исходника

```

Return the plain text fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774375"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 118 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_html)
```

Комментарий исходника

```

Return the text/html fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774376"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 126 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_base_url)
```

Комментарий исходника

```

Return the base URL that the fragment came from. This value is used for
resolving relative URLs and may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774377"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 133 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Return the name of the file being dragged out of the browser window.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774378"></a>

## _cef_drag_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 142 · prototype

```
_cef_drag_data_t::size_t(CEF_CALLBACK * get_file_contents)
```

Комментарий исходника

```

Write the contents of the file being dragged out of the web view into
|writer|. Returns the number of bytes sent to |writer|. If |writer| is
NULL this function will return the size of the file contents in bytes.
Call get_file_name() to get a suggested name for the file.
```

<a id="sym-1774379"></a>

## _cef_drag_data_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 223 · prototype

```
_cef_drag_data_t::cef_point_t(CEF_CALLBACK * get_image_hotspot)
```

Комментарий исходника

```

Get the image hotspot (drag start location relative to image dimensions).
```

<a id="sym-1774380"></a>

## cef_drag_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_drag_data_capi.h, строка 234 · prototype

```
CEF_EXPORT cef_drag_data_t * cef_drag_data_create(void)
```

Комментарий исходника

```

Create a new cef_drag_data_t object.
```

<a id="sym-1774381"></a>

## cef_create_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 55 · prototype

```
CEF_EXPORT int cef_create_directory(const cef_string_t * full_path)
```

Комментарий исходника

```

Creates a directory and all parent directories if they don't already exist.
Returns true (1) on successful creation or if the directory already exists.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1774382"></a>

## cef_get_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 65 · prototype

```
CEF_EXPORT int cef_get_temp_directory(cef_string_t * temp_dir)
```

Комментарий исходника

```

Get the temporary directory provided by the system.

WARNING: In general, you should use the temp directory variants below
instead of this function. Those variants will ensure that the proper
permissions are set so that other users on the system can't edit them while
they're open (which could lead to security issues).
```

<a id="sym-1774383"></a>

## cef_create_new_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 74 · prototype

```
CEF_EXPORT int cef_create_new_temp_directory(const cef_string_t * prefix,cef_string_t * new_temp_path)
```

Комментарий исходника

```

Creates a new directory. On Windows if |prefix| is provided the new
directory name is in the format of "prefixyyyy". Returns true (1) on success
and sets |new_temp_path| to the full path of the directory that was created.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1774384"></a>

## cef_create_temp_directory_in_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 85 · prototype

```
CEF_EXPORT int cef_create_temp_directory_in_directory(const cef_string_t * base_dir,const cef_string_t * prefix,cef_string_t * new_dir)
```

Комментарий исходника

```

Creates a directory within another directory. Extra characters will be
appended to |prefix| to ensure that the new directory does not have the same
name as an existing directory. Returns true (1) on success and sets
|new_dir| to the full path of the directory that was created. The directory
is only readable by the current user. Calling this function on the browser
process UI or IO threads is not allowed.
```

<a id="sym-1774385"></a>

## cef_directory_exists

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 94 · prototype

```
CEF_EXPORT int cef_directory_exists(const cef_string_t * path)
```

Комментарий исходника

```

Returns true (1) if the given path exists and is a directory. Calling this
function on the browser process UI or IO threads is not allowed.
```

<a id="sym-1774386"></a>

## cef_delete_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 105 · prototype

```
CEF_EXPORT int cef_delete_file(const cef_string_t * path,int recursive)
```

Комментарий исходника

```

Deletes the given path whether it's a file or a directory. If |path| is a
directory all contents will be deleted.  If |recursive| is true (1) any sub-
directories and their contents will also be deleted (equivalent to executing
"rm -rf", so use with caution). On POSIX environments if |path| is a
symbolic link then only the symlink will be deleted. Returns true (1) on
successful deletion or if |path| does not exist. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1774387"></a>

## cef_zip_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 113 · prototype

```
CEF_EXPORT int cef_zip_directory(const cef_string_t * src_dir,const cef_string_t * dest_file,int include_hidden_files)
```

Комментарий исходника

```

Writes the contents of |src_dir| into a zip archive at |dest_file|. If
|include_hidden_files| is true (1) files starting with "." will be included.
Returns true (1) on success.  Calling this function on the browser process
UI or IO threads is not allowed.
```

<a id="sym-1774388"></a>

## cef_load_crlsets_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_file_util_capi.h, строка 126 · prototype

```
CEF_EXPORT void cef_load_crlsets_file(const cef_string_t * path)
```

Комментарий исходника

```

Loads the existing "Certificate Revocation Lists" file that is managed by
Google Chrome. This file can generally be found in Chrome's User Data
directory (e.g. "C:\Users\[User]\AppData\Local\Google\Chrome\User Data\" on
Windows) and is updated periodically by Chrome's component updater service.
Must be called in the browser process after the context has been
initialized. See https://dev.chromium.org/Home/chromium-security/crlsets for
background.
```

<a id="sym-1774389"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_frame_capi.h, строка 178 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name for this frame. If the frame has an assigned name (for
example, set via the iframe "name" attribute) then that value will be
returned. Otherwise a unique name will be constructed based on the frame
parent hierarchy. The main (top-level) frame will always have an NULL name
value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774390"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_frame_capi.h, строка 185 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this frame or NULL if the
underlying frame does not yet exist.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774391"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_frame_capi.h, строка 198 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL currently loaded in this frame.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774392"></a>

## cef_is_rtl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_i18n_util_capi.h, строка 52 · prototype

```
CEF_EXPORT int cef_is_rtl(void)
```

Комментарий исходника

```

Returns true (1) if the application text direction is right-to-left.
```

<a id="sym-1774393"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_image_capi.h, строка 115 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_width)
```

Комментарий исходника

```

Returns the image width in density independent pixel (DIP) units.
```

<a id="sym-1774394"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_image_capi.h, строка 120 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_height)
```

Комментарий исходника

```

Returns the image height in density independent pixel (DIP) units.
```

<a id="sym-1774395"></a>

## cef_image_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_image_capi.h, строка 200 · prototype

```
CEF_EXPORT cef_image_t * cef_image_create(void)
```

Комментарий исходника

```

Create a new cef_image_t. It will initially be NULL. Use the Add*()
functions to add representations at different scale factors.
```

<a id="sym-1774396"></a>

## cef_media_router_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 120 · prototype

```
CEF_EXPORT cef_media_router_t * cef_media_router_get_global(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the MediaRouter object associated with the global request context.
If |callback| is non-NULL it will be executed asnychronously on the UI
thread after the manager's storage has been initialized. Equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>get_media_router().
```

<a id="sym-1774397"></a>

## _cef_media_route_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 186 · prototype

```
_cef_media_route_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this route.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774398"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 252 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774399"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 258 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774400"></a>

## _cef_media_sink_t::cef_media_sink_icon_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 263 · prototype

```
_cef_media_sink_t::cef_media_sink_icon_type_t(CEF_CALLBACK * get_icon_type)
```

Комментарий исходника

```

Returns the icon type for this sink.
```

<a id="sym-1774401"></a>

## _cef_media_source_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_media_router_capi.h, строка 325 · prototype

```
_cef_media_source_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID (media source URN or URL) for this source.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774402"></a>

## _cef_menu_model_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 75 · prototype

```
_cef_menu_model_t::size_t(CEF_CALLBACK * get_count)
```

Комментарий исходника

```

Returns the number of items in this menu.
```

<a id="sym-1774403"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 195 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label)
```

Комментарий исходника

```

Returns the label for the specified |command_id| or NULL if not found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774404"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 203 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label_at)
```

Комментарий исходника

```

Returns the label at the specified |index| or NULL if not found due to
invalid range or the index being a separator.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774405"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 224 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the item type for the specified |command_id|.
```

<a id="sym-1774406"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 230 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type_at)
```

Комментарий исходника

```

Returns the item type at the specified |index|.
```

<a id="sym-1774407"></a>

## cef_menu_model_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_menu_model_capi.h, строка 510 · prototype

```
CEF_EXPORT cef_menu_model_t * cef_menu_model_create(struct _cef_menu_model_delegate_t * delegate)
```

Комментарий исходника

```

Create a new MenuModel with the specified |delegate|.
```

<a id="sym-1774408"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 70 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the actual URL of the page. For some pages this may be data: URL
or similar. Use get_display_url() to return a display-friendly version.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774409"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 77 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_display_url)
```

Комментарий исходника

```

Returns a display-friendly version of the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774410"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 85 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL that was entered by the user before any
redirects.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774411"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 92 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title set by the page. This value may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774412"></a>

## _cef_navigation_entry_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 99 · prototype

```
_cef_navigation_entry_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Returns the transition type which indicates what the user did to move to
this page from the previous page.
```

<a id="sym-1774413"></a>

## _cef_navigation_entry_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_navigation_entry_capi.h, строка 112 · prototype

```
_cef_navigation_entry_t::cef_basetime_t(CEF_CALLBACK * get_completion_time)
```

Комментарий исходника

```

Returns the time for the last known successful navigation completion. A
navigation may be completed more than once if the page is reloaded. May be
0 if the navigation has not yet completed.
```

<a id="sym-1774414"></a>

## cef_add_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_origin_whitelist_capi.h, строка 86 · prototype

```
CEF_EXPORT int cef_add_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Add an entry to the cross-origin access whitelist.

The same-origin policy restricts how scripts hosted from different origins
(scheme + domain + port) can communicate. By default, scripts can only
access resources with the same origin. Scripts hosted on the HTTP and HTTPS
schemes (but no other schemes) can use the "Access-Control-Allow-Origin"
header to allow cross-origin requests. For example,
https://source.example.com can make XMLHttpRequest requests on
http://target.example.com if the http://target.example.com request returns
an "Access-Control-Allow-Origin: https://source.example.com" response
header.

Scripts in separate frames or iframes and hosted from the same protocol and
domain suffix can execute cross-origin JavaScript if both pages set the
document.domain value to the same domain suffix. For example,
scheme://foo.example.com and scheme://bar.example.com can communicate using
JavaScript if both domains set document.domain="example.com".

This function is used to allow access to origins that would otherwise
violate the same-origin policy. Scripts hosted underneath the fully
qualified |source_origin| URL (like http://www.example.com) will be allowed
access to all resources hosted on the specified |target_protocol| and
|target_domain|. If |target_domain| is non-NULL and
|allow_target_subdomains| is false (0) only exact domain matches will be
allowed. If |target_domain| contains a top- level domain component (like
"example.com") and |allow_target_subdomains| is true (1) sub-domain matches
will be allowed. If |target_domain| is NULL and |allow_target_subdomains| if
true (1) all domains and IP addresses will be allowed.

This function cannot be used to bypass the restrictions on local or display
isolated schemes. See the comments on CefRegisterCustomScheme for more
information.

This function may be called on any thread. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1774415"></a>

## cef_remove_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_origin_whitelist_capi.h, строка 96 · prototype

```
CEF_EXPORT int cef_remove_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Remove an entry from the cross-origin access whitelist. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1774416"></a>

## cef_clear_cross_origin_whitelist

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_origin_whitelist_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_clear_cross_origin_whitelist(void)
```

Комментарий исходника

```

Remove all entries from the cross-origin access whitelist. Returns false (0)
if the whitelist cannot be accessed.
```

<a id="sym-1774417"></a>

## cef_resolve_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_resolve_url(const cef_string_t * base_url,const cef_string_t * relative_url,cef_string_t * resolved_url)
```

Комментарий исходника

```

Combines specified |base_url| and |relative_url| into |resolved_url|.
Returns false (0) if one of the URLs is NULL or invalid.
```

<a id="sym-1774418"></a>

## cef_parse_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 61 · prototype

```
CEF_EXPORT int cef_parse_url(const cef_string_t * url,struct _cef_urlparts_t * parts)
```

Комментарий исходника

```

Parse the specified |url| into its component parts. Returns false (0) if the
URL is NULL or invalid.
```

<a id="sym-1774419"></a>

## cef_create_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 69 · prototype

```
CEF_EXPORT int cef_create_url(const struct _cef_urlparts_t * parts,cef_string_t * url)
```

Комментарий исходника

```

Creates a URL from the specified |parts|, which must contain a non-NULL spec
or a non-NULL host and path (at a minimum), but not both. Returns false (0)
if |parts| isn't initialized as described.
```

<a id="sym-1774420"></a>

## cef_format_url_for_security_display

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 84 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_format_url_for_security_display(const cef_string_t * origin_url)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774421"></a>

## cef_get_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 92 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_get_mime_type(const cef_string_t * extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774422"></a>

## cef_get_extensions_for_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 100 · prototype

```
CEF_EXPORT void cef_get_extensions_for_mime_type(const cef_string_t * mime_type,cef_string_list_t extensions)
```

Комментарий исходника

```

Get the extensions associated with the given mime type. This should be
passed in lower case. There could be multiple extensions for a given mime
type, like "html,htm" for "text/html", or "txt,text,html,..." for "text/*".
Any existing elements in the provided vector will not be erased.
```

<a id="sym-1774423"></a>

## cef_base64encode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 107 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_base64encode(const void * data,size_t data_size)
```

Комментарий исходника

```

Encodes |data| as a base64 string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774424"></a>

## cef_base64decode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 114 · prototype

```
CEF_EXPORT struct _cef_binary_value_t * cef_base64decode(const cef_string_t * data)
```

Комментарий исходника

```

Decodes the base64 encoded string |data|. The returned value will be NULL if
the decoding fails.
```

<a id="sym-1774425"></a>

## cef_uriencode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 124 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uriencode(const cef_string_t * text,int use_plus)
```

Комментарий исходника

```

Escapes characters in |text| which are unsuitable for use as a query
parameter value. Everything except alphanumerics and -_.!~*'() will be
converted to "%XX". If |use_plus| is true (1) spaces will change to "+". The
result is basically the same as encodeURIComponent in Javacript.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774426"></a>

## cef_uridecode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 139 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uridecode(const cef_string_t * text,int convert_to_utf8,cef_uri_unescape_rule_t unescape_rule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774427"></a>

## cef_parse_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 147 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json(const cef_string_t * json_string,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL.
```

<a id="sym-1774428"></a>

## cef_parse_json_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 156 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json_buffer(const void * json,size_t json_size,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified UTF8-encoded |json| buffer of size |json_size| and
returns a dictionary or list representation. If JSON parsing fails this
function returns NULL.
```

<a id="sym-1774429"></a>

## cef_parse_jsonand_return_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 166 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_jsonand_return_error(const cef_string_t * json_string,cef_json_parser_options_t options,cef_string_t * error_msg_out)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL and
populates |error_msg_out| with a formatted error message.
```

<a id="sym-1774430"></a>

## cef_write_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_parser_capi.h, строка 178 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_write_json(struct _cef_value_t * node,cef_json_writer_options_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774431"></a>

## cef_get_path

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_path_util_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_get_path(cef_path_key_t key,cef_string_t * path)
```

Комментарий исходника

```

Retrieve the path associated with the specified |key|. Returns true (1) on
success. Can be called on any thread in the browser process.
```

<a id="sym-1774432"></a>

## cef_preference_manager_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_preference_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_preference_manager_t * cef_preference_manager_get_global(void)
```

Комментарий исходника

```

Returns the global preference manager object.
```

<a id="sym-1774433"></a>

## _cef_print_handler_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_handler_capi.h, строка 150 · prototype

```
_cef_print_handler_t::cef_size_t(CEF_CALLBACK * get_pdf_paper_size)
```

Комментарий исходника

```

Return the PDF paper size in device units. Used in combination with
cef_browser_host_t::print_to_pdf().
```

<a id="sym-1774434"></a>

## _cef_print_settings_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_settings_capi.h, строка 102 · prototype

```
_cef_print_settings_t::cef_string_userfree_t(CEF_CALLBACK * get_device_name)
```

Комментарий исходника

```

Get the device name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774435"></a>

## _cef_print_settings_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_settings_capi.h, строка 125 · prototype

```
_cef_print_settings_t::size_t(CEF_CALLBACK * get_page_ranges_count)
```

Комментарий исходника

```

Returns the number of page ranges that currently exist.
```

<a id="sym-1774436"></a>

## _cef_print_settings_t::cef_color_model_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_settings_capi.h, строка 166 · prototype

```
_cef_print_settings_t::cef_color_model_t(CEF_CALLBACK * get_color_model)
```

Комментарий исходника

```

Get the color model.
```

<a id="sym-1774437"></a>

## _cef_print_settings_t::cef_duplex_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_settings_capi.h, строка 189 · prototype

```
_cef_print_settings_t::cef_duplex_mode_t(CEF_CALLBACK * get_duplex_mode)
```

Комментарий исходника

```

Get the duplex mode.
```

<a id="sym-1774438"></a>

## cef_print_settings_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_print_settings_capi.h, строка 196 · prototype

```
CEF_EXPORT cef_print_settings_t * cef_print_settings_create(void)
```

Комментарий исходника

```

Create a new cef_print_settings_t object.
```

<a id="sym-1774439"></a>

## _cef_process_message_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_process_message_capi.h, строка 83 · prototype

```
_cef_process_message_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the message name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774440"></a>

## cef_process_message_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_process_message_capi.h, строка 104 · prototype

```
CEF_EXPORT cef_process_message_t * cef_process_message_create(const cef_string_t * name)
```

Комментарий исходника

```

Create a new cef_process_message_t object with the specified name.
```

<a id="sym-1774441"></a>

## cef_launch_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_process_util_capi.h, строка 59 · prototype

```
CEF_EXPORT int cef_launch_process(struct _cef_command_line_t * command_line)
```

Комментарий исходника

```

Launches the process specified via |command_line|. Returns true (1) upon
success. Must be called on the browser process TID_PROCESS_LAUNCHER thread.

Unix-specific notes:
- All file descriptors open in the parent process will be closed in the
child process except for stdin, stdout, and stderr.
- If the first argument on the command line does not contain a slash, PATH
will be searched. (See man execvp.)
```

<a id="sym-1774442"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 71 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the fully qualified URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774443"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 84 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_method)
```

Комментарий исходника

```

Get the request function type. The value will default to POST if post data
is provided and GET otherwise.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774444"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 105 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_referrer_url)
```

Комментарий исходника

```

Get the referrer URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774445"></a>

## _cef_request_t::cef_referrer_policy_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 111 · prototype

```
_cef_request_t::cef_referrer_policy_t(CEF_CALLBACK * get_referrer_policy)
```

Комментарий исходника

```

Get the referrer policy.
```

<a id="sym-1774446"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 145 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Returns the first header value for |name| or an NULL string if not found.
Will not return the Referer value if any. Use GetHeaderMap instead if
|name| might have multiple values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774447"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 186 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_first_party_for_cookies)
```

Комментарий исходника

```

Get the URL to the first party for cookies used in combination with
cef_urlrequest_t.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774448"></a>

## _cef_request_t::cef_resource_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 200 · prototype

```
_cef_request_t::cef_resource_type_t(CEF_CALLBACK * get_resource_type)
```

Комментарий исходника

```

Get the resource type for this request. Only available in the browser
process.
```

<a id="sym-1774449"></a>

## _cef_request_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 208 · prototype

```
_cef_request_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Get the transition type for this request. Only available in the browser
process and only applies to requests that represent a main frame or sub-
frame navigation.
```

<a id="sym-1774450"></a>

## _cef_request_t::uint64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 217 · prototype

```
_cef_request_t::uint64_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this request or 0 if not
specified. Can be used by cef_resource_request_handler_t implementations
in the browser process to track a single request across multiple
callbacks.
```

<a id="sym-1774451"></a>

## cef_request_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 223 · prototype

```
CEF_EXPORT cef_request_t * cef_request_create(void)
```

Комментарий исходника

```

Create a new cef_request_t object.
```

<a id="sym-1774452"></a>

## _cef_post_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 251 · prototype

```
_cef_post_data_t::size_t(CEF_CALLBACK * get_element_count)
```

Комментарий исходника

```

Returns the number of existing post data elements.
```

<a id="sym-1774453"></a>

## cef_post_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 283 · prototype

```
CEF_EXPORT cef_post_data_t * cef_post_data_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_t object.
```

<a id="sym-1774454"></a>

## _cef_post_data_element_t::cef_postdataelement_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 322 · prototype

```
_cef_post_data_element_t::cef_postdataelement_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Return the type of this post data element.
```

<a id="sym-1774455"></a>

## _cef_post_data_element_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 329 · prototype

```
_cef_post_data_element_t::cef_string_userfree_t(CEF_CALLBACK * get_file)
```

Комментарий исходника

```

Return the file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774456"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 335 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes_count)
```

Комментарий исходника

```

Return the number of bytes.
```

<a id="sym-1774457"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 341 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes)
```

Комментарий исходника

```

Read up to |size| bytes into |bytes| and return the number of bytes
actually read.
```

<a id="sym-1774458"></a>

## cef_post_data_element_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_capi.h, строка 349 · prototype

```
CEF_EXPORT cef_post_data_element_t * cef_post_data_element_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_element_t object.
```

<a id="sym-1774459"></a>

## _cef_request_context_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 129 · prototype

```
_cef_request_context_t::cef_string_userfree_t(CEF_CALLBACK * get_cache_path)
```

Комментарий исходника

```

Returns the cache path for this object. If NULL an "incognito mode" in-
memory cache is being used.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774460"></a>

## _cef_request_context_t::cef_content_setting_values_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 254 · prototype

```
_cef_request_context_t::cef_content_setting_values_t(CEF_CALLBACK * get_content_setting)
```

Комментарий исходника

```

Returns the current value for |content_type| that applies for the
specified URLs. If both URLs are NULL the default value will be returned.
Returns CEF_CONTENT_SETTING_VALUE_DEFAULT if no value is configured. Must
be called on the browser process UI thread.
```

<a id="sym-1774461"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 297 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_mode)
```

Комментарий исходника

```

Returns the current Chrome color scheme mode (SYSTEM, LIGHT or DARK). Must
be called on the browser process UI thread.
```

<a id="sym-1774462"></a>

## _cef_request_context_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 304 · prototype

```
_cef_request_context_t::cef_color_t(CEF_CALLBACK * get_chrome_color_scheme_color)
```

Комментарий исходника

```

Returns the current Chrome color scheme color, or transparent (0) for the
default color. Must be called on the browser process UI thread.
```

<a id="sym-1774463"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 311 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_variant)
```

Комментарий исходника

```

Returns the current Chrome color scheme variant. Must be called on the
browser process UI thread.
```

<a id="sym-1774464"></a>

## cef_request_context_get_global_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 318 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_get_global_context(void)
```

Комментарий исходника

```

Returns the global context object.
```

<a id="sym-1774465"></a>

## cef_request_context_create_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 324 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_create_context(const struct _cef_request_context_settings_t * settings,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object with the specified |settings| and optional
|handler|.
```

<a id="sym-1774466"></a>

## cef_create_context_shared

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_request_context_capi.h, строка 332 · prototype

```
CEF_EXPORT cef_request_context_t * cef_create_context_shared(cef_request_context_t * other,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object that shares storage with |other| and uses an
optional |handler|.
```

<a id="sym-1774467"></a>

## _cef_resource_bundle_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_resource_bundle_capi.h, строка 69 · prototype

```
_cef_resource_bundle_t::cef_string_userfree_t(CEF_CALLBACK * get_localized_string)
```

Комментарий исходника

```

Returns the localized string for the specified |string_id| or an NULL
string if the value is not found. Include cef_pack_strings.h for a listing
of valid string ID values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774468"></a>

## cef_resource_bundle_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_resource_bundle_capi.h, строка 98 · prototype

```
CEF_EXPORT cef_resource_bundle_t * cef_resource_bundle_get_global(void)
```

Комментарий исходника

```

Returns the global resource bundle instance.
```

<a id="sym-1774469"></a>

## _cef_resource_request_handler_t::cef_return_value_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_resource_request_handler_capi.h, строка 94 · prototype

```
_cef_resource_request_handler_t::cef_return_value_t(CEF_CALLBACK * on_before_resource_load)
```

Комментарий исходника

```

Called on the IO thread before a resource request is loaded. The |browser|
and |frame| values represent the source of the request, and may be NULL
for requests originating from service workers or cef_urlrequest_t. To
redirect or change the resource load optionally modify |request|.
Modification of the request URL will be treated as a redirect. Return
RV_CONTINUE to continue the request immediately. Return RV_CONTINUE_ASYNC
and call cef_callback_t functions at a later time to continue or cancel
the request asynchronously. Return RV_CANCEL to cancel the request
immediately.
```

<a id="sym-1774470"></a>

## _cef_response_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 67 · prototype

```
_cef_response_t::cef_errorcode_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Get the response error code. Returns ERR_NONE if there was no error.
```

<a id="sym-1774471"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 90 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_status_text)
```

Комментарий исходника

```

Get the response status text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774472"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 103 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Get the response mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774473"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 116 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_charset)
```

Комментарий исходника

```

Get the response charset.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774474"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 129 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Get the value for the specified response header field.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774475"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 159 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the resolved URL after redirects or changed as a result of HSTS.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774476"></a>

## cef_response_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_capi.h, строка 171 · prototype

```
CEF_EXPORT cef_response_t * cef_response_create(void)
```

Комментарий исходника

```

Create a new cef_response_t object.
```

<a id="sym-1774477"></a>

## _cef_response_filter_t::cef_response_filter_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_response_filter_capi.h, строка 96 · prototype

```
_cef_response_filter_t::cef_response_filter_status_t(CEF_CALLBACK * filter)
```

Комментарий исходника

```

Called to filter a chunk of data. Expected usage is as follows:

1. Read input data from |data_in| and set |data_in_read| to the number of
bytes that were read up to a maximum of |data_in_size|. |data_in| will
be NULL if |data_in_size| is zero.
2. Write filtered output data to |data_out| and set |data_out_written| to
the number of bytes that were written up to a maximum of
|data_out_size|. If no output data was written then all data must be
read from |data_in| (user must set |data_in_read| = |data_in_size|).
3. Return RESPONSE_FILTER_DONE if all output data was written or
RESPONSE_FILTER_NEED_MORE_DATA if output data is still pending.

This function will be called repeatedly until the input buffer has been
fully read (user sets |data_in_read| = |data_in_size|) and there is no
more input data to filter (the resource response is complete). This
function may then be called an additional time with an NULL input buffer
if the user filled the output buffer (set |data_out_written| =
|data_out_size|) and returned RESPONSE_FILTER_NEED_MORE_DATA to indicate
that output data is still pending.

Calls to this function will stop when one of the following conditions is
met:

1. There is no more input data to filter (the resource response is
complete) and the user sets |data_out_written| = 0 or returns
RESPONSE_FILTER_DONE to indicate that all data has been written, or;
2. The user returns RESPONSE_FILTER_ERROR to indicate an error.

Do not keep a reference to the buffers passed to this function.
```

<a id="sym-1774478"></a>

## cef_register_scheme_handler_factory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_scheme_capi.h, строка 122 · prototype

```
CEF_EXPORT int cef_register_scheme_handler_factory(const cef_string_t * scheme_name,const cef_string_t * domain_name,cef_scheme_handler_factory_t * factory)
```

Комментарий исходника

```

Register a scheme handler factory with the global request context. An NULL
|domain_name| value for a standard scheme will cause the factory to match
all domain names. The |domain_name| value will be ignored for non-standard
schemes. If |scheme_name| is a built-in scheme and no handler is returned by
|factory| then the built-in scheme handler factory will be called. If
|scheme_name| is a custom scheme then you must also implement the
cef_app_t::on_register_custom_schemes() function in all processes. This
function may be called multiple times to change or remove the factory that
matches the specified |scheme_name| and optional |domain_name|. Returns
false (0) if an error occurs. This function may be called on any thread in
the browser process. Using this function is equivalent to calling cef_reques
t_context_t::cef_request_context_get_global_context()-
>register_scheme_handler_factory().
```

<a id="sym-1774479"></a>

## cef_clear_scheme_handler_factories

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_scheme_capi.h, строка 134 · prototype

```
CEF_EXPORT int cef_clear_scheme_handler_factories(void)
```

Комментарий исходника

```

Clear all scheme handler factories registered with the global request
context. Returns false (0) on error. This function may be called on any
thread in the browser process. Using this function is equivalent to calling
cef_request_context_t::cef_request_context_get_global_context()-
>clear_scheme_handler_factories().
```

<a id="sym-1774480"></a>

## _cef_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_server_capi.h, строка 92 · prototype

```
_cef_server_t::cef_string_userfree_t(CEF_CALLBACK * get_address)
```

Комментарий исходника

```

Returns the server address including the port number.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774481"></a>

## cef_server_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_server_capi.h, строка 205 · prototype

```
CEF_EXPORT void cef_server_create(const cef_string_t * address,uint16_t port,int backlog,struct _cef_server_handler_t * handler)
```

Комментарий исходника

```

Create a new server that binds to |address| and |port|. |address| must be a
valid IPv4 or IPv6 address (e.g. 127.0.0.1 or ::1) and |port| must be a port
number outside of the reserved range (e.g. between 1025 and 65535 on most
platforms). |backlog| is the maximum number of pending connections. A new
thread will be created for each CreateServer call (the "dedicated server
thread"). It is therefore recommended to use a different
cef_server_handler_t instance for each CreateServer call to avoid thread
safety issues in the cef_server_handler_t implementation. The
cef_server_handler_t::OnServerCreated function will be called on the
dedicated server thread to report success or failure. See
cef_server_handler_t::OnServerCreated documentation for a description of
server lifespan.
```

<a id="sym-1774482"></a>

## _cef_shared_memory_region_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_shared_memory_region_capi.h, строка 66 · prototype

```
_cef_shared_memory_region_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the mapping in bytes. Returns 0 for invalid instances.
```

<a id="sym-1774483"></a>

## _cef_shared_process_message_builder_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_shared_process_message_builder_capi.h, строка 70 · prototype

```
_cef_shared_process_message_builder_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the shared memory region in bytes. Returns 0 for
invalid instances.
```

<a id="sym-1774484"></a>

## cef_shared_process_message_builder_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_shared_process_message_builder_capi.h, строка 94 · prototype

```
CEF_EXPORT cef_shared_process_message_builder_t * cef_shared_process_message_builder_create(const cef_string_t * name,size_t byte_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774485"></a>

## _cef_sslinfo_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_ssl_info_capi.h, строка 64 · prototype

```
_cef_sslinfo_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1774486"></a>

## cef_is_cert_status_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_ssl_info_capi.h, строка 76 · prototype

```
CEF_EXPORT int cef_is_cert_status_error(cef_cert_status_t status)
```

Комментарий исходника

```

Returns true (1) if the certificate status represents an error.
```

<a id="sym-1774487"></a>

## _cef_sslstatus_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_ssl_status_capi.h, строка 69 · prototype

```
_cef_sslstatus_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1774488"></a>

## _cef_sslstatus_t::cef_ssl_version_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_ssl_status_capi.h, строка 75 · prototype

```
_cef_sslstatus_t::cef_ssl_version_t(CEF_CALLBACK * get_sslversion)
```

Комментарий исходника

```

Returns the SSL version used for the SSL connection.
```

<a id="sym-1774489"></a>

## _cef_sslstatus_t::cef_ssl_content_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_ssl_status_capi.h, строка 81 · prototype

```
_cef_sslstatus_t::cef_ssl_content_status_t(CEF_CALLBACK * get_content_status)
```

Комментарий исходника

```

Returns a bitmask containing the page security content status.
```

<a id="sym-1774490"></a>

## _cef_read_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 62 · prototype

```
_cef_read_handler_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1774491"></a>

## _cef_read_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 79 · prototype

```
_cef_read_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1774492"></a>

## _cef_stream_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 107 · prototype

```
_cef_stream_reader_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1774493"></a>

## _cef_stream_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 124 · prototype

```
_cef_stream_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1774494"></a>

## cef_stream_reader_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a file.
```

<a id="sym-1774495"></a>

## cef_stream_reader_create_for_data

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_data(void * data,size_t size)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from data.
```

<a id="sym-1774496"></a>

## cef_stream_reader_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 154 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_handler(cef_read_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a custom handler.
```

<a id="sym-1774497"></a>

## _cef_write_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 170 · prototype

```
_cef_write_handler_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1774498"></a>

## _cef_write_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 187 · prototype

```
_cef_write_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1774499"></a>

## _cef_stream_writer_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 215 · prototype

```
_cef_stream_writer_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1774500"></a>

## _cef_stream_writer_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 232 · prototype

```
_cef_stream_writer_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1774501"></a>

## cef_stream_writer_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 250 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a file.
```

<a id="sym-1774502"></a>

## cef_stream_writer_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_stream_capi.h, строка 256 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_handler(cef_write_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a custom handler.
```

<a id="sym-1774503"></a>

## cef_task_runner_get_for_current_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_capi.h, строка 125 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_current_thread(void)
```

Комментарий исходника

```

Returns the task runner for the current thread. Only CEF threads will have
task runners. An NULL reference will be returned if this function is called
on an invalid thread.
```

<a id="sym-1774504"></a>

## cef_task_runner_get_for_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_capi.h, строка 130 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_thread(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns the task runner for the specified CEF thread.
```

<a id="sym-1774505"></a>

## cef_currently_on

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_capi.h, строка 137 · prototype

```
CEF_EXPORT int cef_currently_on(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns true (1) if called on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->belongs_to_current_thread().
```

<a id="sym-1774506"></a>

## cef_post_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_capi.h, строка 143 · prototype

```
CEF_EXPORT int cef_post_task(cef_thread_id_t threadId,cef_task_t * task)
```

Комментарий исходника

```

Post a task for execution on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->PostTask(task).
```

<a id="sym-1774507"></a>

## cef_post_delayed_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_capi.h, строка 150 · prototype

```
CEF_EXPORT int cef_post_delayed_task(cef_thread_id_t threadId,cef_task_t * task,int64_t delay_ms)
```

Комментарий исходника

```

Post a task for delayed execution on the specified thread. Equivalent to
using cef_task_runner_t::GetForThread(threadId)->PostDelayedTask(task,
delay_ms).
```

<a id="sym-1774508"></a>

## _cef_task_manager_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_manager_capi.h, строка 63 · prototype

```
_cef_task_manager_t::size_t(CEF_CALLBACK * get_tasks_count)
```

Комментарий исходника

```

Returns the number of tasks currently tracked by the task manager. Returns
0 if the function was called from the incorrect thread.
```

<a id="sym-1774509"></a>

## _cef_task_manager_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_manager_capi.h, строка 102 · prototype

```
_cef_task_manager_t::int64_t(CEF_CALLBACK * get_task_id_for_browser_id)
```

Комментарий исходника

```

Returns the task ID associated with the main task for |browser_id| (value
from cef_browser_t::GetIdentifier). Returns -1 if |browser_id| is invalid,
does not currently have an associated task, or the function was called
from the incorrect thread.
```

<a id="sym-1774510"></a>

## cef_task_manager_get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_task_manager_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_task_manager_t * cef_task_manager_get(void)
```

Комментарий исходника

```

Returns the global task manager object. Returns nullptr if the function was
called from the incorrect thread.
```

<a id="sym-1774511"></a>

## _cef_thread_t::cef_platform_thread_id_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_thread_capi.h, строка 78 · prototype

```
_cef_thread_t::cef_platform_thread_id_t(CEF_CALLBACK * get_platform_thread_id)
```

Комментарий исходника

```

Returns the platform thread ID. It will return the same value after stop()
is called. This function is safe to call from any thread.
```

<a id="sym-1774512"></a>

## cef_thread_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_thread_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_thread_t * cef_thread_create(const cef_string_t * display_name,cef_thread_priority_t priority,cef_message_loop_type_t message_loop_type,int stoppable,cef_com_init_mode_t com_init_mode)
```

Комментарий исходника

```

Create and start a new thread. This function does not block waiting for the
thread to run initialization. |display_name| is the name that will be used
to identify the thread. |priority| is the thread execution priority.
|message_loop_type| indicates the set of asynchronous events that the thread
can process. If |stoppable| is true (1) the thread will stopped and joined
on destruction or when stop() is called; otherwise, the thread cannot be
stopped and will be leaked on shutdown. On Windows the |com_init_mode| value
specifies how COM will be initialized for the thread. If |com_init_mode| is
set to COM_INIT_MODE_STA then |message_loop_type| must be set to ML_TYPE_UI.
```

<a id="sym-1774513"></a>

## cef_begin_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_trace_capi.h, строка 90 · prototype

```
CEF_EXPORT int cef_begin_tracing(const cef_string_t * categories,struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Start tracing events on all processes. Tracing is initialized asynchronously
and |callback| will be executed on the UI thread after initialization is
complete.

If CefBeginTracing was called previously, or if a CefEndTracingAsync call is
pending, CefBeginTracing will fail and return false (0).

|categories| is a comma-delimited list of category wildcards. A category can
have an optional '-' prefix to make it an excluded category. Having both
included and excluded categories in the same list is not supported.

Examples:
- "test_MyTest*"
- "test_MyTest*,test_OtherStuff"
- "-excluded_category1,-excluded_category2"

This function must be called on the browser process UI thread.
```

<a id="sym-1774514"></a>

## cef_end_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_trace_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_end_tracing(const cef_string_t * tracing_file,cef_end_tracing_callback_t * callback)
```

Комментарий исходника

```

Stop tracing events on all processes.

This function will fail and return false (0) if a previous call to
CefEndTracingAsync is already pending or if CefBeginTracing was not called.

|tracing_file| is the path at which tracing data will be written and
|callback| is the callback that will be executed once all processes have
sent their trace data. If |tracing_file| is NULL a new temporary file path
will be used. If |callback| is NULL no trace data will be written.

This function must be called on the browser process UI thread.
```

<a id="sym-1774515"></a>

## cef_now_from_system_trace_time

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_trace_capi.h, строка 114 · prototype

```
CEF_EXPORT int64_t cef_now_from_system_trace_time(void)
```

Комментарий исходника

```

Returns the current system trace time or, if none is defined, the current
high-res time. Can be used by clients to synchronize with the time
information in trace events.
```

<a id="sym-1774516"></a>

## _cef_urlrequest_t::cef_urlrequest_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_urlrequest_capi.h, строка 84 · prototype

```
_cef_urlrequest_t::cef_urlrequest_status_t(CEF_CALLBACK * get_request_status)
```

Комментарий исходника

```

Returns the request status.
```

<a id="sym-1774517"></a>

## _cef_urlrequest_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_urlrequest_capi.h, строка 91 · prototype

```
_cef_urlrequest_t::cef_errorcode_t(CEF_CALLBACK * get_request_error)
```

Комментарий исходника

```

Returns the request error if status is UR_CANCELED or UR_FAILED, or 0
otherwise.
```

<a id="sym-1774518"></a>

## cef_urlrequest_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_urlrequest_capi.h, строка 129 · prototype

```
CEF_EXPORT cef_urlrequest_t * cef_urlrequest_create(struct _cef_request_t * request,struct _cef_urlrequest_client_t * client,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new URL request that is not associated with a specific browser or
frame. Use cef_frame_t::CreateURLRequest instead if you want the request to
have this association, in which case it may be handled differently (see
documentation on that function). A request created with this function may
only originate from the browser process, and will behave as follows:
- It may be intercepted by the client via CefResourceRequestHandler or
CefSchemeHandlerFactory.
- POST data may only contain only a single element of type PDE_TYPE_FILE
or PDE_TYPE_BYTES.
- If |request_context| is empty the global request context will be used.

The |request| object will be marked as read-only after calling this
function.
```

<a id="sym-1774519"></a>

## cef_v8context_get_current_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 146 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_current_context(void)
```

Комментарий исходника

```

Returns the current (top) context object in the V8 context stack.
```

<a id="sym-1774520"></a>

## cef_v8context_get_entered_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 151 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_entered_context(void)
```

Комментарий исходника

```

Returns the entered (bottom) context object in the V8 context stack.
```

<a id="sym-1774521"></a>

## cef_v8context_in_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_v8context_in_context(void)
```

Комментарий исходника

```

Returns true (1) if V8 is currently inside a context.
```

<a id="sym-1774522"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 309 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_message)
```

Комментарий исходника

```

Returns the exception message.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774523"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 316 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_source_line)
```

Комментарий исходника

```

Returns the line of source code that the exception occurred within.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774524"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 324 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_script_resource_name)
```

Комментарий исходника

```

Returns the resource name for the script from where the function causing
the error originates.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774525"></a>

## _cef_v8value_t::int32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 477 · prototype

```
_cef_v8value_t::int32_t(CEF_CALLBACK * get_int_value)
```

Комментарий исходника

```

Return an int value.
```

<a id="sym-1774526"></a>

## _cef_v8value_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 482 · prototype

```
_cef_v8value_t::uint32_t(CEF_CALLBACK * get_uint_value)
```

Комментарий исходника

```

Return an unsigned int value.
```

<a id="sym-1774527"></a>

## _cef_v8value_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 492 · prototype

```
_cef_v8value_t::cef_basetime_t(CEF_CALLBACK * get_date_value)
```

Комментарий исходника

```

Return a Date value.
```

<a id="sym-1774528"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 498 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_string_value)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774529"></a>

## _cef_v8value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 684 · prototype

```
_cef_v8value_t::size_t(CEF_CALLBACK * get_array_buffer_byte_length)
```

Комментарий исходника

```

Returns the length (in bytes) of the ArrayBuffer.
```

<a id="sym-1774530"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 698 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the function name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774531"></a>

## cef_v8value_create_undefined

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 764 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_undefined(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type undefined.
```

<a id="sym-1774532"></a>

## cef_v8value_create_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 769 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_null(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type null.
```

<a id="sym-1774533"></a>

## cef_v8value_create_bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 774 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_bool(int value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type bool.
```

<a id="sym-1774534"></a>

## cef_v8value_create_int

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 779 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_int(int32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type int.
```

<a id="sym-1774535"></a>

## cef_v8value_create_uint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 784 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_uint(uint32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type unsigned int.
```

<a id="sym-1774536"></a>

## cef_v8value_create_double

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 789 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_double(double value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type double.
```

<a id="sym-1774537"></a>

## cef_v8value_create_date

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 797 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_date(cef_basetime_t date)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Date. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1774538"></a>

## cef_v8value_create_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 802 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_string(const cef_string_t * value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type string.
```

<a id="sym-1774539"></a>

## cef_v8value_create_object

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 811 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_object(cef_v8accessor_t * accessor,cef_v8interceptor_t * interceptor)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type object with optional accessor
and/or interceptor. This function should only be called from within the
scope of a cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t
callback, or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1774540"></a>

## cef_v8value_create_array

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 823 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array(int length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type array with the specified |length|.
If |length| is negative the returned array will have length 0. This function
should only be called from within the scope of a
cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t callback,
or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1774541"></a>

## cef_v8value_create_array_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 837 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer(void * buffer,size_t length,cef_v8array_buffer_release_callback_t * release_callback)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which wraps the
provided |buffer| of size |length| bytes. The ArrayBuffer is externalized,
meaning that it does not own |buffer|. The caller is responsible for freeing
|buffer| when requested via a call to
cef_v8array_buffer_release_callback_t::ReleaseBuffer. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.

NOTE: Always returns nullptr when V8 sandbox is enabled.
```

<a id="sym-1774542"></a>

## cef_v8value_create_array_buffer_with_copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 849 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer_with_copy(void * buffer,size_t length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which copies the
provided |buffer| of size |length| bytes. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1774543"></a>

## cef_v8value_create_function

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 859 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_function(const cef_string_t * name,cef_v8handler_t * handler)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type function. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1774544"></a>

## cef_v8value_create_promise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 868 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_promise(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Promise. This function should only
be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1774545"></a>

## cef_v8stack_trace_get_current

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 906 · prototype

```
CEF_EXPORT cef_v8stack_trace_t * cef_v8stack_trace_get_current(int frame_limit)
```

Комментарий исходника

```

Returns the stack trace for the currently active context. |frame_limit| is
the maximum number of frames that will be captured.
```

<a id="sym-1774546"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 932 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774547"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 941 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name_or_source_url)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function or the
sourceURL value if the script name is undefined and its source ends with a
"//@ sourceURL=..." string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774548"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 948 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the name of the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774549"></a>

## cef_register_extension

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_v8_capi.h, строка 1031 · prototype

```
CEF_EXPORT int cef_register_extension(const cef_string_t * extension_name,const cef_string_t * javascript_code,cef_v8handler_t * handler)
```

Комментарий исходника

```

Register a new V8 extension with the specified JavaScript extension code and
handler. Functions implemented by the handler are prototyped using the
keyword 'native'. The calling of a native function is restricted to the
scope in which the prototype of the native function is defined. This
function may only be called on the render process main thread.

Example JavaScript extension code: <pre>
// create the 'example' global object if it doesn't already exist.
if (!example)
example = {};
// create the 'example.test' global object if it doesn't already exist.
if (!example.test)
example.test = {};
(function() {
// Define the function 'example.test.myfunction'.
example.test.myfunction = function() {
// Call CefV8Handler::Execute() with the function name 'MyFunction'
// and no arguments.
native function MyFunction();
return MyFunction();
};
// Define the getter function for parameter 'example.test.myparam'.
example.test.__defineGetter__('myparam', function() {
// Call CefV8Handler::Execute() with the function name 'GetMyParam'
// and no arguments.
native function GetMyParam();
return GetMyParam();
});
// Define the setter function for parameter 'example.test.myparam'.
example.test.__defineSetter__('myparam', function(b) {
// Call CefV8Handler::Execute() with the function name 'SetMyParam'
// and a single argument.
native function SetMyParam();
if(b) SetMyParam(b);
});

// Extension definitions can also contain normal JavaScript variables
// and functions.
var myint = 0;
example.test.increment = function() {
myint += 1;
return myint;
};
})();
</pre>

Example usage in the page: <pre>
// Call the function.
example.test.myfunction();
// Set the parameter.
example.test.myparam = value;
// Get the parameter.
value = example.test.myparam;
// Call another function.
example.test.increment();
</pre>
```

<a id="sym-1774550"></a>

## _cef_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 108 · prototype

```
_cef_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the underlying value type.
```

<a id="sym-1774551"></a>

## _cef_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 129 · prototype

```
_cef_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the underlying value as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774552"></a>

## cef_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 222 · prototype

```
CEF_EXPORT cef_value_t * cef_value_create(void)
```

Комментарий исходника

```

Creates a new object.
```

<a id="sym-1774553"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 277 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the data size.
```

<a id="sym-1774554"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 283 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_data)
```

Комментарий исходника

```

Read up to |buffer_size| number of bytes into |buffer|. Reading begins at
the specified byte |data_offset|. Returns the number of bytes read.
```

<a id="sym-1774555"></a>

## cef_binary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 293 · prototype

```
CEF_EXPORT cef_binary_value_t * cef_binary_value_create(const void * data,size_t data_size)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object. The specified
|data| will be copied.
```

<a id="sym-1774556"></a>

## _cef_dictionary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 351 · prototype

```
_cef_dictionary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1774557"></a>

## _cef_dictionary_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 380 · prototype

```
_cef_dictionary_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type for the specified key.
```

<a id="sym-1774558"></a>

## _cef_dictionary_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 416 · prototype

```
_cef_dictionary_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified key as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774559"></a>

## cef_dictionary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 534 · prototype

```
CEF_EXPORT cef_dictionary_value_t * cef_dictionary_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1774560"></a>

## _cef_list_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 593 · prototype

```
_cef_list_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1774561"></a>

## _cef_list_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 608 · prototype

```
_cef_list_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type at the specified index.
```

<a id="sym-1774562"></a>

## _cef_list_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 641 · prototype

```
_cef_list_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified index as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774563"></a>

## cef_list_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_values_capi.h, строка 755 · prototype

```
CEF_EXPORT cef_list_value_t * cef_list_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1774564"></a>

## cef_waitable_event_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_waitable_event_capi.h, строка 109 · prototype

```
CEF_EXPORT cef_waitable_event_t * cef_waitable_event_create(int automatic_reset,int initially_signaled)
```

Комментарий исходника

```

Create a new waitable event. If |automatic_reset| is true (1) then the event
state is automatically reset to un-signaled after a single waiting thread
has been released; otherwise, the state remains signaled until reset() is
called manually. If |initially_signaled| is true (1) then the event will
start in the signaled state.
```

<a id="sym-1774565"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 65 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_display_name)
```

Комментарий исходника

```

Returns a name that can be used to represent the issuer. It tries in this
order: Common Name (CN), Organization Name (O) and Organizational Unit
Name (OU) and returns the first non-NULL one found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774566"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 72 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_common_name)
```

Комментарий исходника

```

Returns the common name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774567"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 79 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_locality_name)
```

Комментарий исходника

```

Returns the locality name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774568"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 86 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_state_or_province_name)
```

Комментарий исходника

```

Returns the state or province name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774569"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 93 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_country_name)
```

Комментарий исходника

```

Returns the country name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774570"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 145 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_start)
```

Комментарий исходника

```

Returns the date before which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1774571"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 152 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_expiry)
```

Комментарий исходника

```

Returns the date after which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1774572"></a>

## _cef_x509certificate_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_x509_certificate_capi.h, строка 171 · prototype

```
_cef_x509certificate_t::size_t(CEF_CALLBACK * get_issuer_chain_size)
```

Комментарий исходника

```

Returns the number of certificates in the issuer chain. If 0, the
certificate is self-signed.
```

<a id="sym-1774573"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 83 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Returns the error string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774574"></a>

## _cef_xml_reader_t::cef_xml_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 89 · prototype

```
_cef_xml_reader_t::cef_xml_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the node type.
```

<a id="sym-1774575"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 101 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_local_name)
```

Комментарий исходника

```

Returns the local name. See http://www.w3.org/TR/REC-xml-names/#NT-
LocalPart for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774576"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 109 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_prefix)
```

Комментарий исходника

```

Returns the namespace prefix. See http://www.w3.org/TR/REC-xml-names/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774577"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 117 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_qualified_name)
```

Комментарий исходника

```

Returns the qualified name, equal to (Prefix:)LocalName. See
http://www.w3.org/TR/REC-xml-names/#ns-qualnames for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774578"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 125 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_namespace_uri)
```

Комментарий исходника

```

Returns the URI defining the namespace associated with the node. See
http://www.w3.org/TR/REC-xml-names/ for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774579"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 133 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_base_uri)
```

Комментарий исходника

```

Returns the base URI of the node. See http://www.w3.org/TR/xmlbase/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774580"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 141 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_xml_lang)
```

Комментарий исходника

```

Returns the xml:lang scope within which the node resides. See
http://www.w3.org/TR/REC-xml/#sec-lang-tag for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774581"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 159 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the text value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774582"></a>

## _cef_xml_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 170 · prototype

```
_cef_xml_reader_t::size_t(CEF_CALLBACK * get_attribute_count)
```

Комментарий исходника

```

Returns the number of attributes.
```

<a id="sym-1774583"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 176 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byindex)
```

Комментарий исходника

```

Returns the value of the attribute at the specified 0-based index.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774584"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 184 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byqname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified qualified name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774585"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 193 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_bylname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified local name and
namespace URI.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774586"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 202 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_inner_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node's children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774587"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 209 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_outer_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node including its children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774588"></a>

## cef_xml_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_xml_reader_capi.h, строка 265 · prototype

```
CEF_EXPORT cef_xml_reader_t * cef_xml_reader_create(struct _cef_stream_reader_t * stream,cef_xml_encoding_type_t encodingType,const cef_string_t * URI)
```

Комментарий исходника

```

Create a new cef_xml_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1774589"></a>

## _cef_zip_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_zip_reader_capi.h, строка 92 · prototype

```
_cef_zip_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Returns the name of the file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774590"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_zip_reader_capi.h, строка 98 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * get_file_size)
```

Комментарий исходника

```

Returns the uncompressed size of the file.
```

<a id="sym-1774591"></a>

## _cef_zip_reader_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_zip_reader_capi.h, строка 103 · prototype

```
_cef_zip_reader_t::cef_basetime_t(CEF_CALLBACK * get_file_last_modified)
```

Комментарий исходника

```

Returns the last modified timestamp for the file.
```

<a id="sym-1774592"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_zip_reader_capi.h, строка 129 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Returns the current offset in the uncompressed file contents.
```

<a id="sym-1774593"></a>

## cef_zip_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/cef_zip_reader_capi.h, строка 141 · prototype

```
CEF_EXPORT cef_zip_reader_t * cef_zip_reader_create(struct _cef_stream_reader_t * stream)
```

Комментарий исходника

```

Create a new cef_zip_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1774594"></a>

## cef_execute_java_script_with_user_gesture_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_test_helpers_capi.h, строка 58 · prototype

```
CEF_EXPORT void cef_execute_java_script_with_user_gesture_for_tests(struct _cef_frame_t * frame,const cef_string_t * javascript)
```

Комментарий исходника

```

Execute JavaScript with a user gesture to trigger functionality like
onbeforeunload handlers that will otherwise be blocked.
```

<a id="sym-1774595"></a>

## cef_set_data_directory_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_test_helpers_capi.h, строка 68 · prototype

```
CEF_EXPORT void cef_set_data_directory_for_tests(const cef_string_t * dir)
```

Комментарий исходника

```

Set the DIR_SRC_TEST_DATA_ROOT directory used to load test data. Must be
configured when running from a CEF binary distribution. Defaults to the
"chromium/src" directory when running from a local CEF/Chromium build. |dir|
must be an absolute path.
```

<a id="sym-1774596"></a>

## cef_is_feature_enabled_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_test_helpers_capi.h, строка 75 · prototype

```
CEF_EXPORT int cef_is_feature_enabled_for_tests(const cef_string_t * feature_name)
```

Комментарий исходника

```

Returns true (1) if |feature_name| is enabled by default, command line or
field trial. This supports a short list of curated values that are queried
by unit tests.
```

<a id="sym-1774597"></a>

## _cef_test_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_test_server_capi.h, строка 86 · prototype

```
_cef_test_server_t::cef_string_userfree_t(CEF_CALLBACK * get_origin)
```

Комментарий исходника

```

Returns the server origin including the port number (e.g.
"[http|https]://127.0.0.1:<port>".

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774598"></a>

## cef_test_server_create_and_start

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_test_server_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_test_server_t * cef_test_server_create_and_start(uint16_t port,int https_server,cef_test_cert_type_t https_cert_type,struct _cef_test_server_handler_t * handler)
```

Комментарий исходника

```

Create and start a new test server that binds to |port|. If |port| is 0 an
available port number will be selected. If |https_server| is true (1) the
server will be HTTPS, otherwise it will be HTTP. When |https_server| is true
(1) the |https_cert_type| value is used to configure the certificate type.
Returns the newly created server object on success, or nullptr if the server
cannot be started.

A new thread will be created for each CreateAndStart call (the "dedicated
server thread"). It is therefore recommended to use a different
cef_test_server_handler_t instance for each CreateAndStart call to avoid
thread safety issues in the cef_test_server_handler_t implementation.

On success, this function will block until the dedicated server thread has
started. The server will continue running until Stop is called.
```

<a id="sym-1774599"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 100 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_sizet)
```

Комментарий исходника

```

Return a size_t value.
```

<a id="sym-1774600"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 150 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_int_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1774601"></a>

## _cef_translator_test_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 156 · prototype

```
_cef_translator_test_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774602"></a>

## _cef_translator_test_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 211 · prototype

```
_cef_translator_test_t::cef_point_t(CEF_CALLBACK * get_point)
```

Комментарий исходника

```

Return a point value.
```

<a id="sym-1774603"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 242 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_point_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1774604"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 311 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_library_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1774605"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 373 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_client_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1774606"></a>

## cef_translator_test_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 515 · prototype

```
CEF_EXPORT cef_translator_test_t * cef_translator_test_create(void)
```

Комментарий исходника

```

Create the test object.
```

<a id="sym-1774607"></a>

## cef_translator_test_ref_ptr_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 544 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_t * cef_translator_test_ref_ptr_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774608"></a>

## cef_translator_test_ref_ptr_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 573 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_t * cef_translator_test_ref_ptr_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774609"></a>

## cef_translator_test_ref_ptr_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 602 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_child_t * cef_translator_test_ref_ptr_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774610"></a>

## cef_translator_test_scoped_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 665 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_t * cef_translator_test_scoped_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774611"></a>

## cef_translator_test_scoped_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 694 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_t * cef_translator_test_scoped_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774612"></a>

## cef_translator_test_scoped_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/test/cef_translator_test_capi.h, строка 723 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_child_t * cef_translator_test_scoped_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774613"></a>

## _cef_browser_view_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_browser_view_capi.h, строка 101 · prototype

```
_cef_browser_view_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this BrowserView (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1774614"></a>

## cef_browser_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_browser_view_capi.h, строка 112 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_create(struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context,struct _cef_browser_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new BrowserView. The underlying cef_browser_t will not be created
until this view is added to the views hierarchy. The optional |extra_info|
parameter provides an opportunity to specify extra information specific to
the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1774615"></a>

## cef_browser_view_get_for_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_browser_view_capi.h, строка 123 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_get_for_browser(struct _cef_browser_t * browser)
```

Комментарий исходника

```

Returns the BrowserView associated with |browser|.
```

<a id="sym-1774616"></a>

## _cef_browser_view_delegate_t::cef_chrome_toolbar_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_browser_view_delegate_capi.h, строка 121 · prototype

```
_cef_browser_view_delegate_t::cef_chrome_toolbar_type_t(CEF_CALLBACK * get_chrome_toolbar_type)
```

Комментарий исходника

```

Returns the Chrome toolbar type that will be available via
cef_browser_view_t::get_chrome_toolbar(). See that function for related
documentation.
```

<a id="sym-1774617"></a>

## _cef_browser_view_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_browser_view_delegate_capi.h, строка 149 · prototype

```
_cef_browser_view_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_browser_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this BrowserView. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1774618"></a>

## _cef_button_t::cef_button_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_button_capi.h, строка 77 · prototype

```
_cef_button_t::cef_button_state_t(CEF_CALLBACK * get_state)
```

Комментарий исходника

```

Returns the current display state of the Button.
```

<a id="sym-1774619"></a>

## _cef_display_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 66 · prototype

```
_cef_display_t::int64_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this Display.
```

<a id="sym-1774620"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 94 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns this Display's bounds in DIP screen coordinates. This is the full
size of the display.
```

<a id="sym-1774621"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 100 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_work_area)
```

Комментарий исходника

```

Returns this Display's work area in DIP screen coordinates. This excludes
areas of the display that are occupied with window manager toolbars, etc.
```

<a id="sym-1774622"></a>

## cef_display_get_primary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_primary(void)
```

Комментарий исходника

```

Returns the primary Display.
```

<a id="sym-1774623"></a>

## cef_display_get_nearest_point

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 117 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_nearest_point(const cef_point_t * point,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display nearest |point|. Set |input_pixel_coords| to true (1) if
|point| is in pixel screen coordinates instead of DIP screen coordinates.
```

<a id="sym-1774624"></a>

## cef_display_get_matching_bounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 126 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_matching_bounds(const cef_rect_t * bounds,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display that most closely intersects |bounds|.  Set
|input_pixel_coords| to true (1) if |bounds| is in pixel screen coordinates
instead of DIP screen coordinates.
```

<a id="sym-1774625"></a>

## cef_display_get_count

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 134 · prototype

```
CEF_EXPORT size_t cef_display_get_count(void)
```

Комментарий исходника

```

Returns the total number of Displays. Mirrored displays are excluded; this
function is intended to return the number of distinct, usable displays.
```

<a id="sym-1774626"></a>

## cef_display_get_alls

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 140 · prototype

```
CEF_EXPORT void cef_display_get_alls(size_t * displaysCount,cef_display_t ** displays)
```

Комментарий исходника

```

Returns all Displays. Mirrored displays are excluded; this function is
intended to return distinct, usable displays.
```

<a id="sym-1774627"></a>

## cef_display_convert_screen_point_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_to_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774628"></a>

## cef_display_convert_screen_point_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_from_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774629"></a>

## cef_display_convert_screen_rect_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 162 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_to_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774630"></a>

## cef_display_convert_screen_rect_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_display_capi.h, строка 169 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_from_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1774631"></a>

## _cef_label_button_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_label_button_capi.h, строка 81 · prototype

```
_cef_label_button_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the text shown on the LabelButton.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774632"></a>

## cef_label_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_label_button_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_label_button_t * cef_label_button_create(struct _cef_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new LabelButton. A |delegate| must be provided to handle the button
click. |text| will be shown on the LabelButton and used as the default
accessible name.
```

<a id="sym-1774633"></a>

## cef_menu_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_menu_button_capi.h, строка 91 · prototype

```
CEF_EXPORT cef_menu_button_t * cef_menu_button_create(struct _cef_menu_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new MenuButton. A |delegate| must be provided to call show_menu()
when the button is clicked. |text| will be shown on the MenuButton and used
as the default accessible name. If |with_frame| is true (1) the button will
have a visible frame at all times, center alignment, additional padding and
a default minimum size of 70x33 DIP. If |with_frame| is false (0) the button
will only have a visible frame on hover/press, left alignment, less padding
and no default minimum size.
```

<a id="sym-1774634"></a>

## _cef_overlay_controller_t::cef_docking_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 92 · prototype

```
_cef_overlay_controller_t::cef_docking_mode_t(CEF_CALLBACK * get_docking_mode)
```

Комментарий исходника

```

Returns the docking mode for this overlay.
```

<a id="sym-1774635"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 117 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in parent
coordinates.
```

<a id="sym-1774636"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 123 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in DIP screen
coordinates.
```

<a id="sym-1774637"></a>

## _cef_overlay_controller_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 142 · prototype

```
_cef_overlay_controller_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this overlay in parent coordinates.
```

<a id="sym-1774638"></a>

## _cef_overlay_controller_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 159 · prototype

```
_cef_overlay_controller_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this overlay in parent coordinates.
```

<a id="sym-1774639"></a>

## _cef_overlay_controller_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_overlay_controller_capi.h, строка 173 · prototype

```
_cef_overlay_controller_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this overlay in parent coordinates.
```

<a id="sym-1774640"></a>

## _cef_panel_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_panel_capi.h, строка 132 · prototype

```
_cef_panel_t::size_t(CEF_CALLBACK * get_child_view_count)
```

Комментарий исходника

```

Returns the number of child Views.
```

<a id="sym-1774641"></a>

## cef_panel_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_panel_capi.h, строка 144 · prototype

```
CEF_EXPORT cef_panel_t * cef_panel_create(struct _cef_panel_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Panel.
```

<a id="sym-1774642"></a>

## _cef_scroll_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_scroll_view_capi.h, строка 76 · prototype

```
_cef_scroll_view_t::cef_rect_t(CEF_CALLBACK * get_visible_content_rect)
```

Комментарий исходника

```

Returns the visible region of the content View.
```

<a id="sym-1774643"></a>

## cef_scroll_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_scroll_view_capi.h, строка 105 · prototype

```
CEF_EXPORT cef_scroll_view_t * cef_scroll_view_create(struct _cef_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new ScrollView.
```

<a id="sym-1774644"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 87 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the currently displayed text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774645"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 117 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_selected_text)
```

Комментарий исходника

```

Returns the currently selected text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774646"></a>

## _cef_textfield_t::cef_range_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 135 · prototype

```
_cef_textfield_t::cef_range_t(CEF_CALLBACK * get_selected_range)
```

Комментарий исходника

```

Returns the selected logical text range.
```

<a id="sym-1774647"></a>

## _cef_textfield_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 146 · prototype

```
_cef_textfield_t::size_t(CEF_CALLBACK * get_cursor_position)
```

Комментарий исходника

```

Returns the current cursor position.
```

<a id="sym-1774648"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 157 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_text_color)
```

Комментарий исходника

```

Returns the text color.
```

<a id="sym-1774649"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 168 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_text_color)
```

Комментарий исходника

```

Returns the selection text color.
```

<a id="sym-1774650"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 181 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_background_color)
```

Комментарий исходника

```

Returns the selection background color.
```

<a id="sym-1774651"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 249 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_placeholder_text)
```

Комментарий исходника

```

Returns the placeholder text that will be displayed when the Textfield is
NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774652"></a>

## cef_textfield_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_textfield_capi.h, строка 268 · prototype

```
CEF_EXPORT cef_textfield_t * cef_textfield_create(struct _cef_textfield_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Textfield.
```

<a id="sym-1774653"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 101 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * get_type_string)
```

Комментарий исходника

```

Returns the type of this View as a string. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774654"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 111 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * to_string)
```

Комментарий исходника

```

Returns a string representation of this View which includes the type and
various type-specific identifying attributes. If |include_children| is
true (1) any child Views will also be included. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774655"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 189 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in parent coordinates,
or DIP screen coordinates if there is no parent.
```

<a id="sym-1774656"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 195 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in DIP screen
coordinates.
```

<a id="sym-1774657"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 208 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1774658"></a>

## _cef_view_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 221 · prototype

```
_cef_view_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this View. Position is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1774659"></a>

## _cef_view_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 234 · prototype

```
_cef_view_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1774660"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 241 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Returns the size this View would like to be if enough space is available.
Size is in parent coordinates, or DIP screen coordinates if there is no
parent.
```

<a id="sym-1774661"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 253 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Returns the minimum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1774662"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 259 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Returns the maximum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1774663"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 354 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_background_color)
```

Комментарий исходника

```

Returns the background color for this View. If the background color is
unset then the current `GetThemeColor(CEF_ColorPrimaryBackground)` value
will be returned. If this View belongs to an overlay (created with
cef_window_t::AddOverlayView), and the background color is unset, then a
value of transparent (0) will be returned.
```

<a id="sym-1774664"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_capi.h, строка 362 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_theme_color)
```

Комментарий исходника

```

Returns the current theme color associated with |color_id|, or the
placeholder color (red) if unset. See cef_color_ids.h for standard ID
values. Standard colors can be overridden and custom colors can be added
using cef_window_t::SetThemeColor.
```

<a id="sym-1774665"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_delegate_capi.h, строка 67 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Return the preferred size for |view|. The Layout will use this information
to determine the display size.
```

<a id="sym-1774666"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_delegate_capi.h, строка 74 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Return the minimum size for |view|.
```

<a id="sym-1774667"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_view_delegate_capi.h, строка 80 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Return the maximum size for |view|.
```

<a id="sym-1774668"></a>

## _cef_window_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_capi.h, строка 190 · prototype

```
_cef_window_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Get the Window title.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1774669"></a>

## _cef_window_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_capi.h, строка 281 · prototype

```
_cef_window_t::cef_rect_t(CEF_CALLBACK * get_client_area_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this Window's client area.
Position is in screen coordinates.
```

<a id="sym-1774670"></a>

## _cef_window_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_capi.h, строка 298 · prototype

```
_cef_window_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the platform window handle for this Window.
```

<a id="sym-1774671"></a>

## _cef_window_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_capi.h, строка 409 · prototype

```
_cef_window_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this Window (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1774672"></a>

## cef_window_create_top_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_capi.h, строка 416 · prototype

```
CEF_EXPORT cef_window_t * cef_window_create_top_level(struct _cef_window_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Window.
```

<a id="sym-1774673"></a>

## _cef_window_delegate_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_delegate_capi.h, строка 147 · prototype

```
_cef_window_delegate_t::cef_rect_t(CEF_CALLBACK * get_initial_bounds)
```

Комментарий исходника

```

Return the initial bounds for |window| in density independent pixel (DIP)
coordinates. If this function returns an NULL CefRect then
get_preferred_size() will be called to retrieve the size, and the window
will be placed on the screen with origin (0,0). This function can be used
in combination with cef_view_t::get_bounds_in_screen() to restore the
previous window bounds.
```

<a id="sym-1774674"></a>

## _cef_window_delegate_t::cef_show_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_delegate_capi.h, строка 154 · prototype

```
_cef_window_delegate_t::cef_show_state_t(CEF_CALLBACK * get_initial_show_state)
```

Комментарий исходника

```

Return the initial show state for |window|.
```

<a id="sym-1774675"></a>

## _cef_window_delegate_t::cef_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_delegate_capi.h, строка 195 · prototype

```
_cef_window_delegate_t::cef_state_t(CEF_CALLBACK * accepts_first_mouse)
```

Комментарий исходника

```

Return whether the view should accept the initial mouse-down event,
allowing it to respond to click-through behavior. If STATE_ENABLED is
returned, the view will be sent a mouseDown: message for an initial mouse-
down event, activating the view with one click, instead of clicking first
to make the window active and then clicking the view.

This function is only supported on macOS. For more details, refer to the
documentation of acceptsFirstMouse.
```

<a id="sym-1774676"></a>

## _cef_window_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/capi/views/cef_window_delegate_capi.h, строка 281 · prototype

```
_cef_window_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_window_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this Window. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1774677"></a>

## CefAccessibilityHandler::OnAccessibilityTreeChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_accessibility_handler.h, строка 56 · prototype

```
void CefAccessibilityHandler::OnAccessibilityTreeChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774678"></a>

## CefAccessibilityHandler::OnAccessibilityLocationChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_accessibility_handler.h, строка 63 · prototype

```
void CefAccessibilityHandler::OnAccessibilityLocationChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774679"></a>

## cef_api_hash

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_api_hash.h, строка 66 · prototype

```
CEF_EXPORT const char * cef_api_hash(int entry)
```

Комментарий исходника

```

Returns CEF API hashes for the libcef library. The returned string is owned
by the library and should not be freed. The |entry| parameter describes which
hash value will be returned:
0 - CEF_API_HASH_PLATFORM
1 - CEF_API_HASH_UNIVERSAL
2 - CEF_COMMIT_HASH (from cef_version.h)
```

<a id="sym-1774680"></a>

## CefExecuteProcess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 64 · prototype

```
int CefExecuteProcess(const CefMainArgs & args,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1774681"></a>

## CefInitialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 80 · prototype

```
bool CefInitialize(const CefMainArgs & args,const CefSettings & settings,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1774682"></a>

## CefGetExitCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 95 · prototype

```
int CefGetExitCode()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774683"></a>

## CefShutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 103 · prototype

```
void CefShutdown()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774684"></a>

## CefDoMessageLoopWork

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 121 · prototype

```
void CefDoMessageLoopWork()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774685"></a>

## CefRunMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 132 · prototype

```
void CefRunMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774686"></a>

## CefQuitMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 140 · prototype

```
void CefQuitMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774687"></a>

## CefApp::OnBeforeCommandLineProcessing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 162 · function

```
void CefApp::OnBeforeCommandLineProcessing(const CefString & process_type,CefRefPtr<CefCommandLine> command_line)
```

AST · строки 162–164

```
164 Пустое тело функции.
```

<a id="sym-1774688"></a>

## CefApp::OnRegisterCustomSchemes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 173 · function

```
void CefApp::OnRegisterCustomSchemes(CefRawPtr<CefSchemeRegistrar> registrar)
```

AST · строки 173–174

```
174 Пустое тело функции.
```

<a id="sym-1774689"></a>

## CefApp::GetResourceBundleHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 182 · function

```
CefRefPtr<CefResourceBundleHandler> CefApp::GetResourceBundleHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–184

```
183 Возвращает nullptr
```

<a id="sym-1774690"></a>

## CefApp::GetBrowserProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 191 · function

```
CefRefPtr<CefBrowserProcessHandler> CefApp::GetBrowserProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 191–193

```
192 Возвращает nullptr
```

<a id="sym-1774691"></a>

## CefApp::GetRenderProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_app.h, строка 200 · function

```
CefRefPtr<CefRenderProcessHandler> CefApp::GetRenderProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 200–202

```
201 Возвращает nullptr
```

<a id="sym-1774692"></a>

## CefAudioHandler::GetAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_audio_handler.h, строка 59 · function

```
bool CefAudioHandler::GetAudioParameters(CefRefPtr<CefBrowser> browser,CefAudioParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1774693"></a>

## CefAudioHandler::OnAudioStreamStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_audio_handler.h, строка 72 · prototype

```
void CefAudioHandler::OnAudioStreamStarted(CefRefPtr<CefBrowser> browser,const CefAudioParameters & params,int channels)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774694"></a>

## CefAudioHandler::OnAudioStreamPacket

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_audio_handler.h, строка 87 · prototype

```
void CefAudioHandler::OnAudioStreamPacket(CefRefPtr<CefBrowser> browser,const float ** data,int frames,int64_t pts)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774695"></a>

## CefAudioHandler::OnAudioStreamStopped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_audio_handler.h, строка 98 · prototype

```
void CefAudioHandler::OnAudioStreamStopped(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774696"></a>

## CefAudioHandler::OnAudioStreamError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_audio_handler.h, строка 107 · prototype

```
void CefAudioHandler::OnAudioStreamError(CefRefPtr<CefBrowser> browser,const CefString & message)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774697"></a>

## CefAuthCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_auth_callback.h, строка 54 · prototype

```
void CefAuthCallback::Continue(const CefString & username,const CefString & password)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774698"></a>

## CefAuthCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_auth_callback.h, строка 61 · prototype

```
void CefAuthCallback::Cancel()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774699"></a>

## CefBaseRefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 59 · prototype

```
void CefBaseRefCounted::AddRef() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774700"></a>

## CefBaseRefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 65 · prototype

```
bool CefBaseRefCounted::Release() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774701"></a>

## CefBaseRefCounted::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 70 · prototype

```
bool CefBaseRefCounted::HasOneRef() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774702"></a>

## CefBaseRefCounted::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 75 · prototype

```
bool CefBaseRefCounted::HasAtLeastOneRef() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774703"></a>

## CefBaseRefCounted::~CefBaseRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 78 · function

```
CefBaseRefCounted::~CefBaseRefCounted()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1774704"></a>

## CefBaseScoped::~CefBaseScoped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 86 · function

```
CefBaseScoped::~CefBaseScoped()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1774705"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 94 · prototype

```
CefRefCount::CefRefCount()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1774706"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 96 · prototype

```
CefRefCount::CefRefCount(const CefRefCount &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1774707"></a>

## CefRefCount::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 97 · prototype

```
CefRefCount & CefRefCount::operator =(const CefRefCount &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1774708"></a>

## CefRefCount::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 102 · function

```
void CefRefCount::AddRef() const
```

Передаёт управление ref_count_.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает ref_count_.Increment()
```

<a id="sym-1774709"></a>

## CefRefCount::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 107 · function

```
bool CefRefCount::Release() const
```

AST · строки 107–107

```
107 Возвращает !ref_count_.Decrement()
```

<a id="sym-1774710"></a>

## CefRefCount::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 112 · function

```
bool CefRefCount::HasOneRef() const
```

Возвращает результат ref_count_.IsOne без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает ref_count_.IsOne()
```

<a id="sym-1774711"></a>

## CefRefCount::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_base.h, строка 117 · function

```
bool CefRefCount::HasAtLeastOneRef() const
```

AST · строки 117–117

```
117 Возвращает !ref_count_.IsZero()
```

<a id="sym-1774712"></a>

## CefBrowser::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 69 · prototype

```
bool CefBrowser::IsValid()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774713"></a>

## CefBrowser::GetHost

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 76 · prototype

```
CefRefPtr<CefBrowserHost> CefBrowser::GetHost()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774714"></a>

## CefBrowser::CanGoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 82 · prototype

```
bool CefBrowser::CanGoBack()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774715"></a>

## CefBrowser::GoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 88 · prototype

```
void CefBrowser::GoBack()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774716"></a>

## CefBrowser::CanGoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 94 · prototype

```
bool CefBrowser::CanGoForward()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774717"></a>

## CefBrowser::GoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 100 · prototype

```
void CefBrowser::GoForward()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774718"></a>

## CefBrowser::IsLoading

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 106 · prototype

```
bool CefBrowser::IsLoading()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774719"></a>

## CefBrowser::Reload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 112 · prototype

```
void CefBrowser::Reload()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774720"></a>

## CefBrowser::ReloadIgnoreCache

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 118 · prototype

```
void CefBrowser::ReloadIgnoreCache()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774721"></a>

## CefBrowser::StopLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 124 · prototype

```
void CefBrowser::StopLoad()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774722"></a>

## CefBrowser::GetIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 131 · prototype

```
int CefBrowser::GetIdentifier()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774723"></a>

## CefBrowser::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 138 · prototype

```
bool CefBrowser::IsSame(CefRefPtr<CefBrowser> that)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774724"></a>

## CefBrowser::IsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 144 · prototype

```
bool CefBrowser::IsPopup()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774725"></a>

## CefBrowser::HasDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 150 · prototype

```
bool CefBrowser::HasDocument()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774726"></a>

## CefBrowser::GetMainFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 162 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetMainFrame()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774727"></a>

## CefBrowser::GetFocusedFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 168 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFocusedFrame()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774728"></a>

## CefBrowser::GetFrameByIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 174 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByIdentifier(const CefString & identifier)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774729"></a>

## CefBrowser::GetFrameByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 181 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByName(const CefString & name)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774730"></a>

## CefBrowser::GetFrameCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 187 · prototype

```
size_t CefBrowser::GetFrameCount()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774731"></a>

## CefBrowser::GetFrameIdentifiers

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 193 · prototype

```
void CefBrowser::GetFrameIdentifiers(std::vector<CefString> & identifiers)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774732"></a>

## CefBrowser::GetFrameNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 199 · prototype

```
void CefBrowser::GetFrameNames(std::vector<CefString> & names)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774733"></a>

## CefRunFileDialogCallback::OnFileDialogDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 215 · prototype

```
void CefRunFileDialogCallback::OnFileDialogDismissed(const std::vector<CefString> & file_paths)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774734"></a>

## CefNavigationEntryVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 234 · prototype

```
bool CefNavigationEntryVisitor::Visit(CefRefPtr<CefNavigationEntry> entry,bool current,int index,int total)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774735"></a>

## CefPdfPrintCallback::OnPdfPrintFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 253 · prototype

```
void CefPdfPrintCallback::OnPdfPrintFinished(const CefString & path,bool ok)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774736"></a>

## CefDownloadImageCallback::OnDownloadImageFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 270 · prototype

```
void CefDownloadImageCallback::OnDownloadImageFinished(const CefString & image_url,int http_status_code,CefRefPtr<CefImage> image)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774737"></a>

## CefBrowserHost::CreateBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 301 · prototype

```
bool CefBrowserHost::CreateBrowser(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1774738"></a>

## CefBrowserHost::CreateBrowserSync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 319 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::CreateBrowserSync(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1774739"></a>

## CefBrowserHost::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 331 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::GetBrowser()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774740"></a>

## CefBrowserHost::CloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 344 · prototype

```
void CefBrowserHost::CloseBrowser(bool force_close)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774741"></a>

## CefBrowserHost::TryCloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 356 · prototype

```
bool CefBrowserHost::TryCloseBrowser()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774742"></a>

## CefBrowserHost::SetFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 362 · prototype

```
void CefBrowserHost::SetFocus(bool focus)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774743"></a>

## CefBrowserHost::GetWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 371 · prototype

```
CefWindowHandle CefBrowserHost::GetWindowHandle()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774744"></a>

## CefBrowserHost::GetOpenerWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 380 · prototype

```
CefWindowHandle CefBrowserHost::GetOpenerWindowHandle()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774745"></a>

## CefBrowserHost::HasView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 386 · prototype

```
bool CefBrowserHost::HasView()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774746"></a>

## CefBrowserHost::GetClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 392 · prototype

```
CefRefPtr<CefClient> CefBrowserHost::GetClient()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774747"></a>

## CefBrowserHost::GetRequestContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 398 · prototype

```
CefRefPtr<CefRequestContext> CefBrowserHost::GetRequestContext()
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774748"></a>

## CefBrowserHost::CanZoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 405 · prototype

```
bool CefBrowserHost::CanZoom(cef_zoom_command_t command)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774749"></a>

## CefBrowserHost::Zoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 413 · prototype

```
void CefBrowserHost::Zoom(cef_zoom_command_t command)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774750"></a>

## CefBrowserHost::GetDefaultZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 420 · prototype

```
double CefBrowserHost::GetDefaultZoomLevel()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774751"></a>

## CefBrowserHost::GetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 427 · prototype

```
double CefBrowserHost::GetZoomLevel()
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774752"></a>

## CefBrowserHost::SetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 436 · prototype

```
void CefBrowserHost::SetZoomLevel(double zoomLevel)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774753"></a>

## CefBrowserHost::RunFileDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 456 · prototype

```
void CefBrowserHost::RunFileDialog(FileDialogMode mode,const CefString & title,const CefString & default_file_path,const std::vector<CefString> & accept_filters,CefRefPtr<CefRunFileDialogCallback> callback)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774754"></a>

## CefBrowserHost::StartDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 466 · prototype

```
void CefBrowserHost::StartDownload(const CefString & url)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774755"></a>

## CefBrowserHost::DownloadImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 481 · prototype

```
void CefBrowserHost::DownloadImage(const CefString & image_url,bool is_favicon,uint32_t max_image_size,bool bypass_cache,CefRefPtr<CefDownloadImageCallback> callback)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774756"></a>

## CefBrowserHost::Print

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 491 · prototype

```
void CefBrowserHost::Print()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774757"></a>

## CefBrowserHost::PrintToPDF

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 500 · prototype

```
void CefBrowserHost::PrintToPDF(const CefString & path,const CefPdfPrintSettings & settings,CefRefPtr<CefPdfPrintCallback> callback)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774758"></a>

## CefBrowserHost::Find

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 514 · prototype

```
void CefBrowserHost::Find(const CefString & searchText,bool forward,bool matchCase,bool findNext)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774759"></a>

## CefBrowserHost::StopFinding

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 523 · prototype

```
void CefBrowserHost::StopFinding(bool clearSelection)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774760"></a>

## CefBrowserHost::ShowDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 536 · prototype

```
void CefBrowserHost::ShowDevTools(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefBrowserSettings & settings,const CefPoint & inspect_element_at)
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774761"></a>

## CefBrowserHost::CloseDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 545 · prototype

```
void CefBrowserHost::CloseDevTools()
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774762"></a>

## CefBrowserHost::HasDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 552 · prototype

```
bool CefBrowserHost::HasDevTools()
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774763"></a>

## CefBrowserHost::SendDevToolsMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 587 · prototype

```
bool CefBrowserHost::SendDevToolsMessage(const void * message,size_t message_size)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774764"></a>

## CefBrowserHost::ExecuteDevToolsMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 603 · prototype

```
int CefBrowserHost::ExecuteDevToolsMethod(int message_id,const CefString & method,CefRefPtr<CefDictionaryValue> params)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774765"></a>

## CefBrowserHost::AddDevToolsMessageObserver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 614 · prototype

```
CefRefPtr<CefRegistration> CefBrowserHost::AddDevToolsMessageObserver(CefRefPtr<CefDevToolsMessageObserver> observer)
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774766"></a>

## CefBrowserHost::GetNavigationEntries

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 623 · prototype

```
void CefBrowserHost::GetNavigationEntries(CefRefPtr<CefNavigationEntryVisitor> visitor,bool current_only)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774767"></a>

## CefBrowserHost::ReplaceMisspelling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 632 · prototype

```
void CefBrowserHost::ReplaceMisspelling(const CefString & word)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774768"></a>

## CefBrowserHost::AddWordToDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 638 · prototype

```
void CefBrowserHost::AddWordToDictionary(const CefString & word)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774769"></a>

## CefBrowserHost::IsWindowRenderingDisabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 644 · prototype

```
bool CefBrowserHost::IsWindowRenderingDisabled()
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774770"></a>

## CefBrowserHost::WasResized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 653 · prototype

```
void CefBrowserHost::WasResized()
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774771"></a>

## CefBrowserHost::WasHidden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 661 · prototype

```
void CefBrowserHost::WasHidden(bool hidden)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774772"></a>

## CefBrowserHost::NotifyScreenInfoChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 672 · prototype

```
void CefBrowserHost::NotifyScreenInfoChanged()
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774773"></a>

## CefBrowserHost::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 680 · prototype

```
void CefBrowserHost::Invalidate(PaintElementType type)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774774"></a>

## CefBrowserHost::SendExternalBeginFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 687 · prototype

```
void CefBrowserHost::SendExternalBeginFrame()
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774775"></a>

## CefBrowserHost::SendKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 693 · prototype

```
void CefBrowserHost::SendKeyEvent(const CefKeyEvent & event)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774776"></a>

## CefBrowserHost::SendMouseClickEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 700 · prototype

```
void CefBrowserHost::SendMouseClickEvent(const CefMouseEvent & event,MouseButtonType type,bool mouseUp,int clickCount)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774777"></a>

## CefBrowserHost::SendMouseMoveEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 710 · prototype

```
void CefBrowserHost::SendMouseMoveEvent(const CefMouseEvent & event,bool mouseLeave)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774778"></a>

## CefBrowserHost::SendMouseWheelEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 722 · prototype

```
void CefBrowserHost::SendMouseWheelEvent(const CefMouseEvent & event,int deltaX,int deltaY)
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774779"></a>

## CefBrowserHost::SendTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 730 · prototype

```
void CefBrowserHost::SendTouchEvent(const CefTouchEvent & event)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774780"></a>

## CefBrowserHost::SendCaptureLostEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 736 · prototype

```
void CefBrowserHost::SendCaptureLostEvent()
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774781"></a>

## CefBrowserHost::NotifyMoveOrResizeStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 743 · prototype

```
void CefBrowserHost::NotifyMoveOrResizeStarted()
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774782"></a>

## CefBrowserHost::GetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 753 · prototype

```
int CefBrowserHost::GetWindowlessFrameRate()
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774783"></a>

## CefBrowserHost::SetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 763 · prototype

```
void CefBrowserHost::SetWindowlessFrameRate(int frame_rate)
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774784"></a>

## CefBrowserHost::ImeSetComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 791 · prototype

```
void CefBrowserHost::ImeSetComposition(const CefString & text,const std::vector<CefCompositionUnderline> & underlines,const CefRange & replacement_range,const CefRange & selection_range)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774785"></a>

## CefBrowserHost::ImeCommitText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 807 · prototype

```
void CefBrowserHost::ImeCommitText(const CefString & text,const CefRange & replacement_range,int relative_cursor_pos)
```

Явное объявление · строки 807–807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774786"></a>

## CefBrowserHost::ImeFinishComposingText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 818 · prototype

```
void CefBrowserHost::ImeFinishComposingText(bool keep_selection)
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774787"></a>

## CefBrowserHost::ImeCancelComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 827 · prototype

```
void CefBrowserHost::ImeCancelComposition()
```

Явное объявление · строки 827–827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774788"></a>

## CefBrowserHost::DragTargetDragEnter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 839 · prototype

```
void CefBrowserHost::DragTargetDragEnter(CefRefPtr<CefDragData> drag_data,const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 839–839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774789"></a>

## CefBrowserHost::DragTargetDragOver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 850 · prototype

```
void CefBrowserHost::DragTargetDragOver(const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774790"></a>

## CefBrowserHost::DragTargetDragLeave

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 859 · prototype

```
void CefBrowserHost::DragTargetDragLeave()
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774791"></a>

## CefBrowserHost::DragTargetDrop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 869 · prototype

```
void CefBrowserHost::DragTargetDrop(const CefMouseEvent & event)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774792"></a>

## CefBrowserHost::DragSourceEndedAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 881 · prototype

```
void CefBrowserHost::DragSourceEndedAt(int x,int y,DragOperationsMask op)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774793"></a>

## CefBrowserHost::DragSourceSystemDragEnded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 893 · prototype

```
void CefBrowserHost::DragSourceSystemDragEnded()
```

Явное объявление · строки 893–893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774794"></a>

## CefBrowserHost::GetVisibleNavigationEntry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 900 · prototype

```
CefRefPtr<CefNavigationEntry> CefBrowserHost::GetVisibleNavigationEntry()
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774795"></a>

## CefBrowserHost::SetAccessibilityState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 929 · prototype

```
void CefBrowserHost::SetAccessibilityState(cef_state_t accessibility_state)
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774796"></a>

## CefBrowserHost::SetAutoResizeEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 937 · prototype

```
void CefBrowserHost::SetAutoResizeEnabled(bool enabled,const CefSize & min_size,const CefSize & max_size)
```

Явное объявление · строки 937–937

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774797"></a>

## CefBrowserHost::SetAudioMuted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 945 · prototype

```
void CefBrowserHost::SetAudioMuted(bool mute)
```

Явное объявление · строки 945–945

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774798"></a>

## CefBrowserHost::IsAudioMuted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 952 · prototype

```
bool CefBrowserHost::IsAudioMuted()
```

Явное объявление · строки 952–952

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774799"></a>

## CefBrowserHost::IsFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 962 · prototype

```
bool CefBrowserHost::IsFullscreen()
```

Явное объявление · строки 962–962

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774800"></a>

## CefBrowserHost::ExitFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 976 · prototype

```
void CefBrowserHost::ExitFullscreen(bool will_cause_resize)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774801"></a>

## CefBrowserHost::CanExecuteChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 984 · prototype

```
bool CefBrowserHost::CanExecuteChromeCommand(int command_id)
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774802"></a>

## CefBrowserHost::ExecuteChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 992 · prototype

```
void CefBrowserHost::ExecuteChromeCommand(int command_id,cef_window_open_disposition_t disposition)
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774803"></a>

## CefBrowserHost::IsRenderProcessUnresponsive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 1005 · prototype

```
bool CefBrowserHost::IsRenderProcessUnresponsive()
```

Явное объявление · строки 1005–1005

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774804"></a>

## CefBrowserHost::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser.h, строка 1012 · prototype

```
cef_runtime_style_t CefBrowserHost::GetRuntimeStyle()
```

Явное объявление · строки 1012–1012

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774805"></a>

## CefBrowserProcessHandler::OnRegisterCustomPreferences

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 78 · function

```
void CefBrowserProcessHandler::OnRegisterCustomPreferences(cef_preferences_type_t type,CefRawPtr<CefPreferenceRegistrar> registrar)
```

AST · строки 78–80

```
80 Пустое тело функции.
```

<a id="sym-1774806"></a>

## CefBrowserProcessHandler::OnContextInitialized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 87 · function

```
void CefBrowserProcessHandler::OnContextInitialized()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1774807"></a>

## CefBrowserProcessHandler::OnBeforeChildProcessLaunch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 97 · function

```
void CefBrowserProcessHandler::OnBeforeChildProcessLaunch(CefRefPtr<CefCommandLine> command_line)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1774808"></a>

## CefBrowserProcessHandler::OnAlreadyRunningAppRelaunch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 119 · function

```
bool CefBrowserProcessHandler::OnAlreadyRunningAppRelaunch(CefRefPtr<CefCommandLine> command_line,const CefString & current_directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–123

```
122 Возвращает false
```

<a id="sym-1774809"></a>

## CefBrowserProcessHandler::OnScheduleMessagePumpWork

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 139 · function

```
void CefBrowserProcessHandler::OnScheduleMessagePumpWork(int64_t delay_ms)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1774810"></a>

## CefBrowserProcessHandler::GetDefaultClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 150 · function

```
CefRefPtr<CefClient> CefBrowserProcessHandler::GetDefaultClient()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 150–150

```
150 Возвращает nullptr
```

<a id="sym-1774811"></a>

## CefBrowserProcessHandler::GetDefaultRequestContextHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_browser_process_handler.h, строка 161 · function

```
CefRefPtr<CefRequestContextHandler> CefBrowserProcessHandler::GetDefaultRequestContextHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–163

```
162 Возвращает nullptr
```

<a id="sym-1774812"></a>

## CefCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_callback.h, строка 53 · prototype

```
void CefCallback::Continue()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774813"></a>

## CefCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_callback.h, строка 59 · prototype

```
void CefCallback::Cancel()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774814"></a>

## CefCompletionCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_callback.h, строка 72 · prototype

```
void CefCompletionCallback::OnComplete()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774815"></a>

## CefClient::GetAudioHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 72 · function

```
CefRefPtr<CefAudioHandler> CefClient::GetAudioHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1774816"></a>

## CefClient::GetCommandHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 79 · function

```
CefRefPtr<CefCommandHandler> CefClient::GetCommandHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-1774817"></a>

## CefClient::GetContextMenuHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 86 · function

```
CefRefPtr<CefContextMenuHandler> CefClient::GetContextMenuHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–88

```
87 Возвращает nullptr
```

<a id="sym-1774818"></a>

## CefClient::GetDialogHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 95 · function

```
CefRefPtr<CefDialogHandler> CefClient::GetDialogHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–95

```
95 Возвращает nullptr
```

<a id="sym-1774819"></a>

## CefClient::GetDisplayHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 101 · function

```
CefRefPtr<CefDisplayHandler> CefClient::GetDisplayHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–101

```
101 Возвращает nullptr
```

<a id="sym-1774820"></a>

## CefClient::GetDownloadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 108 · function

```
CefRefPtr<CefDownloadHandler> CefClient::GetDownloadHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–108

```
108 Возвращает nullptr
```

<a id="sym-1774821"></a>

## CefClient::GetDragHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 114 · function

```
CefRefPtr<CefDragHandler> CefClient::GetDragHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-1774822"></a>

## CefClient::GetFindHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 120 · function

```
CefRefPtr<CefFindHandler> CefClient::GetFindHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 120–120

```
120 Возвращает nullptr
```

<a id="sym-1774823"></a>

## CefClient::GetFocusHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 126 · function

```
CefRefPtr<CefFocusHandler> CefClient::GetFocusHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 126–126

```
126 Возвращает nullptr
```

<a id="sym-1774824"></a>

## CefClient::GetFrameHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 134 · function

```
CefRefPtr<CefFrameHandler> CefClient::GetFrameHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-1774825"></a>

## CefClient::GetPermissionHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 140 · function

```
CefRefPtr<CefPermissionHandler> CefClient::GetPermissionHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 140–142

```
141 Возвращает nullptr
```

<a id="sym-1774826"></a>

## CefClient::GetJSDialogHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 149 · function

```
CefRefPtr<CefJSDialogHandler> CefClient::GetJSDialogHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–149

```
149 Возвращает nullptr
```

<a id="sym-1774827"></a>

## CefClient::GetKeyboardHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 155 · function

```
CefRefPtr<CefKeyboardHandler> CefClient::GetKeyboardHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-1774828"></a>

## CefClient::GetLifeSpanHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 161 · function

```
CefRefPtr<CefLifeSpanHandler> CefClient::GetLifeSpanHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-1774829"></a>

## CefClient::GetLoadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 167 · function

```
CefRefPtr<CefLoadHandler> CefClient::GetLoadHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–167

```
167 Возвращает nullptr
```

<a id="sym-1774830"></a>

## CefClient::GetPrintHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 174 · function

```
CefRefPtr<CefPrintHandler> CefClient::GetPrintHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–174

```
174 Возвращает nullptr
```

<a id="sym-1774831"></a>

## CefClient::GetRenderHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 180 · function

```
CefRefPtr<CefRenderHandler> CefClient::GetRenderHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 180–180

```
180 Возвращает nullptr
```

<a id="sym-1774832"></a>

## CefClient::GetRequestHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 186 · function

```
CefRefPtr<CefRequestHandler> CefClient::GetRequestHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 186–186

```
186 Возвращает nullptr
```

<a id="sym-1774833"></a>

## CefClient::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_client.h, строка 194 · function

```
bool CefClient::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–199

```
198 Возвращает false
```

<a id="sym-1774834"></a>

## CefCommandHandler::OnChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_handler.h, строка 61 · function

```
bool CefCommandHandler::OnChromeCommand(CefRefPtr<CefBrowser> browser,int command_id,cef_window_open_disposition_t disposition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–65

```
64 Возвращает false
```

<a id="sym-1774835"></a>

## CefCommandHandler::IsChromeAppMenuItemVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_handler.h, строка 73 · function

```
bool CefCommandHandler::IsChromeAppMenuItemVisible(CefRefPtr<CefBrowser> browser,int command_id)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1774836"></a>

## CefCommandHandler::IsChromeAppMenuItemEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_handler.h, строка 84 · function

```
bool CefCommandHandler::IsChromeAppMenuItemEnabled(CefRefPtr<CefBrowser> browser,int command_id)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-1774837"></a>

## CefCommandHandler::IsChromePageActionIconVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_handler.h, строка 95 · function

```
bool CefCommandHandler::IsChromePageActionIconVisible(cef_chrome_page_action_icon_type_t icon_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1774838"></a>

## CefCommandHandler::IsChromeToolbarButtonVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_handler.h, строка 106 · function

```
bool CefCommandHandler::IsChromeToolbarButtonVisible(cef_chrome_toolbar_button_type_t button_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1774839"></a>

## CefCommandLine::CreateCommandLine

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 67 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::CreateCommandLine()
```

Комментарий исходника

```
--cef(api_hash_check)--
```

<a id="sym-1774840"></a>

## CefCommandLine::GetGlobalCommandLine

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 74 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::GetGlobalCommandLine()
```

Комментарий исходника

```
--cef(api_hash_check)--
```

<a id="sym-1774841"></a>

## CefCommandLine::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 81 · prototype

```
bool CefCommandLine::IsValid()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774842"></a>

## CefCommandLine::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 88 · prototype

```
bool CefCommandLine::IsReadOnly()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774843"></a>

## CefCommandLine::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 94 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::Copy()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774844"></a>

## CefCommandLine::InitFromArgv

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 102 · prototype

```
void CefCommandLine::InitFromArgv(int argc,const char * const * argv)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774845"></a>

## CefCommandLine::InitFromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 109 · prototype

```
void CefCommandLine::InitFromString(const CefString & command_line)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774846"></a>

## CefCommandLine::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 116 · prototype

```
void CefCommandLine::Reset()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774847"></a>

## CefCommandLine::GetArgv

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 124 · prototype

```
void CefCommandLine::GetArgv(std::vector<CefString> & argv)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774848"></a>

## CefCommandLine::GetCommandLineString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 131 · prototype

```
CefString CefCommandLine::GetCommandLineString()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774849"></a>

## CefCommandLine::GetProgram

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 137 · prototype

```
CefString CefCommandLine::GetProgram()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774850"></a>

## CefCommandLine::SetProgram

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 143 · prototype

```
void CefCommandLine::SetProgram(const CefString & program)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774851"></a>

## CefCommandLine::HasSwitches

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 149 · prototype

```
bool CefCommandLine::HasSwitches()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774852"></a>

## CefCommandLine::HasSwitch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 155 · prototype

```
bool CefCommandLine::HasSwitch(const CefString & name)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774853"></a>

## CefCommandLine::GetSwitchValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 162 · prototype

```
CefString CefCommandLine::GetSwitchValue(const CefString & name)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774854"></a>

## CefCommandLine::GetSwitches

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 169 · prototype

```
void CefCommandLine::GetSwitches(SwitchMap & switches)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774855"></a>

## CefCommandLine::AppendSwitch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 175 · prototype

```
void CefCommandLine::AppendSwitch(const CefString & name)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774856"></a>

## CefCommandLine::AppendSwitchWithValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 182 · prototype

```
void CefCommandLine::AppendSwitchWithValue(const CefString & name,const CefString & value)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774857"></a>

## CefCommandLine::HasArguments

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 189 · prototype

```
bool CefCommandLine::HasArguments()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774858"></a>

## CefCommandLine::GetArguments

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 195 · prototype

```
void CefCommandLine::GetArguments(ArgumentList & arguments)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774859"></a>

## CefCommandLine::AppendArgument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 201 · prototype

```
void CefCommandLine::AppendArgument(const CefString & argument)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774860"></a>

## CefCommandLine::PrependWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_command_line.h, строка 208 · prototype

```
void CefCommandLine::PrependWrapper(const CefString & wrapper)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774861"></a>

## CefRunContextMenuCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 59 · prototype

```
void CefRunContextMenuCallback::Continue(int command_id,cef_event_flags_t event_flags)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774862"></a>

## CefRunContextMenuCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 65 · prototype

```
void CefRunContextMenuCallback::Cancel()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774863"></a>

## CefRunQuickMenuCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 79 · prototype

```
void CefRunQuickMenuCallback::Continue(int command_id,cef_event_flags_t event_flags)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774864"></a>

## CefRunQuickMenuCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 85 · prototype

```
void CefRunQuickMenuCallback::Cancel()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774865"></a>

## CefContextMenuHandler::OnBeforeContextMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 106 · function

```
void CefContextMenuHandler::OnBeforeContextMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,CefRefPtr<CefMenuModel> model)
```

AST · строки 106–109

```
109 Пустое тело функции.
```

<a id="sym-1774866"></a>

## CefContextMenuHandler::RunContextMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 120 · function

```
bool CefContextMenuHandler::RunContextMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,CefRefPtr<CefMenuModel> model,CefRefPtr<CefRunContextMenuCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–126

```
125 Возвращает false
```

<a id="sym-1774867"></a>

## CefContextMenuHandler::OnContextMenuCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 138 · function

```
bool CefContextMenuHandler::OnContextMenuCommand(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,int command_id,EventFlags event_flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–144

```
143 Возвращает false
```

<a id="sym-1774868"></a>

## CefContextMenuHandler::OnContextMenuDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 151 · function

```
void CefContextMenuHandler::OnContextMenuDismissed(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-1774869"></a>

## CefContextMenuHandler::RunQuickMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 163 · function

```
bool CefContextMenuHandler::RunQuickMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefPoint & location,const CefSize & size,QuickMenuEditStateFlags edit_state_flags,CefRefPtr<CefRunQuickMenuCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–170

```
169 Возвращает false
```

<a id="sym-1774870"></a>

## CefContextMenuHandler::OnQuickMenuCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 179 · function

```
bool CefContextMenuHandler::OnQuickMenuCommand(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int command_id,EventFlags event_flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–184

```
183 Возвращает false
```

<a id="sym-1774871"></a>

## CefContextMenuHandler::OnQuickMenuDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 191 · function

```
void CefContextMenuHandler::OnQuickMenuDismissed(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 191–192

```
192 Пустое тело функции.
```

<a id="sym-1774872"></a>

## CefContextMenuParams::GetXCoord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 212 · prototype

```
int CefContextMenuParams::GetXCoord()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774873"></a>

## CefContextMenuParams::GetYCoord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 219 · prototype

```
int CefContextMenuParams::GetYCoord()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774874"></a>

## CefContextMenuParams::GetTypeFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 226 · prototype

```
TypeFlags CefContextMenuParams::GetTypeFlags()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774875"></a>

## CefContextMenuParams::GetLinkUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 233 · prototype

```
CefString CefContextMenuParams::GetLinkUrl()
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774876"></a>

## CefContextMenuParams::GetUnfilteredLinkUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 240 · prototype

```
CefString CefContextMenuParams::GetUnfilteredLinkUrl()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774877"></a>

## CefContextMenuParams::GetSourceUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 248 · prototype

```
CefString CefContextMenuParams::GetSourceUrl()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774878"></a>

## CefContextMenuParams::HasImageContents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 255 · prototype

```
bool CefContextMenuParams::HasImageContents()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774879"></a>

## CefContextMenuParams::GetTitleText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 262 · prototype

```
CefString CefContextMenuParams::GetTitleText()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774880"></a>

## CefContextMenuParams::GetPageUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 269 · prototype

```
CefString CefContextMenuParams::GetPageUrl()
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774881"></a>

## CefContextMenuParams::GetFrameUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 275 · prototype

```
CefString CefContextMenuParams::GetFrameUrl()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774882"></a>

## CefContextMenuParams::GetFrameCharset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 282 · prototype

```
CefString CefContextMenuParams::GetFrameCharset()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774883"></a>

## CefContextMenuParams::GetMediaType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 288 · prototype

```
MediaType CefContextMenuParams::GetMediaType()
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774884"></a>

## CefContextMenuParams::GetMediaStateFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 295 · prototype

```
MediaStateFlags CefContextMenuParams::GetMediaStateFlags()
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774885"></a>

## CefContextMenuParams::GetSelectionText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 302 · prototype

```
CefString CefContextMenuParams::GetSelectionText()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774886"></a>

## CefContextMenuParams::GetMisspelledWord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 309 · prototype

```
CefString CefContextMenuParams::GetMisspelledWord()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774887"></a>

## CefContextMenuParams::GetDictionarySuggestions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 316 · prototype

```
bool CefContextMenuParams::GetDictionarySuggestions(std::vector<CefString> & suggestions)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774888"></a>

## CefContextMenuParams::IsEditable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 323 · prototype

```
bool CefContextMenuParams::IsEditable()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774889"></a>

## CefContextMenuParams::IsSpellCheckEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 330 · prototype

```
bool CefContextMenuParams::IsSpellCheckEnabled()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774890"></a>

## CefContextMenuParams::GetEditStateFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 337 · prototype

```
EditStateFlags CefContextMenuParams::GetEditStateFlags()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774891"></a>

## CefContextMenuParams::IsCustomMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_context_menu_handler.h, строка 344 · prototype

```
bool CefContextMenuParams::IsCustomMenu()
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774892"></a>

## CefCookieManager::GetGlobalManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 66 · prototype

```
CefRefPtr<CefCookieManager> CefCookieManager::GetGlobalManager(CefRefPtr<CefCompletionCallback> callback)
```

Комментарий исходника

```
--cef(optional_param=callback)--
```

<a id="sym-1774893"></a>

## CefCookieManager::VisitAllCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 75 · prototype

```
bool CefCookieManager::VisitAllCookies(CefRefPtr<CefCookieVisitor> visitor)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774894"></a>

## CefCookieManager::VisitUrlCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 85 · prototype

```
bool CefCookieManager::VisitUrlCookies(const CefString & url,bool includeHttpOnly,CefRefPtr<CefCookieVisitor> visitor)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774895"></a>

## CefCookieManager::SetCookie

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 99 · prototype

```
bool CefCookieManager::SetCookie(const CefString & url,const CefCookie & cookie,CefRefPtr<CefSetCookieCallback> callback)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774896"></a>

## CefCookieManager::DeleteCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 116 · prototype

```
bool CefCookieManager::DeleteCookies(const CefString & url,const CefString & cookie_name,CefRefPtr<CefDeleteCookiesCallback> callback)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774897"></a>

## CefCookieManager::FlushStore

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 126 · prototype

```
bool CefCookieManager::FlushStore(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774898"></a>

## CefCookieVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 144 · prototype

```
bool CefCookieVisitor::Visit(const CefCookie & cookie,int count,int total,bool & deleteCookie)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774899"></a>

## CefSetCookieCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 162 · prototype

```
void CefSetCookieCallback::OnComplete(bool success)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774900"></a>

## CefDeleteCookiesCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_cookie.h, строка 177 · prototype

```
void CefDeleteCookiesCallback::OnComplete(int num_deleted)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774901"></a>

## CefCrashReportingEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_crash_util.h, строка 135 · prototype

```
bool CefCrashReportingEnabled()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774902"></a>

## CefSetCrashKeyValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_crash_util.h, строка 143 · prototype

```
void CefSetCrashKeyValue(const CefString & key,const CefString & value)
```

Комментарий исходника

```
--cef(optional_param=value)--
```

<a id="sym-1774903"></a>

## CefDevToolsMessageObserver::OnDevToolsMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_devtools_message_observer.h, строка 75 · function

```
bool CefDevToolsMessageObserver::OnDevToolsMessage(CefRefPtr<CefBrowser> browser,const void * message,size_t message_size)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–79

```
78 Возвращает false
```

<a id="sym-1774904"></a>

## CefDevToolsMessageObserver::OnDevToolsMethodResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_devtools_message_observer.h, строка 94 · function

```
void CefDevToolsMessageObserver::OnDevToolsMethodResult(CefRefPtr<CefBrowser> browser,int message_id,bool success,const void * result,size_t result_size)
```

AST · строки 94–98

```
98 Пустое тело функции.
```

<a id="sym-1774905"></a>

## CefDevToolsMessageObserver::OnDevToolsEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_devtools_message_observer.h, строка 109 · function

```
void CefDevToolsMessageObserver::OnDevToolsEvent(CefRefPtr<CefBrowser> browser,const CefString & method,const void * params,size_t params_size)
```

AST · строки 109–112

```
112 Пустое тело функции.
```

<a id="sym-1774906"></a>

## CefDevToolsMessageObserver::OnDevToolsAgentAttached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_devtools_message_observer.h, строка 120 · function

```
void CefDevToolsMessageObserver::OnDevToolsAgentAttached(CefRefPtr<CefBrowser> browser)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1774907"></a>

## CefDevToolsMessageObserver::OnDevToolsAgentDetached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_devtools_message_observer.h, строка 129 · function

```
void CefDevToolsMessageObserver::OnDevToolsAgentDetached(CefRefPtr<CefBrowser> browser)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1774908"></a>

## CefFileDialogCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dialog_handler.h, строка 56 · prototype

```
void CefFileDialogCallback::Continue(const std::vector<CefString> & file_paths)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774909"></a>

## CefFileDialogCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dialog_handler.h, строка 62 · prototype

```
void CefFileDialogCallback::Cancel()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774910"></a>

## CefDialogHandler::OnFileDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dialog_handler.h, строка 97 · function

```
bool CefDialogHandler::OnFileDialog(CefRefPtr<CefBrowser> browser,FileDialogMode mode,const CefString & title,const CefString & default_file_path,const std::vector<CefString> & accept_filters,const std::vector<CefString> & accept_extensions,const std::vector<CefString> & accept_descriptions,CefRefPtr<CefFileDialogCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–106

```
105 Возвращает false
```

<a id="sym-1774911"></a>

## CefDisplayHandler::OnAddressChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 56 · function

```
void CefDisplayHandler::OnAddressChange(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & url)
```

AST · строки 56–58

```
58 Пустое тело функции.
```

<a id="sym-1774912"></a>

## CefDisplayHandler::OnTitleChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 64 · function

```
void CefDisplayHandler::OnTitleChange(CefRefPtr<CefBrowser> browser,const CefString & title)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1774913"></a>

## CefDisplayHandler::OnFaviconURLChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 71 · function

```
void CefDisplayHandler::OnFaviconURLChange(CefRefPtr<CefBrowser> browser,const std::vector<CefString> & icon_urls)
```

AST · строки 71–72

```
72 Пустое тело функции.
```

<a id="sym-1774914"></a>

## CefDisplayHandler::OnFullscreenModeChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 86 · function

```
void CefDisplayHandler::OnFullscreenModeChange(CefRefPtr<CefBrowser> browser,bool fullscreen)
```

AST · строки 86–87

```
87 Пустое тело функции.
```

<a id="sym-1774915"></a>

## CefDisplayHandler::OnTooltip

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 98 · function

```
bool CefDisplayHandler::OnTooltip(CefRefPtr<CefBrowser> browser,CefString & text)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–100

```
99 Возвращает false
```

<a id="sym-1774916"></a>

## CefDisplayHandler::OnStatusMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 107 · function

```
void CefDisplayHandler::OnStatusMessage(CefRefPtr<CefBrowser> browser,const CefString & value)
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1774917"></a>

## CefDisplayHandler::OnConsoleMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 115 · function

```
bool CefDisplayHandler::OnConsoleMessage(CefRefPtr<CefBrowser> browser,cef_log_severity_t level,const CefString & message,const CefString & source,int line)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–121

```
120 Возвращает false
```

<a id="sym-1774918"></a>

## CefDisplayHandler::OnAutoResize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 130 · function

```
bool CefDisplayHandler::OnAutoResize(CefRefPtr<CefBrowser> browser,const CefSize & new_size)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1774919"></a>

## CefDisplayHandler::OnLoadingProgressChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 140 · function

```
void CefDisplayHandler::OnLoadingProgressChange(CefRefPtr<CefBrowser> browser,double progress)
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1774920"></a>

## CefDisplayHandler::OnCursorChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 150 · function

```
bool CefDisplayHandler::OnCursorChange(CefRefPtr<CefBrowser> browser,CefCursorHandle cursor,cef_cursor_type_t type,const CefCursorInfo & custom_cursor_info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–155

```
154 Возвращает false
```

<a id="sym-1774921"></a>

## CefDisplayHandler::OnMediaAccessChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_display_handler.h, строка 162 · function

```
void CefDisplayHandler::OnMediaAccessChange(CefRefPtr<CefBrowser> browser,bool has_video_access,bool has_audio_access)
```

AST · строки 162–164

```
164 Пустое тело функции.
```

<a id="sym-1774922"></a>

## CefDOMVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 63 · prototype

```
void CefDOMVisitor::Visit(CefRefPtr<CefDOMDocument> document)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774923"></a>

## CefDOMDocument::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 79 · prototype

```
Type CefDOMDocument::GetType()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774924"></a>

## CefDOMDocument::GetDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 85 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetDocument()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774925"></a>

## CefDOMDocument::GetBody

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 91 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetBody()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774926"></a>

## CefDOMDocument::GetHead

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 97 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetHead()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774927"></a>

## CefDOMDocument::GetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 103 · prototype

```
CefString CefDOMDocument::GetTitle()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774928"></a>

## CefDOMDocument::GetElementById

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 109 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetElementById(const CefString & id)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774929"></a>

## CefDOMDocument::GetFocusedNode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 115 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetFocusedNode()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774930"></a>

## CefDOMDocument::HasSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 121 · prototype

```
bool CefDOMDocument::HasSelection()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774931"></a>

## CefDOMDocument::GetSelectionStartOffset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 127 · prototype

```
int CefDOMDocument::GetSelectionStartOffset()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774932"></a>

## CefDOMDocument::GetSelectionEndOffset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 133 · prototype

```
int CefDOMDocument::GetSelectionEndOffset()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774933"></a>

## CefDOMDocument::GetSelectionAsMarkup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 139 · prototype

```
CefString CefDOMDocument::GetSelectionAsMarkup()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774934"></a>

## CefDOMDocument::GetSelectionAsText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 145 · prototype

```
CefString CefDOMDocument::GetSelectionAsText()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774935"></a>

## CefDOMDocument::GetBaseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 151 · prototype

```
CefString CefDOMDocument::GetBaseURL()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774936"></a>

## CefDOMDocument::GetCompleteURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 158 · prototype

```
CefString CefDOMDocument::GetCompleteURL(const CefString & partialURL)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774937"></a>

## CefDOMNode::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 176 · prototype

```
Type CefDOMNode::GetType()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774938"></a>

## CefDOMNode::IsText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 182 · prototype

```
bool CefDOMNode::IsText()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774939"></a>

## CefDOMNode::IsElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 188 · prototype

```
bool CefDOMNode::IsElement()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774940"></a>

## CefDOMNode::IsEditable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 194 · prototype

```
bool CefDOMNode::IsEditable()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774941"></a>

## CefDOMNode::IsFormControlElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 200 · prototype

```
bool CefDOMNode::IsFormControlElement()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774942"></a>

## CefDOMNode::GetFormControlElementType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 206 · prototype

```
FormControlType CefDOMNode::GetFormControlElementType()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774943"></a>

## CefDOMNode::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 213 · prototype

```
bool CefDOMNode::IsSame(CefRefPtr<CefDOMNode> that)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774944"></a>

## CefDOMNode::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 219 · prototype

```
CefString CefDOMNode::GetName()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774945"></a>

## CefDOMNode::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 225 · prototype

```
CefString CefDOMNode::GetValue()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774946"></a>

## CefDOMNode::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 231 · prototype

```
bool CefDOMNode::SetValue(const CefString & value)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774947"></a>

## CefDOMNode::GetAsMarkup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 237 · prototype

```
CefString CefDOMNode::GetAsMarkup()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774948"></a>

## CefDOMNode::GetDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 243 · prototype

```
CefRefPtr<CefDOMDocument> CefDOMNode::GetDocument()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774949"></a>

## CefDOMNode::GetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 249 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetParent()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774950"></a>

## CefDOMNode::GetPreviousSibling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 255 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetPreviousSibling()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774951"></a>

## CefDOMNode::GetNextSibling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 261 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetNextSibling()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774952"></a>

## CefDOMNode::HasChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 267 · prototype

```
bool CefDOMNode::HasChildren()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774953"></a>

## CefDOMNode::GetFirstChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 273 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetFirstChild()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774954"></a>

## CefDOMNode::GetLastChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 279 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetLastChild()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774955"></a>

## CefDOMNode::GetElementTagName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 287 · prototype

```
CefString CefDOMNode::GetElementTagName()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774956"></a>

## CefDOMNode::HasElementAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 293 · prototype

```
bool CefDOMNode::HasElementAttributes()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774957"></a>

## CefDOMNode::HasElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 299 · prototype

```
bool CefDOMNode::HasElementAttribute(const CefString & attrName)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774958"></a>

## CefDOMNode::GetElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 305 · prototype

```
CefString CefDOMNode::GetElementAttribute(const CefString & attrName)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774959"></a>

## CefDOMNode::GetElementAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 311 · prototype

```
void CefDOMNode::GetElementAttributes(AttributeMap & attrMap)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774960"></a>

## CefDOMNode::SetElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 318 · prototype

```
bool CefDOMNode::SetElementAttribute(const CefString & attrName,const CefString & value)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774961"></a>

## CefDOMNode::GetElementInnerText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 325 · prototype

```
CefString CefDOMNode::GetElementInnerText()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774962"></a>

## CefDOMNode::GetElementBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_dom.h, строка 332 · prototype

```
CefRect CefDOMNode::GetElementBounds()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774963"></a>

## CefBeforeDownloadCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 58 · prototype

```
void CefBeforeDownloadCallback::Continue(const CefString & download_path,bool show_dialog)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774964"></a>

## CefDownloadItemCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 71 · prototype

```
void CefDownloadItemCallback::Cancel()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774965"></a>

## CefDownloadItemCallback::Pause

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 77 · prototype

```
void CefDownloadItemCallback::Pause()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774966"></a>

## CefDownloadItemCallback::Resume

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 83 · prototype

```
void CefDownloadItemCallback::Resume()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774967"></a>

## CefDownloadHandler::CanDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 101 · function

```
bool CefDownloadHandler::CanDownload(CefRefPtr<CefBrowser> browser,const CefString & url,const CefString & request_method)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–105

```
104 Возвращает true
```

<a id="sym-1774968"></a>

## CefDownloadHandler::OnBeforeDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 116 · function

```
bool CefDownloadHandler::OnBeforeDownload(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDownloadItem> download_item,const CefString & suggested_name,CefRefPtr<CefBeforeDownloadCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–121

```
120 Возвращает false
```

<a id="sym-1774969"></a>

## CefDownloadHandler::OnDownloadUpdated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_handler.h, строка 131 · function

```
void CefDownloadHandler::OnDownloadUpdated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDownloadItem> download_item,CefRefPtr<CefDownloadItemCallback> callback)
```

AST · строки 131–133

```
133 Пустое тело функции.
```

<a id="sym-1774970"></a>

## CefDownloadItem::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 54 · prototype

```
bool CefDownloadItem::IsValid()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774971"></a>

## CefDownloadItem::IsInProgress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 60 · prototype

```
bool CefDownloadItem::IsInProgress()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774972"></a>

## CefDownloadItem::IsComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 66 · prototype

```
bool CefDownloadItem::IsComplete()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774973"></a>

## CefDownloadItem::IsCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 72 · prototype

```
bool CefDownloadItem::IsCanceled()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774974"></a>

## CefDownloadItem::IsInterrupted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 78 · prototype

```
bool CefDownloadItem::IsInterrupted()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774975"></a>

## CefDownloadItem::GetInterruptReason

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 84 · prototype

```
cef_download_interrupt_reason_t CefDownloadItem::GetInterruptReason()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774976"></a>

## CefDownloadItem::GetCurrentSpeed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 90 · prototype

```
int64_t CefDownloadItem::GetCurrentSpeed()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774977"></a>

## CefDownloadItem::GetPercentComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 97 · prototype

```
int CefDownloadItem::GetPercentComplete()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774978"></a>

## CefDownloadItem::GetTotalBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 103 · prototype

```
int64_t CefDownloadItem::GetTotalBytes()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774979"></a>

## CefDownloadItem::GetReceivedBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 109 · prototype

```
int64_t CefDownloadItem::GetReceivedBytes()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774980"></a>

## CefDownloadItem::GetStartTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 115 · prototype

```
CefBaseTime CefDownloadItem::GetStartTime()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774981"></a>

## CefDownloadItem::GetEndTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 121 · prototype

```
CefBaseTime CefDownloadItem::GetEndTime()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774982"></a>

## CefDownloadItem::GetFullPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 127 · prototype

```
CefString CefDownloadItem::GetFullPath()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774983"></a>

## CefDownloadItem::GetId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 133 · prototype

```
uint32_t CefDownloadItem::GetId()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774984"></a>

## CefDownloadItem::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 139 · prototype

```
CefString CefDownloadItem::GetURL()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774985"></a>

## CefDownloadItem::GetOriginalUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 145 · prototype

```
CefString CefDownloadItem::GetOriginalUrl()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774986"></a>

## CefDownloadItem::GetSuggestedFileName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 151 · prototype

```
CefString CefDownloadItem::GetSuggestedFileName()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774987"></a>

## CefDownloadItem::GetContentDisposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 157 · prototype

```
CefString CefDownloadItem::GetContentDisposition()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774988"></a>

## CefDownloadItem::GetMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_download_item.h, строка 163 · prototype

```
CefString CefDownloadItem::GetMimeType()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774989"></a>

## CefDragData::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 58 · prototype

```
CefRefPtr<CefDragData> CefDragData::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1774990"></a>

## CefDragData::Clone

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 64 · prototype

```
CefRefPtr<CefDragData> CefDragData::Clone()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774991"></a>

## CefDragData::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 70 · prototype

```
bool CefDragData::IsReadOnly()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774992"></a>

## CefDragData::IsLink

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 76 · prototype

```
bool CefDragData::IsLink()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774993"></a>

## CefDragData::IsFragment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 82 · prototype

```
bool CefDragData::IsFragment()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774994"></a>

## CefDragData::IsFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 88 · prototype

```
bool CefDragData::IsFile()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774995"></a>

## CefDragData::GetLinkURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 94 · prototype

```
CefString CefDragData::GetLinkURL()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774996"></a>

## CefDragData::GetLinkTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 100 · prototype

```
CefString CefDragData::GetLinkTitle()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774997"></a>

## CefDragData::GetLinkMetadata

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 106 · prototype

```
CefString CefDragData::GetLinkMetadata()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774998"></a>

## CefDragData::GetFragmentText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 112 · prototype

```
CefString CefDragData::GetFragmentText()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1774999"></a>

## CefDragData::GetFragmentHtml

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 118 · prototype

```
CefString CefDragData::GetFragmentHtml()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1775000"></a>

## CefDragData::GetFragmentBaseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/cef_drag_data.h, строка 125 · prototype

```
CefString CefDragData::GetFragmentBaseURL()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

