# Записи 1756001–1757000

[По модулям](README.md) · [Предыдущий том](symbols-1756.md) · [Следующий том](symbols-1758.md)

<a id="sym-1756001"></a>

## boost::test_tools::output_test_stream::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 72 · prototype

```
assertion_result boost::test_tools::output_test_stream::is_equal(const_string arg_,bool flush_stream=true)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755578)

Комментарий исходника

```
! Checks the content of the stream against a string
!
!@param[in] arg_ the target stream
!@param[in] flush_stream if true, flushes the stream after the call.
```

<a id="sym-1756002"></a>

## boost::test_tools::output_test_stream::match_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 77 · prototype

```
assertion_result boost::test_tools::output_test_stream::match_pattern(bool flush_stream=true)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755580)

Комментарий исходника

```
! Checks the content of the stream against a pattern file
!
!@param[in] flush_stream if true, flushes/resets the stream after the call.
```

<a id="sym-1756003"></a>

## boost::test_tools::output_test_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 80 · prototype

```
void boost::test_tools::output_test_stream::flush()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755581)

Комментарий исходника

```
! Flushes the stream
```

<a id="sym-1756004"></a>

## boost::test_tools::output_test_stream::get_stream_string_representation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 87 · prototype

```
std::string boost::test_tools::output_test_stream::get_stream_string_representation() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755582)

Комментарий исходника

```
! Returns the string representation of the stream
!
! May be overriden in order to mutate the string before the matching operations.
```

<a id="sym-1756005"></a>

## boost::test_tools::output_test_stream::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 93 · prototype

```
std::size_t boost::test_tools::output_test_stream::length()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755583)

Комментарий исходника

```
! Length of the stream
```

<a id="sym-1756006"></a>

## boost::test_tools::output_test_stream::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 96 · prototype

```
void boost::test_tools::output_test_stream::sync()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755584)

Комментарий исходника

```
! Synching the stream into an internal string representation
```

<a id="sym-1756007"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/auto_registration.hpp, строка 40 · prototype

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(test_case * tc,decorator::collector_t & decorators,counter_t exp_fail=0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755612)

Комментарий исходника

```
Constructors
```

<a id="sym-1756008"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/auto_registration.hpp, строка 41 · prototype

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(const_string ts_name,const_string ts_file,std::size_t ts_line,decorator::collector_t & decorators)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755613)

<a id="sym-1756009"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/auto_registration.hpp, строка 42 · prototype

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(test_unit_generator const & tc_generator,decorator::collector_t & decorators)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755614)

<a id="sym-1756010"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/auto_registration.hpp, строка 43 · prototype

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(boost::shared_ptr<test_unit_generator> tc_generator,decorator::collector_t & decorators)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755615)

<a id="sym-1756011"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/auto_registration.hpp, строка 44 · prototype

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(int)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755616)

<a id="sym-1756012"></a>

## boost::unit_test::decorator::collector_t::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 56 · prototype

```
collector_t & boost::unit_test::decorator::collector_t::operator *(base const & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756013"></a>

## boost::unit_test::decorator::collector_t::store_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 58 · prototype

```
void boost::unit_test::decorator::collector_t::store_in(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755302)

<a id="sym-1756014"></a>

## boost::unit_test::decorator::collector_t::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 60 · prototype

```
void boost::unit_test::decorator::collector_t::reset()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755303)

<a id="sym-1756015"></a>

## boost::unit_test::decorator::collector_t::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 62 · prototype

```
void boost::unit_test::decorator::collector_t::stack()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755304)

<a id="sym-1756016"></a>

## boost::unit_test::decorator::collector_t::get_lazy_decorators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 64 · prototype

```
std::vector<base_ptr> boost::unit_test::decorator::collector_t::get_lazy_decorators() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755305)

<a id="sym-1756017"></a>

## boost::unit_test::decorator::collector_t::collector_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 71 · function

```
boost::unit_test::decorator::collector_t::collector_t()
```

AST · строки 71–71

```
71 Инициализирует — : m_tu_decorators_stack(1)
71 Пустое тело функции.
```

<a id="sym-1756018"></a>

## boost::unit_test::decorator::base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 85 · prototype

```
collector_t & boost::unit_test::decorator::base::operator *() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755306)

Комментарий исходника

```
composition interface
```

<a id="sym-1756019"></a>

## boost::unit_test::decorator::base::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 88 · prototype

```
void boost::unit_test::decorator::base::apply(test_unit & tu)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756020"></a>

## boost::unit_test::decorator::base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 91 · prototype

```
base_ptr boost::unit_test::decorator::base::clone() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756021"></a>

## boost::unit_test::decorator::base::~base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 94 · function

```
boost::unit_test::decorator::base::~base()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1756022"></a>

## boost::unit_test::decorator::stack_decorator::stack_decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 111 · function

```
boost::unit_test::decorator::stack_decorator::stack_decorator()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1756023"></a>

## boost::unit_test::decorator::stack_decorator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 113 · prototype

```
collector_t & boost::unit_test::decorator::stack_decorator::operator *() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755307)

<a id="sym-1756024"></a>

## boost::unit_test::decorator::stack_decorator::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 117 · prototype

```
void boost::unit_test::decorator::stack_decorator::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755308)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756025"></a>

## boost::unit_test::decorator::stack_decorator::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 118 · function

```
base_ptr boost::unit_test::decorator::stack_decorator::clone() const
```

Границы Ctags · строки 118–118

```
118 Возвращает base_ptr(new stack_decorator())
```

<a id="sym-1756026"></a>

## boost::unit_test::decorator::label::label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 127 · function

```
boost::unit_test::decorator::label::label(const_string l)
```

AST · строки 127–127

```
127 Инициализирует — : m_label( l )
127 Пустое тело функции.
```

<a id="sym-1756027"></a>

## boost::unit_test::decorator::label::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 131 · prototype

```
void boost::unit_test::decorator::label::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755309)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756028"></a>

## boost::unit_test::decorator::label::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 132 · function

```
base_ptr boost::unit_test::decorator::label::clone() const
```

Границы Ctags · строки 132–132

```
132 Возвращает base_ptr(new label( m_label ))
```

<a id="sym-1756029"></a>

## boost::unit_test::decorator::expected_failures::expected_failures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 144 · function

```
boost::unit_test::decorator::expected_failures::expected_failures(counter_t ef)
```

AST · строки 144–144

```
144 Инициализирует — : m_exp_fail( ef )
144 Пустое тело функции.
```

<a id="sym-1756030"></a>

## boost::unit_test::decorator::expected_failures::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 148 · prototype

```
void boost::unit_test::decorator::expected_failures::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755310)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756031"></a>

## boost::unit_test::decorator::expected_failures::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 149 · function

```
base_ptr boost::unit_test::decorator::expected_failures::clone() const
```

Границы Ctags · строки 149–149

```
149 Возвращает base_ptr(new expected_failures( m_exp_fail ))
```

<a id="sym-1756032"></a>

## boost::unit_test::decorator::timeout::timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 161 · function

```
boost::unit_test::decorator::timeout::timeout(unsigned t)
```

AST · строки 161–161

```
161 Инициализирует — : m_timeout( t )
161 Пустое тело функции.
```

<a id="sym-1756033"></a>

## boost::unit_test::decorator::timeout::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 165 · prototype

```
void boost::unit_test::decorator::timeout::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755311)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756034"></a>

## boost::unit_test::decorator::timeout::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 166 · function

```
base_ptr boost::unit_test::decorator::timeout::clone() const
```

Границы Ctags · строки 166–166

```
166 Возвращает base_ptr(new timeout( m_timeout ))
```

<a id="sym-1756035"></a>

## boost::unit_test::decorator::description::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 178 · function

```
boost::unit_test::decorator::description::description(const_string descr)
```

AST · строки 178–178

```
178 Инициализирует — : m_description( descr )
178 Пустое тело функции.
```

<a id="sym-1756036"></a>

## boost::unit_test::decorator::description::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 182 · prototype

```
void boost::unit_test::decorator::description::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755312)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756037"></a>

## boost::unit_test::decorator::description::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 183 · function

```
base_ptr boost::unit_test::decorator::description::clone() const
```

Границы Ctags · строки 183–183

```
183 Возвращает base_ptr(new description( m_description ))
```

<a id="sym-1756038"></a>

## boost::unit_test::decorator::depends_on::depends_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 195 · function

```
boost::unit_test::decorator::depends_on::depends_on(const_string dependency)
```

AST · строки 195–195

```
195 Инициализирует — : m_dependency( dependency )
195 Пустое тело функции.
```

<a id="sym-1756039"></a>

## boost::unit_test::decorator::depends_on::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 199 · prototype

```
void boost::unit_test::decorator::depends_on::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755313)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756040"></a>

## boost::unit_test::decorator::depends_on::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 200 · function

```
base_ptr boost::unit_test::decorator::depends_on::clone() const
```

Границы Ctags · строки 200–200

```
200 Возвращает base_ptr(new depends_on( m_dependency ))
```

<a id="sym-1756041"></a>

## boost::unit_test::decorator::enable_if_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 212 · prototype

```
void boost::unit_test::decorator::enable_if_impl::apply_impl(test_unit & tu,bool condition)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755314)

<a id="sym-1756042"></a>

## boost::unit_test::decorator::enable_if::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 219 · function

```
void boost::unit_test::decorator::enable_if::apply(test_unit & tu)
```

Передаёт управление this->apply_impl с аргументами  tu, condition . Сам вызов записан как отдельная инструкция.

AST · строки 219–219

```
219 Вызывает this->apply_impl( tu, condition )
```

<a id="sym-1756043"></a>

## boost::unit_test::decorator::enable_if::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 220 · function

```
base_ptr boost::unit_test::decorator::enable_if::clone() const
```

Границы Ctags · строки 220–220

```
220 Возвращает base_ptr(new enable_if<condition>())
```

<a id="sym-1756044"></a>

## boost::unit_test::decorator::fixture_t::fixture_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 233 · function

```
boost::unit_test::decorator::fixture_t::fixture_t(test_unit_fixture_ptr impl)
```

AST · строки 233–233

```
233 Инициализирует — : m_impl( impl )
233 Пустое тело функции.
```

<a id="sym-1756045"></a>

## boost::unit_test::decorator::fixture_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 237 · prototype

```
void boost::unit_test::decorator::fixture_t::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755315)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756046"></a>

## boost::unit_test::decorator::fixture_t::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 238 · function

```
base_ptr boost::unit_test::decorator::fixture_t::clone() const
```

Границы Ctags · строки 238–238

```
238 Возвращает base_ptr(new fixture_t( m_impl ))
```

<a id="sym-1756047"></a>

## boost::unit_test::decorator::fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 248 · function

```
fixture_t boost::unit_test::decorator::fixture()
```

AST · строки 248–251

```
250 Возвращает fixture_t( test_unit_fixture_ptr( new unit_test::class_based_fixture<F>() ) )
```

<a id="sym-1756048"></a>

## boost::unit_test::decorator::fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 257 · function

```
fixture_t boost::unit_test::decorator::fixture(Arg const & arg)
```

AST · строки 257–260

```
259 Возвращает fixture_t( test_unit_fixture_ptr( new unit_test::class_based_fixture<F,Arg>( arg ) ) )
```

<a id="sym-1756049"></a>

## boost::unit_test::decorator::fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 265 · function

```
fixture_t boost::unit_test::decorator::fixture(boost::function<void ()> const & setup,boost::function<void ()> const & teardown=boost::function<void ()> ())
```

AST · строки 265–268

```
267 Возвращает fixture_t( test_unit_fixture_ptr( new unit_test::function_based_fixture( setup, teardown ) ) )
```

<a id="sym-1756050"></a>

## boost::unit_test::decorator::precondition::precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 280 · function

```
boost::unit_test::decorator::precondition::precondition(predicate_t p)
```

AST · строки 280–280

```
280 Инициализирует — : m_precondition( p )
280 Пустое тело функции.
```

<a id="sym-1756051"></a>

## boost::unit_test::decorator::precondition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 284 · prototype

```
void boost::unit_test::decorator::precondition::apply(test_unit & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755316)

Комментарий исходника

```
decorator::base interface
```

<a id="sym-1756052"></a>

## boost::unit_test::decorator::precondition::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/decorator.hpp, строка 285 · function

```
base_ptr boost::unit_test::decorator::precondition::clone() const
```

Границы Ctags · строки 285–285

```
285 Возвращает base_ptr(new precondition( m_precondition ))
```

<a id="sym-1756053"></a>

## boost::unit_test::test_unit_fixture::~test_unit_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 37 · function

```
boost::unit_test::test_unit_fixture::~test_unit_fixture()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1756054"></a>

## boost::unit_test::test_unit_fixture::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 40 · prototype

```
void boost::unit_test::test_unit_fixture::setup()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756055"></a>

## boost::unit_test::test_unit_fixture::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 41 · prototype

```
void boost::unit_test::test_unit_fixture::teardown()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756056"></a>

## boost::unit_test::impl_fixture::has_setup::Test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 59 · prototype

```
char boost::unit_test::impl_fixture::has_setup::Test(fixture_detect<U,& U::setup> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756057"></a>

## boost::unit_test::impl_fixture::has_setup::Test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 60 · prototype

```
int boost::unit_test::impl_fixture::has_setup::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756058"></a>

## boost::unit_test::impl_fixture::has_teardown::Test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 68 · prototype

```
char boost::unit_test::impl_fixture::has_teardown::Test(fixture_detect<U,& U::teardown> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756059"></a>

## boost::unit_test::impl_fixture::has_teardown::Test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 69 · prototype

```
int boost::unit_test::impl_fixture::has_teardown::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756060"></a>

## boost::unit_test::impl_fixture::call_setup::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 98 · function

```
void boost::unit_test::impl_fixture::call_setup::operator ()(U &)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1756061"></a>

## boost::unit_test::impl_fixture::call_setup::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 101 · function

```
void boost::unit_test::impl_fixture::call_setup::operator ()(U & u)
```

Передаёт управление u.setup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает u.setup()
```

<a id="sym-1756062"></a>

## boost::unit_test::impl_fixture::call_teardown::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 104 · function

```
void boost::unit_test::impl_fixture::call_teardown::operator ()(U &)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1756063"></a>

## boost::unit_test::impl_fixture::call_teardown::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 107 · function

```
void boost::unit_test::impl_fixture::call_teardown::operator ()(U & u)
```

Передаёт управление u.teardown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает u.teardown()
```

<a id="sym-1756064"></a>

## boost::unit_test::setup_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 112 · function

```
void boost::unit_test::setup_conditional(U & u)
```

AST · строки 112–114

```
113 Возвращает impl_fixture::call_setup<impl_fixture::has_setup<U>::value>()(u)
```

<a id="sym-1756065"></a>

## boost::unit_test::teardown_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 118 · function

```
void boost::unit_test::teardown_conditional(U & u)
```

AST · строки 118–120

```
119 Возвращает impl_fixture::call_teardown<impl_fixture::has_teardown<U>::value>()(u)
```

<a id="sym-1756066"></a>

## boost::unit_test::class_based_fixture::class_based_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 131 · function

```
boost::unit_test::class_based_fixture::class_based_fixture(Arg const & arg)
```

AST · строки 131–131

```
131 Инициализирует — : m_inst(), m_arg( arg )
131 Пустое тело функции.
```

<a id="sym-1756067"></a>

## boost::unit_test::class_based_fixture::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 135 · function

```
void boost::unit_test::class_based_fixture::setup()
```

Границы Ctags · строки 135–135

```
135 Вызывает m_inst.reset( new F( m_arg ) )
135 Вызывает setup_conditional(*m_inst)
```

<a id="sym-1756068"></a>

## boost::unit_test::class_based_fixture::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 136 · function

```
void boost::unit_test::class_based_fixture::teardown()
```

Границы Ctags · строки 136–136

```
136 Вызывает teardown_conditional(*m_inst)
136 Вызывает m_inst.reset()
```

<a id="sym-1756069"></a>

## boost::unit_test::class_based_fixture::class_based_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 149 · function

```
boost::unit_test::class_based_fixture::class_based_fixture()
```

AST · строки 149–149

```
149 Инициализирует — : m_inst( 0 )
149 Пустое тело функции.
```

<a id="sym-1756070"></a>

## boost::unit_test::class_based_fixture::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 153 · function

```
void boost::unit_test::class_based_fixture::setup()
```

Границы Ctags · строки 153–153

```
153 Вызывает m_inst.reset( new F )
153 Вызывает setup_conditional(*m_inst)
```

<a id="sym-1756071"></a>

## boost::unit_test::class_based_fixture::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 154 · function

```
void boost::unit_test::class_based_fixture::teardown()
```

Границы Ctags · строки 154–154

```
154 Вызывает teardown_conditional(*m_inst)
154 Вызывает m_inst.reset()
```

<a id="sym-1756072"></a>

## boost::unit_test::function_based_fixture::function_based_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 169 · function

```
boost::unit_test::function_based_fixture::function_based_fixture(boost::function<void ()> const & setup_,boost::function<void ()> const & teardown_)
```

AST · строки 169–173

```
170 Инициализирует — : m_setup( setup_ ) , m_teardown( teardown_ )
172 Пустое тело функции.
```

<a id="sym-1756073"></a>

## boost::unit_test::function_based_fixture::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 177 · function

```
void boost::unit_test::function_based_fixture::setup()
```

Границы Ctags · строки 177–177

```
177 Если ( m_setup )
177   Вызывает m_setup()
```

<a id="sym-1756074"></a>

## boost::unit_test::function_based_fixture::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/fixture.hpp, строка 178 · function

```
void boost::unit_test::function_based_fixture::teardown()
```

Границы Ctags · строки 178–178

```
178 Если ( m_teardown )
178   Вызывает m_teardown()
```

<a id="sym-1756075"></a>

## boost::unit_test::global_configuration::global_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 38 · prototype

```
boost::unit_test::global_configuration::global_configuration()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755620)

Комментарий исходника

```
Constructor
```

<a id="sym-1756076"></a>

## boost::unit_test::global_configuration::unregister_from_framework

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 43 · prototype

```
void boost::unit_test::global_configuration::unregister_from_framework()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755621)

Комментарий исходника

```
Unregisters the global fixture from the framework

This is called by the framework at shutdown time
```

<a id="sym-1756077"></a>

## boost::unit_test::global_configuration::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 49 · function

```
int boost::unit_test::global_configuration::priority()
```

Границы Ctags · строки 49–49

```
49 Возвращает 1
```

<a id="sym-1756078"></a>

## boost::unit_test::global_fixture::global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 65 · prototype

```
boost::unit_test::global_fixture::global_fixture()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755617)

Комментарий исходника

```
Constructor
```

<a id="sym-1756079"></a>

## boost::unit_test::global_fixture::unregister_from_framework

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 70 · prototype

```
void boost::unit_test::global_fixture::unregister_from_framework()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755618)

Комментарий исходника

```
Unregisters the global fixture from the framework

This is called by the framework at shutdown time
```

<a id="sym-1756080"></a>

## boost::unit_test::ut_detail::global_configuration_impl::global_configuration_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 86 · function

```
boost::unit_test::ut_detail::global_configuration_impl::global_configuration_impl()
```

AST · строки 86–87

```
86 Инициализирует — : m_configuration_observer( 0 )
86 Пустое тело функции.
```

<a id="sym-1756081"></a>

## boost::unit_test::ut_detail::global_configuration_impl::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 90 · function

```
void boost::unit_test::ut_detail::global_configuration_impl::test_start(counter_t,test_unit_id)
```

Границы Ctags · строки 90–92

```
91 Записывает в m_configuration_observer значение new F
```

<a id="sym-1756082"></a>

## boost::unit_test::ut_detail::global_configuration_impl::test_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 95 · function

```
void boost::unit_test::ut_detail::global_configuration_impl::test_finish()
```

Границы Ctags · строки 95–100

```
96 Если (m_configuration_observer)
97   Операция — delete m_configuration_observer
98   Записывает в m_configuration_observer значение 0
```

<a id="sym-1756083"></a>

## boost::unit_test::ut_detail::global_fixture_impl::global_fixture_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 109 · function

```
boost::unit_test::ut_detail::global_fixture_impl::global_fixture_impl()
```

AST · строки 109–110

```
109 Инициализирует — : m_fixture( 0 )
109 Пустое тело функции.
```

<a id="sym-1756084"></a>

## boost::unit_test::ut_detail::global_fixture_impl::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 113 · function

```
void boost::unit_test::ut_detail::global_fixture_impl::setup()
```

Границы Ctags · строки 113–116

```
114 Записывает в m_fixture значение new F
115 Вызывает setup_conditional(*m_fixture)
```

<a id="sym-1756085"></a>

## boost::unit_test::ut_detail::global_fixture_impl::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/global_fixture.hpp, строка 119 · function

```
void boost::unit_test::ut_detail::global_fixture_impl::teardown()
```

Границы Ctags · строки 119–125

```
120 Если (m_fixture)
121   Вызывает teardown_conditional(*m_fixture)
123 Операция — delete m_fixture
124 Записывает в m_fixture значение 0
```

<a id="sym-1756086"></a>

## boost::unit_test::test_observer::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 48 · function

```
void boost::unit_test::test_observer::test_start(counter_t,test_unit_id)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1756087"></a>

## boost::unit_test::test_observer::test_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 53 · function

```
void boost::unit_test::test_observer::test_finish()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1756088"></a>

## boost::unit_test::test_observer::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 62 · function

```
void boost::unit_test::test_observer::test_aborted()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1756089"></a>

## boost::unit_test::test_observer::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 67 · function

```
void boost::unit_test::test_observer::test_unit_start(test_unit const &)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1756090"></a>

## boost::unit_test::test_observer::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 72 · function

```
void boost::unit_test::test_observer::test_unit_finish(test_unit const &,unsigned long)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1756091"></a>

## boost::unit_test::test_observer::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 73 · function

```
void boost::unit_test::test_observer::test_unit_skipped(test_unit const & tu,const_string)
```

Передаёт управление test_unit_skipped с аргументами  tu . Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает test_unit_skipped( tu )
```

<a id="sym-1756092"></a>

## boost::unit_test::test_observer::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 74 · function

```
void boost::unit_test::test_observer::test_unit_skipped(test_unit const &)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1756093"></a>

## boost::unit_test::test_observer::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 80 · function

```
void boost::unit_test::test_observer::test_unit_timed_out(test_unit const &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1756094"></a>

## boost::unit_test::test_observer::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 87 · function

```
void boost::unit_test::test_observer::test_unit_aborted(test_unit const &)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1756095"></a>

## boost::unit_test::test_observer::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 89 · function

```
void boost::unit_test::test_observer::assertion_result(unit_test::assertion_result)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1756096"></a>

## boost::unit_test::test_observer::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 98 · function

```
void boost::unit_test::test_observer::exception_caught(execution_exception const &)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1756097"></a>

## boost::unit_test::test_observer::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 102 · function

```
int boost::unit_test::test_observer::priority()
```

AST · строки 102–102

```
102 Возвращает 0
```

<a id="sym-1756098"></a>

## boost::unit_test::test_observer::~test_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/observer.hpp, строка 106 · function

```
BOOST_TEST_PROTECTED_VIRTUAL boost::unit_test::test_observer::~test_observer()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1756099"></a>

## boost::unit_test::test_case_counter::test_case_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_counter.hpp, строка 38 · function

```
boost::unit_test::test_case_counter::test_case_counter(bool ignore_status=false)
```

AST · строки 38–41

```
39 Инициализирует — : p_count( 0 ) , m_ignore_status(ignore_status)
41 Пустое тело функции.
```

<a id="sym-1756100"></a>

## boost::unit_test::test_case_counter::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_counter.hpp, строка 46 · function

```
void boost::unit_test::test_case_counter::visit(test_case const & tc)
```

AST · строки 46–46

```
46 Если ( m_ignore_status || tc.is_enabled() )
46   Операция — ++p_count.value
```

<a id="sym-1756101"></a>

## boost::unit_test::test_case_counter::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_counter.hpp, строка 47 · function

```
bool boost::unit_test::test_case_counter::test_suite_start(test_suite const & ts)
```

AST · строки 47–47

```
47 Возвращает m_ignore_status || ts.is_enabled()
```

<a id="sym-1756102"></a>

## boost::unit_test::ut_detail::test_case_template_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 70 · function

```
void boost::unit_test::ut_detail::test_case_template_invoker::operator ()()
```

AST · строки 70–70

```
70 Вызывает TestCaseTemplate::run( (boost::type<TestType>*)0 )
```

<a id="sym-1756103"></a>

## boost::unit_test::ut_detail::generate_test_case_4_type::generate_test_case_4_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 79 · function

```
boost::unit_test::ut_detail::generate_test_case_4_type::generate_test_case_4_type(const_string tc_name,const_string tc_file,std::size_t tc_line,Generator & G)
```

AST · строки 79–84

```
80 Инициализирует — : m_test_case_name( tc_name ) , m_test_case_file( tc_file ) , m_test_case_line( tc_line ) , m_holder( G )
84 Пустое тело функции.
```

<a id="sym-1756104"></a>

## boost::unit_test::ut_detail::generate_test_case_4_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 87 · function

```
void boost::unit_test::ut_detail::generate_test_case_4_type::operator ()(mpl::identity<TestType>)
```

AST · строки 87–123

```
89 Объявляет — std::string full_name;
90 Вызывает assign_op( full_name, m_test_case_name, 0 )
91 Обновляет full_name операцией += с '<'
92 Ветка препроцессора — #if !defined(BOOST_NO_TYPEID) && !defined(BOOST_NO_RTTI)
93   Обновляет full_name операцией += с boost::core::demangle(typeid(TestType).name())
94   Ветка препроцессора — #else
95     Обновляет full_name операцией += с BOOST_CURRENT_FUNCTION
99 Объявляет — static const std::string to_replace[] = { "class ", "struct ", ",", "  ", " <", " >"};
100 Объявляет — static const std::string replacement[] = { "", "" , ", ", " ", "<" , ">"};
102 Записывает в full_name значение unit_test::utils::replace_all_occurrences_of( full_name, to_replace, to_replace + sizeof(to_replace)/sizeof(to_replace[0]), replacement, replacement + sizeof(replacement)/sizeof(replacement[0]))
107 Операция — typedef typename boost::remove_reference<TestType>::type TestTypewoRef;
108 Если ( boost::is_const<TestTypewoRef>::value )
109   Обновляет full_name операцией += с "_const"
110 Если ( boost::is_volatile<TestTypewoRef>::value )
111   Обновляет full_name операцией += с "_volatile"
112 Если ( boost::is_rvalue_reference<TestType>::value )
113   Обновляет full_name операцией += с "_refref"
114 Иначе
114   Если ( boost::is_lvalue_reference<TestType>::value )
115     Обновляет full_name операцией += с "_ref"
117 Обновляет full_name операцией += с '>'
119 Вызывает m_holder.m_test_cases.push_back( new test_case( ut_detail::normalize_test_case_name( full_name ), m_test_case_file, m_test_case_line, test_case_template_invoker<TestCaseTemplate,TestType>() ) )
```

<a id="sym-1756105"></a>

## boost::unit_test::ut_detail::template_test_case_gen_base::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 139 · function

```
test_unit * boost::unit_test::ut_detail::template_test_case_gen_base::next() const
```

Границы Ctags · строки 139–148

```
141 Если ( m_test_cases.empty() )
142   Возвращает 0
144 Объявляет — test_unit* res = m_test_cases.front();
145 Вызывает m_test_cases.pop_front()
147 Возвращает res
```

<a id="sym-1756106"></a>

## boost::unit_test::ut_detail::template_test_case_gen::template_test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 158 · function

```
boost::unit_test::ut_detail::template_test_case_gen::template_test_case_gen(const_string tc_name,const_string tc_file,std::size_t tc_line)
```

AST · строки 158–163

```
160 Операция — typedef generate_test_case_4_type<template_test_case_gen<TestCaseTemplate,TestTypesList>,TestCaseTemplate> single_test_gen;
162 Вызывает mpl::for_each<TestTypesList,mpl::make_identity<mpl::_> >( single_test_gen( tc_name, tc_file, tc_line, *this ) )
```

<a id="sym-1756107"></a>

## boost::unit_test::ut_detail::template_test_case_gen::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 181 · function

```
void boost::unit_test::ut_detail::template_test_case_gen::for_each(F & f)
```

AST · строки 181–185

```
183 Объявляет — auto l = { (f(mpl::identity<parameter_pack>()), 0)... };
184 Операция — (void)l
```

<a id="sym-1756108"></a>

## boost::unit_test::ut_detail::template_test_case_gen::template_test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_case_template.hpp, строка 189 · function

```
boost::unit_test::ut_detail::template_test_case_gen::template_test_case_gen(const_string tc_name,const_string tc_file,std::size_t tc_line)
```

AST · строки 189–200

```
191 Операция — using this_type = template_test_case_gen< TestCaseTemplate, C<parameter_pack...>, typename std::enable_if<!boost::mpl::is_sequence<C<parameter_pack...>>::value>::type>;
195 Операция — using single_test_gen = generate_test_case_4_type<this_type, TestCaseTemplate>;
197 Объявляет — single_test_gen op( tc_name, tc_file, tc_line, *this );
199 Вызывает this->for_each(op)
```

<a id="sym-1756109"></a>

## boost::unit_test::test_unit::depends_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 72 · prototype

```
void boost::unit_test::test_unit::depends_on(test_unit * tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755588)

Комментарий исходника

```
preconditions management
```

<a id="sym-1756110"></a>

## boost::unit_test::test_unit::add_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 73 · prototype

```
void boost::unit_test::test_unit::add_precondition(precondition_t const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755589)

<a id="sym-1756111"></a>

## boost::unit_test::test_unit::check_preconditions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 74 · prototype

```
test_tools::assertion_result boost::unit_test::test_unit::check_preconditions() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755590)

<a id="sym-1756112"></a>

## boost::unit_test::test_unit::add_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 77 · prototype

```
void boost::unit_test::test_unit::add_label(const_string l)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755593)

Комментарий исходника

```
labels management
```

<a id="sym-1756113"></a>

## boost::unit_test::test_unit::has_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 78 · prototype

```
bool boost::unit_test::test_unit::has_label(const_string l) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755594)

<a id="sym-1756114"></a>

## boost::unit_test::test_unit::increase_exp_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 81 · prototype

```
void boost::unit_test::test_unit::increase_exp_fail(counter_t num)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755591)

Комментарий исходника

```
helper access methods
```

<a id="sym-1756115"></a>

## boost::unit_test::test_unit::is_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 82 · function

```
bool boost::unit_test::test_unit::is_enabled() const
```

Результат определяет оператор == для левого операнда p_run_status и правого операнда RS_ENABLED.

AST · строки 82–82

```
82 Возвращает p_run_status == RS_ENABLED
```

<a id="sym-1756116"></a>

## boost::unit_test::test_unit::full_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 83 · prototype

```
std::string boost::unit_test::test_unit::full_name() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755592)

<a id="sym-1756117"></a>

## boost::unit_test::test_unit::~test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 112 · prototype

```
boost::unit_test::test_unit::~test_unit()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755587)

<a id="sym-1756118"></a>

## boost::unit_test::test_unit::test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 114 · prototype

```
boost::unit_test::test_unit::test_unit(const_string tu_name,const_string tc_file,std::size_t tc_line,test_unit_type t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755585)

Комментарий исходника

```
Constructor
```

<a id="sym-1756119"></a>

## boost::unit_test::test_unit::test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 116 · prototype

```
boost::unit_test::test_unit::test_unit(const_string module_name)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755586)

Комментарий исходника

```
Master test suite constructor
```

<a id="sym-1756120"></a>

## boost::unit_test::test_unit_generator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 125 · prototype

```
test_unit * boost::unit_test::test_unit_generator::next() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756121"></a>

## boost::unit_test::test_unit_generator::~test_unit_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 128 · function

```
BOOST_TEST_PROTECTED_VIRTUAL boost::unit_test::test_unit_generator::~test_unit_generator()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1756122"></a>

## boost::unit_test::test_case::test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 140 · prototype

```
boost::unit_test::test_case::test_case(const_string tc_name,boost::function<void ()> const & test_func)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755595)

Комментарий исходника

```
Constructor
```

<a id="sym-1756123"></a>

## boost::unit_test::test_case::test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 141 · prototype

```
boost::unit_test::test_case::test_case(const_string tc_name,const_string tc_file,std::size_t tc_line,boost::function<void ()> const & test_func)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755596)

<a id="sym-1756124"></a>

## boost::unit_test::test_case::~test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 150 · function

```
boost::unit_test::test_case::~test_case()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1756125"></a>

## boost::unit_test::test_suite::test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 163 · prototype

```
boost::unit_test::test_suite::test_suite(const_string ts_name,const_string ts_file,std::size_t ts_line)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755597)

Комментарий исходника

```
Constructor
```

<a id="sym-1756126"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 171 · prototype

```
void boost::unit_test::test_suite::add(test_unit * tu,counter_t expected_failures=0,unsigned timeout=0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755599)

Комментарий исходника

```
!@brief Adds a test unit to a test suite.

It is possible to specify the timeout and the expected failures.
```

<a id="sym-1756127"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 174 · prototype

```
void boost::unit_test::test_suite::add(test_unit_generator const & gen,unsigned timeout=0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755600)

Комментарий исходника

```
@overload
```

<a id="sym-1756128"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 177 · prototype

```
void boost::unit_test::test_suite::add(test_unit_generator const & gen,decorator::collector_t & decorators)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755601)

Комментарий исходника

```
@overload
```

<a id="sym-1756129"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 180 · prototype

```
void boost::unit_test::test_suite::add(boost::shared_ptr<test_unit_generator> gen_ptr,decorator::collector_t & decorators)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755602)

Комментарий исходника

```
@overload
```

<a id="sym-1756130"></a>

## boost::unit_test::test_suite::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 183 · prototype

```
void boost::unit_test::test_suite::remove(test_unit_id id)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755605)

Комментарий исходника

```
! Removes a test from the test suite.
```

<a id="sym-1756131"></a>

## boost::unit_test::test_suite::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 186 · prototype

```
void boost::unit_test::test_suite::generate()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755603)

Комментарий исходника

```
! Generates all the delayed test_units from the generators
```

<a id="sym-1756132"></a>

## boost::unit_test::test_suite::check_for_duplicate_test_cases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 191 · prototype

```
void boost::unit_test::test_suite::check_for_duplicate_test_cases()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755604)

Комментарий исходника

```
! Check for duplicates name in test cases
!
! Raises a setup_error if there are duplicates
```

<a id="sym-1756133"></a>

## boost::unit_test::test_suite::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 194 · prototype

```
test_unit_id boost::unit_test::test_suite::get(const_string tu_name) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755606)

Комментарий исходника

```
access methods
```

<a id="sym-1756134"></a>

## boost::unit_test::test_suite::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 195 · function

```
std::size_t boost::unit_test::test_suite::size() const
```

Возвращает результат m_children.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает m_children.size()
```

<a id="sym-1756135"></a>

## boost::unit_test::test_suite::test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 199 · prototype

```
boost::unit_test::test_suite::test_suite(const_string module_name)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755598)

Комментарий исходника

```
Master test suite constructor
```

<a id="sym-1756136"></a>

## boost::unit_test::test_suite::~test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 204 · function

```
boost::unit_test::test_suite::~test_suite()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1756137"></a>

## boost::unit_test::master_test_suite_t::master_test_suite_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 221 · prototype

