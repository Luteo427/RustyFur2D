# Записи 1684001–1685000

[По модулям](README.md) · [Предыдущий том](symbols-1684.md) · [Следующий том](symbols-1686.md)

<a id="sym-1684001"></a>

## boost::aux::locking_ptr::locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 84 · function

```
boost::aux::locking_ptr::locking_ptr(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 84–88

```
86 Вызывает m_pElement.swap(that.m_pElement)
87 Записывает в that.m_pLock значение NULL
```

<a id="sym-1684002"></a>

## boost::aux::locking_ptr::~locking_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 91 · function

```
boost::aux::locking_ptr::~locking_ptr()
```

AST · строки 91–95

```
93 Если (m_pLock)
94   Вызывает m_pLock->unlock()
```

<a id="sym-1684003"></a>

## boost::aux::locking_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 98 · function

```
locking_ptr & boost::aux::locking_ptr::operator =(locking_ptr that)
```

Границы Ctags · строки 98–102

```
100 Вызывает this->swap(that)
101 Возвращает *this
```

<a id="sym-1684004"></a>

## boost::aux::locking_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 105 · function

```
element_type * boost::aux::locking_ptr::operator ->() const
```

Возвращает результат m_pElement.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает m_pElement.get()
```

<a id="sym-1684005"></a>

## boost::aux::locking_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 107 · function

```
element_type & boost::aux::locking_ptr::operator *() const
```

Границы Ctags · строки 107–107

```
107 Возвращает *m_pElement
```

<a id="sym-1684006"></a>

## boost::aux::locking_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 110 · function

```
element_type * boost::aux::locking_ptr::get() const
```

Возвращает результат m_pElement.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–110

```
110 Возвращает m_pElement.get()
```

<a id="sym-1684007"></a>

## boost::aux::locking_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 118 · function

```
void boost::aux::locking_ptr::swap(locking_ptr & that)
```

AST · строки 118–124

```
120 Вызывает m_pElement.swap(that.m_pElement)
121 Объявляет — lockable_type* p = m_pLock;
122 Записывает в m_pLock значение that.m_pLock
123 Записывает в that.m_pLock значение p
```

<a id="sym-1684008"></a>

## boost::aux::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 129 · function

```
T * boost::aux::get_pointer(locking_ptr<T,LockableT> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает p.get()
```

<a id="sym-1684009"></a>

## boost::aux::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locking_ptr.hpp, строка 135 · function

```
void boost::aux::swap(locking_ptr<T,LockableT> & left,locking_ptr<T,LockableT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает left.swap(right)
```

<a id="sym-1684010"></a>

## boost::no_lock::no_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 89 · function

```
boost::no_lock::no_lock(MutexT &)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1684011"></a>

## boost::no_lock::no_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 92 · prototype

```
boost::no_lock::no_lock(no_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684012"></a>

## boost::no_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 93 · prototype

```
no_lock & boost::no_lock::operator =(no_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684013"></a>

## boost::aux::is_exclusively_lockable::check_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 108 · prototype

```
true_type boost::aux::is_exclusively_lockable::check_lockable(T *,void (T::*)()=& T::lock,void (T::*)()=& T::unlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684014"></a>

## boost::aux::is_exclusively_lockable::check_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 109 · prototype

```
false_type boost::aux::is_exclusively_lockable::check_lockable(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684015"></a>

## boost::aux::is_shared_lockable::check_shared_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 122 · prototype

```
true_type boost::aux::is_shared_lockable::check_shared_lockable(T *,void (T::*)()=& T::lock_shared,void (T::*)()=& T::unlock_shared)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684016"></a>

## boost::aux::is_shared_lockable::check_shared_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 123 · prototype

```
false_type boost::aux::is_shared_lockable::check_shared_lockable(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684017"></a>

## boost::aux::exclusive_auto_unlocker::exclusive_auto_unlocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 132 · function

```
boost::aux::exclusive_auto_unlocker::exclusive_auto_unlocker(MutexT & m)
```

AST · строки 132–134

```
132 Инициализирует — : m_Mutex(m)
133 Пустое тело функции.
```

<a id="sym-1684018"></a>

## boost::aux::exclusive_auto_unlocker::~exclusive_auto_unlocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 135 · function

```
boost::aux::exclusive_auto_unlocker::~exclusive_auto_unlocker()
```

Передаёт управление m_Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает m_Mutex.unlock()
```

<a id="sym-1684019"></a>

## boost::aux::exclusive_lock_guard::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 153 · prototype

```
m. boost::aux::exclusive_lock_guard::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684020"></a>

## boost::aux::exclusive_lock_guard::~exclusive_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 155 · function

```
boost::aux::exclusive_lock_guard::~exclusive_lock_guard()
```

Передаёт управление m_Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает m_Mutex.unlock()
```

<a id="sym-1684021"></a>

## boost::aux::shared_lock_guard::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 173 · prototype

```
m. boost::aux::shared_lock_guard::lock_shared()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684022"></a>

## boost::aux::shared_lock_guard::~shared_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 175 · function

```
boost::aux::shared_lock_guard::~shared_lock_guard()
```

Передаёт управление m_Mutex.unlock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает m_Mutex.unlock_shared()
```

<a id="sym-1684023"></a>

## boost::aux::multiple_unique_lock2::multiple_unique_lock2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 192 · function

```
boost::aux::multiple_unique_lock2::multiple_unique_lock2(MutexT1 & m1,MutexT2 & m2)
```

Границы Ctags · строки 192–208

```
198 Если (static_cast< void* >(m_p1) < static_cast< void* >(m_p2))
200   Вызывает m_p1->lock()
201   Вызывает m_p2->lock()
203 Иначе
205   Вызывает m_p2->lock()
206   Вызывает m_p1->lock()
```

<a id="sym-1684024"></a>

## boost::aux::multiple_unique_lock2::~multiple_unique_lock2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/locks.hpp, строка 209 · function

```
boost::aux::multiple_unique_lock2::~multiple_unique_lock2()
```

AST · строки 209–213

```
211 Вызывает m_p2->unlock()
212 Вызывает m_p1->unlock()
```

<a id="sym-1684025"></a>

## format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/named_scope_fmt_pp.hpp, строка 18 · function

```
format_named_scope(attribute_name const & name,BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,const & arg))
```

AST · строки 18–28

```
20 Операция — typedef typename boost::log::aux::deduce_char_type< typename parameter::binding< typename boost::log::aux::make_arg_list< BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), ArgT) >::type, keywords::tag::format, void >::type >::type char_type;
27 Возвращает aux::format_named_scope< char_type, phoenix::actor >(name, fallback_to_none(), (BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), arg)))
```

<a id="sym-1684026"></a>

## format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/named_scope_fmt_pp.hpp, строка 42 · function

```
format_named_scope(attribute_keyword<DescriptorT,ActorT> const & keyword,BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,const & arg))
```

AST · строки 42–55

```
44 Операция — static_assert(is_same< typename DescriptorT::value_type, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
47 Операция — typedef typename boost::log::aux::deduce_char_type< typename parameter::binding< typename boost::log::aux::make_arg_list< BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), ArgT) >::type, keywords::tag::format, void >::type >::type char_type;
54 Возвращает aux::format_named_scope< char_type, ActorT >(keyword.get_name(), fallback_to_none(), (BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), arg)))
```

<a id="sym-1684027"></a>

## format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/named_scope_fmt_pp.hpp, строка 69 · function

```
format_named_scope(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_ITERATION (),ArgT,const & arg))
```

AST · строки 69–82

```
71 Операция — static_assert(is_same< T, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
74 Операция — typedef typename boost::log::aux::deduce_char_type< typename parameter::binding< typename boost::log::aux::make_arg_list< BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), ArgT) >::type, keywords::tag::format, void >::type >::type char_type;
81 Возвращает aux::format_named_scope< char_type, ActorT >(placeholder.get_name(), placeholder.get_fallback_policy(), (BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), arg)))
```

<a id="sym-1684028"></a>

## boost::aux::get_root_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/native_typeof.hpp, строка 34 · prototype

```
T boost::aux::get_root_type(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684029"></a>

## _mm_pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/pause.hpp, строка 30 · prototype

```
void _mm_pause(void)
```

[Одноимённые определения макроса](macros.md#macro-2261)

<a id="sym-1684030"></a>

## boost::aux::pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/pause.hpp, строка 46 · function

```
BOOST_FORCEINLINE void boost::aux::pause()
```

Границы Ctags · строки 46–51

```
48 Ветка препроцессора — #if defined(BOOST_LOG_AUX_PAUSE)
49   Операция — BOOST_LOG_AUX_PAUSE
```

<a id="sym-1684031"></a>

## boost::aux::this_process::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/process_id.hpp, строка 44 · prototype

```
BOOST_LOG_API process::id boost::aux::this_process::get_id()
```

Комментарий исходника

```
! The function returns current process identifier
```

<a id="sym-1684032"></a>

## boost::aux::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/process_id.hpp, строка 50 · prototype

```
BOOST_LOG_API std::basic_ostream<CharT,TraitsT> & boost::aux::operator <<(std::basic_ostream<CharT,TraitsT> & strm,process::id const & pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684033"></a>

## boost::aux::lazy_singleton::lazy_singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/singleton.hpp, строка 38 · function

```
boost::aux::lazy_singleton::lazy_singleton()
```

Границы Ctags · строки 38–48

```
43 Вложенное определение — BOOST_LOG_ONCE_BLOCK()
47 Возвращает get_instance()
```

<a id="sym-1684034"></a>

## boost::aux::lazy_singleton::init_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/singleton.hpp, строка 51 · function

```
void boost::aux::lazy_singleton::init_instance()
```

Передаёт управление get_instance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает get_instance()
```

<a id="sym-1684035"></a>

## boost::aux::lazy_singleton::get_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/singleton.hpp, строка 61 · function

```
StorageT & boost::aux::lazy_singleton::get_instance()
```

Границы Ctags · строки 61–65

```
63 Объявляет — static StorageT instance;
64 Возвращает instance
```

<a id="sym-1684036"></a>

## boost::aux::acquire_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 55 · function

```
boost::enable_if_c<log::aux::is_character_type<CharT>::value,filter>::type boost::aux::acquire_filter(const CharT * filter)
```

Возвращает результат boost::log::parse_filter с аргументами filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает boost::log::parse_filter(filter)
```

<a id="sym-1684037"></a>

## boost::aux::acquire_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 61 · function

```
filter boost::aux::acquire_filter(std::basic_string<CharT,TraitsT,AllocatorT> const & filter)
```

Возвращает результат boost::log::parse_filter с аргументами filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает boost::log::parse_filter(filter)
```

<a id="sym-1684038"></a>

## boost::aux::acquire_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 68 · function

```
filter boost::aux::acquire_filter(std::basic_string_view<CharT,TraitsT> const & filter)
```

AST · строки 68–72

```
70 Объявляет — const CharT* p = filter.data();
71 Возвращает boost::log::parse_filter(p, p + filter.size())
```

<a id="sym-1684039"></a>

## boost::aux::acquire_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 76 · function

```
filter boost::aux::acquire_filter(boost::basic_string_view<CharT,TraitsT> const & filter)
```

AST · строки 76–80

```
78 Объявляет — const CharT* p = filter.data();
79 Возвращает boost::log::parse_filter(p, p + filter.size())
```

<a id="sym-1684040"></a>

## boost::aux::acquire_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 86 · function

```
boost::disable_if_c<boost::is_array<FilterT>::value,FilterT const &>::type boost::aux::acquire_filter(FilterT const & filter)
```

AST · строки 86–89

```
88 Возвращает filter
```

<a id="sym-1684041"></a>

## boost::aux::setup_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 93 · function

```
void boost::aux::setup_filter(SinkT &,ArgsT const &,boost::true_type)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1684042"></a>

## boost::aux::setup_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 98 · function

```
void boost::aux::setup_filter(SinkT & s,ArgsT const & args,boost::false_type)
```

AST · строки 98–101

```
100 Вызывает s.set_filter(aux::acquire_filter(args[keywords::filter]))
```

<a id="sym-1684043"></a>

## boost::aux::acquire_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 109 · function

```
boost::enable_if_c<log::aux::is_character_type<CharT>::value,basic_formatter<CharT>>::type boost::aux::acquire_formatter(const CharT * formatter)
```

Возвращает результат boost::log::parse_formatter с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает boost::log::parse_formatter(formatter)
```

<a id="sym-1684044"></a>

## boost::aux::acquire_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 115 · function

```
basic_formatter<CharT> boost::aux::acquire_formatter(std::basic_string<CharT,TraitsT,AllocatorT> const & formatter)
```

Возвращает результат boost::log::parse_formatter с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает boost::log::parse_formatter(formatter)
```

<a id="sym-1684045"></a>

## boost::aux::acquire_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 122 · function

```
basic_formatter<CharT> boost::aux::acquire_formatter(std::basic_string_view<CharT,TraitsT> const & formatter)
```

AST · строки 122–126

```
124 Объявляет — const CharT* p = formatter.data();
125 Возвращает boost::log::parse_formatter(p, p + formatter.size())
```

<a id="sym-1684046"></a>

## boost::aux::acquire_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 130 · function

```
basic_formatter<CharT> boost::aux::acquire_formatter(boost::basic_string_view<CharT,TraitsT> const & formatter)
```

AST · строки 130–134

```
132 Объявляет — const CharT* p = formatter.data();
133 Возвращает boost::log::parse_formatter(p, p + formatter.size())
```

<a id="sym-1684047"></a>

## boost::aux::acquire_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 140 · function

```
boost::disable_if_c<boost::is_array<FormatterT>::value,FormatterT const &>::type boost::aux::acquire_formatter(FormatterT const & formatter)
```

AST · строки 140–143

```
142 Возвращает formatter
```

<a id="sym-1684048"></a>

## boost::aux::setup_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 147 · function

```
void boost::aux::setup_formatter(SinkT &,ArgsT const &,boost::true_type)
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1684049"></a>

## boost::aux::setup_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/sink_init_helpers.hpp, строка 152 · function

```
void boost::aux::setup_formatter(SinkT & s,ArgsT const & args,boost::false_type)
```

AST · строки 152–155

```
154 Вызывает s.set_formatter(aux::acquire_formatter(args[keywords::format]))
```

<a id="sym-1684050"></a>

## boost::aux::tagged_integer::operator integer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 45 · function

```
BOOST_CONSTEXPR boost::aux::tagged_integer::operator integer_type() const
```

Границы Ctags · строки 45–45

```
45 Возвращает value
```

<a id="sym-1684051"></a>

## boost::aux::tagged_integer::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 48 · function

```
tagged_integer & boost::aux::tagged_integer::operator ++()
```

Границы Ctags · строки 48–48

```
48 Операция — ++value
48 Возвращает *this
```

<a id="sym-1684052"></a>

## boost::aux::tagged_integer::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 49 · function

```
tagged_integer boost::aux::tagged_integer::operator ++(int)
```

AST · строки 49–49

```
49 Объявляет — tagged_integer temp = *this;
49 Операция — ++value
49 Возвращает temp
```

<a id="sym-1684053"></a>

## boost::aux::tagged_integer::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 51 · function

```
tagged_integer & boost::aux::tagged_integer::operator --()
```

Границы Ctags · строки 51–51

```
51 Операция — --value
51 Возвращает *this
```

<a id="sym-1684054"></a>

## boost::aux::tagged_integer::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 52 · function

```
tagged_integer boost::aux::tagged_integer::operator --(int)
```

AST · строки 52–52

```
52 Объявляет — tagged_integer temp = *this;
52 Операция — --value
52 Возвращает temp
```

<a id="sym-1684055"></a>

## boost::aux::tagged_integer::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 69 · function

```
boost::aux::tagged_integer::operator ~()
```

Границы Ctags · строки 69–69

```
69 Операция — ~value
69 Возвращает *this
```

<a id="sym-1684056"></a>

## boost::aux::tagged_integer::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 73 · function

```
tagged_integer & boost::aux::tagged_integer::operator <<=(T const & that)
```

Границы Ctags · строки 73–73

```
73 Обновляет value операцией <<= с that
73 Возвращает *this
```

<a id="sym-1684057"></a>

## boost::aux::tagged_integer::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 75 · function

```
tagged_integer & boost::aux::tagged_integer::operator >>=(T const & that)
```

Границы Ctags · строки 75–75

```
75 Обновляет value операцией >>= с that
75 Возвращает *this
```

<a id="sym-1684058"></a>

## boost::aux::tagged_integer::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 80 · prototype

```
tagged_integer & boost::aux::tagged_integer::operator <<=(tagged_integer<T1,T2> const &)
```

Комментарий исходника

```
Protection against improper usage
```

<a id="sym-1684059"></a>

## boost::aux::tagged_integer::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/tagged_integer.hpp, строка 82 · prototype

```
tagged_integer & boost::aux::tagged_integer::operator >>=(tagged_integer<T1,T2> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684060"></a>

## boost::aux::this_thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_id.hpp, строка 49 · prototype

```
BOOST_LOG_API thread::id const & boost::aux::this_thread::get_id()
```

Комментарий исходника

```
! The function returns current thread identifier
```

<a id="sym-1684061"></a>

## boost::aux::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_id.hpp, строка 55 · prototype

```
BOOST_LOG_API std::basic_ostream<CharT,TraitsT> & boost::aux::operator <<(std::basic_ostream<CharT,TraitsT> & strm,thread::id const & tid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684062"></a>

## boost::aux::thread_specific_base::thread_specific_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 49 · prototype

```
BOOST_LOG_API boost::aux::thread_specific_base::thread_specific_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684063"></a>

## boost::aux::thread_specific_base::~thread_specific_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 50 · prototype

```
BOOST_LOG_API boost::aux::thread_specific_base::~thread_specific_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684064"></a>

## boost::aux::thread_specific_base::get_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 51 · prototype

```
BOOST_LOG_API void * boost::aux::thread_specific_base::get_content() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1684065"></a>

## boost::aux::thread_specific_base::set_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 52 · prototype

```
BOOST_LOG_API void boost::aux::thread_specific_base::set_content(void * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1684066"></a>

## boost::aux::thread_specific::thread_specific

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 75 · function

```
boost::aux::thread_specific::thread_specific()
```

Передаёт управление set с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 75–80

```
79 Вызывает set(value)
```

<a id="sym-1684067"></a>

## boost::aux::thread_specific::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 82 · function

```
thread_specific & boost::aux::thread_specific::operator =(T const & value)
```

Границы Ctags · строки 82–86

```
84 Вызывает set(value)
85 Возвращает *this
```

<a id="sym-1684068"></a>

## boost::aux::thread_specific::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 89 · function

```
T boost::aux::thread_specific::get() const
```

AST · строки 89–94

```
91 Объявляет — value_storage cast = {};
92 Записывает в cast.as_pointer значение thread_specific_base::get_content()
93 Возвращает cast.as_value
```

<a id="sym-1684069"></a>

## boost::aux::thread_specific::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/thread_specific.hpp, строка 97 · function

```
void boost::aux::thread_specific::set(T const & value)
```

AST · строки 97–102

```
99 Объявляет — value_storage cast = {};
100 Записывает в cast.as_value значение value
101 Вызывает thread_specific_base::set_content(cast.as_pointer)
```

<a id="sym-1684070"></a>

## boost::aux::threadsafe_queue_impl::threadsafe_queue_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 55 · prototype

```
boost::aux::threadsafe_queue_impl::threadsafe_queue_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684071"></a>

## boost::aux::threadsafe_queue_impl::~threadsafe_queue_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 56 · prototype

```
boost::aux::threadsafe_queue_impl::~threadsafe_queue_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1684072"></a>

## boost::aux::threadsafe_queue_impl::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 59 · prototype

```
BOOST_LOG_API threadsafe_queue_impl * boost::aux::threadsafe_queue_impl::create(node_base * first_node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684073"></a>

## boost::aux::threadsafe_queue_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 60 · prototype

```
BOOST_LOG_API void boost::aux::threadsafe_queue_impl::destroy(threadsafe_queue_impl * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684074"></a>

## boost::aux::threadsafe_queue_impl::reset_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 62 · prototype

```
BOOST_LOG_API node_base * boost::aux::threadsafe_queue_impl::reset_last_node(threadsafe_queue_impl * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684075"></a>

## boost::aux::threadsafe_queue_impl::unsafe_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 63 · prototype

```
BOOST_LOG_API bool boost::aux::threadsafe_queue_impl::unsafe_empty(const threadsafe_queue_impl * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684076"></a>

## boost::aux::threadsafe_queue_impl::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 64 · prototype

```
BOOST_LOG_API void boost::aux::threadsafe_queue_impl::push(threadsafe_queue_impl * impl,node_base * p)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1684077"></a>

## boost::aux::threadsafe_queue_impl::try_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 65 · prototype

```
BOOST_LOG_API bool boost::aux::threadsafe_queue_impl::try_pop(threadsafe_queue_impl * impl,node_base * & node_to_free,node_base * & node_with_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684078"></a>

## boost::aux::threadsafe_queue_node::threadsafe_queue_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 80 · function

```
boost::aux::threadsafe_queue_node::threadsafe_queue_node()
```

AST · строки 80–81

```
81 Операция — new (storage.address()) T(val)
```

<a id="sym-1684079"></a>

## boost::aux::threadsafe_queue_node::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 82 · function

```
T & boost::aux::threadsafe_queue_node::value()
```

Границы Ctags · строки 82–82

```
82 Возвращает *static_cast< T* >(storage.address())
```

<a id="sym-1684080"></a>

## boost::aux::threadsafe_queue_node::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 83 · function

```
void boost::aux::threadsafe_queue_node::destroy()
```

Границы Ctags · строки 83–83

```
83 Вызывает static_cast< T* >(storage.address())->~T()
```

<a id="sym-1684081"></a>

## boost::aux::threadsafe_queue::auto_deallocate::auto_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 133 · function

```
boost::aux::threadsafe_queue::auto_deallocate::auto_deallocate(allocator_type * alloc,node * dealloc,node * destr)
```

AST · строки 133–138

```
133 Инициализирует — : m_pAllocator(alloc), m_pDeallocate(dealloc), m_pDestroy(destr)
137 Пустое тело функции.
```

<a id="sym-1684082"></a>

## boost::aux::threadsafe_queue::auto_deallocate::~auto_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 139 · function

```
boost::aux::threadsafe_queue::auto_deallocate::~auto_deallocate()
```

AST · строки 139–144

```
141 Вызывает alloc_traits::destroy(*m_pAllocator, m_pDeallocate)
142 Вызывает alloc_traits::deallocate(*m_pAllocator, m_pDeallocate, 1)
143 Вызывает m_pDestroy->destroy()
```

<a id="sym-1684083"></a>

## boost::aux::threadsafe_queue::threadsafe_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 159 · function

```
boost::aux::threadsafe_queue::threadsafe_queue(allocator_type const & alloc=allocator_type ())
```

AST · строки 159–186

```
159 Инициализирует — : allocator_type(alloc)
162 Объявляет — node* p = alloc_traits::allocate(get_allocator(), 1);
163 Если (BOOST_LIKELY(!!p))
165   Защищённый блок — try
167     Вызывает alloc_traits::construct(get_allocator(), p)
168     Защищённый блок — try
170       Записывает в m_pImpl значение threadsafe_queue_impl::create(p)
172       Обработчик исключения — catch (...)
174         Вызывает alloc_traits::destroy(get_allocator(), p)
175         Выбрасывает исключение — throw;
178     Обработчик исключения — catch (...)
180       Вызывает alloc_traits::deallocate(get_allocator(), p, 1)
181       Выбрасывает исключение — throw;
184 Иначе
185   Выбрасывает исключение — throw std::bad_alloc();
```

<a id="sym-1684084"></a>

## boost::aux::threadsafe_queue::~threadsafe_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 190 · function

```
boost::aux::threadsafe_queue::~threadsafe_queue()
```

AST · строки 190–205

```
193 Если (!unsafe_empty())
195   Объявляет — value_type value;
196   Цикл с условием — while (try_pop(value))
200 Объявляет — node* p = static_cast< node* >(threadsafe_queue_impl::reset_last_node(m_pImpl));
201 Вызывает alloc_traits::destroy(get_allocator(), p)
202 Вызывает alloc_traits::deallocate(get_allocator(), p, 1)
204 Вызывает threadsafe_queue_impl::destroy(m_pImpl)
```

<a id="sym-1684085"></a>

## boost::aux::threadsafe_queue::unsafe_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 210 · function

```
bool boost::aux::threadsafe_queue::unsafe_empty() const
```

Возвращает результат threadsafe_queue_impl::unsafe_empty с аргументами m_pImpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает threadsafe_queue_impl::unsafe_empty(m_pImpl)
```

<a id="sym-1684086"></a>

## boost::aux::threadsafe_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 216 · function

```
void boost::aux::threadsafe_queue::push(const_reference value)
```

AST · строки 216–234

```
218 Объявляет — node* p = alloc_traits::allocate(get_allocator(), 1);
219 Если (BOOST_LIKELY(!!p))
221   Защищённый блок — try
223     Вызывает alloc_traits::construct(get_allocator(), p, value)
225     Обработчик исключения — catch (...)
227       Вызывает alloc_traits::deallocate(get_allocator(), p, 1)
228       Выбрасывает исключение — throw;
230   Вызывает threadsafe_queue_impl::push(m_pImpl, p)
232 Иначе
233   Выбрасывает исключение — throw std::bad_alloc();
```

<a id="sym-1684087"></a>

## boost::aux::threadsafe_queue::try_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 241 · function

```
bool boost::aux::threadsafe_queue::try_pop(reference value)
```

AST · строки 241–253

```
243 Объявляет — threadsafe_queue_impl::node_base *dealloc, *destr;
244 Если (threadsafe_queue_impl::try_pop(m_pImpl, dealloc, destr))
246   Объявляет — node* p = static_cast< node* >(destr);
247   Объявляет — auto_deallocate guard(static_cast< allocator_type* >(this), static_cast< node* >(dealloc), p);
248   Записывает в value значение boost::move(p->value())
249   Возвращает true
251 Иначе
252   Возвращает false
```

<a id="sym-1684088"></a>

## boost::aux::threadsafe_queue::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/threadsafe_queue.hpp, строка 261 · function

```
allocator_type & boost::aux::threadsafe_queue::get_allocator()
```

Границы Ctags · строки 261–261

```
261 Возвращает *static_cast< allocator_type* >(this)
```

<a id="sym-1684089"></a>

## boost::aux::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 44 · function

```
boost::aux::duration::duration(int64_t ticks=0)
```

AST · строки 44–44

```
44 Инициализирует — : m_ticks(ticks)
44 Пустое тело функции.
```

<a id="sym-1684090"></a>

## boost::aux::duration::milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 47 · function

```
int64_t boost::aux::duration::milliseconds() const
```

AST · строки 47–47

```
47 Возвращает m_ticks
```

<a id="sym-1684091"></a>

## boost::aux::duration::milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 49 · prototype

```
BOOST_LOG_API int64_t boost::aux::duration::milliseconds() const
```

[Разбор связанной реализации](symbols-1685.md#sym-1684090)

<a id="sym-1684092"></a>

## boost::aux::timestamp::timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 61 · function

```
boost::aux::timestamp::timestamp(uint64_t ticks=0)
```

AST · строки 61–61

```
61 Инициализирует — : m_ticks(ticks)
61 Пустое тело функции.
```

<a id="sym-1684093"></a>

## boost::aux::timestamp::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 63 · function

```
duration boost::aux::timestamp::operator -(timestamp that) const
```

Возвращает результат duration с аргументами m_ticks - that.m_ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает duration(m_ticks - that.m_ticks)
```

<a id="sym-1684094"></a>

## boost::aux::get_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/timestamp.hpp, строка 82 · function

```
timestamp boost::aux::get_timestamp()
```

AST · строки 82–85

```
84 Возвращает timestamp(get_tick_count())
```

<a id="sym-1684095"></a>

## boost::expressions::aux::unary_function_terminal::unary_function_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 84 · function

```
boost::expressions::aux::unary_function_terminal::unary_function_terminal()
```

AST · строки 84–86

```
86 Инициализирует — : m_fun(that.m_fun)
86 Пустое тело функции.
```

<a id="sym-1684096"></a>

## boost::expressions::aux::unary_function_terminal::unary_function_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 89 · function

```
boost::expressions::aux::unary_function_terminal::unary_function_terminal(ArgT1 const & arg1)
```

AST · строки 89–89

```
89 Инициализирует — : m_fun(arg1)
89 Пустое тело функции.
```

<a id="sym-1684097"></a>

## boost::expressions::aux::unary_function_terminal::unary_function_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 92 · function

```
boost::expressions::aux::unary_function_terminal::unary_function_terminal(ArgT1 const & arg1,ArgT2 const & arg2)
```

AST · строки 92–92

```
92 Инициализирует — : m_fun(arg1, arg2)
92 Пустое тело функции.
```

<a id="sym-1684098"></a>

## boost::expressions::aux::unary_function_terminal::unary_function_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 95 · function

```
boost::expressions::aux::unary_function_terminal::unary_function_terminal(ArgT1 const & arg1,ArgT2 const & arg2,ArgT3 const & arg3)
```

AST · строки 95–95

```
95 Инициализирует — : m_fun(arg1, arg2, arg3)
95 Пустое тело функции.
```

<a id="sym-1684099"></a>

## boost::expressions::aux::unary_function_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 100 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::unary_function_terminal::operator () (ContextT const & ctx)
```

AST · строки 100–103

```
102 Возвращает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()))
```

<a id="sym-1684100"></a>

## boost::expressions::aux::unary_function_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/unary_function_terminal.hpp, строка 108 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::unary_function_terminal::operator () (ContextT const & ctx) const
```

AST · строки 108–111

```
110 Возвращает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()))
```

<a id="sym-1684101"></a>

## boost::aux::apply_visitor_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/value_ref_visitation.hpp, строка 47 · function

```
BOOST_FORCEINLINE result_type boost::aux::apply_visitor_dispatch::call(const void * p,unsigned int type_index,VisitorT & visitor)
```

AST · строки 47–63

```
49 Операция — typedef typename mpl::begin< SequenceT >::type begin_type;
50 Операция — typedef typename mpl::advance_c< begin_type, SizeV / 2u >::type middle_type;
51 Если (type_index < (SizeV / 2u))
53   Операция — typedef typename mpl::erase< SequenceT, middle_type, typename mpl::end< SequenceT >::type >::type new_sequence;
54   Операция — typedef apply_visitor_dispatch< new_sequence, VisitorT > new_dispatch;
55   Возвращает new_dispatch::call(p, type_index, visitor)
57 Иначе
59   Операция — typedef typename mpl::erase< SequenceT, begin_type, middle_type >::type new_sequence;
60   Операция — typedef apply_visitor_dispatch< new_sequence, VisitorT > new_dispatch;
61   Возвращает new_dispatch::call(p, type_index - (SizeV / 2u), visitor)
```

<a id="sym-1684102"></a>

## apply_visitor_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/detail/value_ref_visitation.hpp, строка 94 · function

```
BOOST_FORCEINLINE result_type apply_visitor_dispatch::call(const void * p,unsigned int type_index,VisitorT & visitor)
```

AST с фрагментами · строки 94–102

```
96 Выбор ветви — switch (type_index)
98   Вызывает BOOST_PP_REPEAT_FROM_TO(1, BOOST_LOG_AUX_SWITCH_SIZE, BOOST_LOG_AUX_CASE_ENTRY, ~) default: return visitor(*static_cast< typename mpl::at_c< SequenceT, 0 >::type const* >(p))
```

<a id="sym-1684103"></a>

## boost::aux::attach_attribute_name_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 59 · prototype

```
BOOST_LOG_API void boost::aux::attach_attribute_name_info(exception & e,attribute_name const & name)
```

Комментарий исходника

```
! Attaches attribute name exception information
```

<a id="sym-1684104"></a>

## boost::bad_alloc::bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 78 · prototype

```
boost::bad_alloc::bad_alloc(const char * descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684105"></a>

## boost::bad_alloc::bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 82 · prototype

```
boost::bad_alloc::bad_alloc(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684106"></a>

## boost::bad_alloc::~bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 86 · prototype

```
boost::bad_alloc::~bad_alloc()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684107"></a>

## boost::bad_alloc::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 91 · prototype

```
const char * boost::bad_alloc::what() const
```

Комментарий исходника

```
!
Error message accessor.
```

<a id="sym-1684108"></a>

## boost::bad_alloc::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 94 · prototype

```
BOOST_LOG_NORETURN void boost::bad_alloc::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684109"></a>

## boost::bad_alloc::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 95 · prototype

```
BOOST_LOG_NORETURN void boost::bad_alloc::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684110"></a>

## boost::capacity_limit_reached::capacity_limit_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 109 · prototype

```
boost::capacity_limit_reached::capacity_limit_reached(const char * descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684111"></a>

## boost::capacity_limit_reached::capacity_limit_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 113 · prototype

```
boost::capacity_limit_reached::capacity_limit_reached(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684112"></a>

## boost::capacity_limit_reached::~capacity_limit_reached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 117 · prototype

```
boost::capacity_limit_reached::~capacity_limit_reached()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684113"></a>

## boost::capacity_limit_reached::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 120 · prototype

```
BOOST_LOG_NORETURN void boost::capacity_limit_reached::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684114"></a>

## boost::capacity_limit_reached::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 121 · prototype

```
BOOST_LOG_NORETURN void boost::capacity_limit_reached::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684115"></a>

## boost::runtime_error::runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 139 · prototype

```
boost::runtime_error::runtime_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684116"></a>

## boost::runtime_error::~runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 143 · prototype

```
boost::runtime_error::~runtime_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684117"></a>

## boost::missing_value::missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 156 · prototype

```
boost::missing_value::missing_value()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684118"></a>

## boost::missing_value::missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 160 · prototype

```
boost::missing_value::missing_value(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684119"></a>

## boost::missing_value::~missing_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 164 · prototype

```
boost::missing_value::~missing_value()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684120"></a>

## boost::missing_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 167 · prototype

```
BOOST_LOG_NORETURN void boost::missing_value::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684121"></a>

## boost::missing_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 168 · prototype

```
BOOST_LOG_NORETURN void boost::missing_value::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684122"></a>

## boost::missing_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 169 · prototype

```
BOOST_LOG_NORETURN void boost::missing_value::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684123"></a>

## boost::missing_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 170 · prototype

```
BOOST_LOG_NORETURN void boost::missing_value::throw_(const char * file,std::size_t line,const char * descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684124"></a>

## boost::missing_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 171 · prototype

```
BOOST_LOG_NORETURN void boost::missing_value::throw_(const char * file,std::size_t line,std::string const & descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684125"></a>

## boost::invalid_type::invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 185 · prototype

```
boost::invalid_type::invalid_type()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684126"></a>

## boost::invalid_type::invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 189 · prototype

```
boost::invalid_type::invalid_type(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684127"></a>

## boost::invalid_type::~invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 193 · prototype

```
boost::invalid_type::~invalid_type()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684128"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 196 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684129"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 197 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684130"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 198 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684131"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 199 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,const char * descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684132"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 200 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,std::string const & descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684133"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 201 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,const char * descr,typeindex::type_index const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684134"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 202 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,std::string const & descr,typeindex::type_index const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684135"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 203 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,const char * descr,attribute_name const & name,typeindex::type_index const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684136"></a>

## boost::invalid_type::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 204 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_type::throw_(const char * file,std::size_t line,std::string const & descr,attribute_name const & name,typeindex::type_index const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684137"></a>

## boost::invalid_value::invalid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 218 · prototype

```
boost::invalid_value::invalid_value()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684138"></a>

## boost::invalid_value::invalid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 222 · prototype

```
boost::invalid_value::invalid_value(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684139"></a>

## boost::invalid_value::~invalid_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 226 · prototype

```
boost::invalid_value::~invalid_value()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684140"></a>

## boost::invalid_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 229 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_value::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684141"></a>

## boost::invalid_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 230 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_value::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684142"></a>

## boost::invalid_value::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 231 · prototype

```
BOOST_LOG_NORETURN void boost::invalid_value::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684143"></a>

## boost::parse_error::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 245 · prototype

```
boost::parse_error::parse_error()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684144"></a>

## boost::parse_error::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 249 · prototype

```
boost::parse_error::parse_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684145"></a>

## boost::parse_error::~parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 253 · prototype

```
boost::parse_error::~parse_error()
```

[Разбор связанной реализации](symbols-1663.md#sym-1662535)

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684146"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 256 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684147"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 257 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684148"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 258 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684149"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 259 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,const char * descr,std::size_t content_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684150"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 260 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,std::string const & descr,std::size_t content_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684151"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 261 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,const char * descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684152"></a>

## boost::parse_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 262 · prototype

```
BOOST_LOG_NORETURN void boost::parse_error::throw_(const char * file,std::size_t line,std::string const & descr,attribute_name const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684153"></a>

## boost::conversion_error::conversion_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 276 · prototype

```
boost::conversion_error::conversion_error()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684154"></a>

## boost::conversion_error::conversion_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 280 · prototype

```
boost::conversion_error::conversion_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684155"></a>

## boost::conversion_error::~conversion_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 284 · prototype

```
boost::conversion_error::~conversion_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684156"></a>

## boost::conversion_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 287 · prototype

```
BOOST_LOG_NORETURN void boost::conversion_error::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684157"></a>

## boost::conversion_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 288 · prototype

```
BOOST_LOG_NORETURN void boost::conversion_error::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684158"></a>

## boost::conversion_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 289 · prototype

```
BOOST_LOG_NORETURN void boost::conversion_error::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684159"></a>

## boost::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 303 · prototype

```
boost::system_error::system_error(boost::system::error_code code,std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684160"></a>

## boost::system_error::~system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 307 · prototype

```
boost::system_error::~system_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684161"></a>

## boost::system_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 310 · prototype

```
BOOST_LOG_NORETURN void boost::system_error::throw_(const char * file,std::size_t line,const char * descr,int system_error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684162"></a>

## boost::system_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 311 · prototype

```
BOOST_LOG_NORETURN void boost::system_error::throw_(const char * file,std::size_t line,std::string const & descr,int system_error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684163"></a>

## boost::system_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 312 · prototype

```
BOOST_LOG_NORETURN void boost::system_error::throw_(const char * file,std::size_t line,const char * descr,boost::system::error_code code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684164"></a>

## boost::system_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 313 · prototype

```
BOOST_LOG_NORETURN void boost::system_error::throw_(const char * file,std::size_t line,std::string const & descr,boost::system::error_code code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684165"></a>

## boost::logic_error::logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 330 · prototype

```
boost::logic_error::logic_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684166"></a>

## boost::logic_error::~logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 334 · prototype

```
boost::logic_error::~logic_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684167"></a>

## boost::logic_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 337 · prototype

```
BOOST_LOG_NORETURN void boost::logic_error::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684168"></a>

## boost::logic_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 338 · prototype

```
BOOST_LOG_NORETURN void boost::logic_error::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684169"></a>

## boost::odr_violation::odr_violation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 352 · prototype

```
boost::odr_violation::odr_violation()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684170"></a>

## boost::odr_violation::odr_violation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 356 · prototype

```
boost::odr_violation::odr_violation(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684171"></a>

## boost::odr_violation::~odr_violation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 360 · prototype

```
boost::odr_violation::~odr_violation()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684172"></a>

## boost::odr_violation::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 363 · prototype

```
BOOST_LOG_NORETURN void boost::odr_violation::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684173"></a>

## boost::odr_violation::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 364 · prototype

```
BOOST_LOG_NORETURN void boost::odr_violation::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684174"></a>

## boost::odr_violation::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 365 · prototype

```
BOOST_LOG_NORETURN void boost::odr_violation::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684175"></a>

## boost::unexpected_call::unexpected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 379 · prototype

```
boost::unexpected_call::unexpected_call()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684176"></a>

## boost::unexpected_call::unexpected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 383 · prototype

```
boost::unexpected_call::unexpected_call(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684177"></a>

## boost::unexpected_call::~unexpected_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 387 · prototype

```
boost::unexpected_call::~unexpected_call()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684178"></a>

## boost::unexpected_call::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 390 · prototype

```
BOOST_LOG_NORETURN void boost::unexpected_call::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684179"></a>

## boost::unexpected_call::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 391 · prototype

```
BOOST_LOG_NORETURN void boost::unexpected_call::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684180"></a>

## boost::unexpected_call::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 392 · prototype

```
BOOST_LOG_NORETURN void boost::unexpected_call::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684181"></a>

## boost::setup_error::setup_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 406 · prototype

```
boost::setup_error::setup_error()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684182"></a>

## boost::setup_error::setup_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 410 · prototype

```
boost::setup_error::setup_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684183"></a>

## boost::setup_error::~setup_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 414 · prototype

```
boost::setup_error::~setup_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684184"></a>

## boost::setup_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 417 · prototype

```
BOOST_LOG_NORETURN void boost::setup_error::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684185"></a>

## boost::setup_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 418 · prototype

```
BOOST_LOG_NORETURN void boost::setup_error::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684186"></a>

## boost::setup_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 419 · prototype

```
BOOST_LOG_NORETURN void boost::setup_error::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684187"></a>

## boost::limitation_error::limitation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 433 · prototype

```
boost::limitation_error::limitation_error()
```

Комментарий исходника

```
!
Default constructor. Creates an exception with the default error message.
```

<a id="sym-1684188"></a>

## boost::limitation_error::limitation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 437 · prototype

```
boost::limitation_error::limitation_error(std::string const & descr)
```

Комментарий исходника

```
!
Initializing constructor. Creates an exception with the specified error message.
```

<a id="sym-1684189"></a>

## boost::limitation_error::~limitation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 441 · prototype

```
boost::limitation_error::~limitation_error()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684190"></a>

## boost::limitation_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 444 · prototype

```
BOOST_LOG_NORETURN void boost::limitation_error::throw_(const char * file,std::size_t line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684191"></a>

## boost::limitation_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 445 · prototype

```
BOOST_LOG_NORETURN void boost::limitation_error::throw_(const char * file,std::size_t line,const char * descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684192"></a>

## boost::limitation_error::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/exceptions.hpp, строка 446 · prototype

```
BOOST_LOG_NORETURN void boost::limitation_error::throw_(const char * file,std::size_t line,std::string const & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684193"></a>

## boost::expressions::attribute_terminal::attribute_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 97 · function

```
boost::expressions::attribute_terminal::attribute_terminal(attribute_name const & name)
```

AST · строки 97–99

```
97 Инициализирует — : m_name(name)
98 Пустое тело функции.
```

<a id="sym-1684194"></a>

## boost::expressions::attribute_terminal::attribute_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 105 · function

```
boost::expressions::attribute_terminal::attribute_terminal(attribute_name const & name,U const & arg)
```

AST · строки 105–107

```
105 Инициализирует — : m_name(name), m_value_extractor(arg)
106 Пустое тело функции.
```

<a id="sym-1684195"></a>

## boost::expressions::attribute_terminal::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 112 · function

```
attribute_name boost::expressions::attribute_terminal::get_name() const
```

AST · строки 112–115

```
114 Возвращает m_name
```

<a id="sym-1684196"></a>

## boost::expressions::attribute_terminal::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 120 · function

```
fallback_policy const & boost::expressions::attribute_terminal::get_fallback_policy() const
```

Возвращает результат m_value_extractor.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–123

```
122 Возвращает m_value_extractor.get_fallback_policy()
```

<a id="sym-1684197"></a>

## boost::expressions::attribute_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 130 · function

```
result<this_type (ContextT const &)>::type boost::expressions::attribute_terminal::operator () (ContextT const & ctx)
```

AST · строки 130–133

```
132 Возвращает m_value_extractor(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()))
```

<a id="sym-1684198"></a>

## boost::expressions::attribute_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 140 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::attribute_terminal::operator () (ContextT const & ctx) const
```

AST · строки 140–143

```
142 Возвращает m_value_extractor(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()))
```

<a id="sym-1684199"></a>

## boost::expressions::attribute_actor::attribute_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 170 · function

```
boost::expressions::attribute_actor::attribute_actor(base_type const & act)
```

AST · строки 170–172

```
170 Инициализирует — : base_type(act)
171 Пустое тело функции.
```

<a id="sym-1684200"></a>

## boost::expressions::attribute_actor::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 177 · function

```
attribute_name boost::expressions::attribute_actor::get_name() const
```

Возвращает результат this->proto_expr_.child0.get_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает this->proto_expr_.child0.get_name()
```

<a id="sym-1684201"></a>

## boost::expressions::attribute_actor::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 185 · function

```
fallback_policy const & boost::expressions::attribute_actor::get_fallback_policy() const
```

Возвращает результат this->proto_expr_.child0.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185–188

```
187 Возвращает this->proto_expr_.child0.get_fallback_policy()
```

<a id="sym-1684202"></a>

## boost::expressions::attribute_actor::or_none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 194 · function

```
or_none_result_type boost::expressions::attribute_actor::or_none() const
```

AST · строки 194–199

```
196 Операция — typedef typename or_none_result_type::terminal_type result_terminal;
197 Объявляет — typename or_none_result_type::base_type act = {{ result_terminal(get_name()) }};
198 Возвращает or_none_result_type(act)
```

<a id="sym-1684203"></a>

## boost::expressions::attribute_actor::or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 205 · function

```
or_throw_result_type boost::expressions::attribute_actor::or_throw() const
```

AST · строки 205–210

```
207 Операция — typedef typename or_throw_result_type::terminal_type result_terminal;
208 Объявляет — typename or_throw_result_type::base_type act = {{ result_terminal(get_name()) }};
209 Возвращает or_throw_result_type(act)
```

<a id="sym-1684204"></a>

## boost::expressions::attribute_actor::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 214 · function

```
attribute_actor<value_type,fallback_to_default<DefaultT>,tag_type,ActorT> boost::expressions::attribute_actor::or_default(DefaultT const & def_val) const
```

AST · строки 214–220

```
216 Операция — typedef attribute_actor< value_type, fallback_to_default< DefaultT >, tag_type, ActorT > or_default_result_type;
217 Операция — typedef typename or_default_result_type::terminal_type result_terminal;
218 Объявляет — typename or_default_result_type::base_type act = {{ result_terminal(get_name(), def_val) }};
219 Возвращает or_default_result_type(act)
```

<a id="sym-1684205"></a>

## boost::expressions::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 228 · function

```
BOOST_FORCEINLINE attribute_actor<AttributeValueT> boost::expressions::attr(attribute_name const & name)
```

AST · строки 228–234

```
230 Операция — typedef attribute_actor< AttributeValueT > result_type;
231 Операция — typedef typename result_type::terminal_type result_terminal;
232 Объявляет — typename result_type::base_type act = {{ result_terminal(name) }};
233 Возвращает result_type(act)
```

<a id="sym-1684206"></a>

## boost::expressions::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/attr.hpp, строка 241 · function

```
BOOST_FORCEINLINE attribute_actor<AttributeValueT,fallback_to_none,TagT> boost::expressions::attr(attribute_name const & name)
```

AST · строки 241–247

```
243 Операция — typedef attribute_actor< AttributeValueT, fallback_to_none, TagT > result_type;
244 Операция — typedef typename result_type::terminal_type result_terminal;
245 Объявляет — typename result_type::base_type act = {{ result_terminal(name) }};
246 Возвращает result_type(act)
```

<a id="sym-1684207"></a>

## boost::filter::default_filter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 57 · function

```
result_type boost::filter::default_filter::operator () (attribute_value_set const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1684208"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 68 · function

```
boost::filter::filter()
```

AST · строки 68–70

```
68 Инициализирует — : m_Filter(default_filter())
69 Пустое тело функции.
```

<a id="sym-1684209"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 74 · function

```
boost::filter::filter(filter const & that)
```

AST · строки 74–76

```
74 Инициализирует — : m_Filter(that.m_Filter)
75 Пустое тело функции.
```

<a id="sym-1684210"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 80 · function

```
boost::filter::filter(BOOST_RV_REF (filter)that)
```

Границы Ctags · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1684211"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 89 · function

```
boost::filter::filter(FunT && fun)
```

AST · строки 89–91

```
89 Инициализирует — : m_Filter(boost::forward< FunT >(fun))
90 Пустое тело функции.
```

<a id="sym-1684212"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 94 · function

```
boost::filter::filter(FunT const & fun,typename boost::disable_if_c<move_detail::is_rv<FunT>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 94–96

```
94 Инициализирует — : m_Filter(fun)
95 Пустое тело функции.
```

<a id="sym-1684213"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 100 · function

```
boost::filter::filter(FunT const & fun)
```

AST · строки 100–102

```
100 Инициализирует — : m_Filter(fun)
101 Пустое тело функции.
```

<a id="sym-1684214"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 104 · function

```
boost::filter::filter(rv<FunT> & fun)
```

AST · строки 104–106

```
104 Инициализирует — : m_Filter(fun)
105 Пустое тело функции.
```

<a id="sym-1684215"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 108 · function

```
boost::filter::filter(rv<FunT> const & fun)
```

AST · строки 108–110

```
108 Инициализирует — : m_Filter(static_cast< FunT const& >(fun))
109 Пустое тело функции.
```

<a id="sym-1684216"></a>

## boost::filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 111 · function

```
boost::filter::filter(rv<filter> const & that)
```

AST · строки 111–113

```
111 Инициализирует — : m_Filter(that.m_Filter)
112 Пустое тело функции.
```

<a id="sym-1684217"></a>

## boost::filter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 119 · function

```
filter & boost::filter::operator =(BOOST_RV_REF (filter)that)
```

Границы Ctags · строки 119–123

```
121 Вызывает m_Filter.swap(that.m_Filter)
122 Возвращает *this
```

<a id="sym-1684218"></a>

## boost::filter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 127 · function

```
filter & boost::filter::operator =(BOOST_COPY_ASSIGN_REF (filter)that)
```

Границы Ctags · строки 127–131

```
129 Записывает в m_Filter значение that.m_Filter
130 Возвращает *this
```

<a id="sym-1684219"></a>

## boost::filter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 137 · function

```
filter & boost::filter::operator =(FunT const & fun)
```

AST · строки 137–146

```
144 Вызывает filter(fun).swap(*this)
145 Возвращает *this
```

<a id="sym-1684220"></a>

## boost::filter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 154 · function

```
result_type boost::filter::operator () (attribute_value_set const & values) const
```

Возвращает результат m_Filter с аргументами values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает m_Filter(values)
```

<a id="sym-1684221"></a>

## boost::filter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 162 · function

```
void boost::filter::reset()
```

AST · строки 162–165

```
164 Записывает в m_Filter значение default_filter()
```

<a id="sym-1684222"></a>

## boost::filter::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 170 · function

```
void boost::filter::swap(filter & that)
```

Передаёт управление m_Filter.swap с аргументами that.m_Filter. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает m_Filter.swap(that.m_Filter)
```

<a id="sym-1684223"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/filter.hpp, строка 176 · function

```
void boost::swap(filter & left,filter & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает left.swap(right)
```

<a id="sym-1684224"></a>

## boost::expressions::aux::stream_ref::stream_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 119 · function

```
BOOST_FORCEINLINE boost::expressions::aux::stream_ref::stream_ref(StreamT & strm)
```

Границы Ctags · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1684225"></a>

## boost::expressions::aux::stream_ref::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 125 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::operator <<(T && val) const
```

Границы Ctags · строки 125–130

```
127 Объявляет — StreamT& strm = this->get();
128 Операция — strm << static_cast< T&& >(val)
129 Возвращает strm
```

<a id="sym-1684226"></a>

## boost::expressions::aux::stream_ref::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 134 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::operator <<(T (& val)[N]) const
```

Границы Ctags · строки 134–139

```
136 Объявляет — StreamT& strm = this->get();
137 Операция — strm << val
138 Возвращает strm
```

<a id="sym-1684227"></a>

## boost::expressions::aux::stream_ref::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 143 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::operator <<(T & val) const
```

Границы Ctags · строки 143–148

```
145 Объявляет — StreamT& strm = this->get();
146 Операция — strm << val
147 Возвращает strm
```

<a id="sym-1684228"></a>

## boost::expressions::aux::stream_ref::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 151 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::operator <<(T const & val) const
```

Границы Ctags · строки 151–156

```
153 Объявляет — StreamT& strm = this->get();
154 Операция — strm << val
155 Возвращает strm
```

<a id="sym-1684229"></a>

## boost::expressions::aux::stream_ref::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 159 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::attach(string_type & str) const
```

AST · строки 159–159

```
159 Вызывает this->get().attach(str)
```

<a id="sym-1684230"></a>

## boost::expressions::aux::stream_ref::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 160 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::detach() const
```

AST · строки 160–160

```
160 Вызывает this->get().detach()
```

<a id="sym-1684231"></a>

## boost::expressions::aux::stream_ref::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 161 · function

```
BOOST_FORCEINLINE string_type const & boost::expressions::aux::stream_ref::str() const
```

Границы Ctags · строки 161–161

```
161 Возвращает this->get().str()
```

<a id="sym-1684232"></a>

## boost::expressions::aux::stream_ref::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 162 · function

```
BOOST_FORCEINLINE ostream_type & boost::expressions::aux::stream_ref::stream() const
```

Границы Ctags · строки 162–162

```
162 Возвращает this->get().stream()
```

<a id="sym-1684233"></a>

## boost::expressions::aux::stream_ref::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 163 · function

```
BOOST_FORCEINLINE fmtflags boost::expressions::aux::stream_ref::flags() const
```

AST · строки 163–163

```
163 Возвращает this->get().flags()
```

<a id="sym-1684234"></a>

## boost::expressions::aux::stream_ref::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 164 · function

```
BOOST_FORCEINLINE fmtflags boost::expressions::aux::stream_ref::flags(fmtflags f) const
```

AST · строки 164–164

```
164 Возвращает this->get().flags(f)
```

<a id="sym-1684235"></a>

## boost::expressions::aux::stream_ref::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 165 · function

```
BOOST_FORCEINLINE fmtflags boost::expressions::aux::stream_ref::setf(fmtflags f) const
```

AST · строки 165–165

```
165 Возвращает this->get().setf(f)
```

<a id="sym-1684236"></a>

## boost::expressions::aux::stream_ref::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 166 · function

```
BOOST_FORCEINLINE fmtflags boost::expressions::aux::stream_ref::setf(fmtflags f,fmtflags mask) const
```

AST · строки 166–166

```
166 Возвращает this->get().setf(f, mask)
```

<a id="sym-1684237"></a>

## boost::expressions::aux::stream_ref::unsetf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 167 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::unsetf(fmtflags f) const
```

AST · строки 167–167

```
167 Вызывает this->get().unsetf(f)
```

<a id="sym-1684238"></a>

## boost::expressions::aux::stream_ref::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 169 · function

```
BOOST_FORCEINLINE std::streamsize boost::expressions::aux::stream_ref::precision() const
```

Границы Ctags · строки 169–169

```
169 Возвращает this->get().precision()
```

<a id="sym-1684239"></a>

## boost::expressions::aux::stream_ref::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 170 · function

```
BOOST_FORCEINLINE std::streamsize boost::expressions::aux::stream_ref::precision(std::streamsize p) const
```

Границы Ctags · строки 170–170

```
170 Возвращает this->get().precision(p)
```

<a id="sym-1684240"></a>

## boost::expressions::aux::stream_ref::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 172 · function

```
BOOST_FORCEINLINE std::streamsize boost::expressions::aux::stream_ref::width() const
```

Границы Ctags · строки 172–172

```
172 Возвращает this->get().width()
```

<a id="sym-1684241"></a>

## boost::expressions::aux::stream_ref::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 173 · function

```
BOOST_FORCEINLINE std::streamsize boost::expressions::aux::stream_ref::width(std::streamsize w) const
```

Границы Ctags · строки 173–173

```
173 Возвращает this->get().width(w)
```

<a id="sym-1684242"></a>

## boost::expressions::aux::stream_ref::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 175 · function

```
BOOST_FORCEINLINE std::locale boost::expressions::aux::stream_ref::getloc() const
```

Границы Ctags · строки 175–175

```
175 Возвращает this->get().getloc()
```

<a id="sym-1684243"></a>

## boost::expressions::aux::stream_ref::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 176 · function

```
BOOST_FORCEINLINE std::locale boost::expressions::aux::stream_ref::imbue(std::locale const & loc) const
```

Границы Ctags · строки 176–176

```
176 Возвращает this->get().imbue(loc)
```

<a id="sym-1684244"></a>

## boost::expressions::aux::stream_ref::xalloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 178 · function

```
BOOST_FORCEINLINE int boost::expressions::aux::stream_ref::xalloc()
```

Возвращает результат StreamT::xalloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает StreamT::xalloc()
```

<a id="sym-1684245"></a>

## boost::expressions::aux::stream_ref::iword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 179 · function

```
BOOST_FORCEINLINE long & boost::expressions::aux::stream_ref::iword(int index) const
```

Границы Ctags · строки 179–179

```
179 Возвращает this->get().iword(index)
```

<a id="sym-1684246"></a>

## boost::expressions::aux::stream_ref::pword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 180 · function

```
BOOST_FORCEINLINE void * & boost::expressions::aux::stream_ref::pword(int index) const
```

Границы Ctags · строки 180–180

```
180 Возвращает this->get().pword(index)
```

<a id="sym-1684247"></a>

## boost::expressions::aux::stream_ref::register_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 182 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::register_callback(event_callback fn,int index) const
```

AST · строки 182–182

```
182 Вызывает this->get().register_callback(fn, index)
```

<a id="sym-1684248"></a>

## boost::expressions::aux::stream_ref::sync_with_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 184 · function

```
BOOST_FORCEINLINE bool boost::expressions::aux::stream_ref::sync_with_stdio(bool sync=true)
```

Возвращает результат StreamT::sync_with_stdio с аргументами sync. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает StreamT::sync_with_stdio(sync)
```

<a id="sym-1684249"></a>

## boost::expressions::aux::stream_ref::rdstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 189 · function

```
BOOST_FORCEINLINE iostate boost::expressions::aux::stream_ref::rdstate() const
```

AST · строки 189–189

```
189 Возвращает this->get().rdstate()
```

<a id="sym-1684250"></a>

## boost::expressions::aux::stream_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 190 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::clear(iostate state=goodbit) const
```

AST · строки 190–190

```
190 Вызывает this->get().clear(state)
```

<a id="sym-1684251"></a>

## boost::expressions::aux::stream_ref::setstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 191 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::setstate(iostate state) const
```

AST · строки 191–191

```
191 Вызывает this->get().setstate(state)
```

<a id="sym-1684252"></a>

## boost::expressions::aux::stream_ref::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 192 · function

```
BOOST_FORCEINLINE bool boost::expressions::aux::stream_ref::good() const
```

AST · строки 192–192

```
192 Возвращает this->get().good()
```

<a id="sym-1684253"></a>

## boost::expressions::aux::stream_ref::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 193 · function

```
BOOST_FORCEINLINE bool boost::expressions::aux::stream_ref::eof() const
```

AST · строки 193–193

```
193 Возвращает this->get().eof()
```

<a id="sym-1684254"></a>

## boost::expressions::aux::stream_ref::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 194 · function

```
BOOST_FORCEINLINE bool boost::expressions::aux::stream_ref::fail() const
```

AST · строки 194–194

```
194 Возвращает this->get().fail()
```

<a id="sym-1684255"></a>

## boost::expressions::aux::stream_ref::bad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 195 · function

```
BOOST_FORCEINLINE bool boost::expressions::aux::stream_ref::bad() const
```

AST · строки 195–195

```
195 Возвращает this->get().bad()
```

<a id="sym-1684256"></a>

## boost::expressions::aux::stream_ref::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 197 · function

```
BOOST_FORCEINLINE iostate boost::expressions::aux::stream_ref::exceptions() const
```

AST · строки 197–197

```
197 Возвращает this->get().exceptions()
```

<a id="sym-1684257"></a>

## boost::expressions::aux::stream_ref::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 198 · function

```
BOOST_FORCEINLINE void boost::expressions::aux::stream_ref::exceptions(iostate s) const
```

AST · строки 198–198

```
198 Вызывает this->get().exceptions(s)
```

<a id="sym-1684258"></a>

## boost::expressions::aux::stream_ref::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 200 · function

```
BOOST_FORCEINLINE ostream_type * boost::expressions::aux::stream_ref::tie() const
```

AST · строки 200–200

```
200 Возвращает this->get().tie()
```

<a id="sym-1684259"></a>

## boost::expressions::aux::stream_ref::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 201 · function

```
BOOST_FORCEINLINE ostream_type * boost::expressions::aux::stream_ref::tie(ostream_type * strm) const
```

AST · строки 201–201

```
201 Возвращает this->get().tie(strm)
```

<a id="sym-1684260"></a>

## boost::expressions::aux::stream_ref::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 203 · function

```
BOOST_FORCEINLINE streambuf_type * boost::expressions::aux::stream_ref::rdbuf() const
```

AST · строки 203–203

```
203 Возвращает this->get().rdbuf()
```

<a id="sym-1684261"></a>

## boost::expressions::aux::stream_ref::copyfmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 205 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::copyfmt(std::basic_ios<char_type,traits_type> & rhs) const
```

Границы Ctags · строки 205–205

```
205 Возвращает this->get().copyfmt(rhs)
```

<a id="sym-1684262"></a>

## boost::expressions::aux::stream_ref::copyfmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 206 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::copyfmt(StreamT & rhs) const
```

Границы Ctags · строки 206–206

```
206 Возвращает this->get().copyfmt(rhs)
```

<a id="sym-1684263"></a>

## boost::expressions::aux::stream_ref::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 208 · function

```
BOOST_FORCEINLINE char_type boost::expressions::aux::stream_ref::fill() const
```

AST · строки 208–208

```
208 Возвращает this->get().fill()
```

<a id="sym-1684264"></a>

## boost::expressions::aux::stream_ref::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 209 · function

```
BOOST_FORCEINLINE char_type boost::expressions::aux::stream_ref::fill(char_type ch) const
```

AST · строки 209–209

```
209 Возвращает this->get().fill(ch)
```

<a id="sym-1684265"></a>

## boost::expressions::aux::stream_ref::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 211 · function

```
BOOST_FORCEINLINE char boost::expressions::aux::stream_ref::narrow(char_type ch,char def) const
```

AST · строки 211–211

```
211 Возвращает this->get().narrow(ch, def)
```

<a id="sym-1684266"></a>

## boost::expressions::aux::stream_ref::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 212 · function

```
BOOST_FORCEINLINE char_type boost::expressions::aux::stream_ref::widen(char ch) const
```

AST · строки 212–212

```
212 Возвращает this->get().widen(ch)
```

<a id="sym-1684267"></a>

## boost::expressions::aux::stream_ref::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 214 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::flush() const
```

Границы Ctags · строки 214–214

```
214 Возвращает this->get().flush()
```

<a id="sym-1684268"></a>

## boost::expressions::aux::stream_ref::tellp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 216 · function

```
BOOST_FORCEINLINE pos_type boost::expressions::aux::stream_ref::tellp() const
```

AST · строки 216–216

```
216 Возвращает this->get().tellp()
```

<a id="sym-1684269"></a>

## boost::expressions::aux::stream_ref::seekp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 217 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::seekp(pos_type pos) const
```

Границы Ctags · строки 217–217

```
217 Возвращает this->get().seekp(pos)
```

<a id="sym-1684270"></a>

## boost::expressions::aux::stream_ref::seekp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 218 · function

```
BOOST_FORCEINLINE StreamT & boost::expressions::aux::stream_ref::seekp(off_type off,std::ios_base::seekdir dir) const
```

Границы Ctags · строки 218–218

```
218 Возвращает this->get().seekp(off, dir)
```

<a id="sym-1684271"></a>

## boost::expressions::aux::stream_ref::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 222 · function

```
BOOST_FORCEINLINE typename boost::log::aux::enable_if_streamable_char_type<CharT,StreamT &>::type boost::expressions::aux::stream_ref::put(CharT c) const
```

AST · строки 222–222

```
222 Возвращает this->get().put(c)
```

<a id="sym-1684272"></a>

## boost::expressions::aux::stream_ref::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 226 · function

```
BOOST_FORCEINLINE typename boost::log::aux::enable_if_streamable_char_type<CharT,StreamT &>::type boost::expressions::aux::stream_ref::write(const CharT * p,std::streamsize size) const
```

AST · строки 226–226

```
226 Возвращает this->get().write(p, size)
```

<a id="sym-1684273"></a>

## boost::expressions::aux::message_formatter::message_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 305 · function

```
boost::expressions::aux::message_formatter::message_formatter()
```

AST · строки 305–307

```
305 Инициализирует — : m_MessageName(expressions::tag::message::get_name())
306 Пустое тело функции.
```

<a id="sym-1684274"></a>

## boost::expressions::aux::message_formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 310 · function

```
BOOST_FORCEINLINE result_type boost::expressions::aux::message_formatter::operator () (record_view const & rec,StreamT & strm) const
```

AST · строки 310–313

```
312 Вызывает boost::log::visit< expressions::tag::message::value_type >(m_MessageName, rec, boost::log::bind_output(strm))
```

<a id="sym-1684275"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 353 · function

```
boost::basic_formatter::basic_formatter()
```

AST · строки 353–355

```
353 Инициализирует — : m_Formatter(expressions::aux::message_formatter())
354 Пустое тело функции.
```

<a id="sym-1684276"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 359 · function

```
boost::basic_formatter::basic_formatter(basic_formatter const & that)
```

AST · строки 359–361

```
359 Инициализирует — : m_Formatter(that.m_Formatter)
360 Пустое тело функции.
```

<a id="sym-1684277"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 365 · function

```
boost::basic_formatter::basic_formatter(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 365–367

```
366 Пустое тело функции.
```

<a id="sym-1684278"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 374 · function

```
boost::basic_formatter::basic_formatter(FunT && fun)
```

AST · строки 374–376

```
374 Инициализирует — : m_Formatter(boost::forward< FunT >(fun))
375 Пустое тело функции.
```

<a id="sym-1684279"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 379 · function

```
boost::basic_formatter::basic_formatter(FunT const & fun,typename boost::disable_if_c<move_detail::is_rv<FunT>::value,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 379–381

```
379 Инициализирует — : m_Formatter(fun)
380 Пустое тело функции.
```

<a id="sym-1684280"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 385 · function

```
boost::basic_formatter::basic_formatter(FunT const & fun)
```

AST · строки 385–387

```
385 Инициализирует — : m_Formatter(fun)
386 Пустое тело функции.
```

<a id="sym-1684281"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 389 · function

```
boost::basic_formatter::basic_formatter(rv<FunT> & fun)
```

AST · строки 389–391

```
389 Инициализирует — : m_Formatter(fun)
390 Пустое тело функции.
```

<a id="sym-1684282"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 393 · function

```
boost::basic_formatter::basic_formatter(rv<FunT> const & fun)
```

AST · строки 393–395

```
393 Инициализирует — : m_Formatter(static_cast< FunT const& >(fun))
394 Пустое тело функции.
```

<a id="sym-1684283"></a>

## boost::basic_formatter::basic_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 396 · function

```
boost::basic_formatter::basic_formatter(rv<this_type> const & that)
```

AST · строки 396–398

```
396 Инициализирует — : m_Formatter(that.m_Formatter)
397 Пустое тело функции.
```

<a id="sym-1684284"></a>

## boost::basic_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 404 · function

```
basic_formatter & boost::basic_formatter::operator =(BOOST_RV_REF (this_type)that)
```

Границы Ctags · строки 404–408

```
406 Вызывает m_Formatter.swap(that.m_Formatter)
407 Возвращает *this
```

<a id="sym-1684285"></a>

## boost::basic_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 412 · function

```
basic_formatter & boost::basic_formatter::operator =(BOOST_COPY_ASSIGN_REF (this_type)that)
```

Границы Ctags · строки 412–416

```
414 Записывает в m_Formatter значение that.m_Formatter
415 Возвращает *this
```

<a id="sym-1684286"></a>

## boost::basic_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 422 · function

```
basic_formatter & boost::basic_formatter::operator =(FunT && fun)
```

Границы Ctags · строки 422–426

```
424 Вызывает this_type(boost::forward< FunT >(fun)).swap(*this)
425 Возвращает *this
```

<a id="sym-1684287"></a>

## boost::basic_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 430 · function

```
boost::disable_if_c<is_same<typename remove_cv<FunT>::type,this_type>::value,this_type &>::type boost::basic_formatter::operator =(FunT const & fun)
```

AST · строки 430–434

```
432 Вызывает this_type(fun).swap(*this)
433 Возвращает *this
```

<a id="sym-1684288"></a>

## boost::basic_formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 443 · function

```
result_type boost::basic_formatter::operator () (record_view const & rec,stream_type & strm) const
```

AST · строки 443–446

```
445 Вызывает m_Formatter(rec, expressions::aux::stream_ref< stream_type >(strm))
```

<a id="sym-1684289"></a>

## boost::basic_formatter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 451 · function

```
void boost::basic_formatter::reset()
```

AST · строки 451–454

```
453 Записывает в m_Formatter значение expressions::aux::message_formatter()
```

<a id="sym-1684290"></a>

## boost::basic_formatter::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 459 · function

```
void boost::basic_formatter::swap(basic_formatter & that)
```

Передаёт управление m_Formatter.swap с аргументами that.m_Formatter. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает m_Formatter.swap(that.m_Formatter)
```

<a id="sym-1684291"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatter.hpp, строка 466 · function

```
void boost::swap(basic_formatter<CharT> & left,basic_formatter<CharT> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает left.swap(right)
```

<a id="sym-1684292"></a>

## boost::expressions::aux::c_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 44 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::c_decorator_traits::get_patterns()
```

AST · строки 44–51

```
46 Объявляет — static const char* const patterns[] = { "\\", "\a", "\b", "\f", "\n", "\r", "\t", "\v", "'", "\"", "?" };
50 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684293"></a>

## boost::expressions::aux::c_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 52 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::c_decorator_traits::get_replacements()
```

AST · строки 52–59

```
54 Объявляет — static const char* const replacements[] = { "\\\\", "\\a", "\\b", "\\f", "\\n", "\\r", "\\t", "\\v", "\\'", "\\\"", "\\?" };
58 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684294"></a>

## boost::expressions::aux::c_decorator_traits::print_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 61 · function

```
std::size_t boost::expressions::aux::c_decorator_traits::print_escaped(char (& buf)[N],char c)
```

AST · строки 61–70

```
63 Объявляет — int n = boost::core::snprintf(buf, N, "\\x%.2X", static_cast< unsigned int >(static_cast< uint8_t >(c)));
64 Если (BOOST_UNLIKELY(n < 0))
66   Записывает в n значение 0
67   Записывает в buf[0] значение '\0'
69 Возвращает static_cast< unsigned int >(n) >= N ? N - 1 : static_cast< unsigned int >(n)
```

<a id="sym-1684295"></a>

## boost::expressions::aux::c_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 78 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::c_decorator_traits::get_patterns()
```

AST · строки 78–85

```
80 Объявляет — static const wchar_t* const patterns[] = { L"\\", L"\a", L"\b", L"\f", L"\n", L"\r", L"\t", L"\v", L"'", L"\"", L"?" };
84 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684296"></a>

## boost::expressions::aux::c_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 86 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::c_decorator_traits::get_replacements()
```

AST · строки 86–93

```
88 Объявляет — static const wchar_t* const replacements[] = { L"\\\\", L"\\a", L"\\b", L"\\f", L"\\n", L"\\r", L"\\t", L"\\v", L"\\'", L"\\\"", L"\\?" };
92 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684297"></a>

## boost::expressions::aux::c_decorator_traits::print_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 95 · function

```
std::size_t boost::expressions::aux::c_decorator_traits::print_escaped(wchar_t (& buf)[N],wchar_t c)
```

AST · строки 95–122

```
97 Объявляет — const wchar_t* format;
98 Объявляет — unsigned int val;
99 Если (sizeof(wchar_t) == 1)
101   Записывает в format значение L"\\x%.2X"
102   Записывает в val значение static_cast< uint8_t >(c)
104 Иначе
104   Если (sizeof(wchar_t) == 2)
106     Записывает в format значение L"\\x%.4X"
107     Записывает в val значение static_cast< uint16_t >(c)
109   Иначе
111     Записывает в format значение L"\\x%.8X"
112     Записывает в val значение static_cast< uint32_t >(c)
115 Объявляет — int n = boost::core::swprintf(buf, N, format, val);
116 Если (BOOST_UNLIKELY(n < 0))
118   Записывает в n значение 0
119   Записывает в buf[0] значение L'\0'
121 Возвращает static_cast< unsigned int >(n) >= N ? N - 1 : static_cast< unsigned int >(n)
```

<a id="sym-1684298"></a>

## boost::expressions::aux::c_decorator_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 132 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,pattern_replacer<char_type>> boost::expressions::aux::c_decorator_gen::operator [] (SubactorT const & subactor) const
```

AST · строки 132–140

```
134 Операция — typedef c_decorator_traits< char_type > traits_type;
135 Операция — typedef pattern_replacer< char_type > replacer_type;
136 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
137 Операция — typedef typename result_type::terminal_type terminal_type;
138 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type(traits_type::get_patterns(), traits_type::get_replacements())) }};
139 Возвращает result_type(act)
```

<a id="sym-1684299"></a>

## boost::expressions::make_c_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 167 · function

```
BOOST_FORCEINLINE aux::c_decorator_gen<CharT> boost::expressions::make_c_decor()
```

Границы Ctags · строки 167–170

```
169 Возвращает aux::c_decorator_gen< CharT >()
```

<a id="sym-1684300"></a>

## boost::expressions::c_ascii_pattern_replacer::c_ascii_pattern_replacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 198 · function

```
boost::expressions::c_ascii_pattern_replacer::c_ascii_pattern_replacer()
```

AST · строки 198–200

```
198 Инициализирует — : base_type(traits_type::get_patterns(), traits_type::get_replacements())
199 Пустое тело функции.
```

<a id="sym-1684301"></a>

## boost::expressions::c_ascii_pattern_replacer::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 203 · function

```
result_type boost::expressions::c_ascii_pattern_replacer::operator () (string_type & str,typename string_type::size_type start_pos=0) const
```

AST · строки 203–221

```
205 Вызывает base_type::operator() (str, start_pos)
207 Операция — typedef typename string_type::iterator string_iterator;
208 Цикл — for (string_iterator it = str.begin() + start_pos, end = str.end(); it != end; ++it)
210   Объявляет — char_type c = *it;
211   Если (c < 0x20 || c > 0x7e)
213     Объявляет — char_type buf[(std::numeric_limits< char_type >::digits + 3) / 4 + 3];
214     Объявляет — std::size_t n = traits_type::print_escaped(buf, c);
215     Объявляет — std::size_t pos = it - str.begin();
216     Вызывает str.replace(pos, 1, buf, n)
217     Записывает в it значение str.begin() + n - 1
218     Записывает в end значение str.end()
```

<a id="sym-1684302"></a>

## boost::expressions::aux::c_ascii_decorator_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 232 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,c_ascii_pattern_replacer<char_type>> boost::expressions::aux::c_ascii_decorator_gen::operator [] (SubactorT const & subactor) const
```

AST · строки 232–239

```
234 Операция — typedef c_ascii_pattern_replacer< char_type > replacer_type;
235 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
236 Операция — typedef typename result_type::terminal_type terminal_type;
237 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type()) }};
238 Возвращает result_type(act)
```

<a id="sym-1684303"></a>

## boost::expressions::make_c_ascii_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/c_decorator.hpp, строка 267 · function

```
BOOST_FORCEINLINE aux::c_ascii_decorator_gen<CharT> boost::expressions::make_c_ascii_decor()
```

Границы Ctags · строки 267–270

```
269 Возвращает aux::c_ascii_decorator_gen< CharT >()
```

<a id="sym-1684304"></a>

## boost::expressions::pattern_replacer::pattern_replacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 112 · function

```
boost::expressions::pattern_replacer::pattern_replacer(RangeT const & decorations,typename boost::enable_if_has_type<typename range_const_iterator<RangeT>::type,boost::log::aux::sfinae_dummy>::type=boost::log::aux::sfinae_dummy ())
```

AST · строки 112–137

```
119 Операция — typedef typename range_const_iterator< RangeT >::type iterator;
120 Цикл — for (iterator it = boost::begin(decorations), end_ = boost::end(decorations); it != end_; ++it)
122   Объявляет — string_lengths lens;
124   Операция — typedef typename aux::string_const_iterator< typename range_value< RangeT >::type::first_type >::type first_iterator;
125   Объявляет — first_iterator b = string_begin(it->first), e = string_end(it->first);
126   Записывает в lens.from_len значение static_cast< unsigned int >(std::distance(b, e))
127   Вызывает m_decoration_chars.append(b, e)
130   Операция — typedef typename aux::string_const_iterator< typename range_value< RangeT >::type::second_type >::type second_iterator;
131   Объявляет — second_iterator b = string_begin(it->second), e = string_end(it->second);
132   Записывает в lens.to_len значение static_cast< unsigned int >(std::distance(b, e))
133   Вызывает m_decoration_chars.append(b, e)
135   Вызывает m_string_lengths.push_back(lens)
```

<a id="sym-1684305"></a>

## boost::expressions::pattern_replacer::pattern_replacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 144 · function

```
boost::expressions::pattern_replacer::pattern_replacer(FromRangeT const & from,ToRangeT const & to)
```

AST · строки 144–171

```
146 Операция — typedef typename range_const_iterator< FromRangeT >::type iterator1;
147 Операция — typedef typename range_const_iterator< ToRangeT >::type iterator2;
148 Объявляет — iterator1 it1 = boost::begin(from), end1 = boost::end(from);
149 Объявляет — iterator2 it2 = boost::begin(to), end2 = boost::end(to);
150 Цикл — for (; it1 != end1 && it2 != end2; ++it1, ++it2)
152   Объявляет — string_lengths lens;
154   Операция — typedef typename aux::string_const_iterator< typename range_value< FromRangeT >::type >::type from_iterator;
155   Объявляет — from_iterator b = string_begin(*it1), e = string_end(*it1);
156   Записывает в lens.from_len значение static_cast< unsigned int >(std::distance(b, e))
157   Вызывает m_decoration_chars.append(b, e)
160   Операция — typedef typename aux::string_const_iterator< typename range_value< ToRangeT >::type >::type to_iterator;
161   Объявляет — to_iterator b = string_begin(*it2), e = string_end(*it2);
162   Записывает в lens.to_len значение static_cast< unsigned int >(std::distance(b, e))
163   Вызывает m_decoration_chars.append(b, e)
165   Вызывает m_string_lengths.push_back(lens)
169 Вызывает BOOST_ASSERT(it1 == end1)
170 Вызывает BOOST_ASSERT(it2 == end2)
```

<a id="sym-1684306"></a>

## boost::expressions::pattern_replacer::pattern_replacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 173 · function

```
boost::expressions::pattern_replacer::pattern_replacer(pattern_replacer const & that)
```

AST · строки 173–175

```
173 Инициализирует — : m_decoration_chars(that.m_decoration_chars), m_string_lengths(that.m_string_lengths)
174 Пустое тело функции.
```

<a id="sym-1684307"></a>

## boost::expressions::pattern_replacer::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 178 · function

```
result_type boost::expressions::pattern_replacer::operator () (string_type & str,typename string_type::size_type start_pos=0) const
```

AST · строки 178–194

```
180 Операция — typedef typename string_type::size_type size_type;
182 Объявляет — const char_type* from_chars = m_decoration_chars.c_str();
183 Цикл — for (typename string_lengths_list::const_iterator it = m_string_lengths.begin(), end = m_string_lengths.end(); it != end; ++it)
185   Объявляет — const unsigned int from_len = it->from_len, to_len = it->to_len;
186   Объявляет — const char_type* const to_chars = from_chars + from_len;
187   Цикл — for (size_type pos = str.find(from_chars, start_pos, from_len); pos != string_type::npos; pos = str.find(from_chars, pos, from_len))
189     Вызывает str.replace(pos, from_len, to_chars, to_len)
190     Обновляет pos операцией += с to_len
192   Записывает в from_chars значение to_chars + to_len
```

<a id="sym-1684308"></a>

## boost::expressions::pattern_replacer::string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 197 · function

```
char_type * boost::expressions::pattern_replacer::string_begin(char_type * p)
```

AST · строки 197–200

```
199 Возвращает p
```

<a id="sym-1684309"></a>

## boost::expressions::pattern_replacer::string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 201 · function

```
const char_type * boost::expressions::pattern_replacer::string_begin(const char_type * p)
```

AST · строки 201–204

```
203 Возвращает p
```

<a id="sym-1684310"></a>

## boost::expressions::pattern_replacer::string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 206 · function

```
range_const_iterator<RangeT>::type boost::expressions::pattern_replacer::string_begin(RangeT const & r)
```

Возвращает результат boost::begin с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает boost::begin(r)
```

<a id="sym-1684311"></a>

## boost::expressions::pattern_replacer::string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 211 · function

```
char_type * boost::expressions::pattern_replacer::string_end(char_type * p)
```

AST · строки 211–214

```
213 Возвращает p + std::char_traits< char_type >::length(p)
```

<a id="sym-1684312"></a>

## boost::expressions::pattern_replacer::string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 215 · function

```
const char_type * boost::expressions::pattern_replacer::string_end(const char_type * p)
```

AST · строки 215–218

```
217 Возвращает p + std::char_traits< char_type >::length(p)
```

<a id="sym-1684313"></a>

## boost::expressions::pattern_replacer::string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 220 · function

```
range_const_iterator<RangeT>::type boost::expressions::pattern_replacer::string_end(RangeT const & r)
```

Возвращает результат boost::end с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает boost::end(r)
```

<a id="sym-1684314"></a>

## boost::expressions::aux::char_decorator_output_terminal::char_decorator_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 279 · function

```
boost::expressions::aux::char_decorator_output_terminal::char_decorator_output_terminal(LeftT const & left,subactor_type const & sub,impl_type const & impl)
```

AST · строки 279–282

```
279 Инициализирует — : m_left(left), m_subactor(sub), m_impl(impl)
281 Пустое тело функции.
```

<a id="sym-1684315"></a>

## boost::expressions::aux::char_decorator_output_terminal::char_decorator_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 286 · function

```
boost::expressions::aux::char_decorator_output_terminal::char_decorator_output_terminal(char_decorator_output_terminal const & that)
```

AST · строки 286–289

```
286 Инициализирует — : m_left(that.m_left), m_subactor(that.m_subactor), m_impl(that.m_impl)
288 Пустое тело функции.
```

<a id="sym-1684316"></a>

## boost::expressions::aux::char_decorator_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 295 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::char_decorator_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 295–312

```
298 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
299 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
300 Вызывает strm.flush()
301 Объявляет — typename string_type::size_type const start_pos = strm.rdbuf()->storage()->size();
304 Вызывает phoenix::eval(m_subactor, ctx)
307 Вызывает strm.flush()
308 Вызывает m_impl(*strm.rdbuf()->storage(), start_pos)
309 Вызывает strm.rdbuf()->ensure_max_size()
311 Возвращает strm
```

<a id="sym-1684317"></a>

## boost::expressions::aux::char_decorator_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 318 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::char_decorator_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 318–335

```
321 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
322 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
323 Вызывает strm.flush()
324 Объявляет — typename string_type::size_type const start_pos = strm.rdbuf()->storage()->size();
327 Вызывает phoenix::eval(m_subactor, ctx)
330 Вызывает strm.flush()
331 Вызывает m_impl(*strm.rdbuf()->storage(), start_pos)
332 Вызывает strm.rdbuf()->ensure_max_size()
334 Возвращает strm
```

<a id="sym-1684318"></a>

## boost::expressions::char_decorator_terminal::char_decorator_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 390 · function

```
boost::expressions::char_decorator_terminal::char_decorator_terminal(subactor_type const & sub,impl_type const & impl)
```

AST · строки 390–392

```
390 Инициализирует — : m_subactor(sub), m_impl(impl)
391 Пустое тело функции.
```

<a id="sym-1684319"></a>

## boost::expressions::char_decorator_terminal::char_decorator_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 396 · function

```
boost::expressions::char_decorator_terminal::char_decorator_terminal(char_decorator_terminal const & that)
```

AST · строки 396–398

```
396 Инициализирует — : m_subactor(that.m_subactor), m_impl(that.m_impl)
397 Пустое тело функции.
```

<a id="sym-1684320"></a>

## boost::expressions::char_decorator_terminal::get_subactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 403 · function

```
subactor_type const & boost::expressions::char_decorator_terminal::get_subactor() const
```

Границы Ctags · строки 403–406

```
405 Возвращает m_subactor
```

<a id="sym-1684321"></a>

## boost::expressions::char_decorator_terminal::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 411 · function

```
impl_type const & boost::expressions::char_decorator_terminal::get_impl() const
```

Границы Ctags · строки 411–414

```
413 Возвращает m_impl
```

<a id="sym-1684322"></a>

## boost::expressions::char_decorator_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 420 · function

```
result_type boost::expressions::char_decorator_terminal::operator () (ContextT const & ctx)
```

AST · строки 420–446

```
422 Объявляет — string_type str;
423 Объявляет — stream_type strm(str);
426 Операция — typedef phoenix::vector3< subactor_type*, typename fusion::result_of::at_c< typename remove_cv< typename remove_reference< typename phoenix::result_of::env< ContextT const& >::type >::type >::type::args_type, 0 >::type, stream_type& > env_type;
438 Объявляет — env_type env = { boost::addressof(m_subactor), fusion::at_c< 0 >(phoenix::env(ctx).args()), strm };
439 Вызывает phoenix::eval(m_subactor, phoenix::make_context(env, phoenix::actions(ctx)))
442 Вызывает strm.flush()
443 Вызывает m_impl(*strm.rdbuf()->storage())
445 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684323"></a>

## boost::expressions::char_decorator_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 452 · function

```
result_type boost::expressions::char_decorator_terminal::operator () (ContextT const & ctx) const
```

AST · строки 452–478

```
454 Объявляет — string_type str;
455 Объявляет — stream_type strm(str);
458 Операция — typedef phoenix::vector3< const subactor_type*, typename fusion::result_of::at_c< typename remove_cv< typename remove_reference< typename phoenix::result_of::env< ContextT const& >::type >::type >::type::args_type, 0 >::type, stream_type& > env_type;
470 Объявляет — env_type env = { boost::addressof(m_subactor), fusion::at_c< 0 >(phoenix::env(ctx).args()), strm };
471 Вызывает phoenix::eval(m_subactor, phoenix::make_context(env, phoenix::actions(ctx)))
474 Вызывает strm.flush()
475 Вызывает m_impl(*strm.rdbuf()->storage())
477 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684324"></a>

## boost::expressions::char_decorator_actor::char_decorator_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 501 · function

```
boost::expressions::char_decorator_actor::char_decorator_actor(base_type const & act)
```

AST · строки 501–503

```
501 Инициализирует — : base_type(act)
502 Пустое тело функции.
```

<a id="sym-1684325"></a>

## boost::expressions::char_decorator_actor::get_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 506 · function

```
terminal_type const & boost::expressions::char_decorator_actor::get_terminal() const
```

Границы Ctags · строки 506–509

```
508 Возвращает this->proto_expr_.child0
```

<a id="sym-1684326"></a>

## boost::expressions::aux::char_decorator_gen1::char_decorator_gen1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 540 · function

```
boost::expressions::aux::char_decorator_gen1::char_decorator_gen1(RangeT const & decorations)
```

AST · строки 540–542

```
540 Инициализирует — : m_decorations(decorations)
541 Пустое тело функции.
```

<a id="sym-1684327"></a>

## boost::expressions::aux::char_decorator_gen1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 545 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,pattern_replacer<char_type>> boost::expressions::aux::char_decorator_gen1::operator [] (SubactorT const & subactor) const
```

AST · строки 545–552

```
547 Операция — typedef pattern_replacer< char_type > replacer_type;
548 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
549 Операция — typedef typename result_type::terminal_type terminal_type;
550 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type(m_decorations)) }};
551 Возвращает result_type(act)
```

<a id="sym-1684328"></a>

## boost::expressions::aux::char_decorator_gen2::char_decorator_gen2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 566 · function

```
boost::expressions::aux::char_decorator_gen2::char_decorator_gen2(FromRangeT const & from,ToRangeT const & to)
```

AST · строки 566–568

```
566 Инициализирует — : m_from(from), m_to(to)
567 Пустое тело функции.
```

<a id="sym-1684329"></a>

## boost::expressions::aux::char_decorator_gen2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 571 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,pattern_replacer<from_char_type>> boost::expressions::aux::char_decorator_gen2::operator [] (SubactorT const & subactor) const
```

AST · строки 571–578

```
573 Операция — typedef pattern_replacer< from_char_type > replacer_type;
574 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
575 Операция — typedef typename result_type::terminal_type terminal_type;
576 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type(m_from, m_to)) }};
577 Возвращает result_type(act)
```

<a id="sym-1684330"></a>

## boost::expressions::char_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 591 · function

```
BOOST_FORCEINLINE aux::char_decorator_gen1<RangeT> boost::expressions::char_decor(RangeT const & decorations)
```

Границы Ctags · строки 591–594

```
593 Возвращает aux::char_decorator_gen1< RangeT >(decorations)
```

<a id="sym-1684331"></a>

## boost::expressions::char_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/char_decorator.hpp, строка 607 · function

```
BOOST_FORCEINLINE aux::char_decorator_gen2<FromRangeT,ToRangeT> boost::expressions::char_decor(FromRangeT const & from,ToRangeT const & to)
```

Границы Ctags · строки 607–610

```
609 Возвращает aux::char_decorator_gen2< FromRangeT, ToRangeT >(from, to)
```

<a id="sym-1684332"></a>

## boost::expressions::aux::csv_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 43 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::csv_decorator_traits::get_patterns()
```

AST · строки 43–50

```
45 Объявляет — static const char* const patterns[] = { "\"" };
49 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684333"></a>

## boost::expressions::aux::csv_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 51 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::csv_decorator_traits::get_replacements()
```

AST · строки 51–58

```
53 Объявляет — static const char* const replacements[] = { "\"\"" };
57 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684334"></a>

## boost::expressions::aux::csv_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 66 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::csv_decorator_traits::get_patterns()
```

AST · строки 66–73

```
68 Объявляет — static const wchar_t* const patterns[] = { L"\"" };
72 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684335"></a>

## boost::expressions::aux::csv_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 74 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::csv_decorator_traits::get_replacements()
```

AST · строки 74–81

```
76 Объявляет — static const wchar_t* const replacements[] = { L"\"\"" };
80 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684336"></a>

## boost::expressions::aux::csv_decorator_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 91 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,pattern_replacer<char_type>> boost::expressions::aux::csv_decorator_gen::operator [] (SubactorT const & subactor) const
```

AST · строки 91–99

```
93 Операция — typedef csv_decorator_traits< char_type > traits_type;
94 Операция — typedef pattern_replacer< char_type > replacer_type;
95 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
96 Операция — typedef typename result_type::terminal_type terminal_type;
97 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type(traits_type::get_patterns(), traits_type::get_replacements())) }};
98 Возвращает result_type(act)
```

<a id="sym-1684337"></a>

## boost::expressions::make_csv_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/csv_decorator.hpp, строка 127 · function

```
BOOST_FORCEINLINE aux::csv_decorator_gen<CharT> boost::expressions::make_csv_decor()
```

Границы Ctags · строки 127–130

```
129 Возвращает aux::csv_decorator_gen< CharT >()
```

<a id="sym-1684338"></a>

## boost::expressions::format_date_time_terminal::format_date_time_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 95 · function

```
boost::expressions::format_date_time_terminal::format_date_time_terminal(attribute_name const & name,fallback_policy const & fallback,string_type const & format)
```

AST · строки 95–98

```
95 Инициализирует — : m_name(name), m_formatter(formatter_generator::parse(format)), m_visitor_invoker(fallback)
97 Пустое тело функции.
```

<a id="sym-1684339"></a>

## boost::expressions::format_date_time_terminal::format_date_time_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 100 · function

```
boost::expressions::format_date_time_terminal::format_date_time_terminal(format_date_time_terminal const & that)
```

AST · строки 100–103

```
100 Инициализирует — : m_name(that.m_name), m_formatter(that.m_formatter), m_visitor_invoker(that.m_visitor_invoker)
102 Пустое тело функции.
```

<a id="sym-1684340"></a>

## boost::expressions::format_date_time_terminal::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 106 · function

```
attribute_name boost::expressions::format_date_time_terminal::get_name() const
```

AST · строки 106–109

```
108 Возвращает m_name
```

<a id="sym-1684341"></a>

## boost::expressions::format_date_time_terminal::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 112 · function

```
fallback_policy const & boost::expressions::format_date_time_terminal::get_fallback_policy() const
```

Возвращает результат m_visitor_invoker.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–115

```
114 Возвращает m_visitor_invoker.get_fallback_policy()
```

<a id="sym-1684342"></a>

## boost::expressions::format_date_time_terminal::get_formatter_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 118 · function

```
formatter_function_type const & boost::expressions::format_date_time_terminal::get_formatter_function() const
```

Границы Ctags · строки 118–121

```
120 Возвращает m_formatter
```

<a id="sym-1684343"></a>

## boost::expressions::format_date_time_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 125 · function

```
result_type boost::expressions::format_date_time_terminal::operator () (ContextT const & ctx)
```

AST · строки 125–132

```
127 Объявляет — string_type str;
128 Объявляет — stream_type strm(str);
129 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< formatter_function_type&, stream_type& >(m_formatter, strm))
130 Вызывает strm.flush()
131 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684344"></a>

## boost::expressions::format_date_time_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 136 · function

```
result_type boost::expressions::format_date_time_terminal::operator () (ContextT const & ctx) const
```

AST · строки 136–143

```
138 Объявляет — string_type str;
139 Объявляет — stream_type strm(str);
140 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< formatter_function_type const&, stream_type& >(m_formatter, strm))
141 Вызывает strm.flush()
142 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684345"></a>

## boost::expressions::format_date_time_actor::format_date_time_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 172 · function

```
boost::expressions::format_date_time_actor::format_date_time_actor(base_type const & act)
```

AST · строки 172–174

```
172 Инициализирует — : base_type(act)
173 Пустое тело функции.
```

<a id="sym-1684346"></a>

## boost::expressions::format_date_time_actor::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 179 · function

```
attribute_name boost::expressions::format_date_time_actor::get_name() const
```

Возвращает результат this->proto_expr_.child0.get_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает this->proto_expr_.child0.get_name()
```

<a id="sym-1684347"></a>

## boost::expressions::format_date_time_actor::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 187 · function

```
fallback_policy const & boost::expressions::format_date_time_actor::get_fallback_policy() const
```

Возвращает результат this->proto_expr_.child0.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–190

```
189 Возвращает this->proto_expr_.child0.get_fallback_policy()
```

<a id="sym-1684348"></a>

## boost::expressions::format_date_time_actor::get_formatter_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 195 · function

```
formatter_function_type const & boost::expressions::format_date_time_actor::get_formatter_function() const
```

Возвращает результат this->proto_expr_.child0.get_formatter_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–198

```
197 Возвращает this->proto_expr_.child0.get_formatter_function()
```

<a id="sym-1684349"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 227 · function

```
BOOST_FORCEINLINE format_date_time_actor<AttributeValueT,fallback_to_none,CharT> boost::expressions::format_date_time(attribute_name const & name,const CharT * format)
```

AST · строки 227–233

```
229 Операция — typedef format_date_time_actor< AttributeValueT, fallback_to_none, CharT > actor_type;
230 Операция — typedef typename actor_type::terminal_type terminal_type;
231 Объявляет — typename actor_type::base_type act = {{ terminal_type(name, fallback_to_none(), format) }};
232 Возвращает actor_type(act)
```

<a id="sym-1684350"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 243 · function

```
BOOST_FORCEINLINE format_date_time_actor<AttributeValueT,fallback_to_none,CharT> boost::expressions::format_date_time(attribute_name const & name,std::basic_string<CharT> const & format)
```

AST · строки 243–249

```
245 Операция — typedef format_date_time_actor< AttributeValueT, fallback_to_none, CharT > actor_type;
246 Операция — typedef typename actor_type::terminal_type terminal_type;
247 Объявляет — typename actor_type::base_type act = {{ terminal_type(name, fallback_to_none(), format) }};
248 Возвращает actor_type(act)
```

<a id="sym-1684351"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 260 · function

```
BOOST_FORCEINLINE format_date_time_actor<typename DescriptorT::value_type,fallback_to_none,CharT,ActorT> boost::expressions::format_date_time(attribute_keyword<DescriptorT,ActorT> const & keyword,const CharT * format)
```

AST · строки 260–266

```
262 Операция — typedef format_date_time_actor< typename DescriptorT::value_type, fallback_to_none, CharT, ActorT > actor_type;
263 Операция — typedef typename actor_type::terminal_type terminal_type;
264 Объявляет — typename actor_type::base_type act = {{ terminal_type(keyword.get_name(), fallback_to_none(), format) }};
265 Возвращает actor_type(act)
```

<a id="sym-1684352"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 277 · function

```
BOOST_FORCEINLINE format_date_time_actor<typename DescriptorT::value_type,fallback_to_none,CharT,ActorT> boost::expressions::format_date_time(attribute_keyword<DescriptorT,ActorT> const & keyword,std::basic_string<CharT> const & format)
```

AST · строки 277–283

```
279 Операция — typedef format_date_time_actor< typename DescriptorT::value_type, fallback_to_none, CharT, ActorT > actor_type;
280 Операция — typedef typename actor_type::terminal_type terminal_type;
281 Объявляет — typename actor_type::base_type act = {{ terminal_type(keyword.get_name(), fallback_to_none(), format) }};
282 Возвращает actor_type(act)
```

<a id="sym-1684353"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 294 · function

```
BOOST_FORCEINLINE format_date_time_actor<T,FallbackPolicyT,CharT,ActorT> boost::expressions::format_date_time(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,const CharT * format)
```

AST · строки 294–300

```
296 Операция — typedef format_date_time_actor< T, FallbackPolicyT, CharT, ActorT > actor_type;
297 Операция — typedef typename actor_type::terminal_type terminal_type;
298 Объявляет — typename actor_type::base_type act = {{ terminal_type(placeholder.get_name(), placeholder.get_fallback_policy(), format) }};
299 Возвращает actor_type(act)
```

<a id="sym-1684354"></a>

## boost::expressions::format_date_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/date_time.hpp, строка 311 · function

```
BOOST_FORCEINLINE format_date_time_actor<T,FallbackPolicyT,CharT,ActorT> boost::expressions::format_date_time(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,std::basic_string<CharT> const & format)
```

AST · строки 311–317

```
313 Операция — typedef format_date_time_actor< T, FallbackPolicyT, CharT, ActorT > actor_type;
314 Операция — typedef typename actor_type::terminal_type terminal_type;
315 Объявляет — typename actor_type::base_type act = {{ terminal_type(placeholder.get_name(), placeholder.get_fallback_policy(), format) }};
316 Возвращает actor_type(act)
```

<a id="sym-1684355"></a>

## boost::expressions::format_terminal::format_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/format.hpp, строка 68 · function

```
boost::expressions::format_terminal::format_terminal(const char_type * format)
```

AST · строки 68–68

```
68 Инициализирует — : m_format(format)
68 Пустое тело функции.
```

<a id="sym-1684356"></a>

## boost::expressions::format_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/format.hpp, строка 72 · function

```
result_type boost::expressions::format_terminal::operator () (ContextT const & ctx) const
```

AST · строки 72–75

```
74 Возвращает m_format.make_pump(fusion::at_c< 1 >(phoenix::env(ctx).args()))
```

<a id="sym-1684357"></a>

## boost::expressions::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/format.hpp, строка 85 · function

```
BOOST_FORCEINLINE phoenix::actor<format_terminal<CharT>> boost::expressions::format(const CharT * fmt)
```

Границы Ctags · строки 85–90

```
87 Операция — typedef format_terminal< CharT > terminal_type;
88 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(fmt) }};
89 Возвращает act
```

<a id="sym-1684358"></a>

## boost::expressions::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/format.hpp, строка 97 · function

```
BOOST_FORCEINLINE phoenix::actor<format_terminal<CharT>> boost::expressions::format(std::basic_string<CharT,TraitsT,AllocatorT> const & fmt)
```

Границы Ctags · строки 97–102

```
99 Операция — typedef format_terminal< CharT > terminal_type;
100 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(fmt.c_str()) }};
101 Возвращает act
```

<a id="sym-1684359"></a>

## boost::expressions::aux::if_output_terminal::if_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 81 · function

```
boost::expressions::aux::if_output_terminal::if_output_terminal(LeftT const & left,CondT const & cond,ThenT const & then_)
```

AST · строки 81–83

```
81 Инициализирует — : m_left(left), m_cond(cond), m_then(then_)
82 Пустое тело функции.
```

<a id="sym-1684360"></a>

## boost::expressions::aux::if_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 87 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::if_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 87–94

```
89 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
90 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
91 Если (phoenix::eval(m_cond, ctx))
92   Вызывает phoenix::eval(m_then, ctx)
93 Возвращает strm
```

<a id="sym-1684361"></a>

## boost::expressions::aux::if_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 98 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::if_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 98–105

```
100 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
101 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
102 Если (phoenix::eval(m_cond, ctx))
103   Вызывает phoenix::eval(m_then, ctx)
104 Возвращает strm
```

<a id="sym-1684362"></a>

## boost::expressions::aux::if_else_output_terminal::if_else_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 150 · function

```
boost::expressions::aux::if_else_output_terminal::if_else_output_terminal(LeftT const & left,CondT const & cond,ThenT const & then_,ElseT const & else_)
```

AST · строки 150–152

```
150 Инициализирует — : m_left(left), m_cond(cond), m_then(then_), m_else(else_)
151 Пустое тело функции.
```

<a id="sym-1684363"></a>

## boost::expressions::aux::if_else_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 156 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::if_else_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 156–165

```
158 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
159 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
160 Если (phoenix::eval(m_cond, ctx))
161   Вызывает phoenix::eval(m_then, ctx)
162 Иначе
163   Вызывает phoenix::eval(m_else, ctx)
164 Возвращает strm
```

<a id="sym-1684364"></a>

## boost::expressions::aux::if_else_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 169 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::if_else_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 169–178

```
171 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
172 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
173 Если (phoenix::eval(m_cond, ctx))
174   Вызывает phoenix::eval(m_then, ctx)
175 Иначе
176   Вызывает phoenix::eval(m_else, ctx)
177 Возвращает strm
```

<a id="sym-1684365"></a>

## boost::expressions::aux::if_then_else_gen::if_then_else_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 191 · function

```
boost::expressions::aux::if_then_else_gen::if_then_else_gen(CondT const & cond,ThenT const & then_,ElseT const & else_)
```

AST · строки 191–193

```
191 Инициализирует — : m_cond(cond), m_then(then_), m_else(else_)
192 Пустое тело функции.
```

<a id="sym-1684366"></a>

## boost::expressions::aux::if_then_gen::else_gen::else_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 222 · function

```
boost::expressions::aux::if_then_gen::else_gen::else_gen(CondT const & cond,ThenT const & then_)
```

AST · строки 222–224

```
222 Инициализирует — : m_cond(cond), m_then(then_)
223 Пустое тело функции.
```

<a id="sym-1684367"></a>

## boost::expressions::aux::if_then_gen::else_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 227 · function

```
BOOST_FORCEINLINE if_then_else_gen<CondT,ThenT,ElseT> boost::expressions::aux::if_then_gen::else_gen::operator [] (ElseT const & el)
```

AST · строки 227–230

```
229 Возвращает if_then_else_gen< CondT, ThenT, ElseT >(m_cond, m_then, el)
```

<a id="sym-1684368"></a>

## boost::expressions::aux::if_then_gen::if_then_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 234 · function

```
boost::expressions::aux::if_then_gen::if_then_gen(CondT const & cond,ThenT const & then_)
```

AST · строки 234–234

```
234 Инициализирует — : else_(cond, then_)
234 Пустое тело функции.
```

<a id="sym-1684369"></a>

## boost::expressions::aux::if_gen::if_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 262 · function

```
boost::expressions::aux::if_gen::if_gen(CondT const & cond)
```

AST · строки 262–264

```
262 Инициализирует — : m_cond(cond)
263 Пустое тело функции.
```

<a id="sym-1684370"></a>

## boost::expressions::aux::if_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 267 · function

```
BOOST_FORCEINLINE if_then_gen<CondT,ThenT> boost::expressions::aux::if_gen::operator [] (ThenT const & then_) const
```

AST · строки 267–270

```
269 Возвращает if_then_gen< CondT, ThenT >(m_cond, then_)
```

<a id="sym-1684371"></a>

## boost::expressions::if_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/if.hpp, строка 282 · function

```
BOOST_FORCEINLINE aux::if_gen<CondT> boost::expressions::if_(CondT const & cond)
```

Границы Ctags · строки 282–285

```
284 Возвращает aux::if_gen< CondT >(cond)
```

<a id="sym-1684372"></a>

## boost::expressions::aux::max_size_decorator_output_terminal::max_size_decorator_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 103 · function

```
boost::expressions::aux::max_size_decorator_output_terminal::max_size_decorator_output_terminal(LeftT const & left,subactor_type const & sub,size_type max_size,string_type const & overflow_marker=string_type ())
```

AST · строки 103–107

```
103 Инициализирует — : m_left(left), m_subactor(sub), m_max_size(max_size), m_overflow_marker(overflow_marker)
106 Вызывает BOOST_ASSERT(overflow_marker.size() <= max_size)
```

<a id="sym-1684373"></a>

## boost::expressions::aux::max_size_decorator_output_terminal::max_size_decorator_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 111 · function

```
boost::expressions::aux::max_size_decorator_output_terminal::max_size_decorator_output_terminal(max_size_decorator_output_terminal const & that)
```

AST · строки 111–114

```
111 Инициализирует — : m_left(that.m_left), m_subactor(that.m_subactor), m_max_size(that.m_max_size), m_overflow_marker(that.m_overflow_marker)
113 Пустое тело функции.
```

<a id="sym-1684374"></a>

## boost::expressions::aux::max_size_decorator_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 120 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::max_size_decorator_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 120–171

```
123 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
124 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
125 Вызывает strm.flush()
127 Если (!strm.rdbuf()->storage_overflow())
129   Объявляет — const size_type old_max_size = strm.rdbuf()->max_size();
130   Объявляет — const size_type start_pos = strm.rdbuf()->storage()->size(), max_size_left = strm.rdbuf()->storage()->max_size() - start_pos;
131   Вызывает strm.rdbuf()->max_size(start_pos + (m_max_size <= max_size_left ? m_max_size : max_size_left))
133   Защищённый блок — try
136     Вызывает phoenix::eval(m_subactor, ctx)
139     Вызывает strm.flush()
141     Если (strm.rdbuf()->storage_overflow())
143       Если (!m_overflow_marker.empty())
146         Вызывает strm.rdbuf()->max_size(strm.rdbuf()->max_size() - m_overflow_marker.size())
149         Вызывает strm.rdbuf()->max_size(strm.rdbuf()->storage()->max_size())
150         Вызывает strm.rdbuf()->storage_overflow(false)
151         Вызывает strm.rdbuf()->append(m_overflow_marker.data(), m_overflow_marker.size())
153       Иначе
155         Вызывает strm.rdbuf()->storage_overflow(false)
160     Вызывает strm.rdbuf()->max_size(old_max_size)
162     Обработчик исключения — catch (...)
164       Вызывает strm.rdbuf()->storage_overflow(false)
165       Вызывает strm.rdbuf()->max_size(old_max_size)
166       Выбрасывает исключение — throw;
170 Возвращает strm
```

<a id="sym-1684375"></a>

## boost::expressions::aux::max_size_decorator_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 177 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::max_size_decorator_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 177–228

```
180 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
181 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
182 Вызывает strm.flush()
184 Если (!strm.rdbuf()->storage_overflow())
186   Объявляет — const size_type old_max_size = strm.rdbuf()->max_size();
187   Объявляет — const size_type start_pos = strm.rdbuf()->storage()->size(), max_size_left = strm.rdbuf()->storage()->max_size() - start_pos;
188   Вызывает strm.rdbuf()->max_size(start_pos + (m_max_size <= max_size_left ? m_max_size : max_size_left))
190   Защищённый блок — try
193     Вызывает phoenix::eval(m_subactor, ctx)
196     Вызывает strm.flush()
198     Если (strm.rdbuf()->storage_overflow())
200       Если (!m_overflow_marker.empty())
203         Вызывает strm.rdbuf()->max_size(strm.rdbuf()->max_size() - m_overflow_marker.size())
206         Вызывает strm.rdbuf()->max_size(strm.rdbuf()->storage()->max_size())
207         Вызывает strm.rdbuf()->storage_overflow(false)
208         Вызывает strm.rdbuf()->append(m_overflow_marker.data(), m_overflow_marker.size())
210       Иначе
212         Вызывает strm.rdbuf()->storage_overflow(false)
217     Вызывает strm.rdbuf()->max_size(old_max_size)
219     Обработчик исключения — catch (...)
221       Вызывает strm.rdbuf()->storage_overflow(false)
222       Вызывает strm.rdbuf()->max_size(old_max_size)
223       Выбрасывает исключение — throw;
227 Возвращает strm
```

<a id="sym-1684376"></a>

## boost::expressions::max_size_decorator_terminal::max_size_decorator_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 284 · function

```
boost::expressions::max_size_decorator_terminal::max_size_decorator_terminal(subactor_type const & sub,size_type max_size,string_type const & overflow_marker=string_type ())
```

AST · строки 284–288

```
284 Инициализирует — : m_subactor(sub), m_max_size(max_size), m_overflow_marker(overflow_marker)
287 Вызывает BOOST_ASSERT(overflow_marker.size() <= max_size)
```

<a id="sym-1684377"></a>

## boost::expressions::max_size_decorator_terminal::max_size_decorator_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 292 · function

```
boost::expressions::max_size_decorator_terminal::max_size_decorator_terminal(max_size_decorator_terminal const & that)
```

AST · строки 292–295

```
292 Инициализирует — : m_subactor(that.m_subactor), m_max_size(that.m_max_size), m_overflow_marker(that.m_overflow_marker)
294 Пустое тело функции.
```

<a id="sym-1684378"></a>

## boost::expressions::max_size_decorator_terminal::get_subactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 300 · function

```
subactor_type const & boost::expressions::max_size_decorator_terminal::get_subactor() const
```

Границы Ctags · строки 300–303

```
302 Возвращает m_subactor
```

<a id="sym-1684379"></a>

## boost::expressions::max_size_decorator_terminal::get_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 308 · function

```
size_type boost::expressions::max_size_decorator_terminal::get_max_size() const
```

AST · строки 308–311

```
310 Возвращает m_max_size
```

<a id="sym-1684380"></a>

## boost::expressions::max_size_decorator_terminal::get_overflow_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 316 · function

```
string_type const & boost::expressions::max_size_decorator_terminal::get_overflow_marker() const
```

Границы Ctags · строки 316–319

```
318 Возвращает m_overflow_marker
```

<a id="sym-1684381"></a>

## boost::expressions::max_size_decorator_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 325 · function

```
result_type boost::expressions::max_size_decorator_terminal::operator () (ContextT const & ctx)
```

AST · строки 325–360

```
327 Объявляет — string_type str;
328 Объявляет — stream_type strm(str);
329 Вызывает strm.rdbuf()->max_size(m_max_size)
332 Операция — typedef phoenix::vector3< subactor_type*, typename fusion::result_of::at_c< typename remove_cv< typename remove_reference< typename phoenix::result_of::env< ContextT const& >::type >::type >::type::args_type, 0 >::type, stream_type& > env_type;
344 Объявляет — env_type env = { boost::addressof(m_subactor), fusion::at_c< 0 >(phoenix::env(ctx).args()), strm };
345 Вызывает phoenix::eval(m_subactor, phoenix::make_context(env, phoenix::actions(ctx)))
348 Вызывает strm.flush()
350 Если (strm.rdbuf()->storage_overflow() && !m_overflow_marker.empty())
352   Вызывает strm.rdbuf()->max_size(strm.rdbuf()->max_size() - m_overflow_marker.size())
353   Вызывает strm.rdbuf()->max_size(str.max_size())
354   Вызывает strm.rdbuf()->storage_overflow(false)
355   Вызывает strm.rdbuf()->append(m_overflow_marker.data(), m_overflow_marker.size())
356   Вызывает strm.flush()
359 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684382"></a>

## boost::expressions::max_size_decorator_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 366 · function

```
result_type boost::expressions::max_size_decorator_terminal::operator () (ContextT const & ctx) const
```

AST · строки 366–401

```
368 Объявляет — string_type str;
369 Объявляет — stream_type strm(str);
370 Вызывает strm.rdbuf()->max_size(m_max_size)
373 Операция — typedef phoenix::vector3< const subactor_type*, typename fusion::result_of::at_c< typename remove_cv< typename remove_reference< typename phoenix::result_of::env< ContextT const& >::type >::type >::type::args_type, 0 >::type, stream_type& > env_type;
385 Объявляет — env_type env = { boost::addressof(m_subactor), fusion::at_c< 0 >(phoenix::env(ctx).args()), strm };
386 Вызывает phoenix::eval(m_subactor, phoenix::make_context(env, phoenix::actions(ctx)))
389 Вызывает strm.flush()
391 Если (strm.rdbuf()->storage_overflow())
393   Вызывает strm.rdbuf()->max_size(strm.rdbuf()->max_size() - m_overflow_marker.size())
394   Вызывает strm.rdbuf()->max_size(str.max_size())
395   Вызывает strm.rdbuf()->storage_overflow(false)
396   Вызывает strm.rdbuf()->append(m_overflow_marker.data(), m_overflow_marker.size())
397   Вызывает strm.flush()
400 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684383"></a>

## boost::expressions::max_size_decorator_actor::max_size_decorator_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 424 · function

```
boost::expressions::max_size_decorator_actor::max_size_decorator_actor(base_type const & act)
```

AST · строки 424–426

```
424 Инициализирует — : base_type(act)
425 Пустое тело функции.
```

<a id="sym-1684384"></a>

## boost::expressions::max_size_decorator_actor::get_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 429 · function

```
terminal_type const & boost::expressions::max_size_decorator_actor::get_terminal() const
```

Границы Ctags · строки 429–432

```
431 Возвращает this->proto_expr_.child0
```

<a id="sym-1684385"></a>

## boost::expressions::aux::max_size_decorator_gen::max_size_decorator_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 468 · function

```
boost::expressions::aux::max_size_decorator_gen::max_size_decorator_gen(size_type max_size,string_type const & overflow_marker=string_type ())
```

AST · строки 468–472

```
468 Инициализирует — : m_max_size(max_size), m_overflow_marker(overflow_marker)
471 Вызывает BOOST_ASSERT(overflow_marker.size() <= max_size)
```

<a id="sym-1684386"></a>

## boost::expressions::aux::max_size_decorator_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 475 · function

```
BOOST_FORCEINLINE max_size_decorator_actor<SubactorT,char_type> boost::expressions::aux::max_size_decorator_gen::operator [] (SubactorT const & subactor) const
```

AST · строки 475–481

```
477 Операция — typedef max_size_decorator_actor< SubactorT, char_type > result_type;
478 Операция — typedef typename result_type::terminal_type terminal_type;
479 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, m_max_size, m_overflow_marker) }};
480 Возвращает result_type(act)
```

<a id="sym-1684387"></a>

## boost::expressions::max_size_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 493 · function

```
BOOST_FORCEINLINE aux::max_size_decorator_gen<CharT> boost::expressions::max_size_decor(std::size_t max_size)
```

Границы Ctags · строки 493–496

```
495 Возвращает aux::max_size_decorator_gen< CharT >(max_size)
```

<a id="sym-1684388"></a>

## boost::expressions::max_size_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 509 · function

```
BOOST_FORCEINLINE aux::max_size_decorator_gen<CharT> boost::expressions::max_size_decor(std::size_t max_size,const CharT * overflow_marker)
```

Границы Ctags · строки 509–512

```
511 Возвращает aux::max_size_decorator_gen< CharT >(max_size, overflow_marker)
```

<a id="sym-1684389"></a>

## boost::expressions::max_size_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/max_size_decorator.hpp, строка 524 · function

```
BOOST_FORCEINLINE aux::max_size_decorator_gen<CharT> boost::expressions::max_size_decor(std::size_t max_size,std::basic_string<CharT> const & overflow_marker)
```

Границы Ctags · строки 524–527

```
526 Возвращает aux::max_size_decorator_gen< CharT >(max_size, overflow_marker)
```

<a id="sym-1684390"></a>

## boost::expressions::aux::parse_named_scope_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 78 · prototype

```
BOOST_LOG_API boost::log::aux::light_function<void (basic_formatting_ostream<char> &,attributes::named_scope::value_type::value_type const &)> boost::expressions::aux::parse_named_scope_format(const char * begin,const char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684391"></a>

## boost::expressions::aux::parse_named_scope_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 84 · prototype

```
BOOST_LOG_API boost::log::aux::light_function<void (basic_formatting_ostream<wchar_t> &,attributes::named_scope::value_type::value_type const &)> boost::expressions::aux::parse_named_scope_format(const wchar_t * begin,const wchar_t * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684392"></a>

## boost::expressions::aux::parse_named_scope_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 90 · function

```
boost::log::aux::light_function<void (basic_formatting_ostream<CharT> &,attributes::named_scope::value_type::value_type const &)> boost::expressions::aux::parse_named_scope_format(const CharT * format)
```

AST · строки 90–93

```
92 Возвращает parse_named_scope_format(format, format + std::char_traits< CharT >::length(format))
```

<a id="sym-1684393"></a>

## boost::expressions::aux::parse_named_scope_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 98 · function

```
boost::log::aux::light_function<void (basic_formatting_ostream<CharT> &,attributes::named_scope::value_type::value_type const &)> boost::expressions::aux::parse_named_scope_format(std::basic_string<CharT,TraitsT,AllocatorT> const & format)
```

AST · строки 98–102

```
100 Объявляет — const CharT* p = format.c_str();
101 Возвращает parse_named_scope_format(p, p + format.size())
```

<a id="sym-1684394"></a>

## boost::expressions::aux::parse_named_scope_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 107 · function

```
boost::log::aux::light_function<void (basic_formatting_ostream<CharT> &,attributes::named_scope::value_type::value_type const &)> boost::expressions::aux::parse_named_scope_format(basic_string_literal<CharT,TraitsT> const & format)
```

AST · строки 107–111

```
109 Объявляет — const CharT* p = format.c_str();
110 Возвращает parse_named_scope_format(p, p + format.size())
```

<a id="sym-1684395"></a>

## boost::expressions::aux::format_named_scope_impl::format_named_scope_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 147 · function

```
boost::expressions::aux::format_named_scope_impl::format_named_scope_impl(element_formatter_type const & element_formatter,string_type const & delimiter,string_type const & incomplete_marker,string_type const & empty_marker,value_type::size_type depth,scope_iteration_direction direction)
```

AST · строки 147–163

```
155 Инициализирует — : m_element_formatter(element_formatter), m_delimiter(delimiter), m_incomplete_marker(incomplete_marker), m_empty_marker(empty_marker), m_depth(depth), m_direction(direction)
162 Пустое тело функции.
```

<a id="sym-1684396"></a>

## boost::expressions::aux::format_named_scope_impl::format_named_scope_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 165 · function

```
boost::expressions::aux::format_named_scope_impl::format_named_scope_impl(format_named_scope_impl const & that)
```

AST · строки 165–173

```
165 Инициализирует — : m_element_formatter(that.m_element_formatter), m_delimiter(that.m_delimiter), m_incomplete_marker(that.m_incomplete_marker), m_empty_marker(that.m_empty_marker), m_depth(that.m_depth), m_direction(that.m_direction)
172 Пустое тело функции.
```

<a id="sym-1684397"></a>

## boost::expressions::aux::format_named_scope_impl::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 176 · function

```
result_type boost::expressions::aux::format_named_scope_impl::operator () (stream_type & strm,value_type const & scopes) const
```

AST · строки 176–189

```
178 Если (!scopes.empty())
180   Если (m_direction == expressions::forward)
181     Вызывает format_forward(strm, scopes)
182   Иначе
183     Вызывает format_reverse(strm, scopes)
185 Иначе
187   Операция — strm << m_empty_marker
```

<a id="sym-1684398"></a>

## boost::expressions::aux::format_named_scope_impl::format_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 193 · function

```
void boost::expressions::aux::format_named_scope_impl::format_forward(stream_type & strm,value_type const & scopes) const
```

AST · строки 193–219

```
195 Объявляет — value_type::const_iterator it, end = scopes.end();
196 Если (m_depth > 0)
198   Объявляет — value_type::size_type const scopes_to_iterate = (std::min)(m_depth, scopes.size());
199   Записывает в it значение scopes.end()
200   Вызывает std::advance(it, -static_cast< value_type::difference_type >(scopes_to_iterate))
202 Иначе
204   Записывает в it значение scopes.begin()
207 Если (it != end)
209   Если (it != scopes.begin())
210     Операция — strm << m_incomplete_marker
212   Вызывает m_element_formatter(strm, *it)
213   Цикл — for (++it; it != end; ++it)
215     Операция — strm << m_delimiter
216     Вызывает m_element_formatter(strm, *it)
```

<a id="sym-1684399"></a>

## boost::expressions::aux::format_named_scope_impl::format_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 221 · function

```
void boost::expressions::aux::format_named_scope_impl::format_reverse(stream_type & strm,value_type const & scopes) const
```

AST · строки 221–247

```
223 Объявляет — value_type::const_reverse_iterator it = scopes.rbegin(), end;
224 Если (m_depth > 0)
226   Объявляет — value_type::size_type const scopes_to_iterate = (std::min)(m_depth, scopes.size());
227   Записывает в end значение it
228   Вызывает std::advance(end, static_cast< value_type::difference_type >(scopes_to_iterate))
230 Иначе
232   Записывает в end значение scopes.rend()
235 Если (it != end)
237   Вызывает m_element_formatter(strm, *it)
238   Цикл — for (++it; it != end; ++it)
240     Операция — strm << m_delimiter
241     Вызывает m_element_formatter(strm, *it)
244   Если (it != scopes.rend())
245     Операция — strm << m_incomplete_marker
```

<a id="sym-1684400"></a>

## boost::expressions::format_named_scope_terminal::format_named_scope_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 295 · function

```
boost::expressions::format_named_scope_terminal::format_named_scope_terminal(attribute_name const & name,fallback_policy const & fallback,FormatT const & element_format,string_type const & delimiter,string_type const & incomplete_marker,string_type const & empty_marker,value_type::size_type depth,scope_iteration_direction direction)
```

AST · строки 295–308

```
305 Инициализирует — : m_name(name), m_formatter(aux::parse_named_scope_format(element_format), delimiter, incomplete_marker, empty_marker, depth, direction), m_visitor_invoker(fallback)
307 Пустое тело функции.
```

<a id="sym-1684401"></a>

## boost::expressions::format_named_scope_terminal::format_named_scope_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 310 · function

```
boost::expressions::format_named_scope_terminal::format_named_scope_terminal(format_named_scope_terminal const & that)
```

AST · строки 310–313

```
310 Инициализирует — : m_name(that.m_name), m_formatter(that.m_formatter), m_visitor_invoker(that.m_visitor_invoker)
312 Пустое тело функции.
```

<a id="sym-1684402"></a>

## boost::expressions::format_named_scope_terminal::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 316 · function

```
attribute_name boost::expressions::format_named_scope_terminal::get_name() const
```

AST · строки 316–319

```
318 Возвращает m_name
```

<a id="sym-1684403"></a>

## boost::expressions::format_named_scope_terminal::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 322 · function

```
fallback_policy const & boost::expressions::format_named_scope_terminal::get_fallback_policy() const
```

Возвращает результат m_visitor_invoker.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 322–325

```
324 Возвращает m_visitor_invoker.get_fallback_policy()
```

<a id="sym-1684404"></a>

## boost::expressions::format_named_scope_terminal::get_formatter_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 328 · function

```
formatter_function_type const & boost::expressions::format_named_scope_terminal::get_formatter_function() const
```

Границы Ctags · строки 328–331

```
330 Возвращает m_formatter
```

<a id="sym-1684405"></a>

## boost::expressions::format_named_scope_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 335 · function

```
result_type boost::expressions::format_named_scope_terminal::operator () (ContextT const & ctx)
```

AST · строки 335–342

```
337 Объявляет — string_type str;
338 Объявляет — stream_type strm(str);
339 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< formatter_function_type&, stream_type& >(m_formatter, strm))
340 Вызывает strm.flush()
341 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684406"></a>

## boost::expressions::format_named_scope_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 346 · function

```
result_type boost::expressions::format_named_scope_terminal::operator () (ContextT const & ctx) const
```

AST · строки 346–353

```
348 Объявляет — string_type str;
349 Объявляет — stream_type strm(str);
350 Вызывает m_visitor_invoker(m_name, fusion::at_c< 0 >(phoenix::env(ctx).args()), binder1st< formatter_function_type const&, stream_type& >(m_formatter, strm))
351 Вызывает strm.flush()
352 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684407"></a>

## boost::expressions::format_named_scope_actor::format_named_scope_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 382 · function

```
boost::expressions::format_named_scope_actor::format_named_scope_actor(base_type const & act)
```

AST · строки 382–384

```
382 Инициализирует — : base_type(act)
383 Пустое тело функции.
```

<a id="sym-1684408"></a>

## boost::expressions::format_named_scope_actor::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 389 · function

```
attribute_name boost::expressions::format_named_scope_actor::get_name() const
```

Возвращает результат this->proto_expr_.child0.get_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает this->proto_expr_.child0.get_name()
```

<a id="sym-1684409"></a>

## boost::expressions::format_named_scope_actor::get_fallback_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 397 · function

```
fallback_policy const & boost::expressions::format_named_scope_actor::get_fallback_policy() const
```

Возвращает результат this->proto_expr_.child0.get_fallback_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 397–400

```
399 Возвращает this->proto_expr_.child0.get_fallback_policy()
```

<a id="sym-1684410"></a>

## boost::expressions::format_named_scope_actor::get_formatter_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 405 · function

```
formatter_function_type const & boost::expressions::format_named_scope_actor::get_formatter_function() const
```

Возвращает результат this->proto_expr_.child0.get_formatter_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 405–408

```
407 Возвращает this->proto_expr_.child0.get_formatter_function()
```

<a id="sym-1684411"></a>

## boost::expressions::aux::default_named_scope_params::forward_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 439 · function

```
const char * boost::expressions::aux::default_named_scope_params::forward_delimiter()
```

AST · строки 439–439

```
439 Возвращает "->"
```

<a id="sym-1684412"></a>

## boost::expressions::aux::default_named_scope_params::reverse_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 440 · function

```
const char * boost::expressions::aux::default_named_scope_params::reverse_delimiter()
```

AST · строки 440–440

```
440 Возвращает "<-"
```

<a id="sym-1684413"></a>

## boost::expressions::aux::default_named_scope_params::incomplete_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 441 · function

```
const char * boost::expressions::aux::default_named_scope_params::incomplete_marker()
```

AST · строки 441–441

```
441 Возвращает "..."
```

<a id="sym-1684414"></a>

## boost::expressions::aux::default_named_scope_params::empty_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 442 · function

```
const char * boost::expressions::aux::default_named_scope_params::empty_marker()
```

AST · строки 442–442

```
442 Возвращает ""
```

<a id="sym-1684415"></a>

## boost::expressions::aux::default_named_scope_params::forward_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 449 · function

```
const wchar_t * boost::expressions::aux::default_named_scope_params::forward_delimiter()
```

AST · строки 449–449

```
449 Возвращает L"->"
```

<a id="sym-1684416"></a>

## boost::expressions::aux::default_named_scope_params::reverse_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 450 · function

```
const wchar_t * boost::expressions::aux::default_named_scope_params::reverse_delimiter()
```

AST · строки 450–450

```
450 Возвращает L"<-"
```

<a id="sym-1684417"></a>

## boost::expressions::aux::default_named_scope_params::incomplete_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 451 · function

```
const wchar_t * boost::expressions::aux::default_named_scope_params::incomplete_marker()
```

AST · строки 451–451

```
451 Возвращает L"..."
```

<a id="sym-1684418"></a>

## boost::expressions::aux::default_named_scope_params::empty_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 452 · function

```
const wchar_t * boost::expressions::aux::default_named_scope_params::empty_marker()
```

AST · строки 452–452

```
452 Возвращает L""
```

<a id="sym-1684419"></a>

## boost::expressions::aux::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 457 · function

```
BOOST_FORCEINLINE format_named_scope_actor<FallbackPolicyT,CharT,ActorT> boost::expressions::aux::format_named_scope(attribute_name const & name,FallbackPolicyT const & fallback,ArgsT const & args)
```

AST · строки 457–479

```
459 Операция — typedef format_named_scope_actor< FallbackPolicyT, CharT, ActorT > actor_type;
460 Операция — typedef typename actor_type::terminal_type terminal_type;
461 Операция — typedef default_named_scope_params< CharT > default_params;
462 Объявляет — scope_iteration_direction dir = args[keywords::iteration | expressions::forward];
463 Объявляет — const CharT* default_delimiter = (dir == expressions::forward ? default_params::forward_delimiter() : default_params::reverse_delimiter());
464 Объявляет — typename actor_type::base_type act = {{ terminal_type ( name, fallback, args[keywords::format], args[keywords::delimiter | default_delimiter], args[keywords::incomplete_marker | default_params::incomplete_marker()], args[keywords::empty_marker | default_params::empty_marker()], args[keywords::depth | static_cast< attributes::named_scope::value_type::size_type >(0)], dir ) }};
478 Возвращает actor_type(act)
```

<a id="sym-1684420"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 491 · function

```
BOOST_FORCEINLINE format_named_scope_actor<fallback_to_none,CharT> boost::expressions::format_named_scope(attribute_name const & name,const CharT * element_format)
```

AST · строки 491–497

```
493 Операция — typedef format_named_scope_actor< fallback_to_none, CharT > actor_type;
494 Операция — typedef typename actor_type::terminal_type terminal_type;
495 Объявляет — typename actor_type::base_type act = {{ terminal_type(name, fallback_to_none(), element_format) }};
496 Возвращает actor_type(act)
```

<a id="sym-1684421"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 507 · function

```
BOOST_FORCEINLINE format_named_scope_actor<fallback_to_none,CharT> boost::expressions::format_named_scope(attribute_name const & name,std::basic_string<CharT> const & element_format)
```

AST · строки 507–513

```
509 Операция — typedef format_named_scope_actor< fallback_to_none, CharT > actor_type;
510 Операция — typedef typename actor_type::terminal_type terminal_type;
511 Объявляет — typename actor_type::base_type act = {{ terminal_type(name, fallback_to_none(), element_format) }};
512 Возвращает actor_type(act)
```

<a id="sym-1684422"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 524 · function

```
BOOST_FORCEINLINE format_named_scope_actor<fallback_to_none,CharT,ActorT> boost::expressions::format_named_scope(attribute_keyword<DescriptorT,ActorT> const & keyword,const CharT * element_format)
```

AST · строки 524–533

```
526 Операция — static_assert(is_same< typename DescriptorT::value_type, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
529 Операция — typedef format_named_scope_actor< fallback_to_none, CharT, ActorT > actor_type;
530 Операция — typedef typename actor_type::terminal_type terminal_type;
531 Объявляет — typename actor_type::base_type act = {{ terminal_type(keyword.get_name(), fallback_to_none(), element_format) }};
532 Возвращает actor_type(act)
```

<a id="sym-1684423"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 544 · function

```
BOOST_FORCEINLINE format_named_scope_actor<fallback_to_none,CharT,ActorT> boost::expressions::format_named_scope(attribute_keyword<DescriptorT,ActorT> const & keyword,std::basic_string<CharT> const & element_format)
```

AST · строки 544–553

```
546 Операция — static_assert(is_same< typename DescriptorT::value_type, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
549 Операция — typedef format_named_scope_actor< fallback_to_none, CharT, ActorT > actor_type;
550 Операция — typedef typename actor_type::terminal_type terminal_type;
551 Объявляет — typename actor_type::base_type act = {{ terminal_type(keyword.get_name(), fallback_to_none(), element_format) }};
552 Возвращает actor_type(act)
```

<a id="sym-1684424"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 564 · function

```
BOOST_FORCEINLINE format_named_scope_actor<FallbackPolicyT,CharT,ActorT> boost::expressions::format_named_scope(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,const CharT * element_format)
```

AST · строки 564–573

```
566 Операция — static_assert(is_same< T, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
569 Операция — typedef format_named_scope_actor< FallbackPolicyT, CharT, ActorT > actor_type;
570 Операция — typedef typename actor_type::terminal_type terminal_type;
571 Объявляет — typename actor_type::base_type act = {{ terminal_type(placeholder.get_name(), placeholder.get_fallback_policy(), element_format) }};
572 Возвращает actor_type(act)
```

<a id="sym-1684425"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 584 · function

```
BOOST_FORCEINLINE format_named_scope_actor<FallbackPolicyT,CharT,ActorT> boost::expressions::format_named_scope(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,std::basic_string<CharT> const & element_format)
```

AST · строки 584–593

```
586 Операция — static_assert(is_same< T, attributes::named_scope::value_type >::value, "Boost.Log: Named scope formatter only accepts attribute values of type attributes::named_scope::value_type.");
589 Операция — typedef format_named_scope_actor< FallbackPolicyT, CharT, ActorT > actor_type;
590 Операция — typedef typename actor_type::terminal_type terminal_type;
591 Объявляет — typename actor_type::base_type act = {{ terminal_type(placeholder.get_name(), placeholder.get_fallback_policy(), element_format) }};
592 Возвращает actor_type(act)
```

<a id="sym-1684426"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 616 · prototype

```
unspecified boost::expressions::format_named_scope(attribute_name const & name,ArgsT...const & args)
```

Комментарий исходника

```
!
Formatter generator. Construct the named scope formatter with the specified formatting parameters.

\param name Attribute name
\param args An set of named parameters. Supported parameters:
            \li \c format - A format string for named scopes. The string can contain "%n", "%f" and "%l" placeholders for the scope name, file and line number, respectively. This parameter is mandatory.
            \li \c delimiter - A string that is used to delimit the formatted scope names. Default: "->" or "<-", depending on the iteration direction.
            \li \c incomplete_marker - A string that is used to indicate that the list was printed incomplete because of depth limitation. Default: "...".
            \li \c empty_marker - A string that is output in case if the scope list is empty. Default: "", i.e. nothing is output.
            \li \c iteration - Iteration direction, see \c scope_iteration_direction enumeration. Default: forward.
            \li \c depth - Iteration depth. Default: unlimited.
```

<a id="sym-1684427"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 620 · prototype

```
unspecified boost::expressions::format_named_scope(attribute_keyword<DescriptorT,ActorT> const & keyword,ArgsT...const & args)
```

Комментарий исходника

```
! \overload
```

<a id="sym-1684428"></a>

## boost::expressions::format_named_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/named_scope.hpp, строка 624 · prototype

```
unspecified boost::expressions::format_named_scope(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & placeholder,ArgsT...const & args)
```

Комментарий исходника

```
! \overload
```

<a id="sym-1684429"></a>

## boost::expressions::aux::wrapped_formatter_output_terminal::wrapped_formatter_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 87 · function

```
boost::expressions::aux::wrapped_formatter_output_terminal::wrapped_formatter_output_terminal(LeftT const & left,function_type const & fun)
```

AST · строки 87–89

```
87 Инициализирует — : m_left(left), m_fun(fun)
88 Пустое тело функции.
```

<a id="sym-1684430"></a>

## boost::expressions::aux::wrapped_formatter_output_terminal::wrapped_formatter_output_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 91 · function

```
boost::expressions::aux::wrapped_formatter_output_terminal::wrapped_formatter_output_terminal(wrapped_formatter_output_terminal const & that)
```

AST · строки 91–93

```
91 Инициализирует — : m_left(that.m_left), m_fun(that.m_fun)
92 Пустое тело функции.
```

<a id="sym-1684431"></a>

## boost::expressions::aux::wrapped_formatter_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 97 · function

```
result<this_type (ContextT const &)>::type boost::expressions::aux::wrapped_formatter_output_terminal::operator () (ContextT const & ctx)
```

AST · строки 97–103

```
99 Операция — typedef typename result< this_type(ContextT const&) >::type result_type;
100 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
101 Вызывает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()), strm)
102 Возвращает strm
```

<a id="sym-1684432"></a>

## boost::expressions::aux::wrapped_formatter_output_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 107 · function

```
result<const this_type (ContextT const &)>::type boost::expressions::aux::wrapped_formatter_output_terminal::operator () (ContextT const & ctx) const
```

AST · строки 107–113

```
109 Операция — typedef typename result< const this_type(ContextT const&) >::type result_type;
110 Объявляет — result_type strm = phoenix::eval(m_left, ctx);
111 Вызывает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()), strm)
112 Возвращает strm
```

<a id="sym-1684433"></a>

## boost::expressions::wrapped_formatter_terminal::wrapped_formatter_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 184 · function

```
boost::expressions::wrapped_formatter_terminal::wrapped_formatter_terminal(function_type const & fun)
```

AST · строки 184–186

```
184 Инициализирует — : m_fun(fun)
185 Пустое тело функции.
```

<a id="sym-1684434"></a>

## boost::expressions::wrapped_formatter_terminal::wrapped_formatter_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 188 · function

```
boost::expressions::wrapped_formatter_terminal::wrapped_formatter_terminal(wrapped_formatter_terminal const & that)
```

AST · строки 188–190

```
188 Инициализирует — : m_fun(that.m_fun)
189 Пустое тело функции.
```

<a id="sym-1684435"></a>

## boost::expressions::wrapped_formatter_terminal::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 193 · function

```
function_type const & boost::expressions::wrapped_formatter_terminal::get_function() const
```

Границы Ctags · строки 193–196

```
195 Возвращает m_fun
```

<a id="sym-1684436"></a>

## boost::expressions::wrapped_formatter_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 200 · function

```
result_type boost::expressions::wrapped_formatter_terminal::operator () (ContextT const & ctx)
```

AST · строки 200–207

```
202 Объявляет — string_type str;
203 Объявляет — stream_type strm(str);
204 Вызывает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()), strm)
205 Вызывает strm.flush()
206 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684437"></a>

## boost::expressions::wrapped_formatter_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 211 · function

```
result_type boost::expressions::wrapped_formatter_terminal::operator () (ContextT const & ctx) const
```

AST · строки 211–218

```
213 Объявляет — string_type str;
214 Объявляет — stream_type strm(str);
215 Вызывает m_fun(fusion::at_c< 0 >(phoenix::env(ctx).args()), strm)
216 Вызывает strm.flush()
217 Возвращает BOOST_LOG_NRVO_RESULT(str)
```

<a id="sym-1684438"></a>

## boost::expressions::wrapped_formatter_actor::wrapped_formatter_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 241 · function

```
boost::expressions::wrapped_formatter_actor::wrapped_formatter_actor(base_type const & act)
```

AST · строки 241–243

```
241 Инициализирует — : base_type(act)
242 Пустое тело функции.
```

<a id="sym-1684439"></a>

## boost::expressions::wrapped_formatter_actor::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 248 · function

```
function_type const & boost::expressions::wrapped_formatter_actor::get_function() const
```

Возвращает результат this->proto_expr_.child0.get_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–251

```
250 Возвращает this->proto_expr_.child0.get_function()
```

<a id="sym-1684440"></a>

## boost::expressions::wrap_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 283 · function

```
BOOST_FORCEINLINE wrapped_formatter_actor<FunT,typename aux::default_char_type<FunT>::type> boost::expressions::wrap_formatter(FunT const & fun)
```

AST · строки 283–289

```
285 Операция — typedef wrapped_formatter_actor< FunT, typename aux::default_char_type< FunT >::type > actor_type;
286 Операция — typedef typename actor_type::terminal_type terminal_type;
287 Объявляет — typename actor_type::base_type act = {{ terminal_type(fun) }};
288 Возвращает actor_type(act)
```

<a id="sym-1684441"></a>

## boost::expressions::wrap_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/wrap_formatter.hpp, строка 302 · function

```
BOOST_FORCEINLINE wrapped_formatter_actor<FunT,CharT> boost::expressions::wrap_formatter(FunT const & fun)
```

AST · строки 302–308

```
304 Операция — typedef wrapped_formatter_actor< FunT, CharT > actor_type;
305 Операция — typedef typename actor_type::terminal_type terminal_type;
306 Объявляет — typename actor_type::base_type act = {{ terminal_type(fun) }};
307 Возвращает actor_type(act)
```

<a id="sym-1684442"></a>

## boost::expressions::aux::xml_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 42 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::xml_decorator_traits::get_patterns()
```

AST · строки 42–49

```
44 Объявляет — static const char* const patterns[] = { "&", "<", ">", "\"", "'" };
48 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684443"></a>

## boost::expressions::aux::xml_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 50 · function

```
boost::iterator_range<const char * const * > boost::expressions::aux::xml_decorator_traits::get_replacements()
```

AST · строки 50–57

```
52 Объявляет — static const char* const replacements[] = { "&amp;", "&lt;", "&gt;", "&quot;", "&apos;" };
56 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684444"></a>

## boost::expressions::aux::xml_decorator_traits::get_patterns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 65 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::xml_decorator_traits::get_patterns()
```

AST · строки 65–72

```
67 Объявляет — static const wchar_t* const patterns[] = { L"&", L"<", L">", L"\"", L"'" };
71 Возвращает boost::make_iterator_range(patterns)
```

<a id="sym-1684445"></a>

## boost::expressions::aux::xml_decorator_traits::get_replacements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 73 · function

```
boost::iterator_range<const wchar_t * const * > boost::expressions::aux::xml_decorator_traits::get_replacements()
```

AST · строки 73–80

```
75 Объявляет — static const wchar_t* const replacements[] = { L"&amp;", L"&lt;", L"&gt;", L"&quot;", L"&apos;" };
79 Возвращает boost::make_iterator_range(replacements)
```

<a id="sym-1684446"></a>

## boost::expressions::aux::xml_decorator_gen::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 90 · function

```
BOOST_FORCEINLINE char_decorator_actor<SubactorT,pattern_replacer<char_type>> boost::expressions::aux::xml_decorator_gen::operator [] (SubactorT const & subactor) const
```

AST · строки 90–98

```
92 Операция — typedef xml_decorator_traits< char_type > traits_type;
93 Операция — typedef pattern_replacer< char_type > replacer_type;
94 Операция — typedef char_decorator_actor< SubactorT, replacer_type > result_type;
95 Операция — typedef typename result_type::terminal_type terminal_type;
96 Объявляет — typename result_type::base_type act = {{ terminal_type(subactor, replacer_type(traits_type::get_patterns(), traits_type::get_replacements())) }};
97 Возвращает result_type(act)
```

<a id="sym-1684447"></a>

## boost::expressions::make_xml_decor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/formatters/xml_decorator.hpp, строка 125 · function

```
BOOST_FORCEINLINE aux::xml_decorator_gen<CharT> boost::expressions::make_xml_decor()
```

Границы Ctags · строки 125–128

```
127 Возвращает aux::xml_decorator_gen< CharT >()
```

<a id="sym-1684448"></a>

## boost::expressions::attribute_keyword::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/keyword.hpp, строка 63 · function

```
attribute_name boost::expressions::attribute_keyword::get_name()
```

Возвращает результат descriptor_type::get_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает descriptor_type::get_name()
```

<a id="sym-1684449"></a>

## boost::expressions::attribute_keyword::or_none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/keyword.hpp, строка 74 · function

```
or_none_result_type boost::expressions::attribute_keyword::or_none()
```

AST · строки 74–79

```
76 Операция — typedef typename or_none_result_type::terminal_type result_terminal;
77 Объявляет — typename or_none_result_type::base_type act = {{ result_terminal(get_name()) }};
78 Возвращает or_none_result_type(act)
```

<a id="sym-1684450"></a>

## boost::expressions::attribute_keyword::or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/keyword.hpp, строка 90 · function

```
or_throw_result_type boost::expressions::attribute_keyword::or_throw()
```

AST · строки 90–95

```
92 Операция — typedef typename or_throw_result_type::terminal_type result_terminal;
93 Объявляет — typename or_throw_result_type::base_type act = {{ result_terminal(get_name()) }};
94 Возвращает or_throw_result_type(act)
```

<a id="sym-1684451"></a>

## boost::expressions::attribute_keyword::or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/keyword.hpp, строка 104 · function

```
attribute_actor<value_type,fallback_to_default<DefaultT>,descriptor_type,ActorT> boost::expressions::attribute_keyword::or_default(DefaultT const & def_val)
```

AST · строки 104–115

```
106 Операция — typedef attribute_actor< value_type, fallback_to_default< DefaultT >, descriptor_type, ActorT > or_default_result_type;
112 Операция — typedef typename or_default_result_type::terminal_type result_terminal;
113 Объявляет — typename or_default_result_type::base_type act = {{ result_terminal(get_name(), def_val) }};
114 Возвращает or_default_result_type(act)
```

<a id="sym-1684452"></a>

## boost::proto::detail::protoify::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/keyword.hpp, строка 137 · function

```
result_type boost::proto::detail::protoify::operator () (keyword_type const & keyword) const
```

Возвращает результат keyword.or_none без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает keyword.or_none()
```

<a id="sym-1684453"></a>

## boost::expressions::tag::message::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/message.hpp, строка 56 · function

```
attribute_name boost::expressions::tag::message::get_name()
```

Возвращает результат boost::log::aux::default_attribute_names::message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает boost::log::aux::default_attribute_names::message()
```

<a id="sym-1684454"></a>

## boost::expressions::tag::smessage::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/message.hpp, строка 70 · function

```
attribute_name boost::expressions::tag::smessage::get_name()
```

Возвращает результат boost::log::aux::default_attribute_names::message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает boost::log::aux::default_attribute_names::message()
```

<a id="sym-1684455"></a>

## boost::expressions::tag::wmessage::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/message.hpp, строка 85 · function

```
attribute_name boost::expressions::tag::wmessage::get_name()
```

Возвращает результат boost::log::aux::default_attribute_names::message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает boost::log::aux::default_attribute_names::message()
```

<a id="sym-1684456"></a>

## boost::expressions::begins_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/begins_with.hpp, строка 88 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_begins_with<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type,FallbackPolicyT>>> boost::expressions::begins_with(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & attr,SubstringT const & substring)
```

AST · строки 88–93

```
90 Операция — typedef aux::unary_function_terminal< attribute_begins_with< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type, FallbackPolicyT > > terminal_type;
91 Объявляет — ActorT< terminal_type > act = {{ terminal_type(attr.get_name(), substring, attr.get_fallback_policy()) }};
92 Возвращает act
```

<a id="sym-1684457"></a>

## boost::expressions::begins_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/begins_with.hpp, строка 101 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_begins_with<typename DescriptorT::value_type,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::begins_with(attribute_keyword<DescriptorT,ActorT> const &,SubstringT const & substring)
```

AST · строки 101–106

```
103 Операция — typedef aux::unary_function_terminal< attribute_begins_with< typename DescriptorT::value_type, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
104 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name(), substring) }};
105 Возвращает act
```

<a id="sym-1684458"></a>

## boost::expressions::begins_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/begins_with.hpp, строка 114 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<attribute_begins_with<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::begins_with(attribute_name const & name,SubstringT const & substring)
```

AST · строки 114–119

```
116 Операция — typedef aux::unary_function_terminal< attribute_begins_with< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
117 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name, substring) }};
118 Возвращает act
```

<a id="sym-1684459"></a>

## boost::expressions::channel_severity_filter_terminal::channel_visitor::channel_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 98 · function

```
boost::expressions::channel_severity_filter_terminal::channel_visitor::channel_visitor(channel_severity_filter_terminal const & self,ArgT arg,bool & res)
```

AST · строки 98–100

```
98 Инициализирует — : m_self(self), m_arg(arg), m_res(res)
99 Пустое тело функции.
```

<a id="sym-1684460"></a>

## boost::expressions::channel_severity_filter_terminal::channel_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 102 · function

```
result_type boost::expressions::channel_severity_filter_terminal::channel_visitor::operator () (channel_value_type const & channel) const
```

Передаёт управление m_self.visit_channel с аргументами channel, m_arg, m_res. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает m_self.visit_channel(channel, m_arg, m_res)
```

<a id="sym-1684461"></a>

## boost::expressions::channel_severity_filter_terminal::severity_visitor::severity_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 118 · function

```
boost::expressions::channel_severity_filter_terminal::severity_visitor::severity_visitor(channel_severity_filter_terminal const & self,severity_value_type const & severity,bool & res)
```

AST · строки 118–120

```
118 Инициализирует — : m_self(self), m_severity(severity), m_res(res)
119 Пустое тело функции.
```

<a id="sym-1684462"></a>

## boost::expressions::channel_severity_filter_terminal::severity_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 122 · function

```
result_type boost::expressions::channel_severity_filter_terminal::severity_visitor::operator () (severity_value_type const & severity) const
```

Передаёт управление m_self.visit_severity с аргументами severity, m_severity, m_res. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает m_self.visit_severity(severity, m_severity, m_res)
```

<a id="sym-1684463"></a>

## boost::expressions::channel_severity_filter_terminal::channel_severity_filter_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 153 · function

```
boost::expressions::channel_severity_filter_terminal::channel_severity_filter_terminal(attribute_name const & channel_name,attribute_name const & severity_name,channel_fallback_policy const & channel_fallback=channel_fallback_policy (),severity_fallback_policy const & severity_fallback=severity_fallback_policy (),ChannelOrderT const & channel_order=ChannelOrderT (),SeverityCompareT const & severity_compare=SeverityCompareT ())
```

AST · строки 153–170

```
161 Инициализирует — : m_channel_name(channel_name), m_severity_name(severity_name), m_channel_visitor_invoker(channel_fallback), m_severity_visitor_invoker(severity_fallback), m_mapping(channel_order), m_severity_compare(severity_compare), m_default(false)
169 Пустое тело функции.
```

<a id="sym-1684464"></a>

## boost::expressions::channel_severity_filter_terminal::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 173 · function

```
void boost::expressions::channel_severity_filter_terminal::add(channel_value_type const & channel,severity_value_type const & severity)
```

AST с фрагментами · строки 173–179

```
175 Операция — typedef typename mapping_type::iterator iterator;
176 Объявляет — std::pair< iterator, bool > res = m_mapping.insert(typename mapping_type::value_type(channel, severity));
177 Если (!res.second)
178   Записывает в res.first->second значение severity
```

<a id="sym-1684465"></a>

## boost::expressions::channel_severity_filter_terminal::set_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 182 · function

```
void boost::expressions::channel_severity_filter_terminal::set_default(bool def)
```

Выполняет присваивание m_default из def. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в m_default значение def
```

<a id="sym-1684466"></a>

## boost::expressions::channel_severity_filter_terminal::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 189 · function

```
result_type boost::expressions::channel_severity_filter_terminal::operator () (ContextT const & ctx) const
```

AST · строки 189–203

```
191 Объявляет — result_type res = m_default;
193 Операция — typedef typename remove_cv< typename remove_reference< typename phoenix::result_of::env< ContextT >::type >::type >::type env_type;
196 Операция — typedef typename env_type::args_type args_type;
197 Операция — typedef typename fusion::result_of::at_c< args_type, 0 >::type arg_type;
198 Объявляет — arg_type arg = fusion::at_c< 0 >(phoenix::env(ctx).args());
200 Вызывает m_channel_visitor_invoker(m_channel_name, arg, channel_visitor< arg_type >(*this, arg, res))
202 Возвращает res
```

<a id="sym-1684467"></a>

## boost::expressions::channel_severity_filter_terminal::visit_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 208 · function

```
void boost::expressions::channel_severity_filter_terminal::visit_channel(channel_value_type const & channel,ArgT const & arg,bool & res) const
```

AST · строки 208–215

```
210 Объявляет — typename mapping_type::const_iterator it = m_mapping.find(channel);
211 Если (it != m_mapping.end())
213   Вызывает m_severity_visitor_invoker(m_severity_name, arg, severity_visitor(*this, it->second, res))
```

<a id="sym-1684468"></a>

## boost::expressions::channel_severity_filter_terminal::visit_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 218 · function

```
void boost::expressions::channel_severity_filter_terminal::visit_severity(severity_value_type const & left,severity_value_type const & right,bool & res) const
```

AST · строки 218–221

```
220 Записывает в res значение m_severity_compare(left, right)
```

<a id="sym-1684469"></a>

## boost::expressions::channel_severity_filter_actor::subscript_result::subscript_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 265 · function

```
boost::expressions::channel_severity_filter_actor::subscript_result::subscript_result(channel_severity_filter_actor & owner,channel_value_type const & channel)
```

AST · строки 265–267

```
265 Инициализирует — : m_owner(owner), m_channel(channel)
266 Пустое тело функции.
```

<a id="sym-1684470"></a>

## boost::expressions::channel_severity_filter_actor::subscript_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 269 · function

```
void boost::expressions::channel_severity_filter_actor::subscript_result::operator =(severity_value_type const & severity)
```

Передаёт управление m_owner.add с аргументами m_channel, severity. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает m_owner.add(m_channel, severity)
```

<a id="sym-1684471"></a>

## boost::expressions::channel_severity_filter_actor::channel_severity_filter_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 277 · function

```
boost::expressions::channel_severity_filter_actor::channel_severity_filter_actor(base_type const & act)
```

AST · строки 277–279

```
277 Инициализирует — : base_type(act)
278 Пустое тело функции.
```

<a id="sym-1684472"></a>

## boost::expressions::channel_severity_filter_actor::channel_severity_filter_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 281 · function

```
boost::expressions::channel_severity_filter_actor::channel_severity_filter_actor(channel_severity_filter_actor const & that)
```

AST · строки 281–283

```
281 Инициализирует — : base_type(static_cast< base_type const& >(that))
282 Пустое тело функции.
```

<a id="sym-1684473"></a>

## boost::expressions::channel_severity_filter_actor::set_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 286 · function

```
this_type & boost::expressions::channel_severity_filter_actor::set_default(bool def)
```

Границы Ctags · строки 286–290

```
288 Вызывает this->proto_expr_.child0.set_default(def)
289 Возвращает *this
```

<a id="sym-1684474"></a>

## boost::expressions::channel_severity_filter_actor::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 293 · function

```
this_type & boost::expressions::channel_severity_filter_actor::add(channel_value_type const & channel,severity_value_type const & severity)
```

Границы Ctags · строки 293–297

```
295 Вызывает this->proto_expr_.child0.add(channel, severity)
296 Возвращает *this
```

<a id="sym-1684475"></a>

## boost::expressions::channel_severity_filter_actor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 300 · function

```
subscript_result boost::expressions::channel_severity_filter_actor::operator [] (channel_value_type const & channel)
```

Возвращает результат subscript_result с аргументами *this, channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает subscript_result(*this, channel)
```

<a id="sym-1684476"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 312 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_name const & severity_name)
```

AST · строки 312–318

```
314 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT > result_type;
315 Операция — typedef typename result_type::terminal_type terminal_type;
316 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_name) }};
317 Возвращает result_type(act)
```

<a id="sym-1684477"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 323 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,SeverityT,fallback_to_none,fallback_to_none,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_name const & severity_name)
```

AST · строки 323–329

```
325 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, SeverityT, fallback_to_none, fallback_to_none, less, greater_equal, use_std_allocator, ActorT > result_type;
326 Операция — typedef typename result_type::terminal_type terminal_type;
327 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_name) }};
328 Возвращает result_type(act)
```

<a id="sym-1684478"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 334 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword)
```

AST · строки 334–340

```
336 Операция — typedef channel_severity_filter_actor< ChannelT, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, less, greater_equal, use_std_allocator, ActorT > result_type;
337 Операция — typedef typename result_type::terminal_type terminal_type;
338 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_keyword.get_name()) }};
339 Возвращает result_type(act)
```

<a id="sym-1684479"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 345 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword)
```

AST · строки 345–351

```
347 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, less, greater_equal, use_std_allocator, ActorT > result_type;
348 Операция — typedef typename result_type::terminal_type terminal_type;
349 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_keyword.get_name()) }};
350 Возвращает result_type(act)
```

<a id="sym-1684480"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 356 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,fallback_to_none,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_name const & severity_name)
```

AST · строки 356–362

```
358 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, fallback_to_none, less, greater_equal, use_std_allocator, ActorT > result_type;
359 Операция — typedef typename result_type::terminal_type terminal_type;
360 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_name, channel_placeholder.get_fallback_policy()) }};
361 Возвращает result_type(act)
```

<a id="sym-1684481"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 367 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,fallback_to_none,SeverityFallbackT,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder)
```

AST · строки 367–373

```
369 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, fallback_to_none, SeverityFallbackT, less, greater_equal, use_std_allocator, ActorT > result_type;
370 Операция — typedef typename result_type::terminal_type terminal_type;
371 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_placeholder.get_name(), fallback_to_none(), severity_placeholder.get_fallback_policy()) }};
372 Возвращает result_type(act)
```

<a id="sym-1684482"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 378 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,SeverityFallbackT,less,greater_equal,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder)
```

AST · строки 378–384

```
380 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, SeverityFallbackT, less, greater_equal, use_std_allocator, ActorT > result_type;
381 Операция — typedef typename result_type::terminal_type terminal_type;
382 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_placeholder.get_name(), channel_placeholder.get_fallback_policy(), severity_placeholder.get_fallback_policy()) }};
383 Возвращает result_type(act)
```

<a id="sym-1684483"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 390 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,fallback_to_none,fallback_to_none,less,SeverityCompareT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_name const & severity_name,SeverityCompareT const & severity_compare)
```

AST · строки 390–396

```
392 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, fallback_to_none, fallback_to_none, less, SeverityCompareT > result_type;
393 Операция — typedef typename result_type::terminal_type terminal_type;
394 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_name, fallback_to_none(), fallback_to_none(), less(), severity_compare) }};
395 Возвращает result_type(act)
```

<a id="sym-1684484"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 401 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,SeverityT,fallback_to_none,fallback_to_none,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_name const & severity_name,SeverityCompareT const & severity_compare)
```

AST · строки 401–407

```
403 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, SeverityT, fallback_to_none, fallback_to_none, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
404 Операция — typedef typename result_type::terminal_type terminal_type;
405 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_name, fallback_to_none(), fallback_to_none(), less(), severity_compare) }};
406 Возвращает result_type(act)
```

<a id="sym-1684485"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 412 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword,SeverityCompareT const & severity_compare)
```

AST · строки 412–418

```
414 Операция — typedef channel_severity_filter_actor< ChannelT, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
415 Операция — typedef typename result_type::terminal_type terminal_type;
416 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_keyword.get_name(), fallback_to_none(), fallback_to_none(), less(), severity_compare) }};
417 Возвращает result_type(act)
```

<a id="sym-1684486"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 423 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword,SeverityCompareT const & severity_compare)
```

AST · строки 423–429

```
425 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
426 Операция — typedef typename result_type::terminal_type terminal_type;
427 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_keyword.get_name(), fallback_to_none(), fallback_to_none(), less(), severity_compare) }};
428 Возвращает result_type(act)
```

<a id="sym-1684487"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 434 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,fallback_to_none,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_name const & severity_name,SeverityCompareT const & severity_compare)
```

AST · строки 434–440

```
436 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, fallback_to_none, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
437 Операция — typedef typename result_type::terminal_type terminal_type;
438 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_name, channel_placeholder.get_fallback_policy(), fallback_to_none(), less(), severity_compare) }};
439 Возвращает result_type(act)
```

<a id="sym-1684488"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 445 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,fallback_to_none,SeverityFallbackT,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder,SeverityCompareT const & severity_compare)
```

AST · строки 445–451

```
447 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, fallback_to_none, SeverityFallbackT, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
448 Операция — typedef typename result_type::terminal_type terminal_type;
449 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_placeholder.get_name(), fallback_to_none(), severity_placeholder.get_fallback_policy(), less(), severity_compare) }};
450 Возвращает result_type(act)
```

<a id="sym-1684489"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 456 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,SeverityFallbackT,less,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder,SeverityCompareT const & severity_compare)
```

AST · строки 456–462

```
458 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, SeverityFallbackT, less, SeverityCompareT, use_std_allocator, ActorT > result_type;
459 Операция — typedef typename result_type::terminal_type terminal_type;
460 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_placeholder.get_name(), channel_placeholder.get_fallback_policy(), severity_placeholder.get_fallback_policy(), less(), severity_compare) }};
461 Возвращает result_type(act)
```

<a id="sym-1684490"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 468 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,fallback_to_none,fallback_to_none,ChannelOrderT,SeverityCompareT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_name const & severity_name,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 468–474

```
470 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, fallback_to_none, fallback_to_none, ChannelOrderT, SeverityCompareT > result_type;
471 Операция — typedef typename result_type::terminal_type terminal_type;
472 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_name, fallback_to_none(), fallback_to_none(), channel_order, severity_compare) }};
473 Возвращает result_type(act)
```

<a id="sym-1684491"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 479 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,SeverityT,fallback_to_none,fallback_to_none,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_name const & severity_name,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 479–485

```
481 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, SeverityT, fallback_to_none, fallback_to_none, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
482 Операция — typedef typename result_type::terminal_type terminal_type;
483 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_name, fallback_to_none(), fallback_to_none(), channel_order, severity_compare) }};
484 Возвращает result_type(act)
```

<a id="sym-1684492"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 490 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 490–496

```
492 Операция — typedef channel_severity_filter_actor< ChannelT, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
493 Операция — typedef typename result_type::terminal_type terminal_type;
494 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_keyword.get_name(), fallback_to_none(), fallback_to_none(), channel_order, severity_compare) }};
495 Возвращает result_type(act)
```

<a id="sym-1684493"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 501 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<typename ChannelDescriptorT::value_type,typename SeverityDescriptorT::value_type,fallback_to_none,fallback_to_none,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_keyword<ChannelDescriptorT,ActorT> const & channel_keyword,attribute_keyword<SeverityDescriptorT,ActorT> const & severity_keyword,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 501–507

```
503 Операция — typedef channel_severity_filter_actor< typename ChannelDescriptorT::value_type, typename SeverityDescriptorT::value_type, fallback_to_none, fallback_to_none, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
504 Операция — typedef typename result_type::terminal_type terminal_type;
505 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_keyword.get_name(), severity_keyword.get_name(), fallback_to_none(), fallback_to_none(), channel_order, severity_compare) }};
506 Возвращает result_type(act)
```

<a id="sym-1684494"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 512 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,fallback_to_none,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_name const & severity_name,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 512–518

```
514 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, fallback_to_none, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
515 Операция — typedef typename result_type::terminal_type terminal_type;
516 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_name, channel_placeholder.get_fallback_policy(), fallback_to_none(), channel_order, severity_compare) }};
517 Возвращает result_type(act)
```

<a id="sym-1684495"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 523 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,fallback_to_none,SeverityFallbackT,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_name const & channel_name,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 523–529

```
525 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, fallback_to_none, SeverityFallbackT, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
526 Операция — typedef typename result_type::terminal_type terminal_type;
527 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_name, severity_placeholder.get_name(), fallback_to_none(), severity_placeholder.get_fallback_policy(), channel_order, severity_compare) }};
528 Возвращает result_type(act)
```

<a id="sym-1684496"></a>

## boost::expressions::channel_severity_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/channel_severity_filter.hpp, строка 534 · function

```
BOOST_FORCEINLINE channel_severity_filter_actor<ChannelT,SeverityT,ChannelFallbackT,SeverityFallbackT,ChannelOrderT,SeverityCompareT,use_std_allocator,ActorT> boost::expressions::channel_severity_filter(attribute_actor<ChannelT,ChannelFallbackT,ChannelTagT,ActorT> const & channel_placeholder,attribute_actor<SeverityT,SeverityFallbackT,SeverityTagT,ActorT> const & severity_placeholder,SeverityCompareT const & severity_compare,ChannelOrderT const & channel_order)
```

AST · строки 534–540

```
536 Операция — typedef channel_severity_filter_actor< ChannelT, SeverityT, ChannelFallbackT, SeverityFallbackT, ChannelOrderT, SeverityCompareT, use_std_allocator, ActorT > result_type;
537 Операция — typedef typename result_type::terminal_type terminal_type;
538 Объявляет — typename result_type::base_type act = {{ terminal_type(channel_placeholder.get_name(), severity_placeholder.get_name(), channel_placeholder.get_fallback_policy(), severity_placeholder.get_fallback_policy(), channel_order, severity_compare) }};
539 Возвращает result_type(act)
```

<a id="sym-1684497"></a>

## boost::expressions::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/contains.hpp, строка 88 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_contains<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type,FallbackPolicyT>>> boost::expressions::contains(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & attr,SubstringT const & substring)
```

AST · строки 88–93

```
90 Операция — typedef aux::unary_function_terminal< attribute_contains< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type, FallbackPolicyT > > terminal_type;
91 Объявляет — ActorT< terminal_type > act = {{ terminal_type(attr.get_name(), substring, attr.get_fallback_policy()) }};
92 Возвращает act
```

<a id="sym-1684498"></a>

## boost::expressions::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/contains.hpp, строка 101 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_contains<typename DescriptorT::value_type,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::contains(attribute_keyword<DescriptorT,ActorT> const &,SubstringT const & substring)
```

AST · строки 101–106

```
103 Операция — typedef aux::unary_function_terminal< attribute_contains< typename DescriptorT::value_type, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
104 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name(), substring) }};
105 Возвращает act
```

<a id="sym-1684499"></a>

## boost::expressions::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/contains.hpp, строка 114 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<attribute_contains<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::contains(attribute_name const & name,SubstringT const & substring)
```

AST · строки 114–119

```
116 Операция — typedef aux::unary_function_terminal< attribute_contains< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
117 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name, substring) }};
118 Возвращает act
```

<a id="sym-1684500"></a>

## boost::expressions::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/ends_with.hpp, строка 88 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_ends_with<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type,FallbackPolicyT>>> boost::expressions::ends_with(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & attr,SubstringT const & substring)
```

AST · строки 88–93

```
90 Операция — typedef aux::unary_function_terminal< attribute_ends_with< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type, FallbackPolicyT > > terminal_type;
91 Объявляет — ActorT< terminal_type > act = {{ terminal_type(attr.get_name(), substring, attr.get_fallback_policy()) }};
92 Возвращает act
```

<a id="sym-1684501"></a>

## boost::expressions::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/ends_with.hpp, строка 101 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_ends_with<typename DescriptorT::value_type,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::ends_with(attribute_keyword<DescriptorT,ActorT> const &,SubstringT const & substring)
```

AST · строки 101–106

```
103 Операция — typedef aux::unary_function_terminal< attribute_ends_with< typename DescriptorT::value_type, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
104 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name(), substring) }};
105 Возвращает act
```

<a id="sym-1684502"></a>

## boost::expressions::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/ends_with.hpp, строка 114 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<attribute_ends_with<T,typename boost::log::aux::make_embedded_string_type<SubstringT>::type>>> boost::expressions::ends_with(attribute_name const & name,SubstringT const & substring)
```

AST · строки 114–119

```
116 Операция — typedef aux::unary_function_terminal< attribute_ends_with< T, typename boost::log::aux::make_embedded_string_type< SubstringT >::type > > terminal_type;
117 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name, substring) }};
118 Возвращает act
```

<a id="sym-1684503"></a>

## boost::expressions::has_attribute::has_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 63 · function

```
boost::expressions::has_attribute::has_attribute(attribute_name const & name)
```

AST · строки 63–65

```
63 Инициализирует — : m_name(name)
64 Пустое тело функции.
```

<a id="sym-1684504"></a>

## boost::expressions::has_attribute::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 74 · function

```
result_type boost::expressions::has_attribute::operator () (ArgT const & arg) const
```

AST · строки 74–77

```
76 Возвращает m_visitor_invoker(m_name, arg, nop()).code() == visitation_result::ok
```

<a id="sym-1684505"></a>

## boost::expressions::has_attribute::has_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 102 · function

```
boost::expressions::has_attribute::has_attribute(attribute_name const & name)
```

AST · строки 102–104

```
102 Инициализирует — : m_name(name)
103 Пустое тело функции.
```

<a id="sym-1684506"></a>

## boost::expressions::has_attribute::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 112 · function

```
result_type boost::expressions::has_attribute::operator () (attribute_value_set const & attrs) const
```

AST · строки 112–115

```
114 Возвращает attrs.find(m_name) != attrs.end()
```

<a id="sym-1684507"></a>

## boost::expressions::has_attribute::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 123 · function

```
result_type boost::expressions::has_attribute::operator () (boost::log::record_view const & rec) const
```

AST · строки 123–126

```
125 Возвращает operator()(rec.attribute_values())
```

<a id="sym-1684508"></a>

## boost::expressions::has_attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 134 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<has_attribute<AttributeValueT>>> boost::expressions::has_attr(attribute_name const & name)
```

Границы Ctags · строки 134–139

```
136 Операция — typedef aux::unary_function_terminal< has_attribute< AttributeValueT > > terminal_type;
137 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name) }};
138 Возвращает act
```

<a id="sym-1684509"></a>

## boost::expressions::has_attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 145 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<has_attribute<void>>> boost::expressions::has_attr(attribute_name const & name)
```

Границы Ctags · строки 145–150

```
147 Операция — typedef aux::unary_function_terminal< has_attribute< void > > terminal_type;
148 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name) }};
149 Возвращает act
```

<a id="sym-1684510"></a>

## boost::expressions::has_attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/has_attr.hpp, строка 157 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<has_attribute<typename DescriptorT::value_type>>> boost::expressions::has_attr(attribute_keyword<DescriptorT,ActorT> const &)
```

AST · строки 157–162

```
159 Операция — typedef aux::unary_function_terminal< has_attribute< typename DescriptorT::value_type > > terminal_type;
160 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name()) }};
161 Возвращает act
```

<a id="sym-1684511"></a>

## boost::expressions::aux::is_debugger_present::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/is_debugger_present.hpp, строка 42 · prototype

```
BOOST_LOG_API result_type boost::expressions::aux::is_debugger_present::operator () () const
```

Реализация для этой записи пока не установлена.

<a id="sym-1684512"></a>

## boost::expressions::is_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/is_in_range.hpp, строка 89 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_is_in_range<T,typename boost::log::aux::make_embedded_string_type<BoundaryT>::type,FallbackPolicyT>>> boost::expressions::is_in_range(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & attr,BoundaryT const & least,BoundaryT const & most)
```

AST · строки 89–95

```
91 Операция — typedef typename boost::log::aux::make_embedded_string_type< BoundaryT >::type boundary_type;
92 Операция — typedef aux::unary_function_terminal< attribute_is_in_range< T, boundary_type, FallbackPolicyT > > terminal_type;
93 Объявляет — ActorT< terminal_type > act = {{ terminal_type(attr.get_name(), std::pair< boundary_type, boundary_type >(least, most), attr.get_fallback_policy()) }};
94 Возвращает act
```

<a id="sym-1684513"></a>

## boost::expressions::is_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/is_in_range.hpp, строка 103 · function

```
BOOST_FORCEINLINE ActorT<aux::unary_function_terminal<attribute_is_in_range<typename DescriptorT::value_type,typename boost::log::aux::make_embedded_string_type<BoundaryT>::type>>> boost::expressions::is_in_range(attribute_keyword<DescriptorT,ActorT> const &,BoundaryT const & least,BoundaryT const & most)
```

AST · строки 103–109

```
105 Операция — typedef typename boost::log::aux::make_embedded_string_type< BoundaryT >::type boundary_type;
106 Операция — typedef aux::unary_function_terminal< attribute_is_in_range< typename DescriptorT::value_type, boundary_type > > terminal_type;
107 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name(), std::pair< boundary_type, boundary_type >(least, most)) }};
108 Возвращает act
```

<a id="sym-1684514"></a>

## boost::expressions::is_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/is_in_range.hpp, строка 117 · function

```
BOOST_FORCEINLINE phoenix::actor<aux::unary_function_terminal<attribute_is_in_range<T,typename boost::log::aux::make_embedded_string_type<BoundaryT>::type>>> boost::expressions::is_in_range(attribute_name const & name,BoundaryT const & least,BoundaryT const & most)
```

AST · строки 117–123

```
119 Операция — typedef typename boost::log::aux::make_embedded_string_type< BoundaryT >::type boundary_type;
120 Операция — typedef aux::unary_function_terminal< attribute_is_in_range< T, boundary_type > > terminal_type;
121 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name, std::pair< boundary_type, boundary_type >(least, most)) }};
122 Возвращает act
```

<a id="sym-1684515"></a>

## boost::expressions::attribute_matches::attribute_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/matches.hpp, строка 55 · function

```
boost::expressions::attribute_matches::attribute_matches(attribute_name const & name,RegexT const & rex)
```

AST · строки 55–57

```
55 Инициализирует — : base_type(name, boost::log::aux::match_traits< RegexT >::compile(rex))
56 Пустое тело функции.
```

<a id="sym-1684516"></a>

## boost::expressions::attribute_matches::attribute_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/matches.hpp, строка 67 · function

```
boost::expressions::attribute_matches::attribute_matches(attribute_name const & name,RegexT const & rex,U const & arg)
```

AST · строки 67–69

```
67 Инициализирует — : base_type(name, boost::log::aux::match_traits< RegexT >::compile(rex), arg)
68 Пустое тело функции.
```

<a id="sym-1684517"></a>

## boost::expressions::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/matches.hpp, строка 86 · function

```
BOOST_LOG_AUX_FORCEINLINE_MSVC_BUG982738 ActorT<aux::unary_function_terminal<attribute_matches<T,RegexT,FallbackPolicyT>>> boost::expressions::matches(attribute_actor<T,FallbackPolicyT,TagT,ActorT> const & attr,RegexT const & rex)
```

AST · строки 86–91

```
88 Операция — typedef aux::unary_function_terminal< attribute_matches< T, RegexT, FallbackPolicyT > > terminal_type;
89 Объявляет — ActorT< terminal_type > act = {{ terminal_type(attr.get_name(), rex, attr.get_fallback_policy()) }};
90 Возвращает act
```

<a id="sym-1684518"></a>

## boost::expressions::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/matches.hpp, строка 99 · function

```
BOOST_LOG_AUX_FORCEINLINE_MSVC_BUG982738 ActorT<aux::unary_function_terminal<attribute_matches<typename DescriptorT::value_type,RegexT>>> boost::expressions::matches(attribute_keyword<DescriptorT,ActorT> const &,RegexT const & rex)
```

AST · строки 99–104

```
101 Операция — typedef aux::unary_function_terminal< attribute_matches< typename DescriptorT::value_type, RegexT > > terminal_type;
102 Объявляет — ActorT< terminal_type > act = {{ terminal_type(DescriptorT::get_name(), rex) }};
103 Возвращает act
```

<a id="sym-1684519"></a>

## boost::expressions::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/expressions/predicates/matches.hpp, строка 112 · function

```
BOOST_LOG_AUX_FORCEINLINE_MSVC_BUG982738 phoenix::actor<aux::unary_function_terminal<attribute_matches<T,RegexT>>> boost::expressions::matches(attribute_name const & name,RegexT const & rex)
```

AST · строки 112–117

```
114 Операция — typedef aux::unary_function_terminal< attribute_matches< T, RegexT > > terminal_type;
115 Объявляет — phoenix::actor< terminal_type > act = {{ terminal_type(name, rex) }};
116 Возвращает act
```

<a id="sym-1684520"></a>

## boost::sinks::asynchronous_sink::run_func::run_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 157 · function

```
boost::sinks::asynchronous_sink::run_func::run_func(asynchronous_sink * self)
```

AST · строки 157–159

```
157 Инициализирует — : m_self(self)
158 Пустое тело функции.
```

<a id="sym-1684521"></a>

## boost::sinks::asynchronous_sink::run_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 161 · function

```
result_type boost::sinks::asynchronous_sink::run_func::operator ()() const
```

Передаёт управление m_self->run без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает m_self->run()
```

<a id="sym-1684522"></a>

## boost::sinks::asynchronous_sink::scoped_feeding_operation::scoped_feeding_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 175 · function

```
boost::sinks::asynchronous_sink::scoped_feeding_operation::scoped_feeding_operation(asynchronous_sink & self)
```

AST · строки 175–177

```
175 Инициализирует — : m_self(self)
176 Пустое тело функции.
```

<a id="sym-1684523"></a>

## boost::sinks::asynchronous_sink::scoped_feeding_operation::~scoped_feeding_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 179 · function

```
boost::sinks::asynchronous_sink::scoped_feeding_operation::~scoped_feeding_operation()
```

Передаёт управление m_self.complete_feeding_operation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает m_self.complete_feeding_operation()
```

<a id="sym-1684524"></a>

## boost::sinks::asynchronous_sink::scoped_flag::scoped_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 197 · function

```
boost::sinks::asynchronous_sink::scoped_flag::scoped_flag(frontend_mutex_type & mut,std::condition_variable_any & cond,boost::atomic<bool> & f)
```

AST · строки 197–200

```
197 Инициализирует — : m_Mutex(mut), m_Cond(cond), m_Flag(f)
199 Пустое тело функции.
```

<a id="sym-1684525"></a>

## boost::sinks::asynchronous_sink::scoped_flag::~scoped_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 201 · function

```
boost::sinks::asynchronous_sink::scoped_flag::~scoped_flag()
```

AST · строки 201–212

```
203 Защищённый блок — try
205   Объявляет — std::lock_guard< frontend_mutex_type > lock(m_Mutex);
206   Вызывает m_Flag.store(false, boost::memory_order_relaxed)
207   Вызывает m_Cond.notify_all()
209   Обработчик исключения — catch (...)
```

<a id="sym-1684526"></a>

## boost::sinks::asynchronous_sink::asynchronous_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 265 · function

```
boost::sinks::asynchronous_sink::asynchronous_sink(bool start_thread=true)
```

AST · строки 265–274

```
265 Инициализирует — : base_type(true), m_pBackend(boost::make_shared< sink_backend_type >()), m_ActiveOperation(idle), m_StopRequested(false), m_FlushRequested(false)
272 Если (start_thread)
273   Вызывает start_feeding_thread()
```

<a id="sym-1684527"></a>

## boost::sinks::asynchronous_sink::asynchronous_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 286 · function

```
boost::sinks::asynchronous_sink::asynchronous_sink(shared_ptr<sink_backend_type> const & backend,bool start_thread=true)
```

AST · строки 286–295

```
286 Инициализирует — : base_type(true), m_pBackend(backend), m_ActiveOperation(idle), m_StopRequested(false), m_FlushRequested(false)
293 Если (start_thread)
294   Вызывает start_feeding_thread()
```

<a id="sym-1684528"></a>

## boost::sinks::asynchronous_sink::~asynchronous_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 318 · function

```
BOOST_LOG_SINK_CTOR_FORWARD_INTERNAL,~ boost::sinks::asynchronous_sink::~asynchronous_sink()
```

Передаёт управление stop без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 318–321

```
320 Вызывает stop()
```

<a id="sym-1684529"></a>

## boost::sinks::asynchronous_sink::locked_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 326 · function

```
locked_backend_ptr boost::sinks::asynchronous_sink::locked_backend()
```

Возвращает результат locked_backend_ptr с аргументами m_pBackend, m_BackendMutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает locked_backend_ptr(m_pBackend, m_BackendMutex)
```

<a id="sym-1684530"></a>

## boost::sinks::asynchronous_sink::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 334 · function

```
void boost::sinks::asynchronous_sink::consume(record_view const & rec)
```

AST · строки 334–344

```
336 Если (BOOST_UNLIKELY(m_FlushRequested.load(boost::memory_order_acquire)))
338   Объявляет — std::unique_lock< frontend_mutex_type > lock(base_type::frontend_mutex());
340   Цикл с условием — while (m_FlushRequested.load(boost::memory_order_acquire))
341     Вызывает m_BlockCond.wait(lock)
343 Вызывает queue_base_type::enqueue(rec)
```

<a id="sym-1684531"></a>

## boost::sinks::asynchronous_sink::try_consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 349 · function

```
bool boost::sinks::asynchronous_sink::try_consume(record_view const & rec)
```

AST · строки 349–355

```
351 Если (!m_FlushRequested.load(boost::memory_order_acquire))
352   Возвращает queue_base_type::try_enqueue(rec)
353 Иначе
354   Возвращает false
```

<a id="sym-1684532"></a>

## boost::sinks::asynchronous_sink::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 366 · function

```
void boost::sinks::asynchronous_sink::run()
```

AST · строки 366–391

```
370 Объявляет — std::unique_lock< frontend_mutex_type > lock(base_type::frontend_mutex());
371 Если (start_feeding_operation(lock, feeding_records))
372   Завершает вызов без значения
375 Объявляет — scoped_feeding_operation guard(*this);
378 Цикл с условием — while (true)
380   Вызывает do_feed_records()
381   Если (!m_StopRequested.load(boost::memory_order_acquire))
384     Объявляет — record_view rec;
385     Если (queue_base_type::dequeue_ready(rec))
386       Вызывает base_type::feed_record(rec, m_BackendMutex, *m_pBackend)
388   Иначе
389     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1684533"></a>

## boost::sinks::asynchronous_sink::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 416 · function

```
void boost::sinks::asynchronous_sink::stop()
```

AST · строки 416–430

```
418 Объявляет — std::thread feeding_thread;
420 Объявляет — std::lock_guard< frontend_mutex_type > lock(base_type::frontend_mutex());
422 Вызывает m_StopRequested.store(true, boost::memory_order_release)
423 Вызывает queue_base_type::interrupt_dequeue()
425 Вызывает m_DedicatedFeedingThread.swap(feeding_thread)
428 Если (feeding_thread.joinable())
429   Вызывает feeding_thread.join()
```

<a id="sym-1684534"></a>

## boost::sinks::asynchronous_sink::feed_records

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 437 · function

```
void boost::sinks::asynchronous_sink::feed_records()
```

AST · строки 437–450

```
441 Объявляет — std::unique_lock< frontend_mutex_type > lock(base_type::frontend_mutex());
442 Если (start_feeding_operation(lock, feeding_records))
443   Завершает вызов без значения
446 Объявляет — scoped_feeding_operation guard(*this);
449 Вызывает do_feed_records()
```

<a id="sym-1684535"></a>

## boost::sinks::asynchronous_sink::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 457 · function

```
void boost::sinks::asynchronous_sink::flush()
```

Границы Ctags · строки 457–482

```
460 Объявляет — std::unique_lock< frontend_mutex_type > lock(base_type::frontend_mutex());
461 Если (static_cast< unsigned int >(m_ActiveOperation & feeding_records) != 0u)
464   Вызывает m_FlushRequested.store(true, boost::memory_order_release)
465   Вызывает queue_base_type::interrupt_dequeue()
466   Цикл с условием — while (!m_StopRequested.load(boost::memory_order_acquire) && m_FlushRequested.load(boost::memory_order_acquire))
467     Вызывает m_BlockCond.wait(lock)
471   Если (m_ActiveOperation != idle)
472     Завершает вызов без значения
475 Записывает в m_ActiveOperation значение flushing
476 Вызывает m_FlushRequested.store(true, boost::memory_order_relaxed)
479 Объявляет — scoped_feeding_operation guard(*this);
481 Вызывает do_feed_records()
```

<a id="sym-1684536"></a>

## boost::sinks::asynchronous_sink::start_feeding_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 487 · function

```
void boost::sinks::asynchronous_sink::start_feeding_thread()
```

AST · строки 487–490

```
489 Вызывает std::thread(run_func(this)).swap(m_DedicatedFeedingThread)
```

<a id="sym-1684537"></a>

## boost::sinks::asynchronous_sink::start_feeding_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 493 · function

```
bool boost::sinks::asynchronous_sink::start_feeding_operation(std::unique_lock<frontend_mutex_type> & lock,operation op)
```

AST · строки 493–512

```
495 Цикл с условием — while (m_ActiveOperation != idle)
497   Если (BOOST_UNLIKELY(op == feeding_records && m_ActiveOperation == feeding_records))
498     Вызывает BOOST_LOG_THROW_DESCR(unexpected_call, "Asynchronous sink frontend already runs a record feeding thread")
500   Если (BOOST_UNLIKELY(m_StopRequested.load(boost::memory_order_relaxed)))
502     Вызывает m_StopRequested.store(false, boost::memory_order_relaxed)
503     Возвращает true
506   Вызывает m_BlockCond.wait(lock)
509 Записывает в m_ActiveOperation значение op
511 Возвращает false
```

<a id="sym-1684538"></a>

## boost::sinks::asynchronous_sink::complete_feeding_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 515 · function

```
void boost::sinks::asynchronous_sink::complete_feeding_operation()
```

AST · строки 515–527

```
517 Защищённый блок — try
519   Объявляет — std::lock_guard< frontend_mutex_type > lock(base_type::frontend_mutex());
520   Записывает в m_ActiveOperation значение idle
521   Вызывает m_StopRequested.store(false, boost::memory_order_relaxed)
522   Вызывает m_BlockCond.notify_all()
524   Обработчик исключения — catch (...)
```

<a id="sym-1684539"></a>

## boost::sinks::asynchronous_sink::do_feed_records

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/async_frontend.hpp, строка 530 · function

```
void boost::sinks::asynchronous_sink::do_feed_records()
```

AST · строки 530–552

```
532 Цикл с условием — while (!m_StopRequested.load(boost::memory_order_acquire))
534   Объявляет — record_view rec;
535   Объявляет — bool dequeued = false;
536   Если (BOOST_LIKELY(!m_FlushRequested.load(boost::memory_order_acquire)))
537     Записывает в dequeued значение queue_base_type::try_dequeue_ready(rec)
538   Иначе
539     Записывает в dequeued значение queue_base_type::try_dequeue(rec)
541   Если (dequeued)
542     Вызывает base_type::feed_record(rec, m_BackendMutex, *m_pBackend)
543   Иначе
544     Выходит из ближайшего цикла или switch — break;
547 Если (BOOST_UNLIKELY(m_FlushRequested.load(boost::memory_order_acquire)))
549   Объявляет — scoped_flag guard(base_type::frontend_mutex(), m_BlockCond, m_FlushRequested);
550   Вызывает base_type::flush_backend(m_BackendMutex, *m_pBackend)
```

<a id="sym-1684540"></a>

## boost::sinks::aux::direct_mapping_visitor::direct_mapping_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 59 · function

```
boost::sinks::aux::direct_mapping_visitor::direct_mapping_visitor(mapped_type & extracted)
```

AST · строки 59–62

```
59 Инициализирует — : m_Extracted(extracted)
61 Пустое тело функции.
```

<a id="sym-1684541"></a>

## boost::sinks::aux::direct_mapping_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 64 · function

```
void boost::sinks::aux::direct_mapping_visitor::operator () (T const & val) const
```

AST · строки 64–67

```
66 Записывает в m_Extracted значение mapped_type(val)
```

<a id="sym-1684542"></a>

## boost::sinks::aux::direct_mapping_visitor::direct_mapping_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 79 · function

```
boost::sinks::aux::direct_mapping_visitor::direct_mapping_visitor(mapped_type & extracted)
```

AST · строки 79–82

```
79 Инициализирует — : m_Extracted(extracted)
81 Пустое тело функции.
```

<a id="sym-1684543"></a>

## boost::sinks::aux::direct_mapping_visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 84 · function

```
void boost::sinks::aux::direct_mapping_visitor::operator () (T const & val) const
```

AST · строки 84–88

```
86 Объявляет — mapped_type v = { static_cast< IntT >(val) };
87 Записывает в m_Extracted значение v
```

<a id="sym-1684544"></a>

## boost::sinks::basic_direct_mapping::basic_direct_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 131 · function

```
boost::sinks::basic_direct_mapping::basic_direct_mapping(attribute_name const & name,mapped_type const & default_value)
```

AST · строки 131–135

```
131 Инициализирует — : m_Name(name), m_DefaultValue(default_value)
134 Пустое тело функции.
```

<a id="sym-1684545"></a>

## boost::sinks::basic_direct_mapping::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 143 · function

```
mapped_type boost::sinks::basic_direct_mapping::operator () (record_view const & rec) const
```

AST · строки 143–149

```
145 Объявляет — mapped_type res = m_DefaultValue;
146 Объявляет — aux::direct_mapping_visitor< mapped_type > vis(res);
147 Вызывает m_Invoker(m_Name, rec.attribute_values(), vis)
148 Возвращает res
```

<a id="sym-1684546"></a>

## boost::sinks::basic_custom_mapping::reference_proxy::reference_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 191 · function

```
boost::sinks::basic_custom_mapping::reference_proxy::reference_proxy(mapping_type & mapping,attribute_value_type const & key)
```

AST · строки 191–191

```
191 Инициализирует — : m_Mapping(mapping), m_Key(key)
191 Пустое тело функции.
```

<a id="sym-1684547"></a>

## boost::sinks::basic_custom_mapping::reference_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 193 · function

```
reference_proxy const & boost::sinks::basic_custom_mapping::reference_proxy::operator =(mapped_type const & val) const
```

Границы Ctags · строки 193–197

```
195 Записывает в m_Mapping[m_Key] значение val
196 Возвращает *this
```

<a id="sym-1684548"></a>

## boost::sinks::basic_custom_mapping::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 207 · function

```
boost::sinks::basic_custom_mapping::visitor::visitor(mapping_type const & mapping,mapped_type & extracted)
```

AST · строки 207–211

```
207 Инициализирует — : m_Mapping(mapping), m_Extracted(extracted)
210 Пустое тело функции.
```

<a id="sym-1684549"></a>

## boost::sinks::basic_custom_mapping::visitor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 213 · function

```
void boost::sinks::basic_custom_mapping::visitor::operator () (T const & val) const
```

AST · строки 213–218

```
215 Объявляет — typename mapping_type::const_iterator it = m_Mapping.find(val);
216 Если (it != m_Mapping.end())
217   Записывает в m_Extracted значение it->second
```

<a id="sym-1684550"></a>

## boost::sinks::basic_custom_mapping::basic_custom_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 244 · function

```
boost::sinks::basic_custom_mapping::basic_custom_mapping(attribute_name const & name,mapped_type const & default_value)
```

AST · строки 244–248

```
244 Инициализирует — : m_Name(name), m_DefaultValue(default_value)
247 Пустое тело функции.
```

<a id="sym-1684551"></a>

## boost::sinks::basic_custom_mapping::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 257 · function

```
mapped_type boost::sinks::basic_custom_mapping::operator () (record_view const & rec) const
```

AST · строки 257–263

```
259 Объявляет — mapped_type res = m_DefaultValue;
260 Объявляет — visitor vis(m_Mapping, res);
261 Вызывает m_Invoker(m_Name, rec.attribute_values(), vis)
262 Возвращает res
```

<a id="sym-1684552"></a>

## boost::sinks::basic_custom_mapping::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/attribute_mapping.hpp, строка 273 · function

```
reference_proxy boost::sinks::basic_custom_mapping::operator [] (attribute_value_type const & key)
```

Возвращает результат reference_proxy с аргументами m_Mapping, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–279

```
278 Возвращает reference_proxy(m_Mapping, key)
```

<a id="sym-1684553"></a>

## boost::sinks::basic_sink_frontend::basic_sink_frontend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 80 · function

```
boost::sinks::basic_sink_frontend::basic_sink_frontend(bool cross_thread)
```

AST · строки 80–82

```
80 Инициализирует — : sink(cross_thread)
81 Пустое тело функции.
```

<a id="sym-1684554"></a>

## boost::sinks::basic_sink_frontend::set_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 88 · function

```
void boost::sinks::basic_sink_frontend::set_filter(FunT const & filter)
```

AST с фрагментами · строки 88–92

```
90 Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< mutex_type > lock(m_Mutex);)
91 Записывает в m_Filter значение filter
```

<a id="sym-1684555"></a>

## boost::sinks::basic_sink_frontend::reset_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 96 · function

```
void boost::sinks::basic_sink_frontend::reset_filter()
```

AST с фрагментами · строки 96–100

```
98 Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< mutex_type > lock(m_Mutex);)
99 Вызывает m_Filter.reset()
```

<a id="sym-1684556"></a>

## boost::sinks::basic_sink_frontend::set_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 106 · function

```
void boost::sinks::basic_sink_frontend::set_exception_handler(FunT const & handler)
```

AST с фрагментами · строки 106–110

```
108 Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< mutex_type > lock(m_Mutex);)
109 Записывает в m_ExceptionHandler значение handler
```

<a id="sym-1684557"></a>

## boost::sinks::basic_sink_frontend::reset_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 115 · function

```
void boost::sinks::basic_sink_frontend::reset_exception_handler()
```

AST с фрагментами · строки 115–119

```
117 Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< mutex_type > lock(m_Mutex);)
118 Вызывает m_ExceptionHandler.clear()
```

<a id="sym-1684558"></a>

## boost::sinks::basic_sink_frontend::will_consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 126 · function

```
bool boost::sinks::basic_sink_frontend::will_consume(attribute_value_set const & attrs)
```

Границы Ctags с фрагментами · строки 126–140

```
128 Вложенное определение — BOOST_LOG_EXPR_IF_MT(boost::log::aux::shared_lock_guard< mutex_type > lock(m_Mutex);)
```

<a id="sym-1684559"></a>

## boost::sinks::basic_sink_frontend::frontend_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 145 · function

```
mutex_type & boost::sinks::basic_sink_frontend::frontend_mutex() const
```

Границы Ctags · строки 145–145

```
145 Возвращает m_Mutex
```

<a id="sym-1684560"></a>

## boost::sinks::basic_sink_frontend::exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 149 · function

```
exception_handler_type & boost::sinks::basic_sink_frontend::exception_handler()
```

Границы Ctags · строки 149–149

```
149 Возвращает m_ExceptionHandler
```

<a id="sym-1684561"></a>

## boost::sinks::basic_sink_frontend::exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 151 · function

```
exception_handler_type const & boost::sinks::basic_sink_frontend::exception_handler() const
```

Границы Ctags · строки 151–151

```
151 Возвращает m_ExceptionHandler
```

<a id="sym-1684562"></a>

## boost::sinks::basic_sink_frontend::feed_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 155 · function

```
void boost::sinks::basic_sink_frontend::feed_record(record_view const & rec,BackendMutexT & backend_mutex,BackendT & backend)
```

AST с фрагментами · строки 155–169

```
157 Защищённый блок — try
159   Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< BackendMutexT > lock(backend_mutex);)
160   Вызывает backend.consume(rec)
162   Обработчик исключения — catch (...)
164     Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::shared_lock_guard< mutex_type > lock(m_Mutex);)
165     Если (m_ExceptionHandler.empty())
166       Выбрасывает исключение — throw;
167     Вызывает m_ExceptionHandler()
```

<a id="sym-1684563"></a>

## boost::sinks::basic_sink_frontend::try_feed_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 173 · function

```
bool boost::sinks::basic_sink_frontend::try_feed_record(record_view const & rec,BackendMutexT & backend_mutex,BackendT & backend)
```

AST · строки 173–196

```
175 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
176   Защищённый блок — try
178     Если (!backend_mutex.try_lock())
179       Возвращает false
181     Обработчик исключения — catch (...)
183       Объявляет — boost::log::aux::shared_lock_guard< mutex_type > frontend_lock(this->frontend_mutex());
184       Если (this->exception_handler().empty())
185         Выбрасывает исключение — throw;
186       Вызывает this->exception_handler()()
187       Возвращает false
190   Объявляет — boost::log::aux::exclusive_auto_unlocker< BackendMutexT > unlocker(backend_mutex);
193 Объявляет — boost::log::aux::fake_mutex m;
194 Вызывает feed_record(rec, m, backend)
195 Возвращает true
```

<a id="sym-1684564"></a>

## boost::sinks::basic_sink_frontend::flush_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 200 · function

```
void boost::sinks::basic_sink_frontend::flush_backend(BackendMutexT & backend_mutex,BackendT & backend)
```

AST с фрагментами · строки 200–205

```
202 Операция — typedef typename BackendT::frontend_requirements frontend_requirements;
203 Фрагмент с неоднозначным синтаксисом — flush_backend_impl(backend_mutex, backend, typename has_requirement< frontend_requirements, flushing >::type())
204 Операция — ;
```

<a id="sym-1684565"></a>

## boost::sinks::basic_sink_frontend::flush_backend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 210 · function

```
void boost::sinks::basic_sink_frontend::flush_backend_impl(BackendMutexT & backend_mutex,BackendT & backend,boost::true_type)
```

AST с фрагментами · строки 210–224

```
212 Защищённый блок — try
214   Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< BackendMutexT > lock(backend_mutex);)
215   Вызывает backend.flush()
217   Обработчик исключения — catch (...)
219     Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::shared_lock_guard< mutex_type > lock(m_Mutex);)
220     Если (m_ExceptionHandler.empty())
221       Выбрасывает исключение — throw;
222     Вызывает m_ExceptionHandler()
```

<a id="sym-1684566"></a>

## boost::sinks::basic_sink_frontend::flush_backend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 227 · function

```
void boost::sinks::basic_sink_frontend::flush_backend_impl(BackendMutexT &,BackendT &,boost::false_type)
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-1684567"></a>

## boost::sinks::basic_formatting_sink_frontend::formatting_context::cleanup_guard::cleanup_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 265 · function

```
boost::sinks::basic_formatting_sink_frontend::formatting_context::cleanup_guard::cleanup_guard(formatting_context & ctx)
```

AST · строки 265–267

```
265 Инициализирует — : m_context(ctx)
266 Пустое тело функции.
```

<a id="sym-1684568"></a>

## boost::sinks::basic_formatting_sink_frontend::formatting_context::cleanup_guard::~cleanup_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 269 · function

```
boost::sinks::basic_formatting_sink_frontend::formatting_context::cleanup_guard::~cleanup_guard()
```

AST · строки 269–275

```
271 Вызывает m_context.m_FormattedRecord.clear()
272 Вызывает m_context.m_FormattingStream.rdbuf()->max_size(m_context.m_FormattedRecord.max_size())
273 Вызывает m_context.m_FormattingStream.rdbuf()->storage_overflow(false)
274 Вызывает m_context.m_FormattingStream.clear()
```

<a id="sym-1684569"></a>

## boost::sinks::basic_formatting_sink_frontend::formatting_context::formatting_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 292 · function

```
boost::sinks::basic_formatting_sink_frontend::formatting_context::formatting_context()
```

Передаёт управление m_FormattingStream.exceptions с аргументами std::ios_base::badbit | std::ios_base::failbit. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 292–299

```
298 Вызывает m_FormattingStream.exceptions(std::ios_base::badbit | std::ios_base::failbit)
```

<a id="sym-1684570"></a>

## boost::sinks::basic_formatting_sink_frontend::formatting_context::formatting_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 301 · function

```
boost::sinks::basic_formatting_sink_frontend::formatting_context::formatting_context(unsigned int version,std::locale const & loc,formatter_type const & formatter)
```

AST · строки 301–308

```
301 Инициализирует — : m_Version(version), m_FormattingStream(m_FormattedRecord), m_Formatter(formatter)
306 Вызывает m_FormattingStream.exceptions(std::ios_base::badbit | std::ios_base::failbit)
307 Вызывает m_FormattingStream.imbue(loc)
```

<a id="sym-1684571"></a>

## boost::sinks::basic_formatting_sink_frontend::basic_formatting_sink_frontend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 339 · function

```
boost::sinks::basic_formatting_sink_frontend::basic_formatting_sink_frontend(bool cross_thread)
```

Границы Ctags · строки 339–345

```
344 Пустое тело функции.
```

<a id="sym-1684572"></a>

## boost::sinks::basic_formatting_sink_frontend::set_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 351 · function

```
void boost::sinks::basic_formatting_sink_frontend::set_formatter(FunT const & formatter)
```

AST · строки 351–360

```
353 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
354   Объявляет — boost::log::aux::exclusive_lock_guard< mutex_type > lock(this->frontend_mutex());
355   Записывает в m_Formatter значение formatter
356   Вызывает m_Version.opaque_add(1u, boost::memory_order_relaxed)
357   Ветка препроцессора — #else
358     Записывает в m_Context.m_Formatter значение formatter
```

<a id="sym-1684573"></a>

## boost::sinks::basic_formatting_sink_frontend::reset_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 364 · function

```
void boost::sinks::basic_formatting_sink_frontend::reset_formatter()
```

AST · строки 364–373

```
366 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
367   Объявляет — boost::log::aux::exclusive_lock_guard< mutex_type > lock(this->frontend_mutex());
368   Вызывает m_Formatter.reset()
369   Вызывает m_Version.opaque_add(1u, boost::memory_order_relaxed)
370   Ветка препроцессора — #else
371     Вызывает m_Context.m_Formatter.reset()
```

<a id="sym-1684574"></a>

## boost::sinks::basic_formatting_sink_frontend::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 378 · function

```
std::locale boost::sinks::basic_formatting_sink_frontend::getloc() const
```

AST · строки 378–386

```
380 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
381   Объявляет — boost::log::aux::exclusive_lock_guard< mutex_type > lock(this->frontend_mutex());
382   Возвращает m_Locale
383   Ветка препроцессора — #else
384     Возвращает m_Context.m_FormattingStream.getloc()
```

<a id="sym-1684575"></a>

## boost::sinks::basic_formatting_sink_frontend::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 390 · function

```
void boost::sinks::basic_formatting_sink_frontend::imbue(std::locale const & loc)
```

AST · строки 390–399

```
392 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
393   Объявляет — boost::log::aux::exclusive_lock_guard< mutex_type > lock(this->frontend_mutex());
394   Записывает в m_Locale значение loc
395   Вызывает m_Version.opaque_add(1u, boost::memory_order_relaxed)
396   Ветка препроцессора — #else
397     Вызывает m_Context.m_FormattingStream.imbue(loc)
```

<a id="sym-1684576"></a>

## boost::sinks::basic_formatting_sink_frontend::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 403 · function

```
formatter_type & boost::sinks::basic_formatting_sink_frontend::formatter()
```

Границы Ctags · строки 403–410

```
405 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
406   Возвращает m_Formatter
407   Ветка препроцессора — #else
408     Возвращает m_Context.m_Formatter
```

<a id="sym-1684577"></a>

## boost::sinks::basic_formatting_sink_frontend::feed_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 414 · function

```
void boost::sinks::basic_formatting_sink_frontend::feed_record(record_view const & rec,BackendMutexT & backend_mutex,BackendT & backend)
```

AST с фрагментами · строки 414–451

```
416 Объявляет — formatting_context* context;
418 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
419   Записывает в context значение m_pContext.get()
420   Если (!context || context->m_Version != m_Version.load(boost::memory_order_relaxed))
423     Объявляет — boost::log::aux::shared_lock_guard< mutex_type > lock(this->frontend_mutex());
424     Записывает в context значение new formatting_context(m_Version.load(boost::memory_order_relaxed), m_Locale, m_Formatter)
426     Вызывает m_pContext.reset(context)
428   Ветка препроцессора — #else
429     Записывает в context значение &m_Context
432 Объявляет — typename formatting_context::cleanup_guard cleanup(*context);
434 Защищённый блок — try
437   Вызывает context->m_Formatter(rec, context->m_FormattingStream)
438   Вызывает context->m_FormattingStream.flush()
441   Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< BackendMutexT > lock(backend_mutex);)
442   Вызывает backend.consume(rec, context->m_FormattedRecord)
444   Обработчик исключения — catch (...)
446     Вызывает BOOST_LOG_EXPR_IF_MT(boost::log::aux::shared_lock_guard< mutex_type > lock(this->frontend_mutex());)
447     Если (this->exception_handler().empty())
448       Выбрасывает исключение — throw;
449     Вызывает this->exception_handler()()
```

<a id="sym-1684578"></a>

## boost::sinks::basic_formatting_sink_frontend::try_feed_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/basic_sink_frontend.hpp, строка 455 · function

```
bool boost::sinks::basic_formatting_sink_frontend::try_feed_record(record_view const & rec,BackendMutexT & backend_mutex,BackendT & backend)
```

AST · строки 455–478

```
457 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
458   Защищённый блок — try
460     Если (!backend_mutex.try_lock())
461       Возвращает false
463     Обработчик исключения — catch (...)
465       Объявляет — boost::log::aux::shared_lock_guard< mutex_type > frontend_lock(this->frontend_mutex());
466       Если (this->exception_handler().empty())
467         Выбрасывает исключение — throw;
468       Вызывает this->exception_handler()()
469       Возвращает false
472   Объявляет — boost::log::aux::exclusive_auto_unlocker< BackendMutexT > unlocker(backend_mutex);
475 Объявляет — boost::log::aux::fake_mutex m;
476 Вызывает feed_record(rec, m, backend)
477 Возвращает true
```

<a id="sym-1684579"></a>

## boost::sinks::block_on_overflow::thread_context::thread_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/block_on_overflow.hpp, строка 64 · function

```
boost::sinks::block_on_overflow::thread_context::thread_context()
```

AST · строки 64–64

```
64 Инициализирует — : result(true)
64 Пустое тело функции.
```

<a id="sym-1684580"></a>

## boost::sinks::block_on_overflow::block_on_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/block_on_overflow.hpp, строка 81 · function

```
BOOST_DEFAULTED_FUNCTION (,{})bool on_overflow (record_view const &,LockT & lock) boost::sinks::block_on_overflow::block_on_overflow()
```

Границы Ctags · строки 81–103

```
94 Объявляет — thread_context context;
95 Вызывает m_thread_contexts.push_back(context)
96 Тело цикла — do
98   Вызывает context.cond.wait(lock)
96 Условие продолжения — (context.is_linked())
102 Возвращает context.result
```

<a id="sym-1684581"></a>

## boost::sinks::block_on_overflow::on_queue_space_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/block_on_overflow.hpp, строка 109 · function

```
void boost::sinks::block_on_overflow::on_queue_space_available()
```

AST · строки 109–116

```
111 Если (!m_thread_contexts.empty())
113   Вызывает m_thread_contexts.front().cond.notify_one()
114   Вызывает m_thread_contexts.pop_front()
```

<a id="sym-1684582"></a>

## boost::sinks::block_on_overflow::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/block_on_overflow.hpp, строка 122 · function

```
void boost::sinks::block_on_overflow::interrupt()
```

AST · строки 122–131

```
124 Цикл с условием — while (!m_thread_contexts.empty())
126   Объявляет — thread_context& context = m_thread_contexts.front();
127   Записывает в context.result значение false
128   Вызывает context.cond.notify_one()
129   Вызывает m_thread_contexts.pop_front()
```

<a id="sym-1684583"></a>

## boost::sinks::bounded_fifo_queue::bounded_fifo_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 80 · function

```
boost::sinks::bounded_fifo_queue::bounded_fifo_queue()
```

AST · строки 80–82

```
80 Инициализирует — : m_interruption_requested(false)
81 Пустое тело функции.
```

<a id="sym-1684584"></a>

## boost::sinks::bounded_fifo_queue::bounded_fifo_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 85 · function

```
boost::sinks::bounded_fifo_queue::bounded_fifo_queue(ArgsT const &)
```

AST · строки 85–87

```
85 Инициализирует — : m_interruption_requested(false)
86 Пустое тело функции.
```

<a id="sym-1684585"></a>

## boost::sinks::bounded_fifo_queue::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 90 · function

```
void boost::sinks::bounded_fifo_queue::enqueue(record_view const & rec)
```

AST · строки 90–103

```
92 Объявляет — std::unique_lock< mutex_type > lock(m_mutex);
93 Объявляет — std::size_t size = m_queue.size();
94 Цикл — for (; size >= MaxQueueSizeV; size = m_queue.size())
96   Если (!overflow_strategy::on_overflow(rec, lock))
97     Завершает вызов без значения
100 Вызывает m_queue.push(rec)
101 Если (size == 0)
102   Вызывает m_cond.notify_one()
```

<a id="sym-1684586"></a>

## boost::sinks::bounded_fifo_queue::try_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 106 · function

```
bool boost::sinks::bounded_fifo_queue::try_enqueue(record_view const & rec)
```

AST · строки 106–124

```
108 Объявляет — std::unique_lock< mutex_type > lock(m_mutex, std::try_to_lock);
109 Если (lock.owns_lock())
111   Объявляет — const std::size_t size = m_queue.size();
114   Если (size < MaxQueueSizeV)
116     Вызывает m_queue.push(rec)
117     Если (size == 0)
118       Вызывает m_cond.notify_one()
119     Возвращает true
123 Возвращает false
```

<a id="sym-1684587"></a>

## boost::sinks::bounded_fifo_queue::try_dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 127 · function

```
bool boost::sinks::bounded_fifo_queue::try_dequeue_ready(record_view & rec)
```

Возвращает результат try_dequeue с аргументами rec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает try_dequeue(rec)
```

<a id="sym-1684588"></a>

## boost::sinks::bounded_fifo_queue::try_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 133 · function

```
bool boost::sinks::bounded_fifo_queue::try_dequeue(record_view & rec)
```

AST · строки 133–146

```
135 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
136 Объявляет — const std::size_t size = m_queue.size();
137 Если (size > 0)
139   Вызывает rec.swap(m_queue.front())
140   Вызывает m_queue.pop()
141   Вызывает overflow_strategy::on_queue_space_available()
142   Возвращает true
145 Возвращает false
```

<a id="sym-1684589"></a>

## boost::sinks::bounded_fifo_queue::dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 149 · function

```
bool boost::sinks::bounded_fifo_queue::dequeue_ready(record_view & rec)
```

AST · строки 149–171

```
151 Объявляет — std::unique_lock< mutex_type > lock(m_mutex);
153 Цикл с условием — while (!m_interruption_requested)
155   Объявляет — const std::size_t size = m_queue.size();
156   Если (size > 0)
158     Вызывает rec.swap(m_queue.front())
159     Вызывает m_queue.pop()
160     Вызывает overflow_strategy::on_queue_space_available()
161     Возвращает true
163   Иначе
165     Вызывает m_cond.wait(lock)
168 Записывает в m_interruption_requested значение false
170 Возвращает false
```

<a id="sym-1684590"></a>

## boost::sinks::bounded_fifo_queue::interrupt_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_fifo_queue.hpp, строка 174 · function

```
void boost::sinks::bounded_fifo_queue::interrupt_dequeue()
```

AST · строки 174–180

```
176 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
177 Записывает в m_interruption_requested значение true
178 Вызывает overflow_strategy::interrupt()
179 Вызывает m_cond.notify_one()
```

<a id="sym-1684591"></a>

## boost::sinks::bounded_ordering_queue::get_ordering_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 97 · function

```
std::chrono::steady_clock::duration boost::sinks::bounded_ordering_queue::get_ordering_window() const
```

AST · строки 97–100

```
99 Возвращает m_ordering_window
```

<a id="sym-1684592"></a>

## boost::sinks::bounded_ordering_queue::get_default_ordering_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 106 · function

```
BOOST_CONSTEXPR std::chrono::steady_clock::duration boost::sinks::bounded_ordering_queue::get_default_ordering_window()
```

Возвращает результат std::chrono::milliseconds с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–116

```
115 Возвращает std::chrono::milliseconds(30)
```

<a id="sym-1684593"></a>

## boost::sinks::bounded_ordering_queue::bounded_ordering_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 121 · function

```
boost::sinks::bounded_ordering_queue::bounded_ordering_queue(ArgsT const & args)
```

AST · строки 121–126

```
121 Инициализирует — : m_ordering_window(std::chrono::duration_cast< std::chrono::steady_clock::duration >(args[keywords::ordering_window || &bounded_ordering_queue::get_default_ordering_window])), m_queue(args[keywords::order]), m_interruption_requested(false)
125 Пустое тело функции.
```

<a id="sym-1684594"></a>

## boost::sinks::bounded_ordering_queue::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 129 · function

```
void boost::sinks::bounded_ordering_queue::enqueue(record_view const & rec)
```

AST · строки 129–142

```
131 Объявляет — std::unique_lock< mutex_type > lock(m_mutex);
132 Объявляет — std::size_t size = m_queue.size();
133 Цикл — for (; size >= MaxQueueSizeV; size = m_queue.size())
135   Если (!overflow_strategy::on_overflow(rec, lock))
136     Завершает вызов без значения
139 Вызывает m_queue.push(enqueued_record(rec))
140 Если (size == 0)
141   Вызывает m_cond.notify_one()
```

<a id="sym-1684595"></a>

## boost::sinks::bounded_ordering_queue::try_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 145 · function

```
bool boost::sinks::bounded_ordering_queue::try_enqueue(record_view const & rec)
```

AST · строки 145–163

```
147 Объявляет — std::unique_lock< mutex_type > lock(m_mutex, std::try_to_lock);
148 Если (lock.owns_lock())
150   Объявляет — const std::size_t size = m_queue.size();
153   Если (size < MaxQueueSizeV)
155     Вызывает m_queue.push(enqueued_record(rec))
156     Если (size == 0)
157       Вызывает m_cond.notify_one()
158     Возвращает true
162 Возвращает false
```

<a id="sym-1684596"></a>

## boost::sinks::bounded_ordering_queue::try_dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 166 · function

```
bool boost::sinks::bounded_ordering_queue::try_dequeue_ready(record_view & rec)
```

AST · строки 166–185

```
168 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
169 Объявляет — const std::size_t size = m_queue.size();
170 Если (size > 0)
172   Объявляет — const auto now = std::chrono::steady_clock::now();
173   Объявляет — enqueued_record const& elem = m_queue.top();
174   Если ((now - elem.m_timestamp) >= m_ordering_window)
177     Записывает в rec значение elem.m_record
178     Вызывает m_queue.pop()
179     Вызывает overflow_strategy::on_queue_space_available()
180     Возвращает true
184 Возвращает false
```

<a id="sym-1684597"></a>

## boost::sinks::bounded_ordering_queue::try_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 188 · function

```
bool boost::sinks::bounded_ordering_queue::try_dequeue(record_view & rec)
```

AST · строки 188–202

```
190 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
191 Объявляет — const std::size_t size = m_queue.size();
192 Если (size > 0)
194   Объявляет — enqueued_record const& elem = m_queue.top();
195   Записывает в rec значение elem.m_record
196   Вызывает m_queue.pop()
197   Вызывает overflow_strategy::on_queue_space_available()
198   Возвращает true
201 Возвращает false
```

<a id="sym-1684598"></a>

## boost::sinks::bounded_ordering_queue::dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 205 · function

```
bool boost::sinks::bounded_ordering_queue::dequeue_ready(record_view & rec)
```

AST · строки 205–238

```
207 Объявляет — std::unique_lock< mutex_type > lock(m_mutex);
209 Цикл с условием — while (!m_interruption_requested)
211   Объявляет — const std::size_t size = m_queue.size();
212   Если (size > 0)
214     Объявляет — const auto now = std::chrono::steady_clock::now();
215     Объявляет — enqueued_record const& elem = m_queue.top();
216     Объявляет — const auto difference = now - elem.m_timestamp;
217     Если (difference >= m_ordering_window)
219       Записывает в rec значение elem.m_record
220       Вызывает m_queue.pop()
221       Вызывает overflow_strategy::on_queue_space_available()
222       Возвращает true
224     Иначе
227       Вызывает m_cond.wait_for(lock, m_ordering_window - difference)
230   Иначе
232     Вызывает m_cond.wait(lock)
235 Записывает в m_interruption_requested значение false
237 Возвращает false
```

<a id="sym-1684599"></a>

## boost::sinks::bounded_ordering_queue::interrupt_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/bounded_ordering_queue.hpp, строка 241 · function

```
void boost::sinks::bounded_ordering_queue::interrupt_dequeue()
```

AST · строки 241–247

```
243 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
244 Записывает в m_interruption_requested значение true
245 Вызывает overflow_strategy::interrupt()
246 Вызывает m_cond.notify_one()
```

<a id="sym-1684600"></a>

## boost::sinks::basic_debug_output_backend::basic_debug_output_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/debug_output_backend.hpp, строка 64 · prototype

```
BOOST_LOG_API boost::sinks::basic_debug_output_backend::basic_debug_output_backend()
```

Комментарий исходника

```
!
Constructor. Initializes the sink backend.
```

<a id="sym-1684601"></a>

## boost::sinks::basic_debug_output_backend::~basic_debug_output_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/debug_output_backend.hpp, строка 68 · prototype

```
BOOST_LOG_API boost::sinks::basic_debug_output_backend::~basic_debug_output_backend()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684602"></a>

## boost::sinks::basic_debug_output_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/debug_output_backend.hpp, строка 73 · prototype

```
BOOST_LOG_API void boost::sinks::basic_debug_output_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method passes the formatted message to debugger
```

<a id="sym-1684603"></a>

## boost::sinks::drop_on_overflow::on_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/drop_on_overflow.hpp, строка 51 · function

```
bool boost::sinks::drop_on_overflow::on_overflow(record_view const &,LockT &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1684604"></a>

## boost::sinks::drop_on_overflow::on_queue_space_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/drop_on_overflow.hpp, строка 59 · function

```
void boost::sinks::drop_on_overflow::on_queue_space_available()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1684605"></a>

## boost::sinks::drop_on_overflow::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/drop_on_overflow.hpp, строка 66 · function

```
void boost::sinks::drop_on_overflow::interrupt()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1684606"></a>

## boost::sinks::event_log::direct_event_type_mapping::direct_event_type_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 84 · function

```
boost::sinks::event_log::direct_event_type_mapping::direct_event_type_mapping(attribute_name const & name)
```

AST · строки 84–87

```
84 Инициализирует — : base_type(name, info)
86 Пустое тело функции.
```

<a id="sym-1684607"></a>

## boost::sinks::event_log::custom_event_type_mapping::custom_event_type_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 110 · function

```
boost::sinks::event_log::custom_event_type_mapping::custom_event_type_mapping(attribute_name const & name)
```

AST · строки 110–113

```
110 Инициализирует — : base_type(name, info)
112 Пустое тело функции.
```

<a id="sym-1684608"></a>

## boost::sinks::event_log::direct_event_id_mapping::direct_event_id_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 136 · function

```
boost::sinks::event_log::direct_event_id_mapping::direct_event_id_mapping(attribute_name const & name)
```

AST · строки 136–139

```
136 Инициализирует — : base_type(name, make_event_id(0))
138 Пустое тело функции.
```

<a id="sym-1684609"></a>

## boost::sinks::event_log::custom_event_id_mapping::custom_event_id_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 162 · function

```
boost::sinks::event_log::custom_event_id_mapping::custom_event_id_mapping(attribute_name const & name)
```

AST · строки 162–165

```
162 Инициализирует — : base_type(name, make_event_id(0))
164 Пустое тело функции.
```

<a id="sym-1684610"></a>

## boost::sinks::event_log::direct_event_category_mapping::direct_event_category_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 188 · function

```
boost::sinks::event_log::direct_event_category_mapping::direct_event_category_mapping(attribute_name const & name)
```

AST · строки 188–191

```
188 Инициализирует — : base_type(name, make_event_category(0))
190 Пустое тело функции.
```

<a id="sym-1684611"></a>

## boost::sinks::event_log::custom_event_category_mapping::custom_event_category_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 214 · function

```
boost::sinks::event_log::custom_event_category_mapping::custom_event_category_mapping(attribute_name const & name)
```

AST · строки 214–217

```
214 Инициализирует — : base_type(name, make_event_category(0))
216 Пустое тело функции.
```

<a id="sym-1684612"></a>

## boost::sinks::event_log::basic_event_composer::event_map_reference::event_map_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 287 · function

```
boost::sinks::event_log::basic_event_composer::event_map_reference::event_map_reference(event_id id,basic_event_composer<char_type> & owner)
```

AST · строки 287–292

```
287 Инициализирует — : m_ID(id), m_Owner(owner), m_Composer(0)
291 Пустое тело функции.
```

<a id="sym-1684613"></a>

## boost::sinks::event_log::basic_event_composer::event_map_reference::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 295 · function

```
event_map_reference & boost::sinks::event_log::basic_event_composer::event_map_reference::operator %(FormatterT const & fmt)
```

Границы Ctags · строки 295–299

```
297 Записывает в m_Composer значение m_Owner.add_formatter(m_ID, m_Composer, formatter_type(fmt))
298 Возвращает *this
```

<a id="sym-1684614"></a>

## boost::sinks::event_log::basic_event_composer::basic_event_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 316 · prototype

```
boost::sinks::event_log::basic_event_composer::basic_event_composer(event_id_mapper_type const & id_mapper)
```

Комментарий исходника

```
!
Default constructor. Creates an empty map of events.

\param id_mapper An event identifier mapping function that will be used to extract event ID from attribute values
```

<a id="sym-1684615"></a>

## boost::sinks::event_log::basic_event_composer::basic_event_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 320 · prototype

```
boost::sinks::event_log::basic_event_composer::basic_event_composer(basic_event_composer const & that)
```

Комментарий исходника

```
!
Copy constructor. Performs a deep copy of the object.
```

<a id="sym-1684616"></a>

## boost::sinks::event_log::basic_event_composer::~basic_event_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 324 · prototype

```
boost::sinks::event_log::basic_event_composer::~basic_event_composer()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-1684617"></a>

## boost::sinks::event_log::basic_event_composer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 329 · prototype

```
basic_event_composer & boost::sinks::event_log::basic_event_composer::operator =(basic_event_composer that)
```

Комментарий исходника

```
!
Assignment. Provides strong exception guarantee.
```

<a id="sym-1684618"></a>

## boost::sinks::event_log::basic_event_composer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 333 · prototype

```
void boost::sinks::event_log::basic_event_composer::swap(basic_event_composer & that)
```

Комментарий исходника

```
!
Swaps \c *this and \c that objects.
```

<a id="sym-1684619"></a>

## boost::sinks::event_log::basic_event_composer::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 340 · prototype

```
event_map_reference boost::sinks::event_log::basic_event_composer::operator [] (event_id id)
```

Комментарий исходника

```
!
Initiates creation of a new event description. The result of the operator can be used to
add formatters for insertion strings construction. The returned reference type is implementation detail.

\param id Event identifier.
```

<a id="sym-1684620"></a>

## boost::sinks::event_log::basic_event_composer::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 347 · prototype

```
event_map_reference boost::sinks::event_log::basic_event_composer::operator [] (int id)
```

Комментарий исходника

```
!
Initiates creation of a new event description. The result of the operator can be used to
add formatters for insertion strings construction. The returned reference type is implementation detail.

\param id Event identifier.
```

<a id="sym-1684621"></a>

## boost::sinks::event_log::basic_event_composer::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 357 · prototype

```
event_id boost::sinks::event_log::basic_event_composer::operator () (record_view const & rec,insertion_list & insertions) const
```

Комментарий исходника

```
!
Event composition operator. Extracts an event identifier from the attribute values by calling event ID mapper.
Then runs all formatters that were registered for the event with the extracted ID. The results of formatting
are returned in the \a insertions parameter.

\param rec Log record view
\param insertions A sequence of formatted insertion strings
\return An event identifier that was extracted from \c attributes
```

<a id="sym-1684622"></a>

## boost::sinks::event_log::basic_event_composer::add_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 362 · prototype

```
insertion_composer * boost::sinks::event_log::basic_event_composer::add_formatter(event_id id,insertion_composer * composer,formatter_type const & fmt)
```

Комментарий исходника

```
! Adds a formatter to the insertion composers list
```

<a id="sym-1684623"></a>

## boost::sinks::basic_simple_event_log_backend::basic_simple_event_log_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 427 · prototype

```
BOOST_LOG_API boost::sinks::basic_simple_event_log_backend::basic_simple_event_log_backend()
```

Комментарий исходника

```
!
Default constructor. Registers event source with name based on the application
executable file name in the Application log. If such a registration is already
present, it is not overridden.
```

<a id="sym-1684624"></a>

## boost::sinks::basic_simple_event_log_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 444 · prototype

```
boost::sinks::basic_simple_event_log_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(basic_simple_event_log_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684625"></a>

## boost::sinks::basic_simple_event_log_backend::set_event_type_mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 458 · prototype

```
BOOST_LOG_API void boost::sinks::basic_simple_event_log_backend::set_event_type_mapper(event_type_mapper_type const & mapper)
```

Комментарий исходника

```
!
The method installs the function object that maps application severity levels to WinAPI event types
```

<a id="sym-1684626"></a>

## boost::sinks::basic_simple_event_log_backend::get_default_log_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 463 · prototype

```
BOOST_LOG_API string_type boost::sinks::basic_simple_event_log_backend::get_default_log_name()
```

Комментарий исходника

```
!
\returns Default log name: Application
```

<a id="sym-1684627"></a>

## boost::sinks::basic_simple_event_log_backend::get_default_source_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 467 · prototype

```
BOOST_LOG_API string_type boost::sinks::basic_simple_event_log_backend::get_default_source_name()
```

Комментарий исходника

```
!
\returns Default log source name that is based on the application executable file name and the sink name
```

<a id="sym-1684628"></a>

## boost::sinks::basic_simple_event_log_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 472 · prototype

```
BOOST_LOG_API void boost::sinks::basic_simple_event_log_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method puts the formatted message to the event log
```

<a id="sym-1684629"></a>

## boost::sinks::basic_simple_event_log_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 478 · function

```
void boost::sinks::basic_simple_event_log_backend::construct(ArgsT const & args)
```

AST · строки 478–485

```
480 Вызывает construct( args[keywords::target | string_type()], args[keywords::log_name || &basic_simple_event_log_backend::get_default_log_name], args[keywords::log_source || &basic_simple_event_log_backend::get_default_source_name], args[keywords::registration | event_log::on_demand])
```

<a id="sym-1684630"></a>

## boost::sinks::basic_simple_event_log_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 486 · prototype

```
BOOST_LOG_API void boost::sinks::basic_simple_event_log_backend::construct(string_type const & target,string_type const & log_name,string_type const & source_name,event_log::registration_mode reg_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684631"></a>

## boost::sinks::basic_event_log_backend::basic_event_log_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 547 · function

```
boost::sinks::basic_event_log_backend::basic_event_log_backend(std::basic_string<T> const & message_file_name)
```

Передаёт управление construct с аргументами keywords::message_file = message_file_name. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает construct(keywords::message_file = message_file_name)
```

<a id="sym-1684632"></a>

## boost::sinks::basic_event_log_backend::basic_event_log_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 556 · function

```
boost::sinks::basic_event_log_backend::basic_event_log_backend(filesystem::path const & message_file_name)
```

Передаёт управление construct с аргументами keywords::message_file = message_file_name. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает construct(keywords::message_file = message_file_name)
```

<a id="sym-1684633"></a>

## boost::sinks::basic_event_log_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 578 · prototype

```
boost::sinks::basic_event_log_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(basic_event_log_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684634"></a>

## boost::sinks::basic_event_log_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 594 · prototype

```
BOOST_LOG_API void boost::sinks::basic_event_log_backend::consume(record_view const & rec)
```

Комментарий исходника

```
!
The method creates an event in the event log

\param rec Log record to consume
```

<a id="sym-1684635"></a>

## boost::sinks::basic_event_log_backend::set_event_type_mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 599 · prototype

```
BOOST_LOG_API void boost::sinks::basic_event_log_backend::set_event_type_mapper(event_type_mapper_type const & mapper)
```

Комментарий исходника

```
!
The method installs the function object that maps application severity levels to WinAPI event types
```

<a id="sym-1684636"></a>

## boost::sinks::basic_event_log_backend::set_event_category_mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 604 · prototype

```
BOOST_LOG_API void boost::sinks::basic_event_log_backend::set_event_category_mapper(event_category_mapper_type const & mapper)
```

Комментарий исходника

```
!
The method installs the function object that extracts event category from attribute values
```

<a id="sym-1684637"></a>

## boost::sinks::basic_event_log_backend::set_event_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 610 · prototype

```
BOOST_LOG_API void boost::sinks::basic_event_log_backend::set_event_composer(event_composer_type const & composer)
```

Комментарий исходника

```
!
The method installs the function object that extracts event identifier from the attributes and creates
insertion strings that will replace placeholders in the event message.
```

<a id="sym-1684638"></a>

## boost::sinks::basic_event_log_backend::get_default_log_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 615 · prototype

```
BOOST_LOG_API string_type boost::sinks::basic_event_log_backend::get_default_log_name()
```

Комментарий исходника

```
!
\returns Default log name: Application
```

<a id="sym-1684639"></a>

## boost::sinks::basic_event_log_backend::get_default_source_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 619 · prototype

```
BOOST_LOG_API string_type boost::sinks::basic_event_log_backend::get_default_source_name()
```

Комментарий исходника

```
!
\returns Default log source name that is based on the application executable file name and the sink name
```

<a id="sym-1684640"></a>

## boost::sinks::basic_event_log_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 625 · function

```
void boost::sinks::basic_event_log_backend::construct(ArgsT const & args)
```

AST · строки 625–633

```
627 Вызывает construct( filesystem::path(args[keywords::message_file | filesystem::path()]), args[keywords::target | string_type()], args[keywords::log_name || &basic_event_log_backend::get_default_log_name], args[keywords::log_source || &basic_event_log_backend::get_default_source_name], args[keywords::registration | event_log::on_demand])
```

<a id="sym-1684641"></a>

## boost::sinks::basic_event_log_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_backend.hpp, строка 634 · prototype

```
BOOST_LOG_API void boost::sinks::basic_event_log_backend::construct(filesystem::path const & message_file_name,string_type const & target,string_type const & log_name,string_type const & source_name,event_log::registration_mode reg_mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 549](symbols-1685.md#sym-1684631) · [строка 558](symbols-1685.md#sym-1684632)

<a id="sym-1684642"></a>

## boost::sinks::event_log::make_event_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_constants.hpp, строка 44 · function

```
event_id boost::sinks::event_log::make_event_id(unsigned int id)
```

AST · строки 44–48

```
46 Объявляет — event_id iden = { id };
47 Возвращает iden
```

<a id="sym-1684643"></a>

## boost::sinks::event_log::make_event_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_constants.hpp, строка 56 · function

```
event_category boost::sinks::event_log::make_event_category(unsigned short cat)
```

AST · строки 56–60

```
58 Объявляет — event_category category = { cat };
59 Возвращает category
```

<a id="sym-1684644"></a>

## boost::sinks::event_log::make_event_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/event_log_constants.hpp, строка 74 · prototype

```
BOOST_LOG_API event_type boost::sinks::event_log::make_event_type(unsigned short lev)
```

Комментарий исходника

```
!
The function constructs log record level from an integer
```

<a id="sym-1684645"></a>

## boost::sinks::sink::sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 51 · function

```
boost::sinks::sink::sink(bool cross_thread)
```

AST · строки 51–53

```
51 Инициализирует — : m_cross_thread(cross_thread)
52 Пустое тело функции.
```

<a id="sym-1684646"></a>

## boost::sinks::sink::~sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 58 · function

```
boost::sinks::sink::~sink()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1684647"></a>

## boost::sinks::sink::will_consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 65 · prototype

```
bool boost::sinks::sink::will_consume(attribute_value_set const & attributes)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1684648"></a>

## boost::sinks::sink::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 72 · prototype

```
void boost::sinks::sink::consume(record_view const & rec)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1684649"></a>

## boost::sinks::sink::try_consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 83 · function

```
bool boost::sinks::sink::try_consume(record_view const & rec)
```

AST · строки 83–87

```
85 Вызывает consume(rec)
86 Возвращает true
```

<a id="sym-1684650"></a>

## boost::sinks::sink::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 94 · prototype

```
void boost::sinks::sink::flush()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1684651"></a>

## boost::sinks::sink::is_cross_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sink.hpp, строка 101 · function

```
bool boost::sinks::sink::is_cross_thread() const
```

AST · строки 101–101

```
101 Возвращает m_cross_thread
```

<a id="sym-1684652"></a>

## boost::sinks::synchronous_sink::synchronous_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 110 · function

```
boost::sinks::synchronous_sink::synchronous_sink()
```

AST · строки 110–114

```
110 Инициализирует — : base_type(false), m_pBackend(boost::make_shared< sink_backend_type >())
113 Пустое тело функции.
```

<a id="sym-1684653"></a>

## boost::sinks::synchronous_sink::synchronous_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 122 · function

```
boost::sinks::synchronous_sink::synchronous_sink(shared_ptr<sink_backend_type> const & backend)
```

AST · строки 122–126

```
122 Инициализирует — : base_type(false), m_pBackend(backend)
125 Пустое тело функции.
```

<a id="sym-1684654"></a>

## boost::sinks::synchronous_sink::locked_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 142 · function

```
boost::sinks::synchronous_sink::locked_backend()
```

Возвращает результат locked_backend_ptr с аргументами m_pBackend, m_BackendMutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает locked_backend_ptr(m_pBackend, m_BackendMutex)
```

<a id="sym-1684655"></a>

## boost::sinks::synchronous_sink::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 150 · function

```
void boost::sinks::synchronous_sink::consume(record_view const & rec)
```

Передаёт управление base_type::feed_record с аргументами rec, m_BackendMutex, *m_pBackend. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает base_type::feed_record(rec, m_BackendMutex, *m_pBackend)
```

<a id="sym-1684656"></a>

## boost::sinks::synchronous_sink::try_consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 158 · function

```
bool boost::sinks::synchronous_sink::try_consume(record_view const & rec)
```

Возвращает результат base_type::try_feed_record с аргументами rec, m_BackendMutex, *m_pBackend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает base_type::try_feed_record(rec, m_BackendMutex, *m_pBackend)
```

<a id="sym-1684657"></a>

## boost::sinks::synchronous_sink::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/sync_frontend.hpp, строка 168 · function

```
void boost::sinks::synchronous_sink::flush()
```

Передаёт управление base_type::flush_backend с аргументами m_BackendMutex, *m_pBackend. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 168–171

```
170 Вызывает base_type::flush_backend(m_BackendMutex, *m_pBackend)
```

<a id="sym-1684658"></a>

## boost::sinks::syslog::direct_severity_mapping::direct_severity_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 89 · function

```
boost::sinks::syslog::direct_severity_mapping::direct_severity_mapping(attribute_name const & name)
```

AST · строки 89–92

```
89 Инициализирует — : base_type(name, info)
91 Пустое тело функции.
```

<a id="sym-1684659"></a>

## boost::sinks::syslog::custom_severity_mapping::custom_severity_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 115 · function

```
boost::sinks::syslog::custom_severity_mapping::custom_severity_mapping(attribute_name const & name)
```

AST · строки 115–118

```
115 Инициализирует — : base_type(name, info)
117 Пустое тело функции.
```

<a id="sym-1684660"></a>

## boost::sinks::syslog_backend::syslog_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 176 · prototype

```
BOOST_LOG_API boost::sinks::syslog_backend::syslog_backend()
```

Комментарий исходника

```
!
Constructor. Creates a UDP socket-based backend with <tt>syslog::user</tt> facility code.
IPv4 protocol will be used.
```

<a id="sym-1684661"></a>

## boost::sinks::syslog_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 192 · prototype

```
boost::sinks::syslog_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(syslog_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684662"></a>

## boost::sinks::syslog_backend::set_severity_mapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 206 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::set_severity_mapper(severity_mapper_type const & mapper)
```

Комментарий исходника

```
!
The method installs the function object that maps application severity levels to syslog levels
```

<a id="sym-1684663"></a>

## boost::sinks::syslog_backend::set_local_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 219 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::set_local_address(std::string const & addr,unsigned short port=514)
```

Комментарий исходника

```
!
The method sets the local host name which log records will be sent from. The host name
is resolved to obtain the final IP address.

\note Does not have effect if the backend was constructed to use native syslog API

\param addr The local address
\param port The local port number
```

<a id="sym-1684664"></a>

## boost::sinks::syslog_backend::set_local_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 228 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::set_local_address(boost::asio::ip::address const & addr,unsigned short port=514)
```

Комментарий исходника

```
!
The method sets the local address which log records will be sent from.

\note Does not have effect if the backend was constructed to use native syslog API

\param addr The local address
\param port The local port number
```

<a id="sym-1684665"></a>

## boost::sinks::syslog_backend::set_target_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 239 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::set_target_address(std::string const & addr,unsigned short port=514)
```

Комментарий исходника

```
!
The method sets the remote host name where log records will be sent to. The host name
is resolved to obtain the final IP address.

\note Does not have effect if the backend was constructed to use native syslog API

\param addr The remote host address
\param port The port number on the remote host
```

<a id="sym-1684666"></a>

## boost::sinks::syslog_backend::set_target_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 248 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::set_target_address(boost::asio::ip::address const & addr,unsigned short port=514)
```

Комментарий исходника

```
!
The method sets the address of the remote host where log records will be sent to.

\note Does not have effect if the backend was constructed to use native syslog API

\param addr The remote host address
\param port The port number on the remote host
```

<a id="sym-1684667"></a>

## boost::sinks::syslog_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 255 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method passes the formatted message to the syslog API or sends to a syslog server
```

<a id="sym-1684668"></a>

## boost::sinks::syslog_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 261 · function

```
void boost::sinks::syslog_backend::construct(ArgsT const & args)
```

AST с фрагментами · строки 261–272

```
263 Вызывает construct( args[keywords::facility | syslog::user], #if !defined(BOOST_LOG_NO_ASIO) args[keywords::use_impl | syslog::udp_socket_based], #else args[keywords::use_impl | syslog::native], #endif args[keywords::ip_version | v4], args[keywords::ident | std::string()])
```

<a id="sym-1684669"></a>

## boost::sinks::syslog_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_backend.hpp, строка 273 · prototype

```
BOOST_LOG_API void boost::sinks::syslog_backend::construct(syslog::facility facility,syslog::impl_types use_impl,ip_versions ip_version,std::string const & ident)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684670"></a>

## boost::sinks::syslog::make_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_constants.hpp, строка 53 · prototype

```
BOOST_LOG_API level boost::sinks::syslog::make_level(int lev)
```

Комментарий исходника

```
!
The function constructs log record level from an integer
```

<a id="sym-1684671"></a>

## boost::sinks::syslog::make_facility

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/syslog_constants.hpp, строка 87 · prototype

```
BOOST_LOG_API facility boost::sinks::syslog::make_facility(int fac)
```

Комментарий исходника

```
!
The function constructs log source facility from an integer
```

<a id="sym-1684672"></a>

## boost::sinks::file::scan_result::scan_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 78 · function

```
boost::sinks::file::scan_result::scan_result()
```

Границы Ctags · строки 78–81

```
80 Пустое тело функции.
```

<a id="sym-1684673"></a>

## boost::sinks::file::collector::collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 94 · prototype

```
boost::sinks::file::collector::collector()
```

Комментарий исходника

```
!
Default constructor
```

<a id="sym-1684674"></a>

## boost::sinks::file::collector::is_in_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 118 · prototype

```
bool boost::sinks::file::collector::is_in_storage(filesystem::path const & src_path) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1684675"></a>

## boost::sinks::file::collector::scan_for_files

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 149 · prototype

```
scan_result boost::sinks::file::collector::scan_for_files(scan_method method,filesystem::path const & pattern=filesystem::path ())
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1684676"></a>

## boost::sinks::file::aux::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 158 · prototype

```
BOOST_LOG_API shared_ptr<collector> boost::sinks::file::aux::make_collector(filesystem::path const & target_dir,uintmax_t max_size,uintmax_t min_free_space,uintmax_t max_files=(std::numeric_limits<uintmax_t>::max)())
```

Комментарий исходника

```
! Creates and returns a file collector with the specified parameters
```

<a id="sym-1684677"></a>

## boost::sinks::file::aux::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 165 · function

```
shared_ptr<collector> boost::sinks::file::aux::make_collector(ArgsT const & args)
```

AST · строки 165–172

```
167 Возвращает aux::make_collector( filesystem::path(args[keywords::target]), args[keywords::max_size | (std::numeric_limits< uintmax_t >::max)()], args[keywords::min_free_space | static_cast< uintmax_t >(0)], args[keywords::max_files | (std::numeric_limits< uintmax_t >::max)()])
```

<a id="sym-1684678"></a>

## boost::sinks::file::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 179 · function

```
shared_ptr<collector> boost::sinks::file::make_collector(T1 const & a1)
```

Возвращает результат aux::make_collector с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает aux::make_collector(a1)
```

<a id="sym-1684679"></a>

## boost::sinks::file::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 184 · function

```
shared_ptr<collector> boost::sinks::file::make_collector(T1 const & a1,T2 const & a2)
```

AST · строки 184–187

```
186 Возвращает aux::make_collector((a1, a2))
```

<a id="sym-1684680"></a>

## boost::sinks::file::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 189 · function

```
shared_ptr<collector> boost::sinks::file::make_collector(T1 const & a1,T2 const & a2,T3 const & a3)
```

AST · строки 189–192

```
191 Возвращает aux::make_collector((a1, a2, a3))
```

<a id="sym-1684681"></a>

## boost::sinks::file::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 194 · function

```
shared_ptr<collector> boost::sinks::file::make_collector(T1 const & a1,T2 const & a2,T3 const & a3,T4 const & a4)
```

AST · строки 194–197

```
196 Возвращает aux::make_collector((a1, a2, a3, a4))
```

<a id="sym-1684682"></a>

## boost::sinks::file::make_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 236 · prototype

```
shared_ptr<collector> boost::sinks::file::make_collector(ArgsT...const & args)
```

Комментарий исходника

```
!
The function creates a file collector for the specified target directory.
Each target directory is managed by a single file collector, so if
this function is called several times for the same directory,
it will return a reference to the same file collector. It is safe
to use the same collector in different sinks, even in a multithreaded
application.

One can specify certain restrictions for the stored files, such as
maximum total size or minimum free space left in the target directory.
If any of the specified restrictions is not met, the oldest stored file
is deleted. If the same collector is requested more than once with
different restrictions, the collector will act according to the most strict
combination of all specified restrictions.

The following named parameters are supported:

\li \c target - Specifies the target directory for the files being stored in. This parameter
                is mandatory.
\li \c max_size - Specifies the maximum total size, in bytes, of stored files that the collector
                  will try not to exceed. If the size exceeds this threshold the oldest file(s) is
                  deleted to free space. Note that the threshold may be exceeded if the size of
                  individual files exceed the \c max_size value. The threshold is not maintained,
                  if not specified.
\li \c min_free_space - Specifies the minimum free space, in bytes, in the target directory that
                        the collector tries to maintain. If the threshold is exceeded, the oldest
                        file(s) is deleted to free space. The threshold is not maintained, if not
                        specified.
\li \c max_files - Specifies the maximum number of log files stored.  If the number of files exceeds
                   this threshold, the oldest file(s) is deleted to free space.  The threshhold is
                   not maintained if not specified.

\return The file collector.
```

<a id="sym-1684683"></a>

## boost::sinks::file::rotation_at_time_point::rotation_at_time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 277 · prototype

```
BOOST_LOG_API boost::sinks::file::rotation_at_time_point::rotation_at_time_point(unsigned char hour,unsigned char minute,unsigned char second)
```

Комментарий исходника

```
!
Creates a rotation time point of every day at the specified time

\param hour The rotation hour, should be within 0 and 23
\param minute The rotation minute, should be within 0 and 59
\param second The rotation second, should be within 0 and 59
```

<a id="sym-1684684"></a>

## boost::sinks::file::rotation_at_time_point::rotation_at_time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 287 · prototype

```
BOOST_LOG_API boost::sinks::file::rotation_at_time_point::rotation_at_time_point(date_time::weekdays wday,unsigned char hour=0,unsigned char minute=0,unsigned char second=0)
```

Комментарий исходника

```
!
Creates a rotation time point of each specified weekday at the specified time

\param wday The weekday of the rotation
\param hour The rotation hour, should be within 0 and 23
\param minute The rotation minute, should be within 0 and 59
\param second The rotation second, should be within 0 and 59
```

<a id="sym-1684685"></a>

## boost::sinks::file::rotation_at_time_point::rotation_at_time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 301 · prototype

```
BOOST_LOG_API boost::sinks::file::rotation_at_time_point::rotation_at_time_point(gregorian::greg_day mday,unsigned char hour=0,unsigned char minute=0,unsigned char second=0)
```

Комментарий исходника

```
!
Creates a rotation time point of each specified day of month at the specified time

\param mday The monthday of the rotation, should be within 1 and 31
\param hour The rotation hour, should be within 0 and 23
\param minute The rotation minute, should be within 0 and 59
\param second The rotation second, should be within 0 and 59
```

<a id="sym-1684686"></a>

## boost::sinks::file::rotation_at_time_point::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 310 · prototype

```
BOOST_LOG_API bool boost::sinks::file::rotation_at_time_point::operator () () const
```

Комментарий исходника

```
!
Checks if it's time to rotate the file
```

<a id="sym-1684687"></a>

## boost::sinks::file::rotation_at_time_interval::rotation_at_time_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 332 · function

```
boost::sinks::file::rotation_at_time_interval::rotation_at_time_interval(posix_time::time_duration const & interval)
```

AST · строки 332–337

```
332 Инициализирует — : m_Interval(interval)
335 Вызывает BOOST_ASSERT(!interval.is_special())
336 Вызывает BOOST_ASSERT(interval.total_seconds() > 0)
```

<a id="sym-1684688"></a>

## boost::sinks::file::rotation_at_time_interval::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 342 · prototype

```
BOOST_LOG_API bool boost::sinks::file::rotation_at_time_interval::operator () () const
```

Комментарий исходника

```
!
Checks if it's time to rotate the file
```

<a id="sym-1684689"></a>

## boost::sinks::text_file_backend::text_file_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 395 · prototype

```
BOOST_LOG_API boost::sinks::text_file_backend::text_file_backend()
```

Комментарий исходника

```
!
Default constructor. The constructed sink backend uses default values of all the parameters.
```

<a id="sym-1684690"></a>

## boost::sinks::text_file_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 433 · prototype

```
boost::sinks::text_file_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(text_file_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684691"></a>

## boost::sinks::text_file_backend::set_file_name_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 451 · function

```
void boost::sinks::text_file_backend::set_file_name_pattern(PathT const & pattern)
```

AST · строки 451–454

```
453 Вызывает set_file_name_pattern_internal(filesystem::path(pattern))
```

<a id="sym-1684692"></a>

## boost::sinks::text_file_backend::set_target_file_name_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 467 · function

```
void boost::sinks::text_file_backend::set_target_file_name_pattern(PathT const & pattern)
```

AST · строки 467–470

```
469 Вызывает set_target_file_name_pattern_internal(filesystem::path(pattern))
```

<a id="sym-1684693"></a>

## boost::sinks::text_file_backend::set_open_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 477 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_open_mode(std::ios_base::openmode mode)
```

Комментарий исходника

```
!
The method sets the file open mode

\param mode File open mode
```

<a id="sym-1684694"></a>

## boost::sinks::text_file_backend::set_file_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 485 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_file_collector(shared_ptr<file::collector> const & collector)
```

Комментарий исходника

```
!
The method sets the log file collector function. The function is called
on file rotation and is being passed the written file name.

\param collector The file collector function object
```

<a id="sym-1684695"></a>

## boost::sinks::text_file_backend::set_open_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 494 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_open_handler(open_handler_type const & handler)
```

Комментарий исходника

```
!
The method sets file opening handler. The handler will be called every time
the backend opens a new temporary file. The handler may write a header to the
opened file in order to maintain file validity.

\param handler The file open handler function object
```

<a id="sym-1684696"></a>

## boost::sinks::text_file_backend::set_close_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 503 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_close_handler(close_handler_type const & handler)
```

Комментарий исходника

```
!
The method sets file closing handler. The handler will be called every time
the backend closes a temporary file. The handler may write a footer to the
opened file in order to maintain file validity.

\param handler The file close handler function object
```

<a id="sym-1684697"></a>

## boost::sinks::text_file_backend::set_rotation_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 513 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_rotation_size(uintmax_t size)
```

Комментарий исходника

```
!
The method sets maximum file size. When the size is reached, file rotation is performed.

\note The size does not count any possible character translations that may happen in
      the underlying API. This may result in greater actual sizes of the written files.

\param size The maximum file size, in characters.
```

<a id="sym-1684698"></a>

## boost::sinks::text_file_backend::set_time_based_rotation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 524 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_time_based_rotation(time_based_rotation_predicate const & predicate)
```

Комментарий исходника

```
!
The method sets the predicate that defines the time-based condition for file rotation.

\note The rotation always occurs on writing a log record, so the rotation is
      not strictly bound to the specified condition.

\param predicate The predicate that defines the time-based condition for file rotation.
                 If empty, no time-based rotation will take place.
```

<a id="sym-1684699"></a>

## boost::sinks::text_file_backend::enable_final_rotation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 534 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::enable_final_rotation(bool enable)
```

Комментарий исходника

```
!
The method allows to enable or disable log file rotation on sink destruction.

By default the sink backend will rotate the log file, if it's been written to, on
destruction.

\param enable The flag indicates whether the final rotation should be performed.
```

<a id="sym-1684700"></a>

## boost::sinks::text_file_backend::auto_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 541 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::auto_flush(bool enable=true)
```

Комментарий исходника

```
!
Sets the flag to automatically flush write buffers of the file being written after each log record.

\param enable The flag indicates whether the automatic buffer flush should be performed.
```

<a id="sym-1684701"></a>

## boost::sinks::text_file_backend::set_auto_newline_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 549 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_auto_newline_mode(auto_newline_mode mode)
```

Комментарий исходника

```
!
Selects whether a trailing newline should be automatically inserted after every log record. See
\c auto_newline_mode description for the possible modes of operation.

\param mode The trailing newline insertion mode.
```

<a id="sym-1684702"></a>

## boost::sinks::text_file_backend::get_current_file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 554 · prototype

```
BOOST_LOG_API filesystem::path boost::sinks::text_file_backend::get_current_file_name() const
```

Комментарий исходника

```
!
\return The name of the currently open log file. If no file is open, returns an empty path.
```

<a id="sym-1684703"></a>

## boost::sinks::text_file_backend::scan_for_files

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 575 · prototype

```
BOOST_LOG_API uintmax_t boost::sinks::text_file_backend::scan_for_files(file::scan_method method=file::scan_matching,bool update_counter=true)
```

Комментарий исходника

```
!
Performs scanning of the target directory for log files that may have been left from
previous runs of the application. The found files are considered by the file collector
as if they were rotated.

The file scan can be performed in two ways: either all files in the target directory will
be considered as log files, or only those files that satisfy the target file name pattern.
See documentation on <tt>sinks::file::collector::scan_for_files</tt> for more information.

\pre File collector and the proper file name pattern have already been set.

\param method File scanning method
\param update_counter If \c true and \a method is \c scan_matching, the method attempts
       to update the internal file counter according to the found files. The counter
       is unaffected otherwise.
\return The number of files found.

\note The method essentially delegates to the same-named function of the file collector.
```

<a id="sym-1684704"></a>

## boost::sinks::text_file_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 581 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method writes the message to the sink
```

<a id="sym-1684705"></a>

## boost::sinks::text_file_backend::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 586 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::flush()
```

Комментарий исходника

```
!
The method flushes the currently open log file
```

<a id="sym-1684706"></a>

## boost::sinks::text_file_backend::rotate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 591 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::rotate_file()
```

Комментарий исходника

```
!
The method rotates the file
```

<a id="sym-1684707"></a>

## boost::sinks::text_file_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 597 · function

```
void boost::sinks::text_file_backend::construct(ArgsT const & args)
```

AST · строки 597–608

```
599 Вызывает construct( filesystem::path(args[keywords::file_name | filesystem::path()]), filesystem::path(args[keywords::target_file_name | filesystem::path()]), args[keywords::open_mode | (std::ios_base::trunc | std::ios_base::out)], args[keywords::rotation_size | (std::numeric_limits< uintmax_t >::max)()], args[keywords::time_based_rotation | time_based_rotation_predicate()], args[keywords::auto_newline_mode | insert_if_missing], args[keywords::auto_flush | false], args[keywords::enable_final_rotation | true])
```

<a id="sym-1684708"></a>

## boost::sinks::text_file_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 610 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::construct(filesystem::path const & pattern,filesystem::path const & target_file_name,std::ios_base::openmode mode,uintmax_t rotation_size,time_based_rotation_predicate const & time_based_rotation,auto_newline_mode auto_newline,bool auto_flush,bool enable_final_rotation)
```

Комментарий исходника

```
! Constructor implementation
```

<a id="sym-1684709"></a>

## boost::sinks::text_file_backend::set_file_name_pattern_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 621 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_file_name_pattern_internal(filesystem::path const & pattern)
```

Комментарий исходника

```
! The method sets file name pattern
```

<a id="sym-1684710"></a>

## boost::sinks::text_file_backend::set_target_file_name_pattern_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 623 · prototype

```
BOOST_LOG_API void boost::sinks::text_file_backend::set_target_file_name_pattern_internal(filesystem::path const & pattern)
```

Комментарий исходника

```
! The method sets target file name pattern
```

<a id="sym-1684711"></a>

## boost::sinks::text_file_backend::close_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_file_backend.hpp, строка 626 · prototype

```
void boost::sinks::text_file_backend::close_file()
```

Комментарий исходника

```
! Closes the currently open file
```

<a id="sym-1684712"></a>

## boost::sinks::text_ipc_message_queue_backend::text_ipc_message_queue_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 95 · function

```
boost::sinks::text_ipc_message_queue_backend::text_ipc_message_queue_backend()
```

Границы Ctags · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1684713"></a>

## boost::sinks::text_ipc_message_queue_backend::text_ipc_message_queue_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 103 · function

```
boost::sinks::text_ipc_message_queue_backend::text_ipc_message_queue_backend(BOOST_RV_REF (queue_type)queue)
```

AST · строки 103–106

```
103 Инициализирует — : m_queue(static_cast< BOOST_RV_REF(queue_type) >(queue))
105 Пустое тело функции.
```

<a id="sym-1684714"></a>

## boost::sinks::text_ipc_message_queue_backend::message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 124 · function

```
boost::sinks::text_ipc_message_queue_backend::message_queue()
```

Границы Ctags · строки 124–124

```
124 Возвращает m_queue
```

<a id="sym-1684715"></a>

## boost::sinks::text_ipc_message_queue_backend::message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 131 · function

```
queue_type const & boost::sinks::text_ipc_message_queue_backend::message_queue() const
```

Границы Ctags · строки 131–131

```
131 Возвращает m_queue
```

<a id="sym-1684716"></a>

## boost::sinks::text_ipc_message_queue_backend::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 139 · function

```
bool boost::sinks::text_ipc_message_queue_backend::is_open() const
```

Возвращает результат m_queue.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает m_queue.is_open()
```

<a id="sym-1684717"></a>

## boost::sinks::text_ipc_message_queue_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ipc_message_queue_backend.hpp, строка 147 · function

```
void boost::sinks::text_ipc_message_queue_backend::consume(record_view const &,string_type const & formatted_message)
```

AST · строки 147–157

```
149 Если (m_queue.is_open())
151   Операция — typedef typename queue_type::size_type size_type;
152   Объявляет — const string_type::size_type size = formatted_message.size();
153   Если (BOOST_UNLIKELY(size > static_cast< string_type::size_type >((std::numeric_limits< size_type >::max)())))
154     Вызывает BOOST_LOG_THROW_DESCR(limitation_error, "Message too long to send to an interprocess queue")
155   Вызывает m_queue.send(formatted_message.data(), static_cast< size_type >(size))
```

<a id="sym-1684718"></a>

## boost::sinks::file::file_name_composer_adapter::file_name_composer_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 76 · function

```
boost::sinks::file::file_name_composer_adapter::file_name_composer_adapter(formatter_type const & formatter,std::locale const & loc=std::locale ())
```

AST · строки 76–82

```
76 Инициализирует — : m_Formatter(formatter), m_FormattingStream(m_FileName)
80 Вызывает m_FormattingStream.exceptions(std::ios_base::badbit | std::ios_base::failbit)
81 Вызывает m_FormattingStream.imbue(loc)
```

<a id="sym-1684719"></a>

## boost::sinks::file::file_name_composer_adapter::file_name_composer_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 86 · function

```
boost::sinks::file::file_name_composer_adapter::file_name_composer_adapter(file_name_composer_adapter const & that)
```

AST · строки 86–92

```
86 Инициализирует — : m_Formatter(that.m_Formatter), m_FormattingStream(m_FileName)
90 Вызывает m_FormattingStream.exceptions(std::ios_base::badbit | std::ios_base::failbit)
91 Вызывает m_FormattingStream.imbue(that.m_FormattingStream.getloc())
```

<a id="sym-1684720"></a>

## boost::sinks::file::file_name_composer_adapter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 96 · function

```
file_name_composer_adapter & boost::sinks::file::file_name_composer_adapter::operator =(file_name_composer_adapter const & that)
```

Границы Ctags · строки 96–100

```
98 Записывает в m_Formatter значение that.m_Formatter
99 Возвращает *this
```

<a id="sym-1684721"></a>

## boost::sinks::file::file_name_composer_adapter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 105 · function

```
result_type boost::sinks::file::file_name_composer_adapter::operator () (record_view const & rec) const
```

AST · строки 105–114

```
107 Объявляет — boost::log::aux::cleanup_guard< stream_type > cleanup1(m_FormattingStream);
108 Объявляет — boost::log::aux::cleanup_guard< result_type::string_type > cleanup2(m_FileName);
110 Вызывает m_Formatter(rec, m_FormattingStream)
111 Вызывает m_FormattingStream.flush()
113 Возвращает result_type(m_FileName)
```

<a id="sym-1684722"></a>

## boost::sinks::file::as_file_name_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 124 · function

```
file_name_composer_adapter<FormatterT> boost::sinks::file::as_file_name_composer(FormatterT const & fmt,std::locale const & loc=std::locale ())
```

AST · строки 124–128

```
127 Возвращает file_name_composer_adapter< FormatterT >(fmt, loc)
```

<a id="sym-1684723"></a>

## boost::sinks::text_multifile_backend::text_multifile_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 169 · prototype

```
BOOST_LOG_API boost::sinks::text_multifile_backend::text_multifile_backend()
```

Комментарий исходника

```
!
Default constructor. The constructed sink backend has no file name composer and
thus will not write any files. All other parameters are set to their defaults.
```

<a id="sym-1684724"></a>

## boost::sinks::text_multifile_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 179 · prototype

```
boost::sinks::text_multifile_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(text_multifile_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684725"></a>

## boost::sinks::text_multifile_backend::set_file_name_composer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 196 · function

```
void boost::sinks::text_multifile_backend::set_file_name_composer(ComposerT const & composer)
```

Передаёт управление set_file_name_composer_internal с аргументами composer. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает set_file_name_composer_internal(composer)
```

<a id="sym-1684726"></a>

## boost::sinks::text_multifile_backend::set_auto_newline_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 207 · prototype

```
BOOST_LOG_API void boost::sinks::text_multifile_backend::set_auto_newline_mode(auto_newline_mode mode)
```

Комментарий исходника

```
!
Selects whether a trailing newline should be automatically inserted after every log record. See
\c auto_newline_mode description for the possible modes of operation.

\param mode The trailing newline insertion mode.
```

<a id="sym-1684727"></a>

## boost::sinks::text_multifile_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 212 · prototype

```
BOOST_LOG_API void boost::sinks::text_multifile_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method writes the message to the sink
```

<a id="sym-1684728"></a>

## boost::sinks::text_multifile_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 218 · function

```
void boost::sinks::text_multifile_backend::construct(ArgsT const & args)
```

Передаёт управление construct с аргументами args[keywords::auto_newline_mode | insert_if_missing]. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает construct(args[keywords::auto_newline_mode | insert_if_missing])
```

<a id="sym-1684729"></a>

## boost::sinks::text_multifile_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 223 · prototype

```
BOOST_LOG_API void boost::sinks::text_multifile_backend::construct(auto_newline_mode auto_newline)
```

Комментарий исходника

```
! Constructor implementation
```

<a id="sym-1684730"></a>

## boost::sinks::text_multifile_backend::set_file_name_composer_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_multifile_backend.hpp, строка 226 · prototype

```
BOOST_LOG_API void boost::sinks::text_multifile_backend::set_file_name_composer_internal(file_name_composer_type const & composer)
```

Комментарий исходника

```
! The method sets the file name composer
```

<a id="sym-1684731"></a>

## boost::sinks::basic_text_ostream_backend::basic_text_ostream_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 77 · prototype

```
BOOST_LOG_API boost::sinks::basic_text_ostream_backend::basic_text_ostream_backend()
```

Комментарий исходника

```
!
Constructor. No streams attached to the constructed backend, auto flush feature disabled.
```

<a id="sym-1684732"></a>

## boost::sinks::basic_text_ostream_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 89 · prototype

```
boost::sinks::basic_text_ostream_backend::BOOST_LOG_PARAMETRIZED_CONSTRUCTORS_CALL(basic_text_ostream_backend,construct)
```

[Одноимённые определения макроса](macros.md#macro-102)

<a id="sym-1684733"></a>

## boost::sinks::basic_text_ostream_backend::add_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 105 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::add_stream(shared_ptr<stream_type> const & strm)
```

Комментарий исходника

```
!
The method adds a new stream to the sink.

\param strm Pointer to the stream. Must not be NULL.
```

<a id="sym-1684734"></a>

## boost::sinks::basic_text_ostream_backend::remove_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 112 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::remove_stream(shared_ptr<stream_type> const & strm)
```

Комментарий исходника

```
!
The method removes a stream from the sink. If the stream is not attached to the sink,
the method has no effect.

\param strm Pointer to the stream. Must not be NULL.
```

<a id="sym-1684735"></a>

## boost::sinks::basic_text_ostream_backend::auto_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 119 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::auto_flush(bool enable=true)
```

Комментарий исходника

```
!
Sets the flag to automatically flush buffers of all attached streams after each log record.

\param enable The flag indicates whether the automatic buffer flush should be performed.
```

<a id="sym-1684736"></a>

## boost::sinks::basic_text_ostream_backend::set_auto_newline_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 127 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::set_auto_newline_mode(auto_newline_mode mode)
```

Комментарий исходника

```
!
Selects whether a trailing newline should be automatically inserted after every log record. See
\c auto_newline_mode description for the possible modes of operation.

\param mode The trailing newline insertion mode.
```

<a id="sym-1684737"></a>

## boost::sinks::basic_text_ostream_backend::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 132 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::consume(record_view const & rec,string_type const & formatted_message)
```

Комментарий исходника

```
!
The method writes the message to the sink.
```

<a id="sym-1684738"></a>

## boost::sinks::basic_text_ostream_backend::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 137 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::flush()
```

Комментарий исходника

```
!
The method flushes all attached streams.
```

<a id="sym-1684739"></a>

## boost::sinks::basic_text_ostream_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 143 · function

```
void boost::sinks::basic_text_ostream_backend::construct(ArgsT const & args)
```

Передаёт управление construct с аргументами  args[keywords::auto_newline_mode | insert_if_missing], args[keywords::auto_flush | false]. Сам вызов записан как отдельная инструкция.

AST · строки 143–148

```
145 Вызывает construct( args[keywords::auto_newline_mode | insert_if_missing], args[keywords::auto_flush | false])
```

<a id="sym-1684740"></a>

## boost::sinks::basic_text_ostream_backend::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/text_ostream_backend.hpp, строка 150 · prototype

```
BOOST_LOG_API void boost::sinks::basic_text_ostream_backend::construct(auto_newline_mode auto_newline,bool auto_flush)
```

Комментарий исходника

```
! Constructor implementation
```

<a id="sym-1684741"></a>

## boost::sinks::unbounded_fifo_queue::unbounded_fifo_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 71 · function

```
boost::sinks::unbounded_fifo_queue::unbounded_fifo_queue()
```

AST · строки 71–73

```
71 Инициализирует — : m_interruption_requested(false)
72 Пустое тело функции.
```

<a id="sym-1684742"></a>

## boost::sinks::unbounded_fifo_queue::unbounded_fifo_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 76 · function

```
boost::sinks::unbounded_fifo_queue::unbounded_fifo_queue(ArgsT const &)
```

AST · строки 76–78

```
76 Инициализирует — : m_interruption_requested(false)
77 Пустое тело функции.
```

<a id="sym-1684743"></a>

## boost::sinks::unbounded_fifo_queue::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 81 · function

```
void boost::sinks::unbounded_fifo_queue::enqueue(record_view const & rec)
```

AST · строки 81–85

```
83 Вызывает m_queue.push(rec)
84 Вызывает m_event.set_signalled()
```

<a id="sym-1684744"></a>

## boost::sinks::unbounded_fifo_queue::try_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 88 · function

```
bool boost::sinks::unbounded_fifo_queue::try_enqueue(record_view const & rec)
```

AST · строки 88–93

```
91 Вызывает enqueue(rec)
92 Возвращает true
```

<a id="sym-1684745"></a>

## boost::sinks::unbounded_fifo_queue::try_dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 96 · function

```
bool boost::sinks::unbounded_fifo_queue::try_dequeue_ready(record_view & rec)
```

Возвращает результат m_queue.try_pop с аргументами rec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает m_queue.try_pop(rec)
```

<a id="sym-1684746"></a>

## boost::sinks::unbounded_fifo_queue::try_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 102 · function

```
bool boost::sinks::unbounded_fifo_queue::try_dequeue(record_view & rec)
```

Возвращает результат m_queue.try_pop с аргументами rec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает m_queue.try_pop(rec)
```

<a id="sym-1684747"></a>

## boost::sinks::unbounded_fifo_queue::dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 108 · function

```
bool boost::sinks::unbounded_fifo_queue::dequeue_ready(record_view & rec)
```

AST · строки 108–123

```
111 Если (m_queue.try_pop(rec))
112   Возвращает true
115 Цикл с условием — while (true)
117   Вызывает m_event.wait()
118   Если (m_interruption_requested.exchange(false, boost::memory_order_acquire))
119     Возвращает false
120   Если (m_queue.try_pop(rec))
121     Возвращает true
```

<a id="sym-1684748"></a>

## boost::sinks::unbounded_fifo_queue::interrupt_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_fifo_queue.hpp, строка 126 · function

```
void boost::sinks::unbounded_fifo_queue::interrupt_dequeue()
```

AST · строки 126–130

```
128 Вызывает m_interruption_requested.store(true, boost::memory_order_release)
129 Вызывает m_event.set_signalled()
```

<a id="sym-1684749"></a>

## boost::sinks::unbounded_ordering_queue::get_ordering_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 93 · function

```
std::chrono::steady_clock::duration boost::sinks::unbounded_ordering_queue::get_ordering_window() const
```

AST · строки 93–96

```
95 Возвращает m_ordering_window
```

<a id="sym-1684750"></a>

## boost::sinks::unbounded_ordering_queue::get_default_ordering_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 102 · function

```
BOOST_CONSTEXPR std::chrono::steady_clock::duration boost::sinks::unbounded_ordering_queue::get_default_ordering_window()
```

Возвращает результат std::chrono::milliseconds с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–112

```
111 Возвращает std::chrono::milliseconds(30)
```

<a id="sym-1684751"></a>

## boost::sinks::unbounded_ordering_queue::unbounded_ordering_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 117 · function

```
boost::sinks::unbounded_ordering_queue::unbounded_ordering_queue(ArgsT const & args)
```

AST · строки 117–122

```
117 Инициализирует — : m_ordering_window(std::chrono::duration_cast< std::chrono::steady_clock::duration >(args[keywords::ordering_window || &unbounded_ordering_queue::get_default_ordering_window])), m_queue(args[keywords::order]), m_interruption_requested(false)
121 Пустое тело функции.
```

<a id="sym-1684752"></a>

## boost::sinks::unbounded_ordering_queue::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 125 · function

```
void boost::sinks::unbounded_ordering_queue::enqueue(record_view const & rec)
```

AST · строки 125–129

```
127 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
128 Вызывает enqueue_unlocked(rec)
```

<a id="sym-1684753"></a>

## boost::sinks::unbounded_ordering_queue::try_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 132 · function

```
bool boost::sinks::unbounded_ordering_queue::try_enqueue(record_view const & rec)
```

AST · строки 132–142

```
134 Объявляет — std::unique_lock< mutex_type > lock(m_mutex, std::try_to_lock);
135 Если (lock.owns_lock())
137   Вызывает enqueue_unlocked(rec)
138   Возвращает true
140 Иначе
141   Возвращает false
```

<a id="sym-1684754"></a>

## boost::sinks::unbounded_ordering_queue::try_dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 145 · function

```
bool boost::sinks::unbounded_ordering_queue::try_dequeue_ready(record_view & rec)
```

AST · строки 145–162

```
147 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
148 Если (!m_queue.empty())
150   Объявляет — const auto now = std::chrono::steady_clock::now();
151   Объявляет — enqueued_record const& elem = m_queue.top();
152   Если ((now - elem.m_timestamp) >= m_ordering_window)
155     Записывает в rec значение elem.m_record
156     Вызывает m_queue.pop()
157     Возвращает true
161 Возвращает false
```

<a id="sym-1684755"></a>

## boost::sinks::unbounded_ordering_queue::try_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 165 · function

```
bool boost::sinks::unbounded_ordering_queue::try_dequeue(record_view & rec)
```

AST · строки 165–177

```
167 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
168 Если (!m_queue.empty())
170   Объявляет — enqueued_record const& elem = m_queue.top();
171   Записывает в rec значение elem.m_record
172   Вызывает m_queue.pop()
173   Возвращает true
176 Возвращает false
```

<a id="sym-1684756"></a>

## boost::sinks::unbounded_ordering_queue::dequeue_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 180 · function

```
bool boost::sinks::unbounded_ordering_queue::dequeue_ready(record_view & rec)
```

AST · строки 180–212

```
182 Объявляет — std::unique_lock< mutex_type > lock(m_mutex);
183 Цикл с условием — while (!m_interruption_requested)
185   Если (!m_queue.empty())
187     Объявляет — const auto now = std::chrono::steady_clock::now();
188     Объявляет — enqueued_record const& elem = m_queue.top();
189     Объявляет — const auto difference = now - elem.m_timestamp;
190     Если (difference >= m_ordering_window)
193       Записывает в rec значение elem.m_record
194       Вызывает m_queue.pop()
195       Возвращает true
197     Иначе
200       Вызывает m_cond.wait_for(lock, m_ordering_window - difference)
203   Иначе
206     Вызывает m_cond.wait(lock)
209 Записывает в m_interruption_requested значение false
211 Возвращает false
```

<a id="sym-1684757"></a>

## boost::sinks::unbounded_ordering_queue::interrupt_dequeue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 215 · function

```
void boost::sinks::unbounded_ordering_queue::interrupt_dequeue()
```

AST · строки 215–220

```
217 Объявляет — std::lock_guard< mutex_type > lock(m_mutex);
218 Записывает в m_interruption_requested значение true
219 Вызывает m_cond.notify_one()
```

<a id="sym-1684758"></a>

## boost::sinks::unbounded_ordering_queue::enqueue_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unbounded_ordering_queue.hpp, строка 224 · function

```
void boost::sinks::unbounded_ordering_queue::enqueue_unlocked(record_view const & rec)
```

AST · строки 224–230

```
226 Объявляет — const bool was_empty = m_queue.empty();
227 Вызывает m_queue.push(enqueued_record(rec))
228 Если (was_empty)
229   Вызывает m_cond.notify_one()
```

<a id="sym-1684759"></a>

## boost::sinks::unlocked_sink::unlocked_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unlocked_frontend.hpp, строка 89 · function

```
boost::sinks::unlocked_sink::unlocked_sink()
```

AST · строки 89–93

```
89 Инициализирует — : base_type(false), m_pBackend(boost::make_shared< sink_backend_type >())
92 Пустое тело функции.
```

<a id="sym-1684760"></a>

## boost::sinks::unlocked_sink::unlocked_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unlocked_frontend.hpp, строка 101 · function

```
boost::sinks::unlocked_sink::unlocked_sink(shared_ptr<sink_backend_type> const & backend)
```

AST · строки 101–105

```
101 Инициализирует — : base_type(false), m_pBackend(backend)
104 Пустое тело функции.
```

<a id="sym-1684761"></a>

## boost::sinks::unlocked_sink::locked_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unlocked_frontend.hpp, строка 124 · function

```
boost::sinks::unlocked_sink::locked_backend()
```

AST · строки 124–127

```
126 Возвращает m_pBackend
```

<a id="sym-1684762"></a>

## boost::sinks::unlocked_sink::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unlocked_frontend.hpp, строка 132 · function

```
void boost::sinks::unlocked_sink::consume(record_view const & rec)
```

AST · строки 132–136

```
134 Объявляет — boost::log::aux::fake_mutex m;
135 Вызывает base_type::feed_record(rec, m, *m_pBackend)
```

<a id="sym-1684763"></a>

## boost::sinks::unlocked_sink::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sinks/unlocked_frontend.hpp, строка 143 · function

```
void boost::sinks::unlocked_sink::flush()
```

AST · строки 143–147

```
145 Объявляет — boost::log::aux::fake_mutex m;
146 Вызывает base_type::flush_backend(m, *m_pBackend)
```

<a id="sym-1684764"></a>

## boost::sources::basic_logger::basic_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 132 · function

```
boost::sources::basic_logger::basic_logger()
```

AST · строки 132–136

```
132 Инициализирует — : threading_model(), m_pCore(core::get())
135 Пустое тело функции.
```

<a id="sym-1684765"></a>

## boost::sources::basic_logger::basic_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 144 · function

```
boost::sources::basic_logger::basic_logger(basic_logger const & that)
```

AST · строки 144–149

```
144 Инициализирует — : threading_model(static_cast< threading_model const& >(that)), m_pCore(that.m_pCore), m_Attributes(that.m_Attributes)
148 Пустое тело функции.
```

<a id="sym-1684766"></a>

## boost::sources::basic_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 157 · function

```
boost::sources::basic_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<threading_model>::value && boost::is_nothrow_move_constructible<core_ptr>::value && boost::is_nothrow_move_constructible<attribute_set>::value)
```

Границы Ctags · строки 157–164

```
163 Пустое тело функции.
```

<a id="sym-1684767"></a>

## boost::sources::basic_logger::basic_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 170 · function

```
boost::sources::basic_logger::basic_logger(ArgsT const &)
```

AST · строки 170–174

```
170 Инициализирует — : threading_model(), m_pCore(core::get())
173 Пустое тело функции.
```

<a id="sym-1684768"></a>

## boost::sources::basic_logger::core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 180 · function

```
core_ptr const & boost::sources::basic_logger::core() const
```

Границы Ctags · строки 180–180

```
180 Возвращает m_pCore
```

<a id="sym-1684769"></a>

## boost::sources::basic_logger::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 184 · function

```
attribute_set & boost::sources::basic_logger::attributes()
```

Границы Ctags · строки 184–184

```
184 Возвращает m_Attributes
```

<a id="sym-1684770"></a>

## boost::sources::basic_logger::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 188 · function

```
attribute_set const & boost::sources::basic_logger::attributes() const
```

Границы Ctags · строки 188–188

```
188 Возвращает m_Attributes
```

<a id="sym-1684771"></a>

## boost::sources::basic_logger::get_threading_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 192 · function

```
threading_model & boost::sources::basic_logger::get_threading_model()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 192–192

```
192 Возвращает *this
```

<a id="sym-1684772"></a>

## boost::sources::basic_logger::get_threading_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 196 · function

```
threading_model const & boost::sources::basic_logger::get_threading_model() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 196–196

```
196 Возвращает *this
```

<a id="sym-1684773"></a>

## boost::sources::basic_logger::final_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 200 · function

```
final_type * boost::sources::basic_logger::final_this()
```

Границы Ctags · строки 200–204

```
202 Вызывает BOOST_LOG_ASSUME(this != NULL)
203 Возвращает static_cast< final_type* >(this)
```

<a id="sym-1684774"></a>

## boost::sources::basic_logger::final_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 208 · function

```
final_type const * boost::sources::basic_logger::final_this() const
```

AST · строки 208–212

```
210 Вызывает BOOST_LOG_ASSUME(this != NULL)
211 Возвращает static_cast< final_type const* >(this)
```

<a id="sym-1684775"></a>

## boost::sources::basic_logger::swap_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 217 · function

```
void boost::sources::basic_logger::swap_unlocked(basic_logger & that)
```

AST · строки 217–221

```
219 Вызывает get_threading_model().swap(that.get_threading_model())
220 Вызывает m_Attributes.swap(that.m_Attributes)
```

<a id="sym-1684776"></a>

## boost::sources::basic_logger::add_attribute_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 226 · function

```
std::pair<attribute_set::iterator,bool> boost::sources::basic_logger::add_attribute_unlocked(attribute_name const & name,attribute const & attr)
```

Возвращает результат m_Attributes.insert с аргументами name, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает m_Attributes.insert(name, attr)
```

<a id="sym-1684777"></a>

## boost::sources::basic_logger::remove_attribute_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 234 · function

```
void boost::sources::basic_logger::remove_attribute_unlocked(attribute_set::iterator it)
```

Передаёт управление m_Attributes.erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает m_Attributes.erase(it)
```

<a id="sym-1684778"></a>

## boost::sources::basic_logger::remove_all_attributes_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 242 · function

```
void boost::sources::basic_logger::remove_all_attributes_unlocked()
```

Передаёт управление m_Attributes.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает m_Attributes.clear()
```

<a id="sym-1684779"></a>

## boost::sources::basic_logger::open_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 250 · function

```
record boost::sources::basic_logger::open_record_unlocked()
```

Возвращает результат m_pCore->open_record с аргументами m_Attributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает m_pCore->open_record(m_Attributes)
```

<a id="sym-1684780"></a>

## boost::sources::basic_logger::open_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 258 · function

```
record boost::sources::basic_logger::open_record_unlocked(ArgsT const &)
```

Возвращает результат m_pCore->open_record с аргументами m_Attributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает m_pCore->open_record(m_Attributes)
```

<a id="sym-1684781"></a>

## boost::sources::basic_logger::push_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 266 · function

```
void boost::sources::basic_logger::push_record_unlocked(BOOST_RV_REF (record)rec)
```

AST · строки 266–269

```
268 Вызывает m_pCore->push_record(boost::move(rec))
```

<a id="sym-1684782"></a>

## boost::sources::basic_logger::get_attributes_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 274 · function

```
attribute_set boost::sources::basic_logger::get_attributes_unlocked() const
```

AST · строки 274–277

```
276 Возвращает m_Attributes
```

<a id="sym-1684783"></a>

## boost::sources::basic_logger::set_attributes_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 282 · function

```
void boost::sources::basic_logger::set_attributes_unlocked(attribute_set const & attrs)
```

Выполняет присваивание m_Attributes из attrs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в m_Attributes значение attrs
```

<a id="sym-1684784"></a>

## boost::sources::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 295 · function

```
void boost::sources::swap(basic_logger<CharT,FinalT,ThreadingModelT> & left,basic_logger<CharT,FinalT,ThreadingModelT> & right)
```

Границы Ctags · строки 295–300

```
299 Вызывает static_cast< FinalT& >(left).swap(static_cast< FinalT& >(right))
```

<a id="sym-1684785"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 345 · function

```
boost::sources::basic_composite_logger::basic_composite_logger()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1684786"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 349 · function

```
boost::sources::basic_composite_logger::basic_composite_logger(basic_composite_logger const & that)
```

AST · строки 349–356

```
349 Инициализирует — : base_type (( boost::log::aux::shared_lock_guard< const threading_model >(that.get_threading_model()), static_cast< base_type const& >(that) ))
355 Пустое тело функции.
```

<a id="sym-1684787"></a>

## boost::sources::basic_composite_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 360 · function

```
boost::sources::basic_composite_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<base_type>::value)
```

AST · строки 360–363

```
360 Инициализирует — : base_type(boost::move(static_cast< base_type& >(that)))
362 Пустое тело функции.
```

<a id="sym-1684788"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 368 · function

```
boost::sources::basic_composite_logger::basic_composite_logger(ArgsT const & args)
```

AST · строки 368–370

```
368 Инициализирует — : base_type(args)
369 Пустое тело функции.
```

<a id="sym-1684789"></a>

## boost::sources::basic_composite_logger::add_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 382 · function

```
std::pair<attribute_set::iterator,bool> boost::sources::basic_composite_logger::add_attribute(attribute_name const & name,attribute const & attr)
```

AST · строки 382–386

```
384 Объявляет — typename base_type::add_attribute_lock lock(base_type::get_threading_model());
385 Возвращает base_type::add_attribute_unlocked(name, attr)
```

<a id="sym-1684790"></a>

## boost::sources::basic_composite_logger::remove_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 395 · function

```
void boost::sources::basic_composite_logger::remove_attribute(attribute_set::iterator it)
```

AST · строки 395–399

```
397 Объявляет — typename base_type::remove_attribute_lock lock(base_type::get_threading_model());
398 Вызывает base_type::remove_attribute_unlocked(it)
```

<a id="sym-1684791"></a>

## boost::sources::basic_composite_logger::remove_all_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 404 · function

```
void boost::sources::basic_composite_logger::remove_all_attributes()
```

AST · строки 404–408

```
406 Объявляет — typename base_type::remove_all_attributes_lock lock(base_type::get_threading_model());
407 Вызывает base_type::remove_all_attributes_unlocked()
```

<a id="sym-1684792"></a>

## boost::sources::basic_composite_logger::get_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 415 · function

```
attribute_set boost::sources::basic_composite_logger::get_attributes() const
```

AST · строки 415–419

```
417 Объявляет — typename base_type::get_attributes_lock lock(base_type::get_threading_model());
418 Возвращает base_type::get_attributes_unlocked()
```

<a id="sym-1684793"></a>

## boost::sources::basic_composite_logger::set_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 428 · function

```
void boost::sources::basic_composite_logger::set_attributes(attribute_set const & attrs)
```

AST · строки 428–432

```
430 Объявляет — typename base_type::set_attributes_lock lock(base_type::get_threading_model());
431 Вызывает base_type::set_attributes_unlocked(attrs)
```

<a id="sym-1684794"></a>

## boost::sources::basic_composite_logger::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 439 · function

```
record boost::sources::basic_composite_logger::open_record()
```

AST · строки 439–449

```
442 Если (this->core()->get_logging_enabled())
444   Объявляет — typename base_type::open_record_lock lock(base_type::get_threading_model());
445   Возвращает base_type::open_record_unlocked(boost::log::aux::empty_arg_list())
447 Иначе
448   Возвращает record()
```

<a id="sym-1684795"></a>

## boost::sources::basic_composite_logger::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 457 · function

```
record boost::sources::basic_composite_logger::open_record(ArgsT const & args)
```

AST · строки 457–467

```
460 Если (this->core()->get_logging_enabled())
462   Объявляет — typename base_type::open_record_lock lock(base_type::get_threading_model());
463   Возвращает base_type::open_record_unlocked(args)
465 Иначе
466   Возвращает record()
```

<a id="sym-1684796"></a>

## boost::sources::basic_composite_logger::push_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 473 · function

```
void boost::sources::basic_composite_logger::push_record(BOOST_RV_REF (record)rec)
```

AST · строки 473–477

```
475 Объявляет — typename base_type::push_record_lock lock(base_type::get_threading_model());
476 Вызывает base_type::push_record_unlocked(boost::move(rec))
```

<a id="sym-1684797"></a>

## boost::sources::basic_composite_logger::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 481 · function

```
void boost::sources::basic_composite_logger::swap(basic_composite_logger & that)
```

AST · строки 481–485

```
483 Объявляет — swap_lock lock(base_type::get_threading_model(), that.get_threading_model());
484 Вызывает base_type::swap_unlocked(static_cast< base_type& >(that))
```

<a id="sym-1684798"></a>

## boost::sources::basic_composite_logger::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 491 · function

```
FinalT & boost::sources::basic_composite_logger::assign(FinalT const & that)
```

Границы Ctags · строки 491–502

```
493 Вызывает BOOST_LOG_ASSUME(this != NULL)
494 Если (static_cast< FinalT* >(this) != boost::addressof(that))
497   Объявляет — FinalT tmp(that);
498   Объявляет — boost::log::aux::exclusive_lock_guard< threading_model > lock(base_type::get_threading_model());
499   Вызывает base_type::swap_unlocked(tmp)
501 Возвращает static_cast< FinalT& >(*this)
```

<a id="sym-1684799"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 529 · function

```
boost::sources::basic_composite_logger::basic_composite_logger()
```

AST · строки 529–529

```
529 Пустое тело функции.
```

<a id="sym-1684800"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 530 · function

```
boost::sources::basic_composite_logger::basic_composite_logger(basic_composite_logger const & that)
```

AST · строки 530–533

```
530 Инициализирует — : base_type(static_cast< base_type const& >(that))
532 Пустое тело функции.
```

<a id="sym-1684801"></a>

## boost::sources::basic_composite_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 534 · function

```
boost::sources::basic_composite_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<base_type>::value)
```

AST · строки 534–537

```
534 Инициализирует — : base_type(boost::move(static_cast< base_type& >(that)))
536 Пустое тело функции.
```

<a id="sym-1684802"></a>

## boost::sources::basic_composite_logger::basic_composite_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 539 · function

```
boost::sources::basic_composite_logger::basic_composite_logger(ArgsT const & args)
```

AST · строки 539–541

```
539 Инициализирует — : base_type(args)
540 Пустое тело функции.
```

<a id="sym-1684803"></a>

## boost::sources::basic_composite_logger::add_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 543 · function

```
std::pair<attribute_set::iterator,bool> boost::sources::basic_composite_logger::add_attribute(attribute_name const & name,attribute const & attr)
```

Возвращает результат base_type::add_attribute_unlocked с аргументами name, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает base_type::add_attribute_unlocked(name, attr)
```

<a id="sym-1684804"></a>

## boost::sources::basic_composite_logger::remove_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 547 · function

```
void boost::sources::basic_composite_logger::remove_attribute(attribute_set::iterator it)
```

Передаёт управление base_type::remove_attribute_unlocked с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает base_type::remove_attribute_unlocked(it)
```

<a id="sym-1684805"></a>

## boost::sources::basic_composite_logger::remove_all_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 551 · function

```
void boost::sources::basic_composite_logger::remove_all_attributes()
```

Передаёт управление base_type::remove_all_attributes_unlocked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает base_type::remove_all_attributes_unlocked()
```

<a id="sym-1684806"></a>

## boost::sources::basic_composite_logger::get_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 555 · function

```
attribute_set boost::sources::basic_composite_logger::get_attributes() const
```

Возвращает результат base_type::get_attributes_unlocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает base_type::get_attributes_unlocked()
```

<a id="sym-1684807"></a>

## boost::sources::basic_composite_logger::set_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 559 · function

```
void boost::sources::basic_composite_logger::set_attributes(attribute_set const & attrs)
```

Передаёт управление base_type::set_attributes_unlocked с аргументами attrs. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает base_type::set_attributes_unlocked(attrs)
```

<a id="sym-1684808"></a>

## boost::sources::basic_composite_logger::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 563 · function

```
record boost::sources::basic_composite_logger::open_record()
```

AST · строки 563–570

```
566 Если (this->core()->get_logging_enabled())
567   Возвращает base_type::open_record_unlocked(boost::log::aux::empty_arg_list())
568 Иначе
569   Возвращает record()
```

<a id="sym-1684809"></a>

## boost::sources::basic_composite_logger::open_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 572 · function

```
record boost::sources::basic_composite_logger::open_record(ArgsT const & args)
```

AST · строки 572–579

```
575 Если (this->core()->get_logging_enabled())
576   Возвращает base_type::open_record_unlocked(args)
577 Иначе
578   Возвращает record()
```

<a id="sym-1684810"></a>

## boost::sources::basic_composite_logger::push_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 580 · function

```
void boost::sources::basic_composite_logger::push_record(BOOST_RV_REF (record)rec)
```

AST · строки 580–583

```
582 Вызывает base_type::push_record_unlocked(boost::move(rec))
```

<a id="sym-1684811"></a>

## boost::sources::basic_composite_logger::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 584 · function

```
void boost::sources::basic_composite_logger::swap(basic_composite_logger & that)
```

AST · строки 584–587

```
586 Вызывает base_type::swap_unlocked(static_cast< base_type& >(that))
```

<a id="sym-1684812"></a>

## boost::sources::basic_composite_logger::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/basic_logger.hpp, строка 590 · function

```
FinalT & boost::sources::basic_composite_logger::assign(FinalT that)
```

Границы Ctags · строки 590–594

```
592 Вызывает base_type::swap_unlocked(that)
593 Возвращает static_cast< FinalT& >(*this)
```

<a id="sym-1684813"></a>

## boost::sources::basic_channel_logger::make_default_channel_name::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 91 · function

```
result_type boost::sources::basic_channel_logger::make_default_channel_name::operator () () const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает result_type()
```

<a id="sym-1684814"></a>

## boost::sources::basic_channel_logger::basic_channel_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 102 · function

```
boost::sources::basic_channel_logger::basic_channel_logger()
```

AST · строки 102–105

```
102 Инициализирует — : base_type(), m_ChannelAttr(channel_type())
104 Вызывает base_type::add_attribute_unlocked(boost::log::aux::default_attribute_names::channel(), m_ChannelAttr)
```

<a id="sym-1684815"></a>

## boost::sources::basic_channel_logger::basic_channel_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 109 · function

```
boost::sources::basic_channel_logger::basic_channel_logger(basic_channel_logger const & that)
```

AST · строки 109–115

```
109 Инициализирует — : base_type(static_cast< base_type const& >(that)), m_ChannelAttr(that.m_ChannelAttr.get())
114 Записывает в base_type::attributes()[boost::log::aux::default_attribute_names::channel()] значение m_ChannelAttr
```

<a id="sym-1684816"></a>

## boost::sources::basic_channel_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 119 · function

```
boost::sources::basic_channel_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<base_type>::value && boost::is_nothrow_move_constructible<channel_attribute>::value)
```

AST · строки 119–123

```
119 Инициализирует — : base_type(boost::move(static_cast< base_type& >(that))), m_ChannelAttr(boost::move(that.m_ChannelAttr))
122 Пустое тело функции.
```

<a id="sym-1684817"></a>

## boost::sources::basic_channel_logger::basic_channel_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 131 · function

```
boost::sources::basic_channel_logger::basic_channel_logger(ArgsT const & args)
```

AST · строки 131–136

```
131 Инициализирует — : base_type(args), m_ChannelAttr(args[keywords::channel || make_default_channel_name()])
135 Вызывает base_type::add_attribute_unlocked(boost::log::aux::default_attribute_names::channel(), m_ChannelAttr)
```

<a id="sym-1684818"></a>

## boost::sources::basic_channel_logger::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 143 · function

```
channel_type boost::sources::basic_channel_logger::channel() const
```

AST с фрагментами · строки 143–147

```
145 Фрагмент с неоднозначным синтаксисом — BOOST_LOG_EXPR_IF_MT(boost::log::aux::shared_lock_guard< const threading_model > lock(this->get_threading_model());)
146 Возвращает m_ChannelAttr.get()
```

<a id="sym-1684819"></a>

## boost::sources::basic_channel_logger::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 154 · function

```
void boost::sources::basic_channel_logger::channel(channel_type const & ch)
```

AST с фрагментами · строки 154–158

```
156 Вызывает BOOST_LOG_EXPR_IF_MT(boost::log::aux::exclusive_lock_guard< threading_model > lock(this->get_threading_model());)
157 Вызывает m_ChannelAttr.set(ch)
```

<a id="sym-1684820"></a>

## boost::sources::basic_channel_logger::get_channel_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 164 · function

```
channel_attribute const & boost::sources::basic_channel_logger::get_channel_attribute() const
```

Границы Ctags · строки 164–164

```
164 Возвращает m_ChannelAttr
```

<a id="sym-1684821"></a>

## boost::sources::basic_channel_logger::open_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 170 · function

```
record boost::sources::basic_channel_logger::open_record_unlocked(ArgsT const & args)
```

AST · строки 170–173

```
172 Возвращает open_record_with_channel_unlocked(args, args[keywords::channel | parameter::void_()])
```

<a id="sym-1684822"></a>

## boost::sources::basic_channel_logger::swap_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 178 · function

```
void boost::sources::basic_channel_logger::swap_unlocked(basic_channel_logger & that)
```

AST · строки 178–182

```
180 Вызывает base_type::swap_unlocked(static_cast< base_type& >(that))
181 Вызывает m_ChannelAttr.swap(that.m_ChannelAttr)
```

<a id="sym-1684823"></a>

## boost::sources::basic_channel_logger::open_record_with_channel_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 187 · function

```
record boost::sources::basic_channel_logger::open_record_with_channel_unlocked(ArgsT const & args,T const & ch)
```

AST · строки 187–191

```
189 Вызывает m_ChannelAttr.set(ch)
190 Возвращает base_type::open_record_unlocked(args)
```

<a id="sym-1684824"></a>

## boost::sources::basic_channel_logger::open_record_with_channel_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_feature.hpp, строка 194 · function

```
record boost::sources::basic_channel_logger::open_record_with_channel_unlocked(ArgsT const & args,parameter::void_)
```

Возвращает результат base_type::open_record_unlocked с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает base_type::open_record_unlocked(args)
```

<a id="sym-1684825"></a>

## boost::sources::channel_logger::channel_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_logger.hpp, строка 58 · function

```
channel_logger boost::sources::channel_logger::channel_logger(ChannelT const & channel)
```

AST · строки 58–60

```
58 Инициализирует — : base_type(keywords::channel = channel)
59 Пустое тело функции.
```

<a id="sym-1684826"></a>

## boost::sources::channel_logger_mt::channel_logger_mt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_logger.hpp, строка 80 · function

```
channel_logger_mt boost::sources::channel_logger_mt::channel_logger_mt(ChannelT const & channel)
```

AST · строки 80–82

```
80 Инициализирует — : base_type(keywords::channel = channel)
81 Пустое тело функции.
```

<a id="sym-1684827"></a>

## boost::sources::wchannel_logger::wchannel_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_logger.hpp, строка 106 · function

```
wchannel_logger boost::sources::wchannel_logger::wchannel_logger(ChannelT const & channel)
```

AST · строки 106–108

```
106 Инициализирует — : base_type(keywords::channel = channel)
107 Пустое тело функции.
```

<a id="sym-1684828"></a>

## boost::sources::wchannel_logger_mt::wchannel_logger_mt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/channel_logger.hpp, строка 128 · function

```
wchannel_logger_mt boost::sources::wchannel_logger_mt::wchannel_logger_mt(ChannelT const & channel)
```

AST · строки 128–130

```
128 Инициализирует — : base_type(keywords::channel = channel)
129 Пустое тело функции.
```

<a id="sym-1684829"></a>

## boost::sources::basic_exception_handler_logger::basic_exception_handler_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 92 · function

```
boost::sources::basic_exception_handler_logger::basic_exception_handler_logger()
```

AST · строки 92–94

```
92 Инициализирует — : base_type()
93 Пустое тело функции.
```

<a id="sym-1684830"></a>

## boost::sources::basic_exception_handler_logger::basic_exception_handler_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 98 · function

```
boost::sources::basic_exception_handler_logger::basic_exception_handler_logger(basic_exception_handler_logger const & that)
```

AST · строки 98–102

```
98 Инициализирует — : base_type(static_cast< base_type const& >(that)), m_ExceptionHandler(that.m_ExceptionHandler)
101 Пустое тело функции.
```

<a id="sym-1684831"></a>

## boost::sources::basic_exception_handler_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 106 · function

```
boost::sources::basic_exception_handler_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<base_type>::value && boost::is_nothrow_move_constructible<exception_handler_type>::value)
```

AST · строки 106–110

```
106 Инициализирует — : base_type(boost::move(static_cast< base_type& >(that))), m_ExceptionHandler(boost::move(that.m_ExceptionHandler))
109 Пустое тело функции.
```

<a id="sym-1684832"></a>

## boost::sources::basic_exception_handler_logger::basic_exception_handler_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 115 · function

```
boost::sources::basic_exception_handler_logger::basic_exception_handler_logger(ArgsT const & args)
```

AST · строки 115–118

```
115 Инициализирует — : base_type(args)
117 Пустое тело функции.
```

<a id="sym-1684833"></a>

## boost::sources::basic_exception_handler_logger::set_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 136 · function

```
void boost::sources::basic_exception_handler_logger::set_exception_handler(HandlerT const & handler)
```

AST · строки 136–142

```
138 Ветка препроцессора — #ifndef BOOST_LOG_NO_THREADS
139   Объявляет — boost::log::aux::exclusive_lock_guard< threading_model > lock(this->get_threading_model());
141 Записывает в m_ExceptionHandler значение handler
```

<a id="sym-1684834"></a>

## boost::sources::basic_exception_handler_logger::open_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 149 · function

```
record boost::sources::basic_exception_handler_logger::open_record_unlocked(ArgsT const & args)
```

AST · строки 149–160

```
151 Защищённый блок — try
153   Возвращает base_type::open_record_unlocked(args)
155   Обработчик исключения — catch (...)
157     Вызывает handle_exception()
158     Возвращает record()
```

<a id="sym-1684835"></a>

## boost::sources::basic_exception_handler_logger::push_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 165 · function

```
void boost::sources::basic_exception_handler_logger::push_record_unlocked(BOOST_RV_REF (record)rec)
```

AST · строки 165–175

```
167 Защищённый блок — try
169   Вызывает base_type::push_record_unlocked(boost::move(rec))
171   Обработчик исключения — catch (...)
173     Вызывает handle_exception()
```

<a id="sym-1684836"></a>

## boost::sources::basic_exception_handler_logger::swap_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 180 · function

```
void boost::sources::basic_exception_handler_logger::swap_unlocked(basic_exception_handler_logger & that)
```

AST · строки 180–184

```
182 Вызывает base_type::swap_unlocked(static_cast< base_type& >(that))
183 Вызывает m_ExceptionHandler.swap(that.m_ExceptionHandler)
```

<a id="sym-1684837"></a>

## boost::sources::basic_exception_handler_logger::handle_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/exception_handler_feature.hpp, строка 189 · function

```
void boost::sources::basic_exception_handler_logger::handle_exception()
```

AST · строки 189–210

```
191 Ветка препроцессора — #ifndef BOOST_LOG_NO_THREADS
199   Операция — typedef typename boost::conditional< is_same< no_lock< threading_model >, typename final_type::push_record_lock >::value, boost::log::aux::shared_lock_guard< threading_model >, no_lock< threading_model > >::type lock_type;
204   Объявляет — lock_type lock(base_type::get_threading_model());
207 Если (m_ExceptionHandler.empty())
208   Выбрасывает исключение — throw;
209 Вызывает m_ExceptionHandler()
```

<a id="sym-1684838"></a>

## boost::sources::aux::logger_holder_base::logger_holder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 49 · function

```
boost::sources::aux::logger_holder_base::logger_holder_base(const char * file,unsigned int line,typeindex::type_index logger_type)
```

AST · строки 49–54

```
49 Инициализирует — : m_RegistrationFile(file), m_RegistrationLine(line), m_LoggerType(logger_type)
53 Пустое тело функции.
```

<a id="sym-1684839"></a>

## boost::sources::aux::logger_holder::logger_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 65 · function

```
boost::sources::aux::logger_holder::logger_holder(const char * file,unsigned int line,LoggerT const & logger)
```

AST · строки 65–69

```
65 Инициализирует — : logger_holder_base(file, line, typeindex::type_id< LoggerT >()), m_Logger(logger)
68 Пустое тело функции.
```

<a id="sym-1684840"></a>

## boost::sources::aux::logger_holder::logger_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 72 · function

```
boost::sources::aux::logger_holder::logger_holder(const char * file,unsigned int line,LoggerT && logger)
```

AST · строки 72–76

```
72 Инициализирует — : logger_holder_base(file, line, typeindex::type_id< LoggerT >()), m_Logger(static_cast< LoggerT&& >(logger))
75 Пустое тело функции.
```

<a id="sym-1684841"></a>

## boost::sources::aux::global_storage::get_or_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 86 · prototype

```
BOOST_LOG_API shared_ptr<logger_holder_base> boost::sources::aux::global_storage::get_or_init(typeindex::type_index key,initializer_t initializer)
```

Комментарий исходника

```
! Finds or creates the logger and returns its holder
```

<a id="sym-1684842"></a>

## boost::sources::aux::throw_odr_violation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 95 · prototype

```
BOOST_LOG_API BOOST_LOG_NORETURN void boost::sources::aux::throw_odr_violation(typeindex::type_index tag_type,typeindex::type_index logger_type,logger_holder_base const & registered)
```

Комментарий исходника

```
! Throws the \c odr_violation exception
```

<a id="sym-1684843"></a>

## boost::sources::aux::logger_singleton::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 117 · function

```
logger_type & boost::sources::aux::logger_singleton::get()
```

Границы Ctags · строки 117–120

```
119 Возвращает base_type::get()->m_Logger
```

<a id="sym-1684844"></a>

## boost::sources::aux::logger_singleton::init_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 123 · function

```
void boost::sources::aux::logger_singleton::init_instance()
```

AST · строки 123–145

```
125 Объявляет — shared_ptr< logger_holder< logger_type > >& instance = base_type::get_instance();
126 Объявляет — const typeindex::type_index tag_type_index = typeindex::type_id< TagT >();
127 Объявляет — shared_ptr< logger_holder_base > holder = global_storage::get_or_init(tag_type_index, &logger_singleton::construct_logger);
128 Объявляет — const typeindex::type_index logger_type_index = typeindex::type_id< logger_type >();
129 Если (holder->m_LoggerType == logger_type_index)
134   Записывает в instance значение boost::static_pointer_cast< logger_holder< logger_type > >(holder)
136 Иначе
143   Вызывает boost::log::sources::aux::throw_odr_violation(tag_type_index, logger_type_index, *holder)
```

<a id="sym-1684845"></a>

## boost::sources::aux::logger_singleton::construct_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/global_logger_storage.hpp, строка 149 · function

```
shared_ptr<logger_holder_base> boost::sources::aux::logger_singleton::construct_logger()
```

AST · строки 149–155

```
151 Возвращает boost::make_shared< logger_holder< logger_type > >( TagT::registration_file(), static_cast< unsigned int >(TagT::registration_line), TagT::construct_logger())
```

<a id="sym-1684846"></a>

## boost::basic_record_ostream::basic_record_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 111 · function

```
boost::basic_record_ostream::basic_record_ostream()
```

Границы Ctags · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1684847"></a>

## boost::basic_record_ostream::basic_record_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 120 · function

```
boost::basic_record_ostream::basic_record_ostream(record & rec)
```

AST · строки 120–125

```
122 Вызывает BOOST_ASSERT_MSG(!!rec, "Boost.Log: basic_record_ostream should only be attached to a valid record")
123 Записывает в m_record значение &rec
124 Вызывает init_stream()
```

<a id="sym-1684848"></a>

## boost::basic_record_ostream::~basic_record_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 130 · function

```
boost::basic_record_ostream::~basic_record_ostream()
```

Передаёт управление detach_from_record без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает detach_from_record()
```

<a id="sym-1684849"></a>

## boost::basic_record_ostream::get_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 159 · function

```
record & boost::basic_record_ostream::get_record()
```

Границы Ctags · строки 159–164

```
161 Вызывает BOOST_ASSERT(m_record != NULL)
162 Вызывает this->flush()
163 Возвращает *m_record
```

<a id="sym-1684850"></a>

## boost::basic_record_ostream::get_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 171 · function

```
record const & boost::basic_record_ostream::get_record() const
```

Границы Ctags · строки 171–176

```
173 Вызывает BOOST_ASSERT(m_record != NULL)
174 Вызывает const_cast< this_type* >(this)->flush()
175 Возвращает *m_record
```

<a id="sym-1684851"></a>

## boost::basic_record_ostream::attach_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 184 · function

```
void boost::basic_record_ostream::attach_record(record & rec)
```

AST · строки 184–190

```
186 Вызывает BOOST_ASSERT_MSG(!!rec, "Boost.Log: basic_record_ostream should only be attached to a valid record")
187 Вызывает detach_from_record()
188 Записывает в m_record значение &rec
189 Вызывает init_stream()
```

<a id="sym-1684852"></a>

## boost::basic_record_ostream::detach_from_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 193 · prototype

```
BOOST_LOG_API void boost::basic_record_ostream::detach_from_record()
```

Комментарий исходника

```
! The function resets the stream into a detached (default initialized) state
```

<a id="sym-1684853"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 195 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(typename base_type::ios_base_manip manip)
```

Границы Ctags · строки 195–199

```
197 Операция — static_cast< base_type& >(*this) << manip
198 Возвращает *this
```

<a id="sym-1684854"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 200 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(typename base_type::basic_ios_manip manip)
```

Границы Ctags · строки 200–204

```
202 Операция — static_cast< base_type& >(*this) << manip
203 Возвращает *this
```

<a id="sym-1684855"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 205 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(typename base_type::stream_manip manip)
```

Границы Ctags · строки 205–209

```
207 Операция — static_cast< base_type& >(*this) << manip
208 Возвращает *this
```

<a id="sym-1684856"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 211 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(char c)
```

Границы Ctags · строки 211–215

```
213 Операция — static_cast< base_type& >(*this) << c
214 Возвращает *this
```

<a id="sym-1684857"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 216 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(const char * p)
```

Границы Ctags · строки 216–220

```
218 Операция — static_cast< base_type& >(*this) << p
219 Возвращает *this
```

<a id="sym-1684858"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 225 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(wchar_t c)
```

Границы Ctags · строки 225–229

```
227 Операция — static_cast< base_type& >(*this) << c
228 Возвращает *this
```

<a id="sym-1684859"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 230 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(const wchar_t * p)
```

Границы Ctags · строки 230–234

```
232 Операция — static_cast< base_type& >(*this) << p
233 Возвращает *this
```

<a id="sym-1684860"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 238 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(char16_t c)
```

Границы Ctags · строки 238–242

```
240 Операция — static_cast< base_type& >(*this) << c
241 Возвращает *this
```

<a id="sym-1684861"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 243 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(const char16_t * p)
```

Границы Ctags · строки 243–247

```
245 Операция — static_cast< base_type& >(*this) << p
246 Возвращает *this
```

<a id="sym-1684862"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 250 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(char32_t c)
```

Границы Ctags · строки 250–254

```
252 Операция — static_cast< base_type& >(*this) << c
253 Возвращает *this
```

<a id="sym-1684863"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 255 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(const char32_t * p)
```

Границы Ctags · строки 255–259

```
257 Операция — static_cast< base_type& >(*this) << p
258 Возвращает *this
```

<a id="sym-1684864"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 263 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(bool value)
```

Границы Ctags · строки 263–267

```
265 Операция — static_cast< base_type& >(*this) << value
266 Возвращает *this
```

<a id="sym-1684865"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 268 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(signed char value)
```

Границы Ctags · строки 268–272

```
270 Операция — static_cast< base_type& >(*this) << value
271 Возвращает *this
```

<a id="sym-1684866"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 273 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(unsigned char value)
```

Границы Ctags · строки 273–277

```
275 Операция — static_cast< base_type& >(*this) << value
276 Возвращает *this
```

<a id="sym-1684867"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 278 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(short value)
```

Границы Ctags · строки 278–282

```
280 Операция — static_cast< base_type& >(*this) << value
281 Возвращает *this
```

<a id="sym-1684868"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 283 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(unsigned short value)
```

Границы Ctags · строки 283–287

```
285 Операция — static_cast< base_type& >(*this) << value
286 Возвращает *this
```

<a id="sym-1684869"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 288 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(int value)
```

Границы Ctags · строки 288–292

```
290 Операция — static_cast< base_type& >(*this) << value
291 Возвращает *this
```

<a id="sym-1684870"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 293 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(unsigned int value)
```

Границы Ctags · строки 293–297

```
295 Операция — static_cast< base_type& >(*this) << value
296 Возвращает *this
```

<a id="sym-1684871"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 298 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(long value)
```

Границы Ctags · строки 298–302

```
300 Операция — static_cast< base_type& >(*this) << value
301 Возвращает *this
```

<a id="sym-1684872"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 303 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(unsigned long value)
```

Границы Ctags · строки 303–307

```
305 Операция — static_cast< base_type& >(*this) << value
306 Возвращает *this
```

<a id="sym-1684873"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 309 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(long long value)
```

Границы Ctags · строки 309–313

```
311 Операция — static_cast< base_type& >(*this) << value
312 Возвращает *this
```

<a id="sym-1684874"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 314 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(unsigned long long value)
```

Границы Ctags · строки 314–318

```
316 Операция — static_cast< base_type& >(*this) << value
317 Возвращает *this
```

<a id="sym-1684875"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 321 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(float value)
```

Границы Ctags · строки 321–325

```
323 Операция — static_cast< base_type& >(*this) << value
324 Возвращает *this
```

<a id="sym-1684876"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 326 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(double value)
```

Границы Ctags · строки 326–330

```
328 Операция — static_cast< base_type& >(*this) << value
329 Возвращает *this
```

<a id="sym-1684877"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 331 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(long double value)
```

Границы Ctags · строки 331–335

```
333 Операция — static_cast< base_type& >(*this) << value
334 Возвращает *this
```

<a id="sym-1684878"></a>

## boost::basic_record_ostream::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 337 · function

```
basic_record_ostream & boost::basic_record_ostream::operator <<(std::basic_streambuf<char_type,traits_type> * buf)
```

Границы Ctags · строки 337–341

```
339 Операция — static_cast< base_type& >(*this) << buf
340 Возвращает *this
```

<a id="sym-1684879"></a>

## boost::basic_record_ostream::init_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 345 · prototype

```
BOOST_LOG_API void boost::basic_record_ostream::init_stream()
```

Комментарий исходника

```
! The function initializes the stream and the stream buffer
```

<a id="sym-1684880"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 371 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,true,StreamT &>::type boost::operator <<(StreamT & strm,T value)
```

AST · строки 371–376

```
373 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
374 Операция — static_cast< formatting_ostream_type& >(strm) << value
375 Возвращает strm
```

<a id="sym-1684881"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 380 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT & strm,T const & value)
```

AST · строки 380–385

```
382 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
383 Операция — static_cast< formatting_ostream_type& >(strm) << value
384 Возвращает strm
```

<a id="sym-1684882"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 389 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT & strm,T & value)
```

AST · строки 389–394

```
391 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
392 Операция — static_cast< formatting_ostream_type& >(strm) << value
393 Возвращает strm
```

<a id="sym-1684883"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 400 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,true,StreamT &>::type boost::operator <<(StreamT && strm,T value)
```

AST · строки 400–405

```
402 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
403 Операция — static_cast< formatting_ostream_type& >(strm) << value
404 Возвращает strm
```

<a id="sym-1684884"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 409 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT && strm,T const & value)
```

AST · строки 409–414

```
411 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
412 Операция — static_cast< formatting_ostream_type& >(strm) << value
413 Возвращает strm
```

<a id="sym-1684885"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 418 · function

```
boost::log::aux::enable_record_ostream_generic_operator<StreamT,T,false,StreamT &>::type boost::operator <<(StreamT && strm,T & value)
```

AST · строки 418–423

```
420 Операция — typedef basic_formatting_ostream< typename StreamT::char_type > formatting_ostream_type;
421 Операция — static_cast< formatting_ostream_type& >(strm) << value
422 Возвращает strm
```

<a id="sym-1684886"></a>

## boost::aux::stream_provider::stream_compound::stream_compound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 445 · function

```
boost::aux::stream_provider::stream_compound::stream_compound(record & rec)
```

AST · строки 445–445

```
445 Инициализирует — : next(NULL), stream(rec)
445 Пустое тело функции.
```

<a id="sym-1684887"></a>

## boost::aux::stream_provider::allocate_compound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 449 · prototype

```
BOOST_LOG_API stream_compound * boost::aux::stream_provider::allocate_compound(record & rec)
```

Комментарий исходника

```
! The method returns an allocated stream compound
```

<a id="sym-1684888"></a>

## boost::aux::stream_provider::release_compound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 451 · prototype

```
BOOST_LOG_API void boost::aux::stream_provider::release_compound(stream_compound * compound)
```

Комментарий исходника

```
! The method releases a compound
```

<a id="sym-1684889"></a>

## boost::aux::record_pump::auto_release::auto_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 492 · function

```
boost::aux::record_pump::auto_release::auto_release(stream_compound * p)
```

AST · строки 492–492

```
492 Инициализирует — : m_pCompound(p)
492 Пустое тело функции.
```

<a id="sym-1684890"></a>

## boost::aux::record_pump::auto_release::~auto_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 493 · function

```
boost::aux::record_pump::auto_release::~auto_release()
```

Передаёт управление stream_provider_type::release_compound с аргументами m_pCompound. Сам вызов записан как отдельная инструкция.

AST · строки 493–493

```
493 Вызывает stream_provider_type::release_compound(m_pCompound)
```

<a id="sym-1684891"></a>

## boost::aux::record_pump::record_pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 506 · function

```
boost::aux::record_pump::record_pump(logger_type & lg,record & rec)
```

AST · строки 506–511

```
506 Инициализирует — : m_pLogger(boost::addressof(lg)), m_pStreamCompound(stream_provider_type::allocate_compound(rec)), m_ExceptionCount(boost::core::uncaught_exceptions())
510 Пустое тело функции.
```

<a id="sym-1684892"></a>

## boost::aux::record_pump::record_pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 513 · function

```
boost::aux::record_pump::record_pump(BOOST_RV_REF (record_pump)that)
```

Границы Ctags · строки 513–520

```
518 Записывает в that.m_pLogger значение 0
519 Записывает в that.m_pStreamCompound значение 0
```

<a id="sym-1684893"></a>

## boost::aux::record_pump::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 522 · function

```
~record_pump () boost::aux::record_pump::BOOST_NOEXCEPT_IF(false)
```

AST · строки 522–531

```
524 Если (m_pLogger)
526   Объявляет — auto_release cleanup(m_pStreamCompound);
528   Если (m_ExceptionCount >= boost::core::uncaught_exceptions())
529     Вызывает m_pLogger->push_record(boost::move(m_pStreamCompound->stream.get_record()))
```

<a id="sym-1684894"></a>

## boost::aux::record_pump::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 534 · function

```
basic_record_ostream<char_type> & boost::aux::record_pump::stream() const
```

Границы Ctags · строки 534–538

```
536 Вызывает BOOST_ASSERT(m_pStreamCompound != 0)
537 Возвращает m_pStreamCompound->stream
```

<a id="sym-1684895"></a>

## boost::aux::make_record_pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/record_ostream.hpp, строка 542 · function

```
BOOST_FORCEINLINE record_pump<LoggerT> boost::aux::make_record_pump(LoggerT & lg,record & rec)
```

AST · строки 542–545

```
544 Возвращает record_pump< LoggerT >(lg, rec)
```

<a id="sym-1684896"></a>

## boost::sources::aux::get_severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 49 · prototype

```
BOOST_LOG_API uintmax_t & boost::sources::aux::get_severity_level()
```

Комментарий исходника

```
! The method returns the storage for severity level for the current thread
```

<a id="sym-1684897"></a>

## boost::sources::aux::severity_level::impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 71 · function

```
bool boost::sources::aux::severity_level::impl::dispatch(type_dispatcher & dispatcher)
```

AST · строки 71–81

```
73 Объявляет — type_dispatcher::callback< value_type > callback = dispatcher.get_callback< value_type >();
74 Если (callback)
76   Вызывает callback(reinterpret_cast< value_type const& >(get_severity_level()))
77   Возвращает true
79 Иначе
80   Возвращает false
```

<a id="sym-1684898"></a>

## boost::sources::aux::severity_level::impl::detach_from_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 84 · function

```
intrusive_ptr<attribute_value::impl> boost::sources::aux::severity_level::impl::detach_from_thread()
```

AST · строки 84–93

```
86 Ветка препроцессора — #if !defined(BOOST_LOG_NO_THREADS)
87   Возвращает new attributes::attribute_value_impl< value_type >( reinterpret_cast< value_type const& >(get_severity_level()))
89   Ветка препроцессора — #else
91     Возвращает this
```

<a id="sym-1684899"></a>

## boost::sources::aux::severity_level::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 98 · function

```
boost::sources::aux::severity_level::severity_level()
```

AST · строки 98–100

```
98 Инициализирует — : attribute(new impl())
99 Пустое тело функции.
```

<a id="sym-1684900"></a>

## boost::sources::aux::severity_level::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 102 · function

```
boost::sources::aux::severity_level::severity_level(severity_level const & that)
```

AST · строки 102–104

```
102 Инициализирует — : attribute(static_cast< attribute const& >(that))
103 Пустое тело функции.
```

<a id="sym-1684901"></a>

## boost::sources::aux::severity_level::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 106 · function

```
boost::sources::aux::severity_level::severity_level(BOOST_RV_REF (severity_level)that)
```

Границы Ctags · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1684902"></a>

## boost::sources::aux::severity_level::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 110 · function

```
boost::sources::aux::severity_level::severity_level(attributes::cast_source const & source)
```

AST · строки 110–113

```
110 Инициализирует — : attribute(source.as< impl >())
112 Пустое тело функции.
```

<a id="sym-1684903"></a>

## boost::sources::aux::severity_level::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 118 · function

```
severity_level & boost::sources::aux::severity_level::operator =(BOOST_COPY_ASSIGN_REF (severity_level)that)
```

Границы Ctags · строки 118–122

```
120 Вызывает attribute::operator= (static_cast< attribute const& >(that))
121 Возвращает *this
```

<a id="sym-1684904"></a>

## boost::sources::aux::severity_level::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 127 · function

```
severity_level & boost::sources::aux::severity_level::operator =(BOOST_RV_REF (severity_level)that)
```

Границы Ctags · строки 127–131

```
129 Вызывает this->swap(that)
130 Возвращает *this
```

<a id="sym-1684905"></a>

## boost::sources::aux::severity_level::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 134 · function

```
void boost::sources::aux::severity_level::set_value(value_type level)
```

AST · строки 134–137

```
136 Записывает в reinterpret_cast< value_type& >(get_severity_level()) значение level
```

<a id="sym-1684906"></a>

## boost::sources::basic_severity_logger::basic_severity_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 196 · function

```
boost::sources::basic_severity_logger::basic_severity_logger()
```

AST · строки 196–201

```
196 Инициализирует — : base_type(), m_DefaultSeverity(static_cast< severity_level >(0))
200 Вызывает base_type::add_attribute_unlocked(boost::log::aux::default_attribute_names::severity(), m_SeverityAttr)
```

<a id="sym-1684907"></a>

## boost::sources::basic_severity_logger::basic_severity_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 205 · function

```
boost::sources::basic_severity_logger::basic_severity_logger(basic_severity_logger const & that)
```

AST · строки 205–212

```
205 Инициализирует — : base_type(static_cast< base_type const& >(that)), m_DefaultSeverity(that.m_DefaultSeverity), m_SeverityAttr(that.m_SeverityAttr)
211 Записывает в base_type::attributes()[boost::log::aux::default_attribute_names::severity()] значение m_SeverityAttr
```

<a id="sym-1684908"></a>

## boost::sources::basic_severity_logger::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 216 · function

```
boost::sources::basic_severity_logger::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<base_type>::value && boost::is_nothrow_move_constructible<severity_level>::value && boost::is_nothrow_move_constructible<severity_attribute>::value)
```

Границы Ctags · строки 216–223

```
222 Пустое тело функции.
```

<a id="sym-1684909"></a>

## boost::sources::basic_severity_logger::basic_severity_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 231 · function

```
boost::sources::basic_severity_logger::basic_severity_logger(ArgsT const & args)
```

AST · строки 231–236

```
231 Инициализирует — : base_type(args), m_DefaultSeverity(args[keywords::severity | severity_level()])
235 Вызывает base_type::add_attribute_unlocked(boost::log::aux::default_attribute_names::severity(), m_SeverityAttr)
```

<a id="sym-1684910"></a>

## boost::sources::basic_severity_logger::default_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 241 · function

```
severity_level boost::sources::basic_severity_logger::default_severity() const
```

AST · строки 241–241

```
241 Возвращает m_DefaultSeverity
```

<a id="sym-1684911"></a>

## boost::sources::basic_severity_logger::get_severity_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 247 · function

```
severity_attribute const & boost::sources::basic_severity_logger::get_severity_attribute() const
```

Границы Ctags · строки 247–247

```
247 Возвращает m_SeverityAttr
```

<a id="sym-1684912"></a>

## boost::sources::basic_severity_logger::open_record_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 253 · function

```
record boost::sources::basic_severity_logger::open_record_unlocked(ArgsT const & args)
```

AST · строки 253–257

```
255 Вызывает m_SeverityAttr.set_value(args[keywords::severity | m_DefaultSeverity])
256 Возвращает base_type::open_record_unlocked(args)
```

<a id="sym-1684913"></a>

## boost::sources::basic_severity_logger::swap_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_feature.hpp, строка 260 · function

```
void boost::sources::basic_severity_logger::swap_unlocked(basic_severity_logger & that)
```

AST · строки 260–265

```
262 Вызывает base_type::swap_unlocked(static_cast< base_type& >(that))
263 Вызывает boost::core::invoke_swap(m_DefaultSeverity, that.m_DefaultSeverity)
264 Вызывает m_SeverityAttr.swap(that.m_SeverityAttr)
```

<a id="sym-1684914"></a>

## boost::sources::severity_logger::severity_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_logger.hpp, строка 58 · function

```
severity_logger boost::sources::severity_logger::severity_logger(LevelT level)
```

AST · строки 58–60

```
58 Инициализирует — : base_type(keywords::severity = level)
59 Пустое тело функции.
```

<a id="sym-1684915"></a>

## boost::sources::severity_logger_mt::severity_logger_mt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_logger.hpp, строка 80 · function

```
severity_logger_mt boost::sources::severity_logger_mt::severity_logger_mt(LevelT level)
```

AST · строки 80–82

```
80 Инициализирует — : base_type(keywords::severity = level)
81 Пустое тело функции.
```

<a id="sym-1684916"></a>

## boost::sources::wseverity_logger::wseverity_logger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_logger.hpp, строка 106 · function

```
wseverity_logger boost::sources::wseverity_logger::wseverity_logger(LevelT level)
```

AST · строки 106–108

```
106 Инициализирует — : base_type(keywords::severity = level)
107 Пустое тело функции.
```

<a id="sym-1684917"></a>

## boost::sources::wseverity_logger_mt::wseverity_logger_mt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/severity_logger.hpp, строка 128 · function

```
wseverity_logger_mt boost::sources::wseverity_logger_mt::wseverity_logger_mt(LevelT level)
```

AST · строки 128–130

```
128 Инициализирует — : base_type(keywords::severity = level)
129 Пустое тело функции.
```

<a id="sym-1684918"></a>

## boost::sources::single_thread_model::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 42 · function

```
void boost::sources::single_thread_model::lock_shared() const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1684919"></a>

## boost::sources::single_thread_model::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 43 · function

```
bool boost::sources::single_thread_model::try_lock_shared() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1684920"></a>

## boost::sources::single_thread_model::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 45 · function

```
bool boost::sources::single_thread_model::timed_lock_shared(TimeT const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1684921"></a>

## boost::sources::single_thread_model::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 46 · function

```
void boost::sources::single_thread_model::unlock_shared() const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1684922"></a>

## boost::sources::single_thread_model::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 47 · function

```
void boost::sources::single_thread_model::lock() const
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1684923"></a>

## boost::sources::single_thread_model::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 48 · function

```
bool boost::sources::single_thread_model::try_lock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1684924"></a>

## boost::sources::single_thread_model::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 50 · function

```
bool boost::sources::single_thread_model::timed_lock(TimeT const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1684925"></a>

## boost::sources::single_thread_model::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 51 · function

```
void boost::sources::single_thread_model::unlock() const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1684926"></a>

## boost::sources::single_thread_model::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 52 · function

```
void boost::sources::single_thread_model::lock_upgrade() const
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1684927"></a>

## boost::sources::single_thread_model::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 53 · function

```
bool boost::sources::single_thread_model::try_lock_upgrade() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1684928"></a>

## boost::sources::single_thread_model::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 55 · function

```
bool boost::sources::single_thread_model::timed_lock_upgrade(TimeT const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1684929"></a>

## boost::sources::single_thread_model::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 56 · function

```
void boost::sources::single_thread_model::unlock_upgrade() const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1684930"></a>

## boost::sources::single_thread_model::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 57 · function

```
void boost::sources::single_thread_model::unlock_upgrade_and_lock() const
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1684931"></a>

## boost::sources::single_thread_model::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 58 · function

```
void boost::sources::single_thread_model::unlock_and_lock_upgrade() const
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1684932"></a>

## boost::sources::single_thread_model::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 59 · function

```
void boost::sources::single_thread_model::unlock_and_lock_shared() const
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1684933"></a>

## boost::sources::single_thread_model::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 60 · function

```
void boost::sources::single_thread_model::unlock_upgrade_and_lock_shared() const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1684934"></a>

## boost::sources::single_thread_model::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 62 · function

```
void boost::sources::single_thread_model::swap(single_thread_model &)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1684935"></a>

## boost::sources::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 65 · function

```
void boost::sources::swap(single_thread_model &,single_thread_model &)
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1684936"></a>

## boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 75 · function

```
multi_thread_model () boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF(boost::has_nothrow_constructor<MutexT>::value)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1684937"></a>

## boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 76 · function

```
multi_thread_model const & boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF(boost::has_nothrow_constructor<MutexT>::value)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1684938"></a>

## boost::sources::multi_thread_model::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 77 · function

```
multi_thread_model & boost::sources::multi_thread_model::operator =(multi_thread_model const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 77–77

```
77 Возвращает *this
```

<a id="sym-1684939"></a>

## boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 79 · function

```
multi_thread_model && boost::sources::multi_thread_model::BOOST_NOEXCEPT_IF(boost::has_nothrow_constructor<MutexT>::value)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1684940"></a>

## boost::sources::multi_thread_model::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 80 · function

```
multi_thread_model & boost::sources::multi_thread_model::operator =(multi_thread_model &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 80–80

```
80 Возвращает *this
```

<a id="sym-1684941"></a>

## boost::sources::multi_thread_model::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 83 · function

```
void boost::sources::multi_thread_model::lock_shared() const
```

Передаёт управление m_Mutex.lock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает m_Mutex.lock_shared()
```

<a id="sym-1684942"></a>

## boost::sources::multi_thread_model::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 84 · function

```
bool boost::sources::multi_thread_model::try_lock_shared() const
```

Возвращает результат m_Mutex.try_lock_shared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает m_Mutex.try_lock_shared()
```

<a id="sym-1684943"></a>

## boost::sources::multi_thread_model::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 86 · function

```
bool boost::sources::multi_thread_model::timed_lock_shared(TimeT const & t) const
```

Возвращает результат m_Mutex.timed_lock_shared с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает m_Mutex.timed_lock_shared(t)
```

<a id="sym-1684944"></a>

## boost::sources::multi_thread_model::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 87 · function

```
void boost::sources::multi_thread_model::unlock_shared() const
```

Передаёт управление m_Mutex.unlock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает m_Mutex.unlock_shared()
```

<a id="sym-1684945"></a>

## boost::sources::multi_thread_model::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 88 · function

```
void boost::sources::multi_thread_model::lock() const
```

Передаёт управление m_Mutex.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает m_Mutex.lock()
```

<a id="sym-1684946"></a>

## boost::sources::multi_thread_model::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 89 · function

```
bool boost::sources::multi_thread_model::try_lock() const
```

Возвращает результат m_Mutex.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает m_Mutex.try_lock()
```

<a id="sym-1684947"></a>

## boost::sources::multi_thread_model::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 91 · function

```
bool boost::sources::multi_thread_model::timed_lock(TimeT const & t) const
```

Возвращает результат m_Mutex.timed_lock с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает m_Mutex.timed_lock(t)
```

<a id="sym-1684948"></a>

## boost::sources::multi_thread_model::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 92 · function

```
void boost::sources::multi_thread_model::unlock() const
```

Передаёт управление m_Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает m_Mutex.unlock()
```

<a id="sym-1684949"></a>

## boost::sources::multi_thread_model::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 93 · function

```
void boost::sources::multi_thread_model::lock_upgrade() const
```

Передаёт управление m_Mutex.lock_upgrade без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает m_Mutex.lock_upgrade()
```

<a id="sym-1684950"></a>

## boost::sources::multi_thread_model::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 94 · function

```
bool boost::sources::multi_thread_model::try_lock_upgrade() const
```

Возвращает результат m_Mutex.try_lock_upgrade без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает m_Mutex.try_lock_upgrade()
```

<a id="sym-1684951"></a>

## boost::sources::multi_thread_model::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 96 · function

```
bool boost::sources::multi_thread_model::timed_lock_upgrade(TimeT const & t) const
```

Возвращает результат m_Mutex.timed_lock_upgrade с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает m_Mutex.timed_lock_upgrade(t)
```

<a id="sym-1684952"></a>

## boost::sources::multi_thread_model::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 97 · function

```
void boost::sources::multi_thread_model::unlock_upgrade() const
```

Передаёт управление m_Mutex.unlock_upgrade без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает m_Mutex.unlock_upgrade()
```

<a id="sym-1684953"></a>

## boost::sources::multi_thread_model::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 98 · function

```
void boost::sources::multi_thread_model::unlock_upgrade_and_lock() const
```

Передаёт управление m_Mutex.unlock_upgrade_and_lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает m_Mutex.unlock_upgrade_and_lock()
```

<a id="sym-1684954"></a>

## boost::sources::multi_thread_model::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 99 · function

```
void boost::sources::multi_thread_model::unlock_and_lock_upgrade() const
```

Передаёт управление m_Mutex.unlock_and_lock_upgrade без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает m_Mutex.unlock_and_lock_upgrade()
```

<a id="sym-1684955"></a>

## boost::sources::multi_thread_model::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 100 · function

```
void boost::sources::multi_thread_model::unlock_and_lock_shared() const
```

Передаёт управление m_Mutex.unlock_and_lock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает m_Mutex.unlock_and_lock_shared()
```

<a id="sym-1684956"></a>

## boost::sources::multi_thread_model::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 101 · function

```
void boost::sources::multi_thread_model::unlock_upgrade_and_lock_shared() const
```

Передаёт управление m_Mutex.unlock_upgrade_and_lock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает m_Mutex.unlock_upgrade_and_lock_shared()
```

<a id="sym-1684957"></a>

## boost::sources::multi_thread_model::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 103 · function

```
void boost::sources::multi_thread_model::swap(multi_thread_model &)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1684958"></a>

## boost::sources::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/sources/threading_models.hpp, строка 111 · function

```
void boost::sources::swap(multi_thread_model<MutexT> &,multi_thread_model<MutexT> &)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1684959"></a>

## boost::expressions::aux::date_time_support::decompose_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 54 · function

```
void boost::expressions::aux::date_time_support::decompose_date(DateT const & d,boost::log::aux::decomposed_time_wrapper<ValueT> & v)
```

AST · строки 54–61

```
56 Операция — typedef typename DateT::ymd_type ymd_type;
57 Объявляет — ymd_type ymd = d.year_month_day();
58 Записывает в v.year значение static_cast< uint32_t >(ymd.year)
59 Записывает в v.month значение static_cast< uint32_t >(ymd.month)
60 Записывает в v.day значение static_cast< uint32_t >(ymd.day)
```

<a id="sym-1684960"></a>

## boost::expressions::aux::date_time_support::decompose_time_of_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 64 · function

```
void boost::expressions::aux::date_time_support::decompose_time_of_day(TimeDurationT const & tod,boost::log::aux::decomposed_time_wrapper<ValueT> & v)
```

AST · строки 64–79

```
66 Записывает в v.hours значение static_cast< uint32_t >(tod.hours())
67 Записывает в v.minutes значение static_cast< uint32_t >(tod.minutes())
68 Записывает в v.seconds значение static_cast< uint32_t >(tod.seconds())
70 Операция — typedef typename TimeDurationT::traits_type traits_type;
71 Операция — enum { adjustment_ratio = (traits_type::ticks_per_second > boost::log::aux::decomposed_time::subseconds_per_second ? traits_type::ticks_per_second / boost::log::aux::decomposed_time::subseconds_per_second : boost::log::aux::decomposed_time::subseconds_per_second / traits_type::ticks_per_second) }
77 Объявляет — uint64_t frac = tod.fractional_seconds();
78 Записывает в v.subseconds значение static_cast< uint32_t >(traits_type::ticks_per_second > boost::log::aux::decomposed_time::subseconds_per_second ? frac / adjustment_ratio : frac * adjustment_ratio)
```

<a id="sym-1684961"></a>

## boost::expressions::aux::date_time_support::decompose_time_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 82 · function

```
void boost::expressions::aux::date_time_support::decompose_time_duration(TimeDurationT const & dur,boost::log::aux::decomposed_time_wrapper<ValueT> & v)
```

AST · строки 82–91

```
84 Если (dur.is_negative())
86   Записывает в v.negative значение true
87   Вызывает (decompose_time_of_day)(-dur, v)
89 Иначе
90   Вызывает (decompose_time_of_day)(dur, v)
```

<a id="sym-1684962"></a>

## boost::expressions::aux::date_time_support::decompose_date_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 94 · function

```
void boost::expressions::aux::date_time_support::decompose_date_duration(DateDurationT const & dur,boost::log::aux::decomposed_time_wrapper<ValueT> & v)
```

AST · строки 94–103

```
96 Если (dur.is_negative())
98   Записывает в v.negative значение true
99   Записывает в v.day значение static_cast< uint32_t >((-dur).days())
101 Иначе
102   Записывает в v.day значение static_cast< uint32_t >(dur.days())
```

<a id="sym-1684963"></a>

## boost::expressions::aux::date_time_support::decompose_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 106 · function

```
void boost::expressions::aux::date_time_support::decompose_time(TimeT const & t,boost::log::aux::decomposed_time_wrapper<ValueT> & v)
```

AST · строки 106–110

```
108 Вызывает (decompose_date)(t.date(), v)
109 Вызывает (decompose_time_of_day)(t.time_of_day(), v)
```

<a id="sym-1684964"></a>

## boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 145 · function

```
boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::formatter()
```

AST · строки 145–146

```
146 Инициализирует — : base_type(static_cast< base_type const& >(that))
146 Пустое тело функции.
```

<a id="sym-1684965"></a>

## boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 147 · function

```
boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::formatter(BOOST_RV_REF (formatter)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 147–147

```
147 Вызывает this->swap(that)
```

<a id="sym-1684966"></a>

## boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 149 · function

```
formatter & boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::operator =(formatter that)
```

Границы Ctags · строки 149–153

```
151 Вызывает this->swap(that)
152 Возвращает *this
```

<a id="sym-1684967"></a>

## boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 155 · function

```
result_type boost::expressions::aux::date_time_formatter_generator_traits_impl::formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 155–169

```
157 Если (value.is_not_a_date_time())
158   Операция — strm << "not-a-date-time"
159 Иначе
159   Если (value.is_pos_infinity())
160     Операция — strm << "+infinity"
161   Иначе
161     Если (value.is_neg_infinity())
162       Операция — strm << "-infinity"
163     Иначе
165       Объявляет — boost::log::aux::decomposed_time_wrapper< value_type > val(value);
166       Вызывает date_time_support::decompose_time(value, val)
167       Вызывает base_type::operator() (strm, val)
```

<a id="sym-1684968"></a>

## boost::expressions::aux::date_time_formatter_generator_traits_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 173 · function

```
formatter_function_type boost::expressions::aux::date_time_formatter_generator_traits_impl::parse(string_type const & format)
```

AST · строки 173–179

```
175 Объявляет — formatter fmt;
176 Объявляет — boost::log::aux::decomposed_time_formatter_builder< formatter, char_type > builder(fmt);
177 Вызывает boost::log::aux::parse_date_time_format(format, builder)
178 Возвращает formatter_function_type(boost::move(fmt))
```

<a id="sym-1684969"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 220 · function

```
boost::expressions::aux::date_time_formatter_generator_traits::formatter::formatter()
```

AST · строки 220–221

```
221 Инициализирует — : base_type(static_cast< base_type const& >(that))
221 Пустое тело функции.
```

<a id="sym-1684970"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 222 · function

```
boost::expressions::aux::date_time_formatter_generator_traits::formatter::formatter(BOOST_RV_REF (formatter)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 222–222

```
222 Вызывает this->swap(that)
```

<a id="sym-1684971"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 224 · function

```
formatter & boost::expressions::aux::date_time_formatter_generator_traits::formatter::operator =(formatter that)
```

Границы Ctags · строки 224–228

```
226 Вызывает this->swap(that)
227 Возвращает *this
```

<a id="sym-1684972"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 230 · function

```
result_type boost::expressions::aux::date_time_formatter_generator_traits::formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 230–244

```
232 Если (value.is_not_a_date_time())
233   Операция — strm << "not-a-date-time"
234 Иначе
234   Если (value.is_pos_infinity())
235     Операция — strm << "+infinity"
236   Иначе
236     Если (value.is_neg_infinity())
237       Операция — strm << "-infinity"
238     Иначе
240       Объявляет — boost::log::aux::decomposed_time_wrapper< value_type > val(value);
241       Вызывает date_time_support::decompose_time(value.local_time(), val)
242       Вызывает base_type::operator() (strm, val)
```

<a id="sym-1684973"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::format_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 247 · function

```
void boost::expressions::aux::date_time_formatter_generator_traits::formatter::format_iso_time_zone(context & ctx)
```

AST · строки 247–251

```
249 Операция — ctx.strm << ctx.value.m_time.zone_abbrev(true)
250 Вызывает ctx.strm.flush()
```

<a id="sym-1684974"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter::format_extended_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 253 · function

```
void boost::expressions::aux::date_time_formatter_generator_traits::formatter::format_extended_iso_time_zone(context & ctx)
```

AST · строки 253–257

```
255 Операция — ctx.strm << ctx.value.m_time.zone_name(true)
256 Вызывает ctx.strm.flush()
```

<a id="sym-1684975"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::formatter_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 267 · function

```
boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::formatter_builder(formatter & fmt)
```

AST · строки 267–269

```
267 Инициализирует — : base_type(fmt)
268 Пустое тело функции.
```

<a id="sym-1684976"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::on_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 271 · function

```
void boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::on_iso_time_zone()
```

Передаёт управление this->m_formatter.add_formatter с аргументами &formatter::format_iso_time_zone. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает this->m_formatter.add_formatter(&formatter::format_iso_time_zone)
```

<a id="sym-1684977"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::on_extended_iso_time_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 276 · function

```
void boost::expressions::aux::date_time_formatter_generator_traits::formatter_builder::on_extended_iso_time_zone()
```

Передаёт управление this->m_formatter.add_formatter с аргументами &formatter::format_extended_iso_time_zone. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает this->m_formatter.add_formatter(&formatter::format_extended_iso_time_zone)
```

<a id="sym-1684978"></a>

## boost::expressions::aux::date_time_formatter_generator_traits::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 283 · function

```
formatter_function_type boost::expressions::aux::date_time_formatter_generator_traits::parse(string_type const & format)
```

AST · строки 283–289

```
285 Объявляет — formatter fmt;
286 Объявляет — formatter_builder builder(fmt);
287 Вызывает boost::log::aux::parse_date_time_format(format, builder)
288 Возвращает formatter_function_type(boost::move(fmt))
```

<a id="sym-1684979"></a>

## boost::expressions::aux::date_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 323 · function

```
boost::expressions::aux::date_formatter_generator_traits_impl::formatter::formatter()
```

AST · строки 323–324

```
324 Инициализирует — : base_type(static_cast< base_type const& >(that))
324 Пустое тело функции.
```

<a id="sym-1684980"></a>

## boost::expressions::aux::date_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 325 · function

```
boost::expressions::aux::date_formatter_generator_traits_impl::formatter::formatter(BOOST_RV_REF (formatter)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 325–325

```
325 Вызывает this->swap(that)
```

<a id="sym-1684981"></a>

## boost::expressions::aux::date_formatter_generator_traits_impl::formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 327 · function

```
formatter & boost::expressions::aux::date_formatter_generator_traits_impl::formatter::operator =(formatter that)
```

Границы Ctags · строки 327–331

```
329 Вызывает this->swap(that)
330 Возвращает *this
```

<a id="sym-1684982"></a>

## boost::expressions::aux::date_formatter_generator_traits_impl::formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 333 · function

```
result_type boost::expressions::aux::date_formatter_generator_traits_impl::formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 333–347

```
335 Если (value.is_not_a_date())
336   Операция — strm << "not-a-date-time"
337 Иначе
337   Если (value.is_pos_infinity())
338     Операция — strm << "+infinity"
339   Иначе
339     Если (value.is_neg_infinity())
340       Операция — strm << "-infinity"
341     Иначе
343       Объявляет — boost::log::aux::decomposed_time_wrapper< value_type > val(value);
344       Вызывает date_time_support::decompose_date(value, val)
345       Вызывает base_type::operator() (strm, val)
```

<a id="sym-1684983"></a>

## boost::expressions::aux::date_formatter_generator_traits_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 351 · function

```
formatter_function_type boost::expressions::aux::date_formatter_generator_traits_impl::parse(string_type const & format)
```

AST · строки 351–357

```
353 Объявляет — formatter fmt;
354 Объявляет — boost::log::aux::decomposed_time_formatter_builder< formatter, char_type > builder(fmt);
355 Вызывает boost::log::aux::parse_date_format(format, builder)
356 Возвращает formatter_function_type(boost::move(fmt))
```

<a id="sym-1684984"></a>

## boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 397 · function

```
boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::formatter()
```

AST · строки 397–398

```
398 Инициализирует — : base_type(static_cast< base_type const& >(that))
398 Пустое тело функции.
```

<a id="sym-1684985"></a>

## boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 399 · function

```
boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::formatter(BOOST_RV_REF (formatter)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 399–399

```
399 Вызывает this->swap(that)
```

<a id="sym-1684986"></a>

## boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 401 · function

```
formatter & boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::operator =(formatter that)
```

Границы Ctags · строки 401–405

```
403 Вызывает this->swap(that)
404 Возвращает *this
```

<a id="sym-1684987"></a>

## boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 407 · function

```
result_type boost::expressions::aux::time_duration_formatter_generator_traits_impl::formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 407–421

```
409 Если (value.is_not_a_date_time())
410   Операция — strm << "not-a-date-time"
411 Иначе
411   Если (value.is_pos_infinity())
412     Операция — strm << "+infinity"
413   Иначе
413     Если (value.is_neg_infinity())
414       Операция — strm << "-infinity"
415     Иначе
417       Объявляет — boost::log::aux::decomposed_time_wrapper< value_type > val(value);
418       Вызывает date_time_support::decompose_time_duration(value, val)
419       Вызывает base_type::operator() (strm, val)
```

<a id="sym-1684988"></a>

## boost::expressions::aux::time_duration_formatter_generator_traits_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 425 · function

```
formatter_function_type boost::expressions::aux::time_duration_formatter_generator_traits_impl::parse(string_type const & format)
```

AST · строки 425–431

```
427 Объявляет — formatter fmt;
428 Объявляет — boost::log::aux::decomposed_time_formatter_builder< formatter, char_type > builder(fmt);
429 Вызывает boost::log::aux::parse_time_format(format, builder)
430 Возвращает formatter_function_type(boost::move(fmt))
```

<a id="sym-1684989"></a>

## boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 495 · function

```
boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::formatter()
```

AST · строки 495–496

```
496 Инициализирует — : base_type(static_cast< base_type const& >(that))
496 Пустое тело функции.
```

<a id="sym-1684990"></a>

## boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 497 · function

```
boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::formatter(BOOST_RV_REF (formatter)that)
```

Передаёт управление this->swap с аргументами that. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 497–497

```
497 Вызывает this->swap(that)
```

<a id="sym-1684991"></a>

## boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 499 · function

```
formatter & boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::operator =(formatter that)
```

Границы Ctags · строки 499–503

```
501 Вызывает this->swap(that)
502 Возвращает *this
```

<a id="sym-1684992"></a>

## boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 505 · function

```
result_type boost::expressions::aux::date_duration_formatter_generator_traits_impl::formatter::operator () (stream_type & strm,value_type const & value) const
```

AST · строки 505–519

```
507 Если (value.is_not_a_date())
508   Операция — strm << "not-a-date-time"
509 Иначе
509   Если (value.is_pos_infinity())
510     Операция — strm << "+infinity"
511   Иначе
511     Если (value.is_neg_infinity())
512       Операция — strm << "-infinity"
513     Иначе
515       Объявляет — boost::log::aux::decomposed_time_wrapper< value_type > val(value);
516       Вызывает date_time_support::decompose_date_duration(value, val)
517       Вызывает base_type::operator() (strm, val)
```

<a id="sym-1684993"></a>

## boost::expressions::aux::date_duration_formatter_generator_traits_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/date_time.hpp, строка 523 · function

```
formatter_function_type boost::expressions::aux::date_duration_formatter_generator_traits_impl::parse(string_type const & format)
```

AST · строки 523–529

```
525 Объявляет — formatter fmt;
526 Объявляет — boost::log::aux::decomposed_time_formatter_builder< formatter, char_type > builder(fmt);
527 Вызывает boost::log::aux::parse_date_format(format, builder)
528 Возвращает formatter_function_type(boost::move(fmt))
```

<a id="sym-1684994"></a>

## boost::current_scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/exception.hpp, строка 62 · function

```
current_scope_info boost::current_scope()
```

AST · строки 62–65

```
64 Возвращает current_scope_info(attributes::named_scope::get_scopes())
```

<a id="sym-1684995"></a>

## boost::aux::match_traits::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/regex.hpp, строка 49 · function

```
compiled_type boost::aux::match_traits::compile(ExpressionT const & expr)
```

AST · строки 49–49

```
49 Возвращает expr
```

<a id="sym-1684996"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/regex.hpp, строка 52 · function

```
bool boost::aux::match_traits::matches(StringT const & str,boost::basic_regex<CharT,TraitsT> const & expr,boost::regex_constants::match_flag_type flags=boost::regex_constants::match_default)
```

AST · строки 52–55

```
54 Возвращает boost::regex_match(str.begin(), str.end(), expr, flags)
```

<a id="sym-1684997"></a>

## boost::aux::match_traits::matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/regex.hpp, строка 58 · function

```
bool boost::aux::match_traits::matches(std::basic_string<CharT,StringTraitsT,AllocatorT> const & str,boost::basic_regex<CharT,ReTraitsT> const & expr,boost::regex_constants::match_flag_type flags=boost::regex_constants::match_default)
```

AST · строки 58–65

```
63 Объявляет — const CharT* p = str.c_str();
64 Возвращает boost::regex_match(p, p + str.size(), expr, flags)
```

<a id="sym-1684998"></a>

## boost::aux::is_spirit_classic_parser::check_spirit_classic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_classic.hpp, строка 71 · prototype

```
yes_type boost::aux::is_spirit_classic_parser::check_spirit_classic_parser(spirit::classic::parser<U> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1684999"></a>

## boost::aux::is_spirit_classic_parser::check_spirit_classic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_classic.hpp, строка 72 · prototype

```
no_type boost::aux::is_spirit_classic_parser::check_spirit_classic_parser(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1685000"></a>

## boost::aux::is_spirit_classic_parser::get_T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/log/support/spirit_classic.hpp, строка 73 · prototype

```
T & boost::aux::is_spirit_classic_parser::get_T()
```

Реализация для этой записи пока не установлена.

