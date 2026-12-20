# Записи 1781001–1782000

[По модулям](README.md) · [Предыдущий том](symbols-1781.md) · [Следующий том](symbols-1783.md)

<a id="sym-1781001"></a>

## Catch::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3998 · function

```
T const & Catch::operator +(T const & value,StreamEndStop)
```

Границы Ctags · строки 3998–4000

```
3999 Возвращает value
```

<a id="sym-1781002"></a>

## Catch::MessageInfo::MessageInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4030 · prototype

```
Catch::MessageInfo::MessageInfo(StringRef _macroName,SourceLineInfo const & _lineInfo,ResultWas::OfType _type)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779888)

<a id="sym-1781003"></a>

## Catch::MessageInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4042 · function

```
DEPRECATED ("Explicitly use the 'sequence' member instead")bool Catch::MessageInfo::operator ==(MessageInfo const & other) const
```

Результат определяет оператор == для левого операнда sequence и правого операнда other.sequence.

AST · строки 4042–4044

```
4043 Возвращает sequence == other.sequence
```

<a id="sym-1781004"></a>

## Catch::MessageInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4046 · function

```
DEPRECATED ("Explicitly use the 'sequence' member instead")bool Catch::MessageInfo::operator <(MessageInfo const & other) const
```

Результат определяет оператор < для левого операнда sequence и правого операнда other.sequence.

AST · строки 4046–4048

```
4047 Возвращает sequence < other.sequence
```

<a id="sym-1781005"></a>

## Catch::MessageStream::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4068 · function

```
MessageStream & Catch::MessageStream::operator <<(T const & value)
```

Границы Ctags · строки 4068–4071

```
4069 Операция — m_stream << value
4070 Возвращает *this
```

<a id="sym-1781006"></a>

## Catch::MessageBuilder::MessageBuilder

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4077 · function

```
Catch::MessageBuilder::MessageBuilder(StringRef macroName,SourceLineInfo const & lineInfo,ResultWas::OfType type)
```

AST · строки 4077–4080

```
4079 Инициализирует — : m_info(macroName, lineInfo, type)
4080 Пустое тело функции.
```

<a id="sym-1781007"></a>

## Catch::MessageBuilder::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4083 · function

```
MessageBuilder && Catch::MessageBuilder::operator <<(T const & value)
```

Границы Ctags · строки 4083–4086

```
4084 Операция — m_stream << value
4085 Возвращает CATCH_MOVE(*this)
```

<a id="sym-1781008"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4093 · prototype

```
Catch::ScopedMessage::ScopedMessage(MessageBuilder && builder)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779511)

<a id="sym-1781009"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4094 · prototype

```
Catch::ScopedMessage::ScopedMessage(ScopedMessage & duplicate)
```

Явное объявление · строки 4094–4094

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781010"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4095 · prototype

```
Catch::ScopedMessage::ScopedMessage(ScopedMessage && old)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779512)

<a id="sym-1781011"></a>

## Catch::ScopedMessage::~ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4096 · prototype

```
Catch::ScopedMessage::~ScopedMessage()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779513)

<a id="sym-1781012"></a>

## Catch::Capturer::Capturer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4106 · prototype

```
Catch::Capturer::Capturer(StringRef macroName,SourceLineInfo const & lineInfo,ResultWas::OfType resultType,StringRef names)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779514)

<a id="sym-1781013"></a>

## Catch::Capturer::Capturer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4108 · prototype

```
Catch::Capturer::Capturer(Capturer const &)
```

Явное объявление · строки 4108–4108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781014"></a>

## Catch::Capturer::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4109 · prototype

```
Capturer & Catch::Capturer::operator =(Capturer const &)
```

Явное объявление · строки 4109–4109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781015"></a>

## Catch::Capturer::~Capturer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4111 · prototype

```
Catch::Capturer::~Capturer()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779517)

<a id="sym-1781016"></a>

## Catch::Capturer::captureValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4113 · prototype

```
void Catch::Capturer::captureValue(size_t index,std::string const & value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779518)

<a id="sym-1781017"></a>

## Catch::Capturer::captureValues

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4116 · function

```
void Catch::Capturer::captureValues(size_t index,T const & value)
```

AST · строки 4116–4118

```
4117 Вызывает captureValue( index, Catch::Detail::stringify( value ) )
```

<a id="sym-1781018"></a>

## Catch::Capturer::captureValues

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4121 · function

```
void Catch::Capturer::captureValues(size_t index,T const & value,Ts const &...values)
```

AST · строки 4121–4124

```
4122 Вызывает captureValue( index, Catch::Detail::stringify(value) )
4123 Вызывает captureValues( index+1, values... )
```

<a id="sym-1781019"></a>

## Catch::Counts::operator -

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4203 · prototype

```
Counts Catch::Counts::operator -(Counts const & other) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779650)

<a id="sym-1781020"></a>

## Catch::Counts::operator +=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4204 · prototype

```
Counts & Catch::Counts::operator +=(Counts const & other)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779651)

<a id="sym-1781021"></a>

## Catch::Counts::total

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4206 · prototype

```
std::uint64_t Catch::Counts::total() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779652)

<a id="sym-1781022"></a>

## Catch::Counts::allPassed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4207 · prototype

```
bool Catch::Counts::allPassed() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779653)

<a id="sym-1781023"></a>

## Catch::Counts::allOk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4208 · prototype

```
bool Catch::Counts::allOk() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779654)

<a id="sym-1781024"></a>

## Catch::Totals::operator -

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4218 · prototype

```
Totals Catch::Totals::operator -(Totals const & other) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779655)

<a id="sym-1781025"></a>

## Catch::Totals::operator +=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4219 · prototype

```
Totals & Catch::Totals::operator +=(Totals const & other)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779656)

<a id="sym-1781026"></a>

## Catch::Totals::delta

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4221 · prototype

```
Totals Catch::Totals::delta(Totals const & prevTotals) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779657)

<a id="sym-1781027"></a>

## Catch::SectionInfo::SectionInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4238 · function

```
Catch::SectionInfo::SectionInfo(SourceLineInfo const & _lineInfo,std::string _name,const char * const=nullptr)
```

AST · строки 4238–4242

```
4239 Инициализирует — : name(CATCH_MOVE(_name)), lineInfo(_lineInfo)
4242 Пустое тело функции.
```

<a id="sym-1781028"></a>

## Catch::Clara::Detail::fake_arg::operator T

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4322 · prototype

```
Catch::Clara::Detail::fake_arg::operator T()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781029"></a>

## Catch::Clara::Detail::TokenStream::loadBuffer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4370 · prototype

```
void Catch::Clara::Detail::TokenStream::loadBuffer()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779715)

<a id="sym-1781030"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4373 · prototype

```
Catch::Clara::Detail::TokenStream::TokenStream(Args const & args)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779716)

<a id="sym-1781031"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4374 · prototype

```
Catch::Clara::Detail::TokenStream::TokenStream(Iterator it,Iterator itEnd)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779717)

<a id="sym-1781032"></a>

## Catch::Clara::Detail::TokenStream::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4376 · function

```
Catch::Clara::Detail::TokenStream::operator bool() const
```

Границы Ctags · строки 4376–4378

```
4377 Возвращает !m_tokenBuffer.empty() || it != itEnd
```

<a id="sym-1781033"></a>

## Catch::Clara::Detail::TokenStream::count

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4380 · function

```
size_t Catch::Clara::Detail::TokenStream::count() const
```

AST · строки 4380–4382

```
4381 Возвращает m_tokenBuffer.size() + ( itEnd - it )
```

<a id="sym-1781034"></a>

## Catch::Clara::Detail::TokenStream::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4384 · function

```
Token Catch::Clara::Detail::TokenStream::operator *() const
```

AST · строки 4384–4387

```
4385 Вызывает assert( !m_tokenBuffer.empty() )
4386 Возвращает m_tokenBuffer.front()
```

<a id="sym-1781035"></a>

## Catch::Clara::Detail::TokenStream::operator ->

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4389 · function

```
Token const * Catch::Clara::Detail::TokenStream::operator ->() const
```

AST · строки 4389–4392

```
4390 Вызывает assert( !m_tokenBuffer.empty() )
4391 Возвращает &m_tokenBuffer.front()
```

<a id="sym-1781036"></a>

## Catch::Clara::Detail::TokenStream::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4394 · prototype

```
TokenStream & Catch::Clara::Detail::TokenStream::operator ++()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779718)

<a id="sym-1781037"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4407 · function

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultType type)
```

AST · строки 4407–4407

```
4407 Инициализирует — : m_type( type )
4407 Пустое тело функции.
```

<a id="sym-1781038"></a>

## Catch::Clara::Detail::ResultBase::~ResultBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4408 · prototype

```
Catch::Clara::Detail::ResultBase::~ResultBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781039"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4411 · prototype

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultBase const &)
```

Явное объявление · строки 4411–4411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781040"></a>

## Catch::Clara::Detail::ResultBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4412 · prototype

```
ResultBase & Catch::Clara::Detail::ResultBase::operator =(ResultBase const &)
```

Явное объявление · строки 4412–4412

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781041"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4413 · prototype

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultBase &&)
```

Явное объявление · строки 4413–4413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781042"></a>

## Catch::Clara::Detail::ResultBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4414 · prototype

```
ResultBase & Catch::Clara::Detail::ResultBase::operator =(ResultBase &&)
```

Явное объявление · строки 4414–4414

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781043"></a>

## Catch::Clara::Detail::ResultBase::enforceOk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4416 · prototype

```
void Catch::Clara::Detail::ResultBase::enforceOk() const
```

Явное объявление · строки 4416–4416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781044"></a>

## Catch::Clara::Detail::ResultValueBase::value

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4424 · function

```
T const & Catch::Clara::Detail::ResultValueBase::value() const
```

Границы Ctags · строки 4424–4427

```
4425 Вызывает enforceOk()
4426 Возвращает m_value
```

<a id="sym-1781045"></a>

## Catch::Clara::Detail::ResultValueBase::value

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4428 · function

```
T && Catch::Clara::Detail::ResultValueBase::value()
```

Границы Ctags · строки 4428–4431

```
4429 Вызывает enforceOk()
4430 Возвращает CATCH_MOVE( m_value )
```

<a id="sym-1781046"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4434 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType type)
```

AST · строки 4434–4434

```
4434 Инициализирует — : ResultBase( type )
4434 Пустое тело функции.
```

<a id="sym-1781047"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4436 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultValueBase const & other)
```

AST · строки 4436–4440

```
4436 Инициализирует — : ResultBase( other )
4438 Если ( m_type == ResultType::Ok )
4439   Операция — new ( &m_value ) T( other.m_value )
```

<a id="sym-1781048"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4441 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultValueBase && other)
```

AST · строки 4441–4445

```
4441 Инициализирует — : ResultBase( other )
4443 Если ( m_type == ResultType::Ok )
4444   Операция — new ( &m_value ) T( CATCH_MOVE(other.m_value) )
```

<a id="sym-1781049"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4448 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType,T const & value)
```

AST · строки 4448–4451

```
4448 Инициализирует — : ResultBase( ResultType::Ok )
4450 Операция — new ( &m_value ) T( value )
```

<a id="sym-1781050"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4452 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType,T && value)
```

AST · строки 4452–4455

```
4452 Инициализирует — : ResultBase( ResultType::Ok )
4454 Операция — new ( &m_value ) T( CATCH_MOVE(value) )
```

<a id="sym-1781051"></a>

## Catch::Clara::Detail::ResultValueBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4457 · function

```
ResultValueBase & Catch::Clara::Detail::ResultValueBase::operator =(ResultValueBase const & other)
```

Границы Ctags · строки 4457–4464

```
4458 Если ( m_type == ResultType::Ok )
4459   Вызывает m_value.~T()
4460 Вызывает ResultBase::operator=( other )
4461 Если ( m_type == ResultType::Ok )
4462   Операция — new ( &m_value ) T( other.m_value )
4463 Возвращает *this
```

<a id="sym-1781052"></a>

## Catch::Clara::Detail::ResultValueBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4465 · function

```
ResultValueBase & Catch::Clara::Detail::ResultValueBase::operator =(ResultValueBase && other)
```

Границы Ctags · строки 4465–4471

```
4466 Если ( m_type == ResultType::Ok )
4466   Вызывает m_value.~T()
4467 Вызывает ResultBase::operator=( other )
4468 Если ( m_type == ResultType::Ok )
4469   Операция — new ( &m_value ) T( CATCH_MOVE(other.m_value) )
4470 Возвращает *this
```

<a id="sym-1781053"></a>

## Catch::Clara::Detail::ResultValueBase::~ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4474 · function

```
Catch::Clara::Detail::ResultValueBase::~ResultValueBase()
```

AST · строки 4474–4477

```
4475 Если ( m_type == ResultType::Ok )
4476   Вызывает m_value.~T()
```

<a id="sym-1781054"></a>

## Catch::Clara::Detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4493 · function

```
Catch::Clara::Detail::BasicResult::BasicResult(BasicResult<U> const & other)
```

AST · строки 4493–4497

```
4493 Инициализирует — : ResultValueBase<T>( other.type() ), m_errorMessage( other.errorMessage() )
4496 Вызывает assert( type() != ResultType::Ok )
```

<a id="sym-1781055"></a>

## Catch::Clara::Detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4500 · function

```
BasicResult Catch::Clara::Detail::BasicResult::ok(U && value)
```

AST · строки 4500–4502

```
4501 Возвращает { ResultType::Ok, CATCH_FORWARD(value) }
```

<a id="sym-1781056"></a>

## Catch::Clara::Detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4503 · function

```
BasicResult Catch::Clara::Detail::BasicResult::ok()
```

AST · строки 4503–4503

```
4503 Возвращает { ResultType::Ok }
```

<a id="sym-1781057"></a>

## Catch::Clara::Detail::BasicResult::logicError

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4504 · function

```
BasicResult Catch::Clara::Detail::BasicResult::logicError(std::string && message)
```

AST · строки 4504–4507

```
4506 Возвращает { ResultType::LogicError, CATCH_MOVE(message) }
```

<a id="sym-1781058"></a>

## Catch::Clara::Detail::BasicResult::runtimeError

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4508 · function

```
BasicResult Catch::Clara::Detail::BasicResult::runtimeError(std::string && message)
```

AST · строки 4508–4511

```
4510 Возвращает { ResultType::RuntimeError, CATCH_MOVE(message) }
```

<a id="sym-1781059"></a>

## Catch::Clara::Detail::BasicResult::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4513 · function

```
Catch::Clara::Detail::BasicResult::operator bool() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда ResultType::Ok.

Границы Ctags · строки 4513–4515

```
4514 Возвращает m_type == ResultType::Ok
```

<a id="sym-1781060"></a>

## Catch::Clara::Detail::BasicResult::type

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4516 · function

```
ResultType Catch::Clara::Detail::BasicResult::type() const
```

AST · строки 4516–4516

```
4516 Возвращает m_type
```

<a id="sym-1781061"></a>

## Catch::Clara::Detail::BasicResult::errorMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4517 · function

```
std::string const & Catch::Clara::Detail::BasicResult::errorMessage() const
```

AST · строки 4517–4519

```
4518 Возвращает m_errorMessage
```

<a id="sym-1781062"></a>

## Catch::Clara::Detail::BasicResult::enforceOk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4522 · function

```
void Catch::Clara::Detail::BasicResult::enforceOk() const
```

AST · строки 4522–4530

```
4526 Вызывает assert( m_type != ResultType::LogicError )
4527 Вызывает assert( m_type != ResultType::RuntimeError )
4528 Если ( m_type != ResultType::Ok )
4529   Вызывает std::abort()
```

<a id="sym-1781063"></a>

## Catch::Clara::Detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4535 · function

```
Catch::Clara::Detail::BasicResult::BasicResult(ResultType type,std::string && message)
```

AST · строки 4535–4539

```
4536 Инициализирует — : ResultValueBase<T>( type ), m_errorMessage( CATCH_MOVE(message) )
4538 Вызывает assert( m_type != ResultType::Ok )
```

<a id="sym-1781064"></a>

## Catch::Clara::Detail::ParseState::ParseState

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4547 · prototype

```
Catch::Clara::Detail::ParseState::ParseState(ParseResultType type,TokenStream remainingTokens)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779723)

<a id="sym-1781065"></a>

## Catch::Clara::Detail::ParseState::type

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4550 · function

```
ParseResultType Catch::Clara::Detail::ParseState::type() const
```

AST · строки 4550–4550

```
4550 Возвращает m_type
```

<a id="sym-1781066"></a>

## Catch::Clara::Detail::ParseState::remainingTokens

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4551 · function

```
TokenStream const & Catch::Clara::Detail::ParseState::remainingTokens() const
```

Границы Ctags · строки 4551–4553

```
4552 Возвращает m_remainingTokens
```

<a id="sym-1781067"></a>

## Catch::Clara::Detail::ParseState::remainingTokens

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4554 · function

```
TokenStream && Catch::Clara::Detail::ParseState::remainingTokens()
```

Возвращает результат CATCH_MOVE с аргументами  m_remainingTokens . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4554–4556

```
4555 Возвращает CATCH_MOVE( m_remainingTokens )
```

<a id="sym-1781068"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4573 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,T & target)
```

AST · строки 4573–4583

```
4574 Объявляет — std::stringstream ss( source );
4575 Операция — ss >> target
4576 Если ( ss.fail() )
4577   Возвращает ParserResult::runtimeError( "Unable to convert '" + source + "' to destination type" )
4580 Иначе
4581   Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1781069"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4584 · prototype

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,std::string & target)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779719)

<a id="sym-1781070"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4586 · prototype

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,bool & target)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779720)

<a id="sym-1781071"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4590 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,CLARA_CONFIG_OPTIONAL_TYPE<T> & target)
```

AST · строки 4590–4598

```
4593 Объявляет — T temp;
4594 Объявляет — auto result = convertInto( source, temp );
4595 Если ( result )
4596   Записывает в target значение CATCH_MOVE( temp )
4597 Возвращает result
```

<a id="sym-1781072"></a>

## Catch::Clara::Detail::BoundRef::~BoundRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4602 · prototype

```
Catch::Clara::Detail::BoundRef::~BoundRef()
```

Явное объявление · строки 4602–4602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781073"></a>

## Catch::Clara::Detail::BoundRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4603 · prototype

```
bool Catch::Clara::Detail::BoundRef::isContainer() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779726)

<a id="sym-1781074"></a>

## Catch::Clara::Detail::BoundRef::isFlag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4604 · prototype

```
bool Catch::Clara::Detail::BoundRef::isFlag() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779727)

<a id="sym-1781075"></a>

## Catch::Clara::Detail::BoundValueRefBase::setValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4607 · prototype

```
ParserResult=0 Catch::Clara::Detail::BoundValueRefBase::setValue(std::string const & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1781076"></a>

## Catch::Clara::Detail::BoundFlagRefBase::setFlag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4611 · prototype

```
ParserResult=0 Catch::Clara::Detail::BoundFlagRefBase::setFlag(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1781077"></a>

## Catch::Clara::Detail::BoundFlagRefBase::isFlag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4612 · prototype

```
bool Catch::Clara::Detail::BoundFlagRefBase::isFlag() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779728)

<a id="sym-1781078"></a>

## Catch::Clara::Detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4618 · function

```
Catch::Clara::Detail::BoundValueRef::BoundValueRef(T & ref)
```

AST · строки 4618–4618

```
4618 Инициализирует — : m_ref( ref )
4618 Пустое тело функции.
```

<a id="sym-1781079"></a>

## Catch::Clara::Detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4620 · function

```
ParserResult Catch::Clara::Detail::BoundValueRef::setValue(std::string const & arg)
```

Возвращает результат convertInto с аргументами  arg, m_ref . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4620–4622

```
4621 Возвращает convertInto( arg, m_ref )
```

<a id="sym-1781080"></a>

## Catch::Clara::Detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4629 · function

```
Catch::Clara::Detail::BoundValueRef::BoundValueRef(std::vector<T> & ref)
```

AST · строки 4629–4629

```
4629 Инициализирует — : m_ref( ref )
4629 Пустое тело функции.
```

<a id="sym-1781081"></a>

## Catch::Clara::Detail::BoundValueRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4631 · function

```
bool override Catch::Clara::Detail::BoundValueRef::isContainer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4631–4631

```
4631 Возвращает true
```

<a id="sym-1781082"></a>

## Catch::Clara::Detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4633 · function

```
ParserResult override Catch::Clara::Detail::BoundValueRef::setValue(std::string const & arg)
```

AST · строки 4633–4640

```
4635 Объявляет — T temp;
4636 Объявляет — auto result = convertInto( arg, temp );
4637 Если ( result )
4638   Вызывает m_ref.push_back( temp )
4639 Возвращает result
```

<a id="sym-1781083"></a>

## Catch::Clara::Detail::BoundFlagRef::BoundFlagRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4646 · function

```
Catch::Clara::Detail::BoundFlagRef::BoundFlagRef(bool & ref)
```

AST · строки 4646–4646

```
4646 Инициализирует — : m_ref( ref )
4646 Пустое тело функции.
```

<a id="sym-1781084"></a>

## Catch::Clara::Detail::BoundFlagRef::setFlag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4648 · prototype

```
ParserResult Catch::Clara::Detail::BoundFlagRef::setFlag(bool flag)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779724)

<a id="sym-1781085"></a>

## Catch::Clara::Detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4657 · function

```
ParserResult Catch::Clara::Detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

Возвращает результат lambda с аргументами  arg . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4657–4660

```
4659 Возвращает lambda( arg )
```

<a id="sym-1781086"></a>

## Catch::Clara::Detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4665 · function

```
ParserResult Catch::Clara::Detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

AST · строки 4665–4669

```
4667 Вызывает lambda( arg )
4668 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1781087"></a>

## Catch::Clara::Detail::invokeLambda

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4673 · function

```
ParserResult Catch::Clara::Detail::invokeLambda(L const & lambda,std::string const & arg)
```

AST · строки 4673–4680

```
4675 Объявляет — ArgType temp{};
4676 Объявляет — auto result = convertInto( arg, temp );
4677 Возвращает !result ? result : LambdaInvoker<typename UnaryLambdaTraits< L>::ReturnType>::invoke( lambda, temp )
```

<a id="sym-1781088"></a>

## Catch::Clara::Detail::BoundLambda::BoundLambda

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4688 · function

```
Catch::Clara::Detail::BoundLambda::BoundLambda(L const & lambda)
```

AST · строки 4688–4688

```
4688 Инициализирует — : m_lambda( lambda )
4688 Пустое тело функции.
```

<a id="sym-1781089"></a>

## Catch::Clara::Detail::BoundLambda::setValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4690 · function

```
ParserResult override Catch::Clara::Detail::BoundLambda::setValue(std::string const & arg)
```

AST · строки 4690–4694

```
4692 Возвращает invokeLambda<typename UnaryLambdaTraits<L>::ArgType>( m_lambda, arg )
```

<a id="sym-1781090"></a>

## Catch::Clara::Detail::BoundManyLambda::BoundManyLambda

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4698 · function

```
Catch::Clara::Detail::BoundManyLambda::BoundManyLambda(L const & lambda)
```

AST · строки 4698–4698

```
4698 Инициализирует — : BoundLambda<L>( lambda )
4698 Пустое тело функции.
```

<a id="sym-1781091"></a>

## Catch::Clara::Detail::BoundManyLambda::isContainer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4699 · function

```
bool Catch::Clara::Detail::BoundManyLambda::isContainer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4699–4699

```
4699 Возвращает true
```

<a id="sym-1781092"></a>

## Catch::Clara::Detail::BoundFlagLambda::BoundFlagLambda

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4713 · function

```
Catch::Clara::Detail::BoundFlagLambda::BoundFlagLambda(L const & lambda)
```

AST · строки 4713–4714

```
4713 Инициализирует — : m_lambda( lambda )
4714 Пустое тело функции.
```

<a id="sym-1781093"></a>

## Catch::Clara::Detail::BoundFlagLambda::setFlag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4716 · function

```
ParserResult override Catch::Clara::Detail::BoundFlagLambda::setFlag(bool flag)
```

AST · строки 4716–4719

```
4717 Возвращает LambdaInvoker<typename UnaryLambdaTraits< L>::ReturnType>::invoke( m_lambda, flag )
```

<a id="sym-1781094"></a>

## Catch::Clara::Detail::ParserBase::~ParserBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4726 · prototype

```
Catch::Clara::Detail::ParserBase::~ParserBase()
```

Явное объявление · строки 4726–4726

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781095"></a>

## Catch::Clara::Detail::ParserBase::validate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4727 · function

```
Result Catch::Clara::Detail::ParserBase::validate() const
```

Возвращает результат Result::ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4727–4727

```
4727 Возвращает Result::ok()
```

<a id="sym-1781096"></a>

## Catch::Clara::Detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4728 · prototype

```
InternalParseResult=0 Catch::Clara::Detail::ParserBase::parse(std::string const & exeName,TokenStream tokens) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1781097"></a>

## Catch::Clara::Detail::ParserBase::cardinality

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4731 · prototype

```
size_t Catch::Clara::Detail::ParserBase::cardinality() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779721)

<a id="sym-1781098"></a>

## Catch::Clara::Detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4733 · prototype

```
InternalParseResult Catch::Clara::Detail::ParserBase::parse(Args const & args) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779722)

<a id="sym-1781099"></a>

## Catch::Clara::Detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4740 · prototype

```
Parser Catch::Clara::Detail::ComposableParserImpl::operator |(T const & other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1782.md#sym-1781145) · [вариант 2](symbols-1784.md#sym-1783349)

<a id="sym-1781100"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4752 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(std::shared_ptr<BoundRef> const & ref)
```

AST · строки 4752–4753

```
4752 Инициализирует — : m_ref( ref )
4753 Пустое тело функции.
```

<a id="sym-1781101"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4757 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(accept_many_t,LambdaT const & ref,StringRef hint)
```

AST · строки 4757–4761

```
4759 Инициализирует — : m_ref( std::make_shared<BoundManyLambda<LambdaT>>( ref ) ), m_hint( hint )
4761 Пустое тело функции.
```

<a id="sym-1781102"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4766 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(T & ref,StringRef hint)
```

AST · строки 4766–4768

```
4766 Инициализирует — : m_ref( std::make_shared<BoundValueRef<T>>( ref ) ), m_hint( hint )
4768 Пустое тело функции.
```

<a id="sym-1781103"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4773 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(LambdaT const & ref,StringRef hint)
```

AST · строки 4773–4775

```
4773 Инициализирует — : m_ref( std::make_shared<BoundLambda<LambdaT>>( ref ) ), m_hint( hint )
4775 Пустое тело функции.
```

<a id="sym-1781104"></a>

## Catch::Clara::Detail::ParserRefImpl::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4777 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::operator ()(StringRef description)
```

Границы Ctags · строки 4777–4780

```
4778 Записывает в m_description значение description
4779 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1781105"></a>

## Catch::Clara::Detail::ParserRefImpl::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4781 · function

```
DerivedT && Catch::Clara::Detail::ParserRefImpl::operator ()(StringRef description)
```

Границы Ctags · строки 4781–4784

```
4782 Записывает в m_description значение description
4783 Возвращает static_cast<DerivedT&&>( *this )
```

<a id="sym-1781106"></a>

## Catch::Clara::Detail::ParserRefImpl::optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4786 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::optional()
```

AST · строки 4786–4789

```
4787 Записывает в m_optionality значение Optionality::Optional
4788 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1781107"></a>

## Catch::Clara::Detail::ParserRefImpl::required

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4791 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::required()
```

AST · строки 4791–4794

```
4792 Записывает в m_optionality значение Optionality::Required
4793 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1781108"></a>

## Catch::Clara::Detail::ParserRefImpl::isOptional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4796 · function

```
bool Catch::Clara::Detail::ParserRefImpl::isOptional() const
```

Результат определяет оператор == для левого операнда m_optionality и правого операнда Optionality::Optional.

AST · строки 4796–4798

```
4797 Возвращает m_optionality == Optionality::Optional
```

<a id="sym-1781109"></a>

## Catch::Clara::Detail::ParserRefImpl::cardinality

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4800 · function

```
size_t override Catch::Clara::Detail::ParserRefImpl::cardinality() const
```

AST · строки 4800–4805

```
4801 Если ( m_ref->isContainer() )
4802   Возвращает 0
4803 Иначе
4804   Возвращает 1
```

<a id="sym-1781110"></a>

## Catch::Clara::Detail::ParserRefImpl::hint

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4807 · function

```
StringRef Catch::Clara::Detail::ParserRefImpl::hint() const
```

AST · строки 4807–4807

```
4807 Возвращает m_hint
```

<a id="sym-1781111"></a>

## Catch::Clara::Arg::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4820 · prototype

```
Detail::InternalParseResult Catch::Clara::Arg::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779729)

<a id="sym-1781112"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4831 · function

```
Catch::Clara::Opt::Opt(LambdaT const & ref)
```

AST · строки 4831–4833

```
4831 Инициализирует — : ParserRefImpl( std::make_shared<Detail::BoundFlagLambda<LambdaT>>(ref))
4833 Пустое тело функции.
```

<a id="sym-1781113"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4835 · prototype

```
Catch::Clara::Opt::Opt(bool & ref)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779730)

<a id="sym-1781114"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4840 · function

```
Catch::Clara::Opt::Opt(LambdaT const & ref,StringRef hint)
```

AST · строки 4840–4841

```
4840 Инициализирует — : ParserRefImpl( ref, hint )
4841 Пустое тело функции.
```

<a id="sym-1781115"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4844 · function

```
Catch::Clara::Opt::Opt(accept_many_t,LambdaT const & ref,StringRef hint)
```

AST · строки 4844–4845

```
4844 Инициализирует — : ParserRefImpl( accept_many, ref, hint )
4845 Пустое тело функции.
```

<a id="sym-1781116"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4850 · function

```
Catch::Clara::Opt::Opt(T & ref,StringRef hint)
```

AST · строки 4850–4851

```
4850 Инициализирует — : ParserRefImpl( ref, hint )
4851 Пустое тело функции.
```

<a id="sym-1781117"></a>

## Catch::Clara::Opt::operator []

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4853 · function

```
Opt & Catch::Clara::Opt::operator [](StringRef optName)
```

Границы Ctags · строки 4853–4856

```
4854 Вызывает m_optNames.push_back(optName)
4855 Возвращает *this
```

<a id="sym-1781118"></a>

## Catch::Clara::Opt::operator []

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4857 · function

```
Opt && Catch::Clara::Opt::operator [](StringRef optName)
```

Границы Ctags · строки 4857–4860

```
4858 Вызывает m_optNames.push_back( optName )
4859 Возвращает CATCH_MOVE(*this)
```

<a id="sym-1781119"></a>

## Catch::Clara::Opt::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4862 · prototype

```
Detail::HelpColumns Catch::Clara::Opt::getHelpColumns() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779731)

<a id="sym-1781120"></a>

## Catch::Clara::Opt::isMatch

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4864 · prototype

```
bool Catch::Clara::Opt::isMatch(StringRef optToken) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779732)

<a id="sym-1781121"></a>

## Catch::Clara::Opt::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4869 · prototype

```
Detail::InternalParseResult Catch::Clara::Opt::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779733)

<a id="sym-1781122"></a>