```
boost::unit_test::master_test_suite_t::master_test_suite_t()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755607)

<a id="sym-1756138"></a>

## boost::unit_test::master_test_suite_t::master_test_suite_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 222 · prototype

```
boost::unit_test::master_test_suite_t::master_test_suite_t(const master_test_suite_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756139"></a>

## boost::unit_test::master_test_suite_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 223 · prototype

```
master_test_suite_t & boost::unit_test::master_test_suite_t::operator =(master_test_suite_t const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756140"></a>

## boost::unit_test::ut_detail::normalize_test_case_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 239 · prototype

```
BOOST_TEST_DECL std::string boost::unit_test::ut_detail::normalize_test_case_name(const_string tu_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756141"></a>

## boost::unit_test::ut_detail::user_tc_method_invoker::user_tc_method_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 247 · function

```
boost::unit_test::ut_detail::user_tc_method_invoker::user_tc_method_invoker(shared_ptr<InstanceType> inst,TestMethod test_method)
```

AST · строки 247–248

```
248 Инициализирует — : m_inst( inst ), m_test_method( test_method )
248 Пустое тело функции.
```

<a id="sym-1756142"></a>

## boost::unit_test::ut_detail::user_tc_method_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 250 · function

```
void boost::unit_test::ut_detail::user_tc_method_invoker::operator ()()
```

AST · строки 250–250

```
250 Вызывает ((*m_inst).*m_test_method)()
```

<a id="sym-1756143"></a>

## boost::unit_test::make_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 263 · function

```
test_case * boost::unit_test::make_test_case(boost::function<void ()> const & test_func,const_string tc_name,const_string tc_file,std::size_t tc_line)
```

AST · строки 263–266

```
265 Возвращает new test_case( ut_detail::normalize_test_case_name( tc_name ), tc_file, tc_line, test_func )
```

<a id="sym-1756144"></a>

## boost::unit_test::make_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/test_unit.hpp, строка 272 · function

```
test_case * boost::unit_test::make_test_case(void (UserTestCase::* test_method)(),const_string tc_name,const_string tc_file,std::size_t tc_line,boost::shared_ptr<InstanceType> user_test_case)
```

AST · строки 272–282

```
278 Возвращает new test_case( ut_detail::normalize_test_case_name( tc_name ), tc_file, tc_line, ut_detail::user_tc_method_invoker<InstanceType,UserTestCase>( user_test_case, test_method ) )
```

<a id="sym-1756145"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/traverse.hpp, строка 36 · prototype

```
BOOST_TEST_DECL void boost::unit_test::traverse_test_tree(test_case const &,test_tree_visitor &,bool ignore_status=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 182](symbols-1756.md#sym-1755523) · [строка 226](symbols-1756.md#sym-1755680)

<a id="sym-1756146"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/traverse.hpp, строка 37 · prototype

```
BOOST_TEST_DECL void boost::unit_test::traverse_test_tree(test_suite const &,test_tree_visitor &,bool ignore_status=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 182](symbols-1756.md#sym-1755523) · [строка 226](symbols-1756.md#sym-1755680)

<a id="sym-1756147"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/traverse.hpp, строка 38 · prototype

```
BOOST_TEST_DECL void boost::unit_test::traverse_test_tree(test_unit_id,test_tree_visitor &,bool ignore_status=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 182](symbols-1756.md#sym-1755523) · [строка 226](symbols-1756.md#sym-1755680)

<a id="sym-1756148"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/traverse.hpp, строка 43 · function

```
void boost::unit_test::traverse_test_tree(test_unit const & tu,test_tree_visitor & V,bool ignore_status=false)
```

AST · строки 43–49

```
45 Если ( tu.p_type == TUT_CASE )
46   Вызывает traverse_test_tree( static_cast<test_case const&>( tu ), V, ignore_status )
47 Иначе
48   Вызывает traverse_test_tree( static_cast<test_suite const&>( tu ), V, ignore_status )
```

<a id="sym-1756149"></a>

## boost::unit_test::test_tree_visitor::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/visitor.hpp, строка 37 · function

```
bool boost::unit_test::test_tree_visitor::visit(test_unit const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1756150"></a>

## boost::unit_test::test_tree_visitor::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/visitor.hpp, строка 38 · function

```
void boost::unit_test::test_tree_visitor::visit(test_case const & tc)
```

AST · строки 38–38

```
38 Вызывает visit( (test_unit const&)tc )
```

<a id="sym-1756151"></a>

## boost::unit_test::test_tree_visitor::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/visitor.hpp, строка 39 · function

```
bool boost::unit_test::test_tree_visitor::test_suite_start(test_suite const & ts)
```

AST · строки 39–39

```
39 Возвращает visit( (test_unit const&)ts )
```

<a id="sym-1756152"></a>

## boost::unit_test::test_tree_visitor::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/visitor.hpp, строка 40 · function

```
void boost::unit_test::test_tree_visitor::test_suite_finish(test_suite const &)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1756153"></a>

## boost::unit_test::test_tree_visitor::~test_tree_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tree/visitor.hpp, строка 43 · function

```
BOOST_TEST_PROTECTED_VIRTUAL boost::unit_test::test_tree_visitor::~test_tree_visitor()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1756154"></a>

## boost::unit_test::unit_test_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test.hpp, строка 47 · prototype

```
int BOOST_TEST_DECL boost::unit_test::unit_test_main(init_unit_test_func init_func,int argc,char * argv[])
```

[Разбор связанной реализации](symbols-1756.md#sym-1755680)

<a id="sym-1756155"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test.hpp, строка 63 · function

```
int BOOST_TEST_CALL_DECL main(int argc,char * argv[])
```

AST · строки 63–66

```
65 Возвращает ::boost::unit_test::unit_test_main( &init_unit_test, argc, argv )
```

<a id="sym-1756156"></a>

## boost::unit_test::log::begin::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 46 · function

```
boost::unit_test::log::begin::begin(const_string fn,std::size_t ln)
```

AST · строки 46–49

```
47 Инициализирует — : m_file_name( fn ) , m_line_num( ln )
49 Пустое тело функции.
```

<a id="sym-1756157"></a>

## boost::unit_test::ut_detail::entry_value_collector::entry_value_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 68 · function

```
boost::unit_test::ut_detail::entry_value_collector::entry_value_collector()
```

AST · строки 68–68

```
68 Инициализирует — : m_last( true )
68 Пустое тело функции.
```

<a id="sym-1756158"></a>

## boost::unit_test::ut_detail::entry_value_collector::entry_value_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 69 · function

```
boost::unit_test::ut_detail::entry_value_collector::entry_value_collector(entry_value_collector const & rhs)
```

AST · строки 69–69

```
69 Инициализирует — : m_last( true )
69 Записывает в rhs.m_last значение false
```

<a id="sym-1756159"></a>

## boost::unit_test::ut_detail::entry_value_collector::~entry_value_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 70 · prototype

```
boost::unit_test::ut_detail::entry_value_collector::~entry_value_collector()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755625)

<a id="sym-1756160"></a>

## boost::unit_test::ut_detail::entry_value_collector::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 73 · prototype

```
entry_value_collector const & boost::unit_test::ut_detail::entry_value_collector::operator <<(lazy_ostream const &) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755623)

Комментарий исходника

```
collection interface
```

<a id="sym-1756161"></a>

## boost::unit_test::ut_detail::entry_value_collector::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 74 · prototype

```
entry_value_collector const & boost::unit_test::ut_detail::entry_value_collector::operator <<(const_string) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755624)

<a id="sym-1756162"></a>

## boost::unit_test::unit_test_log_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 114 · prototype

```
void boost::unit_test::unit_test_log_t::test_start(counter_t test_cases_amount,test_unit_id)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755636)

Комментарий исходника

```
test_observer interface implementation
```

<a id="sym-1756163"></a>

## boost::unit_test::unit_test_log_t::test_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 115 · prototype

```
void boost::unit_test::unit_test_log_t::test_finish()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755637)

<a id="sym-1756164"></a>

## boost::unit_test::unit_test_log_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 116 · prototype

```
void boost::unit_test::unit_test_log_t::test_aborted()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755638)

<a id="sym-1756165"></a>

## boost::unit_test::unit_test_log_t::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 118 · prototype

```
void boost::unit_test::unit_test_log_t::test_unit_start(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755639)

<a id="sym-1756166"></a>

## boost::unit_test::unit_test_log_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 119 · prototype

```
void boost::unit_test::unit_test_log_t::test_unit_finish(test_unit const &,unsigned long elapsed)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755640)

<a id="sym-1756167"></a>

## boost::unit_test::unit_test_log_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 120 · prototype

```
void boost::unit_test::unit_test_log_t::test_unit_skipped(test_unit const &,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755641)

<a id="sym-1756168"></a>

## boost::unit_test::unit_test_log_t::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 121 · prototype

```
void boost::unit_test::unit_test_log_t::test_unit_aborted(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755642)

<a id="sym-1756169"></a>

## boost::unit_test::unit_test_log_t::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 122 · prototype

```
void boost::unit_test::unit_test_log_t::test_unit_timed_out(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755643)

<a id="sym-1756170"></a>

## boost::unit_test::unit_test_log_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 124 · prototype

```
void boost::unit_test::unit_test_log_t::exception_caught(execution_exception const & ex)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755644)

<a id="sym-1756171"></a>

## boost::unit_test::unit_test_log_t::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 126 · function

```
int boost::unit_test::unit_test_log_t::priority()
```

Границы Ctags · строки 126–126

```
126 Возвращает 2
```

<a id="sym-1756172"></a>

## boost::unit_test::unit_test_log_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 132 · prototype

```
void boost::unit_test::unit_test_log_t::set_stream(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755654)

Комментарий исходника

```
log configuration methods
! Sets the stream for all loggers
!
! This will override the log sink/stream of all loggers, whether enabled or not.
```

<a id="sym-1756173"></a>

## boost::unit_test::unit_test_log_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 138 · prototype

```
void boost::unit_test::unit_test_log_t::set_stream(output_format,std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755655)

Комментарий исходника

```
! Sets the stream for specific logger
!
! @note Has no effect if the specified format is not found
! @par Since Boost 1.62
```

<a id="sym-1756174"></a>

## boost::unit_test::unit_test_log_t::get_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 144 · prototype

```
std::ostream * boost::unit_test::unit_test_log_t::get_stream(output_format) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755656)

Комментарий исходника

```
! Returns a pointer to the stream associated to specific logger
!
! @note Returns a null pointer if the format is not found
! @par Since Boost 1.67
```

<a id="sym-1756175"></a>

## boost::unit_test::unit_test_log_t::set_threshold_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 151 · prototype

```
log_level boost::unit_test::unit_test_log_t::set_threshold_level(log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755657)

Комментарий исходника

```
! Sets the threshold level for all loggers/formatters.
!
! This will override the log level of all loggers, whether enabled or not.
! @return the minimum of the previous log level of all formatters (new in Boost 1.73)
```

<a id="sym-1756176"></a>

## boost::unit_test::unit_test_log_t::set_threshold_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 158 · prototype

```
log_level boost::unit_test::unit_test_log_t::set_threshold_level(output_format,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755658)

Комментарий исходника

```
! Sets the threshold/log level of a specific format
!
! @note Has no effect if the specified format is not found
! @par Since Boost 1.62
! @return the previous log level of the corresponding formatter (new in Boost 1.73)
```

<a id="sym-1756177"></a>

## boost::unit_test::unit_test_log_t::add_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 165 · prototype

```
void boost::unit_test::unit_test_log_t::add_format(output_format)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755660)

Комментарий исходника

```
! Add a format to the set of loggers
!
! Adding a logger means that the specified logger is enabled. The log level is managed by the formatter itself
! and specifies what events are forwarded to the underlying formatter.
! @par Since Boost 1.62
```

<a id="sym-1756178"></a>

## boost::unit_test::unit_test_log_t::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 170 · prototype

```
void boost::unit_test::unit_test_log_t::set_format(output_format)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755659)

Комментарий исходника

```
! Sets the format of the logger
!
! This will become the only active format of the logs.
```

<a id="sym-1756179"></a>

## boost::unit_test::unit_test_log_t::get_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 176 · prototype

```
unit_test_log_formatter * boost::unit_test::unit_test_log_t::get_formatter(output_format)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755661)

Комментарий исходника

```
! Returns the logger instance for a specific format.
!
! @returns the logger/formatter instance, or @c (unit_test_log_formatter*)0 if the format is not found.
! @par Since Boost 1.62
```

<a id="sym-1756180"></a>

## boost::unit_test::unit_test_log_t::set_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 192 · prototype

```
void boost::unit_test::unit_test_log_t::set_formatter(unit_test_log_formatter *)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755663)

Комментарий исходника

```
! Sets the logger instance
!
! The specified logger becomes the unique active one. The custom log formatter has the
! format @c OF_CUSTOM_LOGGER. If such a format exists already, its formatter gets replaced by the one
! given in argument.
!
! The log level and output stream of the new formatter are taken from the currently active logger. In case
! several loggers are active, the order of priority is CUSTOM, HRF, XML, and JUNIT.
! If (unit_test_log_formatter*)0 is given as argument, the custom logger (if any) is removed.
!
! @note The ownership of the pointer is transferred to the Boost.Test framework. This call is equivalent to
! - a call to @c add_formatter
! - a call to @c set_format(OF_CUSTOM_LOGGER)
! - a configuration of the newly added logger with a previously configured stream and log level.
```

<a id="sym-1756181"></a>

## boost::unit_test::unit_test_log_t::add_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 206 · prototype

```
void boost::unit_test::unit_test_log_t::add_formatter(unit_test_log_formatter * the_formatter)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755662)

Комментарий исходника

```
! Adds a custom log formatter to the set of formatters
!
! The specified logger is added with the format @c OF_CUSTOM_LOGGER, such that it can
! be futher selected or its stream/log level can be specified.
! If there is already a custom logger (with @c OF_CUSTOM_LOGGER), then
! the existing one gets replaced by the one given in argument.
! The provided logger is added with an enabled state.
! If (unit_test_log_formatter*)0 is given as argument, the custom logger (if any) is removed and
! no other action is performed.
!
! @note The ownership of the pointer is transferred to the Boost.Test framework.
! @par Since Boost 1.62
```

<a id="sym-1756182"></a>

## boost::unit_test::unit_test_log_t::set_checkpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 209 · prototype

```
void boost::unit_test::unit_test_log_t::set_checkpoint(const_string file,std::size_t line_num,const_string msg=const_string ())
```

[Разбор связанной реализации](symbols-1756.md#sym-1755645)

Комментарий исходника

```
test progress logging
```

<a id="sym-1756183"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 212 · prototype

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log::begin const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755647)

Комментарий исходника

```
entry logging
```

<a id="sym-1756184"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 213 · prototype

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log::end const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755648)

<a id="sym-1756185"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 214 · prototype

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755649)

<a id="sym-1756186"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 215 · prototype

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755652)

<a id="sym-1756187"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 216 · prototype

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(lazy_ostream const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755653)

<a id="sym-1756188"></a>

## boost::unit_test::unit_test_log_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 218 · prototype

```
ut_detail::entry_value_collector boost::unit_test::unit_test_log_t::operator ()(log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755650)

<a id="sym-1756189"></a>

## boost::unit_test::unit_test_log_t::configure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log.hpp, строка 221 · prototype

```
void boost::unit_test::unit_test_log_t::configure()
```

Комментарий исходника

```
! Prepares internal states after log levels, streams and format has been set up
```

<a id="sym-1756190"></a>

## boost::unit_test::log_entry_data::log_entry_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 40 · function

```
boost::unit_test::log_entry_data::log_entry_data()
```

Передаёт управление m_file_name.reserve с аргументами  200 . Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает m_file_name.reserve( 200 )
```

<a id="sym-1756191"></a>

## boost::unit_test::log_entry_data::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 49 · function

```
void boost::unit_test::log_entry_data::clear()
```

AST · строки 49–54

```
51 Вызывает m_file_name.erase()
52 Записывает в m_line_num значение 0
53 Записывает в m_level значение log_nothing
```

<a id="sym-1756192"></a>

## boost::unit_test::log_checkpoint_data::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 67 · function

```
void boost::unit_test::log_checkpoint_data::clear()
```

AST · строки 67–72

```
69 Вызывает m_file_name.clear()
70 Записывает в m_line_num значение 0
71 Записывает в m_message значение std::string()
```

<a id="sym-1756193"></a>

## boost::unit_test::unit_test_log_formatter::unit_test_log_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 118 · function

```
boost::unit_test::unit_test_log_formatter::unit_test_log_formatter()
```

AST · строки 118–120

```
119 Инициализирует — : m_log_level(log_all_errors)
120 Пустое тело функции.
```

<a id="sym-1756194"></a>

## boost::unit_test::unit_test_log_formatter::~unit_test_log_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 123 · function

```
boost::unit_test::unit_test_log_formatter::~unit_test_log_formatter()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1756195"></a>

## boost::unit_test::unit_test_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 132 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_start(std::ostream & os,counter_t test_cases_amount)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756196"></a>

## boost::unit_test::unit_test_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 138 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_finish(std::ostream & os)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756197"></a>

## boost::unit_test::unit_test_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 144 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_build_info(std::ostream & os,bool log_build_info=true)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756198"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 154 · prototype

```
void boost::unit_test::unit_test_log_formatter::test_unit_start(std::ostream & os,test_unit const & tu)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756199"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 162 · prototype

```
void boost::unit_test::unit_test_log_formatter::test_unit_finish(std::ostream & os,test_unit const & tu,unsigned long elapsed)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756200"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 169 · function

```
void boost::unit_test::unit_test_log_formatter::test_unit_skipped(std::ostream & os,test_unit const & tu,const_string)
```

Передаёт управление test_unit_skipped с аргументами  os, tu . Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает test_unit_skipped( os, tu )
```

<a id="sym-1756201"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 176 · function

```
void boost::unit_test::unit_test_log_formatter::test_unit_skipped(std::ostream &,test_unit const &)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1756202"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 179 · function

```
void boost::unit_test::unit_test_log_formatter::test_unit_aborted(std::ostream &,test_unit const &)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1756203"></a>

## boost::unit_test::unit_test_log_formatter::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 182 · function

```
void boost::unit_test::unit_test_log_formatter::test_unit_timed_out(std::ostream &,test_unit const &)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1756204"></a>

## boost::unit_test::unit_test_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 203 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_exception_start(std::ostream & os,log_checkpoint_data const & lcd,execution_exception const & ex)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756205"></a>

## boost::unit_test::unit_test_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 210 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_exception_finish(std::ostream & os)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756206"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 227 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_entry_start(std::ostream & os,log_entry_data const & led,log_entry_types let)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756207"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 235 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_entry_value(std::ostream & os,const_string value)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756208"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 245 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_entry_value(std::ostream & os,lazy_ostream const & value)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755664)

Комментарий исходника

```
This is one of two overloaded methods to report log entry content. This one is used to report some complicated expression passed as
an expression template lazy_ostream. In most cases default implementation provided by the framework should work as is (it just converts
the lazy expression into a string.
@param[in] os   output stream to write a messages into
@param[in] value log entry "lazy" value
@see log_entry_start, log_entry_finish
```

<a id="sym-1756209"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 251 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_entry_finish(std::ostream & os)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756210"></a>

## boost::unit_test::unit_test_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 264 · prototype

```
void boost::unit_test::unit_test_log_formatter::entry_context_start(std::ostream & os,log_level l)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756211"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 273 · prototype

```
void boost::unit_test::unit_test_log_formatter::log_entry_context(std::ostream & os,log_level l,const_string value)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756212"></a>

## boost::unit_test::unit_test_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 280 · prototype

```
void boost::unit_test::unit_test_log_formatter::entry_context_finish(std::ostream & os,log_level l)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756213"></a>

## boost::unit_test::unit_test_log_formatter::set_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 290 · prototype

```
void boost::unit_test::unit_test_log_formatter::set_log_level(log_level new_log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755665)

Комментарий исходника

```
Sets the log level of the logger/formatter

Some loggers need to manage the log level by their own. This
member function let the implementation decide of that.
@par Since Boost 1.62
```

<a id="sym-1756214"></a>

## boost::unit_test::unit_test_log_formatter::get_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 294 · prototype

```
log_level boost::unit_test::unit_test_log_formatter::get_log_level() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755666)

Комментарий исходника

```
Returns the log level of the logger/formatter
@par Since Boost 1.62
```

<a id="sym-1756215"></a>

## boost::unit_test::unit_test_log_formatter::get_default_stream_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_log_formatter.hpp, строка 307 · function

```
std::string boost::unit_test::unit_test_log_formatter::get_default_stream_description() const
```

AST · строки 307–310

```
309 Возвращает "stdout"
```

<a id="sym-1756216"></a>

## boost::unit_test::unit_test_monitor_t::is_critical_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_monitor.hpp, строка 45 · function

```
bool boost::unit_test::unit_test_monitor_t::is_critical_error(error_level e)
```

Результат определяет оператор <= для левого операнда e и правого операнда fatal_error.

AST · строки 45–45

```
45 Возвращает e <= fatal_error
```

<a id="sym-1756217"></a>

## boost::unit_test::unit_test_monitor_t::execute_and_translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_monitor.hpp, строка 49 · prototype

```
error_level boost::unit_test::unit_test_monitor_t::execute_and_translate(boost::function<void ()> const & func,unsigned long int timeout_microseconds=0)
```

Комментарий исходника

```
monitor method
timeout is expressed in seconds
```

<a id="sym-1756218"></a>

## boost::unit_test::runtime_config::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 71 · prototype

```
BOOST_TEST_DECL void boost::unit_test::runtime_config::init(int & argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756219"></a>

## boost::unit_test::runtime_config::argument_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 78 · prototype

```
BOOST_TEST_DECL runtime::arguments_store const & boost::unit_test::runtime_config::argument_store()
```

Комментарий исходника

```
Access to arguments
```

<a id="sym-1756220"></a>

## boost::unit_test::runtime_config::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 82 · function

```
T const & boost::unit_test::runtime_config::get(runtime::cstring parameter_name)
```

AST · строки 82–85

```
84 Возвращает argument_store().get<T>( parameter_name )
```

<a id="sym-1756221"></a>

## boost::unit_test::runtime_config::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 87 · function

```
bool boost::unit_test::runtime_config::has(runtime::cstring parameter_name)
```

AST · строки 87–90

```
89 Возвращает argument_store().has( parameter_name )
```

<a id="sym-1756222"></a>

## boost::unit_test::runtime_config::save_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 93 · prototype

```
BOOST_TEST_DECL bool boost::unit_test::runtime_config::save_pattern()
```

Комментарий исходника

```
For public access
```

<a id="sym-1756223"></a>

## boost::unit_test::runtime_config::stream_holder::stream_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 102 · function

```
boost::unit_test::runtime_config::stream_holder::stream_holder(std::ostream & default_stream=std::cout)
```

AST · строки 102–105

```
103 Инициализирует — : m_stream( &default_stream )
104 Пустое тело функции.
```

<a id="sym-1756224"></a>

## boost::unit_test::runtime_config::stream_holder::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 107 · function

```
void boost::unit_test::runtime_config::stream_holder::setup(const const_string & stream_name,boost::function<void ()> const & cleaner_callback=boost::function<void ()> ())
```

AST · строки 107–136

```
110 Если (stream_name.empty())
111   Завершает вызов без значения
113 Если ( stream_name == "stderr" )
114   Записывает в m_stream значение &std::cerr
115   Если (cleaner_callback)
116     Записывает в m_cleaner значение boost::make_shared<callback_cleaner>(cleaner_callback)
118   Иначе
119     Вызывает m_cleaner.reset()
122 Иначе
122   Если ( stream_name == "stdout" )
123     Записывает в m_stream значение &std::cout
124     Если (cleaner_callback)
125       Записывает в m_cleaner значение boost::make_shared<callback_cleaner>(cleaner_callback)
127     Иначе
128       Вызывает m_cleaner.reset()
131   Иначе
132     Записывает в m_cleaner значение boost::make_shared<callback_cleaner>(cleaner_callback)
133     Вызывает m_cleaner->m_file.open( std::string(stream_name.begin(), stream_name.end()).c_str() )
134     Записывает в m_stream значение &m_cleaner->m_file
```

<a id="sym-1756225"></a>

## boost::unit_test::runtime_config::stream_holder::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 139 · function

```
std::ostream & boost::unit_test::runtime_config::stream_holder::ref() const
```

Границы Ctags · строки 139–139

```
139 Возвращает *m_stream
```

<a id="sym-1756226"></a>

## boost::unit_test::runtime_config::stream_holder::callback_cleaner::callback_cleaner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 143 · function

```
boost::unit_test::runtime_config::stream_holder::callback_cleaner::callback_cleaner(boost::function<void ()> cleaner_callback)
```

AST · строки 143–146

```
144 Инициализирует — : m_cleaner_callback(cleaner_callback) , m_file()
145 Пустое тело функции.
```

<a id="sym-1756227"></a>

## boost::unit_test::runtime_config::stream_holder::callback_cleaner::~callback_cleaner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_parameters.hpp, строка 147 · function

```
boost::unit_test::runtime_config::stream_holder::callback_cleaner::~callback_cleaner()
```

AST · строки 147–150

```
148 Если ( m_cleaner_callback )
149   Вызывает m_cleaner_callback()
```

<a id="sym-1756228"></a>

## BOOST_TEST_STRINGIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_suite.hpp, строка 383 · prototype

```
const boost::unit_test::framework::impl::master_test_suite_name_setter mtsetter (.trim ("\\"")) BOOST_TEST_STRINGIZE(BOOST_TEST_MODULE)
```

[Одноимённые определения макроса](macros.md#macro-146)

<a id="sym-1756229"></a>

## init_unit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/unit_test_suite.hpp, строка 387 · function

```
bool init_unit_test()
```

AST с фрагментами · строки 387–395

```
388 Операция — #else
389 Вложенное определение — ::boost::unit_test::test_suite*
```

<a id="sym-1756230"></a>

## boost::unit_test::utils::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 45 · function

```
std::pair<InputIter1,InputIter2> boost::unit_test::utils::mismatch(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2)
```

AST · строки 45–54

```
48 Цикл с условием — while( first1 != last1 && first2 != last2 && *first1 == *first2 )
49   Операция — ++first1
50   Операция — ++first2
53 Возвращает std::pair<InputIter1, InputIter2>(first1, first2)
```

<a id="sym-1756231"></a>

## boost::unit_test::utils::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 69 · function

```
std::pair<InputIter1,InputIter2> boost::unit_test::utils::mismatch(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,Predicate pred)
```

AST · строки 69–79

```
73 Цикл с условием — while( first1 != last1 && first2 != last2 && pred( *first1, *first2 ) )
74   Операция — ++first1
75   Операция — ++first2
78 Возвращает std::pair<InputIter1, InputIter2>(first1, first2)
```

<a id="sym-1756232"></a>

## boost::unit_test::utils::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 91 · function

```
ForwardIterator1 boost::unit_test::utils::find_first_not_of(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2)
```

AST · строки 91–101

```
94 Цикл с условием — while( first1 != last1 )
95   Если ( std::find( first2, last2, *first1 ) == last2 )
96     Выходит из ближайшего цикла или switch — break;
97   Операция — ++first1
100 Возвращает first1
```

<a id="sym-1756233"></a>

## boost::unit_test::utils::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 115 · function

```
ForwardIterator1 boost::unit_test::utils::find_first_not_of(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Predicate pred)
```

AST · строки 115–126

```
119 Цикл с условием — while( first1 != last1 )
120   Если ( std::find_if( first2, last2, BOOST_TEST_BIND1ST( pred, *first1 ) ) == last2 )
121     Выходит из ближайшего цикла или switch — break;
122   Операция — ++first1
125 Возвращает first1
```

<a id="sym-1756234"></a>

## boost::unit_test::utils::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 138 · function

```
BidirectionalIterator1 boost::unit_test::utils::find_last_of(BidirectionalIterator1 first1,BidirectionalIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2)
```

AST · строки 138–148

```
141 Если ( first1 == last1 || first2 == last2 )
142   Возвращает last1
144 Объявляет — BidirectionalIterator1 it1 = last1;
145 Цикл с условием — while( --it1 != first1 && std::find( first2, last2, *it1 ) == last2 )
147 Возвращает it1 == first1 && std::find( first2, last2, *it1 ) == last2 ? last1 : it1
```

<a id="sym-1756235"></a>

## boost::unit_test::utils::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 162 · function

```
BidirectionalIterator1 boost::unit_test::utils::find_last_of(BidirectionalIterator1 first1,BidirectionalIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Predicate pred)
```

AST · строки 162–173

```
166 Если ( first1 == last1 || first2 == last2 )
167   Возвращает last1
169 Объявляет — BidirectionalIterator1 it1 = last1;
170 Цикл с условием — while( --it1 != first1 && std::find_if( first2, last2, BOOST_TEST_BIND1ST( pred, *it1 ) ) == last2 )
172 Возвращает it1 == first1 && std::find_if( first2, last2, BOOST_TEST_BIND1ST( pred, *it1 ) ) == last2 ? last1 : it1
```

<a id="sym-1756236"></a>

## boost::unit_test::utils::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 185 · function

```
BidirectionalIterator1 boost::unit_test::utils::find_last_not_of(BidirectionalIterator1 first1,BidirectionalIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2)
```

AST · строки 185–195

```
188 Если ( first1 == last1 || first2 == last2 )
189   Возвращает last1
191 Объявляет — BidirectionalIterator1 it1 = last1;
192 Цикл с условием — while( --it1 != first1 && std::find( first2, last2, *it1 ) != last2 )
194 Возвращает it1 == first1 && std::find( first2, last2, *it1 ) != last2 ? last1 : it1
```

<a id="sym-1756237"></a>

## boost::unit_test::utils::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 209 · function

```
BidirectionalIterator1 boost::unit_test::utils::find_last_not_of(BidirectionalIterator1 first1,BidirectionalIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Predicate pred)
```

AST · строки 209–220

```
213 Если ( first1 == last1 || first2 == last2 )
214   Возвращает last1
216 Объявляет — BidirectionalIterator1 it1 = last1;
217 Цикл с условием — while( --it1 != first1 && std::find_if( first2, last2, BOOST_TEST_BIND1ST( pred, *it1 ) ) != last2 )
219 Возвращает it1 == first1 && std::find_if( first2, last2, BOOST_TEST_BIND1ST( pred, *it1 ) ) == last2 ? last1 : it1
```

<a id="sym-1756238"></a>

## boost::unit_test::utils::replace_all_occurrences_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 234 · function

```
StringClass boost::unit_test::utils::replace_all_occurrences_of(StringClass str,ForwardIterator first1,ForwardIterator last1,ForwardIterator first2,ForwardIterator last2)
```

AST · строки 234–247

```
238 Цикл — for(; first1 != last1 && first2 != last2; ++first1, ++first2)
239   Объявляет — std::size_t found = str.find( *first1 );
240   Цикл с условием — while( found != StringClass::npos )
241     Вызывает str.replace(found, first1->size(), *first2 )
242     Записывает в found значение str.find( *first1, found + first2->size() )
246 Возвращает str
```

<a id="sym-1756239"></a>

## boost::unit_test::utils::replace_all_occurrences_with_wildcards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/algorithm.hpp, строка 268 · function

```
StringClass boost::unit_test::utils::replace_all_occurrences_with_wildcards(StringClass str,ForwardIterator it_string_to_find,ForwardIterator it_string_to_find_end,ForwardIterator it_string_to_replace,ForwardIterator it_string_to_replace_end)
```

AST · строки 268–320

```
273 Цикл — for(; it_string_to_find != it_string_to_find_end && it_string_to_replace != it_string_to_replace_end; ++it_string_to_find, ++ it_string_to_replace)
276   Объявляет — std::size_t wildcard_pos = it_string_to_find->find("*");
277   Если (wildcard_pos == StringClass::npos)
278     Объявляет — ForwardIterator it_to_find_current_end(it_string_to_find);
279     Объявляет — ForwardIterator it_to_replace_current_end(it_string_to_replace);
280     Записывает в str значение replace_all_occurrences_of( str, it_string_to_find, ++it_to_find_current_end, it_string_to_replace, ++it_to_replace_current_end)
284     Переходит к следующей итерации — continue;
287   Объявляет — std::size_t wildcard_pos_replace = it_string_to_replace->find("*");
289   Объявляет — std::size_t found_begin = str.find( it_string_to_find->substr(0, wildcard_pos) );
290   Цикл с условием — while( found_begin != StringClass::npos )
291     Объявляет — std::size_t found_end = str.find(it_string_to_find->substr(wildcard_pos+1), found_begin + wildcard_pos + 1);
292     Если ( found_end != StringClass::npos )
294       Если ( wildcard_pos_replace == StringClass::npos )
295         Объявляет — StringClass replace_content = *it_string_to_replace;
296         Вызывает str.replace( found_begin, found_end + (it_string_to_find->size() - wildcard_pos - 1 ) - found_begin, replace_content)
300       Иначе
301         Объявляет — StringClass replace_content = it_string_to_replace->substr(0, wildcard_pos_replace) + str.substr(found_begin + wildcard_pos, found_end - found_begin - wildcard_pos) + it_string_to_replace->substr(wildcard_pos_replace+1) ;
306         Вызывает str.replace( found_begin, found_end + (it_string_to_find->size() - wildcard_pos - 1 ) - found_begin, replace_content)
315     Записывает в found_begin значение str.find( it_string_to_find->substr(0, wildcard_pos), found_begin + 1 )
319 Возвращает str
```

<a id="sym-1756240"></a>

## boost::unit_test::assign_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/assign_op.hpp, строка 28 · function

```
void boost::unit_test::assign_op(T & t,S const & s,long)
```

Выполняет присваивание t из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в t значение s
```

<a id="sym-1756241"></a>

## boost::unit_test::basic_cstring::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 68 · prototype

```
boost::unit_test::basic_cstring::BOOST_STATIC_CONSTANT(size_type,npos=static_cast<size_type> (-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1756242"></a>

## boost::unit_test::basic_cstring::null_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 75 · prototype

```
pointer boost::unit_test::basic_cstring::null_str()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756289)

<a id="sym-1756243"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 78 · prototype

```
boost::unit_test::basic_cstring::basic_cstring()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756290)

Комментарий исходника

```
Constructors; default copy constructor is generated by compiler
```

<a id="sym-1756244"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 79 · prototype

```
boost::unit_test::basic_cstring::basic_cstring(basic_cstring const &)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756291)

<a id="sym-1756245"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 80 · prototype

```
boost::unit_test::basic_cstring::basic_cstring(std_string const & s)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756292)

<a id="sym-1756246"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 81 · prototype

```
boost::unit_test::basic_cstring::basic_cstring(pointer s)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756293)

<a id="sym-1756247"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 83 · function

```
boost::unit_test::basic_cstring::basic_cstring(pointer s,LenType len)
```

AST · строки 83–83

```
83 Инициализирует — : m_begin( s ), m_end( m_begin + len )
83 Пустое тело функции.
```

<a id="sym-1756248"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 84 · prototype

```
boost::unit_test::basic_cstring::basic_cstring(pointer first,pointer last)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756294)

<a id="sym-1756249"></a>

## boost::unit_test::basic_cstring::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 87 · prototype

```
value_ret_type boost::unit_test::basic_cstring::operator [](size_type index) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756295)

Комментарий исходника

```
data access methods
```

<a id="sym-1756250"></a>

## boost::unit_test::basic_cstring::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 88 · prototype

```
value_ret_type boost::unit_test::basic_cstring::at(size_type index) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756296)

<a id="sym-1756251"></a>

## boost::unit_test::basic_cstring::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 91 · prototype

```
size_type boost::unit_test::basic_cstring::size() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756297)

Комментарий исходника

```
size operators
```

<a id="sym-1756252"></a>

## boost::unit_test::basic_cstring::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 92 · prototype

```
bool boost::unit_test::basic_cstring::is_empty() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756298)

<a id="sym-1756253"></a>

## boost::unit_test::basic_cstring::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 93 · prototype

```
void boost::unit_test::basic_cstring::clear()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756300)

<a id="sym-1756254"></a>

## boost::unit_test::basic_cstring::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 94 · prototype

```
void boost::unit_test::basic_cstring::resize(size_type new_len)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756301)

<a id="sym-1756255"></a>

## boost::unit_test::basic_cstring::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 97 · prototype

```
bool boost::unit_test::basic_cstring::empty() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756299)

Комментарий исходника

```
!! only for STL container conformance use is_empty instead
```

<a id="sym-1756256"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 100 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_right(size_type trim_size)
```

Употребления имени в той же области · [строка 429](symbols-1757.md#sym-1756308)

Комментарий исходника

```
Trimming
```

<a id="sym-1756257"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 101 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_left(size_type trim_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 428](symbols-1757.md#sym-1756308)

<a id="sym-1756258"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 102 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_right(iterator it)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-1757.md#sym-1756308)

<a id="sym-1756259"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 103 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_left(iterator it)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 428](symbols-1757.md#sym-1756308)

<a id="sym-1756260"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 105 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_left(self_type exclusions=self_type ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 428](symbols-1757.md#sym-1756308)

<a id="sym-1756261"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 106 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_right(self_type exclusions=self_type ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-1757.md#sym-1756308)

<a id="sym-1756262"></a>

## boost::unit_test::basic_cstring::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 107 · prototype

```
self_type & boost::unit_test::basic_cstring::trim(self_type exclusions=self_type ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1756263"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 110 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_left(self_type exclusions)
```

Употребления имени в той же области · [строка 428](symbols-1757.md#sym-1756308)

Комментарий исходника

```
VA C++/XL C++ v6 and v8 has in this case a problem with the default arguments.
```

<a id="sym-1756264"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 111 · prototype

```
self_type & boost::unit_test::basic_cstring::trim_right(self_type exclusions)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-1757.md#sym-1756308)

<a id="sym-1756265"></a>

## boost::unit_test::basic_cstring::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 112 · prototype

```
self_type & boost::unit_test::basic_cstring::trim(self_type exclusions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756266"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 113 · function

```
self_type & boost::unit_test::basic_cstring::trim_left()
```

Границы Ctags · строки 113–113

```
113 Возвращает trim_left( self_type() )
```

<a id="sym-1756267"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 114 · function

```
self_type & boost::unit_test::basic_cstring::trim_right()
```

Границы Ctags · строки 114–114

```
114 Возвращает trim_right( self_type() )
```

<a id="sym-1756268"></a>

## boost::unit_test::basic_cstring::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 115 · function

```
self_type & boost::unit_test::basic_cstring::trim()
```

Границы Ctags · строки 115–115

```
115 Возвращает trim( self_type() )
```

<a id="sym-1756269"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 119 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::operator =(self_type const & s)
```

Комментарий исходника

```
Assignment operators
```

<a id="sym-1756270"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 120 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::operator =(std_string const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756271"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 121 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::operator =(pointer s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756272"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 124 · function

```
basic_cstring & boost::unit_test::basic_cstring::assign(basic_cstring<CharT2> const & s)
```

Границы Ctags · строки 124–127

```
126 Возвращает *this = basic_cstring<CharT>( s.begin(), s.end() )
```

<a id="sym-1756273"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 129 · function

```
basic_cstring & boost::unit_test::basic_cstring::assign(self_type const & s,PosType pos,LenType len)
```

Границы Ctags · строки 129–132

```
131 Возвращает *this = self_type( s.m_begin + pos, len )
```

<a id="sym-1756274"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 134 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::assign(std_string const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756275"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 136 · function

```
basic_cstring & boost::unit_test::basic_cstring::assign(std_string const & s,PosType pos,LenType len)
```

Границы Ctags · строки 136–139

```
138 Возвращает *this = self_type( s.c_str() + pos, len )
```

<a id="sym-1756276"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 140 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::assign(pointer s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756277"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 142 · function

```
basic_cstring & boost::unit_test::basic_cstring::assign(pointer s,LenType len)
```

Границы Ctags · строки 142–145

```
144 Возвращает *this = self_type( s, len )
```

<a id="sym-1756278"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 146 · prototype

```
basic_cstring & boost::unit_test::basic_cstring::assign(pointer f,pointer l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756279"></a>

## boost::unit_test::basic_cstring::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 149 · prototype

```
void boost::unit_test::basic_cstring::swap(self_type & s)
```

Комментарий исходника

```
swapping
```

<a id="sym-1756280"></a>

## boost::unit_test::basic_cstring::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 152 · prototype

```
iterator boost::unit_test::basic_cstring::begin()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756316)

Комментарий исходника

```
Iterators
```

<a id="sym-1756281"></a>

## boost::unit_test::basic_cstring::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 153 · prototype

```
const_iterator boost::unit_test::basic_cstring::begin() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756317)

<a id="sym-1756282"></a>

## boost::unit_test::basic_cstring::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 154 · prototype

```
iterator boost::unit_test::basic_cstring::end()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756318)

<a id="sym-1756283"></a>

## boost::unit_test::basic_cstring::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 155 · prototype

```
const_iterator boost::unit_test::basic_cstring::end() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756319)

<a id="sym-1756284"></a>

## boost::unit_test::basic_cstring::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 160 · prototype

```
size_type boost::unit_test::basic_cstring::find(basic_cstring) const
```

Комментарий исходника

```
substring search operation
```

<a id="sym-1756285"></a>

## boost::unit_test::basic_cstring::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 161 · prototype

```
size_type boost::unit_test::basic_cstring::rfind(basic_cstring) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1756286"></a>

## boost::unit_test::basic_cstring::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 162 · prototype

```
self_type boost::unit_test::basic_cstring::substr(size_type beg_index,size_type end_index=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1756287"></a>

## boost::unit_test::basic_cstring::default_trim_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 165 · prototype

```
self_type boost::unit_test::basic_cstring::default_trim_ex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1756288"></a>

## boost::unit_test::stringview_cstring_helper::stringview_cstring_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 186 · function

```
boost::unit_test::stringview_cstring_helper::stringview_cstring_helper(string_view_t const & sv)
```

AST · строки 186–188

```
187 Инициализирует — : basic_cstring<CharT>(const_cast<CharT*>(sv.data()), sv.size())
188 Пустое тело функции.
```

<a id="sym-1756289"></a>

## boost::unit_test::basic_cstring::null_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 206 · function

```
basic_cstring<CharT>::pointer boost::unit_test::basic_cstring::null_str()
```

Применяет унарный оператор & к null и возвращает результат.

AST · строки 206–209

```
208 Возвращает &null
```

<a id="sym-1756290"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 215 · function

```
boost::unit_test::basic_cstring::basic_cstring()
```

AST · строки 215–219

```
216 Инициализирует — : m_begin( null_str() ) , m_end( m_begin )
218 Пустое тело функции.
```

<a id="sym-1756291"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 225 · function

```
boost::unit_test::basic_cstring::basic_cstring(basic_cstring const & s)
```

AST · строки 225–229

```
226 Инициализирует — : m_begin( s.m_begin ) , m_end( s.m_end )
228 Пустое тело функции.
```

<a id="sym-1756292"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 235 · function

```
boost::unit_test::basic_cstring::basic_cstring(std_string const & s)
```

AST · строки 235–239

```
236 Инициализирует — : m_begin( s.c_str() ) , m_end( m_begin + s.size() )
238 Пустое тело функции.
```

<a id="sym-1756293"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 245 · function

```
boost::unit_test::basic_cstring::basic_cstring(pointer s)
```

AST · строки 245–249

```
246 Инициализирует — : m_begin( s ? s : null_str() ) , m_end ( m_begin + (s ? traits_type::length( s ) : 0 ) )
248 Пустое тело функции.
```

<a id="sym-1756294"></a>

## boost::unit_test::basic_cstring::basic_cstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 255 · function

```
boost::unit_test::basic_cstring::basic_cstring(pointer first,pointer last)
```

AST · строки 255–259

```
256 Инициализирует — : m_begin( first ) , m_end( last )
258 Пустое тело функции.
```

<a id="sym-1756295"></a>

## boost::unit_test::basic_cstring::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 265 · function

```
basic_cstring<CharT>::value_ret_type boost::unit_test::basic_cstring::operator [](size_type index) const
```

Возвращает результат индексирования m_begin значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_begin.

AST · строки 265–268

```
267 Возвращает m_begin[index]
```

<a id="sym-1756296"></a>

## boost::unit_test::basic_cstring::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 274 · function

```
basic_cstring<CharT>::value_ret_type boost::unit_test::basic_cstring::at(size_type index) const
```

AST · строки 274–280

```
276 Если ( m_begin + index >= m_end )
277   Возвращает static_cast<value_type>(0)
279 Возвращает m_begin[index]
```

<a id="sym-1756297"></a>

## boost::unit_test::basic_cstring::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 286 · function

```
basic_cstring<CharT>::size_type boost::unit_test::basic_cstring::size() const
```

AST · строки 286–289

```
288 Возвращает static_cast<size_type>(m_end - m_begin)
```

<a id="sym-1756298"></a>

## boost::unit_test::basic_cstring::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 295 · function

```
bool boost::unit_test::basic_cstring::is_empty() const
```

Результат определяет оператор == для левого операнда m_end и правого операнда m_begin.

AST · строки 295–298

```
297 Возвращает m_end == m_begin
```

<a id="sym-1756299"></a>

## boost::unit_test::basic_cstring::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 304 · function

```
bool boost::unit_test::basic_cstring::empty() const
```

Возвращает результат is_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает is_empty()
```

<a id="sym-1756300"></a>

## boost::unit_test::basic_cstring::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 313 · function

```
void boost::unit_test::basic_cstring::clear()
```

Выполняет присваивание m_begin из m_end. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в m_begin значение m_end
```

<a id="sym-1756301"></a>

## boost::unit_test::basic_cstring::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 322 · function

```
void boost::unit_test::basic_cstring::resize(size_type new_len)
```

AST · строки 322–326

```
324 Если ( m_begin + new_len < m_end )
325   Записывает в m_end значение m_begin + new_len
```

<a id="sym-1756302"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 332 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_left(size_type trim_size)
```

AST · строки 332–339

```
334 Обновляет m_begin операцией += с trim_size
335 Если ( m_end <= m_begin )
336   Вызывает clear()
338 Возвращает *this
```

<a id="sym-1756303"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 345 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_left(iterator it)
```

AST · строки 345–352

```
347 Записывает в m_begin значение it
348 Если ( m_end <= m_begin )
349   Вызывает clear()
351 Возвращает *this
```

<a id="sym-1756304"></a>

## boost::unit_test::basic_cstring::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 358 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_left(basic_cstring exclusions)
```

AST · строки 358–370

```
360 Если ( exclusions.is_empty() )
361   Записывает в exclusions значение default_trim_ex()
363 Объявляет — iterator it;
364 Цикл — for( it = begin(); it != end(); ++it )
365   Если ( traits_type::find( exclusions.begin(), exclusions.size(), *it ) == reinterpret_cast<pointer>(0) )
366     Выходит из ближайшего цикла или switch — break;
369 Возвращает trim_left( it )
```

<a id="sym-1756305"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 376 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_right(size_type trim_size)
```

AST · строки 376–383

```
378 Обновляет m_end операцией -= с trim_size
379 Если ( m_end <= m_begin )
380   Вызывает clear()
382 Возвращает *this
```

<a id="sym-1756306"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 389 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_right(iterator it)
```

AST · строки 389–396

```
391 Записывает в m_end значение it
392 Если ( m_end <= m_begin )
393   Вызывает clear()
395 Возвращает *this
```

<a id="sym-1756307"></a>

## boost::unit_test::basic_cstring::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 402 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim_right(basic_cstring exclusions)
```

AST · строки 402–420

```
404 Если (!size())
405   Возвращает *this
408 Если ( exclusions.is_empty() )
409   Записывает в exclusions значение default_trim_ex()
411 Объявляет — iterator it = end();
413 Тело цикла — do
414   Операция — --it
415   Если ( self_type::traits_type::find( exclusions.begin(), exclusions.size(), *it ) == reinterpret_cast<pointer>(0) )
416     Выходит из ближайшего цикла или switch — break;
413 Условие продолжения — (it != begin())
419 Возвращает trim_right( it + 1 )
```

<a id="sym-1756308"></a>

## boost::unit_test::basic_cstring::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 426 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::trim(basic_cstring exclusions)
```

AST · строки 426–432

```
428 Вызывает trim_left( exclusions )
429 Вызывает trim_right( exclusions )
431 Возвращает *this
```

<a id="sym-1756309"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 438 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::operator =(basic_cstring<CharT> const & s)
```

AST · строки 438–444

```
440 Записывает в m_begin значение s.m_begin
441 Записывает в m_end значение s.m_end
443 Возвращает *this
```

<a id="sym-1756310"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 450 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::operator =(std_string const & s)
```

AST · строки 450–453

```
452 Возвращает *this = self_type( s )
```

<a id="sym-1756311"></a>

## boost::unit_test::basic_cstring::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 459 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::operator =(pointer s)
```

AST · строки 459–462

```
461 Возвращает *this = self_type( s )
```

<a id="sym-1756312"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 468 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::assign(std_string const & s)
```

AST · строки 468–471

```
470 Возвращает *this = self_type( s )
```

<a id="sym-1756313"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 477 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::assign(pointer s)
```

AST · строки 477–480

```
479 Возвращает *this = self_type( s )
```

<a id="sym-1756314"></a>

## boost::unit_test::basic_cstring::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 486 · function

```
basic_cstring<CharT> & boost::unit_test::basic_cstring::assign(pointer f,pointer l)
```

AST · строки 486–489

```
488 Возвращает *this = self_type( f, l )
```

<a id="sym-1756315"></a>

## boost::unit_test::basic_cstring::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 495 · function

```
void boost::unit_test::basic_cstring::swap(basic_cstring<CharT> & s)
```

AST · строки 495–506

```
498 Объявляет — pointer tmp1 = m_begin;
499 Объявляет — pointer tmp2 = m_end;
501 Записывает в m_begin значение s.m_begin
502 Записывает в m_end значение s.m_end
504 Записывает в s.m_begin значение tmp1
505 Записывает в s.m_end значение tmp2
```

<a id="sym-1756316"></a>

## boost::unit_test::basic_cstring::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 512 · function

```
basic_cstring<CharT>::iterator boost::unit_test::basic_cstring::begin()
```

AST · строки 512–515

```
514 Возвращает m_begin
```

<a id="sym-1756317"></a>

## boost::unit_test::basic_cstring::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 521 · function

```
basic_cstring<CharT>::const_iterator boost::unit_test::basic_cstring::begin() const
```

AST · строки 521–524

```
523 Возвращает m_begin
```

<a id="sym-1756318"></a>

## boost::unit_test::basic_cstring::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 530 · function

```
basic_cstring<CharT>::iterator boost::unit_test::basic_cstring::end()
```

AST · строки 530–533

```
532 Возвращает m_end
```

<a id="sym-1756319"></a>

## boost::unit_test::basic_cstring::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 539 · function

```
basic_cstring<CharT>::const_iterator boost::unit_test::basic_cstring::end() const
```

AST · строки 539–542

```
541 Возвращает m_end
```

<a id="sym-1756320"></a>

## boost::unit_test::basic_cstring::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 548 · function

```
basic_cstring<CharT>::size_type boost::unit_test::basic_cstring::find(basic_cstring<CharT> str) const
```

AST · строки 548–561

```
550 Если ( str.is_empty() || str.size() > size() )
551   Возвращает npos
553 Объявляет — const_iterator last = end() - str.size() + 1;
555 Цикл — for( const_iterator it = begin(); it != last; ++it )
556   Если ( traits_type::compare( it, str.begin(), str.size() ) == 0 )
557     Возвращает static_cast<size_type>(it - begin())
560 Возвращает npos
```

<a id="sym-1756321"></a>

## boost::unit_test::basic_cstring::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 567 · function

```
basic_cstring<CharT>::size_type boost::unit_test::basic_cstring::rfind(basic_cstring<CharT> str) const
```

AST · строки 567–582

```
569 Если ( str.is_empty() || str.size() > size() )
570   Возвращает npos
572 Объявляет — const_iterator first = begin();
574 Цикл — for( const_iterator it = end() - str.size(); it != first; --it )
575   Если ( traits_type::compare( it, str.begin(), str.size() ) == 0 )
576     Возвращает static_cast<size_type>(it - begin())
578 Если ( traits_type::compare( first, str.begin(), str.size() ) == 0 )
579   Возвращает static_cast<size_type>(0)
580 Иначе
581   Возвращает npos
```

<a id="sym-1756322"></a>

## boost::unit_test::basic_cstring::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 588 · function

```
basic_cstring<CharT> boost::unit_test::basic_cstring::substr(size_type beg_index,size_type end_index) const
```

AST · строки 588–595

```
590 Возвращает beg_index > size() ? self_type() : end_index > size() ? self_type( m_begin + beg_index, m_end ) : self_type( m_begin + beg_index, m_begin + end_index )
```

<a id="sym-1756323"></a>

## boost::unit_test::basic_cstring::default_trim_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 601 · function

```
basic_cstring<CharT> boost::unit_test::basic_cstring::default_trim_ex()
```

AST · строки 601–606

```
603 Объявляет — static CharT ws[3] = { CharT(' '), CharT('\t'), CharT('\n') };
605 Возвращает self_type( ws, 3 )
```

<a id="sym-1756324"></a>

## boost::unit_test::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 616 · function

```
bool boost::unit_test::operator ==(basic_cstring<CharT1> const & s1,basic_cstring<CharT2> const & s2)
```

AST · строки 616–621

```
618 Операция — typedef typename basic_cstring<CharT1>::traits_type traits_type;
619 Возвращает s1.size() == s2.size() && traits_type::compare( s1.begin(), s2.begin(), s1.size() ) == 0
```

<a id="sym-1756325"></a>

## boost::unit_test::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 627 · function

```
bool boost::unit_test::operator ==(basic_cstring<CharT1> const & s1,CharT2 * s2)
```

AST · строки 627–634

```
629 Ветка препроцессора — #if !defined(__DMC__)
630   Возвращает s1 == basic_cstring<CharT2>( s2 )
631   Ветка препроцессора — #else
632     Возвращает s1 == basic_cstring<CharT2 const>( s2 )
```

<a id="sym-1756326"></a>

## boost::unit_test::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 640 · function

```
bool boost::unit_test::operator ==(basic_cstring<CharT> const & s1,typename basic_cstring<CharT>::std_string const & s2)
```

AST · строки 640–643

```
642 Возвращает s1 == basic_cstring<CharT>( s2 )
```

<a id="sym-1756327"></a>

## boost::unit_test::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 649 · function

```
bool boost::unit_test::operator ==(CharT1 * s2,basic_cstring<CharT2> const & s1)
```

Результат определяет оператор == для левого операнда s1 и правого операнда s2.

AST · строки 649–652

```
651 Возвращает s1 == s2
```

<a id="sym-1756328"></a>

## boost::unit_test::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 658 · function

```
bool boost::unit_test::operator ==(typename basic_cstring<CharT>::std_string const & s2,basic_cstring<CharT> const & s1)
```

Результат определяет оператор == для левого операнда s1 и правого операнда s2.

AST · строки 658–661

```
660 Возвращает s1 == s2
```

<a id="sym-1756329"></a>

## boost::unit_test::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 667 · function

```
bool boost::unit_test::operator !=(basic_cstring<CharT> const & s1,CharT * s2)
```

AST · строки 667–670

```
669 Возвращает !(s1 == s2)
```

<a id="sym-1756330"></a>

## boost::unit_test::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 676 · function

```
bool boost::unit_test::operator !=(CharT * s2,basic_cstring<CharT> const & s1)
```

AST · строки 676–679

```
678 Возвращает !(s1 == s2)
```

<a id="sym-1756331"></a>

## boost::unit_test::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 685 · function

```
bool boost::unit_test::operator !=(basic_cstring<CharT> const & s1,basic_cstring<CharT> const & s2)
```

AST · строки 685–688

```
687 Возвращает !(s1 == s2)
```

<a id="sym-1756332"></a>

## boost::unit_test::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 694 · function

```
bool boost::unit_test::operator !=(basic_cstring<CharT> const & s1,typename basic_cstring<CharT>::std_string const & s2)
```

AST · строки 694–697

```
696 Возвращает !(s1 == s2)
```

<a id="sym-1756333"></a>

## boost::unit_test::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 703 · function

```
bool boost::unit_test::operator !=(typename basic_cstring<CharT>::std_string const & s2,basic_cstring<CharT> const & s1)
```

AST · строки 703–706

```
705 Возвращает !(s1 == s2)
```

<a id="sym-1756334"></a>

## boost::unit_test::first_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 716 · function

```
basic_cstring<CharT>::value_ret_type boost::unit_test::first_char(basic_cstring<CharT> source)
```

AST · строки 716–721

```
718 Операция — typedef typename basic_cstring<CharT>::value_ret_type res_type;
720 Возвращает source.is_empty() ? static_cast<res_type>(0) : *source.begin()
```

<a id="sym-1756335"></a>

## boost::unit_test::last_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 731 · function

```
basic_cstring<CharT>::value_ret_type boost::unit_test::last_char(basic_cstring<CharT> source)
```

AST · строки 731–736

```
733 Операция — typedef typename basic_cstring<CharT>::value_ret_type res_type;
735 Возвращает source.is_empty() ? static_cast<res_type>(0) : *(source.end()-1)
```

<a id="sym-1756336"></a>

## boost::unit_test::assign_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 746 · function

```
void boost::unit_test::assign_op(std::basic_string<CharT1> & target,basic_cstring<CharT2> src,int)
```

AST · строки 746–749

```
748 Вызывает target.assign( src.begin(), src.size() )
```

<a id="sym-1756337"></a>

## boost::unit_test::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 755 · function

```
std::basic_string<CharT1> & boost::unit_test::operator +=(std::basic_string<CharT1> & target,basic_cstring<CharT2> const & str)
```

AST · строки 755–759

```
757 Вызывает target.append( str.begin(), str.end() )
758 Возвращает target
```

<a id="sym-1756338"></a>

## boost::unit_test::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/basic_cstring.hpp, строка 765 · function

```
std::basic_string<CharT1> boost::unit_test::operator +(std::basic_string<CharT1> const & lhs,basic_cstring<CharT2> const & rhs)
```

AST · строки 765–771

```
767 Объявляет — std::basic_string<CharT1> res( lhs );
769 Вызывает res.append( rhs.begin(), rhs.end() )
770 Возвращает res
```

<a id="sym-1756339"></a>

## boost::unit_test::ut_detail::bcs_char_traits_impl::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 60 · function

```
bool boost::unit_test::ut_detail::bcs_char_traits_impl::eq(CharT c1,CharT c2)
```

Результат определяет оператор == для левого операнда c1 и правого операнда c2.

AST · строки 60–63

```
62 Возвращает c1 == c2
```

<a id="sym-1756340"></a>

## boost::unit_test::ut_detail::bcs_char_traits_impl::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 64 · function

```
bool boost::unit_test::ut_detail::bcs_char_traits_impl::lt(CharT c1,CharT c2)
```

Результат определяет оператор < для левого операнда c1 и правого операнда c2.

AST · строки 64–67

```
66 Возвращает c1 < c2
```

<a id="sym-1756341"></a>

## boost::unit_test::ut_detail::bcs_char_traits_impl::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 69 · function

```
int boost::unit_test::ut_detail::bcs_char_traits_impl::compare(const_char * cstr1,const_char * cstr2,std::size_t n)
```

AST · строки 69–80

```
71 Цикл с условием — while( n > 0 )
72   Если ( !eq( *cstr1, *cstr2 ) )
73     Возвращает lt( *cstr1, *cstr2 ) ? -1 : 1
74   Операция — ++cstr1
75   Операция — ++cstr2
76   Операция — --n
79 Возвращает 0
```

<a id="sym-1756342"></a>

## boost::unit_test::ut_detail::bcs_char_traits_impl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 82 · function

```
std::size_t boost::unit_test::ut_detail::bcs_char_traits_impl::length(const_char * cstr)
```

AST · строки 82–91

```
84 Объявляет — const_char null_char = CharT();
86 Объявляет — const_char* ptr = cstr;
87 Цикл с условием — while( !eq( *ptr, null_char ) )
88   Операция — ++ptr
90 Возвращает ptr - cstr
```

<a id="sym-1756343"></a>

## boost::unit_test::ut_detail::bcs_char_traits_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 93 · function

```
const_char * boost::unit_test::ut_detail::bcs_char_traits_impl::find(const_char * s,std::size_t n,CharT c)
```

AST · строки 93–103

```
95 Цикл с условием — while( n > 0 )
96   Если ( eq( *s, c ) )
97     Возвращает s
99   Операция — ++s
100   Операция — --n
102 Возвращает 0
```

<a id="sym-1756344"></a>

## boost::unit_test::ut_detail::char_traits_with_find::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/bcs_char_traits.hpp, строка 109 · function

```
CharT const * boost::unit_test::ut_detail::char_traits_with_find::find(CharT const * s,std::size_t n,CharT c)
```

AST · строки 109–119

```
111 Цикл с условием — while( n > 0 )
112   Если ( eq( *s, c ) )
113     Возвращает s
115   Операция — ++s
116   Операция — --n
118 Возвращает 0
```

<a id="sym-1756345"></a>

## boost::unit_test::ut_detail::case_ins::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 46 · function

```
bool boost::unit_test::ut_detail::case_ins::eq(CharT c1,CharT c2)
```

AST · строки 46–46

```
46 Возвращает (std::toupper)( c1 ) == (std::toupper)( c2 )
```

<a id="sym-1756346"></a>

## boost::unit_test::ut_detail::case_ins::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 47 · function

```
bool boost::unit_test::ut_detail::case_ins::lt(CharT c1,CharT c2)
```

AST · строки 47–47

```
47 Возвращает (std::toupper)( c1 ) < (std::toupper)( c2 )
```

<a id="sym-1756347"></a>

## boost::unit_test::ut_detail::case_ins::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 49 · function

```
int boost::unit_test::ut_detail::case_ins::compare(CharT const * s1,CharT const * s2,std::size_t n)
```

AST · строки 49–56

```
51 Цикл — for( std::size_t i = 0; i < n; ++i )
52   Если ( !eq( s1[i], s2[i] ) )
53     Возвращает lt( s1[i], s2[i] ) ? -1 : 1
55 Возвращает 0
```

<a id="sym-1756348"></a>

## boost::unit_test::case_ins_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 67 · function

```
bool boost::unit_test::case_ins_eq(basic_cstring<CharT> x,basic_cstring<CharT> y)
```

AST · строки 67–70

```
69 Возвращает x.size() == y.size() && ut_detail::case_ins<CharT>::compare( x.begin(), y.begin(), x.size() ) == 0
```

<a id="sym-1756349"></a>

## boost::unit_test::case_ins_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 86 · function

```
bool boost::unit_test::case_ins_less::operator ()(basic_cstring<CharT> x,basic_cstring<CharT> y) const
```

AST · строки 86–91

```
88 Возвращает x.size() != y.size() ? x.size() < y.size() : ut_detail::case_ins<CharT>::compare( x.begin(), y.begin(), x.size() ) < 0
```

<a id="sym-1756350"></a>

## boost::unit_test::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 102 · function

```
bool boost::unit_test::operator <(boost::unit_test::basic_cstring<CharT> const & x,boost::unit_test::basic_cstring<CharT> const & y)
```

AST · строки 102–109

```
105 Операция — typedef typename boost::unit_test::basic_cstring<CharT>::traits_type traits_type;
106 Возвращает x.size() != y.size() ? x.size() < y.size() : traits_type::compare( x.begin(), y.begin(), x.size() ) < 0
```

<a id="sym-1756351"></a>

## boost::unit_test::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 115 · function

```
bool boost::unit_test::operator <=(boost::unit_test::basic_cstring<CharT> const & x,boost::unit_test::basic_cstring<CharT> const & y)
```

AST · строки 115–119

```
118 Возвращает !(y < x)
```

<a id="sym-1756352"></a>

## boost::unit_test::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 125 · function

```
bool boost::unit_test::operator >(boost::unit_test::basic_cstring<CharT> const & x,boost::unit_test::basic_cstring<CharT> const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 125–129

```
128 Возвращает y < x
```

<a id="sym-1756353"></a>

## boost::unit_test::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/compare.hpp, строка 135 · function

```
bool boost::unit_test::operator >=(boost::unit_test::basic_cstring<CharT> const & x,boost::unit_test::basic_cstring<CharT> const & y)
```

AST · строки 135–139

```
138 Возвращает !(x < y)
```

<a id="sym-1756354"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/basic_cstring/io.hpp, строка 37 · function

```
std::ostream & boost::unit_test::operator <<(std::ostream & os,basic_cstring<CharT> const & str)
```

AST · строки 37–45

```
39 Операция — typedef typename ut_detail::bcs_base_char<CharT>::type char_type;
40 Объявляет — char_type const* const beg = reinterpret_cast<char_type const* const>( str.begin() );
41 Объявляет — char_type const* const end = reinterpret_cast<char_type const* const>( str.end() );
42 Операция — os << std::basic_string<char_type>( beg, end - beg )
44 Возвращает os
```

<a id="sym-1756355"></a>

## boost::unit_test::class_property::class_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 53 · function

```
boost::unit_test::class_property::class_property()
```

AST · строки 53–53

```
53 Инициализирует — : value( PropertyType() )
53 Пустое тело функции.
```

<a id="sym-1756356"></a>

## boost::unit_test::class_property::class_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 54 · function

```
boost::unit_test::class_property::class_property(write_param_t init_value)
```

AST · строки 54–55

```
55 Инициализирует — : value( init_value )
55 Пустое тело функции.
```

<a id="sym-1756357"></a>

## boost::unit_test::class_property::operator read_access_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 58 · function

```
boost::unit_test::class_property::operator read_access_t() const
```

Границы Ctags · строки 58–58

```
58 Возвращает value
```

<a id="sym-1756358"></a>

## boost::unit_test::class_property::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 59 · function

```
read_access_t boost::unit_test::class_property::get() const
```

AST · строки 59–59

```
59 Возвращает value
```

<a id="sym-1756359"></a>

## boost::unit_test::class_property::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 60 · function

```
bool boost::unit_test::class_property::operator !() const
```

Возвращает результат применения оператора ! к value.

AST · строки 60–60

```
60 Возвращает !value
```

<a id="sym-1756360"></a>

## boost::unit_test::class_property::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 61 · function

```
address_res_t boost::unit_test::class_property::operator &() const
```

Применяет унарный оператор & к value и возвращает результат.

AST · строки 61–61

```
61 Возвращает &value
```

<a id="sym-1756361"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 76 · function

```
std::ostream & boost::unit_test::operator <<(std::ostream & os,class_property<PropertyType> const & p)
```

Границы Ctags · строки 76–87

```
86 Возвращает os << p.get()
```

<a id="sym-1756362"></a>

## boost::unit_test::readonly_property::readonly_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 130 · function

```
boost::unit_test::readonly_property::readonly_property()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1756363"></a>

## boost::unit_test::readonly_property::readonly_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 131 · function

```
boost::unit_test::readonly_property::readonly_property(write_param_t init_value)
```

AST · строки 131–131

```
131 Инициализирует — : base_prop( init_value )
131 Пустое тело функции.
```

<a id="sym-1756364"></a>

## boost::unit_test::readonly_property::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 134 · function

```
arrow_res_t boost::unit_test::readonly_property::operator ->() const
```

Возвращает результат boost::addressof с аргументами  base_prop::value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает boost::addressof( base_prop::value )
```

<a id="sym-1756365"></a>

## boost::unit_test::readwrite_property::readwrite_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 173 · function

```
boost::unit_test::readwrite_property::readwrite_property()
```

AST · строки 173–173

```
173 Инициализирует — : base_prop()
173 Пустое тело функции.
```

<a id="sym-1756366"></a>

## boost::unit_test::readwrite_property::readwrite_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 174 · function

```
boost::unit_test::readwrite_property::readwrite_property(write_param_t init_value)
```

AST · строки 174–174

```
174 Инициализирует — : base_prop( init_value )
174 Пустое тело функции.
```

<a id="sym-1756367"></a>

## boost::unit_test::readwrite_property::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 177 · function

```
void boost::unit_test::readwrite_property::set(write_param_t v)
```

Выполняет присваивание base_prop::value из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в base_prop::value значение v
```

<a id="sym-1756368"></a>

## boost::unit_test::readwrite_property::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 178 · function

```
arrow_res_t boost::unit_test::readwrite_property::operator ->()
```

Возвращает результат boost::addressof с аргументами  base_prop::value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает boost::addressof( base_prop::value )
```

<a id="sym-1756369"></a>

## boost::unit_test::readwrite_property::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/class_properties.hpp, строка 179 · function

```
const_arrow_res_t boost::unit_test::readwrite_property::operator ->() const
```

Возвращает результат boost::addressof с аргументами  base_prop::value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает boost::addressof( base_prop::value )
```

<a id="sym-1756370"></a>

## boost::unit_test::utils::custom_printer::custom_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/custom_manip.hpp, строка 35 · function

```
boost::unit_test::utils::custom_printer::custom_printer(std::ostream & ostr)
```

AST · строки 35–35

```
35 Инициализирует — : m_ostr( &ostr )
35 Пустое тело функции.
```

<a id="sym-1756371"></a>

## boost::unit_test::utils::custom_printer::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/custom_manip.hpp, строка 37 · function

```
std::ostream & boost::unit_test::utils::custom_printer::operator *() const
```

Границы Ctags · строки 37–37

```
37 Возвращает *m_ostr
```

<a id="sym-1756372"></a>

## boost::unit_test::utils::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/custom_manip.hpp, строка 51 · function

```
custom_printer<custom_manip<Uniq>> boost::unit_test::utils::operator <<(std::ostream & ostr,custom_manip<Uniq> const &)
```

AST · строки 51–51

```
51 Возвращает custom_printer<custom_manip<Uniq> >( ostr )
```

<a id="sym-1756373"></a>

## boost::unit_test::for_each::static_any_base::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 46 · function

```
boost::unit_test::for_each::static_any_base::operator bool() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 46–46

```
46 Возвращает false
```

<a id="sym-1756374"></a>

## boost::unit_test::for_each::static_any::static_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 54 · function

```
boost::unit_test::for_each::static_any::static_any(Iter const & t)
```

AST · строки 54–54

```
54 Инициализирует — : m_it( t )
54 Пустое тело функции.
```

<a id="sym-1756375"></a>

## boost::unit_test::for_each::static_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 67 · function

```
Iter & boost::unit_test::for_each::static_any_cast(static_any_t a,Iter * =0)
```

AST · строки 67–70

```
69 Возвращает static_cast<Iter&>( static_cast<static_any<Iter> const&>( a ).m_it )
```

<a id="sym-1756376"></a>

## boost::unit_test::for_each::is_const_coll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 80 · function

```
is_const<C> boost::unit_test::for_each::is_const_coll(C &)
```

AST · строки 80–83

```
82 Возвращает is_const<C>()
```

<a id="sym-1756377"></a>

## boost::unit_test::for_each::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 93 · function

```
static_any<BOOST_DEDUCED_TYPENAME C::iterator> boost::unit_test::for_each::begin(C & t,mpl::false_)
```

AST с фрагментами · строки 93–96

```
95 Возвращает static_any<BOOST_DEDUCED_TYPENAME C::iterator>( t.begin() )
```

<a id="sym-1756378"></a>

## boost::unit_test::for_each::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 102 · function

```
static_any<BOOST_DEDUCED_TYPENAME C::const_iterator> boost::unit_test::for_each::begin(C const & t,mpl::true_)
```

AST с фрагментами · строки 102–105

```
104 Возвращает static_any<BOOST_DEDUCED_TYPENAME C::const_iterator>( t.begin() )
```

<a id="sym-1756379"></a>

## boost::unit_test::for_each::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 115 · function

```
static_any<BOOST_DEDUCED_TYPENAME C::iterator> boost::unit_test::for_each::end(C & t,mpl::false_)
```

AST с фрагментами · строки 115–118

```
117 Возвращает static_any<BOOST_DEDUCED_TYPENAME C::iterator>( t.end() )
```

<a id="sym-1756380"></a>

## boost::unit_test::for_each::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 124 · function

```
static_any<BOOST_DEDUCED_TYPENAME C::const_iterator> boost::unit_test::for_each::end(C const & t,mpl::true_)
```

AST с фрагментами · строки 124–127

```
126 Возвращает static_any<BOOST_DEDUCED_TYPENAME C::const_iterator>( t.end() )
```

<a id="sym-1756381"></a>

## boost::unit_test::for_each::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 137 · function

```
bool boost::unit_test::for_each::done(static_any_t cur,static_any_t end,C &,mpl::false_)
```

AST с фрагментами · строки 137–141

```
139 Возвращает static_any_cast<BOOST_DEDUCED_TYPENAME C::iterator>( cur ) == static_any_cast<BOOST_DEDUCED_TYPENAME C::iterator>( end )
```

<a id="sym-1756382"></a>

## boost::unit_test::for_each::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 147 · function

```
bool boost::unit_test::for_each::done(static_any_t cur,static_any_t end,C const &,mpl::true_)
```

AST с фрагментами · строки 147–151

```
149 Возвращает static_any_cast<BOOST_DEDUCED_TYPENAME C::const_iterator>( cur ) == static_any_cast<BOOST_DEDUCED_TYPENAME C::const_iterator>( end )
```

<a id="sym-1756383"></a>

## boost::unit_test::for_each::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 161 · function

```
void boost::unit_test::for_each::next(static_any_t cur,C &,mpl::false_)
```

AST с фрагментами · строки 161–164

```
163 Операция — ++static_any_cast<BOOST_DEDUCED_TYPENAME C::iterator>( cur )
```

<a id="sym-1756384"></a>

## boost::unit_test::for_each::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 170 · function

```
void boost::unit_test::for_each::next(static_any_t cur,C const &,mpl::true_)
```

AST с фрагментами · строки 170–173

```
172 Операция — ++static_any_cast<BOOST_DEDUCED_TYPENAME C::const_iterator>( cur )
```

<a id="sym-1756385"></a>

## boost::unit_test::for_each::prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 183 · function

```
void boost::unit_test::for_each::prev(static_any_t cur,C &,mpl::false_)
```

AST с фрагментами · строки 183–186

```
185 Операция — --static_any_cast<BOOST_DEDUCED_TYPENAME C::iterator>( cur )
```

<a id="sym-1756386"></a>

## boost::unit_test::for_each::prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 192 · function

```
void boost::unit_test::for_each::prev(static_any_t cur,C const &,mpl::true_)
```

AST с фрагментами · строки 192–195

```
194 Операция — --static_any_cast<BOOST_DEDUCED_TYPENAME C::const_iterator>( cur )
```

<a id="sym-1756387"></a>

## boost::unit_test::for_each::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 205 · function

```
RefType boost::unit_test::for_each::deref(static_any_t cur,C &,::boost::type<RefType>,mpl::false_)
```

AST с фрагментами · строки 205–208

```
207 Возвращает *static_any_cast<BOOST_DEDUCED_TYPENAME C::iterator>( cur )
```

<a id="sym-1756388"></a>

## boost::unit_test::for_each::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/foreach.hpp, строка 214 · function

```
RefType boost::unit_test::for_each::deref(static_any_t cur,C const &,::boost::type<RefType>,mpl::true_)
```

AST с фрагментами · строки 214–217

```
216 Возвращает *static_any_cast<BOOST_DEDUCED_TYPENAME C::const_iterator>( cur )
```

<a id="sym-1756389"></a>

## boost::unit_test::ut_detail::has_member_size::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 108 · prototype

```
decltype(boost::declval<U> ().size ()) boost::unit_test::ut_detail::has_member_size::test(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756390"></a>

## boost::unit_test::ut_detail::has_member_size::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 109 · prototype

```
nil_t boost::unit_test::ut_detail::has_member_size::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756391"></a>

## boost::unit_test::ut_detail::has_member_begin::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 121 · prototype

```
decltype(std::begin (boost::declval<U &> ())) boost::unit_test::ut_detail::has_member_begin::test(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756392"></a>

## boost::unit_test::ut_detail::has_member_begin::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 122 · prototype

```
nil_t boost::unit_test::ut_detail::has_member_begin::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756393"></a>

## boost::unit_test::ut_detail::has_member_end::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 133 · prototype

```
decltype(std::end (boost::declval<U &> ())) boost::unit_test::ut_detail::has_member_end::test(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756394"></a>

## boost::unit_test::ut_detail::has_member_end::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 134 · prototype

```
nil_t boost::unit_test::ut_detail::has_member_end::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756395"></a>

## boost::unit_test::bt_iterator_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 219 · function

```
const_iterator boost::unit_test::bt_iterator_traits::begin(T const & container)
```

Возвращает результат container.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–221

```
220 Возвращает container.begin()
```

<a id="sym-1756396"></a>

## boost::unit_test::bt_iterator_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 222 · function

```
const_iterator boost::unit_test::bt_iterator_traits::end(T const & container)
```

Возвращает результат container.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–224

```
223 Возвращает container.end()
```

<a id="sym-1756397"></a>

## boost::unit_test::bt_iterator_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 229 · function

```
std::size_t boost::unit_test::bt_iterator_traits::size(T const & container)
```

Возвращает результат container.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
230 Возвращает container.size()
```

<a id="sym-1756398"></a>

## boost::unit_test::bt_iterator_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 234 · function

```
std::size_t boost::unit_test::bt_iterator_traits::size(T const & container)
```

AST · строки 234–237

```
235 Возвращает size(container, std::integral_constant<bool, ut_detail::has_member_size<T>::value>())
```

<a id="sym-1756399"></a>

## boost::unit_test::bt_iterator_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 240 · function

```
std::size_t boost::unit_test::bt_iterator_traits::size(T const & container,std::true_type)
```

Возвращает результат container.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает container.size()
```

<a id="sym-1756400"></a>

## boost::unit_test::bt_iterator_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 243 · function

```
std::size_t boost::unit_test::bt_iterator_traits::size(T const & container,std::false_type)
```

AST · строки 243–243

```
243 Возвращает std::distance(begin(container), end(container))
```

<a id="sym-1756401"></a>

## boost::unit_test::bt_iterator_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 253 · function

```
const_iterator boost::unit_test::bt_iterator_traits::begin(T_const (& array)[N])
```

AST · строки 253–255

```
254 Возвращает &array[0]
```

<a id="sym-1756402"></a>

## boost::unit_test::bt_iterator_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 256 · function

```
const_iterator boost::unit_test::bt_iterator_traits::end(T_const (& array)[N])
```

AST · строки 256–258

```
257 Возвращает &array[N]
```

<a id="sym-1756403"></a>

## boost::unit_test::bt_iterator_traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/is_forward_iterable.hpp, строка 259 · function

```
std::size_t boost::unit_test::bt_iterator_traits::size(T_const (&)[N])
```

AST · строки 259–261

```
260 Возвращает N
```

<a id="sym-1756404"></a>

## boost::unit_test::utils::input_iterator_core_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 39 · function

```
bool boost::unit_test::utils::input_iterator_core_access::get(Facade & f)
```

Возвращает результат f.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает f.get()
```

<a id="sym-1756405"></a>

## boost::unit_test::utils::input_iterator_core_access::input_iterator_core_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 46 · prototype

```
boost::unit_test::utils::input_iterator_core_access::input_iterator_core_access()
```

Комментарий исходника

```
objects of this class are useless
```

<a id="sym-1756406"></a>

## boost::unit_test::utils::input_iterator_facade::input_iterator_facade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 61 · function

```
boost::unit_test::utils::input_iterator_facade::input_iterator_facade()
```

AST · строки 61–61

```
61 Инициализирует — : m_valid( false ), m_value()
61 Пустое тело функции.
```

<a id="sym-1756407"></a>

## boost::unit_test::utils::input_iterator_facade::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 64 · function

```
void boost::unit_test::utils::input_iterator_facade::init()
```

AST · строки 64–68

```
66 Записывает в m_valid значение true
67 Вызывает increment()
```

<a id="sym-1756408"></a>

## boost::unit_test::utils::input_iterator_facade::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 78 · function

```
void boost::unit_test::utils::input_iterator_facade::increment()
```

AST · строки 78–83

```
81 Если ( m_valid )
82   Записывает в m_valid значение input_iterator_core_access::get( *static_cast<Derived*>(this) )
```

<a id="sym-1756409"></a>

## boost::unit_test::utils::input_iterator_facade::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 84 · function

```
Reference boost::unit_test::utils::input_iterator_facade::dereference() const
```

AST · строки 84–87

```
86 Возвращает m_value
```

<a id="sym-1756410"></a>

## boost::unit_test::utils::input_iterator_facade::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/input_iterator_facade.hpp, строка 90 · function

```
bool boost::unit_test::utils::input_iterator_facade::equal(input_iterator_facade const & rhs) const
```

AST · строки 90–94

```
93 Возвращает !m_valid && !rhs.m_valid
```

<a id="sym-1756411"></a>

## boost::unit_test::utils::ut_detail::default_char_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 66 · function

```
bool boost::unit_test::utils::ut_detail::default_char_compare::operator ()(CharT c1,CharT c2)
```

AST · строки 66–73

```
68 Ветка препроцессора — #ifdef BOOST_CLASSIC_IOSTREAMS
69   Возвращает std::string_char_traits<CharT>::eq( c1, c2 )
70   Ветка препроцессора — #else
71     Возвращает std::char_traits<CharT>::eq( c1, c2 )
```

<a id="sym-1756412"></a>

## boost::unit_test::utils::ut_detail::delim_policy::delim_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 85 · function

```
boost::unit_test::utils::ut_detail::delim_policy::delim_policy(ti_delimeter_type type_=dt_char,cstring delimeters_=cstring ())
```

AST · строки 85–89

```
86 Инициализирует — : m_type( type_ )
88 Вызывает set_delimeters( delimeters_ )
```

<a id="sym-1756413"></a>

## boost::unit_test::utils::ut_detail::delim_policy::set_delimeters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 91 · function

```
void boost::unit_test::utils::ut_detail::delim_policy::set_delimeters(ti_delimeter_type type_)
```

Выполняет присваивание m_type из type_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в m_type значение type_
```

<a id="sym-1756414"></a>

## boost::unit_test::utils::ut_detail::delim_policy::set_delimeters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 92 · function

```
void boost::unit_test::utils::ut_detail::delim_policy::set_delimeters(cstring delimeters_)
```

AST · строки 92–98

```
94 Записывает в m_delimeters значение delimeters_
96 Если ( !m_delimeters.is_empty() )
97   Записывает в m_type значение dt_char
```

<a id="sym-1756415"></a>

## boost::unit_test::utils::ut_detail::delim_policy::set_delimeters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 99 · function

```
void boost::unit_test::utils::ut_detail::delim_policy::set_delimeters(nfp::nil)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1756416"></a>

## boost::unit_test::utils::ut_detail::delim_policy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 100 · function

```
bool boost::unit_test::utils::ut_detail::delim_policy::operator ()(CharT c)
```

AST с фрагментами · строки 100–119

```
102 Выбор ветви — switch( m_type )
103   Ветка dt_char
104     Вызывает BOOST_TEST_FOREACH( CharT, delim, m_delimeters )
105     Если ( CharCompare()( delim, c ) )
106       Возвращает true
108     Возвращает false
110   Ветка dt_ispunct
111     Возвращает (std::ispunct)( c ) != 0
112   Ветка dt_isspace
113     Возвращает (std::isspace)( c ) != 0
114   Ветка dt_none
115     Возвращает false
118 Возвращает false
```

<a id="sym-1756417"></a>

## boost::unit_test::utils::ut_detail::token_assigner::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 135 · function

```
void boost::unit_test::utils::ut_detail::token_assigner::assign(Iterator b,Iterator e,std::basic_string<C,T> & t)
```

AST · строки 135–136

```
136 Цикл — for( ; b != e; ++b )
136   Обновляет t операцией += с *b
```

<a id="sym-1756418"></a>

## boost::unit_test::utils::ut_detail::token_assigner::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 139 · function

```
void boost::unit_test::utils::ut_detail::token_assigner::assign(Iterator b,Iterator e,basic_cstring<C> & t)
```

Передаёт управление t.assign с аргументами  b, e . Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает t.assign( b, e )
```

<a id="sym-1756419"></a>

## boost::unit_test::utils::ut_detail::token_assigner::append_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 145 · function

```
void boost::unit_test::utils::ut_detail::token_assigner::append_move(Iterator & b,Token &)
```

AST · строки 145–145

```
145 Операция — ++b
```

<a id="sym-1756420"></a>

## boost::unit_test::utils::ut_detail::token_assigner::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 153 · function

```
void boost::unit_test::utils::ut_detail::token_assigner::assign(Iterator,Iterator,Token &)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1756421"></a>

## boost::unit_test::utils::ut_detail::token_assigner::append_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 156 · function

```
void boost::unit_test::utils::ut_detail::token_assigner::append_move(Iterator & b,Token & t)
```

AST · строки 156–156

```
156 Обновляет t операцией += с *b
156 Операция — ++b
```

<a id="sym-1756422"></a>

## boost::unit_test::utils::token_iterator_base::token_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 190 · function

```
boost::unit_test::utils::token_iterator_base::token_iterator_base()
```

AST · строки 190–197

```
191 Инициализирует — : m_is_dropped( dt_isspace ) , m_is_kept( dt_ispunct ) , m_keep_empty_tokens( false ) , m_tokens_left( static_cast<std::size_t>(-1) ) , m_token_produced( false )
196 Пустое тело функции.
```

<a id="sym-1756423"></a>

## boost::unit_test::utils::token_iterator_base::apply_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 201 · function

```
void boost::unit_test::utils::token_iterator_base::apply_modifier(Modifier const & m)
```

AST · строки 201–213

```
203 Если ( m.has( dropped_delimeters ) )
204   Вызывает m_is_dropped.set_delimeters( m[dropped_delimeters] )
206 Если ( m.has( kept_delimeters ) )
207   Вызывает m_is_kept.set_delimeters( m[kept_delimeters] )
209 Если ( m.has( keep_empty_tokens ) )
210   Записывает в m_keep_empty_tokens значение true
212 Вызывает nfp::opt_assign( m_tokens_left, m, max_tokens )
```

<a id="sym-1756424"></a>

## boost::unit_test::utils::token_iterator_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 216 · function

```
bool boost::unit_test::utils::token_iterator_base::get(Iter & begin,Iter end)
```

AST с фрагментами · строки 216–274

```
218 Операция — typedef ut_detail::token_assigner<BOOST_DEDUCED_TYPENAME iterator_traversal<Iter>::type> Assigner;
219 Объявляет — Iter check_point;
221 Вызывает this->m_value.clear()
223 Если ( !m_keep_empty_tokens )
224   Цикл с условием — while( begin != end && m_is_dropped( *begin ) )
225     Операция — ++begin
227   Если ( begin == end )
228     Возвращает false
230   Записывает в check_point значение begin
232   Если ( m_tokens_left == 1 )
233     Цикл с условием — while( begin != end )
234       Вызывает Assigner::append_move( begin, this->m_value )
235   Иначе
235     Если ( m_is_kept( *begin ) )
236       Вызывает Assigner::append_move( begin, this->m_value )
237     Иначе
238       Цикл с условием — while( begin != end && !m_is_dropped( *begin ) && !m_is_kept( *begin ) )
239         Вызывает Assigner::append_move( begin, this->m_value )
241   Операция — --m_tokens_left
243 Иначе
244   Записывает в check_point значение begin
246   Если ( begin == end )
247     Если ( m_token_produced )
248       Возвращает false
250     Записывает в m_token_produced значение true
252   Если ( m_is_kept( *begin ) )
253     Если ( m_token_produced )
254       Вызывает Assigner::append_move( begin, this->m_value )
256     Записывает в m_token_produced значение !m_token_produced
258   Иначе
258     Если ( !m_token_produced && m_is_dropped( *begin ) )
259       Записывает в m_token_produced значение true
260     Иначе
261       Если ( m_is_dropped( *begin ) )
262         Записывает в check_point значение ++begin
264       Цикл с условием — while( begin != end && !m_is_dropped( *begin ) && !m_is_kept( *begin ) )
265         Вызывает Assigner::append_move( begin, this->m_value )
267       Записывает в m_token_produced значение true
271 Вызывает Assigner::assign( check_point, begin, this->m_value )
273 Возвращает true
```

<a id="sym-1756425"></a>

## boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 296 · function

```
boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator()
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-1756426"></a>

## boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 297 · function

```
boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator(cstring src)
```

AST · строки 297–301

```
298 Инициализирует — : m_src( src )
300 Вызывает this->init()
```

<a id="sym-1756427"></a>

## boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 308 · function

```
boost::unit_test::utils::basic_string_token_iterator::basic_string_token_iterator(cstring src,Modifier const & m)
```

AST · строки 308–314

```
309 Инициализирует — : m_src( src )
311 Вызывает this->apply_modifier( m )
313 Вызывает this->init()
```

<a id="sym-1756428"></a>

## boost::unit_test::utils::basic_string_token_iterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 320 · function

```
bool boost::unit_test::utils::basic_string_token_iterator::get()
```

AST · строки 320–328

```
322 Объявляет — typename cstring::iterator begin = m_src.begin();
323 Объявляет — bool res = base::get( begin, m_src.end() );
325 Вызывает m_src.assign( begin, m_src.end() )
327 Возвращает res
```

<a id="sym-1756429"></a>

## boost::unit_test::utils::range_token_iterator::range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 352 · function

```
boost::unit_test::utils::range_token_iterator::range_token_iterator()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-1756430"></a>

## boost::unit_test::utils::range_token_iterator::range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 353 · function

```
boost::unit_test::utils::range_token_iterator::range_token_iterator(Iter begin,Iter end=Iter ())
```

AST · строки 353–357

```
354 Инициализирует — : m_begin( begin ), m_end( end )
356 Вызывает this->init()
```

<a id="sym-1756431"></a>

## boost::unit_test::utils::range_token_iterator::range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 358 · function

```
boost::unit_test::utils::range_token_iterator::range_token_iterator(range_token_iterator const & rhs)
```

AST · строки 358–365

```
359 Инициализирует — : base( rhs )
361 Если ( this->m_valid )
362   Записывает в m_begin значение rhs.m_begin
363   Записывает в m_end значение rhs.m_end
```

<a id="sym-1756432"></a>

## boost::unit_test::utils::range_token_iterator::range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 368 · function

```
boost::unit_test::utils::range_token_iterator::range_token_iterator(Iter begin,Iter end,Modifier const & m)
```

AST · строки 368–374

```
369 Инициализирует — : m_begin( begin ), m_end( end )
371 Вызывает this->apply_modifier( m )
373 Вызывает this->init()
```

<a id="sym-1756433"></a>

## boost::unit_test::utils::range_token_iterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 380 · function

```
bool boost::unit_test::utils::range_token_iterator::get()
```

Возвращает результат base::get с аргументами  m_begin, m_end . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает base::get( m_begin, m_end )
```

<a id="sym-1756434"></a>

## boost::unit_test::utils::make_range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 396 · function

```
range_token_iterator<Iter> boost::unit_test::utils::make_range_token_iterator(Iter begin,Iter end=Iter ())
```

AST · строки 396–399

```
398 Возвращает range_token_iterator<Iter>( begin, end )
```

<a id="sym-1756435"></a>

## boost::unit_test::utils::make_range_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/iterator/token_iterator.hpp, строка 405 · function

```
range_token_iterator<Iter> boost::unit_test::utils::make_range_token_iterator(Iter begin,Iter end,Modifier const & m)
```

AST · строки 405–408

```
407 Возвращает range_token_iterator<Iter>( begin, end, m )
```

<a id="sym-1756436"></a>

## boost::unit_test::lazy_ostream::~lazy_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 34 · function

```
boost::unit_test::lazy_ostream::~lazy_ostream()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1756437"></a>

## boost::unit_test::lazy_ostream::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 36 · function

```
lazy_ostream & boost::unit_test::lazy_ostream::instance()
```

Границы Ctags · строки 36–36

```
36 Возвращает inst
```

<a id="sym-1756438"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 40 · function

```
std::ostream & boost::unit_test::operator <<(std::ostream & ostr,lazy_ostream const & o)
```

Возвращает результат o с аргументами  ostr . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает o( ostr )
```

<a id="sym-1756439"></a>

## boost::unit_test::lazy_ostream::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 49 · function

```
bool boost::unit_test::lazy_ostream::empty() const
```

AST · строки 49–49

```
49 Возвращает m_empty
```

<a id="sym-1756440"></a>

## boost::unit_test::lazy_ostream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 52 · function

```
std::ostream & boost::unit_test::lazy_ostream::operator ()(std::ostream & ostr) const
```

Границы Ctags · строки 52–52

```
52 Возвращает ostr
```

<a id="sym-1756441"></a>

## boost::unit_test::lazy_ostream::lazy_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 54 · function

```
boost::unit_test::lazy_ostream::lazy_ostream(bool p_empty=true)
```

AST · строки 54–54

```
54 Инициализирует — : m_empty( p_empty )
54 Пустое тело функции.
```

<a id="sym-1756442"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 64 · function

```
std::ostream & boost::unit_test::operator <<(std::ostream & ostr,lazy_ostream const & o)
```

Возвращает результат o с аргументами  ostr . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает o( ostr )
```

<a id="sym-1756443"></a>

## boost::unit_test::lazy_ostream_impl::lazy_ostream_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 73 · function

```
boost::unit_test::lazy_ostream_impl::lazy_ostream_impl(PrevType const & prev,T const & value)
```

AST · строки 73–78

```
74 Инициализирует — : lazy_ostream( false ) , m_prev( prev ) , m_value( value )
77 Пустое тело функции.
```

<a id="sym-1756444"></a>

## boost::unit_test::lazy_ostream_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 80 · function

```
std::ostream & boost::unit_test::lazy_ostream_impl::operator ()(std::ostream & ostr) const
```

Границы Ctags · строки 80–83

```
82 Возвращает m_prev(ostr) << test_tools::tt_detail::print_helper(m_value)
```

<a id="sym-1756445"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 94 · function

```
lazy_ostream_impl<lazy_ostream,T> boost::unit_test::operator <<(lazy_ostream const & prev,T const & v)
```

AST · строки 94–97

```
96 Возвращает lazy_ostream_impl<lazy_ostream,T>( prev, v )
```

<a id="sym-1756446"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 103 · function

```
lazy_ostream_impl<lazy_ostream_impl<PrevPrevType,TPrev>,T> boost::unit_test::operator <<(lazy_ostream_impl<PrevPrevType,TPrev> const & prev,T const & v)
```

AST · строки 103–107

```
105 Операция — typedef lazy_ostream_impl<PrevPrevType,TPrev> PrevType;
106 Возвращает lazy_ostream_impl<PrevType,T>( prev, v )
```

<a id="sym-1756447"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 115 · function

```
boost::unit_test::operator <<(lazy_ostream const & prev,R & (BOOST_TEST_CALL_DECL * man)(S &))
```

AST с фрагментами · строки 115–120

```
117 Операция — typedef R& (BOOST_TEST_CALL_DECL * ManipType)(S&);
119 Возвращает lazy_ostream_impl<lazy_ostream,ManipType,ManipType>( prev, man )
```

<a id="sym-1756448"></a>

## boost::unit_test::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/lazy_ostream.hpp, строка 126 · function

```
boost::unit_test::operator <<(lazy_ostream_impl<PrevPrevType,TPrev> const & prev,R & (BOOST_TEST_CALL_DECL * man)(S &))
```

AST с фрагментами · строки 126–131

```
128 Операция — typedef R& (BOOST_TEST_CALL_DECL * ManipType)(S&);
130 Возвращает lazy_ostream_impl<lazy_ostream_impl<PrevPrevType,TPrev>,ManipType,ManipType>( prev, man )
```

<a id="sym-1756449"></a>

## boost::nfp::nfp_detail::report_access_to_invalid_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 116 · function

```
void boost::nfp::nfp_detail::report_access_to_invalid_parameter(bool v)
```

AST · строки 116–119

```
118 Вызывает BOOST_TEST_I_ASSRT( !v, access_to_invalid_parameter() )
```

<a id="sym-1756450"></a>

## boost::nfp::nil::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 130 · function

```
boost::nfp::nil::operator T() const
```

Границы Ctags · строки 130–134

```
134 Вызывает nfp_detail::report_access_to_invalid_parameter(true)
134 Вызывает BOOST_TEST_UNREACHABLE_RETURN(*static_cast<T*>(0))
```

<a id="sym-1756451"></a>

## boost::nfp::nil::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 137 · function

```
T boost::nfp::nil::any_cast() const
```

AST · строки 137–138

```
138 Вызывает nfp_detail::report_access_to_invalid_parameter(true)
138 Вызывает BOOST_TEST_UNREACHABLE_RETURN(*static_cast<typename std::remove_reference<T>::type*>(0))
```

<a id="sym-1756452"></a>

## boost::nfp::nil::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 141 · function

```
nil boost::nfp::nil::operator ()(Arg1 const &)
```

AST · строки 141–142

```
142 Вызывает nfp_detail::report_access_to_invalid_parameter(true)
142 Возвращает nil()
```

<a id="sym-1756453"></a>

## boost::nfp::nil::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 145 · function

```
nil boost::nfp::nil::operator ()(Arg1 const &,Arg2 const &)
```

AST · строки 145–146

```
146 Вызывает nfp_detail::report_access_to_invalid_parameter(true)
146 Возвращает nil()
```

<a id="sym-1756454"></a>

## boost::nfp::nil::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 149 · function

```
nil boost::nfp::nil::operator ()(Arg1 const &,Arg2 const &,Arg3 const &)
```

AST · строки 149–150

```
150 Вызывает nfp_detail::report_access_to_invalid_parameter(true)
150 Возвращает nil()
```

<a id="sym-1756455"></a>

## boost::nfp::nil::apply_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 154 · function

```
void boost::nfp::nil::apply_to(Visitor &) const
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1756456"></a>

## boost::nfp::nil::inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 156 · function

```
nil & boost::nfp::nil::inst()
```

Границы Ctags · строки 156–156

```
156 Объявляет — static nil s_inst;
156 Возвращает s_inst
```

<a id="sym-1756457"></a>

## boost::nfp::nil::nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 158 · function

```
boost::nfp::nil::nil()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1756458"></a>

## boost::nfp::nfp_detail::named_parameter_base::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 171 · function

```
named_parameter_combine<NP,Derived> boost::nfp::nfp_detail::named_parameter_base::operator ,(NP const & np) const
```

AST · строки 171–171

```
171 Возвращает named_parameter_combine<NP,Derived>( np, *static_cast<Derived const*>(this) )
```

<a id="sym-1756459"></a>

## boost::nfp::named_parameter_combine::named_parameter_combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 188 · function

```
boost::nfp::named_parameter_combine::named_parameter_combine(NP const & np,Rest const & r)
```

AST · строки 188–192

```
189 Инициализирует — : Rest( r ) , m_param( np )
191 Пустое тело функции.
```

<a id="sym-1756460"></a>

## boost::nfp::named_parameter_combine::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 195 · function

```
res_type boost::nfp::named_parameter_combine::operator [](keyword<typename NP::id,true> kw) const
```

Возвращает результат индексирования m_param значением kw. Проверка допустимости индекса внутри оператора [] зависит от типа m_param.

AST · строки 195–195

```
195 Возвращает m_param[kw]
```

<a id="sym-1756461"></a>

## boost::nfp::named_parameter_combine::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 196 · function

```
res_type boost::nfp::named_parameter_combine::operator [](keyword<typename NP::id,false> kw) const
```

Возвращает результат индексирования m_param значением kw. Проверка допустимости индекса внутри оператора [] зависит от типа m_param.

AST · строки 196–196

```
196 Возвращает m_param[kw]
```

<a id="sym-1756462"></a>

## boost::nfp::named_parameter_combine::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 199 · function

```
bool boost::nfp::named_parameter_combine::has(keyword<typename NP::id,false> kw) const
```

Возвращает результат m_param.has с аргументами  kw . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает m_param.has( kw )
```

<a id="sym-1756463"></a>

## boost::nfp::named_parameter_combine::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 202 · function

```
void boost::nfp::named_parameter_combine::erase(keyword<typename NP::id,false> kw) const
```

Передаёт управление m_param.erase с аргументами  kw . Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает m_param.erase( kw )
```

<a id="sym-1756464"></a>

## boost::nfp::named_parameter_combine::apply_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 209 · function

```
void boost::nfp::named_parameter_combine::apply_to(Visitor & V) const
```

AST · строки 209–214

```
211 Вызывает m_param.apply_to( V )
213 Вызывает Rest::apply_to( V )
```

<a id="sym-1756465"></a>

## boost::nfp::named_parameter::named_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 233 · function

```
boost::nfp::named_parameter::named_parameter(ref_type v)
```

AST · строки 233–236

```
234 Инициализирует — : m_value( v ) , m_erased( false )
236 Пустое тело функции.
```

<a id="sym-1756466"></a>

## boost::nfp::named_parameter::named_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 237 · function

```
boost::nfp::named_parameter::named_parameter(named_parameter const & np)
```

AST · строки 237–240

```
238 Инициализирует — : m_value( np.m_value ) , m_erased( np.m_erased )
240 Пустое тело функции.
```

<a id="sym-1756467"></a>

## boost::nfp::named_parameter::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 243 · function

```
ref_type boost::nfp::named_parameter::operator [](keyword<unique_id,true>) const
```

AST · строки 243–243

```
243 Возвращает m_erased ? nil::inst().template any_cast<ref_type>() : m_value
```

<a id="sym-1756468"></a>

## boost::nfp::named_parameter::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 244 · function

```
ref_type boost::nfp::named_parameter::operator [](keyword<unique_id,false>) const
```

AST · строки 244–244

```
244 Возвращает m_erased ? nil::inst().template any_cast<ref_type>() : m_value
```

<a id="sym-1756469"></a>

## boost::nfp::named_parameter::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 246 · function

```
nil boost::nfp::named_parameter::operator [](keyword<UnknownId,false>) const
```

Возвращает результат nil::inst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает nil::inst()
```

<a id="sym-1756470"></a>

## boost::nfp::named_parameter::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 248 · function

```
bool boost::nfp::named_parameter::has(keyword<unique_id,false>) const
```

Возвращает результат применения оператора ! к m_erased.

AST · строки 248–248

```
248 Возвращает !m_erased
```

<a id="sym-1756471"></a>

## boost::nfp::named_parameter::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 250 · function

```
bool boost::nfp::named_parameter::has(keyword<UnknownId,false>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–250

```
250 Возвращает false
```

<a id="sym-1756472"></a>

## boost::nfp::named_parameter::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 252 · function

```
void boost::nfp::named_parameter::erase(keyword<unique_id,false>) const
```

Выполняет присваивание m_erased из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в m_erased значение true
```

<a id="sym-1756473"></a>

## boost::nfp::named_parameter::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 254 · function

```
void boost::nfp::named_parameter::erase(keyword<UnknownId,false>) const
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1756474"></a>

## boost::nfp::named_parameter::apply_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 258 · function

```
void boost::nfp::named_parameter::apply_to(Visitor & V) const
```

AST · строки 258–261

```
260 Вызывает V.set_parameter( rtti::type_id<unique_id>(), m_value )
```

<a id="sym-1756475"></a>

## boost::nfp::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 289 · function

```
named_parameter<T const,unique_id> boost::nfp::keyword::operator =(T const & t) const
```

AST · строки 289–289

```
289 Возвращает named_parameter<T const,unique_id>( t )
```

<a id="sym-1756476"></a>

## boost::nfp::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 293 · function

```
named_parameter<T,unique_id> boost::nfp::keyword::operator =(T & t) const
```

AST · строки 293–293

```
293 Возвращает named_parameter<T,unique_id>( t )
```

<a id="sym-1756477"></a>

## boost::nfp::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 296 · function

```
named_parameter<char const *,unique_id,char const * > boost::nfp::keyword::operator =(char const * t) const
```

AST · строки 296–296

```
296 Возвращает named_parameter<char const*,unique_id,char const*>( t )
```

<a id="sym-1756478"></a>

## boost::nfp::typed_keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 308 · function

```
named_parameter<T const,unique_id> boost::nfp::typed_keyword::operator =(T const & t) const
```

AST · строки 308–308

```
308 Возвращает named_parameter<T const,unique_id>( t )
```

<a id="sym-1756479"></a>

## boost::nfp::typed_keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 311 · function

```
named_parameter<T,unique_id> boost::nfp::typed_keyword::operator =(T & t) const
```

AST · строки 311–311

```
311 Возвращает named_parameter<T,unique_id>( t )
```

<a id="sym-1756480"></a>

## boost::nfp::typed_keyword::typed_keyword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 322 · function

```
boost::nfp::typed_keyword::typed_keyword()
```

AST · строки 322–322

```
322 Инициализирует — : named_parameter<bool,unique_id,bool>( true )
322 Пустое тело функции.
```

<a id="sym-1756481"></a>

## boost::nfp::typed_keyword::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 325 · function

```
named_parameter<bool,unique_id,bool> boost::nfp::typed_keyword::operator !() const
```

AST · строки 325–325

```
325 Возвращает named_parameter<bool,unique_id,bool>( false )
```

<a id="sym-1756482"></a>

## boost::nfp::opt_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 334 · function

```
enable_if_c<!has_param<Params,Keyword>::value,void>::type boost::nfp::opt_assign(T &,Params const &,Keyword)
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-1756483"></a>

## boost::nfp::opt_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 342 · function

```
enable_if_c<has_param<Params,Keyword>::value,void>::type boost::nfp::opt_assign(T & target,Params const & p,Keyword k)
```

AST · строки 342–347

```
344 Объявляет — using namespace unit_test;
346 Вызывает assign_op( target, p[k], static_cast<int>(0) )
```

<a id="sym-1756484"></a>

## boost::nfp::opt_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 355 · function

```
T boost::nfp::opt_get(Params const & p,Keyword k,T default_val)
```

AST · строки 355–360

```
357 Вызывает opt_assign( default_val, p, k )
359 Возвращает default_val
```

<a id="sym-1756485"></a>

## boost::nfp::opt_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 369 · function

```
enable_if_c<!has_param<Params,keyword<typename NP::id>>::value,named_parameter_combine<NP,Params>>::type boost::nfp::opt_append(Params const & params,NP const & np)
```

AST · строки 369–372

```
371 Возвращает (params,np)
```

<a id="sym-1756486"></a>

## boost::nfp::opt_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/named_params.hpp, строка 378 · function

```
enable_if_c<has_param<Params,keyword<typename NP::id>>::value,Params>::type boost::nfp::opt_append(Params const & params,NP const &)
```

AST · строки 378–381

```
380 Возвращает params
```

<a id="sym-1756487"></a>

## boost::basic_nullbuf::xsputn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/nullstream.hpp, строка 62 · function

```
::std::streamsize boost::basic_nullbuf::xsputn(char_type const *,::std::streamsize n)
```

AST · строки 62–62

```
62 Возвращает n
```

<a id="sym-1756488"></a>

## boost::basic_nullbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/nullstream.hpp, строка 63 · function

```
int_type boost::basic_nullbuf::overflow(int_type c=traits_type::eof ())
```

Возвращает результат traits_type::not_eof с аргументами  c . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает traits_type::not_eof( c )
```

<a id="sym-1756489"></a>

## boost::basic_onullstream::basic_onullstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/nullstream.hpp, строка 86 · function

```
boost::basic_onullstream::basic_onullstream()
```

AST · строки 86–86

```
86 Инициализирует — : pbase_type(), base_type( &this->pbase_type::member )
86 Пустое тело функции.
```

<a id="sym-1756490"></a>

## boost::rtti::rtti_detail::rttid_holder::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/rtti.hpp, строка 35 · function

```
id_t boost::rtti::rtti_detail::rttid_holder::id()
```

AST · строки 35–35

```
35 Возвращает reinterpret_cast<id_t>( &inst() )
```

<a id="sym-1756491"></a>

## boost::rtti::rtti_detail::rttid_holder::inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/rtti.hpp, строка 40 · function

```
rttid const & boost::rtti::rtti_detail::rttid_holder::inst()
```

Границы Ctags · строки 40–40

```
40 Объявляет — static rttid s_inst;
40 Возвращает s_inst
```

<a id="sym-1756492"></a>

## boost::rtti::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/rtti.hpp, строка 49 · function

```
BOOST_TEST_DECL id_t boost::rtti::type_id()
```

AST · строки 49–52

```
51 Возвращает rtti_detail::rttid_holder<T>::id()
```

<a id="sym-1756493"></a>

## boost::runtime::argument::argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 43 · function

```
boost::runtime::argument::argument(rtti::id_t value_type)
```

AST · строки 43–45

```
44 Инициализирует — : p_value_type( value_type )
45 Пустое тело функции.
```

<a id="sym-1756494"></a>

## boost::runtime::argument::~argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 48 · function

```
boost::runtime::argument::~argument()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1756495"></a>

## boost::runtime::typed_argument::typed_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 62 · function

```
boost::runtime::typed_argument::typed_argument(T const & v)
```

AST · строки 62–65

```
63 Инициализирует — : argument( rtti::type_id<T>() ) , p_value( v )
65 Пустое тело функции.
```

<a id="sym-1756496"></a>

## boost::runtime::arguments_store::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 79 · function

```
std::size_t boost::runtime::arguments_store::size() const
```

Возвращает результат m_arguments.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает m_arguments.size()
```

<a id="sym-1756497"></a>

## boost::runtime::arguments_store::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 82 · function

```
void boost::runtime::arguments_store::clear()
```

Передаёт управление m_arguments.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает m_arguments.clear()
```

<a id="sym-1756498"></a>

## boost::runtime::arguments_store::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 85 · function

```
bool boost::runtime::arguments_store::has(cstring parameter_name) const
```

AST · строки 85–88

```
87 Возвращает m_arguments.find( parameter_name ) != m_arguments.end()
```

<a id="sym-1756499"></a>

## boost::runtime::arguments_store::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 92 · function

```
T const & boost::runtime::arguments_store::get(cstring parameter_name) const
```

Границы Ctags · строки 92–94

```
93 Возвращает const_cast<arguments_store*>(this)->get<T>( parameter_name )
```

<a id="sym-1756500"></a>

## boost::runtime::arguments_store::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 97 · function

```
T & boost::runtime::arguments_store::get(cstring parameter_name)
```

Границы Ctags · строки 97–112

```
98 Объявляет — storage_type::const_iterator found = m_arguments.find( parameter_name );
99 Вызывает BOOST_TEST_I_ASSRT( found != m_arguments.end(), access_to_missing_argument() << "There is no argument provided for parameter " << parameter_name )
104 Объявляет — argument_ptr arg = found->second;
106 Вызывает BOOST_TEST_I_ASSRT( arg->p_value_type == rtti::type_id<T>(), arg_type_mismatch() << "Access with invalid type for argument corresponding to parameter " << parameter_name )
111 Возвращает static_cast<typed_argument<T>&>( *arg ).p_value.value
```

<a id="sym-1756501"></a>

## boost::runtime::arguments_store::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument.hpp, строка 116 · function

```
void boost::runtime::arguments_store::set(cstring parameter_name,T const & value)
```

AST · строки 116–119

```
118 Записывает в m_arguments[parameter_name] значение argument_ptr( new typed_argument<T>( value ) )
```

<a id="sym-1756502"></a>

## boost::runtime::value_interpreter::value_interpreter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 51 · function

```
boost::runtime::value_interpreter::value_interpreter(Modifiers const &)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1756503"></a>

## boost::runtime::value_interpreter::interpret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 53 · function

```
ValueType boost::runtime::value_interpreter::interpret(cstring param_name,cstring source) const
```

AST · строки 53–60

```
55 Объявляет — ValueType res;
56 Если ( !unit_test::utils::string_as<ValueType>( source, res ) )
57   Вызывает BOOST_TEST_I_THROW( format_error( param_name ) << source << " can't be interpreted as value of parameter " << param_name << "." )
59 Возвращает res
```

<a id="sym-1756504"></a>

## boost::runtime::value_interpreter::value_interpreter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 68 · function

```
boost::runtime::value_interpreter::value_interpreter(Modifiers const &)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1756505"></a>

## boost::runtime::value_interpreter::interpret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 70 · function

```
std::string boost::runtime::value_interpreter::interpret(cstring,cstring source) const
```

AST · строки 70–73

```
72 Возвращает std::string( source.begin(), source.size() )
```

<a id="sym-1756506"></a>

## boost::runtime::value_interpreter::value_interpreter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 81 · function

```
boost::runtime::value_interpreter::value_interpreter(Modifiers const &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1756507"></a>

## boost::runtime::value_interpreter::interpret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 83 · function

```
cstring boost::runtime::value_interpreter::interpret(cstring,cstring source) const
```

AST · строки 83–86

```
85 Возвращает source
```

<a id="sym-1756508"></a>

## boost::runtime::value_interpreter::value_interpreter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 94 · function

```
boost::runtime::value_interpreter::value_interpreter(Modifiers const &)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1756509"></a>

## boost::runtime::value_interpreter::interpret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 96 · function

```
bool boost::runtime::value_interpreter::interpret(cstring param_name,cstring source) const
```

AST · строки 96–123

```
98 Объявляет — static cstring const s_YES( "YES" );
99 Объявляет — static cstring const s_Y( "Y" );
100 Объявляет — static cstring const s_NO( "NO" );
101 Объявляет — static cstring const s_N( "N" );
102 Объявляет — static cstring const s_TRUE( "TRUE" );
103 Объявляет — static cstring const s_FALSE( "FALSE" );
104 Объявляет — static cstring const s_one( "1" );
105 Объявляет — static cstring const s_zero( "0" );
107 Вызывает source.trim()
109 Если ( source.is_empty() || case_ins_eq( source, s_YES ) || case_ins_eq( source, s_Y ) || case_ins_eq( source, s_one ) || case_ins_eq( source, s_TRUE ) )
114   Возвращает true
116 Если ( case_ins_eq( source, s_NO ) || case_ins_eq( source, s_N ) || case_ins_eq( source, s_zero ) || case_ins_eq( source, s_FALSE ) )
120   Возвращает false
122 Вызывает BOOST_TEST_I_THROW( format_error( param_name ) << source << " can't be interpreted as bool value." )
```

<a id="sym-1756510"></a>

## boost::runtime::value_interpreter::value_interpreter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 131 · function

```
boost::runtime::value_interpreter::value_interpreter(Modifiers const & m)
```

Границы Ctags · строки 131–135

```
134 Пустое тело функции.
```

<a id="sym-1756511"></a>

## boost::runtime::value_interpreter::interpret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 144 · function

```
EnumType boost::runtime::value_interpreter::interpret(cstring param_name,cstring source) const
```

AST · строки 144–153

```
146 Объявляет — typename std::map<cstring,EnumType>::const_iterator found = m_name_to_value.find( source );
148 Вызывает BOOST_TEST_I_ASSRT( found != m_name_to_value.end(), format_error( param_name ) << source << " is not a valid enumeration value name for parameter " << param_name << "." )
152 Возвращает found->second
```

<a id="sym-1756512"></a>

## boost::runtime::argument_factory::argument_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 175 · function

```
boost::runtime::argument_factory::argument_factory(Modifiers const & m)
```

AST · строки 175–180

```
176 Инициализирует — : m_interpreter( m ) , m_optional_value( nfp::opt_get( m, optional_value, ValueType() ) ) , m_default_value( nfp::opt_get( m, default_value, ValueType() ) )
179 Пустое тело функции.
```

<a id="sym-1756513"></a>

## boost::runtime::argument_factory::produce_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 182 · function

```
void boost::runtime::argument_factory::produce_argument(cstring source,cstring param_name,arguments_store & store) const
```

AST · строки 182–185

```
184 Вызывает store.set( param_name, source.empty() ? m_optional_value : m_interpreter.interpret( param_name, source ) )
```

<a id="sym-1756514"></a>

## boost::runtime::argument_factory::produce_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 187 · function

```
void boost::runtime::argument_factory::produce_default(cstring param_name,arguments_store & store) const
```

Передаёт управление store.set с аргументами  param_name, m_default_value . Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает store.set( param_name, m_default_value )
```

<a id="sym-1756515"></a>

## boost::runtime::argument_factory::argument_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 206 · function

```
boost::runtime::argument_factory::argument_factory(Modifiers const & m)
```

AST · строки 206–209

```
207 Инициализирует — : m_interpreter( m )
208 Пустое тело функции.
```

<a id="sym-1756516"></a>

## boost::runtime::argument_factory::produce_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 211 · function

```
void boost::runtime::argument_factory::produce_argument(cstring source,cstring param_name,arguments_store & store) const
```

AST · строки 211–225

```
213 Объявляет — ValueType value = m_interpreter.interpret( param_name, source );
215 Если ( store.has( param_name ) )
216   Объявляет — std::vector<ValueType>& values = store.get<std::vector<ValueType> >( param_name );
217   Вызывает values.push_back( value )
219 Иначе
220   Объявляет — std::vector<ValueType> values( 1, value );
222   Вызывает store.set( param_name, values )
```

<a id="sym-1756517"></a>

## boost::runtime::argument_factory::produce_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/argument_factory.hpp, строка 226 · function

```
void boost::runtime::argument_factory::produce_default(cstring param_name,arguments_store & store) const
```

AST · строки 226–229

```
228 Вызывает store.set( param_name, std::vector<ValueType>() )
```

<a id="sym-1756518"></a>

## boost::runtime::cla::argv_traverser::argv_traverser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 38 · function

```
boost::runtime::cla::argv_traverser::argv_traverser(int argc,argv_type argv)
```

AST · строки 38–46

```
39 Инициализирует — : m_argc( argc ) , m_curr_token( 0 ) , m_token_size( 0 ) , m_argv( argv )
45 Вызывает save_token()
```

<a id="sym-1756519"></a>

## boost::runtime::cla::argv_traverser::remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 49 · function

```
int boost::runtime::cla::argv_traverser::remainder()
```

AST · строки 49–52

```
51 Возвращает static_cast<int>(m_argc)
```

<a id="sym-1756520"></a>

## boost::runtime::cla::argv_traverser::eoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 55 · function

```
bool boost::runtime::cla::argv_traverser::eoi() const
```

Результат определяет оператор == для левого операнда m_curr_token и правого операнда m_argc.

AST · строки 55–58

```
57 Возвращает m_curr_token == m_argc
```

<a id="sym-1756521"></a>

## boost::runtime::cla::argv_traverser::current_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 61 · function

```
cstring boost::runtime::cla::argv_traverser::current_token()
```

AST · строки 61–67

```
63 Если ( eoi() )
64   Возвращает cstring()
66 Возвращает cstring( m_argv[m_curr_token], m_token_size )
```

<a id="sym-1756522"></a>

## boost::runtime::cla::argv_traverser::save_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 70 · function

```
void boost::runtime::cla::argv_traverser::save_token()
```

AST · строки 70–76

```
72 Операция — ++m_curr_token
74 Если ( !eoi() )
75   Записывает в m_token_size значение ::strlen( m_argv[m_curr_token] )
```

<a id="sym-1756523"></a>

## boost::runtime::cla::argv_traverser::next_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/argv_traverser.hpp, строка 79 · function

```
void boost::runtime::cla::argv_traverser::next_token()
```

AST · строки 79–89

```
81 Если ( !eoi() )
82   Цикл — for( std::size_t i = m_curr_token; i < m_argc-1; ++i )
83     Записывает в m_argv[i] значение m_argv[i + 1]
85   Операция — --m_argc
87   Записывает в m_token_size значение ::strlen( m_argv[m_curr_token] )
```

<a id="sym-1756524"></a>

## boost::runtime::cla::rt_cla_detail::parameter_trie::parameter_trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 53 · function

```
boost::runtime::cla::rt_cla_detail::parameter_trie::parameter_trie()
```

AST · строки 53–53

```
53 Инициализирует — : m_has_final_candidate( false )
53 Пустое тело функции.
```

<a id="sym-1756525"></a>

## boost::runtime::cla::rt_cla_detail::parameter_trie::make_subtrie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 56 · function

```
parameter_trie_ptr boost::runtime::cla::rt_cla_detail::parameter_trie::make_subtrie(char c)
```

AST · строки 56–64

```
58 Объявляет — trie_per_char::const_iterator it = m_subtrie.find( c );
60 Если ( it == m_subtrie.end() )
61   Записывает в it значение m_subtrie.insert( std::make_pair( c, parameter_trie_ptr( new parameter_trie ) ) ).first
63 Возвращает it->second
```

<a id="sym-1756526"></a>

## boost::runtime::cla::rt_cla_detail::parameter_trie::make_subtrie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 67 · function

```
parameter_trie_ptr boost::runtime::cla::rt_cla_detail::parameter_trie::make_subtrie(cstring s)
```

AST с фрагментами · строки 67–75

```
69 Объявляет — parameter_trie_ptr res;
71 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( char, c, s )
72 Записывает в res значение (res ? res->make_subtrie( c ) : make_subtrie( c ))
74 Возвращает res
```

<a id="sym-1756527"></a>

## boost::runtime::cla::rt_cla_detail::parameter_trie::add_candidate_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 78 · function

```
void boost::runtime::cla::rt_cla_detail::parameter_trie::add_candidate_id(parameter_cla_id const & param_id,basic_param_ptr param_candidate,bool final)
```

AST · строки 78–91

```
80 Вызывает BOOST_TEST_I_ASSRT( !m_has_final_candidate && (!final || m_id_candidates.empty()), conflicting_param() << "Parameter cla id " << param_id.m_tag << " conflicts with the " << "parameter cla id " << m_id_candidates.back().get().m_tag )
84 Записывает в m_has_final_candidate значение final
85 Вызывает m_id_candidates.push_back( ref(param_id) )
87 Если ( m_id_candidates.size() == 1 )
88   Записывает в m_param_candidate значение param_candidate
89 Иначе
90   Вызывает m_param_candidate.reset()
```

<a id="sym-1756528"></a>

## boost::runtime::cla::rt_cla_detail::parameter_trie::get_subtrie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 94 · function

```
parameter_trie_ptr boost::runtime::cla::rt_cla_detail::parameter_trie::get_subtrie(char c) const
```

AST · строки 94–99

```
96 Объявляет — trie_per_char::const_iterator it = m_subtrie.find( c );
98 Возвращает it != m_subtrie.end() ? it->second : parameter_trie_ptr()
```

<a id="sym-1756529"></a>

## boost::runtime::cla::rt_cla_detail::report_foreing_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 113 · function

```
void boost::runtime::cla::rt_cla_detail::report_foreing_token(cstring program_name,cstring token)
```

AST · строки 113–118

```
115 Операция — std::cerr << "Boost.Test WARNING: token \"" << token << "\" does not correspond to the Boost.Test argument \n" << "                    and should be placed after all Boost.Test arguments and the -- separator.\n" << "                    For example: " << program_name << " --random -- " << token << "\n"
```

<a id="sym-1756530"></a>

## boost::runtime::cla::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 132 · function

```
boost::runtime::cla::parser::parser(parameters_store const & parameters,Modifiers const & m=nfp::no_params)
```

AST · строки 132–152

```
138 Вызывает nfp::opt_assign( m_end_of_param_indicator, m, end_of_params )
139 Вызывает nfp::opt_assign( m_negation_prefix, m, negation_prefix )
141 Вызывает BOOST_TEST_I_ASSRT( algorithm::all_of( m_end_of_param_indicator.begin(), m_end_of_param_indicator.end(), parameter_cla_id::valid_prefix_char ), invalid_cla_id() << "End of parameters indicator can only consist of prefix characters." )
146 Вызывает BOOST_TEST_I_ASSRT( algorithm::all_of( m_negation_prefix.begin(), m_negation_prefix.end(), parameter_cla_id::valid_name_char ), invalid_cla_id() << "Negation prefix can only consist of prefix characters." )
151 Вызывает build_trie( parameters )
```

<a id="sym-1756531"></a>

## boost::runtime::cla::parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 156 · function

```
int boost::runtime::cla::parser::parse(int argc,char ** argv,runtime::arguments_store & res)
```

AST · строки 156–297

```
159 Записывает в m_program_name значение argv[0]
160 Объявляет — cstring path_sep( "\\/" );
162 Объявляет — cstring::iterator it = unit_test::utils::find_last_of( m_program_name.begin(), m_program_name.end(), path_sep.begin(), path_sep.end() );
164 Если ( it != m_program_name.end() )
165   Вызывает m_program_name.trim_left( it + 1 )
168 Объявляет — argv_traverser tr( argc, (char const**)argv );
171 Цикл с условием — while( !tr.eoi() )
172   Объявляет — cstring curr_token = tr.current_token();
174   Объявляет — cstring prefix;
175   Объявляет — cstring name;
176   Объявляет — cstring value_separator;
177   Объявляет — bool negative_form = false;
181   Если ( !validate_token_format( curr_token, prefix, name, value_separator, negative_form ) )
183     Вызывает tr.next_token()
184     Выходит из ближайшего цикла или switch — break;
188   Объявляет — trie_ptr curr_trie = m_param_trie[prefix];
190   Если ( !curr_trie )
192     Вызывает rt_cla_detail::report_foreing_token( m_program_name, curr_token )
193     Вызывает tr.save_token()
194     Переходит к следующей итерации — continue;
197   Вызывает curr_token.trim_left( prefix.size() )
200   Объявляет — locate_result locate_res = locate_parameter( curr_trie, name, curr_token );
201   Объявляет — parameter_cla_id const& found_id = locate_res.first;
202   Объявляет — basic_param_ptr found_param = locate_res.second;
204   Если ( negative_form )
205     Вызывает BOOST_TEST_I_ASSRT( found_id.m_negatable, format_error( found_param->p_name ) << "Parameter tag " << found_id.m_tag << " is not negatable." )
209     Вызывает curr_token.trim_left( m_negation_prefix.size() )
212   Вызывает curr_token.trim_left( name.size() )
214   Объявляет — bool should_go_to_next = true;
215   Объявляет — cstring value;
219   Если ( !value_separator.is_empty() || !found_param->p_has_optional_value )
224     Вызывает BOOST_TEST_I_ASSRT( found_id.m_value_separator == value_separator, format_error( found_param->p_name ) << "Invalid separator for the parameter " << found_param->p_name << " in the argument " << tr.current_token() )
230     Вызывает curr_token.trim_left( value_separator.size() )
233     Записывает в value значение curr_token
234     Если ( value.is_empty() )
235       Вызывает tr.next_token()
236       Записывает в value значение tr.current_token()
239     Вызывает BOOST_TEST_I_ASSRT( !value.is_empty(), format_error( found_param->p_name ) << "Missing an argument value for the parameter " << found_param->p_name << " in the argument " << tr.current_token() )
245   Иначе
245     Если ( (value_separator.is_empty() && found_id.m_value_separator.empty()) )
247       Записывает в value значение curr_token
248       Если ( value.is_empty() )
249         Вызывает tr.next_token()
251         Если (!found_param->p_has_optional_value)
256           Записывает в value значение tr.current_token()
258         Иначе
263           Объявляет — cstring value_check = tr.current_token();
265           Объявляет — cstring prefix_test, name_test, value_separator_test;
266           Объявляет — bool negative_form_test;
267           Если ( validate_token_format( value_check, prefix_test, name_test, value_separator_test, negative_form_test ) && m_param_trie[prefix_test])
270             Записывает в should_go_to_next значение false
272           Иначе
274             Записывает в value значение value_check
281   Вызывает BOOST_TEST_I_ASSRT( !res.has( found_param->p_name ) || found_param->p_repeatable, duplicate_arg( found_param->p_name ) << "Duplicate argument value for the parameter " << found_param->p_name << " in the argument " << tr.current_token() )
288   Вызывает found_param->produce_argument( value, negative_form, res )
290   Если (should_go_to_next)
291     Вызывает tr.next_token()
296 Возвращает tr.remainder()
```

<a id="sym-1756532"></a>

## boost::runtime::cla::parser::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 301 · function

```
void boost::runtime::cla::parser::version(std::ostream & ostr)
```

AST · строки 301–328

```
303 Операция — ostr << "Boost.Test module "
305 Ветка препроцессора — #if defined(BOOST_TEST_MODULE)
307   Операция — ostr << '\'' << BOOST_TEST_STRINGIZE( BOOST_TEST_MODULE ).trim( "\"" ) << "' "
310 Операция — ostr << "in executable '" << m_program_name << "'\n"
311 Операция — ostr << "Compiled from Boost version " << BOOST_VERSION/100000 << "." << BOOST_VERSION/100 % 1000 << "." << BOOST_VERSION % 100
315 Операция — ostr << " with "
316 Ветка препроцессора — #if defined(BOOST_TEST_INCLUDED)
317   Операция — ostr << "header-only inclusion of"
318   Ветка препроцессора — #elif defined(BOOST_TEST_DYN_LINK)
319     Операция — ostr << "dynamic linking to"
320     Ветка препроцессора — #else
321       Операция — ostr << "static linking to"
323 Операция — ostr << " Boost.Test\n"
324 Операция — ostr << "- Compiler: " << BOOST_COMPILER << '\n' << "- Platform: " << BOOST_PLATFORM << '\n' << "- STL     : " << BOOST_STDLIB
327 Операция — ostr << std::endl
```

<a id="sym-1756533"></a>

## boost::runtime::cla::parser::usage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 331 · function

```
void boost::runtime::cla::parser::usage(std::ostream & ostr,cstring param_name=cstring (),bool use_color=true)
```

AST · строки 331–372

```
335 Операция — namespace utils = unit_test::utils;
336 Операция — namespace ut_detail = unit_test::ut_detail;
338 Если ( !param_name.is_empty() )
339   Объявляет — basic_param_ptr param = locate_parameter( m_param_trie[help_prefix], param_name, "" ).second;
340   Вызывает param->usage( ostr, m_negation_prefix )
342 Иначе
343   Операция — ostr << "\n  The program '" << m_program_name << "' is a Boost.Test module containing unit tests."
346   Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::ORIGINAL )
347   Операция — ostr << "\n\n  Usage\n    "
351   Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::GREEN )
352   Операция — ostr << m_program_name << " [Boost.Test argument]... "
354   Если ( !m_end_of_param_indicator.empty() )
355     Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::YELLOW )
356     Операция — ostr << '[' << m_end_of_param_indicator << " [custom test module argument]...]"
360 Операция — ostr << "\n\n  Use\n      "
363 Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::GREEN )
364 Операция — ostr << m_program_name << " --help"
366 Операция — ostr << "\n  or  "
368 Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::GREEN )
369 Операция — ostr << m_program_name << " --help=<parameter name>"
371 Операция — ostr << "\n  for detailed help on Boost.Test parameters.\n"
```

<a id="sym-1756534"></a>

## boost::runtime::cla::parser::help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 375 · function

```
void boost::runtime::cla::parser::help(std::ostream & ostr,parameters_store const & parameters,cstring param_name,bool use_color=true)
```

AST с фрагментами · строки 375–444

```
380 Операция — namespace utils = unit_test::utils;
381 Операция — namespace ut_detail = unit_test::ut_detail;
383 Если ( !param_name.is_empty() )
384   Объявляет — basic_param_ptr param = locate_parameter( m_param_trie[help_prefix], param_name, "" ).second;
385   Вызывает param->help( ostr, m_negation_prefix, use_color)
386   Завершает вызов без значения
389 Вызывает usage(ostr, cstring(), use_color)
391 Операция — ostr << "\n\n"
393 Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::ORIGINAL )
394 Операция — ostr << "  Command line flags:\n"
396 Вызывает runtime::commandline_pretty_print( ostr, "   ", "The command line flags of Boost.Test are listed below. " "All parameters are optional. You can specify parameter value either " "as a command line argument or as a value of its corresponding environment " "variable. If a flag is specified as a command line argument and an environment variable " "at the same time, the command line takes precedence. " "The command line argument " "support name guessing, and works with shorter names as long as those are not ambiguous." )
408 Если ( !m_end_of_param_indicator.empty() )
409   Операция — ostr << "\n\n   All the arguments after the '"
411   Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::YELLOW )
412   Операция — ostr << m_end_of_param_indicator
414   Операция — ostr << "' are ignored by Boost.Test."
419 Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::ORIGINAL )
420 Операция — ostr << "\n\n  Environment variables:\n"
422 Вызывает runtime::commandline_pretty_print( ostr, "   ", "Every argument listed below may also be set by a corresponding environment" "variable. For an argument '--argument_x=<value>', the corresponding " "environment variable is 'BOOST_TEST_ARGUMENT_X=value" )
432 Операция — ostr << "\n\n  The following parameters are supported:\n"
434 Вложенное определение — BOOST_TEST_FOREACH(
```

<a id="sym-1756535"></a>

## boost::runtime::cla::parser::build_trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 452 · function

```
void boost::runtime::cla::parser::build_trie(parameters_store const & parameters)
```

AST с фрагментами · строки 452–474

```
455 Вложенное определение — BOOST_TEST_FOREACH( parameters_store::storage_type::value_type const&, v, parameters.all() ) {
```

<a id="sym-1756536"></a>

## boost::runtime::cla::parser::validate_token_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 477 · function

```
bool boost::runtime::cla::parser::validate_token_format(cstring token,cstring & prefix,cstring & name,cstring & separator,bool & negative_form)
```

AST · строки 477–514

```
480 Объявляет — cstring::iterator it = token.begin();
481 Цикл с условием — while( it != token.end() && parameter_cla_id::valid_prefix_char( *it ) )
482   Операция — ++it
484 Вызывает prefix.assign( token.begin(), it )
486 Если ( prefix.empty() )
487   Возвращает true
490 Цикл с условием — while( it != token.end() && parameter_cla_id::valid_name_char( *it ) )
491   Операция — ++it
493 Вызывает name.assign( prefix.end(), it )
495 Если ( name.empty() )
496   Если ( prefix == m_end_of_param_indicator )
497     Возвращает false
499   Вызывает BOOST_TEST_I_THROW( format_error() << "Invalid format for an actual argument " << token )
503 Цикл с условием — while( it != token.end() && parameter_cla_id::valid_separator_char( *it ) )
504   Операция — ++it
506 Вызывает separator.assign( name.end(), it )
509 Записывает в negative_form значение !m_negation_prefix.empty() && ( name.substr( 0, m_negation_prefix.size() ) == m_negation_prefix )
510 Если ( negative_form )
511   Вызывает name.trim_left( m_negation_prefix.size() )
513 Возвращает true
```

<a id="sym-1756537"></a>

## boost::runtime::cla::parser::locate_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/cla/parser.hpp, строка 520 · function

```
locate_result boost::runtime::cla::parser::locate_parameter(trie_ptr curr_trie,cstring name,cstring token)
```

AST с фрагментами · строки 520–610

```
522 Объявляет — std::vector<trie_ptr> typo_candidates;
523 Объявляет — std::vector<trie_ptr> next_typo_candidates;
524 Объявляет — trie_ptr next_trie;
526 Вложенное определение — BOOST_TEST_FOREACH( char, c, name ) {
565 Если ( !curr_trie )
566   Объявляет — std::vector<cstring> typo_candidate_names;
567   Объявляет — std::set<parameter_cla_id const*> unique_typo_candidate;
568   Вызывает typo_candidate_names.reserve( typo_candidates.size() )
571   Вложенное определение — BOOST_TEST_FOREACH( trie_ptr, trie_cand, typo_candidates ) {
584   Ветка препроцессора — #ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
585     Вызывает BOOST_TEST_I_THROW( unrecognized_param( std::move(typo_candidate_names) ) << "An unrecognized parameter in the argument " << token )
588     Ветка препроцессора — #else
589       Вызывает BOOST_TEST_I_THROW( unrecognized_param( typo_candidate_names ) << "An unrecognized parameter in the argument " << token )
595 Если ( curr_trie->m_id_candidates.size() > 1 )
596   Объявляет — std::vector<cstring> amb_names;
597   Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( parameter_cla_id const&, param_id, curr_trie->m_id_candidates )
598   Вызывает amb_names.push_back( param_id.m_tag )
600   Ветка препроцессора — #ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
601     Вызывает BOOST_TEST_I_THROW( ambiguous_param( std::move( amb_names ) ) << "An ambiguous parameter name in the argument " << token )
603     Ветка препроцессора — #else
604       Вызывает BOOST_TEST_I_THROW( ambiguous_param( amb_names ) << "An ambiguous parameter name in the argument " << token )
609 Возвращает locate_result( curr_trie->m_id_candidates.back().get(), curr_trie->m_param_candidate )
```

<a id="sym-1756538"></a>

## boost::runtime::env::env_detail::sys_read_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/env/fetch.hpp, строка 41 · function

```
std::pair<cstring,bool> boost::runtime::env::env_detail::sys_read_var(cstring var_name)
```

AST · строки 41–47

```
43 Объявляет — using namespace std;
44 Объявляет — char const* res = getenv( var_name.begin() );
46 Возвращает std::make_pair( cstring(res), res != NULL )
```

<a id="sym-1756539"></a>

## boost::runtime::env::env_detail::fetch_absent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/env/fetch.hpp, строка 67 · function

```
void boost::runtime::env::env_detail::fetch_absent(parameters_store const & params,runtime::arguments_store & args,ReadFunc read_func)
```

AST с фрагментами · строки 67–90

```
69 Вложенное определение — BOOST_TEST_FOREACH( parameters_store::storage_type::value_type const&, v, params.all() ) {
```

<a id="sym-1756540"></a>

## boost::runtime::env::fetch_absent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/env/fetch.hpp, строка 97 · function

```
void boost::runtime::env::fetch_absent(parameters_store const & params,runtime::arguments_store & args)
```

Передаёт управление env_detail::fetch_absent с аргументами  params, args, &env_detail::sys_read_var . Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает env_detail::fetch_absent( params, args, &env_detail::sys_read_var )
```

<a id="sym-1756541"></a>

## boost::runtime::param_error::~param_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 42 · function

```
BOOST_TEST_DEFAULTED_FUNCTION (BOOST_NOEXCEPT_OR_NOTHROW BOOST_OVERRIDE,{})const char * what ()const BOOST_NOEXCEPT_OR_NOTHROW BOOST_OVERRIDE boost::runtime::param_error::~param_error()
```

Возвращает результат msg.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–47

```
46 Возвращает msg.c_str()
```

<a id="sym-1756542"></a>

## boost::runtime::param_error::param_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 53 · function

```
boost::runtime::param_error::param_error(cstring param_name_)
```

AST · строки 53–53

```
53 Инициализирует — : param_name( param_name_)
53 Пустое тело функции.
```

<a id="sym-1756543"></a>

## boost::runtime::init_error::init_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 60 · function

```
boost::runtime::init_error::init_error(cstring param_name)
```

AST · строки 60–60

```
60 Инициализирует — : param_error( param_name )
60 Пустое тело функции.
```

<a id="sym-1756544"></a>

## boost::runtime::input_error::input_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 66 · function

```
boost::runtime::input_error::input_error(cstring param_name)
```

AST · строки 66–66

```
66 Инициализирует — : param_error( param_name )
66 Пустое тело функции.
```

<a id="sym-1756545"></a>

## boost::runtime::specific_param_error::specific_param_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 75 · function

```
boost::runtime::specific_param_error::specific_param_error(cstring param_name)
```

AST · строки 75–75

```
75 Инициализирует — : Base( param_name )
75 Пустое тело функции.
```

<a id="sym-1756546"></a>

## boost::runtime::specific_param_error::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 85 · function

```
Derived boost::runtime::specific_param_error::operator <<(char const * val)
```

AST · строки 85–90

```
87 Вызывает this->msg.append( val )
89 Возвращает static_cast<Derived&&>(*this)
```

<a id="sym-1756547"></a>

## boost::runtime::specific_param_error::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 95 · function

```
Derived boost::runtime::specific_param_error::operator <<(T const & val)
```

AST · строки 95–100

```
97 Вызывает this->msg.append( unit_test::utils::string_cast( val ) )
99 Возвращает static_cast<Derived&&>(*this)
```

<a id="sym-1756548"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 144 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(invalid_cla_id,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756549"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 145 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(duplicate_param,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756550"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 146 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(conflicting_param,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756551"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 147 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(unknown_param,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756552"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 148 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(access_to_missing_argument,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756553"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 149 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(arg_type_mismatch,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756554"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 150 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(invalid_param_spec,init_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756555"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 152 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(format_error,input_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756556"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 153 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(duplicate_arg,input_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756557"></a>

## boost::runtime::SPECIFIC_EX_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 154 · prototype

```
boost::runtime::SPECIFIC_EX_TYPE(missing_req_arg,input_error)
```

[Одноимённые определения макроса](macros.md#macro-1829)

<a id="sym-1756558"></a>

## boost::runtime::ambiguous_param::ambiguous_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 161 · function

```
boost::runtime::ambiguous_param::ambiguous_param(std::vector<cstring> && amb_candidates)
```

AST · строки 161–163

```
162 Инициализирует — : specific_param_error<ambiguous_param,input_error>( "" ) , m_amb_candidates( std::move( amb_candidates ) )
163 Пустое тело функции.
```

<a id="sym-1756559"></a>

## boost::runtime::ambiguous_param::~ambiguous_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 169 · prototype

```
boost::runtime::ambiguous_param::~ambiguous_param()
```

Реализация для этой записи пока не установлена.

<a id="sym-1756560"></a>

## boost::runtime::unrecognized_param::unrecognized_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 177 · function

```
boost::runtime::unrecognized_param::unrecognized_param(std::vector<cstring> && type_candidates)
```

AST · строки 177–179

```
178 Инициализирует — : specific_param_error<unrecognized_param,input_error>( "" ) , m_typo_candidates( std::move( type_candidates ) )
179 Пустое тело функции.
```

<a id="sym-1756561"></a>

## boost::runtime::unrecognized_param::BOOST_TEST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/errors.hpp, строка 185 · prototype

```
boost::runtime::unrecognized_param::BOOST_TEST_DEFAULTED_FUNCTION(~unrecognized_param (),BOOST_NOEXCEPT_OR_NOTHROW BOOST_OVERRIDE{})
```

[Одноимённые определения макроса](macros.md#macro-145)

<a id="sym-1756562"></a>

## boost::runtime::finalize_arguments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/finalize.hpp, строка 31 · function

```
void boost::runtime::finalize_arguments(parameters_store const & params,runtime::arguments_store & args)
```

AST с фрагментами · строки 31–49

```
33 Вложенное определение — BOOST_TEST_FOREACH( parameters_store::storage_type::value_type const&, v, params.all() ) {
```

<a id="sym-1756563"></a>

## boost::runtime::commandline_pretty_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 42 · function

```
std::ostream & boost::runtime::commandline_pretty_print(std::ostream & ostr,std::string const & prefix,std::string const & to_print)
```

Границы Ctags · строки 42–73

```
47 Объявляет — const int split_at = 80;
49 Объявляет — std::string::size_type current = 0;
51 Цикл с условием — while(current < to_print.size())
54   Объявляет — std::string::size_type startpos = to_print.find_first_not_of(" \t\n", current);
55   Обновляет current операцией += с startpos - current
57   Объявляет — bool has_more_lines = (current + split_at) < to_print.size();
59   Если (has_more_lines)
60     Объявляет — std::string::size_type endpos = to_print.find_last_of(" \t\n", current + split_at);
61     Объявляет — std::string sub(to_print.substr(current, endpos - current));
62     Операция — ostr << prefix << sub
63     Операция — ostr << "\n"
64     Обновляет current операцией += с endpos - current
66   Иначе
68     Операция — ostr << prefix << to_print.substr(current, split_at)
69     Обновляет current операцией += с split_at
72 Возвращает ostr
```

<a id="sym-1756564"></a>

## boost::runtime::parameter_cla_id::parameter_cla_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 81 · function

```
boost::runtime::parameter_cla_id::parameter_cla_id(cstring prefix,cstring tag,cstring value_separator,bool negatable)
```

AST · строки 81–99

```
82 Инициализирует — : m_prefix( prefix.begin(), prefix.size() ) , m_tag( tag.begin(), tag.size() ) , m_value_separator( value_separator.begin(), value_separator.size() ) , m_negatable( negatable )
88 Вызывает BOOST_TEST_I_ASSRT( algorithm::all_of( m_prefix.begin(), m_prefix.end(), valid_prefix_char ), invalid_cla_id() << "Parameter " << m_tag << " has invalid characters in prefix." )
92 Вызывает BOOST_TEST_I_ASSRT( algorithm::all_of( m_tag.begin(), m_tag.end(), valid_name_char ), invalid_cla_id() << "Parameter " << m_tag << " has invalid characters in name." )
96 Вызывает BOOST_TEST_I_ASSRT( algorithm::all_of( m_value_separator.begin(), m_value_separator.end(), valid_separator_char ), invalid_cla_id() << "Parameter " << m_tag << " has invalid characters in value separator." )
```

<a id="sym-1756565"></a>

## boost::runtime::parameter_cla_id::valid_prefix_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 101 · function

```
bool boost::runtime::parameter_cla_id::valid_prefix_char(char c)
```

AST · строки 101–104

```
103 Возвращает c == '-' || c == '/'
```

<a id="sym-1756566"></a>

## boost::runtime::parameter_cla_id::valid_separator_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 105 · function

```
bool boost::runtime::parameter_cla_id::valid_separator_char(char c)
```

AST · строки 105–108

```
107 Возвращает c == '=' || c == ':' || c == ' ' || c == '\0'
```

<a id="sym-1756567"></a>

## boost::runtime::parameter_cla_id::valid_name_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 109 · function

```
bool boost::runtime::parameter_cla_id::valid_name_char(char c)
```

AST · строки 109–112

```
111 Возвращает std::isalnum( c ) || c == '+' || c == '_' || c == '?'
```

<a id="sym-1756568"></a>

## boost::runtime::basic_param::basic_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 135 · function

```
boost::runtime::basic_param::basic_param(cstring name,bool is_optional,bool is_repeatable,Modifiers const & m)
```

AST · строки 135–148

```
136 Инициализирует — : p_name( name.begin(), name.end() ) , p_description( nfp::opt_get( m, description, std::string() ) ) , p_help( nfp::opt_get( m, runtime::help, std::string() ) ) , p_env_var( nfp::opt_get( m, env_var, std::string() ) ) , p_value_hint( nfp::opt_get( m, value_hint, std::string() ) ) , p_optional( is_optional ) , p_repeatable( is_repeatable ) , p_has_optional_value( m.has( optional_value ) ) , p_has_default_value( m.has( default_value ) || is_repeatable ) , p_callback( nfp::opt_get( m, callback, callback_type() ) )
147 Вызывает add_cla_id( help_prefix, name, ":" )
```

<a id="sym-1756569"></a>

## boost::runtime::basic_param::~basic_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 151 · prototype

```
boost::runtime::basic_param::~basic_param()
```

Реализация для этой записи пока не установлена.

<a id="sym-1756570"></a>

## boost::runtime::basic_param::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 166 · prototype

```
basic_param_ptr boost::runtime::basic_param::clone() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756571"></a>

## boost::runtime::basic_param::cla_ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 169 · function

```
param_cla_ids const & boost::runtime::basic_param::cla_ids() const
```

Границы Ctags · строки 169–169

```
169 Возвращает m_cla_ids
```

<a id="sym-1756572"></a>

## boost::runtime::basic_param::add_cla_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 170 · function

```
void boost::runtime::basic_param::add_cla_id(cstring prefix,cstring tag,cstring value_separator)
```

Передаёт управление add_cla_id_impl с аргументами  prefix, tag, value_separator, false, true . Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает add_cla_id_impl( prefix, tag, value_separator, false, true )
```

<a id="sym-1756573"></a>

## boost::runtime::basic_param::produce_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 176 · prototype

```
void boost::runtime::basic_param::produce_argument(cstring token,bool negative_form,arguments_store & store) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756574"></a>

## boost::runtime::basic_param::produce_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 177 · prototype

```
void boost::runtime::basic_param::produce_default(arguments_store & store) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756575"></a>

## boost::runtime::basic_param::usage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 180 · function

```
void boost::runtime::basic_param::usage(std::ostream & ostr,cstring negation_prefix_,bool use_color=true)
```

AST · строки 180–232

```
182 Операция — namespace utils = unit_test::utils;
183 Операция — namespace ut_detail = unit_test::ut_detail;
186 Операция — ostr << "  "
189 Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::GREEN )
190 Операция — ostr << p_name
193 Операция — ostr << '\n'
195 Если ( !p_description.empty() )
196   Операция — commandline_pretty_print(ostr, "    ", p_description) << '\n'
199 Вложенное определение — BOOST_TEST_FOREACH( parameter_cla_id const&, id, cla_ids() ) {
```

<a id="sym-1756576"></a>

## boost::runtime::basic_param::help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 234 · function

```
void boost::runtime::basic_param::help(std::ostream & ostr,cstring negation_prefix_,bool use_color=true)
```

AST · строки 234–242

```
236 Вызывает usage( ostr, negation_prefix_, use_color )
238 Если ( !p_help.empty() )
239   Операция — ostr << '\n'
240   Вызывает commandline_pretty_print(ostr, "  ", p_help)
```

<a id="sym-1756577"></a>

## boost::runtime::basic_param::add_cla_id_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 245 · function

```
void boost::runtime::basic_param::add_cla_id_impl(cstring prefix,cstring tag,cstring value_separator,bool negatable,bool validate_value_separator)
```

AST · строки 245–269

```
251 Вызывает BOOST_TEST_I_ASSRT( !tag.is_empty(), invalid_cla_id() << "Parameter can't have an empty name." )
254 Вызывает BOOST_TEST_I_ASSRT( !prefix.is_empty(), invalid_cla_id() << "Parameter " << tag << " can't have an empty prefix." )
258 Вызывает BOOST_TEST_I_ASSRT( !value_separator.is_empty(), invalid_cla_id() << "Parameter " << tag << " can't have an empty value separator." )
263 Вызывает value_separator.trim()
264 Вызывает BOOST_TEST_I_ASSRT( !validate_value_separator || !value_separator.is_empty() || !p_has_optional_value, invalid_cla_id() << "Parameter " << tag << " with optional value attribute can't use space as value separator." )
268 Вызывает m_cla_ids.push_back( parameter_cla_id( prefix, tag, value_separator, negatable ) )
```

<a id="sym-1756578"></a>

## boost::runtime::basic_param::cla_name_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 273 · function

```
void boost::runtime::basic_param::cla_name_help(std::ostream & ostr,cstring cla_tag,cstring,bool=true) const
```

AST · строки 273–276

```
275 Операция — ostr << cla_tag
```

<a id="sym-1756579"></a>

## boost::runtime::basic_param::value_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 277 · function

```
void boost::runtime::basic_param::value_help(std::ostream & ostr) const
```

AST · строки 277–283

```
279 Если ( p_value_hint.empty() )
280   Операция — ostr << "<value>"
281 Иначе
282   Операция — ostr << p_value_hint
```

<a id="sym-1756580"></a>

## boost::runtime::parameter::parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 307 · function

```
boost::runtime::parameter::parameter(cstring name,Modifiers const & m=nfp::no_params)
```

AST · строки 307–322

```
312 Инициализирует — : basic_param( name, a != runtime::REQUIRED_PARAM, a == runtime::REPEATABLE_PARAM, m ) , m_arg_factory( m )
315 Вызывает BOOST_TEST_I_ASSRT( !m.has( default_value ) || a == runtime::OPTIONAL_PARAM, invalid_param_spec() << "Parameter " << name << " is not optional and can't have default_value." )
319 Вызывает BOOST_TEST_I_ASSRT( !m.has( optional_value ) || !this->p_repeatable, invalid_param_spec() << "Parameter " << name << " is repeatable and can't have optional_value." )
```

<a id="sym-1756581"></a>

## boost::runtime::parameter::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 325 · function

```
basic_param_ptr boost::runtime::parameter::clone() const
```

Границы Ctags · строки 325–328

```
327 Возвращает basic_param_ptr( new parameter( *this ) )
```

<a id="sym-1756582"></a>

## boost::runtime::parameter::produce_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 329 · function

```
void boost::runtime::parameter::produce_argument(cstring token,bool,arguments_store & store) const
```

Передаёт управление m_arg_factory.produce_argument с аргументами  token, this->p_name, store . Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает m_arg_factory.produce_argument( token, this->p_name, store )
```

<a id="sym-1756583"></a>

## boost::runtime::parameter::produce_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 333 · function

```
void boost::runtime::parameter::produce_default(arguments_store & store) const
```

AST · строки 333–339

```
335 Если ( !this->p_has_default_value )
336   Завершает вызов без значения
338 Вызывает m_arg_factory.produce_default( this->p_name, store )
```

<a id="sym-1756584"></a>

## boost::runtime::option::option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 353 · function

```
boost::runtime::option::option(cstring name,Modifiers const & m=nfp::no_params)
```

AST · строки 353–361

```
358 Инициализирует — : basic_param( name, true, false, nfp::opt_append( nfp::opt_append( m, optional_value = true), default_value = false) ) , m_arg_factory( nfp::opt_append( nfp::opt_append( m, optional_value = true), default_value = false) )
360 Пустое тело функции.
```

<a id="sym-1756585"></a>

## boost::runtime::option::add_cla_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 363 · function

```
void boost::runtime::option::add_cla_id(cstring prefix,cstring tag,cstring value_separator,bool negatable=false)
```

Передаёт управление add_cla_id_impl с аргументами  prefix, tag, value_separator, negatable, false . Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает add_cla_id_impl( prefix, tag, value_separator, negatable, false )
```

<a id="sym-1756586"></a>

## boost::runtime::option::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 369 · function

```
basic_param_ptr boost::runtime::option::clone() const
```

Границы Ctags · строки 369–372

```
371 Возвращает basic_param_ptr( new option( *this ) )
```

<a id="sym-1756587"></a>

## boost::runtime::option::produce_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 374 · function

```
void boost::runtime::option::produce_argument(cstring token,bool negative_form,arguments_store & store) const
```

AST · строки 374–384

```
376 Если ( token.empty() )
377   Вызывает store.set( p_name, !negative_form )
378 Иначе
379   Вызывает BOOST_TEST_I_ASSRT( !negative_form, format_error( p_name ) << "Can't set value to negative form of the argument." )
382   Вызывает m_arg_factory.produce_argument( token, p_name, store )
```

<a id="sym-1756588"></a>

## boost::runtime::option::produce_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 386 · function

```
void boost::runtime::option::produce_default(arguments_store & store) const
```

Передаёт управление m_arg_factory.produce_default с аргументами  p_name, store . Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает m_arg_factory.produce_default( p_name, store )
```

<a id="sym-1756589"></a>

## boost::runtime::option::cla_name_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 390 · function

```
void boost::runtime::option::cla_name_help(std::ostream & ostr,cstring cla_tag,cstring negation_prefix_,bool use_color=true) const
```

AST · строки 390–400

```
392 Операция — namespace utils = unit_test::utils;
393 Операция — namespace ut_detail = unit_test::ut_detail;
395 Если ( !negation_prefix_.is_empty() )
396   Вызывает BOOST_TEST_SCOPE_SETCOLOR( use_color, ostr, term_attr::BRIGHT, term_color::YELLOW )
397   Операция — ostr << '[' << negation_prefix_ << ']'
399 Операция — ostr << cla_tag
```

<a id="sym-1756590"></a>

## boost::runtime::option::value_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 401 · function

```
void boost::runtime::option::value_help(std::ostream & ostr) const
```

AST · строки 401–407

```
403 Если ( p_value_hint.empty() )
404   Операция — ostr << "<boolean value>"
405 Иначе
406   Операция — ostr << p_value_hint
```

<a id="sym-1756591"></a>

## boost::runtime::enum_parameter::enum_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 423 · function

```
boost::runtime::enum_parameter::enum_parameter(cstring name,Modifiers const & m=nfp::no_params)
```

AST · строки 423–441

```
428 Инициализирует — : base( name, m )
430 Ветка препроцессора — #ifdef BOOST_TEST_CLA_NEW_API
431   Объявляет — auto const& values = m[enum_values<EnumType>::value];
432   Объявляет — auto it = values.begin();
433   Ветка препроцессора — #else
434     Объявляет — std::vector<std::pair<cstring, EnumType> > const& values = m[enum_values<EnumType>::value];
435     Объявляет — typename std::vector<std::pair<cstring, EnumType> >::const_iterator it = values.begin();
437 Цикл с условием — while( it != values.end() )
438   Вызывает m_valid_names.push_back( it->first )
439   Операция — ++it
```

<a id="sym-1756592"></a>

## boost::runtime::enum_parameter::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 444 · function

```
basic_param_ptr boost::runtime::enum_parameter::clone() const
```

Границы Ctags · строки 444–447

```
446 Возвращает basic_param_ptr( new enum_parameter( *this ) )
```

<a id="sym-1756593"></a>

## boost::runtime::enum_parameter::value_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 449 · function

```
void boost::runtime::enum_parameter::value_help(std::ostream & ostr) const
```

AST · строки 449–465

```
451 Если ( this->p_value_hint.empty() )
452   Операция — ostr << "<"
453   Объявляет — bool first = true;
454   Вложенное определение — BOOST_TEST_FOREACH( cstring, name, m_valid_names ) {
461   Операция — ostr << ">"
463 Иначе
464   Операция — ostr << this->p_value_hint
```

<a id="sym-1756594"></a>

## boost::runtime::parameters_store::lg_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 478 · function

```
bool boost::runtime::parameters_store::lg_compare::operator ()(cstring lh,cstring rh) const
```

AST · строки 478–482

```
480 Возвращает std::lexicographical_compare(lh.begin(), lh.end(), rh.begin(), rh.end())
```

<a id="sym-1756595"></a>

## boost::runtime::parameters_store::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 489 · function

```
void boost::runtime::parameters_store::add(basic_param const & in)
```

AST · строки 489–495

```
491 Объявляет — basic_param_ptr p = in.clone();
493 Вызывает BOOST_TEST_I_ASSRT( m_parameters.insert( std::make_pair( cstring(p->p_name), p ) ).second, duplicate_param() << "Parameter " << p->p_name << " is duplicate." )
```

<a id="sym-1756596"></a>

## boost::runtime::parameters_store::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 498 · function

```
bool boost::runtime::parameters_store::is_empty() const
```

Возвращает результат m_parameters.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает m_parameters.empty()
```

<a id="sym-1756597"></a>

## boost::runtime::parameters_store::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 500 · function

```
storage_type const & boost::runtime::parameters_store::all() const
```

Границы Ctags · строки 500–500

```
500 Возвращает m_parameters
```

<a id="sym-1756598"></a>

## boost::runtime::parameters_store::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 502 · function

```
bool boost::runtime::parameters_store::has(cstring name) const
```

AST · строки 502–505

```
504 Возвращает m_parameters.find( name ) != m_parameters.end()
```

<a id="sym-1756599"></a>

## boost::runtime::parameters_store::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/runtime/parameter.hpp, строка 507 · function

```
basic_param_ptr boost::runtime::parameters_store::get(cstring name) const
```

AST · строки 507–514

```
509 Объявляет — storage_type::const_iterator const& found = m_parameters.find( name );
510 Вызывает BOOST_TEST_I_ASSRT( found != m_parameters.end(), unknown_param() << "Parameter " << name << " is unknown." )
513 Возвращает found->second
```

<a id="sym-1756600"></a>

## boost::unit_test::utils::setcolor::setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 86 · function

```
boost::unit_test::utils::setcolor::setcolor(bool is_color_output=false,term_attr::_ attr=term_attr::NORMAL,term_color::_ fg=term_color::ORIGINAL,term_color::_ bg=term_color::ORIGINAL,state * =NULL)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1756601"></a>

## boost::unit_test::utils::setcolor::setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 105 · function

```
boost::unit_test::utils::setcolor::setcolor(bool is_color_output,state *)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1756601)

<a id="sym-1756602"></a>

## boost::unit_test::utils::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 122 · function

```
std::ostream & boost::unit_test::utils::operator <<(std::ostream & os,setcolor const & sc)
```

AST · строки 122–128

```
124 Если (sc.m_is_color_output && (&os == &std::cout || &os == &std::cerr))
125   Возвращает os.write( sc.m_control_command, sc.m_command_size )
127 Возвращает os
```

<a id="sym-1756603"></a>

## boost::unit_test::utils::setcolor::set_console_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 142 · function

```
void boost::unit_test::utils::setcolor::set_console_color(std::ostream & os,WORD * attributes=NULL) const
```

AST · строки 142–258

```
143 Если (!m_is_color_output || m_state_saved)
144   Завершает вызов без значения
146 Объявляет — DWORD console_type;
147 Если (&os == &std::cout)
148   Записывает в console_type значение STD_OUTPUT_HANDLE
150 Иначе
150   Если (&os == &std::cerr)
151     Записывает в console_type значение STD_ERROR_HANDLE
153   Иначе
154     Завершает вызов без значения
156 Объявляет — HANDLE hConsole = GetStdHandle(console_type);
158 Если (hConsole == INVALID_HANDLE_VALUE || hConsole == NULL )
159   Завершает вызов без значения
161 Объявляет — state console_attributes;
162 Если (attributes != NULL || (m_restore_state && m_s))
163   Если (attributes != NULL)
164     Записывает в console_attributes значение *attributes
166   Иначе
167     Записывает в console_attributes значение *m_s
168     Записывает в *m_s значение state()
170   Вызывает SetConsoleTextAttribute(hConsole, console_attributes)
171   Завершает вызов без значения
174 Объявляет — CONSOLE_SCREEN_BUFFER_INFO consoleInfo;
175 Вызывает GetConsoleScreenBufferInfo(hConsole, &consoleInfo)
176 Записывает в console_attributes значение consoleInfo.wAttributes
178 Если (!m_state_saved && m_s)
179   Вызывает assert(!m_restore_state)
182   Записывает в *m_s значение console_attributes
183   Записывает в m_state_saved значение true
186 Объявляет — WORD fg_attr = 0;
187 Выбор ветви — switch(m_fg)
189   Ветка term_color::WHITE
190     Записывает в fg_attr значение FOREGROUND_RED | FOREGROUND_GREEN | FOREGROUND_BLUE
191     Выходит из ближайшего цикла или switch — break;
192   Ветка term_color::BLACK
193     Записывает в fg_attr значение 0
194     Выходит из ближайшего цикла или switch — break;
195   Ветка term_color::RED
196     Записывает в fg_attr значение FOREGROUND_RED
197     Выходит из ближайшего цикла или switch — break;
198   Ветка term_color::GREEN
199     Записывает в fg_attr значение FOREGROUND_GREEN
200     Выходит из ближайшего цикла или switch — break;
201   Ветка term_color::CYAN
202     Записывает в fg_attr значение FOREGROUND_GREEN | FOREGROUND_BLUE
203     Выходит из ближайшего цикла или switch — break;
204   Ветка term_color::MAGENTA
205     Записывает в fg_attr значение FOREGROUND_RED | FOREGROUND_BLUE
206     Выходит из ближайшего цикла или switch — break;
207   Ветка term_color::BLUE
208     Записывает в fg_attr значение FOREGROUND_BLUE
209     Выходит из ближайшего цикла или switch — break;
210   Ветка term_color::YELLOW
211     Записывает в fg_attr значение FOREGROUND_RED | FOREGROUND_GREEN
212     Выходит из ближайшего цикла или switch — break;
213   Ветка term_color::ORIGINAL
214   Ветка default
215     Записывает в fg_attr значение console_attributes & (FOREGROUND_RED | FOREGROUND_GREEN | FOREGROUND_BLUE)
216     Выходит из ближайшего цикла или switch — break;
219 Объявляет — WORD bg_attr = 0;
220 Выбор ветви — switch(m_bg)
222   Ветка term_color::BLACK
223     Записывает в bg_attr значение 0
224     Выходит из ближайшего цикла или switch — break;
225   Ветка term_color::WHITE
226     Записывает в bg_attr значение BACKGROUND_RED | BACKGROUND_GREEN | BACKGROUND_BLUE
227     Выходит из ближайшего цикла или switch — break;
228   Ветка term_color::RED
229     Записывает в bg_attr значение BACKGROUND_RED
230     Выходит из ближайшего цикла или switch — break;
231   Ветка term_color::GREEN
232     Записывает в bg_attr значение BACKGROUND_GREEN
233     Выходит из ближайшего цикла или switch — break;
234   Ветка term_color::BLUE
235     Записывает в bg_attr значение BACKGROUND_BLUE
236     Выходит из ближайшего цикла или switch — break;
237   Ветка term_color::ORIGINAL
238   Ветка default
239     Записывает в bg_attr значение console_attributes & (BACKGROUND_RED | BACKGROUND_GREEN | BACKGROUND_BLUE)
240     Выходит из ближайшего цикла или switch — break;
243 Объявляет — WORD text_attr = 0;
244 Выбор ветви — switch(m_attr)
246   Ветка term_attr::BRIGHT
247     Записывает в text_attr значение FOREGROUND_INTENSITY
248     Выходит из ближайшего цикла или switch — break;
249   Ветка term_attr::UNDERLINE
250     Записывает в text_attr значение COMMON_LVB_UNDERSCORE
251     Выходит из ближайшего цикла или switch — break;
252   Ветка default
253     Выходит из ближайшего цикла или switch — break;
256 Вызывает SetConsoleTextAttribute(hConsole, fg_attr | bg_attr | text_attr)
257 Завершает вызов без значения
```

<a id="sym-1756604"></a>

## boost::unit_test::utils::setcolor::setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 264 · function

```
boost::unit_test::utils::setcolor::setcolor(bool is_color_output=false,term_attr::_ attr=term_attr::NORMAL,term_color::_ fg=term_color::ORIGINAL,term_color::_ bg=term_color::ORIGINAL,state * s=NULL)
```

AST · строки 264–277

```
270 Инициализирует — : m_is_color_output(is_color_output) , m_attr(attr) , m_fg(fg) , m_bg(bg) , m_s(s) , m_restore_state(false) , m_state_saved(false)
277 Пустое тело функции.
```

<a id="sym-1756605"></a>

## boost::unit_test::utils::setcolor::setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 279 · function

```
boost::unit_test::utils::setcolor::setcolor(bool is_color_output,state * s)
```

AST · строки 279–289

```
282 Инициализирует — : m_is_color_output(is_color_output) , m_attr(term_attr::NORMAL) , m_fg(term_color::ORIGINAL) , m_bg(term_color::ORIGINAL) , m_s(s) , m_restore_state(true) , m_state_saved(false)
289 Пустое тело функции.
```

<a id="sym-1756606"></a>

## boost::unit_test::utils::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 292 · function

```
std::ostream & boost::unit_test::utils::operator <<(std::ostream & os,setcolor const & sc)
```

AST · строки 292–296

```
294 Вызывает sc.set_console_color(os)
295 Возвращает os
```

<a id="sym-1756607"></a>

## boost::unit_test::utils::scope_setcolor::scope_setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 317 · function

```
boost::unit_test::utils::scope_setcolor::scope_setcolor()
```

AST · строки 317–321

```
318 Инициализирует — : m_os( 0 ) , m_state() , m_is_color_output(false)
321 Пустое тело функции.
```

<a id="sym-1756608"></a>

## boost::unit_test::utils::scope_setcolor::scope_setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 323 · function

```
boost::unit_test::utils::scope_setcolor::scope_setcolor(bool is_color_output,std::ostream & os,term_attr::_ attr=term_attr::NORMAL,term_color::_ fg=term_color::ORIGINAL,term_color::_ bg=term_color::ORIGINAL)
```

AST · строки 323–333

```
329 Инициализирует — : m_os( &os ) , m_is_color_output(is_color_output)
332 Операция — os << setcolor(is_color_output, attr, fg, bg, &m_state)
```

<a id="sym-1756609"></a>

## boost::unit_test::utils::scope_setcolor::~scope_setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 335 · function

```
boost::unit_test::utils::scope_setcolor::~scope_setcolor()
```

AST · строки 335–340

```
337 Если (m_os)
338   Операция — *m_os << setcolor(m_is_color_output, &m_state)
```

<a id="sym-1756610"></a>

## boost::unit_test::utils::scope_setcolor::scope_setcolor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 342 · prototype

```
boost::unit_test::utils::scope_setcolor::scope_setcolor(const scope_setcolor & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756611"></a>

## boost::unit_test::utils::scope_setcolor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/setcolor.hpp, строка 343 · prototype

```
scope_setcolor & boost::unit_test::utils::scope_setcolor::operator =(const scope_setcolor & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1756612"></a>

## boost::unit_test::utils::string_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/string_cast.hpp, строка 38 · function

```
std::string boost::unit_test::utils::string_cast(T const & t)
```

AST · строки 38–43

```
40 Объявляет — std::ostringstream buff;
41 Операция — buff << t
42 Возвращает buff.str()
```

<a id="sym-1756613"></a>

## boost::unit_test::utils::string_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/string_cast.hpp, строка 53 · function

```
bool boost::unit_test::utils::string_as(const_string str,T & res)
```

AST · строки 53–59

```
55 Объявляет — std::istringstream buff( std::string( str.begin(), str.end() ) );
56 Операция — buff >> res
58 Возвращает !buff.fail() && buff.eof()
```

<a id="sym-1756614"></a>

## boost::unit_test::timer::elapsed_time::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 54 · function

```
void boost::unit_test::timer::elapsed_time::clear()
```

AST · строки 54–57

```
55 Записывает в wall значение 0
56 Записывает в system значение 0
```

<a id="sym-1756615"></a>

## boost::unit_test::timer::microsecond_wall_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 61 · function

```
double boost::unit_test::timer::microsecond_wall_time(elapsed_time const & elapsed)
```

AST · строки 61–64

```
63 Возвращает elapsed.wall / 1E3
```

<a id="sym-1756616"></a>

## boost::unit_test::timer::second_wall_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 67 · function

```
double boost::unit_test::timer::second_wall_time(elapsed_time const & elapsed)
```

AST · строки 67–70

```
69 Возвращает elapsed.wall / 1E9
```

<a id="sym-1756617"></a>

## boost::unit_test::timer::details::get_tick_freq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 74 · function

```
elapsed_time::nanosecond_type boost::unit_test::timer::details::get_tick_freq()
```

AST · строки 74–78

```
75 Объявляет — LARGE_INTEGER freq;
76 Вызывает ::QueryPerformanceFrequency( &freq )
77 Возвращает static_cast<elapsed_time::nanosecond_type>(freq.QuadPart)
```

<a id="sym-1756618"></a>

## boost::unit_test::timer::timer::timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 95 · function

```
boost::unit_test::timer::timer::timer()
```

Передаёт управление restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает restart()
```

<a id="sym-1756619"></a>

## boost::unit_test::timer::timer::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 99 · function

```
void boost::unit_test::timer::timer::restart()
```

AST · строки 99–113

```
101 Записывает в _start_time_clock значение std::clock()
102 Ветка препроцессора — #if defined(BOOST_TEST_TIMER_WINDOWS_API)
103   Вызывает ::QueryPerformanceCounter(&_start_time_wall)
104   Ветка препроцессора — #elif defined(BOOST_TEST_TIMER_MACH_API)
105     Записывает в _start_time_wall значение mach_absolute_time()
106     Ветка препроцессора — #else
107       Если ( ::clock_gettime( CLOCK_MONOTONIC, &_start_time_wall ) != 0 )
109         Записывает в _start_time_wall.tv_nsec значение -1
110         Записывает в _start_time_wall.tv_sec значение -1
```

<a id="sym-1756620"></a>

## boost::unit_test::timer::timer::elapsed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/timer.hpp, строка 116 · function

```
elapsed_time boost::unit_test::timer::timer::elapsed() const
```

AST · строки 116–144

```
118 Операция — typedef elapsed_time::nanosecond_type nanosecond_type;
119 Объявляет — static const double clock_to_nano_seconds = 1E9 / CLOCKS_PER_SEC;
120 Объявляет — elapsed_time return_value;
123 Записывает в return_value.system значение static_cast<nanosecond_type>(double(std::clock() - _start_time_clock) * clock_to_nano_seconds)
125 Ветка препроцессора — #if defined(BOOST_TEST_TIMER_WINDOWS_API)
126   Объявляет — static const nanosecond_type tick_per_sec = details::get_tick_freq();
127   Объявляет — LARGE_INTEGER end_time;
128   Вызывает ::QueryPerformanceCounter(&end_time)
129   Записывает в return_value.wall значение static_cast<nanosecond_type>(((end_time.QuadPart - _start_time_wall.QuadPart) * 1E9) / tick_per_sec)
130   Ветка препроцессора — #elif defined(BOOST_TEST_TIMER_MACH_API)
131     Объявляет — static std::pair<nanosecond_type, nanosecond_type> timebase = details::get_time_base();
132     Объявляет — nanosecond_type clock = mach_absolute_time() - _start_time_wall;
133     Записывает в return_value.wall значение static_cast<nanosecond_type>((clock * timebase.first) / timebase.second)
134     Ветка препроцессора — #else
135       Объявляет — struct timespec end_time;
136       Записывает в return_value.wall значение 0
137       Если ( ::clock_gettime( CLOCK_MONOTONIC, &end_time ) == 0 )
139         Записывает в return_value.wall значение static_cast<nanosecond_type>((end_time.tv_sec - _start_time_wall.tv_sec) * 1E9 + (end_time.tv_nsec - _start_time_wall.tv_nsec))
143 Возвращает return_value
```

<a id="sym-1756621"></a>

## boost::basic_wrap_stringstream::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 50 · prototype

```
basic_wrap_stringstream & boost::basic_wrap_stringstream::ref()
```

Комментарий исходника

```
Access methods
```

<a id="sym-1756622"></a>

## boost::basic_wrap_stringstream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 51 · prototype

```
wrapped_stream & boost::basic_wrap_stringstream::stream()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756625)

<a id="sym-1756623"></a>

## boost::basic_wrap_stringstream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 52 · prototype

```
std::basic_string<CharT> const & boost::basic_wrap_stringstream::str()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756627)

<a id="sym-1756624"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 64 · function

```
basic_wrap_stringstream<CharT> & boost::operator <<(basic_wrap_stringstream<CharT> & targ,T const & t)
```

AST · строки 64–68

```
66 Операция — targ.stream() << t
67 Возвращает targ
```

<a id="sym-1756625"></a>

## boost::basic_wrap_stringstream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 74 · function

```
basic_wrap_stringstream<CharT>::wrapped_stream & boost::basic_wrap_stringstream::stream()
```

AST · строки 74–77

```
76 Возвращает m_stream
```

<a id="sym-1756626"></a>

## boost::basic_wrap_stringstream::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 83 · function

```
basic_wrap_stringstream<CharT> & boost::basic_wrap_stringstream::ref()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 83–86

```
85 Возвращает *this
```

<a id="sym-1756627"></a>

## boost::basic_wrap_stringstream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 92 · function

```
std::basic_string<CharT> const & boost::basic_wrap_stringstream::str()
```

AST · строки 92–103

```
95 Ветка препроцессора — #ifdef BOOST_NO_STRINGSTREAM
96   Вызывает m_str.assign( m_stream.str(), m_stream.pcount() )
97   Вызывает m_stream.freeze( false )
98   Ветка препроцессора — #else
99     Записывает в m_str значение m_stream.str()
102 Возвращает m_str
```

<a id="sym-1756628"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 109 · function

```
basic_wrap_stringstream<CharT> & boost::operator <<(basic_wrap_stringstream<CharT> & targ,basic_wrap_stringstream<CharT> & src)
```

AST · строки 109–113

```
111 Операция — targ << src.str()
112 Возвращает targ
```

<a id="sym-1756629"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 121 · function

```
basic_wrap_stringstream<CharT> & boost::operator <<(basic_wrap_stringstream<CharT> & targ,std::ios_base & (BOOST_TEST_CALL_DECL * man)(std::ios_base &))
```

AST · строки 121–125

```
123 Операция — targ.stream() << man
124 Возвращает targ
```

<a id="sym-1756630"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 131 · function

```
basic_wrap_stringstream<CharT> & boost::operator <<(basic_wrap_stringstream<CharT> & targ,std::basic_ostream<Elem,Tr> & (BOOST_TEST_CALL_DECL * man)(std::basic_ostream<Elem,Tr> &))
```

AST · строки 131–135

```
133 Операция — targ.stream() << man
134 Возвращает targ
```

<a id="sym-1756631"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/wrap_stringstream.hpp, строка 141 · function

```
basic_wrap_stringstream<CharT> & boost::operator <<(basic_wrap_stringstream<CharT> & targ,std::basic_ios<Elem,Tr> & (BOOST_TEST_CALL_DECL * man)(std::basic_ios<Elem,Tr> &))
```

AST · строки 141–145

```
143 Операция — targ.stream() << man
144 Возвращает targ
```

<a id="sym-1756632"></a>

## boost::unit_test::utils::print_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 45 · function

```
void boost::unit_test::utils::print_escaped(std::ostream & where_to,const_string value)
```

AST · строки 45–75

```
47 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_HDR_INITIALIZER_LIST) && !defined(BOOST_NO_CXX11_UNIFIED_INITIALIZATION_SYNTAX)
48   Объявляет — static std::map<char,char const*> const char_type{{ {'<' , "lt"}, {'>' , "gt"}, {'&' , "amp"}, {'\'', "apos"}, {'"' , "quot"} }};
55   Ветка препроцессора — #else
56     Объявляет — static std::map<char,char const*> char_type;
58     Если ( char_type.empty() )
59       Записывает в char_type['<'] значение "lt"
60       Записывает в char_type['>'] значение "gt"
61       Записывает в char_type['&'] значение "amp"
62       Записывает в char_type['\''] значение "apos"
63       Записывает в char_type['"'] значение "quot"
67 Вложенное определение — BOOST_TEST_FOREACH( char, c, value ) {
```

<a id="sym-1756633"></a>

## boost::unit_test::utils::print_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 80 · function

```
void boost::unit_test::utils::print_escaped(std::ostream & where_to,std::string const & value)
```

AST · строки 80–83

```
82 Вызывает print_escaped( where_to, const_string( value ) )
```

<a id="sym-1756634"></a>

## boost::unit_test::utils::print_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 89 · function

```
void boost::unit_test::utils::print_escaped(std::ostream & where_to,T const & value)
```

AST · строки 89–92

```
91 Операция — where_to << value
```

<a id="sym-1756635"></a>

## boost::unit_test::utils::print_escaped_cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 97 · function

```
void boost::unit_test::utils::print_escaped_cdata(std::ostream & where_to,const_string value)
```

AST · строки 97–108

```
99 Объявляет — static const_string cdata_end( "]]>" );
101 Объявляет — const_string::size_type pos = value.find( cdata_end );
102 Если ( pos == const_string::npos )
103   Операция — where_to << value
104 Иначе
105   Операция — where_to << value.substr( 0, pos+2 ) << cdata_end << BOOST_TEST_L( "<![CDATA[" ) << value.substr( pos+2 )
```

<a id="sym-1756636"></a>

## boost::unit_test::utils::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 116 · function

```
std::ostream & boost::unit_test::utils::operator <<(custom_printer<attr_value> const & p,T const & value)
```

AST · строки 116–123

```
118 Операция — *p << "=\""
119 Вызывает print_escaped( *p, value )
120 Операция — *p << '"'
122 Возвращает *p
```

<a id="sym-1756637"></a>

## boost::unit_test::utils::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/utils/xml_printer.hpp, строка 130 · function

```
std::ostream & boost::unit_test::utils::operator <<(custom_printer<cdata> const & p,const_string value)
```

AST · строки 130–135

```
132 Операция — *p << BOOST_TEST_L( "<![CDATA[" )
133 Вызывает print_escaped_cdata( *p, value )
134 Возвращает *p << BOOST_TEST_L( "]]>" )
```

<a id="sym-1756638"></a>

## boost::thread_detail::default_barrier_reseter::default_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 39 · function

```
boost::thread_detail::default_barrier_reseter::default_barrier_reseter(unsigned int size)
```

AST · строки 39–42

```
39 Инициализирует — : size_(size)
41 Пустое тело функции.
```

<a id="sym-1756639"></a>

## boost::thread_detail::default_barrier_reseter::default_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 46 · function

```
default_barrier_reseter boost::thread_detail::default_barrier_reseter::default_barrier_reseter(default_barrier_reseter const & other)
```

AST · строки 46–49

```
46 Инициализирует — : size_(other.size_)
48 Пустое тело функции.
```

<a id="sym-1756640"></a>

## boost::thread_detail::default_barrier_reseter::default_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 50 · function

```
boost::thread_detail::default_barrier_reseter::default_barrier_reseter(BOOST_THREAD_RV_REF (default_barrier_reseter)other)
```

Границы Ctags · строки 50–53

```
52 Пустое тело функции.
```

<a id="sym-1756641"></a>

## boost::thread_detail::default_barrier_reseter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 55 · function

```
unsigned int boost::thread_detail::default_barrier_reseter::operator ()()
```

AST · строки 55–58

```
57 Возвращает size_
```

<a id="sym-1756642"></a>

## boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 66 · function

```
boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter(unsigned int size,BOOST_THREAD_RV_REF (F)funct)
```

AST · строки 66–68

```
67 Инициализирует — : size_(size), fct_(boost::move(funct))
68 Пустое тело функции.
```

<a id="sym-1756643"></a>

## boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 70 · function

```
boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter(unsigned int size,F & funct)
```

AST · строки 70–72

```
71 Инициализирует — : size_(size), fct_(funct)
72 Пустое тело функции.
```

<a id="sym-1756644"></a>

## boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 77 · function

```
void_functor_barrier_reseter boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter(void_functor_barrier_reseter const & other)
```

AST · строки 77–80

```
77 Инициализирует — : size_(other.size_), fct_(other.fct_)
79 Пустое тело функции.
```

<a id="sym-1756645"></a>

## boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 81 · function

```
boost::thread_detail::void_functor_barrier_reseter::void_functor_barrier_reseter(BOOST_THREAD_RV_REF (void_functor_barrier_reseter)other)
```

Границы Ctags · строки 81–85

```
84 Пустое тело функции.
```

<a id="sym-1756646"></a>

## boost::thread_detail::void_functor_barrier_reseter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 87 · function

```
unsigned int boost::thread_detail::void_functor_barrier_reseter::operator ()()
```

AST · строки 87–91

```
89 Вызывает fct_()
90 Возвращает size_
```

<a id="sym-1756647"></a>

## boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 97 · function

```
boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter(unsigned int size,void (* funct)())
```

AST · строки 97–100

```
97 Инициализирует — : size_(size), fct_(funct)
99 Пустое тело функции.
```

<a id="sym-1756648"></a>

## boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 104 · function

```
void_fct_ptr_barrier_reseter boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter(void_fct_ptr_barrier_reseter const & other)
```

AST · строки 104–107

```
104 Инициализирует — : size_(other.size_), fct_(other.fct_)
106 Пустое тело функции.
```

<a id="sym-1756649"></a>

## boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 108 · function

```
boost::thread_detail::void_fct_ptr_barrier_reseter::void_fct_ptr_barrier_reseter(BOOST_THREAD_RV_REF (void_fct_ptr_barrier_reseter)other)
```

Границы Ctags · строки 108–111

```
110 Пустое тело функции.
```

<a id="sym-1756650"></a>

## boost::thread_detail::void_fct_ptr_barrier_reseter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 112 · function

```
unsigned int boost::thread_detail::void_fct_ptr_barrier_reseter::operator ()()
```

AST · строки 112–116

```
114 Вызывает fct_()
115 Возвращает size_
```

<a id="sym-1756651"></a>

## boost::barrier::check_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 125 · function

```
unsigned int boost::barrier::check_counter(unsigned int count)
```

AST · строки 125–130

```
127 Если (count == 0)
127   Вызывает boost::throw_exception( thread_exception(system::errc::invalid_argument, "barrier constructor: count cannot be zero."))
129 Возвращает count
```

<a id="sym-1756652"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 138 · function

```
barrier boost::barrier::barrier(unsigned int count)
```

AST · строки 138–141

```
138 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(BOOST_THREAD_MAKE_RV_REF(thread_detail::default_barrier_reseter(count)))
140 Пустое тело функции.
```

<a id="sym-1756653"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 144 · function

```
boost::barrier::barrier(unsigned int count,BOOST_THREAD_RV_REF (F)funct,typename enable_if<typename is_void<typename result_of<F ()>::type>::type,dummy * >::type=0)
```

AST · строки 144–157

```
151 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(BOOST_THREAD_MAKE_RV_REF(thread_detail::void_functor_barrier_reseter(count, boost::move(funct))) )
156 Пустое тело функции.
```

<a id="sym-1756654"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 159 · function

```
boost::barrier::barrier(unsigned int count,F & funct,typename enable_if<typename is_void<typename result_of<F ()>::type>::type,dummy * >::type=0)
```

AST · строки 159–172

```
166 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(BOOST_THREAD_MAKE_RV_REF(thread_detail::void_functor_barrier_reseter(count, funct)) )
171 Пустое тело функции.
```

<a id="sym-1756655"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 175 · function

```
boost::barrier::barrier(unsigned int count,BOOST_THREAD_RV_REF (F)funct,typename enable_if<typename is_same<typename result_of<F ()>::type,unsigned int>::type,dummy * >::type=0)
```

AST · строки 175–186

```
182 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(boost::move(funct))
185 Пустое тело функции.
```

<a id="sym-1756656"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 188 · function

```
boost::barrier::barrier(unsigned int count,F & funct,typename enable_if<typename is_same<typename result_of<F ()>::type,unsigned int>::type,dummy * >::type=0)
```

AST · строки 188–199

```
195 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(funct)
198 Пустое тело функции.
```

<a id="sym-1756657"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 201 · function

```
boost::barrier::barrier(unsigned int count,void (* funct)())
```

AST · строки 201–208

```
201 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(funct ? BOOST_THREAD_MAKE_RV_REF(thread_detail::size_completion_function(BOOST_THREAD_MAKE_RV_REF(thread_detail::void_fct_ptr_barrier_reseter(count, funct)))) : BOOST_THREAD_MAKE_RV_REF(thread_detail::size_completion_function(BOOST_THREAD_MAKE_RV_REF(thread_detail::default_barrier_reseter(count)))) )
207 Пустое тело функции.
```

<a id="sym-1756658"></a>

## boost::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 209 · function

```
boost::barrier::barrier(unsigned int count,unsigned int (* funct)())
```

AST · строки 209–216

```
209 Инициализирует — : m_count(check_counter(count)), m_generation(0), fct_(funct ? BOOST_THREAD_MAKE_RV_REF(thread_detail::size_completion_function(funct)) : BOOST_THREAD_MAKE_RV_REF(thread_detail::size_completion_function(BOOST_THREAD_MAKE_RV_REF(thread_detail::default_barrier_reseter(count)))) )
215 Пустое тело функции.
```

<a id="sym-1756659"></a>

## boost::barrier::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 218 · function

```
bool boost::barrier::wait()
```

AST · строки 218–236

```
220 Объявляет — boost::unique_lock < boost::mutex > lock(m_mutex);
221 Объявляет — unsigned int gen = m_generation;
223 Если (--m_count == 0)
225   Операция — m_generation++
226   Записывает в m_count значение static_cast<unsigned int>(fct_())
227   Вызывает BOOST_ASSERT(m_count != 0)
228   Вызывает lock.unlock()
229   Вызывает m_cond.notify_all()
230   Возвращает true
233 Цикл с условием — while (gen == m_generation)
234   Вызывает m_cond.wait(lock)
235 Возвращает false
```

<a id="sym-1756660"></a>

## boost::barrier::count_down_and_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/barrier.hpp, строка 238 · function

```
void boost::barrier::count_down_and_wait()
```

Передаёт управление wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает wait()
```

<a id="sym-1756661"></a>

## boost::caller_context_t::caller_context_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/caller_context.hpp, строка 28 · function

```
boost::caller_context_t::caller_context_t(const char * filename,unsigned lineno,const char * func)
```

AST · строки 28–31

```
28 Инициализирует — : filename(filename), lineno(lineno), func(func)
30 Пустое тело функции.
```

<a id="sym-1756662"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/caller_context.hpp, строка 37 · function

```
OStream & boost::operator <<(OStream & os,caller_context_t const & ctx)
```

Границы Ctags · строки 37–54

```
39 Ветка препроцессора — #if defined BOOST_THREAD_USES_LOG_THREAD_ID
41   Объявляет — io::ios_flags_saver ifs( os );
42   Операция — os << std::left << std::setw(14) << boost::this_thread::get_id() << " "
46 Объявляет — io::ios_flags_saver ifs(os);
47 Операция — os << std::setw(50) << ctx.filename << "[" << std::setw(4) << std::right << std::dec<< ctx.lineno << "] "
49 Ветка препроцессора — #if defined BOOST_THREAD_USES_LOG_CURRENT_FUNCTION
50   Операция — os << ctx.func << " "
53 Возвращает os
```

<a id="sym-1756663"></a>

## boost::thread_detail::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 28 · function

```
void boost::thread_detail::noop()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1756664"></a>

## boost::completion_latch::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 39 · function

```
completion_function boost::completion_latch::noop()
```

Возвращает результат completion_function с аргументами &thread_detail::noop. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает completion_function(&thread_detail::noop)
```

<a id="sym-1756665"></a>

## boost::completion_latch::around_wait::around_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 51 · function

```
boost::completion_latch::around_wait::around_wait(completion_latch & that,boost::unique_lock<boost::mutex> & lk)
```

AST · строки 51–57

```
52 Инициализирует — : that_(that), lk_(lk)
54 Вызывает that_.leavers_.cond_.wait(lk, detail::counter_is_zero(that_.leavers_))
55 Вызывает that_.waiters_.inc_and_notify_all()
56 Вызывает that_.leavers_.cond_.wait(lk, detail::counter_is_not_zero(that_.leavers_))
```

<a id="sym-1756666"></a>

## boost::completion_latch::around_wait::~around_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 58 · function

```
boost::completion_latch::around_wait::~around_wait()
```

Передаёт управление that_.waiters_.dec_and_notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает that_.waiters_.dec_and_notify_all()
```

<a id="sym-1756667"></a>

## boost::completion_latch::count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 64 · function

```
bool boost::completion_latch::count_down(unique_lock<mutex> & lk)
```

AST · строки 64–79

```
66 Вызывает BOOST_ASSERT(count_ > 0)
67 Если (--count_ == 0)
69   Вызывает waiters_.cond_.wait(lk, detail::counter_is_not_zero(waiters_))
70   Вызывает leavers_.assign_and_notify_all(waiters_)
71   Вызывает count_.cond_.notify_all()
72   Вызывает waiters_.cond_.wait(lk, detail::counter_is_zero(waiters_))
73   Вызывает leavers_.assign_and_notify_all(0)
74   Вызывает lk.unlock()
75   Вызывает funct_()
76   Возвращает true
78 Возвращает false
```

<a id="sym-1756668"></a>

## boost::completion_latch::completion_latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 85 · function

```
completion_latch boost::completion_latch::completion_latch(std::size_t count)
```

AST · строки 85–88

```
85 Инициализирует — : count_(count), funct_(noop()), waiters_(0), leavers_(0)
87 Пустое тело функции.
```

<a id="sym-1756669"></a>

## boost::completion_latch::completion_latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 92 · function

```
boost::completion_latch::completion_latch(std::size_t count,BOOST_THREAD_RV_REF (F)funct)
```

AST · строки 92–98

```
92 Инициализирует — : count_(count), funct_(boost::move(funct)), waiters_(0), leavers_(0)
97 Пустое тело функции.
```

<a id="sym-1756670"></a>

## boost::completion_latch::completion_latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 99 · function

```
boost::completion_latch::completion_latch(std::size_t count,void (* funct)())
```

AST · строки 99–102

```
99 Инициализирует — : count_(count), funct_(funct), waiters_(0), leavers_(0)
101 Пустое тело функции.
```

<a id="sym-1756671"></a>

## boost::completion_latch::~completion_latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 105 · function

```
boost::completion_latch::~completion_latch()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1756672"></a>

## boost::completion_latch::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 110 · function

```
void boost::completion_latch::wait()
```

AST · строки 110–115

```
112 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
113 Объявляет — around_wait aw(*this, lk);
114 Вызывает count_.cond_.wait(lk, detail::counter_is_zero(count_))
```

<a id="sym-1756673"></a>

## boost::completion_latch::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 118 · function

```
bool boost::completion_latch::try_wait()
```

AST · строки 118–123

```
120 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
121 Объявляет — around_wait aw(*this, lk);
122 Возвращает (count_ == 0)
```

<a id="sym-1756674"></a>

## boost::completion_latch::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 128 · function

```
cv_status boost::completion_latch::wait_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 128–135

```
130 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
131 Объявляет — around_wait aw(*this, lk);
132 Возвращает count_.cond_.wait_for(lk, rel_time, detail::counter_is_zero(count_)) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1756675"></a>

## boost::completion_latch::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 140 · function

```
cv_status boost::completion_latch::wait_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 140–147

```
142 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
143 Объявляет — around_wait aw(*this, lk);
144 Возвращает count_.cond_.wait_until(lk, abs_time, detail::counter_is_zero(count_)) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1756676"></a>

## boost::completion_latch::count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 151 · function

```
void boost::completion_latch::count_down()
```

AST · строки 151–155

```
153 Объявляет — unique_lock<mutex> lk(mutex_);
154 Вызывает count_down(lk)
```

<a id="sym-1756677"></a>

## boost::completion_latch::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 156 · function

```
void boost::completion_latch::signal()
```

Передаёт управление count_down без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает count_down()
```

<a id="sym-1756678"></a>

## boost::completion_latch::count_down_and_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 164 · function

```
void boost::completion_latch::count_down_and_wait()
```

AST · строки 164–173

```
166 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
167 Если (count_down(lk))
169   Завершает вызов без значения
171 Объявляет — around_wait aw(*this, lk);
172 Вызывает count_.cond_.wait(lk, detail::counter_is_zero(count_))
```

<a id="sym-1756679"></a>

## boost::completion_latch::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 174 · function

```
void boost::completion_latch::sync()
```

Передаёт управление count_down_and_wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает count_down_and_wait()
```

<a id="sym-1756680"></a>

## boost::completion_latch::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 181 · function

```
void boost::completion_latch::reset(std::size_t count)
```

AST · строки 181–186

```
183 Объявляет — boost::lock_guard<boost::mutex> lk(mutex_);
185 Записывает в count_ значение count
```

<a id="sym-1756681"></a>

## boost::completion_latch::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 197 · function

```
completion_function boost::completion_latch::then(BOOST_THREAD_RV_REF (F)funct)
```

AST · строки 197–203

```
199 Объявляет — boost::lock_guard<boost::mutex> lk(mutex_);
200 Объявляет — completion_function tmp(funct_);
201 Записывает в funct_ значение boost::move(funct)
202 Возвращает tmp
```

<a id="sym-1756682"></a>

## boost::completion_latch::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/completion_latch.hpp, строка 205 · function

```
completion_function boost::completion_latch::then(void (* funct)())
```

AST · строки 205–211

```
207 Объявляет — boost::lock_guard<boost::mutex> lk(mutex_);
208 Объявляет — completion_function tmp(funct_);
209 Записывает в funct_ значение completion_function(funct)
210 Возвращает tmp
```

<a id="sym-1756683"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::deque_adaptor_copyable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 38 · function

```
boost::concurrent::detail::deque_adaptor_copyable_only::deque_adaptor_copyable_only()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1756684"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 41 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_only::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает queue.empty()
```

<a id="sym-1756685"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 42 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_only::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает queue.full()
```

<a id="sym-1756686"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 43 · function

```
size_type boost::concurrent::detail::deque_adaptor_copyable_only::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает queue.size()
```

<a id="sym-1756687"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 44 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_only::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает queue.closed()
```

<a id="sym-1756688"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 47 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_only::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает queue.close()
```

<a id="sym-1756689"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 49 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_only::push_back(const value_type & x)
```

Передаёт управление queue.push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает queue.push_back(x)
```

<a id="sym-1756690"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 51 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_only::pull_front(value_type & x)
```

Передаёт управление queue.pull_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает queue.pull_front(x)
```

<a id="sym-1756691"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 52 · function

```
value_type boost::concurrent::detail::deque_adaptor_copyable_only::pull_front()
```

Возвращает результат queue.pull_front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает queue.pull_front()
```

<a id="sym-1756692"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 54 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::try_push_back(const value_type & x)
```

Возвращает результат queue.try_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает queue.try_push_back(x)
```

<a id="sym-1756693"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 55 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::try_pull_front(value_type & x)
```

Возвращает результат queue.try_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает queue.try_pull_front(x)
```

<a id="sym-1756694"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 57 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::nonblocking_push_back(const value_type & x)
```

Возвращает результат queue.nonblocking_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает queue.nonblocking_push_back(x)
```

<a id="sym-1756695"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 58 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::nonblocking_pull_front(value_type & x)
```

Возвращает результат queue.nonblocking_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает queue.nonblocking_pull_front(x)
```

<a id="sym-1756696"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 60 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::wait_push_back(const value_type & x)
```

Возвращает результат queue.wait_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает queue.wait_push_back(x)
```

<a id="sym-1756697"></a>

## boost::concurrent::detail::deque_adaptor_copyable_only::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 61 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_only::wait_pull_front(value_type & x)
```

Возвращает результат queue.wait_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает queue.wait_pull_front(x)
```

<a id="sym-1756698"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::deque_adaptor_movable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 75 · function

```
boost::concurrent::detail::deque_adaptor_movable_only::deque_adaptor_movable_only()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1756699"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 78 · function

```
bool boost::concurrent::detail::deque_adaptor_movable_only::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает queue.empty()
```

<a id="sym-1756700"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 79 · function

```
bool boost::concurrent::detail::deque_adaptor_movable_only::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает queue.full()
```

<a id="sym-1756701"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 80 · function

```
size_type boost::concurrent::detail::deque_adaptor_movable_only::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает queue.size()
```

<a id="sym-1756702"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 81 · function

```
bool boost::concurrent::detail::deque_adaptor_movable_only::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает queue.closed()
```

<a id="sym-1756703"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 84 · function

```
void boost::concurrent::detail::deque_adaptor_movable_only::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает queue.close()
```

<a id="sym-1756704"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 87 · function

```
void boost::concurrent::detail::deque_adaptor_movable_only::pull_front(value_type & x)
```

Передаёт управление queue.pull_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает queue.pull_front(x)
```

<a id="sym-1756705"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 89 · function

```
value_type boost::concurrent::detail::deque_adaptor_movable_only::pull_front()
```

Возвращает результат queue.pull_front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает queue.pull_front()
```

<a id="sym-1756706"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 91 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::try_pull_front(value_type & x)
```

Возвращает результат queue.try_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает queue.try_pull_front(x)
```

<a id="sym-1756707"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 93 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::nonblocking_pull_front(value_type & x)
```

Возвращает результат queue.nonblocking_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает queue.nonblocking_pull_front(x)
```

<a id="sym-1756708"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 95 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::wait_pull_front(value_type & x)
```

Возвращает результат queue.wait_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает queue.wait_pull_front(x)
```

<a id="sym-1756709"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 97 · function

```
void boost::concurrent::detail::deque_adaptor_movable_only::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 97–97

```
97 Вызывает queue.push_back(boost::move(x))
```

<a id="sym-1756710"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 98 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 98–98

```
98 Возвращает queue.try_push_back(boost::move(x))
```

<a id="sym-1756711"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 99 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 99–99

```
99 Возвращает queue.nonblocking_push_back(boost::move(x))
```

<a id="sym-1756712"></a>

## boost::concurrent::detail::deque_adaptor_movable_only::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 100 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_movable_only::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 100–100

```
100 Возвращает queue.wait_push_back(boost::move(x))
```

<a id="sym-1756713"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::deque_adaptor_copyable_and_movable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 114 · function

```
boost::concurrent::detail::deque_adaptor_copyable_and_movable::deque_adaptor_copyable_and_movable()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1756714"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 117 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_and_movable::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает queue.empty()
```

<a id="sym-1756715"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 118 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_and_movable::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает queue.full()
```

<a id="sym-1756716"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 119 · function

```
size_type boost::concurrent::detail::deque_adaptor_copyable_and_movable::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает queue.size()
```

<a id="sym-1756717"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 120 · function

```
bool boost::concurrent::detail::deque_adaptor_copyable_and_movable::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает queue.closed()
```

<a id="sym-1756718"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 123 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_and_movable::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает queue.close()
```

<a id="sym-1756719"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 126 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_and_movable::push_back(const value_type & x)
```

Передаёт управление queue.push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает queue.push_back(x)
```

<a id="sym-1756720"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 128 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_and_movable::pull_front(value_type & x)
```

Передаёт управление queue.pull_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает queue.pull_front(x)
```

<a id="sym-1756721"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 130 · function

```
value_type boost::concurrent::detail::deque_adaptor_copyable_and_movable::pull_front()
```

Возвращает результат queue.pull_front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает queue.pull_front()
```

<a id="sym-1756722"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 132 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_push_back(const value_type & x)
```

Возвращает результат queue.try_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает queue.try_push_back(x)
```

<a id="sym-1756723"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 133 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_pull_front(value_type & x)
```

Возвращает результат queue.try_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает queue.try_pull_front(x)
```

<a id="sym-1756724"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 135 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_push_back(const value_type & x)
```

Возвращает результат queue.nonblocking_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает queue.nonblocking_push_back(x)
```

<a id="sym-1756725"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 136 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_pull_front(value_type & x)
```

Возвращает результат queue.nonblocking_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает queue.nonblocking_pull_front(x)
```

<a id="sym-1756726"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 138 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_push_back(const value_type & x)
```

Возвращает результат queue.wait_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает queue.wait_push_back(x)
```

<a id="sym-1756727"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 139 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_pull_front(value_type & x)
```

Возвращает результат queue.wait_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает queue.wait_pull_front(x)
```

<a id="sym-1756728"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 141 · function

```
void boost::concurrent::detail::deque_adaptor_copyable_and_movable::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 141–141

```
141 Вызывает queue.push_back(boost::move(x))
```

<a id="sym-1756729"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 142 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 142–142

```
142 Возвращает queue.try_push_back(boost::move(x))
```

<a id="sym-1756730"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 143 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 143–143

```
143 Возвращает queue.nonblocking_push_back(boost::move(x))
```

<a id="sym-1756731"></a>

## boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 144 · function

```
queue_op_status boost::concurrent::detail::deque_adaptor_copyable_and_movable::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 144–144

```
144 Возвращает queue.wait_push_back(boost::move(x))
```

<a id="sym-1756732"></a>

## boost::concurrent::deque_adaptor::~deque_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_adaptor.hpp, строка 200 · function

```
boost::concurrent::deque_adaptor::~deque_adaptor()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1756733"></a>

## boost::concurrent::detail::deque_base_copyable_only::~deque_base_copyable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 38 · function

```
boost::concurrent::detail::deque_base_copyable_only::~deque_base_copyable_only()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1756734"></a>

## boost::concurrent::detail::deque_base_copyable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 41 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_only::empty() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756735"></a>

## boost::concurrent::detail::deque_base_copyable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 42 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_only::full() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756736"></a>

## boost::concurrent::detail::deque_base_copyable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 43 · prototype

```
size_type boost::concurrent::detail::deque_base_copyable_only::size() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756737"></a>

## boost::concurrent::detail::deque_base_copyable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 44 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_only::closed() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756738"></a>

## boost::concurrent::detail::deque_base_copyable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 47 · prototype

```
void boost::concurrent::detail::deque_base_copyable_only::close()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756739"></a>

## boost::concurrent::detail::deque_base_copyable_only::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 49 · prototype

```
void boost::concurrent::detail::deque_base_copyable_only::push_back(const value_type & x)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756740"></a>

## boost::concurrent::detail::deque_base_copyable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 51 · prototype

```
void boost::concurrent::detail::deque_base_copyable_only::pull_front(value_type &)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756741"></a>

## boost::concurrent::detail::deque_base_copyable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 52 · prototype

```
value_type boost::concurrent::detail::deque_base_copyable_only::pull_front()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756742"></a>

## boost::concurrent::detail::deque_base_copyable_only::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 54 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::try_push_back(const value_type & x)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756743"></a>

## boost::concurrent::detail::deque_base_copyable_only::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 55 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::try_pull_front(value_type &)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756744"></a>

## boost::concurrent::detail::deque_base_copyable_only::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 57 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::nonblocking_push_back(const value_type & x)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756745"></a>

## boost::concurrent::detail::deque_base_copyable_only::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 58 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::nonblocking_pull_front(value_type &)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756746"></a>

## boost::concurrent::detail::deque_base_copyable_only::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 60 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::wait_push_back(const value_type & x)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756747"></a>

## boost::concurrent::detail::deque_base_copyable_only::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 61 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_only::wait_pull_front(value_type & elem)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756748"></a>

## boost::concurrent::detail::deque_base_movable_only::~deque_base_movable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 72 · function

```
boost::concurrent::detail::deque_base_movable_only::~deque_base_movable_only()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1756749"></a>

## boost::concurrent::detail::deque_base_movable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 75 · prototype

```
bool boost::concurrent::detail::deque_base_movable_only::empty() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756750"></a>

## boost::concurrent::detail::deque_base_movable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 76 · prototype

```
bool boost::concurrent::detail::deque_base_movable_only::full() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756751"></a>

## boost::concurrent::detail::deque_base_movable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 77 · prototype

```
size_type boost::concurrent::detail::deque_base_movable_only::size() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756752"></a>

## boost::concurrent::detail::deque_base_movable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 78 · prototype

```
bool boost::concurrent::detail::deque_base_movable_only::closed() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756753"></a>

## boost::concurrent::detail::deque_base_movable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 81 · prototype

```
void boost::concurrent::detail::deque_base_movable_only::close()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756754"></a>

## boost::concurrent::detail::deque_base_movable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 83 · prototype

```
void boost::concurrent::detail::deque_base_movable_only::pull_front(value_type &)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756755"></a>

## boost::concurrent::detail::deque_base_movable_only::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 85 · prototype

```
value_type boost::concurrent::detail::deque_base_movable_only::pull_front()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756756"></a>

## boost::concurrent::detail::deque_base_movable_only::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 87 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::try_pull_front(value_type &)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756757"></a>

## boost::concurrent::detail::deque_base_movable_only::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 89 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::nonblocking_pull_front(value_type &)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756758"></a>

## boost::concurrent::detail::deque_base_movable_only::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 91 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::wait_pull_front(value_type & elem)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756759"></a>

## boost::concurrent::detail::deque_base_movable_only::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 93 · prototype

```
void boost::concurrent::detail::deque_base_movable_only::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756760"></a>

## boost::concurrent::detail::deque_base_movable_only::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 94 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756761"></a>

## boost::concurrent::detail::deque_base_movable_only::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 95 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756762"></a>

## boost::concurrent::detail::deque_base_movable_only::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 96 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_movable_only::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756763"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::~deque_base_copyable_and_movable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 107 · function

```
boost::concurrent::detail::deque_base_copyable_and_movable::~deque_base_copyable_and_movable()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1756764"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 111 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_and_movable::empty() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756765"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 112 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_and_movable::full() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756766"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 113 · prototype

```
size_type boost::concurrent::detail::deque_base_copyable_and_movable::size() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756767"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 114 · prototype

```
bool boost::concurrent::detail::deque_base_copyable_and_movable::closed() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756768"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 117 · prototype

```
void boost::concurrent::detail::deque_base_copyable_and_movable::close()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756769"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 119 · prototype

```
void boost::concurrent::detail::deque_base_copyable_and_movable::push_back(const value_type & x)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756770"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 121 · prototype

```
void boost::concurrent::detail::deque_base_copyable_and_movable::pull_front(value_type &)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756771"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 123 · prototype

```
value_type boost::concurrent::detail::deque_base_copyable_and_movable::pull_front()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756772"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 125 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::try_push_back(const value_type & x)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756773"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::try_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 126 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::try_pull_front(value_type &)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756774"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 128 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_push_back(const value_type & x)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756775"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 129 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_pull_front(value_type &)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756776"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 131 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::wait_push_back(const value_type & x)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756777"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::wait_pull_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 132 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::wait_pull_front(value_type & elem)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756778"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 134 · prototype

```
void boost::concurrent::detail::deque_base_copyable_and_movable::push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756779"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::try_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 135 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::try_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756780"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 136 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::nonblocking_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756781"></a>

## boost::concurrent::detail::deque_base_copyable_and_movable::wait_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 137 · prototype

```
queue_op_status boost::concurrent::detail::deque_base_copyable_and_movable::wait_push_back(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756782"></a>

## boost::concurrent::deque_base::~deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_base.hpp, строка 192 · function

```
boost::concurrent::deque_base::~deque_base()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1756783"></a>

## boost::concurrent::deque_back_view::deque_back_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 35 · function

```
boost::concurrent::deque_back_view::deque_back_view(Queue & q)
```

AST · строки 35–35

```
35 Инициализирует — : queue(&q)
35 Пустое тело функции.
```

<a id="sym-1756784"></a>

## boost::concurrent::deque_back_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 38 · function

```
bool boost::concurrent::deque_back_view::empty() const
```

Возвращает результат queue->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает queue->empty()
```

<a id="sym-1756785"></a>

## boost::concurrent::deque_back_view::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 39 · function

```
bool boost::concurrent::deque_back_view::full() const
```

Возвращает результат queue->full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает queue->full()
```

<a id="sym-1756786"></a>

## boost::concurrent::deque_back_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 40 · function

```
size_type boost::concurrent::deque_back_view::size() const
```

Возвращает результат queue->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает queue->size()
```

<a id="sym-1756787"></a>

## boost::concurrent::deque_back_view::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 41 · function

```
bool boost::concurrent::deque_back_view::closed() const
```

Возвращает результат queue->closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает queue->closed()
```

<a id="sym-1756788"></a>

## boost::concurrent::deque_back_view::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 44 · function

```
void boost::concurrent::deque_back_view::close()
```

Передаёт управление queue->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает queue->close()
```

<a id="sym-1756789"></a>

## boost::concurrent::deque_back_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 46 · function

```
void boost::concurrent::deque_back_view::push(const value_type & x)
```

Передаёт управление queue->push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает queue->push_back(x)
```

<a id="sym-1756790"></a>

## boost::concurrent::deque_back_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 48 · function

```
void boost::concurrent::deque_back_view::pull(value_type & x)
```

Передаёт управление queue->pull_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает queue->pull_back(x)
```

<a id="sym-1756791"></a>

## boost::concurrent::deque_back_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 50 · function

```
value_type boost::concurrent::deque_back_view::pull()
```

Возвращает результат queue->pull_back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает queue->pull_back()
```

<a id="sym-1756792"></a>

## boost::concurrent::deque_back_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 52 · function

```
queue_op_status boost::concurrent::deque_back_view::try_push(const value_type & x)
```

Возвращает результат queue->try_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает queue->try_push_back(x)
```

<a id="sym-1756793"></a>

## boost::concurrent::deque_back_view::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 54 · function

```
queue_op_status boost::concurrent::deque_back_view::try_pull(value_type & x)
```

Возвращает результат queue->try_pull_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает queue->try_pull_back(x)
```

<a id="sym-1756794"></a>

## boost::concurrent::deque_back_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 56 · function

```
queue_op_status boost::concurrent::deque_back_view::nonblocking_push(const value_type & x)
```

Возвращает результат queue->nonblocking_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает queue->nonblocking_push_back(x)
```

<a id="sym-1756795"></a>

## boost::concurrent::deque_back_view::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 58 · function

```
queue_op_status boost::concurrent::deque_back_view::nonblocking_pull(value_type & x)
```

Возвращает результат queue->nonblocking_pull_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает queue->nonblocking_pull_back(x)
```

<a id="sym-1756796"></a>

## boost::concurrent::deque_back_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 60 · function

```
queue_op_status boost::concurrent::deque_back_view::wait_push(const value_type & x)
```

Возвращает результат queue->wait_push_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает queue->wait_push_back(x)
```

<a id="sym-1756797"></a>

## boost::concurrent::deque_back_view::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 61 · function

```
queue_op_status boost::concurrent::deque_back_view::wait_pull(value_type & x)
```

Возвращает результат queue->wait_pull_back с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает queue->wait_pull_back(x)
```

<a id="sym-1756798"></a>

## boost::concurrent::deque_back_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 63 · function

```
void boost::concurrent::deque_back_view::push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 63–63

```
63 Вызывает queue->push_back(boost::move(x))
```

<a id="sym-1756799"></a>

## boost::concurrent::deque_back_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 64 · function

```
queue_op_status boost::concurrent::deque_back_view::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 64–64

```
64 Возвращает queue->try_push_back(boost::move(x))
```

<a id="sym-1756800"></a>

## boost::concurrent::deque_back_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 65 · function

```
queue_op_status boost::concurrent::deque_back_view::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 65–65

```
65 Возвращает queue->nonblocking_push_back(boost::move(x))
```

<a id="sym-1756801"></a>

## boost::concurrent::deque_back_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 66 · function

```
queue_op_status boost::concurrent::deque_back_view::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 66–66

```
66 Возвращает queue->wait_push_back(boost::move(x))
```

<a id="sym-1756802"></a>

## boost::concurrent::deque_front_view::deque_front_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 78 · function

```
boost::concurrent::deque_front_view::deque_front_view(Queue & q)
```

AST · строки 78–78

```
78 Инициализирует — : queue(&q)
78 Пустое тело функции.
```

<a id="sym-1756803"></a>

## boost::concurrent::deque_front_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 81 · function

```
bool boost::concurrent::deque_front_view::empty() const
```

Возвращает результат queue->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает queue->empty()
```

<a id="sym-1756804"></a>

## boost::concurrent::deque_front_view::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 82 · function

```
bool boost::concurrent::deque_front_view::full() const
```

Возвращает результат queue->full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает queue->full()
```

<a id="sym-1756805"></a>

## boost::concurrent::deque_front_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 83 · function

```
size_type boost::concurrent::deque_front_view::size() const
```

Возвращает результат queue->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает queue->size()
```

<a id="sym-1756806"></a>

## boost::concurrent::deque_front_view::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 84 · function

```
bool boost::concurrent::deque_front_view::closed() const
```

Возвращает результат queue->closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает queue->closed()
```

<a id="sym-1756807"></a>

## boost::concurrent::deque_front_view::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 87 · function

```
void boost::concurrent::deque_front_view::close()
```

Передаёт управление queue->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает queue->close()
```

<a id="sym-1756808"></a>

## boost::concurrent::deque_front_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 89 · function

```
void boost::concurrent::deque_front_view::push(const value_type & x)
```

Передаёт управление queue->push_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает queue->push_front(x)
```

<a id="sym-1756809"></a>

## boost::concurrent::deque_front_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 91 · function

```
void boost::concurrent::deque_front_view::pull(value_type & x)
```

Передаёт управление queue->pull_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает queue->pull_front(x)
```

<a id="sym-1756810"></a>

## boost::concurrent::deque_front_view::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 93 · function

```
value_type boost::concurrent::deque_front_view::pull()
```

Возвращает результат queue->pull_front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает queue->pull_front()
```

<a id="sym-1756811"></a>

## boost::concurrent::deque_front_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 95 · function

```
queue_op_status boost::concurrent::deque_front_view::try_push(const value_type & x)
```

Возвращает результат queue->try_push_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает queue->try_push_front(x)
```

<a id="sym-1756812"></a>

## boost::concurrent::deque_front_view::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 97 · function

```
queue_op_status boost::concurrent::deque_front_view::try_pull(value_type & x)
```

Возвращает результат queue->try_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает queue->try_pull_front(x)
```

<a id="sym-1756813"></a>

## boost::concurrent::deque_front_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 99 · function

```
queue_op_status boost::concurrent::deque_front_view::nonblocking_push(const value_type & x)
```

Возвращает результат queue->nonblocking_push_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает queue->nonblocking_push_front(x)
```

<a id="sym-1756814"></a>

## boost::concurrent::deque_front_view::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 101 · function

```
queue_op_status boost::concurrent::deque_front_view::nonblocking_pull(value_type & x)
```

Возвращает результат queue->nonblocking_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает queue->nonblocking_pull_front(x)
```

<a id="sym-1756815"></a>

## boost::concurrent::deque_front_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 103 · function

```
queue_op_status boost::concurrent::deque_front_view::wait_push(const value_type & x)
```

Возвращает результат queue->wait_push_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает queue->wait_push_front(x)
```

<a id="sym-1756816"></a>

## boost::concurrent::deque_front_view::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 104 · function

```
queue_op_status boost::concurrent::deque_front_view::wait_pull(value_type & x)
```

Возвращает результат queue->wait_pull_front с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает queue->wait_pull_front(x)
```

<a id="sym-1756817"></a>

## boost::concurrent::deque_front_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 105 · function

```
void boost::concurrent::deque_front_view::push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 105–105

```
105 Вызывает queue->push_front(forward<value_type>(x))
```

<a id="sym-1756818"></a>

## boost::concurrent::deque_front_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 106 · function

```
queue_op_status boost::concurrent::deque_front_view::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 106–106

```
106 Возвращает queue->try_push_front(forward<value_type>(x))
```

<a id="sym-1756819"></a>

## boost::concurrent::deque_front_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 107 · function

```
queue_op_status boost::concurrent::deque_front_view::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 107–107

```
107 Возвращает queue->nonblocking_push_front(forward<value_type>(x))
```

<a id="sym-1756820"></a>

## boost::concurrent::deque_front_view::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 108 · function

```
queue_op_status boost::concurrent::deque_front_view::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 108–108

```
108 Возвращает queue->wait_push_front(forward<value_type>(x))
```

<a id="sym-1756821"></a>

## boost::concurrent::deque_back::deque_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 125 · function

```
boost::concurrent::deque_back::deque_back(deque_base<T> & q)
```

AST · строки 125–125

```
125 Инициализирует — : base_type(q)
125 Пустое тело функции.
```

<a id="sym-1756822"></a>

## boost::concurrent::deque_front::deque_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/deque_views.hpp, строка 131 · function

```
boost::concurrent::deque_front::deque_front(deque_base<T> & q)
```

AST · строки 131–131

```
131 Инициализирует — : base_type(q)
131 Пустое тело функции.
```

<a id="sym-1756823"></a>

## boost::concurrent::detail::sync_deque_base::sync_deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 45 · prototype

```
sync_deque_base boost::concurrent::detail::sync_deque_base::sync_deque_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1756824"></a>

## boost::concurrent::detail::sync_deque_base::~sync_deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 48 · prototype

```
boost::concurrent::detail::sync_deque_base::~sync_deque_base()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756844)

Комментарий исходника

```
template <typename Range>
inline explicit sync_deque(Range range);
```

<a id="sym-1756825"></a>

## boost::concurrent::detail::sync_deque_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 51 · prototype

```
bool boost::concurrent::detail::sync_deque_base::empty() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756849)

Комментарий исходника

```
Observers
```

<a id="sym-1756826"></a>

## boost::concurrent::detail::sync_deque_base::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 52 · prototype

```
bool boost::concurrent::detail::sync_deque_base::full() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756850)

<a id="sym-1756827"></a>

## boost::concurrent::detail::sync_deque_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 53 · prototype

```
size_type boost::concurrent::detail::sync_deque_base::size() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756851)

<a id="sym-1756828"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 54 · prototype

```
bool boost::concurrent::detail::sync_deque_base::closed() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756846)

<a id="sym-1756829"></a>

## boost::concurrent::detail::sync_deque_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 57 · prototype

```
void boost::concurrent::detail::sync_deque_base::close()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756845)

Комментарий исходника

```
Modifiers
```

<a id="sym-1756830"></a>

## boost::concurrent::detail::sync_deque_base::underlying_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 59 · function

```
underlying_queue_type boost::concurrent::detail::sync_deque_base::underlying_queue()
```

AST · строки 59–62

```
60 Объявляет — lock_guard<mutex> lk(mtx_);
61 Возвращает boost::move(data_)
```

<a id="sym-1756831"></a>

## boost::concurrent::detail::sync_deque_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 70 · function

```
bool boost::concurrent::detail::sync_deque_base::empty(unique_lock<mutex> &) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает data_.empty()
```

<a id="sym-1756832"></a>

## boost::concurrent::detail::sync_deque_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 74 · function

```
bool boost::concurrent::detail::sync_deque_base::empty(lock_guard<mutex> &) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает data_.empty()
```

<a id="sym-1756833"></a>

## boost::concurrent::detail::sync_deque_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 79 · function

```
size_type boost::concurrent::detail::sync_deque_base::size(lock_guard<mutex> &) const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает data_.size()
```

<a id="sym-1756834"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 83 · prototype

```
bool boost::concurrent::detail::sync_deque_base::closed(unique_lock<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756847)

<a id="sym-1756835"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 84 · prototype

```
bool boost::concurrent::detail::sync_deque_base::closed(lock_guard<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756848)

<a id="sym-1756836"></a>

## boost::concurrent::detail::sync_deque_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 86 · prototype

```
void boost::concurrent::detail::sync_deque_base::throw_if_closed(unique_lock<mutex> &)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756852)

<a id="sym-1756837"></a>

## boost::concurrent::detail::sync_deque_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 87 · prototype

```
void boost::concurrent::detail::sync_deque_base::throw_if_closed(lock_guard<mutex> &)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756853)

<a id="sym-1756838"></a>

## boost::concurrent::detail::sync_deque_base::not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 89 · prototype

```
bool boost::concurrent::detail::sync_deque_base::not_empty_or_closed(unique_lock<mutex> &) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756854)

<a id="sym-1756839"></a>

## boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 91 · prototype

```
bool boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed(unique_lock<mutex> & lk)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756855)

<a id="sym-1756840"></a>

## boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 93 · prototype

```
queue_op_status boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed_until(unique_lock<mutex> & lk,chrono::time_point<WClock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756856)

<a id="sym-1756841"></a>

## boost::concurrent::detail::sync_deque_base::notify_elem_added

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 95 · function

```
void boost::concurrent::detail::sync_deque_base::notify_elem_added(unique_lock<mutex> &)
```

Передаёт управление cond_.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает cond_.notify_all()
```

<a id="sym-1756842"></a>

## boost::concurrent::detail::sync_deque_base::notify_elem_added

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 99 · function

```
void boost::concurrent::detail::sync_deque_base::notify_elem_added(lock_guard<mutex> &)
```

Передаёт управление cond_.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает cond_.notify_all()
```

<a id="sym-1756843"></a>

## boost::concurrent::detail::sync_deque_base::sync_deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 107 · function

```
boost::concurrent::detail::sync_deque_base::sync_deque_base()
```

AST · строки 107–111

```
107 Инициализирует — : data_(), closed_(false)
110 Вызывает BOOST_ASSERT(data_.empty())
```

<a id="sym-1756844"></a>

## boost::concurrent::detail::sync_deque_base::~sync_deque_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 114 · function

```
boost::concurrent::detail::sync_deque_base::~sync_deque_base()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1756845"></a>

## boost::concurrent::detail::sync_deque_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 119 · function

```
void boost::concurrent::detail::sync_deque_base::close()
```

AST · строки 119–126

```
122 Объявляет — lock_guard<mutex> lk(mtx_);
123 Записывает в closed_ значение true
125 Вызывает cond_.notify_all()
```

<a id="sym-1756846"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 129 · function

```
bool boost::concurrent::detail::sync_deque_base::closed() const
```

AST · строки 129–133

```
131 Объявляет — lock_guard<mutex> lk(mtx_);
132 Возвращает closed(lk)
```

<a id="sym-1756847"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 135 · function

```
bool boost::concurrent::detail::sync_deque_base::closed(unique_lock<mutex> &) const
```

AST · строки 135–138

```
137 Возвращает closed_
```

<a id="sym-1756848"></a>

## boost::concurrent::detail::sync_deque_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 140 · function

```
bool boost::concurrent::detail::sync_deque_base::closed(lock_guard<mutex> &) const
```

AST · строки 140–143

```
142 Возвращает closed_
```

<a id="sym-1756849"></a>

## boost::concurrent::detail::sync_deque_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 146 · function

```
bool boost::concurrent::detail::sync_deque_base::empty() const
```

AST · строки 146–150

```
148 Объявляет — lock_guard<mutex> lk(mtx_);
149 Возвращает empty(lk)
```

<a id="sym-1756850"></a>

## boost::concurrent::detail::sync_deque_base::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 152 · function

```
bool boost::concurrent::detail::sync_deque_base::full() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-1756851"></a>

## boost::concurrent::detail::sync_deque_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 158 · function

```
sync_deque_base<ValueType,Queue>::size_type boost::concurrent::detail::sync_deque_base::size() const
```

AST · строки 158–162

```
160 Объявляет — lock_guard<mutex> lk(mtx_);
161 Возвращает size(lk)
```

<a id="sym-1756852"></a>

## boost::concurrent::detail::sync_deque_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 165 · function

```
void boost::concurrent::detail::sync_deque_base::throw_if_closed(unique_lock<mutex> & lk)
```

AST · строки 165–171

```
167 Если (closed(lk))
169   Вызывает BOOST_THROW_EXCEPTION( sync_deque_is_closed() )
```

<a id="sym-1756853"></a>

## boost::concurrent::detail::sync_deque_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 173 · function

```
void boost::concurrent::detail::sync_deque_base::throw_if_closed(lock_guard<mutex> & lk)
```

AST · строки 173–179

```
175 Если (closed(lk))
177   Вызывает BOOST_THROW_EXCEPTION( sync_deque_is_closed() )
```

<a id="sym-1756854"></a>

## boost::concurrent::detail::sync_deque_base::not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 182 · function

```
bool boost::concurrent::detail::sync_deque_base::not_empty_or_closed(unique_lock<mutex> &) const
```

AST · строки 182–185

```
184 Возвращает ! data_.empty() || closed_
```

<a id="sym-1756855"></a>

## boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 188 · function

```
bool boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed(unique_lock<mutex> & lk)
```

AST · строки 188–193

```
190 Вызывает cond_.wait(lk, boost::bind(&sync_deque_base<ValueType, Queue>::not_empty_or_closed, boost::ref(*this), boost::ref(lk)))
191 Если (! empty(lk))
191   Возвращает false
192 Возвращает true
```

<a id="sym-1756856"></a>

## boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_deque_base.hpp, строка 197 · function

```
queue_op_status boost::concurrent::detail::sync_deque_base::wait_until_not_empty_or_closed_until(unique_lock<mutex> & lk,chrono::time_point<WClock,Duration> const & tp)
```

AST · строки 197–203

```
199 Если (! cond_.wait_until(lk, tp, boost::bind(&sync_deque_base<ValueType, Queue>::not_empty_or_closed, boost::ref(*this), boost::ref(lk))))
200   Возвращает queue_op_status::timeout
201 Если (! empty(lk))
201   Возвращает queue_op_status::success
202 Возвращает queue_op_status::closed
```

<a id="sym-1756857"></a>

## boost::concurrent::detail::sync_queue_base::sync_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 45 · prototype

```
sync_queue_base boost::concurrent::detail::sync_queue_base::sync_queue_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1756858"></a>

## boost::concurrent::detail::sync_queue_base::~sync_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 48 · prototype

```
boost::concurrent::detail::sync_queue_base::~sync_queue_base()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756878)

Комментарий исходника

```
template <typename Range>
inline explicit sync_queue(Range range);
```

<a id="sym-1756859"></a>

## boost::concurrent::detail::sync_queue_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 51 · prototype

```
bool boost::concurrent::detail::sync_queue_base::empty() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756883)

Комментарий исходника

```
Observers
```

<a id="sym-1756860"></a>

## boost::concurrent::detail::sync_queue_base::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 52 · prototype

```
bool boost::concurrent::detail::sync_queue_base::full() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756884)

<a id="sym-1756861"></a>

## boost::concurrent::detail::sync_queue_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 53 · prototype

```
size_type boost::concurrent::detail::sync_queue_base::size() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756885)

<a id="sym-1756862"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 54 · prototype

```
bool boost::concurrent::detail::sync_queue_base::closed() const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756880)

<a id="sym-1756863"></a>

## boost::concurrent::detail::sync_queue_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 57 · prototype

```
void boost::concurrent::detail::sync_queue_base::close()
```

[Разбор связанной реализации](symbols-1757.md#sym-1756879)

Комментарий исходника

```
Modifiers
```

<a id="sym-1756864"></a>

## boost::concurrent::detail::sync_queue_base::underlying_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 59 · function

```
underlying_queue_type boost::concurrent::detail::sync_queue_base::underlying_queue()
```

AST · строки 59–62

```
60 Объявляет — lock_guard<mutex> lk(mtx_);
61 Возвращает boost::move(data_)
```

<a id="sym-1756865"></a>

## boost::concurrent::detail::sync_queue_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 70 · function

```
bool boost::concurrent::detail::sync_queue_base::empty(unique_lock<mutex> &) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает data_.empty()
```

<a id="sym-1756866"></a>

## boost::concurrent::detail::sync_queue_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 74 · function

```
bool boost::concurrent::detail::sync_queue_base::empty(lock_guard<mutex> &) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает data_.empty()
```

<a id="sym-1756867"></a>

## boost::concurrent::detail::sync_queue_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 79 · function

```
size_type boost::concurrent::detail::sync_queue_base::size(lock_guard<mutex> &) const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает data_.size()
```

<a id="sym-1756868"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 83 · prototype

```
bool boost::concurrent::detail::sync_queue_base::closed(unique_lock<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756881)

<a id="sym-1756869"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 84 · prototype

```
bool boost::concurrent::detail::sync_queue_base::closed(lock_guard<mutex> & lk) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756882)

<a id="sym-1756870"></a>

## boost::concurrent::detail::sync_queue_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 86 · prototype

```
void boost::concurrent::detail::sync_queue_base::throw_if_closed(unique_lock<mutex> &)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756886)

<a id="sym-1756871"></a>

## boost::concurrent::detail::sync_queue_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 87 · prototype

```
void boost::concurrent::detail::sync_queue_base::throw_if_closed(lock_guard<mutex> &)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756887)

<a id="sym-1756872"></a>

## boost::concurrent::detail::sync_queue_base::not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 89 · prototype

```
bool boost::concurrent::detail::sync_queue_base::not_empty_or_closed(unique_lock<mutex> &) const
```

[Разбор связанной реализации](symbols-1757.md#sym-1756888)

<a id="sym-1756873"></a>

## boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 91 · prototype

```
bool boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed(unique_lock<mutex> & lk)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756889)