## Catch::Clara::Opt::validate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4872 · prototype

```
Detail::Result Catch::Clara::Opt::validate() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779734)

<a id="sym-1781123"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4881 · prototype

```
Catch::Clara::ExeName::ExeName()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779735)

<a id="sym-1781124"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4882 · prototype

```
Catch::Clara::ExeName::ExeName(std::string & ref)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779736)

<a id="sym-1781125"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4885 · function

```
Catch::Clara::ExeName::ExeName(LambdaT const & lambda)
```

AST · строки 4885–4887

```
4885 Инициализирует — : ExeName()
4886 Записывает в m_ref значение std::make_shared<Detail::BoundLambda<LambdaT>>(lambda)
```

<a id="sym-1781126"></a>

## Catch::Clara::ExeName::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4892 · prototype

```
Detail::InternalParseResult Catch::Clara::ExeName::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779737)

<a id="sym-1781127"></a>

## Catch::Clara::ExeName::name

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4895 · function

```
std::string const & Catch::Clara::ExeName::name() const
```

Границы Ctags · строки 4895–4895

```
4895 Возвращает *m_name
```

<a id="sym-1781128"></a>

## Catch::Clara::ExeName::set

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4896 · prototype

```
Detail::ParserResult Catch::Clara::ExeName::set(std::string const & newName)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779738)

<a id="sym-1781129"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4908 · function

```
Parser & Catch::Clara::Parser::operator |=(ExeName const & exeName)
```

AST · строки 4908–4911

```
4909 Записывает в m_exeName значение exeName
4910 Возвращает *this
```

<a id="sym-1781130"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4913 · function

```
Parser & Catch::Clara::Parser::operator |=(Arg const & arg)
```

AST · строки 4913–4916

```
4914 Вызывает m_args.push_back(arg)
4915 Возвращает *this
```

<a id="sym-1781131"></a>

## Catch::Clara::operator |=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4918 · function

```
Parser & Catch::Clara::operator |=(Parser & p,Opt const & opt)
```

Границы Ctags · строки 4918–4921

```
4919 Вызывает p.m_options.push_back( opt )
4920 Возвращает p
```

<a id="sym-1781132"></a>

## Catch::Clara::operator |=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4922 · function

```
Parser & Catch::Clara::operator |=(Parser & p,Opt && opt)
```

Границы Ctags · строки 4922–4925

```
4923 Вызывает p.m_options.push_back( CATCH_MOVE(opt) )
4924 Возвращает p
```

<a id="sym-1781133"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4927 · prototype

```
Parser & Catch::Clara::Parser::operator |=(Parser const & other)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779739)

<a id="sym-1781134"></a>

## Catch::Clara::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4930 · function

```
Parser Catch::Clara::operator |(Parser const & p,T && rhs)
```

AST · строки 4930–4934

```
4931 Объявляет — Parser temp( p );
4932 Обновляет temp операцией |= с rhs
4933 Возвращает temp
```

<a id="sym-1781135"></a>

## Catch::Clara::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4937 · function

```
Parser Catch::Clara::operator |(Parser && p,T && rhs)
```

AST · строки 4937–4940

```
4938 Обновляет p операцией |= с CATCH_FORWARD(rhs)
4939 Возвращает CATCH_MOVE(p)
```

<a id="sym-1781136"></a>

## Catch::Clara::Parser::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4942 · prototype

```
std::vector<Detail::HelpColumns> Catch::Clara::Parser::getHelpColumns() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779740)

<a id="sym-1781137"></a>

## Catch::Clara::Parser::writeToStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4944 · prototype

```
void Catch::Clara::Parser::writeToStream(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779741)

<a id="sym-1781138"></a>

## Catch::Clara::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4946 · function

```
std::ostream & Catch::Clara::operator <<(std::ostream & os,Parser const & parser)
```

AST · строки 4946–4950

```
4948 Вызывает parser.writeToStream(os)
4949 Возвращает os
```

<a id="sym-1781139"></a>

## Catch::Clara::Parser::validate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4952 · prototype

```
Detail::Result Catch::Clara::Parser::validate() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779742)

<a id="sym-1781140"></a>

## Catch::Clara::Parser::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4956 · prototype

```
Detail::InternalParseResult Catch::Clara::Parser::parse(std::string const & exeName,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779743)

<a id="sym-1781141"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4969 · prototype

```
Catch::Clara::Args::Args(int argc,char const * const * argv)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779744)

<a id="sym-1781142"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4971 · prototype

```
Catch::Clara::Args::Args(std::initializer_list<StringRef> args)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779745)

Комментарий исходника

```
Helper constructor for testing
```

<a id="sym-1781143"></a>

## Catch::Clara::Args::exeName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4973 · function

```
StringRef Catch::Clara::Args::exeName() const
```

AST · строки 4973–4973

```
4973 Возвращает m_exeName
```

<a id="sym-1781144"></a>

## Catch::Clara::Help::Help

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4979 · prototype

```
Catch::Clara::Help::Help(bool & showHelpFlag)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779747)

<a id="sym-1781145"></a>

## Catch::Clara::Detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 4989 · function

```
Parser Catch::Clara::Detail::ComposableParserImpl::operator |(T const & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CATCH_AMALGAMATED_HPP_INCLUDED
#ifndef CATCH_ALL_HPP_INCLUDED
#ifndef CATCH_SESSION_HPP_INCLUDED
#ifndef CATCH_COMMANDLINE_HPP_INCLUDED
#ifndef CATCH_CLARA_HPP_INCLUDED
```

AST · строки 4989–4991

```
4990 Возвращает Parser() | static_cast<DerivedT const&>(*this) | other
```

<a id="sym-1781146"></a>

## Catch::makeCommandLineParser

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5011 · prototype

```
Clara::Parser Catch::makeCommandLineParser(ConfigData & config)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779748)

<a id="sym-1781147"></a>

## Catch::Session::Session

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5030 · prototype

```
Catch::Session::Session()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779547)

<a id="sym-1781148"></a>

## Catch::Session::~Session

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5031 · prototype

```
Catch::Session::~Session()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779548)

<a id="sym-1781149"></a>

## Catch::Session::showHelp

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5033 · prototype

```
void Catch::Session::showHelp() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779549)

<a id="sym-1781150"></a>

## Catch::Session::libIdentify

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5034 · prototype

```
void Catch::Session::libIdentify()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779550)

<a id="sym-1781151"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5036 · prototype

```
int Catch::Session::applyCommandLine(int argc,char const * const * argv)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779551)

<a id="sym-1781152"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5038 · prototype

```
int Catch::Session::applyCommandLine(int argc,wchar_t const * const * argv)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779552)

<a id="sym-1781153"></a>

## Catch::Session::useConfigData

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5041 · prototype

```
void Catch::Session::useConfigData(ConfigData const & configData)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779553)

<a id="sym-1781154"></a>

## Catch::Session::run

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5044 · function

```
int Catch::Session::run(int argc,CharT const * const argv[])
```

AST · строки 5044–5051

```
5045 Если (m_startupExceptions)
5046   Возвращает 1
5047 Объявляет — int returnCode = applyCommandLine(argc, argv);
5048 Если (returnCode == 0)
5049   Записывает в returnCode значение run()
5050 Возвращает returnCode
```

<a id="sym-1781155"></a>

## Catch::Session::run

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5053 · prototype

```
int Catch::Session::run()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779554)

<a id="sym-1781156"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5055 · prototype

```
Clara::Parser const & Catch::Session::cli() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779555)

<a id="sym-1781157"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5056 · prototype

```
void Catch::Session::cli(Clara::Parser const & newParser)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779556)

<a id="sym-1781158"></a>

## Catch::Session::configData

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5057 · prototype

```
ConfigData & Catch::Session::configData()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779557)

<a id="sym-1781159"></a>

## Catch::Session::config

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5058 · prototype

```
Config & Catch::Session::config()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779558)

<a id="sym-1781160"></a>

## Catch::Session::runInternal

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5060 · prototype

```
int Catch::Session::runInternal()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779559)

<a id="sym-1781161"></a>

## Catch::TagAlias::TagAlias

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5082 · function

```
Catch::TagAlias::TagAlias(std::string const & _tag,SourceLineInfo _lineInfo)
```

AST · строки 5082–5085

```
5082 Инициализирует — : tag(_tag), lineInfo(_lineInfo)
5085 Пустое тело функции.
```

<a id="sym-1781162"></a>

## Catch::RegistrarForTagAliases::RegistrarForTagAliases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5103 · prototype

```
Catch::RegistrarForTagAliases::RegistrarForTagAliases(char const * alias,char const * tag,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779560)

<a id="sym-1781163"></a>

## Catch::ITransientExpression::~ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5411 · prototype

```
Catch::ITransientExpression::~ITransientExpression()
```

Явное объявление · строки 5411–5411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781164"></a>

## Catch::ITransientExpression::isBinaryExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5414 · function

```
bool Catch::ITransientExpression::isBinaryExpression() const
```

AST · строки 5414–5414

```
5414 Возвращает m_isBinaryExpression
```

<a id="sym-1781165"></a>

## Catch::ITransientExpression::getResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5415 · function

```
bool Catch::ITransientExpression::getResult() const
```

AST · строки 5415–5415

```
5415 Возвращает m_result
```

<a id="sym-1781166"></a>

## Catch::ITransientExpression::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5417 · prototype

```
void Catch::ITransientExpression::streamReconstructedExpression(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779795)

Комментарий исходника

```
! This function **has** to be overridden by the derived class.
```

<a id="sym-1781167"></a>

## Catch::ITransientExpression::ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5419 · function

```
Catch::ITransientExpression::ITransientExpression(bool isBinaryExpression,bool result)
```

AST · строки 5419–5422

```
5420 Инициализирует — : m_isBinaryExpression( isBinaryExpression ), m_result( result )
5422 Пустое тело функции.
```

<a id="sym-1781168"></a>

## Catch::ITransientExpression::ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5424 · prototype

```
Catch::ITransientExpression::ITransientExpression(ITransientExpression const &)
```

Явное объявление · строки 5424–5424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781169"></a>

## Catch::ITransientExpression::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5425 · prototype

```
ITransientExpression & Catch::ITransientExpression::operator =(ITransientExpression const &)
```

Явное объявление · строки 5425–5425

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781170"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5427 · function

```
std::ostream & Catch::operator <<(std::ostream & out,ITransientExpression const & expr)
```

Границы Ctags · строки 5427–5430

```
5428 Вызывает expr.streamReconstructedExpression(out)
5429 Возвращает out
```

<a id="sym-1781171"></a>

## Catch::formatReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5433 · prototype

```
void Catch::formatReconstructedExpression(std::ostream & os,std::string const & lhs,StringRef op,std::string const & rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779796)

<a id="sym-1781172"></a>

## Catch::BinaryExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5441 · function

```
void Catch::BinaryExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 5441–5444

```
5442 Вызывает formatReconstructedExpression ( os, Catch::Detail::stringify( m_lhs ), m_op, Catch::Detail::stringify( m_rhs ) )
```

<a id="sym-1781173"></a>

## Catch::BinaryExpr::BinaryExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5447 · function

```
Catch::BinaryExpr::BinaryExpr(bool comparisonResult,LhsT lhs,StringRef op,RhsT rhs)
```

AST · строки 5447–5452

```
5448 Инициализирует — : ITransientExpression{ true, comparisonResult }, m_lhs( lhs ), m_op( op ), m_rhs( rhs )
5452 Пустое тело функции.
```

<a id="sym-1781174"></a>

## Catch::BinaryExpr::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5455 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator &&(T) const
```

AST · строки 5455–5459

```
5456 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781175"></a>

## Catch::BinaryExpr::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5462 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator ||(T) const
```

AST · строки 5462–5466

```
5463 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781176"></a>

## Catch::BinaryExpr::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5469 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator ==(T) const
```

AST · строки 5469–5473

```
5470 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781177"></a>

## Catch::BinaryExpr::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5476 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator !=(T) const
```

AST · строки 5476–5480

```
5477 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781178"></a>

## Catch::BinaryExpr::operator >

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5483 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator >(T) const
```

AST · строки 5483–5487

```
5484 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781179"></a>

## Catch::BinaryExpr::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5490 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator <(T) const
```

AST · строки 5490–5494

```
5491 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781180"></a>

## Catch::BinaryExpr::operator >=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5497 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator >=(T) const
```

AST · строки 5497–5501

```
5498 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781181"></a>

## Catch::BinaryExpr::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5504 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator <=(T) const
```

AST · строки 5504–5508

```
5505 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781182"></a>

## Catch::UnaryExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5515 · function

```
void Catch::UnaryExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 5515–5517

```
5516 Операция — os << Catch::Detail::stringify( m_lhs )
```

<a id="sym-1781183"></a>

## Catch::UnaryExpr::UnaryExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5520 · function

```
Catch::UnaryExpr::UnaryExpr(LhsT lhs)
```

AST · строки 5520–5523

```
5521 Инициализирует — : ITransientExpression{ false, static_cast<bool>(lhs) }, m_lhs( lhs )
5523 Пустое тело функции.
```

<a id="sym-1781184"></a>

## Catch::ExprLhs::ExprLhs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5531 · function

```
Catch::ExprLhs::ExprLhs(LhsT lhs)
```

AST · строки 5531–5531

```
5531 Инициализирует — : m_lhs( lhs )
5531 Пустое тело функции.
```

<a id="sym-1781185"></a>

## Catch::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5663 · function

```
BinaryExpr<LhsT,RhsT const &> Catch::operator &&(ExprLhs &&,RhsT &&)
```

AST · строки 5663–5667

```
5664 Операция — static_assert(always_false<RhsT>::value, "operator&& is not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781186"></a>

## Catch::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5670 · function

```
BinaryExpr<LhsT,RhsT const &> Catch::operator ||(ExprLhs &&,RhsT &&)
```

AST · строки 5670–5674

```
5671 Операция — static_assert(always_false<RhsT>::value, "operator|| is not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1781187"></a>

## Catch::ExprLhs::makeUnaryExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5676 · function

```
UnaryExpr<LhsT> Catch::ExprLhs::makeUnaryExpr() const
```

AST · строки 5676–5678

```
5677 Возвращает UnaryExpr<LhsT>{ m_lhs }
```

<a id="sym-1781188"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5685 · function

```
ExprLhs<T const &> Catch::operator <=(Decomposer &&,T && lhs)
```

AST · строки 5685–5687

```
5686 Возвращает ExprLhs<const T&>{ lhs }
```

<a id="sym-1781189"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5691 · function

```
ExprLhs<T> Catch::operator <=(Decomposer &&,T value)
```

AST · строки 5691–5693

```
5692 Возвращает ExprLhs<T>{ value }
```

<a id="sym-1781190"></a>

## Catch::AssertionHandler::AssertionHandler

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5726 · prototype

```
Catch::AssertionHandler::AssertionHandler(StringRef macroName,SourceLineInfo const & lineInfo,StringRef capturedExpression,ResultDisposition::Flags resultDisposition)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779696)

<a id="sym-1781191"></a>

## Catch::AssertionHandler::~AssertionHandler

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5731 · function

```
Catch::AssertionHandler::~AssertionHandler()
```

AST · строки 5731–5735

```
5732 Если ( !m_completed )
5733   Вызывает m_resultCapture.handleIncomplete( m_assertionInfo )
```

<a id="sym-1781192"></a>

## Catch::AssertionHandler::handleExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5739 · function

```
void Catch::AssertionHandler::handleExpr(ExprLhs<T> const & expr)
```

AST · строки 5739–5741

```
5740 Вызывает handleExpr( expr.makeUnaryExpr() )
```

<a id="sym-1781193"></a>

## Catch::AssertionHandler::handleExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5742 · prototype

```
void Catch::AssertionHandler::handleExpr(ITransientExpression const & expr)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779697)

<a id="sym-1781194"></a>

## Catch::AssertionHandler::handleMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5744 · prototype

```
void Catch::AssertionHandler::handleMessage(ResultWas::OfType resultType,std::string && message)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779698)

<a id="sym-1781195"></a>

## Catch::AssertionHandler::handleExceptionThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5746 · prototype

```
void Catch::AssertionHandler::handleExceptionThrownAsExpected()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779702)

<a id="sym-1781196"></a>

## Catch::AssertionHandler::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5747 · prototype

```
void Catch::AssertionHandler::handleUnexpectedExceptionNotThrown()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779704)

<a id="sym-1781197"></a>

## Catch::AssertionHandler::handleExceptionNotThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5748 · prototype

```
void Catch::AssertionHandler::handleExceptionNotThrownAsExpected()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779703)

<a id="sym-1781198"></a>

## Catch::AssertionHandler::handleThrowingCallSkipped

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5749 · prototype

```
void Catch::AssertionHandler::handleThrowingCallSkipped()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779705)

<a id="sym-1781199"></a>

## Catch::AssertionHandler::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5750 · prototype

```
void Catch::AssertionHandler::handleUnexpectedInflightException()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779701)

<a id="sym-1781200"></a>

## Catch::AssertionHandler::complete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5752 · prototype

```
void Catch::AssertionHandler::complete()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779700)

<a id="sym-1781201"></a>

## Catch::AssertionHandler::allowThrows

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5755 · prototype

```
bool Catch::AssertionHandler::allowThrows() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779699)

Комментарий исходника

```
query
```

<a id="sym-1781202"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5758 · prototype

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,std::string const & str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779706)

<a id="sym-1781203"></a>

## Catch::Timer::start

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5960 · prototype

```
void Catch::Timer::start()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779618)

<a id="sym-1781204"></a>

## Catch::Timer::getElapsedNanoseconds

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5961 · prototype

```
uint64_t Catch::Timer::getElapsedNanoseconds() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779619)

<a id="sym-1781205"></a>

## Catch::Timer::getElapsedMicroseconds

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5962 · prototype

```
uint64_t Catch::Timer::getElapsedMicroseconds() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779620)

<a id="sym-1781206"></a>

## Catch::Timer::getElapsedMilliseconds

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5963 · prototype

```
unsigned int Catch::Timer::getElapsedMilliseconds() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779621)

<a id="sym-1781207"></a>

## Catch::Timer::getElapsedSeconds

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5964 · prototype

```
double Catch::Timer::getElapsedSeconds() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779622)

<a id="sym-1781208"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5975 · prototype

```
Catch::Section::Section(SectionInfo && info)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780021)

<a id="sym-1781209"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5976 · prototype

```
Catch::Section::Section(SourceLineInfo const & _lineInfo,StringRef _name,const char * const=nullptr)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780022)

<a id="sym-1781210"></a>

## Catch::Section::~Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5979 · prototype

```
Catch::Section::~Section()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780023)

<a id="sym-1781211"></a>

## Catch::Section::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 5982 · prototype

```
Catch::Section::operator bool() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780024)

Комментарий исходника

```
This indicates whether the section should be executed or not
```

<a id="sym-1781212"></a>

## Catch::Detail::GetNewSectionHint

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6026 · prototype

```
int Catch::Detail::GetNewSectionHint(StringRef,const char * const=nullptr)
```

Комментарий исходника

```
Intentionally without linkage, as it should only be used as a dummy
symbol for static analysis.
The arguments are used as a dummy for checking warnings in the passed
expressions.
```

<a id="sym-1781213"></a>

## Catch::ITestInvoker::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6071 · prototype

```
void Catch::ITestInvoker::prepareTestCase()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780116)

<a id="sym-1781214"></a>

## Catch::ITestInvoker::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6072 · prototype

```
void Catch::ITestInvoker::tearDownTestCase()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780117)

<a id="sym-1781215"></a>

## Catch::ITestInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6073 · prototype

```
void Catch::ITestInvoker::invoke() const
```

Явное объявление · строки 6073–6073

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781216"></a>

## Catch::ITestInvoker::~ITestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6074 · prototype

```
Catch::ITestInvoker::~ITestInvoker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781217"></a>

## Catch::TestInvokerAsMethod::TestInvokerAsMethod

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6122 · function

```
Catch::TestInvokerAsMethod::TestInvokerAsMethod(void (C::* testAsMethod)())
```

AST · строки 6122–6123

```
6122 Инициализирует — : m_testAsMethod( testAsMethod )
6123 Пустое тело функции.
```

<a id="sym-1781218"></a>

## Catch::TestInvokerAsMethod::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6125 · function

```
void Catch::TestInvokerAsMethod::invoke() const
```

AST · строки 6125–6128

```
6126 Объявляет — C obj;
6127 Вызывает (obj.*m_testAsMethod)()
```

<a id="sym-1781219"></a>

## Catch::makeGroupEventInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6131 · prototype

```
IGroupLifecycleEventInvoker * Catch::makeGroupEventInvoker(void (* groupEventAsFunction)(),GroupLifecycleStage stage)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780123)

<a id="sym-1781220"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6133 · prototype

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (* testAsFunction)())
```

[Разбор связанной реализации](symbols-1781.md#sym-1780124)

<a id="sym-1781221"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6136 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (C::* testAsMethod)())
```

AST · строки 6136–6138

```
6137 Возвращает Detail::make_unique<TestInvokerAsMethod<C>>( testAsMethod )
```

<a id="sym-1781222"></a>

## Catch::TestInvokerFixture::TestInvokerFixture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6146 · function

```
Catch::TestInvokerFixture::TestInvokerFixture(void (C::* testAsMethod)()const)
```

AST · строки 6146–6147

```
6146 Инициализирует — : m_testAsMethod( testAsMethod )
6147 Пустое тело функции.
```

<a id="sym-1781223"></a>

## Catch::TestInvokerFixture::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6149 · function

```
void Catch::TestInvokerFixture::prepareTestCase()
```

AST · строки 6149–6151

```
6150 Записывает в m_fixture значение Detail::make_unique<C>()
```

<a id="sym-1781224"></a>

## Catch::TestInvokerFixture::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6153 · function

```
void Catch::TestInvokerFixture::tearDownTestCase()
```

Передаёт управление m_fixture.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6153–6155

```
6154 Вызывает m_fixture.reset()
```

<a id="sym-1781225"></a>

## Catch::TestInvokerFixture::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6157 · function

```
void Catch::TestInvokerFixture::invoke() const
```

AST с фрагментами · строки 6157–6160

```
6158 Объявляет — auto* f = m_fixture.get();
6159 Вызывает ( f->*m_testAsMethod )()
```

<a id="sym-1781226"></a>

## Catch::makeTestInvokerFixture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6164 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvokerFixture(void (C::* testAsMethod)()const)
```

AST · строки 6164–6166

```
6165 Возвращает Detail::make_unique<TestInvokerFixture<C>>( testAsMethod )
```

<a id="sym-1781227"></a>

## Catch::NameAndTags::NameAndTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6169 · function

```
Catch::NameAndTags::NameAndTags(StringRef name_=StringRef (),StringRef tags_=StringRef ())
```

AST · строки 6169–6171

```
6170 Инициализирует — : name( name_ ), tags( tags_ )
6171 Пустое тело функции.
```

<a id="sym-1781228"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6177 · prototype

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780125)

<a id="sym-1781229"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6178 · prototype

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef group,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780126)

<a id="sym-1781230"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6179 · prototype

```
Catch::AutoReg::AutoReg(std::string group,GroupLifecycleStage stage,IGroupLifecycleEventInvoker * invoker)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780127)

<a id="sym-1781231"></a>

## Catch::Detail::DummyUse::DummyUse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6229 · prototype

```
Catch::Detail::DummyUse::DummyUse(void (*)(int),Catch::NameAndTags const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1781232"></a>

## Catch::Detail::DummyUse::DummyUse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 6230 · prototype

```
Catch::Detail::DummyUse::DummyUse(void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1781233"></a>

## Catch::Tag::Tag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7292 · function

```
Catch::Tag::Tag(StringRef original_)
```

AST · строки 7292–7294

```
7292 Инициализирует — : original(original_)
7294 Пустое тело функции.
```

<a id="sym-1781234"></a>

## Catch::TestCaseInfo::TestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7325 · prototype

```
Catch::TestCaseInfo::TestCaseInfo(StringRef _className,NameAndTags const & _nameAndTags,SourceLineInfo const & _lineInfo,StringRef _group=DefaultGroup)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779574)

<a id="sym-1781235"></a>

## Catch::TestCaseInfo::isHidden

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7330 · prototype

```
bool Catch::TestCaseInfo::isHidden() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779575)

<a id="sym-1781236"></a>

## Catch::TestCaseInfo::throws

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7331 · prototype

```
bool Catch::TestCaseInfo::throws() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779576)

<a id="sym-1781237"></a>

## Catch::TestCaseInfo::okToFail

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7332 · prototype

```
bool Catch::TestCaseInfo::okToFail() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779577)

<a id="sym-1781238"></a>

## Catch::TestCaseInfo::expectedToFail

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7333 · prototype

```
bool Catch::TestCaseInfo::expectedToFail() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779578)

<a id="sym-1781239"></a>

## Catch::TestCaseInfo::addFilenameTag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7336 · prototype

```
void Catch::TestCaseInfo::addFilenameTag()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779579)

Комментарий исходника

```
Adds the tag(s) with test's filename (for the -# flag)
```

<a id="sym-1781240"></a>

## Catch::TestCaseInfo::tagsAsString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7343 · prototype

```
std::string Catch::TestCaseInfo::tagsAsString() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779580)

<a id="sym-1781241"></a>

## Catch::TestCaseInfo::internalAppendTag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7352 · prototype

```
void Catch::TestCaseInfo::internalAppendTag(StringRef tagString)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779581)

Комментарий исходника

```
Internally we copy tags to the backing storage and then add
refs to this storage to the tags vector.
```

<a id="sym-1781242"></a>

## Catch::TestCaseHandle::TestCaseHandle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7371 · function

```
Catch::TestCaseHandle::TestCaseHandle(TestCaseInfo * info,ITestInvoker * invoker)
```

AST · строки 7371–7372

```
7371 Инициализирует — : m_info(info), m_invoker(invoker)
7372 Пустое тело функции.
```

<a id="sym-1781243"></a>

## Catch::TestCaseHandle::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7374 · function

```
void Catch::TestCaseHandle::prepareTestCase() const
```

Передаёт управление m_invoker->prepareTestCase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7374–7376

```
7375 Вызывает m_invoker->prepareTestCase()
```

<a id="sym-1781244"></a>

## Catch::TestCaseHandle::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7378 · function

```
void Catch::TestCaseHandle::tearDownTestCase() const
```

Передаёт управление m_invoker->tearDownTestCase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7378–7380

```
7379 Вызывает m_invoker->tearDownTestCase()
```

<a id="sym-1781245"></a>

## Catch::TestCaseHandle::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7382 · function

```
void Catch::TestCaseHandle::invoke() const
```

Передаёт управление m_invoker->invoke без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7382–7384

```
7383 Вызывает m_invoker->invoke()
```

<a id="sym-1781246"></a>

## Catch::TestCaseHandle::getTestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7386 · function

```
TestCaseInfo const & Catch::TestCaseHandle::getTestCaseInfo() const
```

Границы Ctags · строки 7386–7388

```
7387 Возвращает *m_info
```

<a id="sym-1781247"></a>

## Catch::makeTestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7392 · prototype

```
Detail::unique_ptr<TestCaseInfo> Catch::makeTestCaseInfo(StringRef className,NameAndTags const & nameAndTags,SourceLineInfo const & lineInfo,StringRef group=DefaultGroup)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779573)

<a id="sym-1781248"></a>

## Catch::Detail::CaseInsensitiveLess::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7419 · prototype

```
bool Catch::Detail::CaseInsensitiveLess::operator ()(StringRef lhs,StringRef rhs) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779707)

<a id="sym-1781249"></a>

## Catch::Detail::CaseInsensitiveEqualTo::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7425 · prototype

```
bool Catch::Detail::CaseInsensitiveEqualTo::operator ()(StringRef lhs,StringRef rhs) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779709)

<a id="sym-1781250"></a>

## Catch::ISingleton::~ISingleton

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7441 · prototype

```
Catch::ISingleton::~ISingleton()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781251"></a>

## Catch::addSingleton

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7445 · prototype

```
void Catch::addSingleton(ISingleton * singleton)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780027)

<a id="sym-1781252"></a>

## Catch::cleanupSingletons

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7446 · prototype

```
void Catch::cleanupSingletons()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780028)

<a id="sym-1781253"></a>

## Catch::Singleton::getInternal

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7452 · function

```
Singleton * Catch::Singleton::getInternal()
```

AST · строки 7452–7459

```
7453 Объявляет — static Singleton* s_instance = nullptr;
7454 Если ( !s_instance )
7455   Записывает в s_instance значение new Singleton
7456   Вызывает addSingleton( s_instance )
7458 Возвращает s_instance
```

<a id="sym-1781254"></a>

## Catch::Singleton::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7462 · function

```
InterfaceT const & Catch::Singleton::get()
```

AST · строки 7462–7464

```
7463 Возвращает *getInternal()
```

<a id="sym-1781255"></a>

## Catch::Singleton::getMutable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7465 · function

```
MutableInterfaceT & Catch::Singleton::getMutable()
```

AST · строки 7465–7467

```
7466 Возвращает *getInternal()
```

<a id="sym-1781256"></a>

## Catch::TestGroupHandle::TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7487 · function

```
Catch::TestGroupHandle::TestGroupHandle(std::string group)
```

AST · строки 7487–7488

```
7487 Инициализирует — : m_group( group )
7488 Пустое тело функции.
```

<a id="sym-1781257"></a>

## Catch::TestGroupHandle::TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7490 · function

```
Catch::TestGroupHandle::TestGroupHandle()
```

AST · строки 7490–7490

```
7490 Пустое тело функции.
```

<a id="sym-1781258"></a>

## Catch::TestGroupHandle::~TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7492 · function

```
Catch::TestGroupHandle::~TestGroupHandle()
```

AST · строки 7492–7499

```
7493 Операция — delete m_beforeAllTestsInvoker
7494 Операция — delete m_afterAllTestsInvoker
7495 Операция — delete m_beforeEachTestInvoker
7496 Операция — delete m_afterEachTestInvoker
7497 Операция — delete m_beforeAllGlobalInvoker
7498 Операция — delete m_afterAllGlobalInvoker
```

<a id="sym-1781259"></a>

## Catch::TestGroupHandle::setBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7501 · prototype

```
void Catch::TestGroupHandle::setBeforeAllTestsInvoker(IGroupLifecycleEventInvoker * beforeAllTestsInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779583)

<a id="sym-1781260"></a>

## Catch::TestGroupHandle::setAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7502 · prototype

```
void Catch::TestGroupHandle::setAfterAllTestsInvoker(IGroupLifecycleEventInvoker * afterAllTestsInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779584)

<a id="sym-1781261"></a>

## Catch::TestGroupHandle::setBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7503 · prototype

```
void Catch::TestGroupHandle::setBeforeEachTestInvoker(IGroupLifecycleEventInvoker * beforeEachTestInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779585)

<a id="sym-1781262"></a>

## Catch::TestGroupHandle::setAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7504 · prototype

```
void Catch::TestGroupHandle::setAfterEachTestInvoker(IGroupLifecycleEventInvoker * afterEachTestInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779586)

<a id="sym-1781263"></a>

## Catch::TestGroupHandle::setBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7505 · prototype

```
void Catch::TestGroupHandle::setBeforeAllGlobalInvoker(IGroupLifecycleEventInvoker * beforeAllGlobalInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779587)

<a id="sym-1781264"></a>

## Catch::TestGroupHandle::setAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7506 · prototype

```
void Catch::TestGroupHandle::setAfterAllGlobalInvoker(IGroupLifecycleEventInvoker * afterAllGlobalInvoker)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779588)

<a id="sym-1781265"></a>

## Catch::TestGroupHandle::getBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7508 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllTestsInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779589)

<a id="sym-1781266"></a>

## Catch::TestGroupHandle::getAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7509 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllTestsInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779590)

<a id="sym-1781267"></a>

## Catch::TestGroupHandle::getBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7510 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeEachTestInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779591)

<a id="sym-1781268"></a>

## Catch::TestGroupHandle::getAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7511 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterEachTestInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779592)

<a id="sym-1781269"></a>

## Catch::TestGroupHandle::getBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7512 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllGlobalInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779593)

<a id="sym-1781270"></a>

## Catch::TestGroupHandle::getAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7513 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllGlobalInvoker() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779594)

<a id="sym-1781271"></a>

## Catch::TestGroupHandle::getGroupName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7515 · prototype

```
std::string const & Catch::TestGroupHandle::getGroupName() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779595)

<a id="sym-1781272"></a>

## Catch::TestGroupHandles::getGroupHandle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7524 · function

```
TestGroupHandle * Catch::TestGroupHandles::getGroupHandle(std::string group)
```

AST · строки 7524–7531

```
7526 Если ( m_groupHandles.find( group ) == m_groupHandles.end() )
7527   Объявляет — TestGroupHandle newGroupHandle( group );
7528   Вызывает m_groupHandles.emplace(group, newGroupHandle)
7530 Возвращает &m_groupHandles[ group ]
```

<a id="sym-1781273"></a>

## Catch::TestRunInfo::TestRunInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7547 · function

```
Catch::TestRunInfo::TestRunInfo(StringRef _name)
```

AST · строки 7547–7547

```
7547 Инициализирует — : name(_name)
7547 Пустое тело функции.
```

<a id="sym-1781274"></a>

## Catch::IExceptionTranslator::~IExceptionTranslator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7576 · prototype

```
Catch::IExceptionTranslator::~IExceptionTranslator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781275"></a>

## Catch::IExceptionTranslator::translate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7577 · prototype

```
std::string Catch::IExceptionTranslator::translate(ExceptionTranslators::const_iterator it,ExceptionTranslators::const_iterator itEnd) const
```

Явное объявление · строки 7577–7577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781276"></a>

## Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7582 · prototype

```
Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781277"></a>

## Catch::IExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7583 · prototype

```
std::string Catch::IExceptionTranslatorRegistry::translateActiveException() const
```

Явное объявление · строки 7583–7583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781278"></a>

## Catch::Detail::registerTranslatorImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7594 · prototype

```
void Catch::Detail::registerTranslatorImpl(Detail::unique_ptr<IExceptionTranslator> && translator)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779658)

<a id="sym-1781279"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::ExceptionTranslator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7603 · function

```
Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::ExceptionTranslator(std::string (* translateFunction)(T const &))
```

AST · строки 7603–7605

```
7604 Инициализирует — : m_translateFunction( translateFunction )
7605 Пустое тело функции.
```

<a id="sym-1781280"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::translate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7607 · function

```
std::string Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::translate(ExceptionTranslators::const_iterator it,ExceptionTranslators::const_iterator itEnd) const
```

AST · строки 7607–7621

```
7608 Ветка препроцессора — #if !defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
7609   Защищённый блок — try
7610     Если ( it == itEnd )
7611       Вызывает std::rethrow_exception(std::current_exception())
7612     Иначе
7613       Возвращает (*it)->translate( it+1, itEnd )
7615     Обработчик исключения — catch( T const& ex )
7616       Возвращает m_translateFunction( ex )
7618   Ветка препроцессора — #else
7619     Возвращает "You should never get here!"
```

<a id="sym-1781281"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslatorRegistrar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7629 · function

```
Catch::ExceptionTranslatorRegistrar::ExceptionTranslatorRegistrar(std::string (* translateFunction)(T const &))
```

AST · строки 7629–7633

```
7630 Вызывает Detail::registerTranslatorImpl( Detail::make_unique<ExceptionTranslator<T>>( translateFunction ) )
```

<a id="sym-1781282"></a>

## Catch::Version::Version

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7675 · prototype

```
Catch::Version::Version(Version const &)
```

Явное объявление · строки 7675–7675

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781283"></a>

## Catch::Version::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7676 · prototype

```
Version & Catch::Version::operator =(Version const &)
```

Явное объявление · строки 7676–7676

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781284"></a>

## Catch::Version::Version

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7677 · prototype

```
Catch::Version::Version(unsigned int _majorVersion,unsigned int _minorVersion,unsigned int _patchNumber,char const * const _branchName,unsigned int _buildNumber)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779659)

<a id="sym-1781285"></a>

## Catch::libraryVersion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7694 · prototype

```
Version const & Catch::libraryVersion()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779661)

<a id="sym-1781286"></a>

## Catch::GeneratorException::GeneratorException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7742 · function

```
Catch::GeneratorException::GeneratorException(const char * msg)
```

AST · строки 7742–7744

```
7742 Инициализирует — : m_msg(msg)
7744 Пустое тело функции.
```

<a id="sym-1781287"></a>

## Catch::GeneratorException::what

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7746 · prototype

```
const char * Catch::GeneratorException::what() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779662)

<a id="sym-1781288"></a>

## Catch::Generators::GeneratorUntypedBase::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7782 · prototype

```
bool Catch::Generators::GeneratorUntypedBase::next()
```

Явное объявление · строки 7782–7782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781289"></a>

## Catch::Generators::GeneratorUntypedBase::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7785 · prototype

```
std::string Catch::Generators::GeneratorUntypedBase::stringifyImpl() const
```

Явное объявление · строки 7785–7785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781290"></a>

## Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7788 · prototype

```
Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase()
```

Явное объявление · строки 7788–7788

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781291"></a>

## Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7791 · prototype

```
Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase(GeneratorUntypedBase const &)
```

Явное объявление · строки 7791–7791

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781292"></a>

## Catch::Generators::GeneratorUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7792 · prototype

```
GeneratorUntypedBase & Catch::Generators::GeneratorUntypedBase::operator =(GeneratorUntypedBase const &)
```

Явное объявление · строки 7792–7792

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781293"></a>

## Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7794 · prototype

```
Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781294"></a>

## Catch::Generators::GeneratorUntypedBase::countedNext

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7806 · prototype

```
bool Catch::Generators::GeneratorUntypedBase::countedNext()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779678)

Комментарий исходника

```
Attempts to move the generator to the next element

Serves as a non-virtual interface to `next`, so that the
top level interface can provide sanity checking and shared
features.

As with `next`, returns true iff the move succeeded and
the generator has new valid element to provide.
```

<a id="sym-1781295"></a>

## Catch::Generators::GeneratorUntypedBase::currentElementIndex

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7808 · function

```
std::size_t Catch::Generators::GeneratorUntypedBase::currentElementIndex() const
```

AST · строки 7808–7808

```
7808 Возвращает m_currentElementIndex
```

<a id="sym-1781296"></a>

## Catch::Generators::GeneratorUntypedBase::currentElementAsString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7823 · prototype

```
StringRef Catch::Generators::GeneratorUntypedBase::currentElementAsString() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779679)

Комментарий исходника

```
Returns generator's current element as user-friendly string.

By default returns string equivalent to calling
`Catch::Detail::stringify` on the current element, but generators
can customize their implementation as needed.

Not thread-safe due to internal caching.

The returned ref is valid only until the generator instance
is destructed, or it moves onto the next element, whichever
comes first.
```

<a id="sym-1781297"></a>

## Catch::IGeneratorTracker::~IGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7831 · prototype

```
Catch::IGeneratorTracker::~IGeneratorTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781298"></a>

## Catch::IGeneratorTracker::hasGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7832 · prototype

```
bool=0 Catch::IGeneratorTracker::hasGenerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1781299"></a>

## Catch::IGeneratorTracker::getGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7833 · prototype

```
Generators::GeneratorBasePtr const &=0 Catch::IGeneratorTracker::getGenerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1781300"></a>

## Catch::IGeneratorTracker::setGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7834 · prototype

```
void Catch::IGeneratorTracker::setGenerator(Generators::GeneratorBasePtr && generator)
```

Явное объявление · строки 7834–7834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781301"></a>

## Catch::Generators::Detail::throw_generator_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7852 · prototype

```
void Catch::Generators::Detail::throw_generator_exception(char const * msg)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779664)

Комментарий исходника

```
! Throws GeneratorException with the provided message
```

<a id="sym-1781302"></a>

## Catch::Generators::IGenerator::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7858 · function

```
std::string Catch::Generators::IGenerator::stringifyImpl() const
```

AST · строки 7858–7860

```
7859 Возвращает ::Catch::Detail::stringify( get() )
```

<a id="sym-1781303"></a>

## Catch::Generators::IGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7867 · prototype

```
T const & Catch::Generators::IGenerator::get() const
```

Явное объявление · строки 7867–7867

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781304"></a>

## Catch::Generators::GeneratorWrapper::GeneratorWrapper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7879 · function

```
Catch::Generators::GeneratorWrapper::GeneratorWrapper(IGenerator<T> * generator)
```

AST · строки 7879–7880

```
7879 Инициализирует — : m_generator(generator)
7880 Пустое тело функции.
```

<a id="sym-1781305"></a>

## Catch::Generators::GeneratorWrapper::GeneratorWrapper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7881 · function

```
Catch::Generators::GeneratorWrapper::GeneratorWrapper(GeneratorPtr<T> generator)
```

AST · строки 7881–7882

```
7881 Инициализирует — : m_generator(CATCH_MOVE(generator))
7882 Пустое тело функции.
```

<a id="sym-1781306"></a>

## Catch::Generators::GeneratorWrapper::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7884 · function

```
T const & Catch::Generators::GeneratorWrapper::get() const
```

Возвращает результат m_generator->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7884–7886

```
7885 Возвращает m_generator->get()
```

<a id="sym-1781307"></a>

## Catch::Generators::GeneratorWrapper::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7887 · function

```
bool Catch::Generators::GeneratorWrapper::next()
```

Возвращает результат m_generator->countedNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7887–7889

```
7888 Возвращает m_generator->countedNext()
```

<a id="sym-1781308"></a>

## Catch::Generators::SingleValueGenerator::SingleValueGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7897 · function

```
Catch::Generators::SingleValueGenerator::SingleValueGenerator(T const & value)
```

AST · строки 7897–7899

```
7897 Инициализирует — : m_value(value)
7899 Пустое тело функции.
```

<a id="sym-1781309"></a>

## Catch::Generators::SingleValueGenerator::SingleValueGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7900 · function

```
Catch::Generators::SingleValueGenerator::SingleValueGenerator(T && value)
```

AST · строки 7900–7902

```
7900 Инициализирует — : m_value(CATCH_MOVE(value))
7902 Пустое тело функции.
```

<a id="sym-1781310"></a>

## Catch::Generators::SingleValueGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7904 · function

```
T const & Catch::Generators::SingleValueGenerator::get() const
```

Границы Ctags · строки 7904–7906

```
7905 Возвращает m_value
```

<a id="sym-1781311"></a>

## Catch::Generators::SingleValueGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7907 · function

```
bool Catch::Generators::SingleValueGenerator::next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7907–7909

```
7908 Возвращает false
```

<a id="sym-1781312"></a>

## Catch::Generators::FixedValuesGenerator::FixedValuesGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7920 · function

```
Catch::Generators::FixedValuesGenerator::FixedValuesGenerator(std::initializer_list<T> values)
```

AST · строки 7920–7920

```
7920 Инициализирует — : m_values( values )
7920 Пустое тело функции.
```

<a id="sym-1781313"></a>

## Catch::Generators::FixedValuesGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7922 · function

```
T const & Catch::Generators::FixedValuesGenerator::get() const
```

Возвращает результат индексирования m_values значением m_idx. Проверка допустимости индекса внутри оператора [] зависит от типа m_values.

Границы Ctags · строки 7922–7924

```
7923 Возвращает m_values[m_idx]
```

<a id="sym-1781314"></a>

## Catch::Generators::FixedValuesGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7925 · function

```
bool Catch::Generators::FixedValuesGenerator::next()
```

AST · строки 7925–7928

```
7926 Операция — ++m_idx
7927 Возвращает m_idx < m_values.size()
```

<a id="sym-1781315"></a>

## Catch::Generators::value

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7932 · function

```
GeneratorWrapper<DecayedT> Catch::Generators::value(T && value)
```

AST · строки 7932–7936

```
7933 Возвращает GeneratorWrapper<DecayedT>( Catch::Detail::make_unique<SingleValueGenerator<DecayedT>>( CATCH_FORWARD( value ) ) )
```

<a id="sym-1781316"></a>

## Catch::Generators::values

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7938 · function

```
GeneratorWrapper<T> Catch::Generators::values(std::initializer_list<T> values)
```

AST · строки 7938–7940

```
7939 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<FixedValuesGenerator<T>>(values))
```

<a id="sym-1781317"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7947 · function

```
void Catch::Generators::Generators::add_generator(GeneratorWrapper<T> && generator)
```

AST · строки 7947–7949

```
7948 Вызывает m_generators.emplace_back( CATCH_MOVE( generator ) )
```

<a id="sym-1781318"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7950 · function

```
void Catch::Generators::Generators::add_generator(T const & val)
```

AST · строки 7950–7952

```
7951 Вызывает m_generators.emplace_back( value( val ) )
```

<a id="sym-1781319"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7953 · function

```
void Catch::Generators::Generators::add_generator(T && val)
```

AST · строки 7953–7955

```
7954 Вызывает m_generators.emplace_back( value( CATCH_MOVE( val ) ) )
```

<a id="sym-1781320"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7958 · function

```
std::enable_if_t<!std::is_same<std::decay_t<U>,T>::value> Catch::Generators::Generators::add_generator(U && val)
```

AST · строки 7958–7960

```
7959 Вызывает add_generator( T( CATCH_FORWARD( val ) ) )
```

<a id="sym-1781321"></a>

## Catch::Generators::Generators::add_generators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7962 · function

```
void Catch::Generators::Generators::add_generators(U && valueOrGenerator)
```

AST · строки 7962–7964

```
7963 Вызывает add_generator( CATCH_FORWARD( valueOrGenerator ) )
```

<a id="sym-1781322"></a>

## Catch::Generators::Generators::add_generators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7967 · function

```
void Catch::Generators::Generators::add_generators(U && valueOrGenerator,Gs &&...moreGenerators)
```

AST · строки 7967–7970

```
7968 Вызывает add_generator( CATCH_FORWARD( valueOrGenerator ) )
7969 Вызывает add_generators( CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1781323"></a>

## Catch::Generators::Generators::Generators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7974 · function

```
Catch::Generators::Generators::Generators(Gs &&...moreGenerators)
```

AST · строки 7974–7977

```
7975 Вызывает m_generators.reserve(sizeof...(Gs))
7976 Вызывает add_generators(CATCH_FORWARD(moreGenerators)...)
```

<a id="sym-1781324"></a>

## Catch::Generators::Generators::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7979 · function

```
T const & Catch::Generators::Generators::get() const
```

Границы Ctags · строки 7979–7981

```
7980 Возвращает m_generators[m_current].get()
```

<a id="sym-1781325"></a>

## Catch::Generators::Generators::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7983 · function

```
bool Catch::Generators::Generators::next()
```

AST · строки 7983–7992

```
7984 Если (m_current >= m_generators.size())
7985   Возвращает false
7987 Объявляет — const bool current_status = m_generators[m_current].next();
7988 Если (!current_status)
7989   Операция — ++m_current
7991 Возвращает m_current < m_generators.size()
```

<a id="sym-1781326"></a>

## Catch::Generators::table

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 7998 · function

```
GeneratorWrapper<std::tuple<std::decay_t<Ts>...>> Catch::Generators::table(std::initializer_list<std::tuple<std::decay_t<Ts>...>> tuples)
```

AST · строки 7998–8000

```
7999 Возвращает values<std::tuple<Ts...>>( tuples )
```

<a id="sym-1781327"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8007 · function

```
Generators<T> Catch::Generators::makeGenerators(GeneratorWrapper<T> && generator,Gs &&...moreGenerators)
```

AST · строки 8007–8009

```
8008 Возвращает Generators<T>(CATCH_MOVE(generator), CATCH_FORWARD(moreGenerators)...)
```

<a id="sym-1781328"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8011 · function

```
Generators<T> Catch::Generators::makeGenerators(GeneratorWrapper<T> && generator)
```

AST · строки 8011–8013

```
8012 Возвращает Generators<T>(CATCH_MOVE(generator))
```

<a id="sym-1781329"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8015 · function

```
Generators<std::decay_t<T>> Catch::Generators::makeGenerators(T && val,Gs &&...moreGenerators)
```

AST · строки 8015–8017

```
8016 Возвращает makeGenerators( value( CATCH_FORWARD( val ) ), CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1781330"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8019 · function

```
Generators<T> Catch::Generators::makeGenerators(as<T>,U && val,Gs &&...moreGenerators)
```

AST · строки 8019–8021

```
8020 Возвращает makeGenerators( value( T( CATCH_FORWARD( val ) ) ), CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1781331"></a>

## Catch::Generators::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8023 · prototype

```
IGeneratorTracker * Catch::Generators::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779666)

<a id="sym-1781332"></a>

## Catch::Generators::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8025 · prototype

```
IGeneratorTracker * Catch::Generators::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,GeneratorBasePtr && generator)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779667)

<a id="sym-1781333"></a>

## Catch::Generators::generate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8030 · function

```
decltype(generatorExpression ()) ::type Catch::Generators::generate(StringRef generatorName,SourceLineInfo const & lineInfo,L const & generatorExpression)
```

AST · строки 8030–8046

```
8031 Операция — using UnderlyingType = typename decltype(generatorExpression())::type;
8033 Объявляет — IGeneratorTracker* tracker = acquireGeneratorTracker( generatorName, lineInfo );
8036 Если (!tracker)
8037   Записывает в tracker значение createGeneratorTracker( generatorName, lineInfo, Catch::Detail::make_unique<Generators<UnderlyingType>>( generatorExpression() ) )
8044 Объявляет — auto const& generator = static_cast<IGenerator<UnderlyingType> const&>( *tracker->getGenerator() );
8045 Возвращает generator.get()
```

<a id="sym-1781334"></a>

## Catch::Generators::TakeGenerator::TakeGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8085 · function

```
Catch::Generators::TakeGenerator::TakeGenerator(size_t target,GeneratorWrapper<T> && generator)
```

AST · строки 8085–8090

```
8085 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_target(target)
8089 Вызывает assert(target != 0 && "Empty generators are not allowed")
```

<a id="sym-1781335"></a>

## Catch::Generators::TakeGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8091 · function

```
T const & Catch::Generators::TakeGenerator::get() const
```

Возвращает результат m_generator.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8091–8093

```
8092 Возвращает m_generator.get()
```

<a id="sym-1781336"></a>

## Catch::Generators::TakeGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8094 · function

```
bool Catch::Generators::TakeGenerator::next()
```

AST · строки 8094–8107

```
8095 Операция — ++m_returned
8096 Если (m_returned >= m_target)
8097   Возвращает false
8100 Объявляет — const auto success = m_generator.next();
8103 Если (!success)
8104   Записывает в m_returned значение m_target
8106 Возвращает success
```

<a id="sym-1781337"></a>

## Catch::Generators::take

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8111 · function

```
GeneratorWrapper<T> Catch::Generators::take(size_t target,GeneratorWrapper<T> && generator)
```

AST · строки 8111–8113

```
8112 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<TakeGenerator<T>>(target, CATCH_MOVE(generator)))
```

<a id="sym-1781338"></a>

## Catch::Generators::FilterGenerator::FilterGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8123 · function

```
Catch::Generators::FilterGenerator::FilterGenerator(P && pred,GeneratorWrapper<T> && generator)
```

AST · строки 8123–8135

```
8123 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_predicate(CATCH_FORWARD(pred))
8127 Если (!m_predicate(m_generator.get()))
8130   Объявляет — auto has_initial_value = next();
8131   Если (!has_initial_value)
8132     Вызывает Detail::throw_generator_exception("No valid value found in filtered generator")
```

<a id="sym-1781339"></a>

## Catch::Generators::FilterGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8137 · function

```
T const & Catch::Generators::FilterGenerator::get() const
```

Возвращает результат m_generator.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8137–8139

```
8138 Возвращает m_generator.get()
```

<a id="sym-1781340"></a>

## Catch::Generators::FilterGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8141 · function

```
bool Catch::Generators::FilterGenerator::next()
```

AST · строки 8141–8148

```
8142 Объявляет — bool success = m_generator.next();
8143 Если (!success)
8144   Возвращает false
8146 Цикл с условием — while (!m_predicate(m_generator.get()) && (success = m_generator.next()) == true)
8146   Операция — ;
8147 Возвращает success
```

<a id="sym-1781341"></a>

## Catch::Generators::filter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8153 · function

```
GeneratorWrapper<T> Catch::Generators::filter(Predicate && pred,GeneratorWrapper<T> && generator)
```

AST · строки 8153–8155

```
8154 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<FilterGenerator<T, typename std::remove_reference<Predicate>::type>>(CATCH_FORWARD(pred), CATCH_MOVE(generator)))
```

<a id="sym-1781342"></a>

## Catch::Generators::RepeatGenerator::RepeatGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8168 · function

```
Catch::Generators::RepeatGenerator::RepeatGenerator(size_t repeats,GeneratorWrapper<T> && generator)
```

AST · строки 8168–8173

```
8168 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_target_repeats(repeats)
8172 Вызывает assert(m_target_repeats > 0 && "Repeat generator must repeat at least once")
```

<a id="sym-1781343"></a>

## Catch::Generators::RepeatGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8175 · function

```
T const & Catch::Generators::RepeatGenerator::get() const
```

Границы Ctags · строки 8175–8181

```
8176 Если (m_current_repeat == 0)
8177   Вызывает m_returned.push_back(m_generator.get())
8178   Возвращает m_returned.back()
8180 Возвращает m_returned[m_repeat_index]
```

<a id="sym-1781344"></a>

## Catch::Generators::RepeatGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8183 · function

```
bool Catch::Generators::RepeatGenerator::next()
```

AST · строки 8183–8205

```
8190 Если (m_current_repeat == 0)
8191   Объявляет — const auto success = m_generator.next();
8192   Если (!success)
8193     Операция — ++m_current_repeat
8195   Возвращает m_current_repeat < m_target_repeats
8199 Операция — ++m_repeat_index
8200 Если (m_repeat_index == m_returned.size())
8201   Записывает в m_repeat_index значение 0
8202   Операция — ++m_current_repeat
8204 Возвращает m_current_repeat < m_target_repeats
```

<a id="sym-1781345"></a>

## Catch::Generators::repeat

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8209 · function

```
GeneratorWrapper<T> Catch::Generators::repeat(size_t repeats,GeneratorWrapper<T> && generator)
```

AST · строки 8209–8211

```
8210 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RepeatGenerator<T>>(repeats, CATCH_MOVE(generator)))
```

<a id="sym-1781346"></a>

## Catch::Generators::MapGenerator::MapGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8222 · function

```
Catch::Generators::MapGenerator::MapGenerator(F2 && function,GeneratorWrapper<U> && generator)
```

AST · строки 8222–8226

```
8222 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_function(CATCH_FORWARD(function)), m_cache(m_function(m_generator.get()))
8226 Пустое тело функции.
```

<a id="sym-1781347"></a>

## Catch::Generators::MapGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8228 · function

```
T const & Catch::Generators::MapGenerator::get() const
```

Границы Ctags · строки 8228–8230

```
8229 Возвращает m_cache
```

<a id="sym-1781348"></a>

## Catch::Generators::MapGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8231 · function

```
bool Catch::Generators::MapGenerator::next()
```

AST · строки 8231–8237

```
8232 Объявляет — const auto success = m_generator.next();
8233 Если (success)
8234   Записывает в m_cache значение m_function(m_generator.get())
8236 Возвращает success
```

<a id="sym-1781349"></a>

## Catch::Generators::map

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8241 · function

```
GeneratorWrapper<T> Catch::Generators::map(Func && function,GeneratorWrapper<U> && generator)
```

AST · строки 8241–8245

```
8242 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<MapGenerator<T, U, Func>>(CATCH_FORWARD(function), CATCH_MOVE(generator)) )
```

<a id="sym-1781350"></a>

## Catch::Generators::map

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8248 · function

```
GeneratorWrapper<T> Catch::Generators::map(Func && function,GeneratorWrapper<U> && generator)
```

AST · строки 8248–8252

```
8249 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<MapGenerator<T, U, Func>>(CATCH_FORWARD(function), CATCH_MOVE(generator)) )
```

<a id="sym-1781351"></a>

## Catch::Generators::ChunkGenerator::ChunkGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8261 · function

```
Catch::Generators::ChunkGenerator::ChunkGenerator(size_t size,GeneratorWrapper<T> generator)
```

AST · строки 8261–8274

```
8261 Инициализирует — : m_chunk_size(size), m_generator(CATCH_MOVE(generator))
8264 Вызывает m_chunk.reserve(m_chunk_size)
8265 Если (m_chunk_size != 0)
8266   Вызывает m_chunk.push_back(m_generator.get())
8267   Цикл — for (size_t i = 1; i < m_chunk_size; ++i)
8268     Если (!m_generator.next())
8269       Вызывает Detail::throw_generator_exception("Not enough values to initialize the first chunk")
8271     Вызывает m_chunk.push_back(m_generator.get())
```

<a id="sym-1781352"></a>

## Catch::Generators::ChunkGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8275 · function

```
std::vector<T> const & Catch::Generators::ChunkGenerator::get() const
```

Границы Ctags · строки 8275–8277

```
8276 Возвращает m_chunk
```

<a id="sym-1781353"></a>

## Catch::Generators::ChunkGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8278 · function

```
bool Catch::Generators::ChunkGenerator::next()
```

AST · строки 8278–8287

```
8279 Вызывает m_chunk.clear()
8280 Цикл — for (size_t idx = 0; idx < m_chunk_size; ++idx)
8281   Если (!m_generator.next())
8282     Возвращает false
8284   Вызывает m_chunk.push_back(m_generator.get())
8286 Возвращает true
```

<a id="sym-1781354"></a>

## Catch::Generators::chunk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8291 · function

```
GeneratorWrapper<std::vector<T>> Catch::Generators::chunk(size_t size,GeneratorWrapper<T> && generator)
```

AST · строки 8291–8295

```
8292 Возвращает GeneratorWrapper<std::vector<T>>( Catch::Detail::make_unique<ChunkGenerator<T>>(size, CATCH_MOVE(generator)) )
```

<a id="sym-1781355"></a>

## Catch::SimplePcg32::result_type

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8325 · function

```
Catch::SimplePcg32::result_type(min)
```

AST · строки 8325–8327

```
8326 Возвращает 0
```

<a id="sym-1781356"></a>

## Catch::SimplePcg32::result_type

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8328 · function

```
Catch::SimplePcg32::result_type(max)
```

AST · строки 8328–8330

```
8329 Возвращает static_cast<result_type>(-1)
```

<a id="sym-1781357"></a>

## Catch::SimplePcg32::SimplePcg32

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8333 · function

```
Catch::SimplePcg32::SimplePcg32()
```

AST · строки 8333–8333

```
8333 Инициализирует — :SimplePcg32(0xed743cc4U)
8333 Пустое тело функции.
```

<a id="sym-1781358"></a>

## Catch::SimplePcg32::SimplePcg32

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8335 · prototype

```
Catch::SimplePcg32::SimplePcg32(result_type seed_)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779937)

<a id="sym-1781359"></a>

## Catch::SimplePcg32::seed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8337 · prototype

```
void Catch::SimplePcg32::seed(result_type seed_)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779938)

<a id="sym-1781360"></a>

## Catch::SimplePcg32::discard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8338 · prototype

```
void Catch::SimplePcg32::discard(uint64_t skip)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779939)

<a id="sym-1781361"></a>

## Catch::SimplePcg32::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8340 · prototype

```
result_type Catch::SimplePcg32::operator ()()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779940)

<a id="sym-1781362"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8417 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint8_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1781363"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8418 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint16_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1781364"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8419 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1781365"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8420 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1781366"></a>

## Catch::Detail::ExtendedMultResult::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8433 · function

```
bool Catch::Detail::ExtendedMultResult::operator ==(ExtendedMultResult const & rhs) const
```

AST · строки 8433–8435

```
8434 Возвращает upper == rhs.upper && lower == rhs.lower
```

<a id="sym-1781367"></a>

## Catch::Detail::extendedMultPortable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8445 · function

```
ExtendedMultResult<std::uint64_t> Catch::Detail::extendedMultPortable(std::uint64_t lhs,std::uint64_t rhs)
```

AST · строки 8445–8465

```
8446 Операция — #define CarryBits( x ) ( x >> 32 )
8447 Операция — #define Digits( x ) ( x & 0xFF'FF'FF'FF )
8448 Объявляет — std::uint64_t lhs_low = Digits( lhs );
8449 Объявляет — std::uint64_t rhs_low = Digits( rhs );
8450 Объявляет — std::uint64_t low_low = ( lhs_low * rhs_low );
8451 Объявляет — std::uint64_t high_high = CarryBits( lhs ) * CarryBits( rhs );
8454 Объявляет — std::uint64_t high_low = ( CarryBits( lhs ) * rhs_low ) + CarryBits( low_low );
8458 Объявляет — std::uint64_t low_high = ( lhs_low * CarryBits( rhs ) ) + Digits( high_low );
8461 Возвращает { high_high + CarryBits( high_low ) + CarryBits( low_high ), ( low_high << 32 ) | Digits( low_low ) }
8463 Операция — #undef CarryBits
8464 Операция — #undef Digits
```

<a id="sym-1781368"></a>

## Catch::Detail::extendedMult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8469 · function

```
ExtendedMultResult<std::uint64_t> Catch::Detail::extendedMult(std::uint64_t lhs,std::uint64_t rhs)
```

AST · строки 8469–8481

```
8470 Ветка препроцессора — #if defined( CATCH_CONFIG_UINT128 )
8471   Объявляет — auto result = __uint128_t( lhs ) * __uint128_t( rhs );
8472   Возвращает { static_cast<std::uint64_t>( result >> 64 ), static_cast<std::uint64_t>( result ) }
8474   Ветка препроцессора — #elif defined( CATCH_CONFIG_MSVC_UMUL128 )
8475     Объявляет — std::uint64_t high;
8476     Объявляет — std::uint64_t low = _umul128( lhs, rhs, &high );
8477     Возвращает { high, low }
8478     Ветка препроцессора — #else
8479       Возвращает extendedMultPortable( lhs, rhs )
```

<a id="sym-1781369"></a>

## Catch::Detail::extendedMult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8485 · function

```
ExtendedMultResult<UInt> Catch::Detail::extendedMult(UInt lhs,UInt rhs)
```

AST · строки 8485–8497

```
8486 Операция — static_assert( std::is_unsigned<UInt>::value, "extendedMult can only handle unsigned integers" );
8488 Операция — static_assert( sizeof( UInt ) < sizeof( std::uint64_t ), "Generic extendedMult can only handle types smaller " "than uint64_t" );
8491 Операция — using WideType = DoubleWidthUnsignedType_t<UInt>;
8493 Объявляет — auto result = WideType( lhs ) * WideType( rhs );
8494 Возвращает { static_cast<UInt>( result >> ( CHAR_BIT * sizeof( UInt ) ) ), static_cast<UInt>( result & UInt( -1 ) ) }
```

<a id="sym-1781370"></a>

## Catch::Detail::Generator::min

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8506 · prototype

```
static_assert (==0&& Generator::max ()==static_cast<gresult_type> (-1),"Generator must be able to output all numbers in its result type (effectively it must be a random bit generator)") Catch::Detail::Generator::min()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781371"></a>