<a id="sym-1756874"></a>

## boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 93 · prototype

```
queue_op_status boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed_until(unique_lock<mutex> & lk,chrono::time_point<WClock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1757.md#sym-1756890)

<a id="sym-1756875"></a>

## boost::concurrent::detail::sync_queue_base::notify_elem_added

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 95 · function

```
void boost::concurrent::detail::sync_queue_base::notify_elem_added(unique_lock<mutex> &)
```

Передаёт управление cond_.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает cond_.notify_all()
```

<a id="sym-1756876"></a>

## boost::concurrent::detail::sync_queue_base::notify_elem_added

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 99 · function

```
void boost::concurrent::detail::sync_queue_base::notify_elem_added(lock_guard<mutex> &)
```

Передаёт управление cond_.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает cond_.notify_all()
```

<a id="sym-1756877"></a>

## boost::concurrent::detail::sync_queue_base::sync_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 107 · function

```
boost::concurrent::detail::sync_queue_base::sync_queue_base()
```

AST · строки 107–111

```
107 Инициализирует — : data_(), closed_(false)
110 Вызывает BOOST_ASSERT(data_.empty())
```

<a id="sym-1756878"></a>

## boost::concurrent::detail::sync_queue_base::~sync_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 114 · function

```
boost::concurrent::detail::sync_queue_base::~sync_queue_base()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1756879"></a>