## Catch::Detail::Generator::min

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8526 · prototype

```
static_assert (==0&& Generator::max ()==static_cast<gresult_type> (-1),"Generator must be able to output all numbers in its result type (effectively it must be a random bit generator)") Catch::Detail::Generator::min()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781372"></a>

## Catch::Detail::transposeToNaturalOrder

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8553 · function

```
std::enable_if_t<std::is_signed<OriginalType>::value,UnsignedType> Catch::Detail::transposeToNaturalOrder(UnsignedType in)
```

AST · строки 8553–8566

```
8554 Операция — static_assert( sizeof( OriginalType ) == sizeof( UnsignedType ), "reordering requires the same sized types on both sides" );
8557 Операция — static_assert( std::is_unsigned<UnsignedType>::value, "Input type must be unsigned" );
8563 Объявляет — constexpr auto highest_bit = UnsignedType( 1 ) << ( sizeof( UnsignedType ) * CHAR_BIT - 1 );
8565 Возвращает static_cast<UnsignedType>( in ^ highest_bit )
```

<a id="sym-1781373"></a>

## Catch::Detail::transposeToNaturalOrder

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8574 · function

```
std::enable_if_t<std::is_unsigned<OriginalType>::value,UnsignedType> Catch::Detail::transposeToNaturalOrder(UnsignedType in)
```

AST · строки 8574–8581

```
8575 Операция — static_assert( sizeof( OriginalType ) == sizeof( UnsignedType ), "reordering requires the same sized types on both sides" );
8578 Операция — static_assert( std::is_unsigned<UnsignedType>::value, "Input type must be unsigned" );
8580 Возвращает in
```

<a id="sym-1781374"></a>

## Catch::uniform_integer_distribution::computeDistance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8624 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::computeDistance(IntegerType a,IntegerType b)
```

AST · строки 8624–8628

```
8627 Возвращает transposeTo(b) - transposeTo(a) + 1
```

<a id="sym-1781375"></a>

## Catch::uniform_integer_distribution::computeRejectionThreshold

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8630 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::computeRejectionThreshold(UnsignedIntegerType ab_distance)
```

AST · строки 8630–8635

```
8633 Если ( ab_distance == 0 )
8633   Возвращает 0
8634 Возвращает ( ~ab_distance + 1 ) % ab_distance
```

<a id="sym-1781376"></a>

## Catch::uniform_integer_distribution::transposeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8637 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::transposeTo(IntegerType in)
```

AST · строки 8637–8640

```
8638 Возвращает Detail::transposeToNaturalOrder<IntegerType>( static_cast<UnsignedIntegerType>( in ) )
```

<a id="sym-1781377"></a>

## Catch::uniform_integer_distribution::transposeBack

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8641 · function

```
IntegerType Catch::uniform_integer_distribution::transposeBack(UnsignedIntegerType in)
```

AST · строки 8641–8644

```
8642 Возвращает static_cast<IntegerType>( Detail::transposeToNaturalOrder<IntegerType>(in) )
```

<a id="sym-1781378"></a>

## Catch::uniform_integer_distribution::uniform_integer_distribution

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8649 · function

```
Catch::uniform_integer_distribution::uniform_integer_distribution(IntegerType a,IntegerType b)
```

AST · строки 8649–8654

```
8649 Инициализирует — : m_a( transposeTo(a) ), m_ab_distance( computeDistance(a, b) ), m_rejection_threshold( computeRejectionThreshold(m_ab_distance) )
8653 Вызывает assert( a <= b )
```

<a id="sym-1781379"></a>

## Catch::uniform_integer_distribution::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8657 · function

```
result_type Catch::uniform_integer_distribution::operator ()(Generator & g)
```

AST · строки 8657–8673

```
8659 Если ( m_ab_distance == 0 )
8660   Возвращает transposeBack( Detail::fillBitsFrom<UnsignedIntegerType>( g ) )
8663 Объявляет — auto random_number = Detail::fillBitsFrom<UnsignedIntegerType>( g );
8664 Объявляет — auto emul = Detail::extendedMult( random_number, m_ab_distance );
8667 Цикл с условием — while (emul.lower < m_rejection_threshold)
8668   Записывает в random_number значение Detail::fillBitsFrom<UnsignedIntegerType>( g )
8669   Записывает в emul значение Detail::extendedMult( random_number, m_ab_distance )
8672 Возвращает transposeBack(m_a + emul.upper)
```

<a id="sym-1781380"></a>

## Catch::uniform_integer_distribution::a

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8675 · function

```
result_type Catch::uniform_integer_distribution::a() const
```

Возвращает результат transposeBack с аргументами m_a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8675–8675

```
8675 Возвращает transposeBack(m_a)
```

<a id="sym-1781381"></a>

## Catch::uniform_integer_distribution::b

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8676 · function

```
result_type Catch::uniform_integer_distribution::b() const
```

Возвращает результат transposeBack с аргументами m_ab_distance + m_a - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8676–8676

```
8676 Возвращает transposeBack(m_ab_distance + m_a - 1)
```

<a id="sym-1781382"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8701 · prototype

```
bool Catch::isnan(float f)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779930)

<a id="sym-1781383"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8702 · prototype

```
bool Catch::isnan(double d)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779931)

<a id="sym-1781384"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8704 · prototype

```
float Catch::nextafter(float x,float y)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779932) · [вариант 2](symbols-1780.md#sym-1779934) · [вариант 3](symbols-1784.md#sym-1783719) · [вариант 4](symbols-1784.md#sym-1783721)

<a id="sym-1781385"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8705 · prototype

```
double Catch::nextafter(double x,double y)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779933) · [вариант 2](symbols-1780.md#sym-1779935) · [вариант 3](symbols-1784.md#sym-1783720) · [вариант 4](symbols-1784.md#sym-1783722)

<a id="sym-1781386"></a>

## Catch::Detail::gamma

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8726 · function

```
FloatType Catch::Detail::gamma(FloatType a,FloatType b)
```

AST · строки 8726–8737

```
8727 Операция — static_assert( std::is_floating_point<FloatType>::value, "gamma returns the largest ULP magnitude within " "floating point range [a, b]. This only makes sense " "for floating point types" );
8731 Вызывает assert( a <= b )
8733 Объявляет — const auto gamma_up = Catch::nextafter( a, std::numeric_limits<FloatType>::infinity() ) - a;
8734 Объявляет — const auto gamma_down = b - Catch::nextafter( b, -std::numeric_limits<FloatType>::infinity() );
8736 Возвращает gamma_up < gamma_down ? gamma_down : gamma_up
```

<a id="sym-1781387"></a>

## Catch::Detail::count_equidistant_floats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8768 · function

```
DistanceType<FloatType> Catch::Detail::count_equidistant_floats(FloatType a,FloatType b,FloatType distance)
```

AST · строки 8768–8782

```
8769 Вызывает assert( a <= b )
8772 Объявляет — const auto ag = a / distance;
8773 Объявляет — const auto bg = b / distance;
8775 Объявляет — const auto s = bg - ag;
8776 Объявляет — const auto err = ( std::fabs( a ) <= std::fabs( b ) ) ? -ag - ( s - bg ) : bg - ( s + ag );
8779 Объявляет — const auto ceil_s = static_cast<DistanceType<FloatType>>( std::ceil( s ) );
8781 Возвращает ( ceil_s != s ) ? ceil_s : ceil_s + ( err > 0 )
```

<a id="sym-1781388"></a>

## Catch::Detail::calculate_max_steps_in_one_go

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8807 · function

```
std::uint64_t Catch::Detail::calculate_max_steps_in_one_go(double gamma)
```

AST · строки 8807–8810

```
8808 Если ( gamma == 1.99584030953472e+292 )
8808   Возвращает 9007199254740991
8809 Возвращает static_cast<std::uint64_t>( -1 )
```

<a id="sym-1781389"></a>

## Catch::Detail::calculate_max_steps_in_one_go

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8811 · function

```
std::uint32_t Catch::Detail::calculate_max_steps_in_one_go(float gamma)
```

AST · строки 8811–8814

```
8812 Если ( gamma == 2.028241e+31f )
8812   Возвращает 16777215
8813 Возвращает static_cast<std::uint32_t>( -1 )
```

<a id="sym-1781390"></a>

## Catch::uniform_floating_point_distribution::uniform_floating_point_distribution

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8869 · function

```
Catch::uniform_floating_point_distribution::uniform_floating_point_distribution(FloatType a,FloatType b)
```

AST · строки 8869–8879

```
8869 Инициализирует — : m_a( a ), m_b( b ), m_ulp_magnitude( Detail::gamma( m_a, m_b ) ), m_floats_in_range( Detail::count_equidistant_floats( m_a, m_b, m_ulp_magnitude ) ), m_int_dist(0, m_floats_in_range), m_max_steps_in_one_go( Detail::calculate_max_steps_in_one_go(m_ulp_magnitude)), m_a_has_leq_magnitude(std::fabs(m_a) <= std::fabs(m_b))
8878 Вызывает assert( a <= b )
```

<a id="sym-1781391"></a>

## Catch::uniform_floating_point_distribution::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8882 · function

```
result_type Catch::uniform_floating_point_distribution::operator ()(Generator & g)
```

AST · строки 8882–8901

```
8883 Объявляет — WidthType steps = m_int_dist( g );
8884 Если ( m_a_has_leq_magnitude )
8885   Если ( steps == m_floats_in_range )
8885     Возвращает m_a
8886   Объявляет — auto b = m_b;
8887   Цикл с условием — while (steps > m_max_steps_in_one_go)
8888     Обновляет b операцией -= с m_max_steps_in_one_go * m_ulp_magnitude
8889     Обновляет steps операцией -= с m_max_steps_in_one_go
8891   Возвращает b - steps * m_ulp_magnitude
8892 Иначе
8893   Если ( steps == m_floats_in_range )
8893     Возвращает m_b
8894   Объявляет — auto a = m_a;
8895   Цикл с условием — while (steps > m_max_steps_in_one_go)
8896     Обновляет a операцией += с m_max_steps_in_one_go * m_ulp_magnitude
8897     Обновляет steps операцией -= с m_max_steps_in_one_go
8899   Возвращает a + steps * m_ulp_magnitude
```

<a id="sym-1781392"></a>

## Catch::uniform_floating_point_distribution::a

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8903 · function

```
result_type Catch::uniform_floating_point_distribution::a() const
```

AST · строки 8903–8903

```
8903 Возвращает m_a
```

<a id="sym-1781393"></a>

## Catch::uniform_floating_point_distribution::b

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8904 · function

```
result_type Catch::uniform_floating_point_distribution::b() const
```

AST · строки 8904–8904

```
8904 Возвращает m_b
```

<a id="sym-1781394"></a>

## Catch::Generators::Detail::getSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8917 · prototype

```
std::uint32_t Catch::Generators::Detail::getSeed()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779668)

Комментарий исходника

```
Returns a suitable seed for a random floating generator based off
the primary internal rng. It does so by taking current value from
the rng and returning it as the seed.
```

<a id="sym-1781395"></a>

## Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8926 · function

```
Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator(Float a,Float b,std::uint32_t seed)
```

AST · строки 8926–8930

```
8926 Инициализирует — : m_rng(seed), m_dist(a, b)
8929 Вызывает static_cast<void>(next())
```

<a id="sym-1781396"></a>

## Catch::Generators::RandomFloatingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8932 · function

```
Float const & Catch::Generators::RandomFloatingGenerator::get() const
```

Границы Ctags · строки 8932–8934

```
8933 Возвращает m_current_number
```

<a id="sym-1781397"></a>

## Catch::Generators::RandomFloatingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8935 · function

```
bool Catch::Generators::RandomFloatingGenerator::next()
```

AST · строки 8935–8938

```
8936 Записывает в m_current_number значение m_dist(m_rng)
8937 Возвращает true
```

<a id="sym-1781398"></a>

## Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8950 · prototype

```
Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator(long double a,long double b,std::uint32_t seed)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779670)

<a id="sym-1781399"></a>

## Catch::Generators::RandomFloatingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8952 · function

```
long double const & Catch::Generators::RandomFloatingGenerator::get() const
```

Границы Ctags · строки 8952–8952

```
8952 Возвращает m_current_number
```

<a id="sym-1781400"></a>

## Catch::Generators::RandomFloatingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8953 · prototype

```
bool Catch::Generators::RandomFloatingGenerator::next()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779672)

<a id="sym-1781401"></a>

## Catch::Generators::RandomIntegerGenerator::RandomIntegerGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8964 · function

```
Catch::Generators::RandomIntegerGenerator::RandomIntegerGenerator(Integer a,Integer b,std::uint32_t seed)
```

AST · строки 8964–8968

```
8964 Инициализирует — : m_rng(seed), m_dist(a, b)
8967 Вызывает static_cast<void>(next())
```

<a id="sym-1781402"></a>

## Catch::Generators::RandomIntegerGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8970 · function

```
Integer const & Catch::Generators::RandomIntegerGenerator::get() const
```

Границы Ctags · строки 8970–8972

```
8971 Возвращает m_current_number
```

<a id="sym-1781403"></a>

## Catch::Generators::RandomIntegerGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8973 · function

```
bool Catch::Generators::RandomIntegerGenerator::next()
```

AST · строки 8973–8976

```
8974 Записывает в m_current_number значение m_dist(m_rng)
8975 Возвращает true
```

<a id="sym-1781404"></a>

## Catch::Generators::random

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8981 · function

```
std::enable_if_t<std::is_integral<T>::value,GeneratorWrapper<T>> Catch::Generators::random(T a,T b)
```

AST · строки 8981–8985

```
8982 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<RandomIntegerGenerator<T>>(a, b, Detail::getSeed()) )
```

<a id="sym-1781405"></a>

## Catch::Generators::random

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 8990 · function

```
std::enable_if_t<std::is_floating_point<T>::value,GeneratorWrapper<T>> Catch::Generators::random(T a,T b)
```

AST · строки 8990–8994

```
8991 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<RandomFloatingGenerator<T>>(a, b, Detail::getSeed()) )
```

<a id="sym-1781406"></a>

## Catch::Generators::RangeGenerator::RangeGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9023 · function

```
Catch::Generators::RangeGenerator::RangeGenerator(T const & start,T const & end,T const & step)
```

AST · строки 9023–9032

```
9023 Инициализирует — : m_current(start), m_end(end), m_step(step), m_positive(m_step > T(0))
9029 Вызывает assert(m_current != m_end && "Range start and end cannot be equal")
9030 Вызывает assert(m_step != T(0) && "Step size cannot be zero")
9031 Вызывает assert(((m_positive && m_current <= m_end) || (!m_positive && m_current >= m_end)) && "Step moves away from end")
```

<a id="sym-1781407"></a>

## Catch::Generators::RangeGenerator::RangeGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9034 · function

```
Catch::Generators::RangeGenerator::RangeGenerator(T const & start,T const & end)
```

AST · строки 9034–9036

```
9034 Инициализирует — : RangeGenerator(start, end, (start < end) ? T(1) : T(-1))
9036 Пустое тело функции.
```

<a id="sym-1781408"></a>

## Catch::Generators::RangeGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9038 · function

```
T const & Catch::Generators::RangeGenerator::get() const
```

Границы Ctags · строки 9038–9040

```
9039 Возвращает m_current
```

<a id="sym-1781409"></a>

## Catch::Generators::RangeGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9042 · function

```
bool Catch::Generators::RangeGenerator::next()
```

AST · строки 9042–9045

```
9043 Обновляет m_current операцией += с m_step
9044 Возвращает (m_positive) ? (m_current < m_end) : (m_current > m_end)
```

<a id="sym-1781410"></a>

## Catch::Generators::range

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9049 · function

```
GeneratorWrapper<T> Catch::Generators::range(T const & start,T const & end,T const & step)
```

AST · строки 9049–9052

```
9050 Операция — static_assert(std::is_arithmetic<T>::value && !std::is_same<T, bool>::value, "Type must be numeric");
9051 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RangeGenerator<T>>(start, end, step))
```

<a id="sym-1781411"></a>

## Catch::Generators::range

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9055 · function

```
GeneratorWrapper<T> Catch::Generators::range(T const & start,T const & end)
```

AST · строки 9055–9058

```
9056 Операция — static_assert(std::is_integral<T>::value && !std::is_same<T, bool>::value, "Type must be an integer");
9057 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RangeGenerator<T>>(start, end))
```

<a id="sym-1781412"></a>

## Catch::Generators::IteratorGenerator::IteratorGenerator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9071 · function

```
Catch::Generators::IteratorGenerator::IteratorGenerator(InputIterator first,InputSentinel last)
```

AST · строки 9071–9075

```
9071 Инициализирует — :m_elems(first, last)
9072 Если (m_elems.empty())
9073   Вызывает Detail::throw_generator_exception("IteratorGenerator received no valid values")
```

<a id="sym-1781413"></a>

## Catch::Generators::IteratorGenerator::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9077 · function

```
T const & Catch::Generators::IteratorGenerator::get() const
```

Возвращает результат индексирования m_elems значением m_current. Проверка допустимости индекса внутри оператора [] зависит от типа m_elems.

Границы Ctags · строки 9077–9079

```
9078 Возвращает m_elems[m_current]
```

<a id="sym-1781414"></a>

## Catch::Generators::IteratorGenerator::next

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9081 · function

```
bool Catch::Generators::IteratorGenerator::next()
```

AST · строки 9081–9084

```
9082 Операция — ++m_current
9083 Возвращает m_current != m_elems.size()
```

<a id="sym-1781415"></a>

## Catch::Generators::from_range

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9090 · function

```
GeneratorWrapper<ResultType> Catch::Generators::from_range(InputIterator from,InputSentinel to)
```

AST · строки 9090–9092

```
9091 Возвращает GeneratorWrapper<ResultType>(Catch::Detail::make_unique<IteratorGenerator<ResultType>>(from, to))
```

<a id="sym-1781416"></a>

## Catch::Generators::from_range

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9095 · function

```
auto Catch::Generators::from_range(Container const & cnt)
```

AST · строки 9095–9099

```
9096 Объявляет — using std::begin;
9097 Объявляет — using std::end;
9098 Возвращает from_range( begin( cnt ), end( cnt ) )
```

<a id="sym-1781417"></a>

## Catch::ReporterConfig::ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9150 · prototype

```
Catch::ReporterConfig::ReporterConfig(IConfig const * _fullConfig,Detail::unique_ptr<IStream> _stream,ColourMode colourMode,std::map<std::string,std::string> customOptions)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779682)

<a id="sym-1781418"></a>

## Catch::ReporterConfig::ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9155 · prototype

```
Catch::ReporterConfig::ReporterConfig(ReporterConfig &&)
```

Явное объявление · строки 9155–9155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781419"></a>

## Catch::ReporterConfig::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9156 · prototype

```
ReporterConfig & Catch::ReporterConfig::operator =(ReporterConfig &&)
```

Явное объявление · строки 9156–9156

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781420"></a>

## Catch::ReporterConfig::~ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9157 · prototype

```
Catch::ReporterConfig::~ReporterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781421"></a>

## Catch::ReporterConfig::takeStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9159 · prototype

```
Detail::unique_ptr<IStream> Catch::ReporterConfig::takeStream()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779683)

<a id="sym-1781422"></a>

## Catch::ReporterConfig::fullConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9160 · prototype

```
IConfig const * Catch::ReporterConfig::fullConfig() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779684)

<a id="sym-1781423"></a>

## Catch::ReporterConfig::colourMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9161 · prototype

```
ColourMode Catch::ReporterConfig::colourMode() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779685)

<a id="sym-1781424"></a>

## Catch::ReporterConfig::customOptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9162 · prototype

```
std::map<std::string,std::string> const & Catch::ReporterConfig::customOptions() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779686)

<a id="sym-1781425"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9172 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionResult const & _assertionResult,std::vector<MessageInfo> const & _infoMessages,Totals const & _totals)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779688)

<a id="sym-1781426"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9176 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionStats const &)
```

Явное объявление · строки 9176–9176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781427"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9177 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionStats &&)
```

Явное объявление · строки 9177–9177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781428"></a>

## Catch::AssertionStats::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9178 · prototype

```
AssertionStats & Catch::AssertionStats::operator =(AssertionStats const &)
```

Явное объявление · строки 9178–9178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781429"></a>

## Catch::AssertionStats::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9179 · prototype

```
AssertionStats & Catch::AssertionStats::operator =(AssertionStats &&)
```

Явное объявление · строки 9179–9179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781430"></a>

## Catch::SectionStats::SectionStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9187 · prototype

```
Catch::SectionStats::SectionStats(SectionInfo && _sectionInfo,Counts const & _assertions,double _durationInSeconds,bool _missingAssertions)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779689)

<a id="sym-1781431"></a>

## Catch::TestCaseStats::TestCaseStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9199 · prototype

```
Catch::TestCaseStats::TestCaseStats(TestCaseInfo const & _testInfo,Totals const & _totals,std::string && _stdOut,std::string && _stdErr,bool _aborting)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779690)

<a id="sym-1781432"></a>

## Catch::TestRunStats::TestRunStats

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9213 · prototype

```
Catch::TestRunStats::TestRunStats(TestRunInfo const & _runInfo,Totals const & _totals,bool _aborting)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779691)

<a id="sym-1781433"></a>

## Catch::IEventListener::IEventListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9259 · function

```
Catch::IEventListener::IEventListener(IConfig const * config)
```

AST · строки 9259–9259

```
9259 Инициализирует — : m_config( config )
9259 Пустое тело функции.
```

<a id="sym-1781434"></a>

## Catch::IEventListener::~IEventListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9261 · prototype

```
Catch::IEventListener::~IEventListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781435"></a>

## Catch::IEventListener::getPreferences

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9266 · function

```
ReporterPreferences const & Catch::IEventListener::getPreferences() const
```

Границы Ctags · строки 9266–9268

```
9267 Возвращает m_preferences
```

<a id="sym-1781436"></a>

## Catch::IEventListener::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9271 · prototype

```
void Catch::IEventListener::noMatchingTestCases(StringRef unmatchedSpec)
```

Явное объявление · строки 9271–9271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781437"></a>

## Catch::IEventListener::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9273 · prototype

```
void Catch::IEventListener::reportInvalidTestSpec(StringRef invalidArgument)
```

Явное объявление · строки 9273–9273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781438"></a>

## Catch::IEventListener::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9280 · prototype

```
void Catch::IEventListener::testRunStarting(TestRunInfo const & testRunInfo)
```

Явное объявление · строки 9280–9280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781439"></a>

## Catch::IEventListener::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9283 · prototype

```
void Catch::IEventListener::testCaseStarting(TestCaseInfo const & testInfo)
```

Явное объявление · строки 9283–9283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781440"></a>

## Catch::IEventListener::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9285 · prototype

```
void Catch::IEventListener::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

Явное объявление · строки 9285–9285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781441"></a>

## Catch::IEventListener::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9287 · prototype

```
void Catch::IEventListener::sectionStarting(SectionInfo const & sectionInfo)
```

Явное объявление · строки 9287–9287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781442"></a>

## Catch::IEventListener::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9290 · prototype

```
void Catch::IEventListener::benchmarkPreparing(StringRef benchmarkName)
```

Явное объявление · строки 9290–9290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781443"></a>

## Catch::IEventListener::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9292 · prototype

```
void Catch::IEventListener::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

Явное объявление · строки 9292–9292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781444"></a>

## Catch::IEventListener::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9294 · prototype

```
void Catch::IEventListener::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

Явное объявление · строки 9294–9294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781445"></a>

## Catch::IEventListener::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9296 · prototype

```
void Catch::IEventListener::benchmarkFailed(StringRef benchmarkName)
```

Явное объявление · строки 9296–9296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781446"></a>

## Catch::IEventListener::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9299 · prototype

```
void Catch::IEventListener::assertionStarting(AssertionInfo const & assertionInfo)
```

Явное объявление · строки 9299–9299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781447"></a>

## Catch::IEventListener::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9302 · prototype

```
void Catch::IEventListener::assertionEnded(AssertionStats const & assertionStats)
```

Явное объявление · строки 9302–9302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781448"></a>

## Catch::IEventListener::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9305 · prototype

```
void Catch::IEventListener::sectionEnded(SectionStats const & sectionStats)
```

Явное объявление · строки 9305–9305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781449"></a>

## Catch::IEventListener::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9307 · prototype

```
void Catch::IEventListener::testCasePartialEnded(TestCaseStats const & testCaseStats,uint64_t partNumber)
```

Явное объявление · строки 9307–9307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781450"></a>

## Catch::IEventListener::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9309 · prototype

```
void Catch::IEventListener::testCaseEnded(TestCaseStats const & testCaseStats)
```

Явное объявление · строки 9309–9309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781451"></a>

## Catch::IEventListener::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9315 · prototype

```
void Catch::IEventListener::testRunEnded(TestRunStats const & testRunStats)
```

Явное объявление · строки 9315–9315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781452"></a>

## Catch::IEventListener::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9323 · prototype

```
void Catch::IEventListener::skipTest(TestCaseInfo const & testInfo)
```

Явное объявление · строки 9323–9323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781453"></a>

## Catch::IEventListener::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9326 · prototype

```
void Catch::IEventListener::fatalErrorEncountered(StringRef error)
```

Явное объявление · строки 9326–9326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781454"></a>

## Catch::IEventListener::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9329 · prototype

```
void Catch::IEventListener::listReporters(std::vector<ReporterDescription> const & descriptions)
```

Явное объявление · строки 9329–9329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781455"></a>

## Catch::IEventListener::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9331 · prototype

```
void Catch::IEventListener::listListeners(std::vector<ListenerDescription> const & descriptions)
```

Явное объявление · строки 9331–9331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781456"></a>

## Catch::IEventListener::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9333 · prototype

```
void Catch::IEventListener::listTests(std::vector<TestCaseHandle> const & tests)
```

Явное объявление · строки 9333–9333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781457"></a>

## Catch::IEventListener::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9335 · prototype

```
void Catch::IEventListener::listTags(std::vector<TagInfo> const & tags)
```

Явное объявление · строки 9335–9335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781458"></a>

## Catch::IReporterFactory::~IReporterFactory

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9360 · prototype

```
Catch::IReporterFactory::~IReporterFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781459"></a>

## Catch::IReporterFactory::create

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9363 · prototype

```
IEventListenerPtr Catch::IReporterFactory::create(ReporterConfig && config) const
```

Явное объявление · строки 9363–9363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781460"></a>

## Catch::IReporterFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9364 · prototype

```
std::string Catch::IReporterFactory::getDescription() const
```

Явное объявление · строки 9364–9364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781461"></a>

## Catch::EventListenerFactory::~EventListenerFactory

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9370 · prototype

```
Catch::EventListenerFactory::~EventListenerFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781462"></a>

## Catch::EventListenerFactory::create

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9371 · prototype

```
IEventListenerPtr Catch::EventListenerFactory::create(IConfig const * config) const
```

Явное объявление · строки 9371–9371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781463"></a>

## Catch::EventListenerFactory::getName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9373 · prototype

```
StringRef Catch::EventListenerFactory::getName() const
```

Явное объявление · строки 9373–9373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781464"></a>

## Catch::EventListenerFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9375 · prototype

```
std::string Catch::EventListenerFactory::getDescription() const
```

Явное объявление · строки 9375–9375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781465"></a>

## Catch::IRunCapture::getCurrentTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9391 · prototype

```
const TestCaseInfo * Catch::IRunCapture::getCurrentTest() const
```

Явное объявление · строки 9391–9391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781466"></a>

## Catch::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9394 · prototype

```
IRunCapture & Catch::getRunCapture()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780018)

<a id="sym-1781467"></a>

## Catch::ITagAliasRegistry::~ITagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9411 · prototype

```
Catch::ITagAliasRegistry::~ITagAliasRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781468"></a>

## Catch::ITagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9413 · prototype

```
TagAlias const * Catch::ITagAliasRegistry::find(std::string const & alias) const
```

Явное объявление · строки 9413–9413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781469"></a>

## Catch::ITagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9414 · prototype

```
std::string Catch::ITagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

Явное объявление · строки 9414–9414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781470"></a>

## Catch::ITagAliasRegistry::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9416 · prototype

```
ITagAliasRegistry const & Catch::ITagAliasRegistry::get()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780062)

<a id="sym-1781471"></a>

## Catch::ITestCaseRegistry::~ITestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9438 · prototype

```
Catch::ITestCaseRegistry::~ITestCaseRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781472"></a>

## Catch::ITestCaseRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9440 · prototype

```
std::vector<TestCaseInfo * > const & Catch::ITestCaseRegistry::getAllInfos() const
```

Явное объявление · строки 9440–9440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781473"></a>

## Catch::ITestCaseRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9441 · prototype

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::ITestCaseRegistry::getAllGroups() const
```

Явное объявление · строки 9441–9441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781474"></a>

## Catch::ITestCaseRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9442 · prototype

```
std::vector<TestCaseHandle> const & Catch::ITestCaseRegistry::getAllTests() const
```

Явное объявление · строки 9442–9442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781475"></a>

## Catch::ITestCaseRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9443 · prototype

```
std::vector<TestCaseHandle> const & Catch::ITestCaseRegistry::getAllTestsSorted(IConfig const & config) const
```

Явное объявление · строки 9443–9443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781476"></a>

## Catch::ColourImpl::ColourImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9576 · function

```
Catch::ColourImpl::ColourImpl(IStream * stream)
```

AST · строки 9576–9576

```
9576 Инициализирует — : m_stream( stream )
9576 Пустое тело функции.
```

<a id="sym-1781477"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9587 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(Colour::Code code,ColourImpl const * colour)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779765)

Комментарий исходника

```
! Does **not** engage the guard/start the colour
```

<a id="sym-1781478"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9590 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(ColourGuard const & rhs)
```

Явное объявление · строки 9590–9590

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781479"></a>

## Catch::ColourImpl::ColourGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9591 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::operator =(ColourGuard const & rhs)
```

Явное объявление · строки 9591–9591

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781480"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9593 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(ColourGuard && rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779766)

<a id="sym-1781481"></a>

## Catch::ColourImpl::ColourGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9594 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::operator =(ColourGuard && rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779767)

<a id="sym-1781482"></a>

## Catch::ColourImpl::ColourGuard::~ColourGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9597 · prototype

```
Catch::ColourImpl::ColourGuard::~ColourGuard()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779768)

Комментарий исходника

```
! Removes colour _if_ the guard was engaged
```

<a id="sym-1781483"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9604 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779769)

Комментарий исходника

```
Explicitly engages colour for given stream.