## boost::concurrent::detail::sync_queue_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 119 · function

```
void boost::concurrent::detail::sync_queue_base::close()
```

AST · строки 119–126

```
122 Объявляет — lock_guard<mutex> lk(mtx_);
123 Записывает в closed_ значение true
125 Вызывает cond_.notify_all()
```

<a id="sym-1756880"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 129 · function

```
bool boost::concurrent::detail::sync_queue_base::closed() const
```

AST · строки 129–133

```
131 Объявляет — lock_guard<mutex> lk(mtx_);
132 Возвращает closed(lk)
```

<a id="sym-1756881"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 135 · function

```
bool boost::concurrent::detail::sync_queue_base::closed(unique_lock<mutex> &) const
```

AST · строки 135–138

```
137 Возвращает closed_
```

<a id="sym-1756882"></a>

## boost::concurrent::detail::sync_queue_base::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 140 · function

```
bool boost::concurrent::detail::sync_queue_base::closed(lock_guard<mutex> &) const
```

AST · строки 140–143

```
142 Возвращает closed_
```

<a id="sym-1756883"></a>

## boost::concurrent::detail::sync_queue_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 146 · function

```
bool boost::concurrent::detail::sync_queue_base::empty() const
```

AST · строки 146–150

```
148 Объявляет — lock_guard<mutex> lk(mtx_);
149 Возвращает empty(lk)
```

<a id="sym-1756884"></a>

## boost::concurrent::detail::sync_queue_base::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 152 · function

```
bool boost::concurrent::detail::sync_queue_base::full() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-1756885"></a>

## boost::concurrent::detail::sync_queue_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 158 · function

```
sync_queue_base<ValueType,Queue>::size_type boost::concurrent::detail::sync_queue_base::size() const
```

AST · строки 158–162

```
160 Объявляет — lock_guard<mutex> lk(mtx_);
161 Возвращает size(lk)
```

<a id="sym-1756886"></a>

## boost::concurrent::detail::sync_queue_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 165 · function

```
void boost::concurrent::detail::sync_queue_base::throw_if_closed(unique_lock<mutex> & lk)
```

AST · строки 165–171

```
167 Если (closed(lk))
169   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
```

<a id="sym-1756887"></a>

## boost::concurrent::detail::sync_queue_base::throw_if_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 173 · function

```
void boost::concurrent::detail::sync_queue_base::throw_if_closed(lock_guard<mutex> & lk)
```

AST · строки 173–179

```
175 Если (closed(lk))
177   Вызывает BOOST_THROW_EXCEPTION( sync_queue_is_closed() )
```

<a id="sym-1756888"></a>

## boost::concurrent::detail::sync_queue_base::not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 182 · function

```
bool boost::concurrent::detail::sync_queue_base::not_empty_or_closed(unique_lock<mutex> &) const
```

AST · строки 182–185

```
184 Возвращает ! data_.empty() || closed_
```

<a id="sym-1756889"></a>

## boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 188 · function

```
bool boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed(unique_lock<mutex> & lk)
```

AST · строки 188–193

```
190 Вызывает cond_.wait(lk, boost::bind(&sync_queue_base<ValueType, Queue>::not_empty_or_closed, boost::ref(*this), boost::ref(lk)))
191 Если (! empty(lk))
191   Возвращает false
192 Возвращает true
```

<a id="sym-1756890"></a>

## boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/detail/sync_queue_base.hpp, строка 197 · function

```
queue_op_status boost::concurrent::detail::sync_queue_base::wait_until_not_empty_or_closed_until(unique_lock<mutex> & lk,chrono::time_point<WClock,Duration> const & tp)
```

AST · строки 197–203

```
199 Если (! cond_.wait_until(lk, tp, boost::bind(&sync_queue_base<ValueType, Queue>::not_empty_or_closed, boost::ref(*this), boost::ref(lk))))
200   Возвращает queue_op_status::timeout
201 Если (! empty(lk))
201   Возвращает queue_op_status::success
202 Возвращает queue_op_status::closed
```

<a id="sym-1756891"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::queue_adaptor_copyable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 38 · function

```
boost::concurrent::detail::queue_adaptor_copyable_only::queue_adaptor_copyable_only()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1756892"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 41 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_only::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает queue.empty()
```

<a id="sym-1756893"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 42 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_only::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает queue.full()
```