The API based on operator<< should be preferred.
```

<a id="sym-1781484"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9610 · prototype

```
ColourGuard && Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779770)

Комментарий исходника

```
Explicitly engages colour for given stream.

The API based on operator<< should be preferred.
```

<a id="sym-1781485"></a>

## Catch::ColourImpl::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9614 · function

```
std::ostream & Catch::ColourImpl::operator <<(std::ostream & lhs,ColourGuard & guard)
```

Границы Ctags · строки 9614–9618

```
9616 Вызывает guard.engageImpl( lhs )
9617 Возвращает lhs
```

<a id="sym-1781486"></a>

## Catch::ColourImpl::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9620 · function

```
std::ostream & Catch::ColourImpl::operator <<(std::ostream & lhs,ColourGuard && guard)
```

Границы Ctags · строки 9620–9624

```
9622 Вызывает guard.engageImpl( lhs )
9623 Возвращает lhs
```

<a id="sym-1781487"></a>

## Catch::ColourImpl::ColourGuard::engageImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9626 · prototype

```
void Catch::ColourImpl::ColourGuard::engageImpl(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779764)

<a id="sym-1781488"></a>

## Catch::ColourImpl::~ColourImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9630 · prototype

```
Catch::ColourImpl::~ColourImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781489"></a>

## Catch::ColourImpl::guardColour

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9637 · prototype

```
ColourGuard Catch::ColourImpl::guardColour(Colour::Code colourCode)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779763)

Комментарий исходника

```
Creates a guard object for given colour and this colour impl

**Important:**
the guard starts disengaged, and has to be engaged explicitly.
```

<a id="sym-1781490"></a>

## Catch::ColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9640 · prototype

```
void Catch::ColourImpl::use(Colour::Code colourCode) const
```

Явное объявление · строки 9640–9640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781491"></a>

## Catch::makeColourImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9644 · prototype

```
Detail::unique_ptr<ColourImpl> Catch::makeColourImpl(ColourMode colourSelection,IStream * stream)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779781)

Комментарий исходника

```
! Provides ColourImpl based on global config and target compilation platform
```

<a id="sym-1781492"></a>

## Catch::isColourImplAvailable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9648 · prototype

```
bool Catch::isColourImplAvailable(ColourMode colourSelection)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779782)

Комментарий исходника

```
! Checks if specific colour impl has been compiled into the binary
```

<a id="sym-1781493"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9701 · function

```
decltype(cont.empty ()) Catch::Detail::empty(Container const & cont)
```

Возвращает результат cont.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9701–9703

```
9702 Возвращает cont.empty()
```

<a id="sym-1781494"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9705 · function

```
bool Catch::Detail::empty(const T (&)[N])
```

AST · строки 9705–9710

```
9708 Операция — (void)N
9709 Возвращает false
```

<a id="sym-1781495"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9712 · function

```
bool Catch::Detail::empty(std::initializer_list<T> list)
```

AST · строки 9712–9714

```
9713 Возвращает list.size() > 0
```

<a id="sym-1781496"></a>

## Catch::Detail::size

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9718 · function

```
decltype(cont.size ()) Catch::Detail::size(Container const & cont)
```

Возвращает результат cont.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9718–9720

```
9719 Возвращает cont.size()
```

<a id="sym-1781497"></a>

## Catch::Detail::size

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9722 · function

```
std::size_t Catch::Detail::size(const T (&)[N])
```

AST · строки 9722–9724

```
9723 Возвращает N
```

<a id="sym-1781498"></a>

## Catch::writeToDebugConsole

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9741 · prototype

```
void Catch::writeToDebugConsole(std::string const & text)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779785) · [вариант 2](symbols-1780.md#sym-1779786) · [вариант 3](symbols-1780.md#sym-1779787) · [вариант 4](symbols-1784.md#sym-1783419) · [вариант 5](symbols-1784.md#sym-1783420) · [вариант 6](symbols-1784.md#sym-1783421)

<a id="sym-1781499"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9752 · prototype

```
bool Catch::isDebuggerActive()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779788) · [вариант 2](symbols-1780.md#sym-1779789) · [вариант 3](symbols-1780.md#sym-1779791) · [вариант 4](symbols-1780.md#sym-1779793) · [вариант 5](symbols-1780.md#sym-1779794) · [вариант 6](symbols-1784.md#sym-1783423) · [вариант 7](symbols-1784.md#sym-1783424) · [вариант 8](symbols-1784.md#sym-1783426) · [вариант 9](symbols-1784.md#sym-1783428) · [вариант 10](symbols-1784.md#sym-1783429)

<a id="sym-1781500"></a>

## DebugBreak

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9802 · prototype

```
void __stdcall DebugBreak()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781501"></a>

## Catch::throw_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9829 · function

```
void Catch::throw_exception(Ex const & e)
```

AST · строки 9829–9831

```
9830 Выбрасывает исключение — throw e;
```

<a id="sym-1781502"></a>

## Catch::throw_logic_error

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9838 · prototype

```
void Catch::throw_logic_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779798)

<a id="sym-1781503"></a>

## Catch::throw_domain_error

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9840 · prototype

```
void Catch::throw_domain_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779799)

<a id="sym-1781504"></a>

## Catch::throw_runtime_error

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9842 · prototype

```
void Catch::throw_runtime_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779800)

<a id="sym-1781505"></a>

## Catch::Detail::makeEnumInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9875 · prototype

```
Catch::Detail::unique_ptr<EnumInfo> Catch::Detail::makeEnumInfo(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779806)

<a id="sym-1781506"></a>

## Catch::Detail::EnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9881 · prototype

```
EnumInfo const & Catch::Detail::EnumValuesRegistry::registerEnum(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779807)

<a id="sym-1781507"></a>

## Catch::Detail::parseEnums

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9884 · prototype

```
std::vector<StringRef> Catch::Detail::parseEnums(StringRef enums)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779803)

<a id="sym-1781508"></a>

## Catch::ErrnoGuard::ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9904 · prototype

```
Catch::ErrnoGuard::ErrnoGuard()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779808)

<a id="sym-1781509"></a>

## Catch::ErrnoGuard::~ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9905 · prototype

```
Catch::ErrnoGuard::~ErrnoGuard()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779809)

<a id="sym-1781510"></a>

## Catch::ExceptionTranslatorRegistry::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9926 · prototype

```
void Catch::ExceptionTranslatorRegistry::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779812)

<a id="sym-1781511"></a>

## Catch::ExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9927 · prototype

```
std::string Catch::ExceptionTranslatorRegistry::translateActiveException() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779813) · [вариант 2](symbols-1780.md#sym-1779814) · [вариант 3](symbols-1784.md#sym-1783486) · [вариант 4](symbols-1784.md#sym-1783487)

<a id="sym-1781512"></a>

## Catch::FatalConditionHandler::engage_platform

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9960 · prototype

```
void Catch::FatalConditionHandler::engage_platform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779815) · [вариант 2](symbols-1780.md#sym-1779823) · [вариант 3](symbols-1780.md#sym-1779829) · [вариант 4](symbols-1784.md#sym-1783490) · [вариант 5](symbols-1784.md#sym-1783498) · [вариант 6](symbols-1784.md#sym-1783504)

Комментарий исходника

```
Install/disengage implementation for specific platform.
Should be if-defed to work on current platform, can assume
engage-disengage 1:1 pairing.
```

<a id="sym-1781513"></a>

## Catch::FatalConditionHandler::disengage_platform

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9961 · prototype

```
void Catch::FatalConditionHandler::disengage_platform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779816) · [вариант 2](symbols-1780.md#sym-1779824) · [вариант 3](symbols-1780.md#sym-1779830) · [вариант 4](symbols-1784.md#sym-1783491) · [вариант 5](symbols-1784.md#sym-1783499) · [вариант 6](symbols-1784.md#sym-1783505)

Употребления имени в той же области · [строка 9976](symbols-1782.md#sym-1781517) · [строка 47](symbols-1784.md#sym-1783511)

<a id="sym-1781514"></a>

## Catch::FatalConditionHandler::FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9964 · prototype

```
Catch::FatalConditionHandler::FatalConditionHandler()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779821) · [вариант 2](symbols-1780.md#sym-1779827) · [вариант 3](symbols-1784.md#sym-1783496) · [вариант 4](symbols-1784.md#sym-1783502)

Комментарий исходника

```
Should also have platform-specific implementations as needed
```

<a id="sym-1781515"></a>

## Catch::FatalConditionHandler::~FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9965 · prototype

```
Catch::FatalConditionHandler::~FatalConditionHandler()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779828)

<a id="sym-1781516"></a>

## Catch::FatalConditionHandler::engage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9967 · function

```
void Catch::FatalConditionHandler::engage()
```

AST · строки 9967–9971

```
9968 Вызывает assert(!m_started && "Handler cannot be installed twice.")
9969 Записывает в m_started значение true
9970 Вызывает engage_platform()
```

<a id="sym-1781517"></a>

## Catch::FatalConditionHandler::disengage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9973 · function

```
void Catch::FatalConditionHandler::disengage()
```

AST · строки 9973–9977

```
9974 Вызывает assert(m_started && "Handler cannot be uninstalled without being installed first")
9975 Записывает в m_started значение false
9976 Вызывает disengage_platform()
```

<a id="sym-1781518"></a>

## Catch::FatalConditionHandlerGuard::FatalConditionHandlerGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9984 · function

```
Catch::FatalConditionHandlerGuard::FatalConditionHandlerGuard(FatalConditionHandler * handler)
```

AST · строки 9984–9987

```
9984 Инициализирует — : m_handler(handler)
9986 Вызывает m_handler->engage()
```

<a id="sym-1781519"></a>

## Catch::FatalConditionHandlerGuard::~FatalConditionHandlerGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 9988 · function

```
Catch::FatalConditionHandlerGuard::~FatalConditionHandlerGuard()
```

Передаёт управление m_handler->disengage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9988–9990

```
9989 Вызывает m_handler->disengage()
```

<a id="sym-1781520"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10011 · prototype

```
uint32_t Catch::Detail::convertToBits(float f)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779831)

<a id="sym-1781521"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10012 · prototype

```
uint64_t Catch::Detail::convertToBits(double d)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779832)

<a id="sym-1781522"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10016 · prototype

```
bool Catch::Detail::directCompare(float lhs,float rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779833)

Комментарий исходника

```
Used when we know we want == comparison of two doubles
to centralize warning suppression
```

<a id="sym-1781523"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10017 · prototype

```
bool Catch::Detail::directCompare(double lhs,double rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779834)

<a id="sym-1781524"></a>

## Catch::ulpDistance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10049 · function

```
uint64_t Catch::ulpDistance(FP lhs,FP rhs)
```

AST · строки 10049–10088

```
10050 Вызывает assert( std::numeric_limits<FP>::is_iec559 && "ulpDistance assumes IEEE-754 format for floating point types" )
10052 Вызывает assert( !Catch::isnan( lhs ) && "Distance between NaN and number is not meaningful" )
10054 Вызывает assert( !Catch::isnan( rhs ) && "Distance between NaN and number is not meaningful" )
10059 Если ( lhs == rhs )
10059   Возвращает 0
10062 Объявляет — static constexpr FP positive_zero{};
10065 Если ( lhs == positive_zero )
10065   Записывает в lhs значение positive_zero
10066 Если ( rhs == positive_zero )
10066   Записывает в rhs значение positive_zero
10070 Если ( std::signbit( lhs ) != std::signbit( rhs ) )
10071   Возвращает ulpDistance( std::abs( lhs ), positive_zero ) + ulpDistance( std::abs( rhs ), positive_zero )
10078 Объявляет — uint64_t lc = Detail::convertToBits( lhs );
10079 Объявляет — uint64_t rc = Detail::convertToBits( rhs );
10083 Если ( lc < rc )
10084   Вызывает std::swap( lc, rc )
10087 Возвращает lc - rc
```

<a id="sym-1781525"></a>

## Catch::Detail::getEnv

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10107 · prototype

```
char const * Catch::Detail::getEnv(char const * varName)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779835)

Комментарий исходника

```
! Wrapper over `std::getenv` that compiles on UWP (and always returns nullptr there)
```

<a id="sym-1781526"></a>

## Catch::Detail::find_sentinel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10129 · function

```
ForwardIter Catch::Detail::find_sentinel(ForwardIter start,Sentinel sentinel,T const & value,Comparator cmp)
```

AST · строки 10129–10138

```
10133 Цикл с условием — while ( start != sentinel )
10134   Если ( cmp( *start, value ) )
10134     Выходит из ближайшего цикла или switch — break;
10135   Операция — ++start
10137 Возвращает start
```

<a id="sym-1781527"></a>

## Catch::Detail::count_sentinel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10145 · function

```
std::ptrdiff_t Catch::Detail::count_sentinel(ForwardIter start,Sentinel sentinel,T const & value,Comparator cmp)
```

AST · строки 10145–10155

```
10149 Объявляет — std::ptrdiff_t count = 0;
10150 Цикл с условием — while ( start != sentinel )
10151   Если ( cmp( *start, value ) )
10151     Операция — ++count
10152   Операция — ++start
10154 Возвращает count
```

<a id="sym-1781528"></a>

## Catch::Detail::sentinel_distance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10161 · function

```
std::enable_if_t<!std::is_same<ForwardIter,Sentinel>::value,std::ptrdiff_t> Catch::Detail::sentinel_distance(ForwardIter iter,const Sentinel sentinel)
```

AST · строки 10161–10168

```
10162 Объявляет — std::ptrdiff_t dist = 0;
10163 Цикл с условием — while ( iter != sentinel )
10164   Операция — ++iter
10165   Операция — ++dist
10167 Возвращает dist
```

<a id="sym-1781529"></a>

## Catch::Detail::sentinel_distance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10171 · function

```
std::ptrdiff_t Catch::Detail::sentinel_distance(ForwardIter first,ForwardIter last)
```

Возвращает результат std::distance с аргументами  first, last . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10171–10174

```
10173 Возвращает std::distance( first, last )
```

<a id="sym-1781530"></a>

## Catch::Detail::check_element_counts

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10181 · function

```
bool Catch::Detail::check_element_counts(ForwardIter1 first_1,const Sentinel1 end_1,ForwardIter2 first_2,const Sentinel2 end_2,Comparator cmp)
```

AST · строки 10181–10208

```
10186 Объявляет — auto cursor = first_1;
10187 Цикл с условием — while ( cursor != end_1 )
10188   Если ( find_sentinel( first_1, cursor, *cursor, cmp ) == cursor )
10191     Объявляет — const auto count_in_range_2 = count_sentinel( first_2, end_2, *cursor, cmp );
10195     Если ( count_in_range_2 == 0 )
10195       Возвращает false
10197     Объявляет — const auto count_in_range_1 = count_sentinel( cursor, end_1, *cursor, cmp );
10199     Если ( count_in_range_1 != count_in_range_2 )
10200       Возвращает false
10204   Операция — ++cursor
10207 Возвращает true
```

<a id="sym-1781531"></a>

## Catch::Detail::is_permutation

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10215 · function

```
bool Catch::Detail::is_permutation(ForwardIter1 first_1,const Sentinel1 end_1,ForwardIter2 first_2,const Sentinel2 end_2,Comparator cmp)
```

AST · строки 10215–10243

```
10223 Цикл с условием — while (first_1 != end_1 && first_2 != end_2 && cmp(*first_1, *first_2))
10224   Операция — ++first_1
10225   Операция — ++first_2
10229 Если (first_1 == end_1 || first_2 == end_2)
10230   Возвращает first_1 == end_1 && first_2 == end_2
10234 Объявляет — auto dist_1 = sentinel_distance( first_1, end_1 );
10235 Объявляет — auto dist_2 = sentinel_distance( first_2, end_2 );
10237 Если (dist_1 != dist_2)
10237   Возвращает false
10242 Возвращает check_element_counts( first_1, end_1, first_2, end_2, cmp )
```

<a id="sym-1781532"></a>

## Catch::IStream::~IStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10262 · prototype

```
Catch::IStream::~IStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781533"></a>

## Catch::IStream::stream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10263 · prototype

```
std::ostream & Catch::IStream::stream()
```

Явное объявление · строки 10263–10263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781534"></a>

## Catch::IStream::isConsole

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10275 · function

```
bool Catch::IStream::isConsole() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10275–10275

```
10275 Возвращает false
```

<a id="sym-1781535"></a>

## Catch::makeStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10289 · prototype

```
Detail::unique_ptr<IStream> Catch::makeStream(std::string const & filename)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779852)

Комментарий исходника

```
Creates a stream wrapper that writes to specific file.

Also recognizes 4 special filenames
* `-` for stdout
* `%stdout` for stdout
* `%stderr` for stderr
* `%debug` for platform specific debugging output

\throws if passed an unrecognized %-prefixed stream
```

<a id="sym-1781536"></a>

## Catch::JsonUtils::indent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10308 · prototype

```
void Catch::JsonUtils::indent(std::ostream & os,std::uint64_t level)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779855)

<a id="sym-1781537"></a>

## Catch::JsonUtils::appendCommaNewline

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10309 · prototype

```
void Catch::JsonUtils::appendCommaNewline(std::ostream & os,bool & should_comma,std::uint64_t level)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779856)

<a id="sym-1781538"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10316 · prototype

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779869)

<a id="sym-1781539"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10317 · prototype

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779870)

<a id="sym-1781540"></a>

## Catch::JsonValueWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10319 · prototype

```
JsonObjectWriter Catch::JsonValueWriter::writeObject()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779871)

<a id="sym-1781541"></a>

## Catch::JsonValueWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10320 · prototype

```
JsonArrayWriter Catch::JsonValueWriter::writeArray()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779872)

<a id="sym-1781542"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10323 · function

```
void Catch::JsonValueWriter::write(T const & value)
```

Передаёт управление writeImpl с аргументами  value, !std::is_arithmetic<T>::value . Сам вызов записан как отдельная инструкция.

AST · строки 10323–10325

```
10324 Вызывает writeImpl( value, !std::is_arithmetic<T>::value )
```

<a id="sym-1781543"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10326 · prototype

```
void Catch::JsonValueWriter::write(StringRef value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1781544"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10327 · prototype

```
void Catch::JsonValueWriter::write(bool value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779874)

<a id="sym-1781545"></a>

## Catch::JsonValueWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10330 · prototype

```
void Catch::JsonValueWriter::writeImpl(StringRef value,bool quote)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4837](symbols-1780.md#sym-1779873) · [строка 4841](symbols-1780.md#sym-1779874) · [строка 10324](symbols-1782.md#sym-1781542) · [строка 140](symbols-1784.md#sym-1783572)

<a id="sym-1781546"></a>

## Catch::JsonValueWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10339 · function

```
void Catch::JsonValueWriter::writeImpl(T const & value,bool quote_value)
```

AST · строки 10339–10342

```
10340 Операция — m_sstream << value
10341 Вызывает writeImpl( m_sstream.str(), quote_value )
```

<a id="sym-1781547"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10351 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779857)

<a id="sym-1781548"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10352 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779858)

<a id="sym-1781549"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10354 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(JsonObjectWriter && source)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779859)

<a id="sym-1781550"></a>

## Catch::JsonObjectWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10355 · prototype

```
JsonObjectWriter & Catch::JsonObjectWriter::operator =(JsonObjectWriter && source)
```

Явное объявление · строки 10355–10355

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781551"></a>

## Catch::JsonObjectWriter::~JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10357 · prototype

```
Catch::JsonObjectWriter::~JsonObjectWriter()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779860)

<a id="sym-1781552"></a>

## Catch::JsonObjectWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10359 · prototype

```
JsonValueWriter Catch::JsonObjectWriter::write(StringRef key)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779861)

<a id="sym-1781553"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10370 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779862)

<a id="sym-1781554"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10371 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779863)

<a id="sym-1781555"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10373 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(JsonArrayWriter && source)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779864)

<a id="sym-1781556"></a>

## Catch::JsonArrayWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10374 · prototype

```
JsonArrayWriter & Catch::JsonArrayWriter::operator =(JsonArrayWriter && source)
```

Явное объявление · строки 10374–10374

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781557"></a>

## Catch::JsonArrayWriter::~JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10376 · prototype

```
Catch::JsonArrayWriter::~JsonArrayWriter()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779865)

<a id="sym-1781558"></a>

## Catch::JsonArrayWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10378 · prototype

```
JsonObjectWriter Catch::JsonArrayWriter::writeObject()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779866)

<a id="sym-1781559"></a>

## Catch::JsonArrayWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10379 · prototype

```
JsonArrayWriter Catch::JsonArrayWriter::writeArray()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779867)

<a id="sym-1781560"></a>

## Catch::JsonArrayWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10382 · function

```
JsonArrayWriter & Catch::JsonArrayWriter::write(T const & value)
```

Возвращает результат writeImpl с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10382–10384

```
10383 Возвращает writeImpl( value )
```

<a id="sym-1781561"></a>

## Catch::JsonArrayWriter::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10386 · prototype

```
JsonArrayWriter & Catch::JsonArrayWriter::write(bool value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779868)

<a id="sym-1781562"></a>

## Catch::JsonArrayWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10390 · function

```
JsonArrayWriter & Catch::JsonArrayWriter::writeImpl(T const & value)
```

Границы Ctags · строки 10390–10396

```
10391 Вызывает JsonUtils::appendCommaNewline( m_os, m_should_comma, m_indent_level + 1 )
10393 Вызывает JsonValueWriter{ m_os }.write( value )
10395 Возвращает *this
```

<a id="sym-1781563"></a>

## Catch::LeakDetector::LeakDetector

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10415 · prototype

```
Catch::LeakDetector::LeakDetector()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779877)

<a id="sym-1781564"></a>

## Catch::LeakDetector::~LeakDetector

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10416 · prototype

```
Catch::LeakDetector::~LeakDetector()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779879)

<a id="sym-1781565"></a>

## Catch::TagInfo::add

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10446 · prototype

```
void Catch::TagInfo::add(StringRef spelling)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779884)

<a id="sym-1781566"></a>

## Catch::TagInfo::all

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10447 · prototype

```
std::string Catch::TagInfo::all() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779885)

<a id="sym-1781567"></a>

## Catch::list

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10453 · prototype

```
bool Catch::list(IEventListener & reporter,Config const & config)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779886)

<a id="sym-1781568"></a>

## Catch::OutputRedirect::activateImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10471 · prototype

```
void Catch::OutputRedirect::activateImpl()
```

Явное объявление · строки 10471–10471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781569"></a>

## Catch::OutputRedirect::deactivateImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10472 · prototype

```
void Catch::OutputRedirect::deactivateImpl()
```

Явное объявление · строки 10472–10472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781570"></a>

## Catch::OutputRedirect::~OutputRedirect

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10483 · prototype

```
Catch::OutputRedirect::~OutputRedirect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781571"></a>

## Catch::OutputRedirect::getStdout

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10486 · prototype

```
std::string Catch::OutputRedirect::getStdout()
```

Явное объявление · строки 10486–10486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781572"></a>

## Catch::OutputRedirect::getStderr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10487 · prototype

```
std::string Catch::OutputRedirect::getStderr()
```

Явное объявление · строки 10487–10487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781573"></a>

## Catch::OutputRedirect::clearBuffers

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10488 · prototype

```
void Catch::OutputRedirect::clearBuffers()
```

Явное объявление · строки 10488–10488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781574"></a>

## Catch::OutputRedirect::isActive

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10489 · function

```
bool Catch::OutputRedirect::isActive() const
```

AST · строки 10489–10489

```
10489 Возвращает m_redirectActive
```

<a id="sym-1781575"></a>

## Catch::OutputRedirect::activate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10490 · function

```
void Catch::OutputRedirect::activate()
```

AST · строки 10490–10494

```
10491 Вызывает assert( !m_redirectActive && "redirect is already active" )
10492 Вызывает activateImpl()
10493 Записывает в m_redirectActive значение true
```

<a id="sym-1781576"></a>

## Catch::OutputRedirect::deactivate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10495 · function

```
void Catch::OutputRedirect::deactivate()
```

AST · строки 10495–10499

```
10496 Вызывает assert( m_redirectActive && "redirect is not active" )
10497 Вызывает deactivateImpl()
10498 Записывает в m_redirectActive значение false
```

<a id="sym-1781577"></a>

## Catch::isRedirectAvailable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10502 · prototype

```
bool Catch::isRedirectAvailable(OutputRedirect::Kind kind)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779920)

<a id="sym-1781578"></a>

## Catch::makeOutputRedirect

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10503 · prototype

```
Detail::unique_ptr<OutputRedirect> Catch::makeOutputRedirect(bool actual)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779921)

<a id="sym-1781579"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10512 · prototype

```
Catch::RedirectGuard::RedirectGuard(bool activate,OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779925)

<a id="sym-1781580"></a>

## Catch::RedirectGuard::~RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10513 · prototype

```
Catch::RedirectGuard::~RedirectGuard()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779926)

<a id="sym-1781581"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10515 · prototype

```
Catch::RedirectGuard::RedirectGuard(RedirectGuard const &)
```

Явное объявление · строки 10515–10515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781582"></a>

## Catch::RedirectGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10516 · prototype

```
RedirectGuard & Catch::RedirectGuard::operator =(RedirectGuard const &)
```

Явное объявление · строки 10516–10516

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781583"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10519 · prototype

```
Catch::RedirectGuard::RedirectGuard(RedirectGuard && rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779927)

Комментарий исходника

```
C++14 needs move-able guards to return them from functions
```

<a id="sym-1781584"></a>

## Catch::RedirectGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10520 · prototype

```
RedirectGuard & Catch::RedirectGuard::operator =(RedirectGuard && rhs)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779928)

<a id="sym-1781585"></a>

## Catch::scopedActivate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10523 · prototype

```
RedirectGuard Catch::scopedActivate(OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779922)

<a id="sym-1781586"></a>

## Catch::scopedDeactivate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10524 · prototype

```
RedirectGuard Catch::scopedDeactivate(OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779923)

<a id="sym-1781587"></a>

## Catch::parseUInt

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10545 · prototype

```
Optional<unsigned int> Catch::parseUInt(std::string const & input,int base=10)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779929)

Комментарий исходника

```
Parses unsigned int from the input, using provided base

Effectively a wrapper around std::stoul but with better error checking
e.g. "-1" is rejected, instead of being parsed as UINT_MAX.
```

<a id="sym-1781588"></a>

## Catch::ReporterRegistry::ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10573 · prototype

```
Catch::ReporterRegistry::ReporterRegistry()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779944)

<a id="sym-1781589"></a>

## Catch::ReporterRegistry::~ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10574 · prototype

```
Catch::ReporterRegistry::~ReporterRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781590"></a>

## Catch::ReporterRegistry::create

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10576 · prototype

```
IEventListenerPtr Catch::ReporterRegistry::create(std::string const & name,ReporterConfig && config) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779946)

<a id="sym-1781591"></a>

## Catch::ReporterRegistry::registerReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10579 · prototype

```
void Catch::ReporterRegistry::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779947)

<a id="sym-1781592"></a>

## Catch::ReporterRegistry::registerListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10583 · prototype

```
void Catch::ReporterRegistry::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779948)

<a id="sym-1781593"></a>

## Catch::ReporterRegistry::getFactories

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10588 · prototype

```
std::map<std::string,IReporterFactoryPtr,Detail::CaseInsensitiveLess> const & Catch::ReporterRegistry::getFactories() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779949)

<a id="sym-1781594"></a>

## Catch::ReporterRegistry::getListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10591 · prototype

```
std::vector<Detail::unique_ptr<EventListenerFactory>> const & Catch::ReporterRegistry::getListeners() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779950)

<a id="sym-1781595"></a>

## Catch::TestCaseTracking::NameAndLocation::NameAndLocation

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10618 · prototype

```
Catch::TestCaseTracking::NameAndLocation::NameAndLocation(std::string && _name,SourceLineInfo const & _location)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780082)

<a id="sym-1781596"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10619 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocation const & lhs,NameAndLocation const & rhs)
```

AST · строки 10619–10626

```
10624 Если ( lhs.location.line != rhs.location.line )
10624   Возвращает false
10625 Возвращает lhs.name == rhs.name && lhs.location == rhs.location
```

<a id="sym-1781597"></a>

## Catch::TestCaseTracking::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10627 · function

```
bool Catch::TestCaseTracking::operator !=(NameAndLocation const & lhs,NameAndLocation const & rhs)
```

AST · строки 10627–10630

```
10629 Возвращает !( lhs == rhs )
```

<a id="sym-1781598"></a>

## Catch::TestCaseTracking::NameAndLocationRef::NameAndLocationRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10644 · function

```
Catch::TestCaseTracking::NameAndLocationRef::NameAndLocationRef(StringRef name_,SourceLineInfo location_)
```

AST · строки 10644–10646

```
10645 Инициализирует — : name( name_ ), location( location_ )
10646 Пустое тело функции.
```

<a id="sym-1781599"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10648 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocation const & lhs,NameAndLocationRef const & rhs)
```

AST · строки 10648–10657

```
10654 Если ( lhs.location.line != rhs.location.line )
10654   Возвращает false
10655 Возвращает StringRef( lhs.name ) == rhs.name && lhs.location == rhs.location
```

<a id="sym-1781600"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10658 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocationRef const & lhs,NameAndLocation const & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 10658–10661

```
10660 Возвращает rhs == lhs
```

<a id="sym-1781601"></a>

## Catch::TestCaseTracking::ITracker::ITracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10688 · function

```
Catch::TestCaseTracking::ITracker::ITracker(NameAndLocation && nameAndLoc,ITracker * parent)
```

AST · строки 10688–10691

```
10688 Инициализирует — : m_nameAndLocation( CATCH_MOVE(nameAndLoc) ), m_parent( parent )
10691 Пустое тело функции.
```

<a id="sym-1781602"></a>

## Catch::TestCaseTracking::ITracker::nameAndLocation

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10695 · function

```
NameAndLocation const & Catch::TestCaseTracking::ITracker::nameAndLocation() const
```

Границы Ctags · строки 10695–10697

```
10696 Возвращает m_nameAndLocation
```

<a id="sym-1781603"></a>

## Catch::TestCaseTracking::ITracker::parent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10698 · function

```
ITracker * Catch::TestCaseTracking::ITracker::parent() const
```

AST · строки 10698–10700

```
10699 Возвращает m_parent
```

<a id="sym-1781604"></a>

## Catch::TestCaseTracking::ITracker::~ITracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10702 · prototype

```
Catch::TestCaseTracking::ITracker::~ITracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781605"></a>

## Catch::TestCaseTracking::ITracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10708 · prototype

```
bool Catch::TestCaseTracking::ITracker::isComplete() const
```

Явное объявление · строки 10708–10708

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781606"></a>

## Catch::TestCaseTracking::ITracker::isSuccessfullyCompleted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10710 · function

```
bool Catch::TestCaseTracking::ITracker::isSuccessfullyCompleted() const
```

Результат определяет оператор == для левого операнда m_runState и правого операнда CompletedSuccessfully.

AST · строки 10710–10712

```
10711 Возвращает m_runState == CompletedSuccessfully
```

<a id="sym-1781607"></a>

## Catch::TestCaseTracking::ITracker::isOpen

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10714 · prototype

```
bool Catch::TestCaseTracking::ITracker::isOpen() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780090)