<a id="sym-1756894"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 43 · function

```
size_type boost::concurrent::detail::queue_adaptor_copyable_only::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает queue.size()
```

<a id="sym-1756895"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 44 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_only::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает queue.closed()
```

<a id="sym-1756896"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 47 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_only::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает queue.close()
```

<a id="sym-1756897"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 49 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_only::push(const value_type & x)
```

Передаёт управление queue.push с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает queue.push(x)
```

<a id="sym-1756898"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 51 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_only::pull(value_type & x)
```

Передаёт управление queue.pull с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает queue.pull(x)
```

<a id="sym-1756899"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 52 · function

```
value_type boost::concurrent::detail::queue_adaptor_copyable_only::pull()
```

Возвращает результат queue.pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает queue.pull()
```

<a id="sym-1756900"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 54 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::try_push(const value_type & x)
```

Возвращает результат queue.try_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает queue.try_push(x)
```

<a id="sym-1756901"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 55 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::try_pull(value_type & x)
```

Возвращает результат queue.try_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает queue.try_pull(x)
```

<a id="sym-1756902"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 57 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::nonblocking_push(const value_type & x)
```

Возвращает результат queue.nonblocking_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает queue.nonblocking_push(x)
```

<a id="sym-1756903"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 58 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::nonblocking_pull(value_type & x)
```