Комментарий исходника

```
! Returns true if tracker has started but hasn't been completed
```

<a id="sym-1781608"></a>

## Catch::TestCaseTracking::ITracker::hasStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10716 · prototype

```
bool Catch::TestCaseTracking::ITracker::hasStarted() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780091)

Комментарий исходника

```
! Returns true iff tracker has started
```

<a id="sym-1781609"></a>

## Catch::TestCaseTracking::ITracker::close

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10719 · prototype

```
void Catch::TestCaseTracking::ITracker::close()
```

Явное объявление · строки 10719–10719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781610"></a>

## Catch::TestCaseTracking::ITracker::fail

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10720 · prototype

```
void Catch::TestCaseTracking::ITracker::fail()
```

Явное объявление · строки 10720–10720

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781611"></a>

## Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10721 · prototype

```
void Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780084)

<a id="sym-1781612"></a>

## Catch::TestCaseTracking::ITracker::addChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10724 · prototype

```
void Catch::TestCaseTracking::ITracker::addChild(ITrackerPtr && child)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780085)

Комментарий исходника

```
! Register a nested ITracker
```

<a id="sym-1781613"></a>

## Catch::TestCaseTracking::ITracker::findChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10730 · prototype

```
ITracker * Catch::TestCaseTracking::ITracker::findChild(NameAndLocationRef const & nameAndLocation)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780086)

Комментарий исходника

```
Returns ptr to specific child if register with this tracker.

Returns nullptr if not found.
```

<a id="sym-1781614"></a>

## Catch::TestCaseTracking::ITracker::hasChildren

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10732 · function

```
bool Catch::TestCaseTracking::ITracker::hasChildren() const
```

AST · строки 10732–10734

```
10733 Возвращает !m_children.empty()
```

<a id="sym-1781615"></a>

## Catch::TestCaseTracking::ITracker::openChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10738 · prototype

```
void Catch::TestCaseTracking::ITracker::openChild()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780092)

Комментарий исходника

```
! Marks tracker as executing a child, doing se recursively up the tree
```

<a id="sym-1781616"></a>

## Catch::TestCaseTracking::ITracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10746 · prototype

```
bool Catch::TestCaseTracking::ITracker::isSectionTracker() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780088)

Комментарий исходника

```
Returns true if the instance is a section tracker

Subclasses should override to true if they are, replaces RTTI
for internal debug checks.
```

<a id="sym-1781617"></a>

## Catch::TestCaseTracking::ITracker::isGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10753 · prototype

```
bool Catch::TestCaseTracking::ITracker::isGeneratorTracker() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780089)

Комментарий исходника

```
Returns true if the instance is a generator tracker

Subclasses should override to true if they are, replaces RTTI
for internal debug checks.
```

<a id="sym-1781618"></a>

## Catch::TestCaseTracking::TrackerContext::startRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10770 · prototype

```
ITracker & Catch::TestCaseTracking::TrackerContext::startRun()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780093)

<a id="sym-1781619"></a>

## Catch::TestCaseTracking::TrackerContext::startCycle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10772 · function

```
void Catch::TestCaseTracking::TrackerContext::startCycle()
```

AST · строки 10772–10775

```
10773 Записывает в m_currentTracker значение m_rootTracker.get()
10774 Записывает в m_runState значение Executing
```

<a id="sym-1781620"></a>

## Catch::TestCaseTracking::TrackerContext::completeCycle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10776 · prototype

```
void Catch::TestCaseTracking::TrackerContext::completeCycle()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780094)

<a id="sym-1781621"></a>

## Catch::TestCaseTracking::TrackerContext::completedCycle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10778 · prototype

```
bool Catch::TestCaseTracking::TrackerContext::completedCycle() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780095)

<a id="sym-1781622"></a>

## Catch::TestCaseTracking::TrackerContext::currentTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10779 · function

```
ITracker & Catch::TestCaseTracking::TrackerContext::currentTracker()
```

Границы Ctags · строки 10779–10779

```
10779 Возвращает *m_currentTracker
```

<a id="sym-1781623"></a>

## Catch::TestCaseTracking::TrackerContext::setCurrentTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10780 · prototype

```
void Catch::TestCaseTracking::TrackerContext::setCurrentTracker(ITracker * tracker)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780096)

<a id="sym-1781624"></a>

## Catch::TestCaseTracking::TrackerBase::TrackerBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10789 · prototype

```
Catch::TestCaseTracking::TrackerBase::TrackerBase(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780097)

<a id="sym-1781625"></a>

## Catch::TestCaseTracking::TrackerBase::isComplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10791 · prototype

```
bool Catch::TestCaseTracking::TrackerBase::isComplete() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780098)

<a id="sym-1781626"></a>

## Catch::TestCaseTracking::TrackerBase::open

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10793 · prototype

```
void Catch::TestCaseTracking::TrackerBase::open()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780099)

<a id="sym-1781627"></a>

## Catch::TestCaseTracking::TrackerBase::close

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10795 · prototype

```
void Catch::TestCaseTracking::TrackerBase::close()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780100)

<a id="sym-1781628"></a>

## Catch::TestCaseTracking::TrackerBase::fail

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10796 · prototype

```
void Catch::TestCaseTracking::TrackerBase::fail()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780102)

<a id="sym-1781629"></a>

## Catch::TestCaseTracking::TrackerBase::moveToParent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10799 · prototype

```
void Catch::TestCaseTracking::TrackerBase::moveToParent()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780103)

<a id="sym-1781630"></a>

## Catch::TestCaseTracking::TrackerBase::moveToThis

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10800 · prototype

```
void Catch::TestCaseTracking::TrackerBase::moveToThis()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780104)

<a id="sym-1781631"></a>

## Catch::TestCaseTracking::SectionTracker::SectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10811 · prototype

```
Catch::TestCaseTracking::SectionTracker::SectionTracker(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780105)

<a id="sym-1781632"></a>

## Catch::TestCaseTracking::SectionTracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10813 · prototype

```
bool Catch::TestCaseTracking::SectionTracker::isSectionTracker() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780107)

<a id="sym-1781633"></a>

## Catch::TestCaseTracking::SectionTracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10815 · prototype

```
bool Catch::TestCaseTracking::SectionTracker::isComplete() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780106)

<a id="sym-1781634"></a>

## Catch::TestCaseTracking::SectionTracker::acquire

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10817 · prototype

```
SectionTracker & Catch::TestCaseTracking::SectionTracker::acquire(TrackerContext & ctx,NameAndLocationRef const & nameAndLocation)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780108)

<a id="sym-1781635"></a>

## Catch::TestCaseTracking::SectionTracker::tryOpen

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10819 · prototype

```
void Catch::TestCaseTracking::SectionTracker::tryOpen()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780109)

<a id="sym-1781636"></a>

## Catch::TestCaseTracking::SectionTracker::addInitialFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10821 · prototype

```
void Catch::TestCaseTracking::SectionTracker::addInitialFilters(std::vector<std::string> const & filters)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780110)

<a id="sym-1781637"></a>

## Catch::TestCaseTracking::SectionTracker::addNextFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10822 · prototype

```
void Catch::TestCaseTracking::SectionTracker::addNextFilters(std::vector<StringRef> const & filters)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780111)

<a id="sym-1781638"></a>

## Catch::TestCaseTracking::SectionTracker::getFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10824 · function

```
std::vector<StringRef> const & Catch::TestCaseTracking::SectionTracker::getFilters() const
```

Границы Ctags · строки 10824–10824

```
10824 Возвращает m_filters
```

<a id="sym-1781639"></a>

## Catch::TestCaseTracking::SectionTracker::trimmedName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10826 · prototype

```
StringRef Catch::TestCaseTracking::SectionTracker::trimmedName() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780112)

Комментарий исходника

```
! Returns whitespace-trimmed name of the tracked section
```

<a id="sym-1781640"></a>

## Catch::RunContext::RunContext

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10897 · prototype

```
Catch::RunContext::RunContext(RunContext const &)
```

Явное объявление · строки 10897–10897

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781641"></a>

## Catch::RunContext::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10898 · prototype

```
RunContext & Catch::RunContext::operator =(RunContext const &)
```

Явное объявление · строки 10898–10898

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781642"></a>

## Catch::RunContext::RunContext

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10900 · prototype

```
Catch::RunContext::RunContext(IConfig const * _config,IEventListenerPtr && reporter)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779973)

<a id="sym-1781643"></a>

## Catch::RunContext::runTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10904 · prototype

```
Totals Catch::RunContext::runTest(TestCaseHandle const & testCase)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779975)

<a id="sym-1781644"></a>

## Catch::RunContext::handleExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10909 · prototype

```
void Catch::RunContext::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780005)

Комментарий исходника

```
Assertion handlers
```

<a id="sym-1781645"></a>

## Catch::RunContext::handleMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10913 · prototype

```
void Catch::RunContext::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780007)

<a id="sym-1781646"></a>

## Catch::RunContext::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10918 · prototype

```
void Catch::RunContext::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780008)

<a id="sym-1781647"></a>

## Catch::RunContext::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10921 · prototype

```
void Catch::RunContext::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780009)

<a id="sym-1781648"></a>

## Catch::RunContext::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10925 · prototype

```
void Catch::RunContext::handleIncomplete(AssertionInfo const & info)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780012)

<a id="sym-1781649"></a>

## Catch::RunContext::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10927 · prototype

```
void Catch::RunContext::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780013)

<a id="sym-1781650"></a>

## Catch::RunContext::notifyAssertionStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10932 · prototype

```
void Catch::RunContext::notifyAssertionStarted(AssertionInfo const & info)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779977)

<a id="sym-1781651"></a>

## Catch::RunContext::sectionStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10933 · prototype

```
bool Catch::RunContext::sectionStarted(StringRef sectionName,SourceLineInfo const & sectionLineInfo,Counts & assertions)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779978)

<a id="sym-1781652"></a>

## Catch::RunContext::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10937 · prototype

```
void Catch::RunContext::sectionEnded(SectionEndInfo && endInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779982)

<a id="sym-1781653"></a>

## Catch::RunContext::sectionEndedEarly

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10938 · prototype

```
void Catch::RunContext::sectionEndedEarly(SectionEndInfo && endInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779983)

<a id="sym-1781654"></a>

## Catch::RunContext::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10941 · prototype

```
IGeneratorTracker * Catch::RunContext::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779979)

<a id="sym-1781655"></a>

## Catch::RunContext::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10943 · prototype

```
IGeneratorTracker * Catch::RunContext::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,Generators::GeneratorBasePtr && generator)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779980)

<a id="sym-1781656"></a>

## Catch::RunContext::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10949 · prototype

```
void Catch::RunContext::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779984)

<a id="sym-1781657"></a>

## Catch::RunContext::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10950 · prototype

```
void Catch::RunContext::benchmarkStarting(BenchmarkInfo const & info)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779985)

<a id="sym-1781658"></a>

## Catch::RunContext::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10951 · prototype

```
void Catch::RunContext::benchmarkEnded(BenchmarkStats<> const & stats)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779986)

<a id="sym-1781659"></a>

## Catch::RunContext::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10952 · prototype

```
void Catch::RunContext::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779987)

<a id="sym-1781660"></a>

## Catch::RunContext::getCurrentTestName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10954 · prototype

```
std::string Catch::RunContext::getCurrentTestName() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779988)

<a id="sym-1781661"></a>

## Catch::RunContext::getLastResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10956 · prototype

```
const AssertionResult * Catch::RunContext::getLastResult() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779990)

<a id="sym-1781662"></a>

## Catch::RunContext::exceptionEarlyReported

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10958 · prototype

```
void Catch::RunContext::exceptionEarlyReported()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779991)

<a id="sym-1781663"></a>

## Catch::RunContext::handleFatalErrorCondition

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10960 · prototype

```
void Catch::RunContext::handleFatalErrorCondition(StringRef message)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779992)

<a id="sym-1781664"></a>

## Catch::RunContext::lastAssertionPassed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10962 · prototype

```
bool Catch::RunContext::lastAssertionPassed()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779993)

<a id="sym-1781665"></a>

## Catch::RunContext::testsStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10964 · prototype

```
void Catch::RunContext::testsStarting(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779996)

<a id="sym-1781666"></a>

## Catch::RunContext::testsFinished

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10965 · prototype

```
void Catch::RunContext::testsFinished(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779997)

<a id="sym-1781667"></a>

## Catch::RunContext::getCurrentTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10968 · prototype

```
const TestCaseInfo * Catch::RunContext::getCurrentTest() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779989)

<a id="sym-1781668"></a>

## Catch::RunContext::aborting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10971 · prototype

```
bool Catch::RunContext::aborting() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779998)

Комментарий исходника

```
!TBD We need to do this another way!
```

<a id="sym-1781669"></a>

## Catch::RunContext::assertionPassedFastPath

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10974 · prototype

```
void Catch::RunContext::assertionPassedFastPath(SourceLineInfo lineInfo)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779994)

<a id="sym-1781670"></a>

## Catch::RunContext::updateTotalsFromAtomics

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10976 · prototype

```
void Catch::RunContext::updateTotalsFromAtomics()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779995)

Комментарий исходника

```
Update the non-thread-safe m_totals from the atomic assertion counts.
```

<a id="sym-1781671"></a>

## Catch::RunContext::runCurrentTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10978 · prototype

```
void Catch::RunContext::runCurrentTest()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779999)

<a id="sym-1781672"></a>

## Catch::RunContext::invokeActiveTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10979 · prototype

```
void Catch::RunContext::invokeActiveTestCase()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780003)

<a id="sym-1781673"></a>

## Catch::RunContext::invokeGroupLevelEvents

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10980 · prototype

```
void Catch::RunContext::invokeGroupLevelEvents()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780002)

<a id="sym-1781674"></a>

## Catch::RunContext::invokeAllGroupsBeforeGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10982 · prototype

```
void Catch::RunContext::invokeAllGroupsBeforeGlobalEvents(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1780.md#sym-1780000)

<a id="sym-1781675"></a>

## Catch::RunContext::invokeAllGroupsAfterGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10983 · prototype

```
void Catch::RunContext::invokeAllGroupsAfterGlobalEvents(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780001)

<a id="sym-1781676"></a>

## Catch::RunContext::testForMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10984 · prototype

```
bool Catch::RunContext::testForMissingAssertions(Counts & assertions)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779981)

<a id="sym-1781677"></a>

## Catch::RunContext::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10986 · prototype

```
void Catch::RunContext::assertionEnded(AssertionResult && result)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779976)

<a id="sym-1781678"></a>

## Catch::RunContext::reportExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10987 · prototype

```
void Catch::RunContext::reportExpr(AssertionInfo const & info,ResultWas::OfType resultType,ITransientExpression const * expr,bool negated)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780006)

<a id="sym-1781679"></a>

## Catch::RunContext::populateReaction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10993 · prototype

```
void Catch::RunContext::populateReaction(AssertionReaction & reaction,bool has_normal_disposition)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780010)

<a id="sym-1781680"></a>

## Catch::RunContext::makeDummyAssertionInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 10998 · prototype

```
AssertionInfo Catch::RunContext::makeDummyAssertionInfo()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780011)

Комментарий исходника

```
Creates dummy info for unexpected exceptions/fatal errors,
where we do not have the access to one, but we still need
to send one to the reporters.
```

<a id="sym-1781681"></a>

## Catch::RunContext::handleUnfinishedSections

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11002 · prototype

```
void Catch::RunContext::handleUnfinishedSections()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780004)

<a id="sym-1781682"></a>

## Catch::seedRng

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11029 · prototype

```
void Catch::seedRng(IConfig const & config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780019)

<a id="sym-1781683"></a>

## Catch::rngSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11030 · prototype

```
unsigned int Catch::rngSeed()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780020)

<a id="sym-1781684"></a>

## Catch::createShard

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11045 · function

```
Container Catch::createShard(Container const & container,std::size_t const shardCount,std::size_t const shardIndex)
```

AST · строки 11045–11064

```
11046 Вызывает assert(shardCount > shardIndex)
11048 Если (shardCount == 1)
11049   Возвращает container
11052 Объявляет — const std::size_t totalTestCount = container.size();
11054 Объявляет — const std::size_t shardSize = totalTestCount / shardCount;
11055 Объявляет — const std::size_t leftoverTests = totalTestCount % shardCount;
11057 Объявляет — const std::size_t startIndex = shardIndex * shardSize + (std::min)(shardIndex, leftoverTests);
11058 Объявляет — const std::size_t endIndex = (shardIndex + 1) * shardSize + (std::min)(shardIndex + 1, leftoverTests);
11060 Объявляет — auto startIterator = std::next(container.begin(), static_cast<std::ptrdiff_t>(startIndex));
11061 Объявляет — auto endIterator = std::next(container.begin(), static_cast<std::ptrdiff_t>(endIndex));
11063 Возвращает Container(startIterator, endIterator)
```

<a id="sym-1781685"></a>

## Catch::StartupExceptionRegistry::add

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11083 · prototype

```
void Catch::StartupExceptionRegistry::add(std::exception_ptr const & exception)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780032)

<a id="sym-1781686"></a>

## Catch::StartupExceptionRegistry::getExceptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11084 · prototype

```
std::vector<std::exception_ptr> const & Catch::StartupExceptionRegistry::getExceptions() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780033)

<a id="sym-1781687"></a>

## Catch::cout

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11103 · prototype

```
std::ostream & Catch::cout()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780034)

<a id="sym-1781688"></a>

## Catch::cerr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11104 · prototype

```
std::ostream & Catch::cerr()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780035)

<a id="sym-1781689"></a>

## Catch::clog

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11105 · prototype

```
std::ostream & Catch::clog()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780036)

<a id="sym-1781690"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11123 · prototype

```
bool Catch::startsWith(std::string const & s,std::string const & prefix)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780037)

<a id="sym-1781691"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11124 · prototype

```
bool Catch::startsWith(StringRef s,char prefix)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780038)

<a id="sym-1781692"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11125 · prototype

```
bool Catch::endsWith(std::string const & s,std::string const & suffix)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780039)

<a id="sym-1781693"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11126 · prototype

```
bool Catch::endsWith(std::string const & s,char suffix)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780040)

<a id="sym-1781694"></a>

## Catch::contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11127 · prototype

```
bool Catch::contains(std::string const & s,std::string const & infix)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780041)

<a id="sym-1781695"></a>

## Catch::toLowerInPlace

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11128 · prototype

```
void Catch::toLowerInPlace(std::string & s)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780042)

<a id="sym-1781696"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11129 · prototype

```
std::string Catch::toLower(std::string const & s)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780043)

<a id="sym-1781697"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11130 · prototype

```
char Catch::toLower(char c)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780044)

<a id="sym-1781698"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11132 · prototype

```
std::string Catch::trim(std::string const & str)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780045)

Комментарий исходника

```
! Returns a new string without whitespace at the start/end
```

<a id="sym-1781699"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11134 · prototype

```
StringRef Catch::trim(StringRef ref)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780046)

Комментарий исходника

```
! Returns a substring of the original ref without whitespace. Beware lifetimes!
```

<a id="sym-1781700"></a>

## Catch::splitStringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11137 · prototype

```
std::vector<StringRef> Catch::splitStringRef(StringRef str,char delimiter)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780049)

Комментарий исходника

```
!!! Be aware, returns refs into original string - make sure original string outlives them
```

<a id="sym-1781701"></a>

## Catch::replaceInPlace

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11138 · prototype

```
bool Catch::replaceInPlace(std::string & str,std::string const & replaceThis,std::string const & withThis)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780048)

<a id="sym-1781702"></a>

## Catch::pluralise::pluralise

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11155 · function

```
Catch::pluralise::pluralise(std::uint64_t count,StringRef label)
```

AST · строки 11155–11158

```
11155 Инициализирует — : m_count(count), m_label(label)
11158 Пустое тело функции.
```

<a id="sym-1781703"></a>

## Catch::TagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11180 · prototype

```
TagAlias const * Catch::TagAliasRegistry::find(std::string const & alias) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780058)

<a id="sym-1781704"></a>

## Catch::TagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11181 · prototype

```
std::string Catch::TagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780059)

<a id="sym-1781705"></a>

## Catch::TagAliasRegistry::add

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11182 · prototype

```
void Catch::TagAliasRegistry::add(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780060)

<a id="sym-1781706"></a>

## Catch::TestCaseInfoHasher::TestCaseInfoHasher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11205 · prototype

```
Catch::TestCaseInfoHasher::TestCaseInfoHasher(hash_t seed)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780063)

<a id="sym-1781707"></a>

## Catch::TestCaseInfoHasher::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11206 · prototype

```
uint32_t Catch::TestCaseInfoHasher::operator ()(TestCaseInfo const & t) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780064)

<a id="sym-1781708"></a>

## Catch::sortTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11231 · prototype

```
std::vector<TestCaseHandle> Catch::sortTests(IConfig const & config,std::vector<TestCaseHandle> const & unsortedTestCases)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780068)

<a id="sym-1781709"></a>

## Catch::isThrowSafe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11233 · prototype

```
bool Catch::isThrowSafe(TestCaseHandle const & testCase,IConfig const & config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780072)

<a id="sym-1781710"></a>

## Catch::filterTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11235 · prototype

```
std::vector<TestCaseHandle> Catch::filterTests(std::vector<TestCaseHandle> const & testCases,TestSpec const & testSpec,IConfig const & config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780073)

<a id="sym-1781711"></a>

## Catch::getAllTestCasesSorted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11236 · prototype

```
std::vector<TestCaseHandle> const & Catch::getAllTestCasesSorted(IConfig const & config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780074)

<a id="sym-1781712"></a>

## Catch::TestRegistry::registerTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11240 · prototype

```
void Catch::TestRegistry::registerTest(Detail::unique_ptr<TestCaseInfo> testInfo,Detail::unique_ptr<ITestInvoker> testInvoker)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780076)

<a id="sym-1781713"></a>

## Catch::TestRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11242 · prototype

```
std::vector<TestCaseInfo * > const & Catch::TestRegistry::getAllInfos() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780077)

<a id="sym-1781714"></a>

## Catch::TestRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11243 · prototype

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::TestRegistry::getAllGroups() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780078)

<a id="sym-1781715"></a>

## Catch::TestRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11244 · prototype

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTests() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780080)

<a id="sym-1781716"></a>

## Catch::TestRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11245 · prototype

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTestsSorted(IConfig const & config) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780081)

<a id="sym-1781717"></a>

## Catch::TestRegistry::updateAllTestHandles

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11250 · prototype

```
void Catch::TestRegistry::updateAllTestHandles() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780079)

<a id="sym-1781718"></a>

## Catch::TestGroupEventRegistry::~TestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11286 · prototype

```
Catch::TestGroupEventRegistry::~TestGroupEventRegistry()
```

Явное объявление · строки 11286–11286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781719"></a>

## Catch::TestGroupEventRegistry::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11288 · prototype

```
void Catch::TestGroupEventRegistry::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780115)

<a id="sym-1781720"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::GroupLifecycleEventInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11299 · function

```
Catch::GroupLifecycleEventInvokerAsFunction::GroupLifecycleEventInvokerAsFunction(GroupLifecycleEventType groupLifecycleEventAsFunction,GroupLifecycleStage groupLifecycleStage)
```

AST · строки 11299–11301

```
11299 Инициализирует — : m_groupLifecycleEventAsFunction(groupLifecycleEventAsFunction), m_groupLifecycleStage(groupLifecycleStage)
11301 Пустое тело функции.
```

<a id="sym-1781721"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::~GroupLifecycleEventInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11303 · function

```
Catch::GroupLifecycleEventInvokerAsFunction::~GroupLifecycleEventInvokerAsFunction()
```

AST · строки 11303–11304

```
11303 Пустое тело функции.
```

<a id="sym-1781722"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::getStage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11306 · function

```
GroupLifecycleStage Catch::GroupLifecycleEventInvokerAsFunction::getStage() const
```

AST · строки 11306–11308

```
11307 Возвращает m_groupLifecycleStage
```

<a id="sym-1781723"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::wasInvoked

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11310 · function

```
bool Catch::GroupLifecycleEventInvokerAsFunction::wasInvoked() const
```

AST · строки 11310–11312

```
11311 Возвращает m_wasInvoked
```

<a id="sym-1781724"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11313 · function

```
void Catch::GroupLifecycleEventInvokerAsFunction::invoke()
```

AST · строки 11313–11316

```
11314 Вызывает m_groupLifecycleEventAsFunction()
11315 Записывает в m_wasInvoked значение true
```

<a id="sym-1781725"></a>

## Catch::TestSpecParser::TestSpecParser

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11360 · prototype

```
Catch::TestSpecParser::TestSpecParser(ITagAliasRegistry const & tagAliases)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780128)

<a id="sym-1781726"></a>

## Catch::TestSpecParser::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11362 · prototype

```
TestSpecParser & Catch::TestSpecParser::parse(std::string const & arg)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780129)

<a id="sym-1781727"></a>

## Catch::TestSpecParser::testSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11363 · prototype

```
TestSpec Catch::TestSpecParser::testSpec()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780130)

<a id="sym-1781728"></a>

## Catch::TestSpecParser::visitChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11366 · prototype

```
bool Catch::TestSpecParser::visitChar(char c)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780131)

<a id="sym-1781729"></a>

## Catch::TestSpecParser::startNewMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11367 · prototype

```
void Catch::TestSpecParser::startNewMode(Mode mode)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780135)

<a id="sym-1781730"></a>

## Catch::TestSpecParser::processNoneChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11368 · prototype

```
bool Catch::TestSpecParser::processNoneChar(char c)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780132)

<a id="sym-1781731"></a>

## Catch::TestSpecParser::processNameChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11369 · prototype

```
void Catch::TestSpecParser::processNameChar(char c)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780133)

<a id="sym-1781732"></a>

## Catch::TestSpecParser::processOtherChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11370 · prototype

```
bool Catch::TestSpecParser::processOtherChar(char c)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780134)

<a id="sym-1781733"></a>

## Catch::TestSpecParser::endMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11371 · prototype

```
void Catch::TestSpecParser::endMode()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780136)

<a id="sym-1781734"></a>

## Catch::TestSpecParser::escape

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11372 · prototype

```
void Catch::TestSpecParser::escape()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780137)

<a id="sym-1781735"></a>

## Catch::TestSpecParser::isControlChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11373 · prototype

```
bool Catch::TestSpecParser::isControlChar(char c) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780138)

<a id="sym-1781736"></a>

## Catch::TestSpecParser::saveLastMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11374 · prototype

```
void Catch::TestSpecParser::saveLastMode()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780140)

<a id="sym-1781737"></a>

## Catch::TestSpecParser::revertBackToLastMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11375 · prototype

```
void Catch::TestSpecParser::revertBackToLastMode()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780141)

<a id="sym-1781738"></a>

## Catch::TestSpecParser::addFilter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11376 · prototype

```
void Catch::TestSpecParser::addFilter()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780139)

<a id="sym-1781739"></a>

## Catch::TestSpecParser::separate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11377 · prototype

```
bool Catch::TestSpecParser::separate()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780142)

<a id="sym-1781740"></a>

## Catch::TestSpecParser::preprocessPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11380 · prototype

```
std::string Catch::TestSpecParser::preprocessPattern()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780143)

Комментарий исходника

```
Handles common preprocessing of the pattern for name/tag patterns
```

<a id="sym-1781741"></a>

## Catch::TestSpecParser::addNamePattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11382 · prototype

```
void Catch::TestSpecParser::addNamePattern()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780144)

Комментарий исходника

```
Adds the current pattern as a test name
```

<a id="sym-1781742"></a>

## Catch::TestSpecParser::addTagPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11384 · prototype

```
void Catch::TestSpecParser::addTagPattern()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780145)

Комментарий исходника

```
Adds the current pattern as a tag
```

<a id="sym-1781743"></a>

## Catch::TestSpecParser::addGroupPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11386 · prototype

```
void Catch::TestSpecParser::addGroupPattern()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780146)

Комментарий исходника

```
Adds the current pattern as a group
```

<a id="sym-1781744"></a>

## Catch::TestSpecParser::addCharToPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11388 · function

```
void Catch::TestSpecParser::addCharToPattern(char c)
```

AST · строки 11388–11392

```
11389 Обновляет m_substring операцией += с c
11390 Обновляет m_patternName операцией += с c
11391 Операция — m_realPatternPos++
```

<a id="sym-1781745"></a>

## Catch::TextFlow::AnsiSkippingString::preprocessString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11435 · prototype

```
void Catch::TextFlow::AnsiSkippingString::preprocessString()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780150)

Комментарий исходника

```
perform 0xff replacement and calculate m_size
```

<a id="sym-1781746"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11444 · prototype

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string const & text)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780151)

<a id="sym-1781747"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11445 · prototype

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string && text)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780152)

<a id="sym-1781748"></a>

## Catch::TextFlow::AnsiSkippingString::begin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11447 · prototype

```
const_iterator Catch::TextFlow::AnsiSkippingString::begin() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780153)

<a id="sym-1781749"></a>

## Catch::TextFlow::AnsiSkippingString::end

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11448 · prototype

```
const_iterator Catch::TextFlow::AnsiSkippingString::end() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780154)

<a id="sym-1781750"></a>

## Catch::TextFlow::AnsiSkippingString::size

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11450 · function

```
size_t Catch::TextFlow::AnsiSkippingString::size() const
```

AST · строки 11450–11450

```
11450 Возвращает m_size
```

<a id="sym-1781751"></a>

## Catch::TextFlow::AnsiSkippingString::substring

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11452 · prototype

```
std::string Catch::TextFlow::AnsiSkippingString::substring(const_iterator begin,const_iterator end) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780155)

<a id="sym-1781752"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11463 · function

```
Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator(const std::string & string,EndTag)
```

AST · строки 11463–11464

```
11463 Инициализирует — : m_string( &string ), m_it( string.end() )
11464 Пустое тело функции.
```

<a id="sym-1781753"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11466 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780157)

<a id="sym-1781754"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::advance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11467 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::advance()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780158)

<a id="sym-1781755"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11468 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780159)

<a id="sym-1781756"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11477 · function

```
Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator(const std::string & string)
```

AST · строки 11477–11480

```
11477 Инициализирует — : m_string( &string ), m_it( string.begin() )
11479 Вызывает tryParseAnsiEscapes()
```

<a id="sym-1781757"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11482 · function

```
char Catch::TextFlow::AnsiSkippingString::const_iterator::operator *() const
```

AST · строки 11482–11482

```
11482 Возвращает *m_it
```

<a id="sym-1781758"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11484 · function

```
const_iterator & Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++()
```

Границы Ctags · строки 11484–11487

```
11485 Вызывает advance()
11486 Возвращает *this
```

<a id="sym-1781759"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11488 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++(int)
```

AST с фрагментами · строки 11488–11492

```
11489 Объявляет — iterator prev( *this );
11490 Фрагмент с неоднозначным синтаксисом — operator++()
11490 Операция — ;
11491 Возвращает prev
```

<a id="sym-1781760"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator --

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11493 · function

```
const_iterator & Catch::TextFlow::AnsiSkippingString::const_iterator::operator --()
```

Границы Ctags · строки 11493–11496