Возвращает результат queue.nonblocking_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает queue.nonblocking_pull(x)
```

<a id="sym-1756904"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 60 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::wait_push(const value_type & x)
```

Возвращает результат queue.wait_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает queue.wait_push(x)
```

<a id="sym-1756905"></a>

## boost::concurrent::detail::queue_adaptor_copyable_only::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 61 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_only::wait_pull(value_type & x)
```

Возвращает результат queue.wait_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает queue.wait_pull(x)
```

<a id="sym-1756906"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::queue_adaptor_movable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 75 · function

```
boost::concurrent::detail::queue_adaptor_movable_only::queue_adaptor_movable_only()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1756907"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 78 · function

```
bool boost::concurrent::detail::queue_adaptor_movable_only::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает queue.empty()
```

<a id="sym-1756908"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 79 · function

```
bool boost::concurrent::detail::queue_adaptor_movable_only::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает queue.full()
```

<a id="sym-1756909"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 80 · function

```
size_type boost::concurrent::detail::queue_adaptor_movable_only::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает queue.size()
```

<a id="sym-1756910"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 81 · function

```
bool boost::concurrent::detail::queue_adaptor_movable_only::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает queue.closed()
```

<a id="sym-1756911"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 84 · function

```
void boost::concurrent::detail::queue_adaptor_movable_only::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает queue.close()
```

<a id="sym-1756912"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 87 · function

```
void boost::concurrent::detail::queue_adaptor_movable_only::pull(value_type & x)
```

Передаёт управление queue.pull с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает queue.pull(x)
```

<a id="sym-1756913"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 89 · function

```
value_type boost::concurrent::detail::queue_adaptor_movable_only::pull()
```

Возвращает результат queue.pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает queue.pull()
```

<a id="sym-1756914"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 91 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::try_pull(value_type & x)
```

Возвращает результат queue.try_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает queue.try_pull(x)
```

<a id="sym-1756915"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 93 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::nonblocking_pull(value_type & x)
```

Возвращает результат queue.nonblocking_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает queue.nonblocking_pull(x)
```

<a id="sym-1756916"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 95 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::wait_pull(value_type & x)
```

Возвращает результат queue.wait_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает queue.wait_pull(x)
```

<a id="sym-1756917"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 97 · function

```
void boost::concurrent::detail::queue_adaptor_movable_only::push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 97–97

```
97 Вызывает queue.push(boost::move(x))
```

<a id="sym-1756918"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 98 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 98–98

```
98 Возвращает queue.try_push(boost::move(x))
```

<a id="sym-1756919"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 99 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 99–99

```
99 Возвращает queue.nonblocking_push(boost::move(x))
```

<a id="sym-1756920"></a>

## boost::concurrent::detail::queue_adaptor_movable_only::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 100 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_movable_only::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 100–100

```
100 Возвращает queue.wait_push(boost::move(x))
```

<a id="sym-1756921"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::queue_adaptor_copyable_and_movable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 114 · function

```
boost::concurrent::detail::queue_adaptor_copyable_and_movable::queue_adaptor_copyable_and_movable()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1756922"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 117 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_and_movable::empty() const
```

Возвращает результат queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает queue.empty()
```

<a id="sym-1756923"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 118 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_and_movable::full() const
```

Возвращает результат queue.full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает queue.full()
```

<a id="sym-1756924"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 119 · function

```
size_type boost::concurrent::detail::queue_adaptor_copyable_and_movable::size() const
```

Возвращает результат queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает queue.size()
```

<a id="sym-1756925"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 120 · function

```
bool boost::concurrent::detail::queue_adaptor_copyable_and_movable::closed() const
```

Возвращает результат queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает queue.closed()
```

<a id="sym-1756926"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 123 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_and_movable::close()
```

Передаёт управление queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает queue.close()
```

<a id="sym-1756927"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 126 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_and_movable::push(const value_type & x)
```

Передаёт управление queue.push с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает queue.push(x)
```

<a id="sym-1756928"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 128 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_and_movable::pull(value_type & x)
```

Передаёт управление queue.pull с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает queue.pull(x)
```

<a id="sym-1756929"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 130 · function

```
value_type boost::concurrent::detail::queue_adaptor_copyable_and_movable::pull()
```

Возвращает результат queue.pull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает queue.pull()
```

<a id="sym-1756930"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 132 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_push(const value_type & x)
```

Возвращает результат queue.try_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает queue.try_push(x)
```

<a id="sym-1756931"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 133 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_pull(value_type & x)
```

Возвращает результат queue.try_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает queue.try_pull(x)
```

<a id="sym-1756932"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 135 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_push(const value_type & x)
```

Возвращает результат queue.nonblocking_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает queue.nonblocking_push(x)
```

<a id="sym-1756933"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 136 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_pull(value_type & x)
```

Возвращает результат queue.nonblocking_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает queue.nonblocking_pull(x)
```

<a id="sym-1756934"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 138 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_push(const value_type & x)
```

Возвращает результат queue.wait_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает queue.wait_push(x)
```

<a id="sym-1756935"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 139 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_pull(value_type & x)
```

Возвращает результат queue.wait_pull с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает queue.wait_pull(x)
```

<a id="sym-1756936"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 141 · function

```
void boost::concurrent::detail::queue_adaptor_copyable_and_movable::push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 141–141

```
141 Вызывает queue.push(boost::move(x))
```

<a id="sym-1756937"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 142 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 142–142

```
142 Возвращает queue.try_push(boost::move(x))
```

<a id="sym-1756938"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 143 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 143–143

```
143 Возвращает queue.nonblocking_push(boost::move(x))
```

<a id="sym-1756939"></a>

## boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 144 · function

```
queue_op_status boost::concurrent::detail::queue_adaptor_copyable_and_movable::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

AST · строки 144–144

```
144 Возвращает queue.wait_push(boost::move(x))
```

<a id="sym-1756940"></a>

## boost::concurrent::queue_adaptor::~queue_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_adaptor.hpp, строка 200 · function

```
boost::concurrent::queue_adaptor::~queue_adaptor()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1756941"></a>

## boost::concurrent::detail::queue_base_copyable_only::~queue_base_copyable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 38 · function

```
boost::concurrent::detail::queue_base_copyable_only::~queue_base_copyable_only()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1756942"></a>

## boost::concurrent::detail::queue_base_copyable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 41 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_only::empty() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756943"></a>

## boost::concurrent::detail::queue_base_copyable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 42 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_only::full() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756944"></a>

## boost::concurrent::detail::queue_base_copyable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 43 · prototype

```
size_type boost::concurrent::detail::queue_base_copyable_only::size() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756945"></a>

## boost::concurrent::detail::queue_base_copyable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 44 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_only::closed() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756946"></a>

## boost::concurrent::detail::queue_base_copyable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 47 · prototype

```
void boost::concurrent::detail::queue_base_copyable_only::close()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756947"></a>

## boost::concurrent::detail::queue_base_copyable_only::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 49 · prototype

```
void boost::concurrent::detail::queue_base_copyable_only::push(const value_type & x)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756948"></a>

## boost::concurrent::detail::queue_base_copyable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 51 · prototype

```
void boost::concurrent::detail::queue_base_copyable_only::pull(value_type &)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756949"></a>

## boost::concurrent::detail::queue_base_copyable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 52 · prototype

```
value_type boost::concurrent::detail::queue_base_copyable_only::pull()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756950"></a>

## boost::concurrent::detail::queue_base_copyable_only::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 54 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::try_push(const value_type & x)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756951"></a>

## boost::concurrent::detail::queue_base_copyable_only::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 55 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::try_pull(value_type &)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756952"></a>

## boost::concurrent::detail::queue_base_copyable_only::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 57 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::nonblocking_push(const value_type & x)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756953"></a>

## boost::concurrent::detail::queue_base_copyable_only::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 58 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::nonblocking_pull(value_type &)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756954"></a>

## boost::concurrent::detail::queue_base_copyable_only::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 60 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::wait_push(const value_type & x)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756955"></a>

## boost::concurrent::detail::queue_base_copyable_only::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 61 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_only::wait_pull(ValueType & elem)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756956"></a>

## boost::concurrent::detail::queue_base_movable_only::~queue_base_movable_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 72 · function

```
boost::concurrent::detail::queue_base_movable_only::~queue_base_movable_only()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1756957"></a>

## boost::concurrent::detail::queue_base_movable_only::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 75 · prototype

```
bool boost::concurrent::detail::queue_base_movable_only::empty() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756958"></a>

## boost::concurrent::detail::queue_base_movable_only::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 76 · prototype

```
bool boost::concurrent::detail::queue_base_movable_only::full() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756959"></a>

## boost::concurrent::detail::queue_base_movable_only::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 77 · prototype

```
size_type boost::concurrent::detail::queue_base_movable_only::size() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756960"></a>

## boost::concurrent::detail::queue_base_movable_only::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 78 · prototype

```
bool boost::concurrent::detail::queue_base_movable_only::closed() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756961"></a>

## boost::concurrent::detail::queue_base_movable_only::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 81 · prototype

```
void boost::concurrent::detail::queue_base_movable_only::close()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756962"></a>

## boost::concurrent::detail::queue_base_movable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 83 · prototype

```
void boost::concurrent::detail::queue_base_movable_only::pull(value_type &)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756963"></a>

## boost::concurrent::detail::queue_base_movable_only::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 85 · prototype

```
value_type boost::concurrent::detail::queue_base_movable_only::pull()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756964"></a>

## boost::concurrent::detail::queue_base_movable_only::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 87 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::try_pull(value_type &)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756965"></a>

## boost::concurrent::detail::queue_base_movable_only::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 89 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::nonblocking_pull(value_type &)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756966"></a>

## boost::concurrent::detail::queue_base_movable_only::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 91 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::wait_pull(value_type & elem)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756967"></a>

## boost::concurrent::detail::queue_base_movable_only::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 93 · prototype

```
void boost::concurrent::detail::queue_base_movable_only::push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756968"></a>

## boost::concurrent::detail::queue_base_movable_only::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 94 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756969"></a>

## boost::concurrent::detail::queue_base_movable_only::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 95 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756970"></a>

## boost::concurrent::detail::queue_base_movable_only::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 96 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_movable_only::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756971"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::~queue_base_copyable_and_movable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 107 · function

```
boost::concurrent::detail::queue_base_copyable_and_movable::~queue_base_copyable_and_movable()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1756972"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 111 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_and_movable::empty() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756973"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 112 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_and_movable::full() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756974"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 113 · prototype

```
size_type boost::concurrent::detail::queue_base_copyable_and_movable::size() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756975"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 114 · prototype

```
bool boost::concurrent::detail::queue_base_copyable_and_movable::closed() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756976"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 117 · prototype

```
void boost::concurrent::detail::queue_base_copyable_and_movable::close()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756977"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 119 · prototype

```
void boost::concurrent::detail::queue_base_copyable_and_movable::push(const value_type & x)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756978"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 121 · prototype

```
void boost::concurrent::detail::queue_base_copyable_and_movable::pull(value_type &)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756979"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 123 · prototype

```
value_type boost::concurrent::detail::queue_base_copyable_and_movable::pull()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756980"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 125 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::try_push(const value_type & x)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756981"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::try_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 126 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::try_pull(value_type &)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756982"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 128 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_push(const value_type & x)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756983"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 129 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_pull(value_type &)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756984"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 131 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::wait_push(const value_type & x)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756985"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::wait_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 132 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::wait_pull(value_type & elem)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756986"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 134 · prototype

```
void boost::concurrent::detail::queue_base_copyable_and_movable::push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756987"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 135 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::try_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756988"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 136 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::nonblocking_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756989"></a>

## boost::concurrent::detail::queue_base_copyable_and_movable::wait_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 137 · prototype

```
queue_op_status boost::concurrent::detail::queue_base_copyable_and_movable::wait_push(BOOST_THREAD_RV_REF (value_type)x)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1756990"></a>

## boost::concurrent::queue_base::~queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_base.hpp, строка 192 · function

```
boost::concurrent::queue_base::~queue_base()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1756991"></a>

## boost::concurrent::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_op_status.hpp, строка 26 · function

```
boost::concurrent::BOOST_SCOPED_ENUM_DECLARE_BEGIN(queue_op_status)
```

Текст тела в диапазоне Ctags · строки 26–27

```
27 Строка реализации — success = 0, empty, full, closed, busy, timeout, not_ready
```

<a id="sym-1756992"></a>

## boost::concurrent::queue_back_view::queue_back_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 35 · function

```
boost::concurrent::queue_back_view::queue_back_view(Queue & q)
```

AST · строки 35–35

```
35 Инициализирует — : queue(&q)
35 Пустое тело функции.
```

<a id="sym-1756993"></a>

## boost::concurrent::queue_back_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 38 · function

```
bool boost::concurrent::queue_back_view::empty() const
```

Возвращает результат queue->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает queue->empty()
```

<a id="sym-1756994"></a>

## boost::concurrent::queue_back_view::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 39 · function

```
bool boost::concurrent::queue_back_view::full() const
```

Возвращает результат queue->full без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает queue->full()
```

<a id="sym-1756995"></a>

## boost::concurrent::queue_back_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 40 · function

```
size_type boost::concurrent::queue_back_view::size() const
```

Возвращает результат queue->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает queue->size()
```

<a id="sym-1756996"></a>

## boost::concurrent::queue_back_view::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 41 · function

```
bool boost::concurrent::queue_back_view::closed() const
```

Возвращает результат queue->closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает queue->closed()
```

<a id="sym-1756997"></a>

## boost::concurrent::queue_back_view::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 44 · function

```
void boost::concurrent::queue_back_view::close()
```

Передаёт управление queue->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает queue->close()
```

<a id="sym-1756998"></a>

## boost::concurrent::queue_back_view::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 46 · function

```
void boost::concurrent::queue_back_view::push(const value_type & x)
```

Передаёт управление queue->push с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает queue->push(x)
```

<a id="sym-1756999"></a>

## boost::concurrent::queue_back_view::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 48 · function

```
queue_op_status boost::concurrent::queue_back_view::try_push(const value_type & x)
```

Возвращает результат queue->try_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает queue->try_push(x)
```

<a id="sym-1757000"></a>

## boost::concurrent::queue_back_view::nonblocking_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/concurrent_queues/queue_views.hpp, строка 50 · function

```
queue_op_status boost::concurrent::queue_back_view::nonblocking_push(const value_type & x)
```

Возвращает результат queue->nonblocking_push с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает queue->nonblocking_push(x)
```