```
11494 Вызывает unadvance()
11495 Возвращает *this
```

<a id="sym-1781761"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator --

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11497 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::operator --(int)
```

AST с фрагментами · строки 11497–11501

```
11498 Объявляет — iterator prev( *this );
11499 Фрагмент с неоднозначным синтаксисом — operator--()
11499 Операция — ;
11500 Возвращает prev
```

<a id="sym-1781762"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11503 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator ==(const_iterator const & other) const
```

Результат определяет оператор == для левого операнда m_it и правого операнда other.m_it.

AST · строки 11503–11505

```
11504 Возвращает m_it == other.m_it
```

<a id="sym-1781763"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11506 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 11506–11508

```
11507 Возвращает !operator==( other )
```

<a id="sym-1781764"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11509 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator <=(const_iterator const & other) const
```

Результат определяет оператор <= для левого операнда m_it и правого операнда other.m_it.

AST · строки 11509–11511

```
11510 Возвращает m_it <= other.m_it
```

<a id="sym-1781765"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::oneBefore

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11513 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::oneBefore() const
```

AST · строки 11513–11516

```
11514 Объявляет — auto it = *this;
11515 Возвращает --it
```

<a id="sym-1781766"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11555 · function

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column,EndTag)
```

AST · строки 11555–11559

```
11555 Инициализирует — : m_column( column ), m_lineStart( m_column.m_string.end() ), m_lineEnd( column.m_string.end() ), m_parsedTo( column.m_string.end() )
11559 Пустое тело функции.
```

<a id="sym-1781767"></a>

## Catch::TextFlow::Column::const_iterator::calcLength

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11562 · prototype

```
void Catch::TextFlow::Column::const_iterator::calcLength()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780161)

Комментарий исходника

```
Calculates the length of the current line
```

<a id="sym-1781768"></a>

## Catch::TextFlow::Column::const_iterator::indentSize

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11565 · prototype

```
size_t Catch::TextFlow::Column::const_iterator::indentSize() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780162)

Комментарий исходника

```
Returns current indentation width
```

<a id="sym-1781769"></a>

## Catch::TextFlow::Column::const_iterator::addIndentAndSuffix

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11569 · prototype

```
std::string Catch::TextFlow::Column::const_iterator::addIndentAndSuffix(AnsiSkippingString::const_iterator start,AnsiSkippingString::const_iterator end) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780163)

Комментарий исходника

```
Creates an indented and (optionally) suffixed string from
current iterator position, indentation and length.
```

<a id="sym-1781770"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11580 · prototype

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780164)

<a id="sym-1781771"></a>

## Catch::TextFlow::Column::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11582 · prototype

```
std::string Catch::TextFlow::Column::const_iterator::operator *() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780165)

<a id="sym-1781772"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11584 · prototype

```
const_iterator & Catch::TextFlow::Column::const_iterator::operator ++()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780166)

<a id="sym-1781773"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11585 · prototype

```
const_iterator Catch::TextFlow::Column::const_iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780167)

<a id="sym-1781774"></a>

## Catch::TextFlow::Column::const_iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11587 · function

```
bool Catch::TextFlow::Column::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 11587–11590

```
11588 Возвращает m_lineStart == other.m_lineStart && &m_column == &other.m_column
```

<a id="sym-1781775"></a>

## Catch::TextFlow::Column::const_iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11591 · function

```
bool Catch::TextFlow::Column::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 11591–11593

```
11592 Возвращает !operator==( other )
```

<a id="sym-1781776"></a>

## Catch::TextFlow::Column::Column

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11597 · function

```
Catch::TextFlow::Column::Column(std::string const & text)
```

AST · строки 11597–11597

```
11597 Инициализирует — : m_string( text )
11597 Пустое тело функции.
```

<a id="sym-1781777"></a>

## Catch::TextFlow::Column::Column

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11598 · function

```
Catch::TextFlow::Column::Column(std::string && text)
```

AST · строки 11598–11599

```
11598 Инициализирует — : m_string( CATCH_MOVE( text ) )
11599 Пустое тело функции.
```

<a id="sym-1781778"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11601 · function

```
Column & Catch::TextFlow::Column::width(size_t newWidth)
```

Границы Ctags · строки 11601–11605

```
11602 Вызывает assert( newWidth > 0 )
11603 Записывает в m_width значение newWidth
11604 Возвращает *this
```

<a id="sym-1781779"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11606 · function

```
Column && Catch::TextFlow::Column::width(size_t newWidth)
```

Границы Ctags · строки 11606–11610

```
11607 Вызывает assert( newWidth > 0 )
11608 Записывает в m_width значение newWidth
11609 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1781780"></a>

## Catch::TextFlow::Column::indent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11611 · function

```
Column & Catch::TextFlow::Column::indent(size_t newIndent)
```

Границы Ctags · строки 11611–11614

```
11612 Записывает в m_indent значение newIndent
11613 Возвращает *this
```

<a id="sym-1781781"></a>

## Catch::TextFlow::Column::indent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11615 · function

```
Column && Catch::TextFlow::Column::indent(size_t newIndent)
```

Границы Ctags · строки 11615–11618

```
11616 Записывает в m_indent значение newIndent
11617 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1781782"></a>

## Catch::TextFlow::Column::initialIndent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11619 · function

```
Column & Catch::TextFlow::Column::initialIndent(size_t newIndent)
```

Границы Ctags · строки 11619–11622

```
11620 Записывает в m_initialIndent значение newIndent
11621 Возвращает *this
```

<a id="sym-1781783"></a>

## Catch::TextFlow::Column::initialIndent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11623 · function

```
Column && Catch::TextFlow::Column::initialIndent(size_t newIndent)
```

Границы Ctags · строки 11623–11626

```
11624 Записывает в m_initialIndent значение newIndent
11625 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1781784"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11628 · function

```
size_t Catch::TextFlow::Column::width() const
```

AST · строки 11628–11628

```
11628 Возвращает m_width
```

<a id="sym-1781785"></a>

## Catch::TextFlow::Column::begin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11629 · function

```
const_iterator Catch::TextFlow::Column::begin() const
```

Возвращает результат const_iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11629–11629

```
11629 Возвращает const_iterator( *this )
```

<a id="sym-1781786"></a>

## Catch::TextFlow::Column::end

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11630 · function

```
const_iterator Catch::TextFlow::Column::end() const
```

AST · строки 11630–11632

```
11631 Возвращает { *this, const_iterator::EndTag{} }
```

<a id="sym-1781787"></a>

## Catch::TextFlow::Spacer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11642 · prototype

```
Column Catch::TextFlow::Spacer(size_t spaceWidth)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780169)

Комментарий исходника

```
! Creates a column that serves as an empty space of specific width
```

<a id="sym-1781788"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11656 · prototype

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns,EndTag)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780170)

<a id="sym-1781789"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11665 · prototype

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780171)

<a id="sym-1781790"></a>

## Catch::TextFlow::Columns::iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11667 · function

```
bool Catch::TextFlow::Columns::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 11667–11669

```
11668 Возвращает m_iterators == other.m_iterators
```

<a id="sym-1781791"></a>

## Catch::TextFlow::Columns::iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11670 · function

```
bool Catch::TextFlow::Columns::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 11670–11672

```
11671 Возвращает m_iterators != other.m_iterators
```

<a id="sym-1781792"></a>

## Catch::TextFlow::Columns::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11673 · prototype

```
std::string Catch::TextFlow::Columns::iterator::operator *() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780172)

<a id="sym-1781793"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11674 · prototype

```
iterator & Catch::TextFlow::Columns::iterator::operator ++()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780173)

<a id="sym-1781794"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11675 · prototype

```
iterator Catch::TextFlow::Columns::iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780174)

<a id="sym-1781795"></a>

## Catch::TextFlow::Columns::begin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11679 · function

```
iterator Catch::TextFlow::Columns::begin() const
```

Возвращает результат iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11679–11679

```
11679 Возвращает iterator( *this )
```

<a id="sym-1781796"></a>

## Catch::TextFlow::Columns::end

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11680 · function

```
iterator Catch::TextFlow::Columns::end() const
```

AST · строки 11680–11680

```
11680 Возвращает { *this, iterator::EndTag() }
```

<a id="sym-1781797"></a>

## Catch::to_string

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11704 · function

```
std::string Catch::to_string(T const & t)
```

AST · строки 11704–11712

```
11705 Ветка препроцессора — #if defined(CATCH_CONFIG_CPP11_TO_STRING)
11706   Возвращает std::to_string(t)
11707   Ветка препроцессора — #else
11708     Объявляет — ReusableStringStream rss;
11709     Операция — rss << t
11710     Возвращает rss.str()
```

<a id="sym-1781798"></a>

## Catch::uncaught_exceptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11722 · prototype

```
bool Catch::uncaught_exceptions()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780182)

<a id="sym-1781799"></a>

## Catch::Detail::Unreachable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11756 · function

```
void Catch::Detail::Unreachable()
```

AST · строки 11756–11769

```
11757 Ветка препроцессора — # if defined( NDEBUG )
11758   Ветка препроцессора — # if defined( _MSC_VER ) && !defined( __clang__ )
11759     Вызывает __assume( false )
11760     Ветка препроцессора — # elif defined( __GNUC__ )
11761       Вызывает __builtin_unreachable()
11762       Ветка препроцессора — # else // vv platform without known optimization hint
11763         Вызывает std::terminate()
11765   Ветка препроцессора — # else // ^^ NDEBUG
11767     Вызывает std::terminate()
```

<a id="sym-1781800"></a>

## Catch::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11794 · function

```
XmlFormatting Catch::operator |(XmlFormatting lhs,XmlFormatting rhs)
```

AST · строки 11794–11797

```
11795 Возвращает static_cast<XmlFormatting>( static_cast<std::uint8_t>( lhs ) | static_cast<std::uint8_t>( rhs ) )
```

<a id="sym-1781801"></a>

## Catch::operator &

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11799 · function

```
XmlFormatting Catch::operator &(XmlFormatting lhs,XmlFormatting rhs)
```

AST · строки 11799–11802

```
11800 Возвращает static_cast<XmlFormatting>( static_cast<std::uint8_t>( lhs ) & static_cast<std::uint8_t>( rhs ) )
```

<a id="sym-1781802"></a>

## Catch::XmlEncode::XmlEncode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11815 · function

```
Catch::XmlEncode::XmlEncode(StringRef str,ForWhat forWhat=ForTextNodes)
```

AST · строки 11815–11816

```
11815 Инициализирует — : m_str( str ), m_forWhat( forWhat )
11816 Пустое тело функции.
```

<a id="sym-1781803"></a>

## Catch::XmlEncode::encodeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11819 · prototype

```
void Catch::XmlEncode::encodeTo(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780191)

<a id="sym-1781804"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11833 · prototype

```
Catch::XmlWriter::ScopedElement::ScopedElement(XmlWriter * writer,XmlFormatting fmt)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780194)

<a id="sym-1781805"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11835 · prototype

```
Catch::XmlWriter::ScopedElement::ScopedElement(ScopedElement && other)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780195)

<a id="sym-1781806"></a>

## Catch::XmlWriter::ScopedElement::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11836 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::operator =(ScopedElement && other)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780196)

<a id="sym-1781807"></a>

## Catch::XmlWriter::ScopedElement::~ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11838 · prototype

```
Catch::XmlWriter::ScopedElement::~ScopedElement()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780197)

<a id="sym-1781808"></a>

## Catch::XmlWriter::ScopedElement::writeText

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11841 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeText(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780198)

<a id="sym-1781809"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11845 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,StringRef attribute)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780199)

<a id="sym-1781810"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11854 · function

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,T const & attribute)
```

Границы Ctags · строки 11854–11858

```
11856 Вызывает m_writer->writeAttribute( name, attribute )
11857 Возвращает *this
```

<a id="sym-1781811"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11865 · prototype

```
Catch::XmlWriter::XmlWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780200)

<a id="sym-1781812"></a>

## Catch::XmlWriter::~XmlWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11866 · prototype

```
Catch::XmlWriter::~XmlWriter()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780201)

<a id="sym-1781813"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11868 · prototype

```
Catch::XmlWriter::XmlWriter(XmlWriter const &)
```

Явное объявление · строки 11868–11868

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781814"></a>

## Catch::XmlWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11869 · prototype

```
XmlWriter & Catch::XmlWriter::operator =(XmlWriter const &)
```

Явное объявление · строки 11869–11869

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781815"></a>

## Catch::XmlWriter::startElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11871 · prototype

```
XmlWriter & Catch::XmlWriter::startElement(std::string const & name,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780202)

<a id="sym-1781816"></a>

## Catch::XmlWriter::scopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11873 · prototype

```
ScopedElement Catch::XmlWriter::scopedElement(std::string const & name,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780203)

<a id="sym-1781817"></a>

## Catch::XmlWriter::endElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11875 · prototype

```
XmlWriter & Catch::XmlWriter::endElement(XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780204)

<a id="sym-1781818"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11878 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,StringRef attribute)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780205)

Комментарий исходника

```
! The attribute content is XML-encoded
```

<a id="sym-1781819"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11881 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,bool attribute)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780206)

Комментарий исходника

```
! Writes the attribute as "true/false"
```

<a id="sym-1781820"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11884 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,char const * attribute)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780207)

Комментарий исходника

```
! The attribute content is XML-encoded
```

<a id="sym-1781821"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11895 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,T const & attribute)
```

Границы Ctags · строки 11895–11899

```
11896 Объявляет — ReusableStringStream rss;
11897 Операция — rss << attribute
11898 Возвращает writeAttribute( name, rss.str() )
```

<a id="sym-1781822"></a>

## Catch::XmlWriter::writeText

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11902 · prototype

```
XmlWriter & Catch::XmlWriter::writeText(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780208)

Комментарий исходника

```
! Writes escaped `text` in a element
```

<a id="sym-1781823"></a>

## Catch::XmlWriter::writeComment

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11907 · prototype

```
XmlWriter & Catch::XmlWriter::writeComment(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780209)

Комментарий исходника

```
! Writes XML comment as "<!-- text -->"
```

<a id="sym-1781824"></a>

## Catch::XmlWriter::writeStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11911 · prototype

```
void Catch::XmlWriter::writeStylesheetRef(StringRef url)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780210)

<a id="sym-1781825"></a>

## Catch::XmlWriter::ensureTagClosed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11913 · prototype

```
void Catch::XmlWriter::ensureTagClosed()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780211)

<a id="sym-1781826"></a>

## Catch::XmlWriter::applyFormatting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11917 · prototype

```
void Catch::XmlWriter::applyFormatting(XmlFormatting fmt)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780212)

<a id="sym-1781827"></a>

## Catch::XmlWriter::writeDeclaration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11919 · prototype

```
void Catch::XmlWriter::writeDeclaration()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780213)

<a id="sym-1781828"></a>

## Catch::XmlWriter::newlineIfNecessary

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11921 · prototype

```
void Catch::XmlWriter::newlineIfNecessary()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780214)

<a id="sym-1781829"></a>

## Catch::MatchExpr::MatchExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11980 · function

```
Catch::MatchExpr::MatchExpr(ArgT && arg,MatcherT const & matcher)
```

AST · строки 11980–11984

```
11981 Инициализирует — : ITransientExpression{ true, matcher.match( arg ) }, // not forwarding arg here on purpose m_arg( CATCH_FORWARD(arg) ), m_matcher( matcher )
11984 Пустое тело функции.
```

<a id="sym-1781830"></a>

## Catch::MatchExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 11986 · function

```
void Catch::MatchExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 11986–11990

```
11987 Операция — os << Catch::Detail::stringify( m_arg ) << ' ' << m_matcher.toString()
```

<a id="sym-1781831"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12007 · prototype

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,StringMatcher const & matcher)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780277)

<a id="sym-1781832"></a>

## Catch::makeMatchExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12011 · function

```
MatchExpr<ArgT,MatcherT> Catch::makeMatchExpr(ArgT && arg,MatcherT const & matcher)
```

AST · строки 12011–12013

```
12012 Возвращает MatchExpr<ArgT, MatcherT>( CATCH_FORWARD(arg), matcher )
```

<a id="sym-1781833"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12063 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase()
```

Явное объявление · строки 12063–12063

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781834"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12065 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase(MatcherUntypedBase const &)
```

Явное объявление · строки 12065–12065

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781835"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12066 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase(MatcherUntypedBase &&)
```

Явное объявление · строки 12066–12066

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781836"></a>

## Catch::Matchers::MatcherUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12068 · prototype

```
MatcherUntypedBase & Catch::Matchers::MatcherUntypedBase::operator =(MatcherUntypedBase const &)
```

Явное объявление · строки 12068–12068

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781837"></a>

## Catch::Matchers::MatcherUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12069 · prototype

```
MatcherUntypedBase & Catch::Matchers::MatcherUntypedBase::operator =(MatcherUntypedBase &&)
```

Явное объявление · строки 12069–12069

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781838"></a>

## Catch::Matchers::MatcherUntypedBase::toString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12071 · prototype

```
std::string Catch::Matchers::MatcherUntypedBase::toString() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780215)

<a id="sym-1781839"></a>

## Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12074 · prototype

```
Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1781840"></a>

## Catch::Matchers::MatcherUntypedBase::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12075 · prototype

```
std::string Catch::Matchers::MatcherUntypedBase::describe() const
```

Явное объявление · строки 12075–12075

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781841"></a>

## Catch::Matchers::MatcherBase::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12083 · prototype

```
bool Catch::Matchers::MatcherBase::match(T const & arg) const
```

Явное объявление · строки 12083–12083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1781842"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12093 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf()
```

Явное объявление · строки 12093–12093

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781843"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12094 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf(MatchAllOf const &)
```

Явное объявление · строки 12094–12094

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781844"></a>

## Catch::Matchers::Detail::MatchAllOf::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12095 · prototype

```
MatchAllOf & Catch::Matchers::Detail::MatchAllOf::operator =(MatchAllOf const &)
```

Явное объявление · строки 12095–12095

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781845"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12096 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf(MatchAllOf &&)
```

Явное объявление · строки 12096–12096

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781846"></a>

## Catch::Matchers::Detail::MatchAllOf::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12097 · prototype

```
MatchAllOf & Catch::Matchers::Detail::MatchAllOf::operator =(MatchAllOf &&)
```

Явное объявление · строки 12097–12097

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781847"></a>

## Catch::Matchers::Detail::MatchAllOf::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12100 · function

```
bool Catch::Matchers::Detail::MatchAllOf::match(ArgT const & arg) const
```

AST · строки 12100–12106

```
12101 Перебор — for( auto matcher : m_matchers )
12102   Если (!matcher->match(arg))
12103     Возвращает false
12105 Возвращает true
```

<a id="sym-1781848"></a>

## Catch::Matchers::Detail::MatchAllOf::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12107 · function

```
std::string Catch::Matchers::Detail::MatchAllOf::describe() const
```

AST · строки 12107–12121

```
12108 Объявляет — std::string description;
12109 Вызывает description.reserve( 4 + m_matchers.size()*32 )
12110 Обновляет description операцией += с "( "
12111 Объявляет — bool first = true;
12112 Перебор — for( auto matcher : m_matchers )
12113   Если ( first )
12114     Записывает в first значение false
12115   Иначе
12116     Обновляет description операцией += с " and "
12117   Обновляет description операцией += с matcher->toString()
12119 Обновляет description операцией += с " )"
12120 Возвращает description
```

<a id="sym-1781849"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12123 · function

```
MatchAllOf Catch::Matchers::Detail::operator &&(MatchAllOf && lhs,MatcherBase<ArgT> const & rhs)
```

AST · строки 12123–12126

```
12124 Вызывает lhs.m_matchers.push_back(&rhs)
12125 Возвращает CATCH_MOVE(lhs)
```

<a id="sym-1781850"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12127 · function

```
MatchAllOf Catch::Matchers::Detail::operator &&(MatcherBase<ArgT> const & lhs,MatchAllOf && rhs)
```

AST · строки 12127–12130

```
12128 Вызывает rhs.m_matchers.insert(rhs.m_matchers.begin(), &lhs)
12129 Возвращает CATCH_MOVE(rhs)
```

<a id="sym-1781851"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12136 · prototype

```
MatchAllOf<ArgT> Catch::Matchers::Detail::operator &&(MatchAllOf<ArgT> const & lhs,MatcherBase<ArgT> const & rhs)
```

Явное объявление · строки 12136–12136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781852"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12140 · prototype

```
MatchAllOf<ArgT> Catch::Matchers::Detail::operator &&(MatcherBase<ArgT> const & lhs,MatchAllOf<ArgT> const & rhs)
```

Явное объявление · строки 12140–12140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781853"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12146 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf()
```

Явное объявление · строки 12146–12146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781854"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12147 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf(MatchAnyOf const &)
```

Явное объявление · строки 12147–12147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781855"></a>

## Catch::Matchers::Detail::MatchAnyOf::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12148 · prototype

```
MatchAnyOf & Catch::Matchers::Detail::MatchAnyOf::operator =(MatchAnyOf const &)
```

Явное объявление · строки 12148–12148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781856"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12149 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf(MatchAnyOf &&)
```

Явное объявление · строки 12149–12149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781857"></a>

## Catch::Matchers::Detail::MatchAnyOf::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12150 · prototype

```
MatchAnyOf & Catch::Matchers::Detail::MatchAnyOf::operator =(MatchAnyOf &&)
```

Явное объявление · строки 12150–12150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781858"></a>

## Catch::Matchers::Detail::MatchAnyOf::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12152 · function

```
bool Catch::Matchers::Detail::MatchAnyOf::match(ArgT const & arg) const
```

AST · строки 12152–12158

```
12153 Перебор — for( auto matcher : m_matchers )
12154   Если (matcher->match(arg))
12155     Возвращает true
12157 Возвращает false
```

<a id="sym-1781859"></a>

## Catch::Matchers::Detail::MatchAnyOf::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12159 · function

```
std::string Catch::Matchers::Detail::MatchAnyOf::describe() const
```

AST · строки 12159–12173

```
12160 Объявляет — std::string description;
12161 Вызывает description.reserve( 4 + m_matchers.size()*32 )
12162 Обновляет description операцией += с "( "
12163 Объявляет — bool first = true;
12164 Перебор — for( auto matcher : m_matchers )
12165   Если ( first )
12166     Записывает в first значение false
12167   Иначе
12168     Обновляет description операцией += с " or "
12169   Обновляет description операцией += с matcher->toString()
12171 Обновляет description операцией += с " )"
12172 Возвращает description
```

<a id="sym-1781860"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12175 · function

```
MatchAnyOf Catch::Matchers::Detail::operator ||(MatchAnyOf && lhs,MatcherBase<ArgT> const & rhs)
```

AST · строки 12175–12178

```
12176 Вызывает lhs.m_matchers.push_back(&rhs)
12177 Возвращает CATCH_MOVE(lhs)
```

<a id="sym-1781861"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12179 · function

```
MatchAnyOf Catch::Matchers::Detail::operator ||(MatcherBase<ArgT> const & lhs,MatchAnyOf && rhs)
```

AST · строки 12179–12182

```
12180 Вызывает rhs.m_matchers.insert(rhs.m_matchers.begin(), &lhs)
12181 Возвращает CATCH_MOVE(rhs)
```

<a id="sym-1781862"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12188 · prototype

```
MatchAnyOf<ArgT> Catch::Matchers::Detail::operator ||(MatchAnyOf<ArgT> const & lhs,MatcherBase<ArgT> const & rhs)
```

Явное объявление · строки 12188–12188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781863"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12192 · prototype

```
MatchAnyOf<ArgT> Catch::Matchers::Detail::operator ||(MatcherBase<ArgT> const & lhs,MatchAnyOf<ArgT> const & rhs)
```

Явное объявление · строки 12192–12192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781864"></a>

## Catch::Matchers::Detail::MatchNotOf::MatchNotOf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12199 · function

```
Catch::Matchers::Detail::MatchNotOf::MatchNotOf(MatcherBase<ArgT> const & underlyingMatcher)
```

AST · строки 12199–12201

```
12199 Инициализирует — : m_underlyingMatcher( underlyingMatcher )
12201 Пустое тело функции.
```

<a id="sym-1781865"></a>

## Catch::Matchers::Detail::MatchNotOf::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12203 · function

```
bool Catch::Matchers::Detail::MatchNotOf::match(ArgT const & arg) const
```

AST · строки 12203–12205

```
12204 Возвращает !m_underlyingMatcher.match( arg )
```

<a id="sym-1781866"></a>

## Catch::Matchers::Detail::MatchNotOf::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12207 · function

```
std::string Catch::Matchers::Detail::MatchNotOf::describe() const
```

AST · строки 12207–12209

```
12208 Возвращает "not " + m_underlyingMatcher.toString()
```

<a id="sym-1781867"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12215 · function

```
Detail::MatchAllOf<T> Catch::Matchers::operator &&(MatcherBase<T> const & lhs,MatcherBase<T> const & rhs)
```

AST · строки 12215–12217

```
12216 Возвращает Detail::MatchAllOf<T>{} && lhs && rhs
```

<a id="sym-1781868"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12219 · function

```
Detail::MatchAnyOf<T> Catch::Matchers::operator ||(MatcherBase<T> const & lhs,MatcherBase<T> const & rhs)
```

AST · строки 12219–12221

```
12220 Возвращает Detail::MatchAnyOf<T>{} || lhs || rhs
```

<a id="sym-1781869"></a>

## Catch::Matchers::operator !

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12224 · function

```
Detail::MatchNotOf<T> Catch::Matchers::operator !(MatcherBase<T> const & matcher)
```

AST · строки 12224–12226

```
12225 Возвращает Detail::MatchNotOf<T>{ matcher }
```

<a id="sym-1781870"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12299 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase()
```

Явное объявление · строки 12299–12299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781871"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12302 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase(MatcherGenericBase const &)
```

Явное объявление · строки 12302–12302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781872"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12303 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase(MatcherGenericBase &&)
```

Явное объявление · строки 12303–12303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781873"></a>

## Catch::Matchers::MatcherGenericBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12305 · prototype

```
MatcherGenericBase & Catch::Matchers::MatcherGenericBase::operator =(MatcherGenericBase const &)
```

Явное объявление · строки 12305–12305

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781874"></a>

## Catch::Matchers::MatcherGenericBase::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12306 · prototype

```
MatcherGenericBase & Catch::Matchers::MatcherGenericBase::operator =(MatcherGenericBase &&)
```

Явное объявление · строки 12306–12306

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781875"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12312 · function

```
std::array<void const *,N+M> Catch::Matchers::Detail::array_cat(std::array<void const *,N> && lhs,std::array<void const *,M> && rhs)
```

AST · строки 12312–12317

```
12313 Объявляет — std::array<void const*, N + M> arr{};
12314 Вызывает std::copy_n(lhs.begin(), N, arr.begin())
12315 Вызывает std::copy_n(rhs.begin(), M, arr.begin() + N)
12316 Возвращает arr
```

<a id="sym-1781876"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12320 · function

```
std::array<void const *,N+1> Catch::Matchers::Detail::array_cat(std::array<void const *,N> && lhs,void const * rhs)
```

AST · строки 12320–12325

```
12321 Объявляет — std::array<void const*, N+1> arr{};
12322 Вызывает std::copy_n(lhs.begin(), N, arr.begin())
12323 Записывает в arr[N] значение rhs
12324 Возвращает arr
```

<a id="sym-1781877"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12328 · function

```
std::array<void const *,N+1> Catch::Matchers::Detail::array_cat(void const * lhs,std::array<void const *,N> && rhs)
```

AST · строки 12328–12332

```
12329 Объявляет — std::array<void const*, N + 1> arr{ {lhs} };
12330 Вызывает std::copy_n(rhs.begin(), N, arr.begin() + 1)
12331 Возвращает arr
```

<a id="sym-1781878"></a>

## Catch::Matchers::Detail::match_all_of

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12351 · function

```
bool Catch::Matchers::Detail::match_all_of(Arg &&,std::array<void const *,N> const &,std::index_sequence<>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12351–12353

```
12352 Возвращает true
```

<a id="sym-1781879"></a>

## Catch::Matchers::Detail::match_all_of

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12356 · function

```
bool Catch::Matchers::Detail::match_all_of(Arg && arg,std::array<void const *,N> const & matchers,std::index_sequence<Idx,Indices...>)
```

AST · строки 12356–12358

```
12357 Возвращает static_cast<T const*>(matchers[Idx])->match(arg) && match_all_of<MatcherTs...>(arg, matchers, std::index_sequence<Indices...>{})
```

<a id="sym-1781880"></a>

## Catch::Matchers::Detail::match_any_of

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12362 · function

```
bool Catch::Matchers::Detail::match_any_of(Arg &&,std::array<void const *,N> const &,std::index_sequence<>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12362–12364

```
12363 Возвращает false
```

<a id="sym-1781881"></a>

## Catch::Matchers::Detail::match_any_of

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12367 · function

```
bool Catch::Matchers::Detail::match_any_of(Arg && arg,std::array<void const *,N> const & matchers,std::index_sequence<Idx,Indices...>)
```

AST · строки 12367–12369

```
12368 Возвращает static_cast<T const*>(matchers[Idx])->match(arg) || match_any_of<MatcherTs...>(arg, matchers, std::index_sequence<Indices...>{})
```

<a id="sym-1781882"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12371 · prototype

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::string const * descriptions_begin,std::string const * descriptions_end)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780276)

<a id="sym-1781883"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12374 · function

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::array<void const *,sizeof...(MatcherTs)> const & matchers,std::index_sequence<Idx...>)
```

AST · строки 12374–12380

```
12375 Объявляет — std::array<std::string, sizeof...(MatcherTs)> descriptions {{ static_cast<MatcherTs const*>(matchers[Idx])->toString()... }};
12379 Возвращает describe_multi_matcher(combine, descriptions.data(), descriptions.data() + descriptions.size())
```

<a id="sym-1781884"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12386 · prototype

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatchAllOfGeneric const &)
```

Явное объявление · строки 12386–12386

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781885"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12387 · prototype

```
MatchAllOfGeneric & Catch::Matchers::Detail::MatchAllOfGeneric::operator =(MatchAllOfGeneric const &)
```

Явное объявление · строки 12387–12387

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781886"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12388 · prototype

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatchAllOfGeneric &&)
```

Явное объявление · строки 12388–12388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781887"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12389 · prototype

```
MatchAllOfGeneric & Catch::Matchers::Detail::MatchAllOfGeneric::operator =(MatchAllOfGeneric &&)
```

Явное объявление · строки 12389–12389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781888"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12391 · function

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatcherTs const &...matchers)
```

AST · строки 12391–12391

```
12391 Инициализирует — : m_matchers{ {std::addressof(matchers)...} }
12391 Пустое тело функции.
```

<a id="sym-1781889"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12392 · function

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(std::array<void const *,sizeof...(MatcherTs)> matchers)
```

AST · строки 12392–12392

```
12392 Инициализирует — : m_matchers{matchers}
12392 Пустое тело функции.
```

<a id="sym-1781890"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12395 · function

```
bool Catch::Matchers::Detail::MatchAllOfGeneric::match(Arg && arg) const
```

AST · строки 12395–12397

```
12396 Возвращает match_all_of<MatcherTs...>(arg, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1781891"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12399 · function

```
std::string Catch::Matchers::Detail::MatchAllOfGeneric::describe() const
```

AST · строки 12399–12401

```
12400 Возвращает describe_multi_matcher<MatcherTs...>(" and "_sr, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1781892"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12412 · function

```
MatchAllOfGeneric<MatcherTs...,MatchersRHS...> Catch::Matchers::Detail::operator &&(MatchAllOfGeneric<MatcherTs...> && lhs,MatchAllOfGeneric<MatchersRHS...> && rhs)
```

AST · строки 12412–12416

```
12415 Возвращает MatchAllOfGeneric<MatcherTs..., MatchersRHS...>{array_cat(CATCH_MOVE(lhs.m_matchers), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1781893"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12421 · function

```
std::enable_if_t<is_matcher_v<MatcherRHS>,MatchAllOfGeneric<MatcherTs...,MatcherRHS>> Catch::Matchers::Detail::operator &&(MatchAllOfGeneric<MatcherTs...> && lhs,MatcherRHS const & rhs)
```

Границы Ctags · строки 12421–12425

```
12424 Возвращает MatchAllOfGeneric<MatcherTs..., MatcherRHS>{array_cat(CATCH_MOVE(lhs.m_matchers), static_cast<void const*>(&rhs))}
```

<a id="sym-1781894"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12430 · function

```
std::enable_if_t<is_matcher_v<MatcherLHS>,MatchAllOfGeneric<MatcherLHS,MatcherTs...>> Catch::Matchers::Detail::operator &&(MatcherLHS const & lhs,MatchAllOfGeneric<MatcherTs...> && rhs)
```

Границы Ctags · строки 12430–12434

```
12433 Возвращает MatchAllOfGeneric<MatcherLHS, MatcherTs...>{array_cat(static_cast<void const*>(std::addressof(lhs)), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1781895"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12441 · prototype

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatchAnyOfGeneric const &)
```

Явное объявление · строки 12441–12441

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781896"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12442 · prototype

```
MatchAnyOfGeneric & Catch::Matchers::Detail::MatchAnyOfGeneric::operator =(MatchAnyOfGeneric const &)
```

Явное объявление · строки 12442–12442

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781897"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12443 · prototype

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatchAnyOfGeneric &&)
```

Явное объявление · строки 12443–12443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781898"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12444 · prototype

```
MatchAnyOfGeneric & Catch::Matchers::Detail::MatchAnyOfGeneric::operator =(MatchAnyOfGeneric &&)
```

Явное объявление · строки 12444–12444

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781899"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12446 · function

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatcherTs const &...matchers)
```

AST · строки 12446–12446

```
12446 Инициализирует — : m_matchers{ {std::addressof(matchers)...} }
12446 Пустое тело функции.
```

<a id="sym-1781900"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12447 · function

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(std::array<void const *,sizeof...(MatcherTs)> matchers)
```

AST · строки 12447–12447

```
12447 Инициализирует — : m_matchers{matchers}
12447 Пустое тело функции.
```

<a id="sym-1781901"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12450 · function

```
bool Catch::Matchers::Detail::MatchAnyOfGeneric::match(Arg && arg) const
```

AST · строки 12450–12452

```
12451 Возвращает match_any_of<MatcherTs...>(arg, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1781902"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12454 · function

```
std::string Catch::Matchers::Detail::MatchAnyOfGeneric::describe() const
```

AST · строки 12454–12456

```
12455 Возвращает describe_multi_matcher<MatcherTs...>(" or "_sr, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1781903"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12466 · function

```
MatchAnyOfGeneric<MatcherTs...,MatchersRHS...> Catch::Matchers::Detail::operator ||(MatchAnyOfGeneric<MatcherTs...> && lhs,MatchAnyOfGeneric<MatchersRHS...> && rhs)
```

AST · строки 12466–12470

```
12469 Возвращает MatchAnyOfGeneric<MatcherTs..., MatchersRHS...>{array_cat(CATCH_MOVE(lhs.m_matchers), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1781904"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12475 · function

```
std::enable_if_t<is_matcher_v<MatcherRHS>,MatchAnyOfGeneric<MatcherTs...,MatcherRHS>> Catch::Matchers::Detail::operator ||(MatchAnyOfGeneric<MatcherTs...> && lhs,MatcherRHS const & rhs)
```

Границы Ctags · строки 12475–12479

```
12478 Возвращает MatchAnyOfGeneric<MatcherTs..., MatcherRHS>{array_cat(CATCH_MOVE(lhs.m_matchers), static_cast<void const*>(std::addressof(rhs)))}
```

<a id="sym-1781905"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12484 · function

```
std::enable_if_t<is_matcher_v<MatcherLHS>,MatchAnyOfGeneric<MatcherLHS,MatcherTs...>> Catch::Matchers::Detail::operator ||(MatcherLHS const & lhs,MatchAnyOfGeneric<MatcherTs...> && rhs)
```

Границы Ctags · строки 12484–12488

```
12487 Возвращает MatchAnyOfGeneric<MatcherLHS, MatcherTs...>{array_cat(static_cast<void const*>(std::addressof(lhs)), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1781906"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12497 · prototype

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatchNotOfGeneric const &)
```

Явное объявление · строки 12497–12497

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1781907"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12498 · prototype

```
MatchNotOfGeneric & Catch::Matchers::Detail::MatchNotOfGeneric::operator =(MatchNotOfGeneric const &)
```

Явное объявление · строки 12498–12498

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1781908"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12499 · prototype

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatchNotOfGeneric &&)
```

Явное объявление · строки 12499–12499

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781909"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12500 · prototype

```
MatchNotOfGeneric & Catch::Matchers::Detail::MatchNotOfGeneric::operator =(MatchNotOfGeneric &&)
```

Явное объявление · строки 12500–12500

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1781910"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12502 · function

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatcherT const & matcher)
```

AST · строки 12502–12502

```
12502 Инициализирует — : m_matcher{matcher}
12502 Пустое тело функции.
```

<a id="sym-1781911"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12505 · function

```
bool Catch::Matchers::Detail::MatchNotOfGeneric::match(Arg && arg) const
```

AST · строки 12505–12507

```
12506 Возвращает !m_matcher.match(arg)
```

<a id="sym-1781912"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12509 · function

```
std::string Catch::Matchers::Detail::MatchNotOfGeneric::describe() const
```

AST · строки 12509–12511

```
12510 Возвращает "not " + m_matcher.toString()
```

<a id="sym-1781913"></a>

## Catch::Matchers::Detail::operator !

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12514 · function

```
MatcherT const & Catch::Matchers::Detail::operator !(MatchNotOfGeneric<MatcherT> const & matcher)
```

Границы Ctags · строки 12514–12516

```
12515 Возвращает matcher.m_matcher
```

<a id="sym-1781914"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12524 · function

```
std::enable_if_t<Detail::are_generic_matchers_v<MatcherLHS,MatcherRHS>,Detail::MatchAllOfGeneric<MatcherLHS,MatcherRHS>> Catch::Matchers::operator &&(MatcherLHS const & lhs,MatcherRHS const & rhs)
```

AST · строки 12524–12526

```
12525 Возвращает { lhs, rhs }
```

<a id="sym-1781915"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12530 · function

```
std::enable_if_t<Detail::are_generic_matchers_v<MatcherLHS,MatcherRHS>,Detail::MatchAnyOfGeneric<MatcherLHS,MatcherRHS>> Catch::Matchers::operator ||(MatcherLHS const & lhs,MatcherRHS const & rhs)
```

AST · строки 12530–12532

```
12531 Возвращает { lhs, rhs }
```

<a id="sym-1781916"></a>

## Catch::Matchers::operator !

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12537 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherT>,Detail::MatchNotOfGeneric<MatcherT>> Catch::Matchers::operator !(MatcherT const & matcher)
```

AST · строки 12537–12539

```
12538 Возвращает Detail::MatchNotOfGeneric<MatcherT>{matcher}
```

<a id="sym-1781917"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12545 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherLHS>,Detail::MatchAllOfGeneric<MatcherLHS,MatcherBase<ArgRHS>>> Catch::Matchers::operator &&(MatcherLHS const & lhs,MatcherBase<ArgRHS> const & rhs)
```

AST · строки 12545–12547

```
12546 Возвращает { lhs, rhs }
```

<a id="sym-1781918"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12551 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherRHS>,Detail::MatchAllOfGeneric<MatcherBase<ArgLHS>,MatcherRHS>> Catch::Matchers::operator &&(MatcherBase<ArgLHS> const & lhs,MatcherRHS const & rhs)
```

AST · строки 12551–12553

```
12552 Возвращает { lhs, rhs }
```

<a id="sym-1781919"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12557 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherLHS>,Detail::MatchAnyOfGeneric<MatcherLHS,MatcherBase<ArgRHS>>> Catch::Matchers::operator ||(MatcherLHS const & lhs,MatcherBase<ArgRHS> const & rhs)
```

AST · строки 12557–12559

```
12558 Возвращает { lhs, rhs }
```

<a id="sym-1781920"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12563 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherRHS>,Detail::MatchAnyOfGeneric<MatcherBase<ArgLHS>,MatcherRHS>> Catch::Matchers::operator ||(MatcherBase<ArgLHS> const & lhs,MatcherRHS const & rhs)
```

AST · строки 12563–12565

```
12564 Возвращает { lhs, rhs }
```

<a id="sym-1781921"></a>

## Catch::Matchers::IsEmptyMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12578 · function

```
bool Catch::Matchers::IsEmptyMatcher::match(RangeLike && rng) const
```

AST · строки 12578–12585

```
12579 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
12580   Объявляет — using Catch::Detail::empty;
12581   Ветка препроцессора — #else
12582     Объявляет — using std::empty;
12584 Возвращает empty(rng)
```

<a id="sym-1781922"></a>

## Catch::Matchers::IsEmptyMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12587 · prototype

```
std::string Catch::Matchers::IsEmptyMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780217)

<a id="sym-1781923"></a>

## Catch::Matchers::HasSizeMatcher::HasSizeMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12593 · function

```
Catch::Matchers::HasSizeMatcher::HasSizeMatcher(std::size_t target_size)
```

AST · строки 12593–12595

```
12593 Инициализирует — : m_target_size(target_size)
12595 Пустое тело функции.
```

<a id="sym-1781924"></a>

## Catch::Matchers::HasSizeMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12598 · function

```
bool Catch::Matchers::HasSizeMatcher::match(RangeLike && rng) const
```

AST · строки 12598–12605

```
12599 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
12600   Объявляет — using Catch::Detail::size;
12601   Ветка препроцессора — #else
12602     Объявляет — using std::size;
12604 Возвращает size(rng) == m_target_size
```

<a id="sym-1781925"></a>

## Catch::Matchers::HasSizeMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12607 · prototype

```
std::string Catch::Matchers::HasSizeMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780218)

<a id="sym-1781926"></a>

## Catch::Matchers::SizeMatchesMatcher::SizeMatchesMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12614 · function

```
Catch::Matchers::SizeMatchesMatcher::SizeMatchesMatcher(Matcher m)
```

AST · строки 12614–12616

```
12614 Инициализирует — : m_matcher(CATCH_MOVE(m))
12616 Пустое тело функции.
```

<a id="sym-1781927"></a>

## Catch::Matchers::SizeMatchesMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12619 · function

```
bool Catch::Matchers::SizeMatchesMatcher::match(RangeLike && rng) const
```

AST · строки 12619–12626

```
12620 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
12621   Объявляет — using Catch::Detail::size;
12622   Ветка препроцессора — #else
12623     Объявляет — using std::size;
12625 Возвращает m_matcher.match(size(rng))
```

<a id="sym-1781928"></a>

## Catch::Matchers::SizeMatchesMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12628 · function

```
std::string Catch::Matchers::SizeMatchesMatcher::describe() const
```

AST · строки 12628–12630

```
12629 Возвращает "size matches " + m_matcher.describe()
```

<a id="sym-1781929"></a>

## Catch::Matchers::IsEmpty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12635 · prototype

```
IsEmptyMatcher Catch::Matchers::IsEmpty()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780219)

Комментарий исходника

```
! Creates a matcher that accepts empty ranges/containers
```

<a id="sym-1781930"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12637 · prototype

```
HasSizeMatcher Catch::Matchers::SizeIs(std::size_t sz)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780220)

Комментарий исходника

```
! Creates a matcher that accepts ranges/containers with specific size
```

<a id="sym-1781931"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12640 · function

```
std::enable_if_t<Detail::is_matcher_v<Matcher>,SizeMatchesMatcher<Matcher>> Catch::Matchers::SizeIs(Matcher && m)
```

Границы Ctags · строки 12640–12642

```
12641 Возвращает SizeMatchesMatcher<Matcher>{CATCH_FORWARD(m)}
```

<a id="sym-1781932"></a>

## Catch::Matchers::ContainsElementMatcher::ContainsElementMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12666 · function

```
Catch::Matchers::ContainsElementMatcher::ContainsElementMatcher(T2 && target,Equality2 && predicate)
```

AST · строки 12666–12669

```
12666 Инициализирует — : m_desired(CATCH_FORWARD(target)), m_eq(CATCH_FORWARD(predicate))
12669 Пустое тело функции.
```

<a id="sym-1781933"></a>

## Catch::Matchers::ContainsElementMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12671 · function

```
std::string Catch::Matchers::ContainsElementMatcher::describe() const
```

AST · строки 12671–12673

```
12672 Возвращает "contains element " + Catch::Detail::stringify(m_desired)
```

<a id="sym-1781934"></a>

## Catch::Matchers::ContainsElementMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12676 · function

```
bool Catch::Matchers::ContainsElementMatcher::match(RangeLike && rng) const
```

AST · строки 12676–12681

```
12677 Перебор — for ( auto&& elem : rng )
12678   Если ( m_eq( elem, m_desired ) )
12678     Возвращает true
12680 Возвращает false
```

<a id="sym-1781935"></a>

## Catch::Matchers::ContainsMatcherMatcher::ContainsMatcherMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12692 · function

```
Catch::Matchers::ContainsMatcherMatcher::ContainsMatcherMatcher(Matcher matcher)
```

AST · строки 12692–12694

```
12692 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
12694 Пустое тело функции.
```

<a id="sym-1781936"></a>

## Catch::Matchers::ContainsMatcherMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12697 · function

```
bool Catch::Matchers::ContainsMatcherMatcher::match(RangeLike && rng) const
```

AST · строки 12697–12704

```
12698 Перебор — for (auto&& elem : rng)
12699   Если (m_matcher.match(elem))
12700     Возвращает true
12703 Возвращает false
```

<a id="sym-1781937"></a>

## Catch::Matchers::ContainsMatcherMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12706 · function

```
std::string Catch::Matchers::ContainsMatcherMatcher::describe() const
```

AST · строки 12706–12708

```
12707 Возвращает "contains element matching " + m_matcher.describe()
```

<a id="sym-1781938"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12718 · function

```
std::enable_if_t<!Detail::is_matcher_v<T>,ContainsElementMatcher<T,std::equal_to<>>> Catch::Matchers::Contains(T && elem)
```

Границы Ctags · строки 12718–12720

```
12719 Возвращает { CATCH_FORWARD(elem), std::equal_to<>{} }
```

<a id="sym-1781939"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12725 · function

```
std::enable_if_t<Detail::is_matcher_v<Matcher>,ContainsMatcherMatcher<Matcher>> Catch::Matchers::Contains(Matcher && matcher)
```

Границы Ctags · строки 12725–12727

```
12726 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1781940"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12735 · function

```
ContainsElementMatcher<T,Equality> Catch::Matchers::Contains(T && elem,Equality && eq)
```

AST · строки 12735–12737

```
12736 Возвращает { CATCH_FORWARD(elem), CATCH_FORWARD(eq) }
```

<a id="sym-1781941"></a>

## Catch::Matchers::ExceptionMessageMatcher::ExceptionMessageMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12756 · function

```
Catch::Matchers::ExceptionMessageMatcher::ExceptionMessageMatcher(std::string const & message)
```

AST · строки 12756–12758

```
12756 Инициализирует — : m_message(message)
12758 Пустое тело функции.
```

<a id="sym-1781942"></a>

## Catch::Matchers::ExceptionMessageMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12760 · prototype

```
bool Catch::Matchers::ExceptionMessageMatcher::match(std::exception const & ex) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780221)

<a id="sym-1781943"></a>

## Catch::Matchers::ExceptionMessageMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12762 · prototype

```
std::string Catch::Matchers::ExceptionMessageMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780222)

<a id="sym-1781944"></a>

## Catch::Matchers::Message

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12766 · prototype

```
ExceptionMessageMatcher Catch::Matchers::Message(std::string const & message)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780223)

Комментарий исходника

```
! Creates a matcher that checks whether a std derived exception has the provided message
```

<a id="sym-1781945"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::ExceptionMessageMatchesMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12774 · function

```
Catch::Matchers::ExceptionMessageMatchesMatcher::ExceptionMessageMatchesMatcher(StringMatcherType matcher)
```

AST · строки 12774–12775

```
12774 Инициализирует — : m_matcher( CATCH_MOVE( matcher ) )
12775 Пустое тело функции.
```

<a id="sym-1781946"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12777 · function

```
bool Catch::Matchers::ExceptionMessageMatchesMatcher::match(std::exception const & ex) const
```

AST · строки 12777–12779

```
12778 Возвращает m_matcher.match( ex.what() )
```

<a id="sym-1781947"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12781 · function

```
std::string Catch::Matchers::ExceptionMessageMatchesMatcher::describe() const
```

AST · строки 12781–12783

```
12782 Возвращает " matches \"" + m_matcher.describe() + '"'
```

<a id="sym-1781948"></a>

## Catch::Matchers::MessageMatches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12790 · function

```
ExceptionMessageMatchesMatcher<StringMatcherType> Catch::Matchers::MessageMatches(StringMatcherType && matcher)
```

AST · строки 12790–12792

```
12791 Возвращает { CATCH_FORWARD( matcher ) }
```

<a id="sym-1781949"></a>

## Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12813 · prototype

```
Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher(double target,double margin)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780228)

<a id="sym-1781950"></a>

## Catch::Matchers::WithinAbsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12814 · prototype

```
bool Catch::Matchers::WithinAbsMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780229)

<a id="sym-1781951"></a>

## Catch::Matchers::WithinAbsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12815 · prototype

```
std::string Catch::Matchers::WithinAbsMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780230)

<a id="sym-1781952"></a>

## Catch::Matchers::WithinAbs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12822 · prototype

```
WithinAbsMatcher Catch::Matchers::WithinAbs(double target,double margin)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780239)

Комментарий исходника

```
! Creates a matcher that accepts numbers within certain range of target
```

<a id="sym-1781953"></a>

## Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12828 · prototype

```
Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher(double target,uint64_t ulps,Detail::FloatingPointKind baseType)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780231)

<a id="sym-1781954"></a>

## Catch::Matchers::WithinUlpsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12831 · prototype

```
bool Catch::Matchers::WithinUlpsMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780232)

<a id="sym-1781955"></a>

## Catch::Matchers::WithinUlpsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12832 · prototype

```
std::string Catch::Matchers::WithinUlpsMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780233)

<a id="sym-1781956"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12840 · prototype

```
WithinUlpsMatcher Catch::Matchers::WithinULP(double target,uint64_t maxUlpDiff)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780237)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain ULP range of target
```

<a id="sym-1781957"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12842 · prototype

```
WithinUlpsMatcher Catch::Matchers::WithinULP(float target,uint64_t maxUlpDiff)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780238)

Комментарий исходника

```
! Creates a matcher that accepts floats within certain ULP range of target
```

<a id="sym-1781958"></a>

## Catch::Matchers::WithinRelMatcher::WithinRelMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12854 · prototype

```
Catch::Matchers::WithinRelMatcher::WithinRelMatcher(double target,double epsilon)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780234)

<a id="sym-1781959"></a>

## Catch::Matchers::WithinRelMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12855 · prototype

```
bool Catch::Matchers::WithinRelMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780235)

<a id="sym-1781960"></a>

## Catch::Matchers::WithinRelMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12856 · prototype

```
std::string Catch::Matchers::WithinRelMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780236)

<a id="sym-1781961"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12863 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(double target,double eps)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780240)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain relative range of target
```

<a id="sym-1781962"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12865 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(double target)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780241)

Комментарий исходника

```
! Creates a matcher that accepts doubles within 100*DBL_EPS relative range of target
```

<a id="sym-1781963"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12867 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(float target,float eps)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780242)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain relative range of target
```

<a id="sym-1781964"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12869 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(float target)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780243)

Комментарий исходника

```
! Creates a matcher that accepts floats within 100*FLT_EPS relative range of target
```

<a id="sym-1781965"></a>

## Catch::Matchers::IsNaNMatcher::IsNaNMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12875 · prototype

```
Catch::Matchers::IsNaNMatcher::IsNaNMatcher()
```

Явное объявление · строки 12875–12875

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1781966"></a>

## Catch::Matchers::IsNaNMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12876 · prototype

```
bool Catch::Matchers::IsNaNMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780244)

<a id="sym-1781967"></a>

## Catch::Matchers::IsNaNMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12877 · prototype

```
std::string Catch::Matchers::IsNaNMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780245)

<a id="sym-1781968"></a>

## Catch::Matchers::IsNaN

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12880 · prototype

```
IsNaNMatcher Catch::Matchers::IsNaN()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780246)

<a id="sym-1781969"></a>

## Catch::Matchers::Detail::finalizeDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12898 · prototype

```
std::string Catch::Matchers::Detail::finalizeDescription(const std::string & desc)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780247)

<a id="sym-1781970"></a>

## Catch::Matchers::PredicateMatcher::PredicateMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12907 · function

```
Catch::Matchers::PredicateMatcher::PredicateMatcher(Predicate && elem,std::string const & descr)
```

AST · строки 12907–12910

```
12908 Инициализирует — :m_predicate(CATCH_FORWARD(elem)), m_description(Detail::finalizeDescription(descr))
12910 Пустое тело функции.
```

<a id="sym-1781971"></a>

## Catch::Matchers::PredicateMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12912 · function

```
bool Catch::Matchers::PredicateMatcher::match(T const & item) const
```

Возвращает результат m_predicate с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12912–12914

```
12913 Возвращает m_predicate(item)
```

<a id="sym-1781972"></a>

## Catch::Matchers::PredicateMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12916 · function

```
std::string Catch::Matchers::PredicateMatcher::describe() const
```

AST · строки 12916–12918

```
12917 Возвращает m_description
```

<a id="sym-1781973"></a>

## Catch::Matchers::Predicate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12927 · function

```
PredicateMatcher<T,Pred> Catch::Matchers::Predicate(Pred && predicate,std::string const & description="")
```

AST · строки 12927–12931

```
12928 Операция — static_assert(is_callable<Pred(T)>::value, "Predicate not callable with argument T");
12929 Операция — static_assert(std::is_same<bool, FunctionReturnType<Pred, T>>::value, "Predicate does not return bool");
12930 Возвращает PredicateMatcher<T, Pred>(CATCH_FORWARD(predicate), description)
```

<a id="sym-1781974"></a>

## Catch::Matchers::AllMatchMatcher::AllMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12950 · function

```
Catch::Matchers::AllMatchMatcher::AllMatchMatcher(Matcher matcher)
```

AST · строки 12950–12952

```
12950 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
12952 Пустое тело функции.
```

<a id="sym-1781975"></a>

## Catch::Matchers::AllMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12954 · function

```
std::string Catch::Matchers::AllMatchMatcher::describe() const
```

AST · строки 12954–12956

```
12955 Возвращает "all match " + m_matcher.describe()
```

<a id="sym-1781976"></a>

## Catch::Matchers::AllMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12959 · function

```
bool Catch::Matchers::AllMatchMatcher::match(RangeLike && rng) const
```

AST · строки 12959–12966

```
12960 Перебор — for (auto&& elem : rng)
12961   Если (!m_matcher.match(elem))
12962     Возвращает false
12965 Возвращает true
```

<a id="sym-1781977"></a>

## Catch::Matchers::NoneMatchMatcher::NoneMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12974 · function

```
Catch::Matchers::NoneMatchMatcher::NoneMatchMatcher(Matcher matcher)
```

AST · строки 12974–12976

```
12974 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
12976 Пустое тело функции.
```

<a id="sym-1781978"></a>

## Catch::Matchers::NoneMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12978 · function

```
std::string Catch::Matchers::NoneMatchMatcher::describe() const
```

AST · строки 12978–12980

```
12979 Возвращает "none match " + m_matcher.describe()
```

<a id="sym-1781979"></a>

## Catch::Matchers::NoneMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12983 · function

```
bool Catch::Matchers::NoneMatchMatcher::match(RangeLike && rng) const
```

AST · строки 12983–12990

```
12984 Перебор — for (auto&& elem : rng)
12985   Если (m_matcher.match(elem))
12986     Возвращает false
12989 Возвращает true
```

<a id="sym-1781980"></a>

## Catch::Matchers::AnyMatchMatcher::AnyMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 12998 · function

```
Catch::Matchers::AnyMatchMatcher::AnyMatchMatcher(Matcher matcher)
```

AST · строки 12998–13000

```
12998 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
13000 Пустое тело функции.
```

<a id="sym-1781981"></a>

## Catch::Matchers::AnyMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13002 · function

```
std::string Catch::Matchers::AnyMatchMatcher::describe() const
```

AST · строки 13002–13004

```
13003 Возвращает "any match " + m_matcher.describe()
```

<a id="sym-1781982"></a>

## Catch::Matchers::AnyMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13007 · function

```
bool Catch::Matchers::AnyMatchMatcher::match(RangeLike && rng) const
```

AST · строки 13007–13014

```
13008 Перебор — for (auto&& elem : rng)
13009   Если (m_matcher.match(elem))
13010     Возвращает true
13013 Возвращает false
```

<a id="sym-1781983"></a>

## Catch::Matchers::AllTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13020 · prototype

```
std::string Catch::Matchers::AllTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780248)

<a id="sym-1781984"></a>

## Catch::Matchers::AllTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13023 · function

```
bool Catch::Matchers::AllTrueMatcher::match(RangeLike && rng) const
```

AST · строки 13023–13030

```
13024 Перебор — for (auto&& elem : rng)
13025   Если (!elem)
13026     Возвращает false
13029 Возвращает true
```

<a id="sym-1781985"></a>

## Catch::Matchers::NoneTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13036 · prototype

```
std::string Catch::Matchers::NoneTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780250)

<a id="sym-1781986"></a>

## Catch::Matchers::NoneTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13039 · function

```
bool Catch::Matchers::NoneTrueMatcher::match(RangeLike && rng) const
```

AST · строки 13039–13046

```
13040 Перебор — for (auto&& elem : rng)
13041   Если (elem)
13042     Возвращает false
13045 Возвращает true
```

<a id="sym-1781987"></a>

## Catch::Matchers::AnyTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13052 · prototype

```
std::string Catch::Matchers::AnyTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780252)

<a id="sym-1781988"></a>

## Catch::Matchers::AnyTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13055 · function

```
bool Catch::Matchers::AnyTrueMatcher::match(RangeLike && rng) const
```

AST · строки 13055–13062

```
13056 Перебор — for (auto&& elem : rng)
13057   Если (elem)
13058     Возвращает true
13061 Возвращает false
```

<a id="sym-1781989"></a>

## Catch::Matchers::AllMatch

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13067 · function

```
AllMatchMatcher<Matcher> Catch::Matchers::AllMatch(Matcher && matcher)
```

AST · строки 13067–13069

```
13068 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1781990"></a>

## Catch::Matchers::NoneMatch

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13073 · function

```
NoneMatchMatcher<Matcher> Catch::Matchers::NoneMatch(Matcher && matcher)
```

AST · строки 13073–13075

```
13074 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1781991"></a>

## Catch::Matchers::AnyMatch

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13079 · function

```
AnyMatchMatcher<Matcher> Catch::Matchers::AnyMatch(Matcher && matcher)
```

AST · строки 13079–13081

```
13080 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1781992"></a>

## Catch::Matchers::AllTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13084 · prototype

```
AllTrueMatcher Catch::Matchers::AllTrue()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780249)

Комментарий исходника

```
Creates a matcher that checks whether all elements in a range are true
```

<a id="sym-1781993"></a>

## Catch::Matchers::NoneTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13087 · prototype

```
NoneTrueMatcher Catch::Matchers::NoneTrue()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780251)

Комментарий исходника

```
Creates a matcher that checks whether no element in a range is true
```

<a id="sym-1781994"></a>

## Catch::Matchers::AnyTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13090 · prototype

```
AnyTrueMatcher Catch::Matchers::AnyTrue()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780253)

Комментарий исходника

```
Creates a matcher that checks whether any element in a range is true
```

<a id="sym-1781995"></a>

## Catch::Matchers::RangeEqualsMatcher::RangeEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13118 · function

```
Catch::Matchers::RangeEqualsMatcher::RangeEqualsMatcher(TargetRangeLike2 && range,Equality2 && predicate)
```

AST · строки 13118–13121

```
13119 Инициализирует — : m_desired( CATCH_FORWARD( range ) ), m_predicate( CATCH_FORWARD( predicate ) )
13121 Пустое тело функции.
```

<a id="sym-1781996"></a>

## Catch::Matchers::RangeEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13125 · function

```
bool Catch::Matchers::RangeEqualsMatcher::match(RangeLike && rng) const
```

AST · строки 13125–13139

```
13126 Объявляет — auto rng_start = begin( rng );
13127 Объявляет — const auto rng_end = end( rng );
13128 Объявляет — auto target_start = begin( m_desired );
13129 Объявляет — const auto target_end = end( m_desired );
13131 Цикл с условием — while (rng_start != rng_end && target_start != target_end)
13132   Если (!m_predicate(*rng_start, *target_start))
13133     Возвращает false
13135   Операция — ++rng_start
13136   Операция — ++target_start
13138 Возвращает rng_start == rng_end && target_start == target_end
```

<a id="sym-1781997"></a>

## Catch::Matchers::RangeEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13141 · function

```
std::string Catch::Matchers::RangeEqualsMatcher::describe() const
```

AST · строки 13141–13143

```
13142 Возвращает "elements are " + Catch::Detail::stringify( m_desired )
```

<a id="sym-1781998"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::UnorderedRangeEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13158 · function

```
Catch::Matchers::UnorderedRangeEqualsMatcher::UnorderedRangeEqualsMatcher(TargetRangeLike2 && range,Equality2 && predicate)
```

AST · строки 13158–13161

```
13159 Инициализирует — : m_desired( CATCH_FORWARD( range ) ), m_predicate( CATCH_FORWARD( predicate ) )
13161 Пустое тело функции.
```

<a id="sym-1781999"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13165 · function

```
bool Catch::Matchers::UnorderedRangeEqualsMatcher::match(RangeLike && rng) const
```

AST · строки 13165–13173

```
13166 Объявляет — using std::begin;
13167 Объявляет — using std::end;
13168 Возвращает Catch::Detail::is_permutation( begin( m_desired ), end( m_desired ), begin( rng ), end( rng ), m_predicate )
```

<a id="sym-1782000"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13175 · function

```
std::string Catch::Matchers::UnorderedRangeEqualsMatcher::describe() const
```

AST · строки 13175–13178

```
13176 Возвращает "unordered elements are " + ::Catch::Detail::stringify( m_desired )
```

