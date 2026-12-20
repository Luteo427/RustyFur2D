# Записи 1755001–1756000

[По модулям](README.md) · [Предыдущий том](symbols-1755.md) · [Следующий том](symbols-1757.md)

<a id="sym-1755001"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1165 · function

```
result<U,E> boost::system::operator &(result<T,E> && r,F && f)
```

AST · строки 1165–1176

```
1167 Если ( r.has_error() )
1169   Возвращает r.error()
1171 Иначе
1173   Вызывает std::forward<F>( f )( *std::move( r ) )
1174   Возвращает {}
```

<a id="sym-1755002"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1183 · function

```
result<U,E> boost::system::operator &(result<void,E> const & r,F && f)
```

AST · строки 1183–1193

```
1185 Если ( r.has_error() )
1187   Возвращает r.error()
1189 Иначе
1191   Возвращает std::forward<F>( f )()
```

<a id="sym-1755003"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1199 · function

```
result<U,E> boost::system::operator &(result<void,E> const & r,F && f)
```

AST · строки 1199–1210

```
1201 Если ( r.has_error() )
1203   Возвращает r.error()
1205 Иначе
1207   Вызывает std::forward<F>( f )()
1208   Возвращает {}
```

<a id="sym-1755004"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1219 · function

```
U boost::system::operator &(result<T,E> const & r,F && f)
```

AST · строки 1219–1229

```
1221 Если ( r.has_error() )
1223   Возвращает r.error()
1225 Иначе
1227   Возвращает std::forward<F>( f )( *r )
```

<a id="sym-1755005"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1236 · function

```
U boost::system::operator &(result<T,E> && r,F && f)
```

AST · строки 1236–1246

```
1238 Если ( r.has_error() )
1240   Возвращает r.error()
1242 Иначе
1244   Возвращает std::forward<F>( f )( *std::move( r ) )
```

<a id="sym-1755006"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1253 · function

```
U boost::system::operator &(result<void,E> const & r,F && f)
```

AST · строки 1253–1263

```
1255 Если ( r.has_error() )
1257   Возвращает r.error()
1259 Иначе
1261   Возвращает std::forward<F>( f )()
```

<a id="sym-1755007"></a>

## boost::system::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1274 · function

```
result<T,E> & boost::system::operator &=(result<T,E> & r,F && f)
```

Границы Ctags · строки 1274–1282

```
1276 Если ( r )
1278   Записывает в r значение std::forward<F>( f )( *std::move( r ) )
1281 Возвращает r
```

<a id="sym-1755008"></a>

## boost::system::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1288 · function

```
result<void,E> & boost::system::operator &=(result<void,E> & r,F && f)
```

Границы Ctags · строки 1288–1296

```
1290 Если ( r )
1292   Вызывает std::forward<F>( f )()
1295 Возвращает r
```

<a id="sym-1755009"></a>

## boost::system::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1306 · function

```
result<T,E> & boost::system::operator &=(result<T,E> & r,F && f)
```

Границы Ctags · строки 1306–1314

```
1308 Если ( r )
1310   Записывает в r значение std::forward<F>( f )( *std::move( r ) )
1313 Возвращает r
```

<a id="sym-1755010"></a>

## boost::system::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1322 · function

```
result<void,E> & boost::system::operator &=(result<void,E> & r,F && f)
```

Границы Ctags · строки 1322–1330

```
1324 Если ( r )
1326   Записывает в r значение std::forward<F>( f )()
1329 Возвращает r
```

<a id="sym-1755011"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 28 · function

```
boost::system::system_error::system_error(error_code const & ec)
```

AST · строки 28–29

```
28 Инициализирует — : std::runtime_error( ec.what() ), code_( ec )
29 Пустое тело функции.
```

<a id="sym-1755012"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 31 · function

```
boost::system::system_error::system_error(error_code const & ec,std::string const & prefix)
```

AST · строки 31–32

```
31 Инициализирует — : std::runtime_error( prefix + ": " + ec.what() ), code_( ec )
32 Пустое тело функции.
```

<a id="sym-1755013"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 34 · function

```
boost::system::system_error::system_error(error_code const & ec,char const * prefix)
```

AST · строки 34–35

```
34 Инициализирует — : std::runtime_error( std::string( prefix ) + ": " + ec.what() ), code_( ec )
35 Пустое тело функции.
```

<a id="sym-1755014"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 37 · function

```
boost::system::system_error::system_error(int ev,error_category const & ecat)
```

AST · строки 37–38

```
37 Инициализирует — : std::runtime_error( error_code( ev, ecat ).what() ), code_( ev, ecat )
38 Пустое тело функции.
```

<a id="sym-1755015"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 40 · function

```
boost::system::system_error::system_error(int ev,error_category const & ecat,std::string const & prefix)
```

AST · строки 40–41

```
40 Инициализирует — : std::runtime_error( prefix + ": " + error_code( ev, ecat ).what() ), code_( ev, ecat )
41 Пустое тело функции.
```

<a id="sym-1755016"></a>

## boost::system::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 43 · function

```
boost::system::system_error::system_error(int ev,error_category const & ecat,char const * prefix)
```

AST · строки 43–44

```
43 Инициализирует — : std::runtime_error( std::string( prefix ) + ": " + error_code( ev, ecat ).what() ), code_( ev, ecat )
44 Пустое тело функции.
```

<a id="sym-1755017"></a>

## boost::system::system_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/system_error.hpp, строка 46 · function

```
error_code boost::system::system_error::code() const
```

AST · строки 46–49

```
48 Возвращает code_
```

<a id="sym-1755018"></a>

## boost::system::windows_error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/windows_error.hpp, строка 110 · function

```
error_code boost::system::windows_error::make_error_code(windows_error_code e)
```

AST · строки 110–111

```
111 Возвращает error_code( e, system_category() )
```

<a id="sym-1755019"></a>

## boost::unit_test::data::invoke_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/for_each_sample.hpp, строка 42 · function

```
void boost::unit_test::data::invoke_action(Action const & action,T && arg,std::false_type)
```

AST · строки 42–45

```
44 Вызывает action( std::forward<T>(arg) )
```

<a id="sym-1755020"></a>

## boost::unit_test::data::invoke_action_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/for_each_sample.hpp, строка 51 · function

```
void boost::unit_test::data::invoke_action_impl(Action const & action,T && args,index_sequence<I...> const &)
```

AST · строки 51–56

```
55 Вызывает action( std::get<I>(std::forward<T>(args))... )
```

<a id="sym-1755021"></a>

## boost::unit_test::data::invoke_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/for_each_sample.hpp, строка 62 · function

```
void boost::unit_test::data::invoke_action(Action const & action,T && args,std::true_type)
```

AST с фрагментами · строки 62–70

```
64 Вложенное определение — invoke_action_impl( action,
68 Фрагмент с неоднозначным синтаксисом — )
68 Операция — ;
```

<a id="sym-1755022"></a>

## boost::unit_test::data::for_each_sample

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/for_each_sample.hpp, строка 80 · function

```
std::enable_if<monomorphic::is_dataset<DataSet>::value,void>::type boost::unit_test::data::for_each_sample(DataSet const & samples,Action const & act,data::size_t number_of_samples=BOOST_TEST_DS_INFINITE_SIZE)
```

AST с фрагментами · строки 80–95

```
84 Объявляет — data::size_t size = (std::min)( samples.size(), number_of_samples );
85 Вызывает BOOST_TEST_DS_ASSERT( !size.is_inf(), "Dataset has infinite size. Please specify the number of samples" )
87 Объявляет — auto it = samples.begin();
89 Цикл с условием — while( size-- > 0 )
90   Вызывает invoke_action( act, *it, typename monomorphic::ds_detail::is_tuple<decltype(*it)>::type())
93   Операция — ++it
```

<a id="sym-1755023"></a>

## boost::unit_test::data::for_each_sample

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/for_each_sample.hpp, строка 101 · function

```
std::enable_if<!monomorphic::is_dataset<DataSet>::value,void>::type boost::unit_test::data::for_each_sample(DataSet && samples,Action const & act,data::size_t number_of_samples=BOOST_TEST_DS_INFINITE_SIZE)
```

AST · строки 101–108

```
105 Вызывает data::for_each_sample( data::make( std::forward<DataSet>(samples) ), act, number_of_samples )
```

<a id="sym-1755024"></a>

## boost::unit_test::data::monomorphic::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/array.hpp, строка 43 · function

```
boost::unit_test::data::monomorphic::array::array(T const * arr_,std::size_t size_)
```

AST · строки 43–46

```
44 Инициализирует — : m_arr( arr_ ) , m_size( size_ )
46 Пустое тело функции.
```

<a id="sym-1755025"></a>

## boost::unit_test::data::monomorphic::array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/array.hpp, строка 49 · function

```
data::size_t boost::unit_test::data::monomorphic::array::size() const
```

AST · строки 49–49

```
49 Возвращает m_size
```

<a id="sym-1755026"></a>

## boost::unit_test::data::monomorphic::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/array.hpp, строка 50 · function

```
iterator boost::unit_test::data::monomorphic::array::begin() const
```

AST · строки 50–50

```
50 Возвращает m_arr
```

<a id="sym-1755027"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/array.hpp, строка 71 · function

```
monomorphic::array<typename boost::remove_const<T>::type> boost::unit_test::data::make(T (& a)[size])
```

AST · строки 71–74

```
73 Возвращает monomorphic::array<typename boost::remove_const<T>::type>( a, size )
```

<a id="sym-1755028"></a>

## boost::unit_test::data::monomorphic::collection::collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 49 · function

```
boost::unit_test::data::monomorphic::collection::collection(C && col)
```

AST · строки 49–49

```
49 Инициализирует — : m_col( std::forward<C>(col) )
49 Пустое тело функции.
```

<a id="sym-1755029"></a>

## boost::unit_test::data::monomorphic::collection::collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 52 · function

```
boost::unit_test::data::monomorphic::collection::collection(collection && c)
```

AST · строки 52–52

```
52 Инициализирует — : m_col( std::forward<C>( c.m_col ) )
52 Пустое тело функции.
```

<a id="sym-1755030"></a>

## boost::unit_test::data::monomorphic::collection::col

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 55 · function

```
C const & boost::unit_test::data::monomorphic::collection::col() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_col
```

<a id="sym-1755031"></a>

## boost::unit_test::data::monomorphic::collection::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 58 · function

```
data::size_t boost::unit_test::data::monomorphic::collection::size() const
```

Возвращает результат m_col.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает m_col.size()
```

<a id="sym-1755032"></a>

## boost::unit_test::data::monomorphic::collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 59 · function

```
iterator boost::unit_test::data::monomorphic::collection::begin() const
```

Возвращает результат m_col.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает m_col.begin()
```

<a id="sym-1755033"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/collection.hpp, строка 79 · function

```
std::enable_if<is_container_forward_iterable<C>::value,monomorphic::collection<C>>::type boost::unit_test::data::make(C && c)
```

AST · строки 79–82

```
81 Возвращает monomorphic::collection<C>( std::forward<C>(c) )
```

<a id="sym-1755034"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::delayed_dataset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 54 · function

```
boost::unit_test::data::monomorphic::delayed_dataset::delayed_dataset(Args...args)
```

AST · строки 54–56

```
55 Инициализирует — : m_args(std::make_tuple(std::forward<Args>(args)...))
56 Пустое тело функции.
```

<a id="sym-1755035"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::delayed_dataset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 59 · function

```
boost::unit_test::data::monomorphic::delayed_dataset::delayed_dataset(delayed_dataset && b)
```

AST · строки 59–62

```
60 Инициализирует — : m_args(std::move(b.m_args)) , m_dataset(std::move(b.m_dataset))
62 Пустое тело функции.
```

<a id="sym-1755036"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 64 · function

```
boost::unit_test::data::size_t boost::unit_test::data::monomorphic::delayed_dataset::size() const
```

AST · строки 64–66

```
65 Возвращает this->get().size()
```

<a id="sym-1755037"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 69 · function

```
iterator boost::unit_test::data::monomorphic::delayed_dataset::begin() const
```

AST · строки 69–71

```
70 Возвращает this->get().begin()
```

<a id="sym-1755038"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 75 · function

```
dataset_t & boost::unit_test::data::monomorphic::delayed_dataset::get() const
```

Границы Ctags · строки 75–80

```
76 Если (!m_dataset)
77   Записывает в m_dataset значение create(boost::unit_test::data::index_sequence_for<Args...>())
79 Возвращает *m_dataset
```

<a id="sym-1755039"></a>

## boost::unit_test::data::monomorphic::delayed_dataset::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 84 · function

```
std::unique_ptr<dataset_t> boost::unit_test::data::monomorphic::delayed_dataset::create(boost::unit_test::data::index_sequence<I...>) const
```

AST · строки 84–87

```
86 Возвращает std::unique_ptr<dataset_t>{new dataset_t(std::get<I>(m_args)...)}
```

<a id="sym-1755040"></a>

## boost::unit_test::data::make_delayed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/delayed.hpp, строка 110 · function

```
std::enable_if<monomorphic::is_dataset<dataset_t>::value,monomorphic::delayed_dataset<dataset_t,Args...>>::type boost::unit_test::data::make_delayed(Args...args)
```

AST · строки 110–113

```
112 Возвращает monomorphic::delayed_dataset<dataset_t, Args...>( std::forward<Args>(args)... )
```

<a id="sym-1755041"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 127 · function

```
std::enable_if<monomorphic::is_dataset<DataSet>::value,DataSet>::type boost::unit_test::data::make(DataSet && ds)
```

AST · строки 127–130

```
129 Возвращает std::forward<DataSet>( ds )
```

<a id="sym-1755042"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 143 · prototype

```
boost::unit_test::data::make(T && v)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755126)

<a id="sym-1755043"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 150 · prototype

```
std::enable_if<is_container_forward_iterable<C>::value,monomorphic::collection<C>>::type boost::unit_test::data::make(C && c)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755033)

<a id="sym-1755044"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 157 · prototype

```
monomorphic::array<typename boost::remove_const<T>::type> boost::unit_test::data::make(T (& a)[size])
```

[Разбор связанной реализации](symbols-1756.md#sym-1755027)

<a id="sym-1755045"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 163 · prototype

```
monomorphic::singleton<char * > boost::unit_test::data::make(char * str)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755127)

<a id="sym-1755046"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 169 · prototype

```
monomorphic::singleton<char const * > boost::unit_test::data::make(char const * str)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755128)

<a id="sym-1755047"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 176 · prototype

```
monomorphic::init_list<T> boost::unit_test::data::make(std::initializer_list<T> &&)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755100)

<a id="sym-1755048"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 188 · prototype

```
std::enable_if<!monomorphic::has_dataset<T,Args...>::value,monomorphic::init_list<T>>::type boost::unit_test::data::make(T && arg0,Args &&...args)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755101)

<a id="sym-1755049"></a>

## boost::unit_test::data::make_delayed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/fwd.hpp, строка 200 · prototype

```
std::enable_if<monomorphic::is_dataset<dataset_t>::value,monomorphic::delayed_dataset<dataset_t,Args...>>::type boost::unit_test::data::make_delayed(Args...args)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755040)

<a id="sym-1755050"></a>

## boost::unit_test::data::monomorphic::generated_by::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 55 · function

```
boost::unit_test::data::monomorphic::generated_by::iterator::iterator(Generator & gen)
```

AST · строки 55–62

```
56 Инициализирует — : m_gen( &gen )
58 Если (m_gen->capacity() > 0)
59   Вызывает m_gen->reset()
60   Операция — ++*this
```

<a id="sym-1755051"></a>

## boost::unit_test::data::monomorphic::generated_by::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 65 · function

```
sample const & boost::unit_test::data::monomorphic::generated_by::iterator::operator *() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_curr_sample
```

<a id="sym-1755052"></a>

## boost::unit_test::data::monomorphic::generated_by::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 66 · function

```
void boost::unit_test::data::monomorphic::generated_by::iterator::operator ++()
```

AST · строки 66–66

```
66 Записывает в m_curr_sample значение m_gen->next()
```

<a id="sym-1755053"></a>

## boost::unit_test::data::monomorphic::generated_by::generated_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 77 · function

```
boost::unit_test::data::monomorphic::generated_by::generated_by(Generator && G)
```

AST · строки 77–79

```
78 Инициализирует — : m_generator( std::forward<Generator>(G) )
79 Пустое тело функции.
```

<a id="sym-1755054"></a>

## boost::unit_test::data::monomorphic::generated_by::generated_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 82 · function

```
boost::unit_test::data::monomorphic::generated_by::generated_by(generated_by && rhs)
```

AST · строки 82–84

```
83 Инициализирует — : m_generator( std::forward<Generator>(rhs.m_generator) )
84 Пустое тело функции.
```

<a id="sym-1755055"></a>

## boost::unit_test::data::monomorphic::generated_by::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 87 · function

```
data::size_t boost::unit_test::data::monomorphic::generated_by::size() const
```

Возвращает результат m_generator.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает m_generator.capacity()
```

<a id="sym-1755056"></a>

## boost::unit_test::data::monomorphic::generated_by::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generate.hpp, строка 90 · function

```
iterator boost::unit_test::data::monomorphic::generated_by::begin() const
```

AST · строки 90–90

```
90 Возвращает iterator( boost::ref(const_cast<Generator&>(m_generator)) )
```

<a id="sym-1755057"></a>

## boost::unit_test::data::monomorphic::random_t::random_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 73 · function

```
boost::unit_test::data::monomorphic::random_t::random_t()
```

AST · строки 73–76

```
74 Инициализирует — : m_distribution() , m_engine( std::random_device()() )
76 Пустое тело функции.
```

<a id="sym-1755058"></a>

## boost::unit_test::data::monomorphic::random_t::random_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 77 · function

```
boost::unit_test::data::monomorphic::random_t::random_t(distr_type && d)
```

AST · строки 77–79

```
78 Инициализирует — : m_distribution( std::forward<distr_type>(d) ) , m_engine( std::random_device()() )
79 Пустое тело функции.
```

<a id="sym-1755059"></a>

## boost::unit_test::data::monomorphic::random_t::random_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 80 · function

```
boost::unit_test::data::monomorphic::random_t::random_t(engine_type && e,distr_type && d)
```

AST · строки 80–82

```
81 Инициализирует — : m_distribution( std::forward<distr_type>(d) ) , m_engine( std::forward<engine_type>(e) )
82 Пустое тело функции.
```

<a id="sym-1755060"></a>

## boost::unit_test::data::monomorphic::random_t::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 85 · function

```
data::size_t boost::unit_test::data::monomorphic::random_t::capacity() const
```

AST · строки 85–85

```
85 Возвращает BOOST_TEST_DS_INFINITE_SIZE
```

<a id="sym-1755061"></a>

## boost::unit_test::data::monomorphic::random_t::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 86 · function

```
SampleType boost::unit_test::data::monomorphic::random_t::next()
```

Возвращает результат m_distribution с аргументами  m_engine . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает m_distribution( m_engine )
```

<a id="sym-1755062"></a>

## boost::unit_test::data::monomorphic::random_t::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 90 · function

```
void boost::unit_test::data::monomorphic::random_t::reset()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1755063"></a>

## boost::unit_test::data::monomorphic::random_t::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 94 · function

```
void boost::unit_test::data::monomorphic::random_t::seed(SeedType && seed)
```

AST · строки 94–94

```
94 Вызывает m_engine.seed( std::forward<SeedType>( seed ) )
```

<a id="sym-1755064"></a>

## boost::unit_test::data::random

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 130 · function

```
monomorphic::generated_by<monomorphic::random_t<>> boost::unit_test::data::random()
```

AST · строки 130–133

```
132 Возвращает monomorphic::generated_by<monomorphic::random_t<>>( monomorphic::random_t<>() )
```

<a id="sym-1755065"></a>

## boost::unit_test::data::random

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 140 · function

```
monomorphic::generated_by<monomorphic::random_t<SampleType>> boost::unit_test::data::random(SampleType begin,SampleType end)
```

AST · строки 140–145

```
142 Операция — typedef monomorphic::random_t<SampleType> Gen;
143 Операция — typedef typename Gen::distr_type distr_type;
144 Возвращает monomorphic::generated_by<Gen>( Gen( distr_type(begin,end) ) )
```

<a id="sym-1755066"></a>

## boost::unit_test::data::random

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/random.hpp, строка 165 · function

```
monomorphic::generated_by<typename ds_detail::random_gen_type<Params>::type> boost::unit_test::data::random(Params const & params)
```

AST · строки 165–187

```
167 Операция — typedef typename ds_detail::random_gen_type<Params>::type Gen;
168 Операция — typedef typename Gen::distr_type distr_type;
169 Операция — typedef typename Gen::engine_type engine_type;
171 Объявляет — std::random_device rd;
172 Объявляет — engine_type E;
174 Если ( params.has(engine) )
175   Записывает в E значение params[engine]
177 Объявляет — distr_type D;
178 Если ( params.has(distribution) )
179   Записывает в D значение params[distribution]
181 Объявляет — Gen G( std::move(E), std::move(D) );
183 Если ( params.has(seed) )
184   Вызывает G.seed( params[seed] )
186 Возвращает monomorphic::generated_by<Gen>( std::move(G) )
```

<a id="sym-1755067"></a>

## boost::unit_test::data::monomorphic::xrange_t::xrange_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 54 · function

```
boost::unit_test::data::monomorphic::xrange_t::xrange_t(SampleType const & begin_,StepType const & step_,data::size_t size_)
```

AST · строки 54–60

```
55 Инициализирует — : m_begin( begin_ ) , m_curr( begin_ ) , m_step( step_ ) , m_index( 0 ) , m_size( size_ )
60 Пустое тело функции.
```

<a id="sym-1755068"></a>

## boost::unit_test::data::monomorphic::xrange_t::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 63 · function

```
data::size_t boost::unit_test::data::monomorphic::xrange_t::capacity() const
```

AST · строки 63–63

```
63 Возвращает m_size
```

<a id="sym-1755069"></a>

## boost::unit_test::data::monomorphic::xrange_t::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 64 · function

```
SampleType boost::unit_test::data::monomorphic::xrange_t::next()
```

AST · строки 64–75

```
66 Если ( m_index == m_size )
67   Возвращает m_curr
69 Объявляет — SampleType res = m_curr;
71 Обновляет m_curr операцией += с m_step
72 Операция — ++m_index
74 Возвращает res
```

<a id="sym-1755070"></a>

## boost::unit_test::data::monomorphic::xrange_t::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 76 · function

```
void boost::unit_test::data::monomorphic::xrange_t::reset()
```

AST · строки 76–80

```
78 Записывает в m_curr значение m_begin
79 Записывает в m_index значение 0
```

<a id="sym-1755071"></a>

## boost::unit_test::data::monomorphic::ds_detail::make_xrange::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 97 · function

```
StepType boost::unit_test::data::monomorphic::ds_detail::make_xrange::abs(StepType s,boost::true_type *)
```

AST · строки 97–97

```
97 Возвращает s
```

<a id="sym-1755072"></a>

## boost::unit_test::data::monomorphic::ds_detail::make_xrange::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 98 · function

```
StepType boost::unit_test::data::monomorphic::ds_detail::make_xrange::abs(StepType s,boost::false_type *)
```

Возвращает результат std::abs с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает std::abs(s)
```

<a id="sym-1755073"></a>

## boost::unit_test::data::monomorphic::ds_detail::make_xrange::_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 104 · function

```
generated_by<range_gen> boost::unit_test::data::monomorphic::ds_detail::make_xrange::_(Params const & params)
```

AST · строки 104–129

```
106 Объявляет — SampleType begin_val = params.has( data::begin ) ? params[data::begin] : SampleType();
107 Объявляет — optional<SampleType> end_val = params.has( data::end ) ? params[data::end] : optional<SampleType>();
108 Объявляет — StepType step_val = params.has( data::step ) ? params[data::step] : 1;
110 Вызывает BOOST_TEST_DS_ASSERT( step_val != 0, "Range step can't be zero" )
112 Объявляет — data::size_t size;
113 Если ( !end_val.is_initialized() )
114   Записывает в size значение BOOST_TEST_DS_INFINITE_SIZE
115 Иначе
116   Вызывает BOOST_TEST_DS_ASSERT( (step_val < 0) ^ (begin_val < *end_val), "Invalid step direction" )
118   Объявляет — SampleType abs_distance = step_val < 0 ? begin_val - *end_val : *end_val-begin_val;
119   Объявляет — StepType abs_step = make_xrange::abs(step_val, (typename boost::is_unsigned<StepType>::type*)0 );
120   Объявляет — std::size_t s = static_cast<std::size_t>(abs_distance/abs_step);
122   Если ( static_cast<SampleType>(s*abs_step) < abs_distance )
123     Операция — s++
125   Записывает в size значение s
128 Возвращает generated_by<range_gen>( range_gen( begin_val, step_val, size ) )
```

<a id="sym-1755074"></a>

## boost::unit_test::data::xrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 163 · function

```
monomorphic::generated_by<monomorphic::xrange_t<SampleType>> boost::unit_test::data::xrange(Params const & params)
```

AST · строки 163–166

```
165 Возвращает monomorphic::ds_detail::make_xrange<SampleType>::_( params )
```

<a id="sym-1755075"></a>

## boost::unit_test::data::xrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 173 · function

```
monomorphic::generated_by<monomorphic::xrange_t<SampleType>> boost::unit_test::data::xrange(SampleType const & end_val)
```

AST · строки 173–176

```
175 Возвращает monomorphic::ds_detail::make_xrange<SampleType>::_( data::end=end_val )
```

<a id="sym-1755076"></a>

## boost::unit_test::data::xrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 184 · function

```
enable_if_c<nfp::is_named_param_pack<Params>::value,monomorphic::generated_by<monomorphic::xrange_t<SampleType>>>::type boost::unit_test::data::xrange(SampleType const & end_val,Params const & params)
```

AST · строки 184–187

```
186 Возвращает monomorphic::ds_detail::make_xrange<SampleType>::_(( params, data::end=end_val ))
```

<a id="sym-1755077"></a>

## boost::unit_test::data::xrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 194 · function

```
monomorphic::generated_by<monomorphic::xrange_t<SampleType>> boost::unit_test::data::xrange(SampleType const & begin_val,SampleType const & end_val)
```

AST с фрагментами · строки 194–199

```
196 Возвращает monomorphic::ds_detail::make_xrange<SampleType>::_(( data::begin=begin_val, data::end=end_val ))
```

<a id="sym-1755078"></a>

## boost::unit_test::data::xrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/generators/xrange.hpp, строка 208 · function

```
monomorphic::generated_by<monomorphic::xrange_t<SampleType>> boost::unit_test::data::xrange(SampleType const & begin_val,SampleType const & end_val,StepType const & step_val)
```

AST с фрагментами · строки 208–214

```
210 Возвращает monomorphic::ds_detail::make_xrange<SampleType,StepType>::_(( data::begin=begin_val, data::end=end_val, data::step=step_val ))
```

<a id="sym-1755079"></a>

## boost::unit_test::data::monomorphic::grid::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 57 · function

```
boost::unit_test::data::monomorphic::grid::iterator::iterator(dataset1_iter iter1,DataSet2 const & ds2)
```

AST · строки 57–62

```
58 Инициализирует — : m_iter1( std::move( iter1 ) ) , m_iter2( ds2.begin() ) , m_ds2( &ds2 ) , m_ds2_pos( 0 )
62 Пустое тело функции.
```

<a id="sym-1755080"></a>

## boost::unit_test::data::monomorphic::grid::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 69 · function

```
iterator_sample boost::unit_test::data::monomorphic::grid::iterator::operator *() const
```

Возвращает результат sample_merge с аргументами  *m_iter1, *m_iter2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает sample_merge( *m_iter1, *m_iter2 )
```

<a id="sym-1755081"></a>

## boost::unit_test::data::monomorphic::grid::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 72 · function

```
void boost::unit_test::data::monomorphic::grid::iterator::operator ++()
```

AST · строки 72–82

```
74 Операция — ++m_ds2_pos
75 Если ( m_ds2_pos != m_ds2->size() )
76   Операция — ++m_iter2
77 Иначе
78   Записывает в m_ds2_pos значение 0
79   Операция — ++m_iter1
80   Записывает в m_iter2 значение std::move( m_ds2->begin() )
```

<a id="sym-1755082"></a>

## boost::unit_test::data::monomorphic::grid::grid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 96 · function

```
boost::unit_test::data::monomorphic::grid::grid(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 96–99

```
97 Инициализирует — : m_ds1( std::forward<DataSet1>( ds1 ) ) , m_ds2( std::forward<DataSet2>( ds2 ) )
99 Пустое тело функции.
```

<a id="sym-1755083"></a>

## boost::unit_test::data::monomorphic::grid::grid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 102 · function

```
boost::unit_test::data::monomorphic::grid::grid(grid && j)
```

AST · строки 102–105

```
103 Инициализирует — : m_ds1( std::forward<DataSet1>( j.m_ds1 ) ) , m_ds2( std::forward<DataSet2>( j.m_ds2 ) )
105 Пустое тело функции.
```

<a id="sym-1755084"></a>

## boost::unit_test::data::monomorphic::grid::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 108 · function

```
data::size_t boost::unit_test::data::monomorphic::grid::size() const
```

AST · строки 108–111

```
109 Вызывает BOOST_TEST_DS_ASSERT( !m_ds1.size().is_inf() && !m_ds2.size().is_inf(), "Grid axes can't have infinite size" )
110 Возвращает m_ds1.size() * m_ds2.size()
```

<a id="sym-1755085"></a>

## boost::unit_test::data::monomorphic::grid::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 112 · function

```
iterator boost::unit_test::data::monomorphic::grid::begin() const
```

AST · строки 112–112

```
112 Возвращает iterator( m_ds1.begin(), m_ds2 )
```

<a id="sym-1755086"></a>

## boost::unit_test::data::monomorphic::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 145 · function

```
boost::unit_test::data::monomorphic::operator *(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 145–148

```
147 Возвращает grid<DataSet1,DataSet2>( std::forward<DataSet1>( ds1 ), std::forward<DataSet2>( ds2 ) )
```

<a id="sym-1755087"></a>

## boost::unit_test::data::monomorphic::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 157 · function

```
boost::unit_test::data::monomorphic::operator *(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 157–160

```
159 Возвращает std::forward<DataSet1>(ds1) * data::make(std::forward<DataSet2>(ds2))
```

<a id="sym-1755088"></a>

## boost::unit_test::data::monomorphic::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/grid.hpp, строка 169 · function

```
boost::unit_test::data::monomorphic::operator *(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 169–172

```
171 Возвращает data::make(std::forward<DataSet1>(ds1)) * std::forward<DataSet2>(ds2)
```

<a id="sym-1755089"></a>

## boost::unit_test::data::monomorphic::init_list::init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 49 · function

```
boost::unit_test::data::monomorphic::init_list::init_list(std::initializer_list<T> il)
```

AST · строки 49–51

```
50 Инициализирует — : m_data( il )
51 Пустое тело функции.
```

<a id="sym-1755090"></a>

## boost::unit_test::data::monomorphic::init_list::init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 57 · function

```
boost::unit_test::data::monomorphic::init_list::init_list(Args &&...args)
```

AST · строки 57–60

```
58 Объявляет — int dummy[] = { 0, (m_data.emplace_back(std::forward<Args&&>(args)), 0)... };
59 Вызывает boost::ignore_unused(dummy)
```

<a id="sym-1755091"></a>

## boost::unit_test::data::monomorphic::init_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 64 · function

```
data::size_t boost::unit_test::data::monomorphic::init_list::size() const
```

Возвращает результат m_data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает m_data.size()
```

<a id="sym-1755092"></a>

## boost::unit_test::data::monomorphic::init_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 65 · function

```
iterator boost::unit_test::data::monomorphic::init_list::begin() const
```

Возвращает результат m_data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает m_data.begin()
```

<a id="sym-1755093"></a>

## boost::unit_test::data::monomorphic::init_list::init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 81 · function

```
boost::unit_test::data::monomorphic::init_list::init_list(std::initializer_list<bool> && il)
```

AST · строки 81–83

```
82 Инициализирует — : m_data( std::forward<std::initializer_list<bool>>( il ) )
83 Пустое тело функции.
```

<a id="sym-1755094"></a>

## boost::unit_test::data::monomorphic::init_list::init_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 89 · function

```
boost::unit_test::data::monomorphic::init_list::init_list(Args &&...args)
```

AST · строки 89–90

```
89 Инициализирует — : m_data{ args... }
90 Пустое тело функции.
```

<a id="sym-1755095"></a>

## boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::non_proxy_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 95 · function

```
boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::non_proxy_iterator(std::vector<bool>::const_iterator && it)
```

AST · строки 95–97

```
96 Инициализирует — : iterator(std::forward<std::vector<bool>::const_iterator>(it))
97 Пустое тело функции.
```

<a id="sym-1755096"></a>

## boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 99 · function

```
bool boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::operator *() const
```

AST · строки 99–101

```
100 Возвращает *iterator
```

<a id="sym-1755097"></a>

## boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 103 · function

```
non_proxy_iterator & boost::unit_test::data::monomorphic::init_list::non_proxy_iterator::operator ++()
```

Границы Ctags · строки 103–106

```
104 Операция — ++iterator
105 Возвращает *this
```

<a id="sym-1755098"></a>

## boost::unit_test::data::monomorphic::init_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 112 · function

```
data::size_t boost::unit_test::data::monomorphic::init_list::size() const
```

Возвращает результат m_data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает m_data.size()
```

<a id="sym-1755099"></a>

## boost::unit_test::data::monomorphic::init_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 113 · function

```
iterator boost::unit_test::data::monomorphic::init_list::begin() const
```

Возвращает результат m_data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает m_data.begin()
```

<a id="sym-1755100"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 133 · function

```
monomorphic::init_list<T> boost::unit_test::data::make(std::initializer_list<T> && il)
```

AST · строки 133–136

```
135 Возвращает monomorphic::init_list<T>( std::forward<std::initializer_list<T>>( il ) )
```

<a id="sym-1755101"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/initializer_list.hpp, строка 145 · function

```
std::enable_if<!monomorphic::has_dataset<T,Args...>::value,monomorphic::init_list<T>>::type boost::unit_test::data::make(T && arg0,Args &&...args)
```

AST · строки 145–148

```
147 Возвращает monomorphic::init_list<T>( std::forward<T>(arg0), std::forward<Args>( args )... )
```

<a id="sym-1755102"></a>

## boost::unit_test::data::monomorphic::join::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 63 · function

```
boost::unit_test::data::monomorphic::join::iterator::iterator(dataset1_iter && it1,dataset2_iter && it2,data::size_t first_size)
```

AST · строки 63–67

```
64 Инициализирует — : m_it1( std::move( it1 ) ) , m_it2( std::move( it2 ) ) , m_first_size( first_size )
67 Пустое тело функции.
```

<a id="sym-1755103"></a>

## boost::unit_test::data::monomorphic::join::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 71 · function

```
sample_t boost::unit_test::data::monomorphic::join::iterator::operator *() const
```

AST · строки 71–71

```
71 Возвращает m_first_size > 0 ? *m_it1 : *m_it2
```

<a id="sym-1755104"></a>

## boost::unit_test::data::monomorphic::join::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 72 · function

```
void boost::unit_test::data::monomorphic::join::iterator::operator ++()
```

AST · строки 72–72

```
72 Если ( m_first_size > 0 )
72   Операция — --m_first_size
72   Операция — ++m_it1
72 Иначе
72   Операция — ++m_it2
```

<a id="sym-1755105"></a>

## boost::unit_test::data::monomorphic::join::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 82 · function

```
boost::unit_test::data::monomorphic::join::join(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 82–85

```
83 Инициализирует — : m_ds1( std::forward<DataSet1>( ds1 ) ) , m_ds2( std::forward<DataSet2>( ds2 ) )
85 Пустое тело функции.
```

<a id="sym-1755106"></a>

## boost::unit_test::data::monomorphic::join::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 88 · function

```
boost::unit_test::data::monomorphic::join::join(join && j)
```

AST · строки 88–91

```
89 Инициализирует — : m_ds1( std::forward<DataSet1>( j.m_ds1 ) ) , m_ds2( std::forward<DataSet2>( j.m_ds2 ) )
91 Пустое тело функции.
```

<a id="sym-1755107"></a>

## boost::unit_test::data::monomorphic::join::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 94 · function

```
data::size_t boost::unit_test::data::monomorphic::join::size() const
```

AST · строки 94–94

```
94 Возвращает m_ds1.size() + m_ds2.size()
```

<a id="sym-1755108"></a>

## boost::unit_test::data::monomorphic::join::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 95 · function

```
iterator boost::unit_test::data::monomorphic::join::begin() const
```

AST · строки 95–95

```
95 Возвращает iterator( m_ds1.begin(), m_ds2.begin(), m_ds1.size() )
```

<a id="sym-1755109"></a>

## boost::unit_test::data::monomorphic::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 127 · function

```
boost::unit_test::data::monomorphic::operator +(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 127–130

```
129 Возвращает join<DataSet1,DataSet2>( std::forward<DataSet1>( ds1 ), std::forward<DataSet2>( ds2 ) )
```

<a id="sym-1755110"></a>

## boost::unit_test::data::monomorphic::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 138 · function

```
boost::unit_test::data::monomorphic::operator +(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 138–141

```
140 Возвращает std::forward<DataSet1>( ds1 ) + data::make( std::forward<DataSet2>( ds2 ) )
```

<a id="sym-1755111"></a>

## boost::unit_test::data::monomorphic::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/join.hpp, строка 149 · function

```
boost::unit_test::data::monomorphic::operator +(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 149–152

```
151 Возвращает data::make( std::forward<DataSet1>(ds1) ) + std::forward<DataSet2>( ds2 )
```

<a id="sym-1755112"></a>

## boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl_xvalues

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 45 · function

```
decltype(std::tuple<T const &> (arg)) boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl_xvalues(T const & arg,std::false_type)
```

Возвращает результат std::forward_as_tuple с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает std::forward_as_tuple(arg)
```

<a id="sym-1755113"></a>

## boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl_xvalues

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 52 · function

```
decltype(std::make_tuple (std::forward<T> (arg))) boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl_xvalues(T && arg,std::true_type)
```

AST · строки 52–55

```
54 Возвращает std::make_tuple(std::forward<T>(arg))
```

<a id="sym-1755114"></a>

## boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 59 · function

```
decltype(as_tuple_impl_xvalues (std::forward<T> (arg),typename std::is_rvalue_reference<T &&>::type ())) boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl(T && arg,std::false_type)
```

AST с фрагментами · строки 59–64

```
62 Возвращает as_tuple_impl_xvalues(std::forward<T>(arg), typename std::is_rvalue_reference<T&&>::type())
```

<a id="sym-1755115"></a>

## boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 70 · function

```
T && boost::unit_test::data::monomorphic::ds_detail::as_tuple_impl(T && arg,std::true_type)
```

AST · строки 70–72

```
71 Возвращает std::forward<T>(arg)
```

<a id="sym-1755116"></a>

## boost::unit_test::data::monomorphic::ds_detail::as_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 75 · function

```
decltype(as_tuple_impl (std::forward<T> (arg),typename ds_detail::is_tuple<T>::type ())) boost::unit_test::data::monomorphic::ds_detail::as_tuple(T && arg)
```

AST с фрагментами · строки 75–80

```
78 Возвращает as_tuple_impl(std::forward<T>(arg), typename ds_detail::is_tuple<T>::type())
```

<a id="sym-1755117"></a>

## boost::unit_test::data::monomorphic::sample_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/sample_merge.hpp, строка 88 · function

```
decltype(std::tuple_cat (ds_detail::as_tuple (std::forward<T1> (a1)),ds_detail::as_tuple (std::forward<T2> (a2)))) boost::unit_test::data::monomorphic::sample_merge(T1 && a1,T2 && a2)
```

AST · строки 88–93

```
91 Возвращает std::tuple_cat(ds_detail::as_tuple(std::forward<T1>(a1)), ds_detail::as_tuple(std::forward<T2>(a2)))
```

<a id="sym-1755118"></a>

## boost::unit_test::data::monomorphic::singleton::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 44 · function

```
boost::unit_test::data::monomorphic::singleton::iterator::iterator(singleton<T> const * owner)
```

AST · строки 44–46

```
45 Инициализирует — : m_owner( owner )
46 Пустое тело функции.
```

<a id="sym-1755119"></a>

## boost::unit_test::data::monomorphic::singleton::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 49 · function

```
sample const & boost::unit_test::data::monomorphic::singleton::iterator::operator *() const
```

Возвращает результат m_owner->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает m_owner->value()
```

<a id="sym-1755120"></a>

## boost::unit_test::data::monomorphic::singleton::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 50 · function

```
void boost::unit_test::data::monomorphic::singleton::iterator::operator ++()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1755121"></a>

## boost::unit_test::data::monomorphic::singleton::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 57 · function

```
boost::unit_test::data::monomorphic::singleton::singleton(T && value)
```

AST · строки 57–57

```
57 Инициализирует — : m_value( std::forward<T>( value ) )
57 Пустое тело функции.
```

<a id="sym-1755122"></a>

## boost::unit_test::data::monomorphic::singleton::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 60 · function

```
boost::unit_test::data::monomorphic::singleton::singleton(singleton && s)
```

AST · строки 60–60

```
60 Инициализирует — : m_value( std::forward<T>( s.m_value ) )
60 Пустое тело функции.
```

<a id="sym-1755123"></a>

## boost::unit_test::data::monomorphic::singleton::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 63 · function

```
T const & boost::unit_test::data::monomorphic::singleton::value() const
```

Границы Ctags · строки 63–63

```
63 Возвращает m_value
```

<a id="sym-1755124"></a>

## boost::unit_test::data::monomorphic::singleton::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 66 · function

```
data::size_t boost::unit_test::data::monomorphic::singleton::size() const
```

AST · строки 66–66

```
66 Возвращает 1
```

<a id="sym-1755125"></a>

## boost::unit_test::data::monomorphic::singleton::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 67 · function

```
iterator boost::unit_test::data::monomorphic::singleton::begin() const
```

Возвращает результат iterator с аргументами  this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает iterator( this )
```

<a id="sym-1755126"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 91 · function

```
boost::unit_test::data::make(T && v)
```

AST · строки 91–94

```
93 Возвращает monomorphic::singleton<T>( std::forward<T>( v ) )
```

<a id="sym-1755127"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 100 · function

```
monomorphic::singleton<char * > boost::unit_test::data::make(char * str)
```

AST · строки 100–103

```
102 Возвращает monomorphic::singleton<char*>( std::move(str) )
```

<a id="sym-1755128"></a>

## boost::unit_test::data::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/singleton.hpp, строка 109 · function

```
monomorphic::singleton<char const * > boost::unit_test::data::make(char const * str)
```

AST · строки 109–112

```
111 Возвращает monomorphic::singleton<char const*>( std::move(str) )
```

<a id="sym-1755129"></a>

## boost::unit_test::data::monomorphic::zip::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 55 · function

```
boost::unit_test::data::monomorphic::zip::iterator::iterator(dataset1_iter iter1,dataset2_iter iter2)
```

AST · строки 55–58

```
56 Инициализирует — : m_iter1( std::move( iter1 ) ) , m_iter2( std::move( iter2 ) )
58 Пустое тело функции.
```

<a id="sym-1755130"></a>

## boost::unit_test::data::monomorphic::zip::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 65 · function

```
iterator_sample boost::unit_test::data::monomorphic::zip::iterator::operator *() const
```

Возвращает результат sample_merge с аргументами  *m_iter1, *m_iter2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает sample_merge( *m_iter1, *m_iter2 )
```

<a id="sym-1755131"></a>

## boost::unit_test::data::monomorphic::zip::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 68 · function

```
void boost::unit_test::data::monomorphic::zip::iterator::operator ++()
```

AST · строки 68–68

```
68 Операция — ++m_iter1
68 Операция — ++m_iter2
```

<a id="sym-1755132"></a>

## boost::unit_test::data::monomorphic::zip::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 79 · function

```
boost::unit_test::data::monomorphic::zip::zip(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 79–83

```
80 Инициализирует — : m_ds1( std::forward<DataSet1>( ds1 ) ) , m_ds2( std::forward<DataSet2>( ds2 ) )
83 Пустое тело функции.
```

<a id="sym-1755133"></a>

## boost::unit_test::data::monomorphic::zip::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 86 · function

```
boost::unit_test::data::monomorphic::zip::zip(zip && j)
```

AST · строки 86–90

```
87 Инициализирует — : m_ds1( std::forward<DataSet1>( j.m_ds1 ) ) , m_ds2( std::forward<DataSet2>( j.m_ds2 ) )
90 Пустое тело функции.
```

<a id="sym-1755134"></a>

## boost::unit_test::data::monomorphic::zip::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 93 · function

```
data::size_t boost::unit_test::data::monomorphic::zip::size() const
```

Возвращает результат zip_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает zip_size()
```

<a id="sym-1755135"></a>

## boost::unit_test::data::monomorphic::zip::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 94 · function

```
iterator boost::unit_test::data::monomorphic::zip::begin() const
```

AST · строки 94–94

```
94 Возвращает iterator( m_ds1.begin(), m_ds2.begin() )
```

<a id="sym-1755136"></a>

## boost::unit_test::data::monomorphic::zip::zip_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 104 · function

```
data::size_t boost::unit_test::data::monomorphic::zip::zip_size() const
```

AST · строки 104–119

```
106 Объявляет — data::size_t ds1_size = m_ds1.size();
107 Объявляет — data::size_t ds2_size = m_ds2.size();
109 Если ( ds1_size == ds2_size )
110   Возвращает ds1_size
112 Если ( ds1_size == 1 || ds1_size.is_inf() )
113   Возвращает ds2_size
115 Если ( ds2_size == 1 || ds2_size.is_inf() )
116   Возвращает ds1_size
118 Вызывает BOOST_TEST_DS_ERROR( "Can't zip datasets of different sizes" )
```

<a id="sym-1755137"></a>

## boost::unit_test::data::monomorphic::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 147 · function

```
boost::unit_test::data::monomorphic::operator ^(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 147–152

```
149 Возвращает zip<DataSet1,DataSet2>( std::forward<DataSet1>( ds1 ), std::forward<DataSet2>( ds2 )/*, ds_detail::zip_size( ds1, ds2 )*/ )
```

<a id="sym-1755138"></a>

## boost::unit_test::data::monomorphic::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 161 · function

```
boost::unit_test::data::monomorphic::operator ^(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 161–164

```
163 Возвращает std::forward<DataSet1>( ds1 ) ^ data::make( std::forward<DataSet2>( ds2 ) )
```

<a id="sym-1755139"></a>

## boost::unit_test::data::monomorphic::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/monomorphic/zip.hpp, строка 173 · function

```
boost::unit_test::data::monomorphic::operator ^(DataSet1 && ds1,DataSet2 && ds2)
```

AST · строки 173–176

```
175 Возвращает data::make( std::forward<DataSet1>( ds1 ) ) ^ std::forward<DataSet2>( ds2 )
```

<a id="sym-1755140"></a>

## boost::unit_test::data::size_t::dummy::nonnull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 36 · function

```
void boost::unit_test::data::size_t::dummy::nonnull()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1755141"></a>

## boost::unit_test::data::size_t::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 40 · function

```
boost::unit_test::data::size_t::size_t(std::size_t s=0)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1755142"></a>

## boost::unit_test::data::size_t::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 41 · function

```
boost::unit_test::data::size_t::size_t(bool)
```

AST · строки 41–41

```
41 Инициализирует — : m_value( 0 ), m_infinity( true )
41 Пустое тело функции.
```

<a id="sym-1755143"></a>

## boost::unit_test::data::size_t::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 43 · function

```
boost::unit_test::data::size_t::size_t(T v)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1755144"></a>

## boost::unit_test::data::size_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 46 · function

```
std::size_t boost::unit_test::data::size_t::value() const
```

AST · строки 46–46

```
46 Возвращает m_value
```

<a id="sym-1755145"></a>

## boost::unit_test::data::size_t::is_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 47 · function

```
bool boost::unit_test::data::size_t::is_inf() const
```

AST · строки 47–47

```
47 Возвращает m_infinity
```

<a id="sym-1755146"></a>

## boost::unit_test::data::size_t::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 48 · function

```
boost::unit_test::data::size_t::operator safe_bool() const
```

Границы Ctags · строки 48–48

```
48 Возвращает is_inf() || m_value != 0 ? &dummy::nonnull : 0
```

<a id="sym-1755147"></a>

## boost::unit_test::data::size_t::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 51 · function

```
data::size_t boost::unit_test::data::size_t::operator --()
```

AST · строки 51–51

```
51 Если ( !is_inf() )
51   Операция — m_value--
51 Возвращает *this
```

<a id="sym-1755148"></a>

## boost::unit_test::data::size_t::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 52 · function

```
data::size_t boost::unit_test::data::size_t::operator --(int)
```

AST · строки 52–52

```
52 Объявляет — data::size_t res(*this);
52 Если ( !is_inf() )
52   Операция — m_value--
52 Возвращает res
```

<a id="sym-1755149"></a>

## boost::unit_test::data::size_t::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 53 · function

```
data::size_t boost::unit_test::data::size_t::operator ++()
```

AST · строки 53–53

```
53 Если ( !is_inf() )
53   Операция — m_value++
53 Возвращает *this
```

<a id="sym-1755150"></a>

## boost::unit_test::data::size_t::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 54 · function

```
data::size_t boost::unit_test::data::size_t::operator ++(int)
```

AST · строки 54–54

```
54 Объявляет — data::size_t res(*this);
54 Если ( !is_inf() )
54   Операция — m_value++
54 Возвращает res
```

<a id="sym-1755151"></a>

## boost::unit_test::data::size_t::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 57 · function

```
data::size_t & boost::unit_test::data::size_t::operator +=(std::size_t rhs)
```

Границы Ctags · строки 57–57

```
57 Если ( !is_inf() )
57   Обновляет m_value операцией += с rhs
57 Возвращает *this
```

<a id="sym-1755152"></a>

## boost::unit_test::data::size_t::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 58 · function

```
data::size_t & boost::unit_test::data::size_t::operator +=(data::size_t rhs)
```

Границы Ctags · строки 58–67

```
60 Если ( !is_inf() )
61   Если ( rhs.is_inf() )
62     Записывает в *this значение rhs
63   Иначе
64     Обновляет m_value операцией += с rhs.value()
66 Возвращает *this
```

<a id="sym-1755153"></a>

## boost::unit_test::data::size_t::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 68 · function

```
data::size_t & boost::unit_test::data::size_t::operator -=(std::size_t rhs)
```

Границы Ctags · строки 68–68

```
68 Если ( !is_inf() )
68   Обновляет m_value операцией -= с rhs
68 Возвращает *this
```

<a id="sym-1755154"></a>

## boost::unit_test::data::size_t::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 69 · function

```
data::size_t & boost::unit_test::data::size_t::operator -=(data::size_t rhs)
```

Границы Ctags · строки 69–78

```
71 Если ( !is_inf() )
72   Если ( value() < rhs.value() )
73     Записывает в m_value значение 0
74   Иначе
75     Обновляет m_value операцией -= с rhs.value()
77 Возвращает *this
```

<a id="sym-1755155"></a>

## boost::unit_test::data::__anon88811c130111::BOOST_TEST_DS_INFINITE_SIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 86 · prototype

```
const data::size_t boost::unit_test::data::__anon88811c130111::BOOST_TEST_DS_INFINITE_SIZE(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755156"></a>

## boost::unit_test::data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 91 · function

```
bool boost::unit_test::data::operator >(data::size_t lhs,std::size_t rhs)
```

AST · строки 91–91

```
91 Возвращает lhs.is_inf() || (lhs.value() > rhs)
```

<a id="sym-1755157"></a>

## boost::unit_test::data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 92 · function

```
bool boost::unit_test::data::operator >(std::size_t lhs,data::size_t rhs)
```

AST · строки 92–92

```
92 Возвращает !rhs.is_inf() && (lhs > rhs.value())
```

<a id="sym-1755158"></a>

## boost::unit_test::data::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 93 · function

```
bool boost::unit_test::data::operator >(data::size_t lhs,data::size_t rhs)
```

AST · строки 93–93

```
93 Возвращает lhs.is_inf() ^ rhs.is_inf() ? lhs.is_inf() : lhs.value() > rhs.value()
```

<a id="sym-1755159"></a>

## boost::unit_test::data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 95 · function

```
bool boost::unit_test::data::operator >=(data::size_t lhs,std::size_t rhs)
```

AST · строки 95–95

```
95 Возвращает lhs.is_inf() || (lhs.value() >= rhs)
```

<a id="sym-1755160"></a>

## boost::unit_test::data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 96 · function

```
bool boost::unit_test::data::operator >=(std::size_t lhs,data::size_t rhs)
```

AST · строки 96–96

```
96 Возвращает !rhs.is_inf() && (lhs >= rhs.value())
```

<a id="sym-1755161"></a>

## boost::unit_test::data::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 97 · function

```
bool boost::unit_test::data::operator >=(data::size_t lhs,data::size_t rhs)
```

AST · строки 97–97

```
97 Возвращает lhs.is_inf() ^ rhs.is_inf() ? lhs.is_inf() : lhs.value() >= rhs.value()
```

<a id="sym-1755162"></a>

## boost::unit_test::data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 99 · function

```
bool boost::unit_test::data::operator <(data::size_t lhs,std::size_t rhs)
```

AST · строки 99–99

```
99 Возвращает !lhs.is_inf() && (lhs.value() < rhs)
```

<a id="sym-1755163"></a>

## boost::unit_test::data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 100 · function

```
bool boost::unit_test::data::operator <(std::size_t lhs,data::size_t rhs)
```

AST · строки 100–100

```
100 Возвращает rhs.is_inf() || (lhs < rhs.value())
```

<a id="sym-1755164"></a>

## boost::unit_test::data::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 101 · function

```
bool boost::unit_test::data::operator <(data::size_t lhs,data::size_t rhs)
```

AST · строки 101–101

```
101 Возвращает lhs.is_inf() ^ rhs.is_inf() ? rhs.is_inf() : lhs.value() < rhs.value()
```

<a id="sym-1755165"></a>

## boost::unit_test::data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 103 · function

```
bool boost::unit_test::data::operator <=(data::size_t lhs,std::size_t rhs)
```

AST · строки 103–103

```
103 Возвращает !lhs.is_inf() && (lhs.value() <= rhs)
```

<a id="sym-1755166"></a>

## boost::unit_test::data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 104 · function

```
bool boost::unit_test::data::operator <=(std::size_t lhs,data::size_t rhs)
```

AST · строки 104–104

```
104 Возвращает rhs.is_inf() || (lhs <= rhs.value())
```

<a id="sym-1755167"></a>

## boost::unit_test::data::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 105 · function

```
bool boost::unit_test::data::operator <=(data::size_t lhs,data::size_t rhs)
```

AST · строки 105–105

```
105 Возвращает lhs.is_inf() ^ rhs.is_inf() ? rhs.is_inf() : lhs.value() <= rhs.value()
```

<a id="sym-1755168"></a>

## boost::unit_test::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 107 · function

```
bool boost::unit_test::data::operator ==(data::size_t lhs,std::size_t rhs)
```

AST · строки 107–107

```
107 Возвращает !lhs.is_inf() && (lhs.value() == rhs)
```

<a id="sym-1755169"></a>

## boost::unit_test::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 108 · function

```
bool boost::unit_test::data::operator ==(std::size_t lhs,data::size_t rhs)
```

AST · строки 108–108

```
108 Возвращает !rhs.is_inf() && (lhs == rhs.value())
```

<a id="sym-1755170"></a>

## boost::unit_test::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 109 · function

```
bool boost::unit_test::data::operator ==(data::size_t lhs,data::size_t rhs)
```

AST · строки 109–109

```
109 Возвращает !(lhs.is_inf() ^ rhs.is_inf()) && lhs.value() == rhs.value()
```

<a id="sym-1755171"></a>

## boost::unit_test::data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 111 · function

```
bool boost::unit_test::data::operator !=(data::size_t lhs,std::size_t rhs)
```

AST · строки 111–111

```
111 Возвращает lhs.is_inf() || (lhs.value() != rhs)
```

<a id="sym-1755172"></a>

## boost::unit_test::data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 112 · function

```
bool boost::unit_test::data::operator !=(std::size_t lhs,data::size_t rhs)
```

AST · строки 112–112

```
112 Возвращает rhs.is_inf() || (lhs != rhs.value())
```

<a id="sym-1755173"></a>

## boost::unit_test::data::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 113 · function

```
bool boost::unit_test::data::operator !=(data::size_t lhs,data::size_t rhs)
```

AST · строки 113–113

```
113 Возвращает lhs.is_inf() ^ rhs.is_inf() || lhs.value() != rhs.value()
```

<a id="sym-1755174"></a>

## boost::unit_test::data::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 115 · function

```
data::size_t boost::unit_test::data::operator +(data::size_t lhs,std::size_t rhs)
```

AST · строки 115–115

```
115 Возвращает lhs.is_inf() ? lhs : data::size_t( lhs.value()+rhs )
```

<a id="sym-1755175"></a>

## boost::unit_test::data::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 116 · function

```
data::size_t boost::unit_test::data::operator +(std::size_t lhs,data::size_t rhs)
```

AST · строки 116–116

```
116 Возвращает rhs.is_inf() ? rhs : data::size_t( lhs+rhs.value() )
```

<a id="sym-1755176"></a>

## boost::unit_test::data::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 117 · function

```
data::size_t boost::unit_test::data::operator +(data::size_t lhs,data::size_t rhs)
```

AST · строки 117–117

```
117 Возвращает lhs.is_inf() || rhs.is_inf() ? data::size_t(true) : data::size_t( lhs.value()+rhs.value() )
```

<a id="sym-1755177"></a>

## boost::unit_test::data::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 119 · function

```
data::size_t boost::unit_test::data::operator *(data::size_t lhs,std::size_t rhs)
```

AST · строки 119–119

```
119 Возвращает lhs.is_inf() ? lhs : data::size_t( lhs.value()*rhs )
```

<a id="sym-1755178"></a>

## boost::unit_test::data::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 120 · function

```
data::size_t boost::unit_test::data::operator *(std::size_t lhs,data::size_t rhs)
```

AST · строки 120–120

```
120 Возвращает rhs.is_inf() ? rhs : data::size_t( lhs*rhs.value() )
```

<a id="sym-1755179"></a>

## boost::unit_test::data::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 121 · function

```
data::size_t boost::unit_test::data::operator *(data::size_t lhs,data::size_t rhs)
```

AST · строки 121–121

```
121 Возвращает lhs.is_inf() || rhs.is_inf() ? data::size_t(true) : data::size_t( lhs.value()*rhs.value() )
```

<a id="sym-1755180"></a>

## boost::unit_test::data::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/size.hpp, строка 127 · function

```
std::basic_ostream<CharT1,Tr> & boost::unit_test::data::operator <<(std::basic_ostream<CharT1,Tr> & os,data::size_t const & s)
```

AST · строки 127–135

```
129 Если ( s.is_inf() )
130   Операция — os << "infinity"
131 Иначе
132   Операция — os << s.value()
134 Возвращает os
```

<a id="sym-1755181"></a>

## boost::unit_test::data::ds_detail::seed::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 66 · function

```
data::result_of::make<DataSet>::type boost::unit_test::data::ds_detail::seed::operator ->*(DataSet && ds) const
```

AST · строки 66–69

```
68 Возвращает data::make( std::forward<DataSet>( ds ) )
```

<a id="sym-1755182"></a>

## boost::unit_test::data::ds_detail::parameter_holder::parameter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 84 · function

```
boost::unit_test::data::ds_detail::parameter_holder::parameter_holder(T && value_)
```

AST · строки 84–86

```
85 Инициализирует — : value(std::make_shared<T>(std::move(value_)))
86 Пустое тело функции.
```

<a id="sym-1755183"></a>

## boost::unit_test::data::ds_detail::parameter_holder::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 88 · function

```
boost::unit_test::data::ds_detail::parameter_holder::operator T const&() const
```

Границы Ctags · строки 88–90

```
89 Возвращает *value
```

<a id="sym-1755184"></a>

## boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 95 · function

```
parameter_holder<typename std::remove_reference<T>::type> boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper_impl(T && value,boost::false_type)
```

AST · строки 95–97

```
96 Возвращает parameter_holder<typename std::remove_reference<T>::type>(std::forward<T>(value))
```

<a id="sym-1755185"></a>

## boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 100 · function

```
T && boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper_impl(T && value,boost::true_type)
```

Границы Ctags · строки 100–102

```
101 Возвращает std::forward<T>(value)
```

<a id="sym-1755186"></a>

## boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 105 · function

```
decltype(boost_bind_rvalue_holder_helper_impl (std::forward<T> (value),typename boost::is_copy_constructible<typename std::remove_reference<T>::type>::type ())) boost::unit_test::data::ds_detail::boost_bind_rvalue_holder_helper(T && value)
```

AST с фрагментами · строки 105–114

```
111 Возвращает boost_bind_rvalue_holder_helper_impl( std::forward<T>(value), typename boost::is_copy_constructible<typename std::remove_reference<T>::type>::type())
```

<a id="sym-1755187"></a>

## boost::unit_test::data::ds_detail::test_case_gen::test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 128 · function

```
boost::unit_test::data::ds_detail::test_case_gen::test_case_gen(const_string tc_name,const_string tc_file,std::size_t tc_line,DataSet && ds)
```

AST · строки 128–135

```
129 Инициализирует — : m_dataset( std::forward<DataSet>( ds ) ) , m_generated( false ) , m_tc_name( ut_detail::normalize_test_case_name( tc_name ) ) , m_tc_file( tc_file ) , m_tc_line( tc_line ) , m_tc_index( 0 )
135 Пустое тело функции.
```

<a id="sym-1755188"></a>

## boost::unit_test::data::ds_detail::test_case_gen::test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 136 · function

```
boost::unit_test::data::ds_detail::test_case_gen::test_case_gen(test_case_gen && gen)
```

AST · строки 136–144

```
137 Инициализирует — : m_dataset( std::move( gen.m_dataset ) ) , m_generated( gen.m_generated ) , m_tc_name( gen.m_tc_name ) , m_tc_file( gen.m_tc_file ) , m_tc_line( gen.m_tc_line ) , m_tc_index( gen.m_tc_index ) , m_test_cases( std::move(gen.m_test_cases) )
144 Пустое тело функции.
```

<a id="sym-1755189"></a>

## boost::unit_test::data::ds_detail::test_case_gen::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 157 · function

```
test_unit * boost::unit_test::data::ds_detail::test_case_gen::next() const
```

AST · строки 157–171

```
159 Если (!m_generated)
160   Вызывает data::for_each_sample( m_dataset, *this )
161   Записывает в m_generated значение true
164 Если ( m_test_cases.empty() )
165   Возвращает 0
167 Объявляет — test_unit* res = m_test_cases.front();
168 Вызывает m_test_cases.pop_front()
170 Возвращает res
```

<a id="sym-1755190"></a>

## boost::unit_test::data::ds_detail::test_case_gen::genTestCaseName

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 201 · function

```
std::string boost::unit_test::data::ds_detail::test_case_gen::genTestCaseName() const
```

AST · строки 201–204

```
203 Возвращает "_" + utils::string_cast(m_tc_index++)
```

<a id="sym-1755191"></a>

## boost::unit_test::data::ds_detail::make_test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 221 · function

```
boost::shared_ptr<test_unit_generator> boost::unit_test::data::ds_detail::make_test_case_gen(const_string tc_name,const_string tc_file,std::size_t tc_line,DataSet && ds)
```

AST · строки 221–224

```
223 Возвращает boost::shared_ptr<test_unit_generator>(new test_case_gen<TestCase,DataSet>( tc_name, tc_file, tc_line, std::forward<DataSet>(ds) ))
```

<a id="sym-1755192"></a>

## boost::unit_test::data::ds_detail::make_test_case_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/data/test_case.hpp, строка 228 · function

```
test_case_gen<TestCase,DataSet> boost::unit_test::data::ds_detail::make_test_case_gen(const_string tc_name,const_string tc_file,std::size_t tc_line,DataSet const & ds)
```

AST · строки 228–231

```
230 Возвращает test_case_gen<TestCase,DataSet>( tc_name, tc_file, tc_line, ds )
```

<a id="sym-1755193"></a>

## boost::debug::under_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 54 · prototype

```
bool BOOST_TEST_DECL boost::debug::under_debugger()
```

Комментарий исходника

```
@returns true if current process is under debugger. False otherwise
************************************************************************** //
```

<a id="sym-1755194"></a>

## boost::debug::debugger_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 60 · prototype

```
void BOOST_TEST_DECL boost::debug::debugger_break()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 927](symbols-1756.md#sym-1755298)

<a id="sym-1755195"></a>

## boost::debug::set_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 94 · prototype

```
std::string BOOST_TEST_DECL boost::debug::set_debugger(unit_test::const_string dbg_id,dbg_starter s=dbg_starter ())
```

Комментарий исходника

```
There are  many different debuggers available for different platforms. Some of them also can be used in a different setups/configuratins.
For example, gdb can be used in plain text mode, inside ddd, inside (x)emacs or in a separate xterm window.
Boost.Test identifies each configuration with unique string.
Also different debuggers configurations require different routines which is specifically tailored to start that debugger configuration.
Boost.Test comes with set of predefined configuration names and corresponding routines for these configurations:
- TODO

You can use this routine to select which one of the predefined debugger configurations to use in which case you do not need to provide starter
routine (the one provided by Boost.Test will be used). You can also use this routine to select your own debugger by providing unique configuration
id and starter routine for this configuration.

@param[in] dbg_id   Unique id for debugger configuration (for example, gdb)
@param[in] s        Optional starter routine for selected configuration (use only you want to define your own configuration)
@returns            Id of previously selected debugger configuration
```

<a id="sym-1755196"></a>

## boost::debug::attach_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 106 · prototype

```
bool BOOST_TEST_DECL boost::debug::attach_debugger(bool break_or_continue=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755197"></a>

## boost::debug::detect_memory_leaks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 118 · prototype

```
void BOOST_TEST_DECL boost::debug::detect_memory_leaks(bool on_off,unit_test::const_string report_file=unit_test::const_string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1755198"></a>

## boost::debug::break_memory_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/debug.hpp, строка 129 · prototype

```
void BOOST_TEST_DECL boost::debug::break_memory_alloc(long mem_alloc_order_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755199"></a>

## boost::unit_test::ut_detail::test_id_2_unit_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/detail/global_typedef.hpp, строка 72 · function

```
test_unit_type boost::unit_test::ut_detail::test_id_2_unit_type(test_unit_id id)
```

AST · строки 72–75

```
74 Возвращает (id & 0xFFFF0000) != 0 ? TUT_CASE : TUT_SUITE
```

<a id="sym-1755200"></a>

## boost::unit_test::ut_detail::test_unit_id_restore::test_unit_id_restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/detail/global_typedef.hpp, строка 79 · function

```
boost::unit_test::ut_detail::test_unit_id_restore::test_unit_id_restore(test_unit_id & to_restore_,test_unit_id new_value)
```

AST · строки 79–83

```
80 Инициализирует — : to_restore(to_restore_) , bkup(to_restore_)
82 Записывает в to_restore значение new_value
```

<a id="sym-1755201"></a>

## boost::unit_test::ut_detail::test_unit_id_restore::~test_unit_id_restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/detail/global_typedef.hpp, строка 84 · function

```
boost::unit_test::ut_detail::test_unit_id_restore::~test_unit_id_restore()
```

Выполняет присваивание to_restore из bkup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–86

```
85 Записывает в to_restore значение bkup
```

<a id="sym-1755202"></a>

## boost::unit_test::ut_detail::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/detail/throw_exception.hpp, строка 36 · function

```
BOOST_NORETURN void boost::unit_test::ut_detail::throw_exception(E const &)
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает abort()
```

<a id="sym-1755203"></a>

## boost::detail::translator_holder_base::translator_holder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 189 · function

```
boost::detail::translator_holder_base::translator_holder_base(translator_holder_base_ptr next,const_string tag)
```

AST · строки 189–193

```
190 Инициализирует — : m_next( next ) , m_tag( std::string() + tag )
192 Пустое тело функции.
```

<a id="sym-1755204"></a>

## boost::detail::translator_holder_base::~translator_holder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 196 · function

```
boost::detail::translator_holder_base::~translator_holder_base()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1755205"></a>

## boost::detail::translator_holder_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 200 · prototype

```
int boost::detail::translator_holder_base::operator ()(boost::function<int ()> const & F)
```

Явное объявление · строки 200–200

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1755206"></a>

## boost::detail::translator_holder_base::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 203 · function

```
translator_holder_base_ptr boost::detail::translator_holder_base::erase(translator_holder_base_ptr this_,const_string tag)
```

AST · строки 203–209

```
205 Если ( m_next )
206   Записывает в m_next значение m_next->erase( m_next, tag )
208 Возвращает m_tag == tag ? m_next : this_
```

<a id="sym-1755207"></a>

## boost::detail::translator_holder_base::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 211 · prototype

```
translator_holder_base_ptr boost::detail::translator_holder_base::erase(translator_holder_base_ptr this_,std::type_info const &)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755208"></a>

## boost::detail::translator_holder_base::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 213 · function

```
translator_holder_base_ptr boost::detail::translator_holder_base::erase(translator_holder_base_ptr this_,boost::type<ExceptionType> * =0)
```

AST · строки 213–219

```
215 Если ( m_next )
216   Записывает в m_next значение m_next->erase<ExceptionType>( m_next )
218 Возвращает erase( this_, typeid(ExceptionType) )
```

<a id="sym-1755209"></a>

## boost::execution_exception::location::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 273 · prototype

```
boost::execution_exception::location::location(char const * file_name=0,size_t line_num=0,char const * func=0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755370)

<a id="sym-1755210"></a>

## boost::execution_exception::location::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 274 · prototype

```
boost::execution_exception::location::location(const_string file_name,size_t line_num=0,char const * func=0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755371)

<a id="sym-1755211"></a>

## boost::execution_exception::execution_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 288 · prototype

```
boost::execution_exception::execution_exception(error_code ec,const_string what_msg,location const & location)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755369)

Комментарий исходника

```
@param[in] ec           error code
@param[in] what_msg     error message
@param[in] location     error location
```

<a id="sym-1755212"></a>

## boost::execution_exception::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 293 · function

```
error_code boost::execution_exception::code() const
```

AST · строки 293–293

```
293 Возвращает m_error_code
```

<a id="sym-1755213"></a>

## boost::execution_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 295 · function

```
const_string boost::execution_exception::what() const
```

AST · строки 295–295

```
295 Возвращает m_what
```

<a id="sym-1755214"></a>

## boost::execution_exception::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 297 · function

```
location const & boost::execution_exception::where() const
```

Границы Ctags · строки 297–297

```
297 Возвращает m_location
```

<a id="sym-1755215"></a>

## boost::execution_monitor::execution_monitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 322 · prototype

```
boost::execution_monitor::execution_monitor()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755363)

Комментарий исходника

```
Default constructor initializes all execution monitor properties
```

<a id="sym-1755216"></a>

## boost::execution_monitor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 371 · prototype

```
int boost::execution_monitor::execute(boost::function<int ()> const & F)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755364)

Комментарий исходника

```
@brief Execution monitor entry point for functions returning integer value

This method executes supplied function F inside a try/catch block and also may include other unspecified platform dependent error detection code.

This method throws an execution_exception on an uncaught C++ exception, a hardware or software signal, trap, or other user exception.

@note execute() doesn't consider it an error for F to return a non-zero value.
@param[in] F  Function to monitor
@returns  value returned by function call F().
@see vexecute
```

<a id="sym-1755217"></a>

## boost::execution_monitor::vexecute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 378 · prototype

```
void boost::execution_monitor::vexecute(boost::function<void ()> const & F)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755367)

Комментарий исходника

```
@brief Execution monitor entry point for functions returning void

This method is semantically identical to execution_monitor::execute, but doesn't produce any result code.
@param[in] F  Function to monitor
@see execute
```

<a id="sym-1755218"></a>

## boost::execution_monitor::register_exception_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 400 · prototype

```
void boost::execution_monitor::register_exception_translator(ExceptionTranslator const & tr,const_string tag=const_string (),boost::type<ExceptionType> * =0)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755225)

Комментарий исходника

```
This method template registers a translator for an exception type specified as a first template argument. For example
@code
void myExceptTr( MyException const& ex ) { /*do something with the exception here*/}
em.register_exception_translator<MyException>( myExceptTr );
@endcode
The translator should be any unary function/functor object which accepts MyException const&. This can be free standing function
or bound class method. The second argument is an optional string tag you can associate with this translator routine. The only reason
to specify the tag is if you plan to erase the translator eventually. This can be useful in scenario when you reuse the same
execution_monitor instance to monitor different routines and need to register a translator specific to the routine being monitored.
While it is possible to erase the translator based on an exception type it was registered for, tag string provides simpler way of doing this.
@tparam ExceptionType type of the exception we register a translator for
@tparam ExceptionTranslator type of the translator we register for this exception
@param[in] tr         translator function object with the signature <em> void (ExceptionType const&)</em>
@param[in] tag        tag associated with this translator
```

<a id="sym-1755219"></a>

## boost::execution_monitor::erase_exception_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 406 · function

```
void boost::execution_monitor::erase_exception_translator(const_string tag)
```

AST · строки 406–409

```
408 Записывает в m_custom_translators значение m_custom_translators->erase( m_custom_translators, tag )
```

<a id="sym-1755220"></a>

## boost::execution_monitor::erase_exception_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 415 · function

```
void boost::execution_monitor::erase_exception_translator(boost::type<ExceptionType> * =0)
```

Границы Ctags · строки 415–418

```
417 Записывает в m_custom_translators значение m_custom_translators->erase<ExceptionType>( m_custom_translators )
```

<a id="sym-1755221"></a>

## boost::execution_monitor::catch_signals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 424 · prototype

```
int boost::execution_monitor::catch_signals(boost::function<int ()> const & F)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1756.md#sym-1755348) · [вариант 2](symbols-1756.md#sym-1755360) · [вариант 3](symbols-1756.md#sym-1755362)

Комментарий исходника

```
implementation helpers
```

<a id="sym-1755222"></a>

## boost::detail::translator_holder::translator_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 441 · function

```
boost::detail::translator_holder::translator_holder(ExceptionTranslator const & tr,translator_holder_base_ptr & next,const_string tag=const_string ())
```

AST · строки 441–442

```
442 Инициализирует — : translator_holder_base( next, tag ), m_translator( tr )
442 Пустое тело функции.
```

<a id="sym-1755223"></a>

## boost::detail::translator_holder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 445 · function

```
int boost::detail::translator_holder::operator ()(boost::function<int ()> const & F)
```

Границы Ctags с фрагментами · строки 445–454

```
447 Операция — BOOST_TEST_I_TRY { return m_next ? (*m_next)( F ) : F()
```

<a id="sym-1755224"></a>

## boost::detail::translator_holder::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 456 · function

```
translator_holder_base_ptr boost::detail::translator_holder::erase(translator_holder_base_ptr this_,std::type_info const & ti)
```

AST · строки 456–459

```
458 Возвращает ti == typeid(ExceptionType) ? m_next : this_
```

<a id="sym-1755225"></a>

## boost::execution_monitor::register_exception_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 471 · function

```
void boost::execution_monitor::register_exception_translator(ExceptionTranslator const & tr,const_string tag,boost::type<ExceptionType> *)
```

AST · строки 471–475

```
473 Вызывает m_custom_translators.reset( new detail::translator_holder<ExceptionType,ExceptionTranslator>( tr, m_custom_translators, tag ) )
```

<a id="sym-1755226"></a>

## boost::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 491 · prototype

```
boost::system_error::system_error(char const * exp)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755368)

Комментарий исходника

```
Constructor
```

<a id="sym-1755227"></a>

## boost::fpe::enable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 570 · prototype

```
unsigned BOOST_TEST_DECL boost::fpe::enable(unsigned mask)
```

Комментарий исходника

```
return the previous set of enabled exceptions when successful, and BOOST_FPE_INV otherwise
```

<a id="sym-1755228"></a>

## boost::fpe::disable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/execution_monitor.hpp, строка 571 · prototype

```
unsigned BOOST_TEST_DECL boost::fpe::disable(unsigned mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755229"></a>

## boost::unit_test::framework::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 62 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::init(init_unit_test_func init_func,int argc,char * argv[])
```

Комментарий исходника

```
@brief This function performs initialization of the framework mono-state.

It needs to be called every time before the test is started.
@param[in] init_func test module initialization routine
@param[in] argc command line arguments collection
@param[in] argv command line arguments collection
```

<a id="sym-1755230"></a>

## boost::unit_test::framework::finalize_setup_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 67 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::finalize_setup_phase(test_unit_id tu=INV_TEST_UNIT_ID)
```

Комментарий исходника

```
This function applies all the decorators and figures out default run status. This argument facilitates an
ability of the test cases to prepare some other test units (primarily used internally for self testing).
@param[in] tu Optional id of the test unit representing root of test tree. If absent, master test suite is used
```

<a id="sym-1755231"></a>

## boost::unit_test::framework::test_in_progress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 70 · prototype

```
BOOST_TEST_DECL bool boost::unit_test::framework::test_in_progress()
```

Комментарий исходника

```
This function returns true when testing is in progress (setup is finished).
```

<a id="sym-1755232"></a>

## boost::unit_test::framework::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 75 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::shutdown()
```

Комментарий исходника

```
This function shuts down the framework and clears up its mono-state.

It needs to be at the very end of test module execution
```

<a id="sym-1755233"></a>

## boost::unit_test::framework::current_auto_test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 96 · prototype

```
BOOST_TEST_DECL test_suite & boost::unit_test::framework::current_auto_test_suite(test_suite * ts=0,bool push_or_pop=true)
```

Комментарий исходника

```
This function facilitates all three possible actions:
- if no argument are provided it returns the current queue leaf test suite
- if test suite is provided and no second argument are set, test suite is added to the queue
- if no test suite are provided and last argument is false, the semantic of this function is similar to queue pop: last element is popped from the queue
@param[in] ts test suite to push back to the queue
@param[in] push_or_pop should we push ts to the queue or pop leaf test suite instead
@returns a reference to the currently active/"leaf" test suite
```

<a id="sym-1755234"></a>

## boost::unit_test::framework::register_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 103 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::register_test_unit(test_case * tc)
```

Комментарий исходника

```
This function also assignes unique test unit id for every test case. Later on one can use this id to locate
the test case if necessary. This is the way for the framework to maintain weak references between test units.
@param[in]  tc  test case to register
```

<a id="sym-1755235"></a>

## boost::unit_test::framework::register_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 110 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::register_test_unit(test_suite * ts)
```

Комментарий исходника

```
This function also assignes unique test unit id for every test suite. Later on one can use this id to locate
the test case if necessary. This is the way for the framework to maintain weak references between test units.
@param[in]  ts  test suite to register
```

<a id="sym-1755236"></a>

## boost::unit_test::framework::deregister_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 117 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::deregister_test_unit(test_unit * tu)
```

Комментарий исходника

```
This function also assigns unique test unit id for every test case. Later on one can use this id to located
the test case if necessary. This is the way for the framework to maintain weak references between test units.
@param[in]  tu  test unit to deregister
```

<a id="sym-1755237"></a>

## boost::unit_test::framework::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 122 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::clear()
```

Комментарий исходника

```
After this call the framework can be reinitialized to perform a second test run during the same program lifetime.
```

<a id="sym-1755238"></a>

## boost::unit_test::framework::register_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 131 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::register_observer(test_observer & to)
```

Комментарий исходника

```
Observer lifetime should exceed the the testing execution timeframe
@param[in]  to  test observer object to add
```

<a id="sym-1755239"></a>

## boost::unit_test::framework::deregister_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 135 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::deregister_observer(test_observer & to)
```

Комментарий исходника

```
Excludes the observer object form the framework's list of test observers
@param[in]  to  test observer object to exclude
```

<a id="sym-1755240"></a>

## boost::unit_test::framework::register_global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 146 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::register_global_fixture(global_fixture & tuf)
```

Комментарий исходника

```
Adds a new global fixture to be setup before any other tests starts and tore down after
any other tests finished.
Test unit fixture lifetime should exceed the testing execution timeframe
@param[in]  tuf  fixture to add
```

<a id="sym-1755241"></a>

## boost::unit_test::framework::deregister_global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 152 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::deregister_global_fixture(global_fixture & tuf)
```

Комментарий исходника

```
Removes a test global fixture from the framework

Test unit fixture lifetime should exceed the testing execution timeframe
@param[in]  tuf  fixture to remove
```

<a id="sym-1755242"></a>

## boost::unit_test::framework::context_generator::context_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 159 · function

```
boost::unit_test::framework::context_generator::context_generator()
```

AST · строки 159–159

```
159 Инициализирует — : m_curr_frame( 0 )
159 Пустое тело функции.
```

<a id="sym-1755243"></a>

## boost::unit_test::framework::context_generator::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 162 · prototype

```
bool boost::unit_test::framework::context_generator::is_empty() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755437)

Комментарий исходника

```
Is there any context?
```

<a id="sym-1755244"></a>

## boost::unit_test::framework::context_generator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 165 · prototype

```
const_string boost::unit_test::framework::context_generator::next() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755438)

Комментарий исходника

```
Give me next frame; empty - last frame
```

<a id="sym-1755245"></a>

## boost::unit_test::framework::add_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 178 · prototype

```
BOOST_TEST_DECL int boost::unit_test::framework::add_context(lazy_ostream const & context_descr,bool sticky)
```

Комментарий исходника

```
Some context frames are sticky - they can only explicitly cleared by specifying context id. Other (non sticky) context frames cleared after every assertion.
@param[in] context_descr context frame message
@param[in] sticky is this sticky frame or not
@returns id of the newly created frame
```

<a id="sym-1755246"></a>

## boost::unit_test::framework::clear_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 182 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::clear_context(int context_id=-1)
```

Комментарий исходника

```
If context_id is passed clears that specific context frame identified by this id, otherwise clears all non sticky contexts.
```

<a id="sym-1755247"></a>

## boost::unit_test::framework::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 184 · prototype

```
BOOST_TEST_DECL context_generator boost::unit_test::framework::get_context()
```

Комментарий исходника

```
Produces an instance of small "delegate" object, which facilitates access to collected context.
```

<a id="sym-1755248"></a>

## boost::unit_test::framework::master_test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 193 · prototype

```
BOOST_TEST_DECL master_test_suite_t & boost::unit_test::framework::master_test_suite()
```

Комментарий исходника

```
There is only only master test suite per test module.
@returns a reference the master test suite instance
```

<a id="sym-1755249"></a>

## boost::unit_test::framework::current_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 202 · prototype

```
BOOST_TEST_DECL test_unit const & boost::unit_test::framework::current_test_unit()
```

Комментарий исходника

```
This function is only valid during test execution phase.
@see current_test_case_id, current_test_case
```

<a id="sym-1755250"></a>

## boost::unit_test::framework::current_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 208 · prototype

```
BOOST_TEST_DECL test_case const & boost::unit_test::framework::current_test_case()
```

Комментарий исходника

```
This function is only valid during test execution phase.
@see current_test_case_id
```

<a id="sym-1755251"></a>

## boost::unit_test::framework::current_test_case_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 214 · prototype

```
BOOST_TEST_DECL test_unit_id boost::unit_test::framework::current_test_case_id()
```

Комментарий исходника

```
This function safer than current_test_case, cause if wont throw if no test case is being executed.
@see current_test_case
```

<a id="sym-1755252"></a>

## boost::unit_test::framework::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 220 · prototype

```
BOOST_TEST_DECL test_unit & boost::unit_test::framework::get(test_unit_id tu_id,test_unit_type tu_type)
```

Комментарий исходника

```
This function provides access to a test unit by id and type combination. It will throw if no test unit located.
@param[in]  tu_id    id of a test unit to locate
@param[in]  tu_type  type of a test unit to locate
@returns located test unit
```

<a id="sym-1755253"></a>

## boost::unit_test::framework::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 228 · function

```
UnitType & boost::unit_test::framework::get(test_unit_id id)
```

Границы Ctags · строки 228–231

```
230 Возвращает static_cast<UnitType&>( get( id, static_cast<test_unit_type>(UnitType::type) ) )
```

<a id="sym-1755254"></a>

## boost::unit_test::framework::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 244 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::run(test_unit_id tu=INV_TEST_UNIT_ID,bool continue_test=true)
```

Комментарий исходника

```
This function is used to start the test execution from a specific "root" test unit.
If no root provided, test is started from master test suite. This second argument facilitates an ability of the test cases to
start some other test units (primarily used internally for self testing).
@param[in] tu Optional id of the test unit or test unit itself from which the test is started. If absent, master test suite is used
@param[in] continue_test true == continue test if it was already started, false == restart the test from scratch regardless
```

<a id="sym-1755255"></a>

## boost::unit_test::framework::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 246 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::run(test_unit const * tu,bool continue_test=true)
```

Комментарий исходника

```
Initiates test execution. Same as other overload
```

<a id="sym-1755256"></a>

## boost::unit_test::framework::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 252 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::assertion_result(unit_test::assertion_result ar)
```

Комментарий исходника

```
@name Test events dispatchers
@{
Reports results of assertion to all test observers
```

<a id="sym-1755257"></a>

## boost::unit_test::framework::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 254 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::exception_caught(execution_exception const &)
```

Комментарий исходника

```
Reports uncaught exception to all test observers
```

<a id="sym-1755258"></a>

## boost::unit_test::framework::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 256 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::test_unit_aborted(test_unit const &)
```

Комментарий исходника

```
Reports aborted test unit to all test observers
```

<a id="sym-1755259"></a>

## boost::unit_test::framework::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 258 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::test_aborted()
```

Комментарий исходника

```
Reports aborted test module to all test observers
```

<a id="sym-1755260"></a>

## boost::unit_test::framework::impl::setup_for_execution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 263 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::impl::setup_for_execution(test_unit const &)
```

Комментарий исходника

```
exclusively for self test
```

<a id="sym-1755261"></a>

## boost::unit_test::framework::impl::setup_loggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 264 · prototype

```
BOOST_TEST_DECL void boost::unit_test::framework::impl::setup_loggers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1755262"></a>

## boost::unit_test::framework::impl::master_test_suite_name_setter::master_test_suite_name_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 268 · prototype

```
boost::unit_test::framework::impl::master_test_suite_name_setter::master_test_suite_name_setter(const_string name)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755440)

<a id="sym-1755263"></a>

## boost::unit_test::framework::internal_error::internal_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 279 · function

```
boost::unit_test::framework::internal_error::internal_error(const_string m)
```

AST · строки 279–279

```
279 Инициализирует — : std::runtime_error( std::string( m.begin(), m.size() ) )
279 Пустое тело функции.
```

<a id="sym-1755264"></a>

## boost::unit_test::framework::setup_error::setup_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 286 · function

```
boost::unit_test::framework::setup_error::setup_error(const_string m)
```

AST · строки 286–286

```
286 Инициализирует — : std::runtime_error( std::string( m.begin(), m.size() ) )
286 Пустое тело функции.
```

<a id="sym-1755265"></a>

## boost::unit_test::framework::nothing_to_test::nothing_to_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/framework.hpp, строка 294 · function

```
boost::unit_test::framework::nothing_to_test::nothing_to_test(int rc)
```

AST · строки 294–294

```
294 Инициализирует — : m_result_code( rc )
294 Пустое тело функции.
```

<a id="sym-1755266"></a>

## boost::unit_test::output::__anon494856600111::test_phase_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 51 · function

```
std::string boost::unit_test::output::__anon494856600111::test_phase_identifier()
```

AST · строки 51–54

```
53 Возвращает framework::test_in_progress() ? framework::current_test_unit().full_name() : std::string( "Test setup" )
```

<a id="sym-1755267"></a>

## boost::unit_test::output::compiler_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 61 · function

```
void boost::unit_test::output::compiler_log_formatter::log_start(std::ostream & output,counter_t test_cases_amount)
```

AST · строки 61–68

```
63 Записывает в m_color_output значение runtime_config::get<bool>( runtime_config::btrt_color_output )
65 Если ( test_cases_amount > 0 )
66   Операция — output << "Running " << test_cases_amount << " test " << (test_cases_amount > 1 ? "cases" : "case") << "...\n"
```

<a id="sym-1755268"></a>

## boost::unit_test::output::compiler_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 73 · function

```
void boost::unit_test::output::compiler_log_formatter::log_finish(std::ostream & ostr)
```

Передаёт управление ostr.flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает ostr.flush()
```

<a id="sym-1755269"></a>

## boost::unit_test::output::compiler_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 81 · function

```
void boost::unit_test::output::compiler_log_formatter::log_build_info(std::ostream & output,bool log_build_info)
```

AST · строки 81–91

```
83 Если (log_build_info)
84   Операция — output << "Platform: " << BOOST_PLATFORM << '\n' << "Compiler: " << BOOST_COMPILER << '\n' << "STL     : " << BOOST_STDLIB << '\n' << "Boost   : " << BOOST_VERSION/100000 << "." << BOOST_VERSION/100 % 1000 << "." << BOOST_VERSION % 100 << std::endl
```

<a id="sym-1755270"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 96 · function

```
void boost::unit_test::output::compiler_log_formatter::test_unit_start(std::ostream & output,test_unit const & tu)
```

AST · строки 96–103

```
98 Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, output, term_attr::BRIGHT, term_color::BLUE )
100 Вызывает print_prefix( output, tu.p_file_name, tu.p_line_num )
102 Операция — output << "Entering test " << tu.p_type_name << " \"" << tu.p_name << "\"" << std::endl
```

<a id="sym-1755271"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 108 · function

```
void boost::unit_test::output::compiler_log_formatter::test_unit_finish(std::ostream & output,test_unit const & tu,unsigned long elapsed)
```

AST · строки 108–125

```
110 Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, output, term_attr::BRIGHT, term_color::BLUE )
112 Вызывает print_prefix( output, tu.p_file_name, tu.p_line_num )
114 Операция — output << "Leaving test " << tu.p_type_name << " \"" << tu.p_name << "\""
116 Если ( elapsed > 0 )
117   Операция — output << "; testing time: "
118   Если ( elapsed % 1000 == 0 )
119     Операция — output << elapsed/1000 << "ms"
120   Иначе
121     Операция — output << elapsed << "us"
124 Операция — output << std::endl
```

<a id="sym-1755272"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 130 · function

```
void boost::unit_test::output::compiler_log_formatter::test_unit_skipped(std::ostream & output,test_unit const & tu,const_string reason)
```

AST · строки 130–137

```
132 Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, output, term_attr::BRIGHT, term_color::YELLOW )
134 Вызывает print_prefix( output, tu.p_file_name, tu.p_line_num )
136 Операция — output << "Test " << tu.p_type_name << " \"" << tu.full_name() << "\"" << " is skipped because " << reason << std::endl
```

<a id="sym-1755273"></a>

## boost::unit_test::output::compiler_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 142 · function

```
void boost::unit_test::output::compiler_log_formatter::log_exception_start(std::ostream & output,log_checkpoint_data const & checkpoint_data,execution_exception const & ex)
```

AST · строки 142–165

```
144 Объявляет — execution_exception::location const& loc = ex.where();
146 Вызывает print_prefix( output, loc.m_file_name, loc.m_line_num )
149 Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, output, term_attr::UNDERLINE, term_color::RED )
151 Операция — output << "fatal error: in \"" << (loc.m_function.is_empty() ? test_phase_identifier() : loc.m_function ) << "\": " << ex.what()
155 Если ( !checkpoint_data.m_file_name.is_empty() )
156   Операция — output << '\n'
157   Вызывает print_prefix( output, checkpoint_data.m_file_name, checkpoint_data.m_line_num )
159   Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, output, term_attr::BRIGHT, term_color::CYAN )
161   Операция — output << "last checkpoint"
162   Если ( !checkpoint_data.m_message.empty() )
163     Операция — output << ": " << checkpoint_data.m_message
```

<a id="sym-1755274"></a>

## boost::unit_test::output::compiler_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 170 · function

```
void boost::unit_test::output::compiler_log_formatter::log_exception_finish(std::ostream & output)
```

AST · строки 170–173

```
172 Операция — output << std::endl
```

<a id="sym-1755275"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 178 · function

```
void boost::unit_test::output::compiler_log_formatter::log_entry_start(std::ostream & output,log_entry_data const & entry_data,log_entry_types let)
```

AST · строки 178–207

```
180 Объявляет — using namespace utils;
182 Выбор ветви — switch( let )
183   Ветка BOOST_UTL_ET_INFO
184     Вызывает print_prefix( output, entry_data.m_file_name, entry_data.m_line_num )
185     Операция — output << setcolor( m_color_output, term_attr::BRIGHT, term_color::GREEN, term_color::ORIGINAL, &m_color_state)
186     Операция — output << "info: "
187     Выходит из ближайшего цикла или switch — break;
188   Ветка BOOST_UTL_ET_MESSAGE
189     Операция — output << setcolor( m_color_output, term_attr::BRIGHT, term_color::CYAN, term_color::ORIGINAL, &m_color_state)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка BOOST_UTL_ET_WARNING
192     Вызывает print_prefix( output, entry_data.m_file_name, entry_data.m_line_num )
193     Операция — output << setcolor( m_color_output, term_attr::BRIGHT, term_color::YELLOW, term_color::ORIGINAL, &m_color_state)
194     Операция — output << "warning: in \"" << test_phase_identifier() << "\": "
195     Выходит из ближайшего цикла или switch — break;
196   Ветка BOOST_UTL_ET_ERROR
197     Вызывает print_prefix( output, entry_data.m_file_name, entry_data.m_line_num )
198     Операция — output << setcolor( m_color_output, term_attr::BRIGHT, term_color::RED, term_color::ORIGINAL, &m_color_state)
199     Операция — output << "error: in \"" << test_phase_identifier() << "\": "
200     Выходит из ближайшего цикла или switch — break;
201   Ветка BOOST_UTL_ET_FATAL_ERROR
202     Вызывает print_prefix( output, entry_data.m_file_name, entry_data.m_line_num )
203     Операция — output << setcolor( m_color_output, term_attr::UNDERLINE, term_color::RED, term_color::ORIGINAL, &m_color_state)
204     Операция — output << "fatal error: in \"" << test_phase_identifier() << "\": "
205     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755276"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 212 · function

```
void boost::unit_test::output::compiler_log_formatter::log_entry_value(std::ostream & output,const_string value)
```

AST · строки 212–215

```
214 Операция — output << value
```

<a id="sym-1755277"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 220 · function

```
void boost::unit_test::output::compiler_log_formatter::log_entry_value(std::ostream & output,lazy_ostream const & value)
```

AST · строки 220–223

```
222 Операция — output << value
```

<a id="sym-1755278"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 228 · function

```
void boost::unit_test::output::compiler_log_formatter::log_entry_finish(std::ostream & output)
```

AST · строки 228–234

```
230 Если ( m_color_output )
231   Операция — output << utils::setcolor(m_color_output, &m_color_state)
233 Операция — output << std::endl
```

<a id="sym-1755279"></a>

## boost::unit_test::output::compiler_log_formatter::print_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 240 · function

```
void boost::unit_test::output::compiler_log_formatter::print_prefix(std::ostream & output,const_string file_name,std::size_t line_num)
```

AST · строки 240–251

```
242 Если ( !file_name.empty() )
243   Ветка препроцессора — #ifdef __APPLE_CC__
246     Операция — output << file_name << ':' << line_num << ": "
247     Ветка препроцессора — #else
248       Операция — output << file_name << '(' << line_num << "): "
```

<a id="sym-1755280"></a>

## boost::unit_test::output::compiler_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 256 · function

```
void boost::unit_test::output::compiler_log_formatter::entry_context_start(std::ostream & output,log_level l)
```

AST · строки 256–264

```
258 Если ( l == log_messages )
259   Операция — output << "\n[context:"
261 Иначе
262   Операция — output << (l == log_successful_tests ? "\nAssertion" : "\nFailure" ) << " occurred in a following context:"
```

<a id="sym-1755281"></a>

## boost::unit_test::output::compiler_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 269 · function

```
void boost::unit_test::output::compiler_log_formatter::entry_context_finish(std::ostream & output,log_level l)
```

AST · строки 269–275

```
271 Если ( l == log_messages )
272   Операция — output << "]"
274 Вызывает output.flush()
```

<a id="sym-1755282"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/compiler_log_formatter.ipp, строка 280 · function

```
void boost::unit_test::output::compiler_log_formatter::log_entry_context(std::ostream & output,log_level,const_string context_descr)
```

AST · строки 280–283

```
282 Операция — output << "\n    " << context_descr
```

<a id="sym-1755283"></a>

## __anonf86822180111::cpp_main_caller::cpp_main_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/cpp_main.ipp, строка 44 · function

```
__anonf86822180111::cpp_main_caller::cpp_main_caller(int (* cpp_main_func)(int argc,char * argv[]),int argc,char ** argv)
```

AST · строки 44–47

```
45 Инициализирует — : m_cpp_main_func( cpp_main_func ) , m_argc( argc ) , m_argv( argv )
47 Пустое тело функции.
```

<a id="sym-1755284"></a>

## __anonf86822180111::cpp_main_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/cpp_main.ipp, строка 49 · function

```
int __anonf86822180111::cpp_main_caller::operator ()()
```

AST · строки 49–49

```
49 Возвращает (*m_cpp_main_func)( m_argc, m_argv )
```

<a id="sym-1755285"></a>

## boost::prg_exec_monitor_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/cpp_main.ipp, строка 67 · function

```
int BOOST_TEST_DECL boost::prg_exec_monitor_main(int (* cpp_main)(int argc,char * argv[]),int argc,char * argv[])
```

AST с фрагментами · строки 67–112

```
69 Объявляет — int result = 0;
71 Операция — BOOST_TEST_I_TRY { boost::unit_test::const_string p( std::getenv( "BOOST_TEST_CATCH_SYSTEM_ERRORS" ) ); ::boost::execution_monitor ex_mon; ex_mon.p_catch_system_errors.value = p != "no"; result = ex_mon.execute( cpp_main_caller( cpp_main, argc, argv ) )
79 Если ( result == 0 )
80   Записывает в result значение ::boost::exit_success
81 Иначе
81   Если ( result != ::boost::exit_success )
82     Операция — std::cout << "\n**** error return code: " << result << std::endl
83     Записывает в result значение ::boost::exit_failure
```

<a id="sym-1755286"></a>

## cpp_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/cpp_main.ipp, строка 122 · prototype

```
int cpp_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1638.md#sym-1637234)

<a id="sym-1755287"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/cpp_main.ipp, строка 125 · function

```
int BOOST_TEST_CALL_DECL main(int argc,char * argv[])
```

AST · строки 125–128

```
127 Возвращает ::boost::prg_exec_monitor_main( &cpp_main, argc, argv )
```

<a id="sym-1755288"></a>

## boost::debug::__anonddfaf3b80111::dyn_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 136 · function

```
void boost::debug::__anonddfaf3b80111::dyn_symbol(T & res,char const * module_name,char const * symbol_name)
```

AST · строки 136–144

```
138 Объявляет — HMODULE m = ::GetModuleHandleA( module_name );
140 Если ( !m )
141   Записывает в m значение ::LoadLibraryA( module_name )
143 Записывает в res значение reinterpret_cast<T>( ::GetProcAddress( m, symbol_name ) )
```

<a id="sym-1755289"></a>

## boost::debug::__anonddfaf3b80111::info_t::info_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 154 · prototype

```
boost::debug::__anonddfaf3b80111::info_t::info_t()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755290)

<a id="sym-1755290"></a>

## boost::debug::__anonddfaf3b80111::info_t::info_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 165 · function

```
boost::debug::__anonddfaf3b80111::info_t::info_t()
```

AST · строки 165–171

```
167 Вызывает dyn_symbol( m_is_debugger_present, "kernel32", "IsDebuggerPresent" )
168 Вызывает dyn_symbol( m_reg_open_key, "advapi32", "RegOpenKeyA" )
169 Вызывает dyn_symbol( m_reg_query_value, "advapi32", "RegQueryValueExA" )
170 Вызывает dyn_symbol( m_reg_close_key, "advapi32", "RegCloseKey" )
```

<a id="sym-1755291"></a>

## boost::debug::under_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 648 · function

```
bool boost::debug::under_debugger()
```

AST · строки 648–706

```
650 Ветка препроцессора — #if defined(BOOST_WIN32_BASED_DEBUG) // *********************** WIN32
652   Возвращает !!s_info.m_is_debugger_present && s_info.m_is_debugger_present()
654   Ветка препроцессора — #elif defined(BOOST_UNIX_BASED_DEBUG) // ********************** UNIX
657     Объявляет — const_string dbg_list = BOOST_TEST_STRINGIZE( BOOST_TEST_DBG_LIST );
659     Объявляет — pid_t pid = ::getpid();
661     Цикл с условием — while( pid != 0 )
662       Объявляет — process_info pi( pid );
665       Если ( dbg_list.find( pi.binary_name() ) != const_string::npos )
666         Возвращает true
668       Записывает в pid значение (pi.parent_pid() == pid ? 0 : pi.parent_pid())
671     Возвращает false
673     Ветка препроцессора — #elif defined(BOOST_APPLE_BASED_DEBUG) // ********************** APPLE
676       Объявляет — int junk;
677       Объявляет — int mib[4];
678       Объявляет — struct kinfo_proc info;
679       Объявляет — size_t size;
683       Записывает в info.kp_proc.p_flag значение 0
687       Записывает в mib[0] значение CTL_KERN
688       Записывает в mib[1] значение KERN_PROC
689       Записывает в mib[2] значение KERN_PROC_PID
690       Записывает в mib[3] значение getpid()
693       Записывает в size значение sizeof(info)
694       Записывает в junk значение sysctl(mib, sizeof(mib) / sizeof(*mib), &info, &size, NULL, 0)
695       Вызывает assert(junk == 0)
696       Операция — (void)junk
699       Возвращает ( (info.kp_proc.p_flag & P_TRACED) != 0 )
701       Ветка препроцессора — #else // ****************************************************** default
703         Возвращает false
```

<a id="sym-1755292"></a>

## boost::debug::debugger_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 716 · function

```
void boost::debug::debugger_break()
```

AST · строки 716–758

```
720 Ветка препроцессора — #if defined(BOOST_WIN32_BASED_DEBUG) // *********************** WIN32
722   Ветка препроцессора — #if defined(__GNUC__) && !defined(__MINGW32__) || \
724     Операция — # define BOOST_DEBUG_BREAK __debugbreak
725     Ветка препроцессора — #else
726       Операция — # define BOOST_DEBUG_BREAK DebugBreak
729   Ветка препроцессора — #ifndef __MINGW32__
730     Если ( !under_debugger() )
731       Операция — __try { __try { BOOST_DEBUG_BREAK(); } __except( UnhandledExceptionFilter(GetExceptionInformation()) ) { // User opted to ignore the breakpoint return; } } __except (EXCEPTION_EXECUTE_HANDLER) { // If we got here, the user has pushed Debug. Debugger is already attached to our process and we // continue to let the another BOOST_DEBUG_BREAK to be called. }
749   Вызывает BOOST_DEBUG_BREAK()
751   Ветка препроцессора — #elif defined(BOOST_UNIX_BASED_DEBUG) // ********************** UNIX
753     Вызывает ::kill( ::getpid(), SIGTRAP )
755     Ветка препроцессора — #else
```

<a id="sym-1755293"></a>

## boost::debug::set_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 769 · function

```
std::string boost::debug::set_debugger(unit_test::const_string dbg_id,dbg_starter s)
```

AST · строки 769–779

```
771 Объявляет — std::string old = s_info.p_dbg;
773 Вызывает assign_op( s_info.p_dbg.value, dbg_id, 0 )
775 Если ( !!s )
776   Записывает в s_info.m_dbg_starter_reg[s_info.p_dbg.get()] значение s
778 Возвращает old
```

<a id="sym-1755294"></a>

## boost::debug::set_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 784 · function

```
std::string boost::debug::set_debugger(unit_test::const_string,dbg_starter)
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает std::string()
```

<a id="sym-1755295"></a>

## boost::debug::safe_handle_helper::safe_handle_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 802 · function

```
boost::debug::safe_handle_helper::safe_handle_helper(HANDLE & handle_)
```

AST · строки 802–802

```
802 Инициализирует — : handle(handle_)
802 Пустое тело функции.
```

<a id="sym-1755296"></a>

## boost::debug::safe_handle_helper::close_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 804 · function

```
void boost::debug::safe_handle_helper::close_handle()
```

AST · строки 804–811

```
806 Если ( handle != INVALID_HANDLE_VALUE )
808   Вызывает ::CloseHandle( handle )
809   Записывает в handle значение INVALID_HANDLE_VALUE
```

<a id="sym-1755297"></a>

## boost::debug::safe_handle_helper::~safe_handle_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 813 · function

```
boost::debug::safe_handle_helper::~safe_handle_helper()
```

Передаёт управление close_handle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает close_handle()
```

<a id="sym-1755298"></a>

## boost::debug::attach_debugger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 821 · function

```
bool boost::debug::attach_debugger(bool break_or_continue)
```

AST · строки 821–989

```
823 Если ( under_debugger() )
824   Возвращает false
826 Ветка препроцессора — #if defined(BOOST_WIN32_BASED_DEBUG) // *********************** WIN32
828   Объявляет — const int MAX_CMD_LINE = 200;
833   Объявляет — SECURITY_ATTRIBUTES attr;
834   Записывает в attr.nLength значение sizeof(attr)
835   Записывает в attr.lpSecurityDescriptor значение NULL
836   Записывает в attr.bInheritHandle значение true
840   Объявляет — HANDLE dbg_init_done_ev = ::CreateEvent( &attr, // pointer to security attributes true, // flag for manual-reset event false, // flag for initial state NULL // pointer to event-object name );
847   Если ( !dbg_init_done_ev )
848     Возвращает false
850   Объявляет — safe_handle_helper safe_handle_obj( dbg_init_done_ev );
855   Объявляет — HKEY reg_key;
857   Если ( !s_info.m_reg_open_key || (*s_info.m_reg_open_key)( HKEY_LOCAL_MACHINE, // handle of open key "Software\\Microsoft\\Windows NT\\CurrentVersion\\AeDebug", // name of subkey to open &reg_key ) != ERROR_SUCCESS )
861     Возвращает false
863   Объявляет — char format[MAX_CMD_LINE];
864   Объявляет — DWORD format_size = MAX_CMD_LINE;
865   Объявляет — DWORD type = REG_SZ;
867   Объявляет — bool b_read_key = s_info.m_reg_query_value && ((*s_info.m_reg_query_value)( reg_key, // handle of open key "Debugger", // name of subkey to query 0, // reserved &type, // value type (LPBYTE)format, // buffer for returned string &format_size ) == ERROR_SUCCESS );
876   Если ( !s_info.m_reg_close_key || (*s_info.m_reg_close_key)( reg_key ) != ERROR_SUCCESS )
877     Возвращает false
879   Если ( !b_read_key )
880     Возвращает false
885   Объявляет — char cmd_line[MAX_CMD_LINE];
886   Вызывает std::sprintf( cmd_line, format, ::GetCurrentProcessId(), dbg_init_done_ev )
891   Объявляет — STARTUPINFOA startup_info;
892   Вызывает std::memset( &startup_info, 0, sizeof(startup_info) )
894   Записывает в startup_info.cb значение sizeof(startup_info)
895   Записывает в startup_info.dwFlags значение STARTF_USESHOWWINDOW
896   Записывает в startup_info.wShowWindow значение SW_SHOWNORMAL
899   Объявляет — PROCESS_INFORMATION debugger_info;
901   Объявляет — bool created = !!::CreateProcessA( NULL, // pointer to name of executable module; NULL - use the one in command line cmd_line, // pointer to command line string NULL, // pointer to process security attributes; NULL - debugger's handle can't be inherited NULL, // pointer to thread security attributes; NULL - debugger's handle can't be inherited true, // debugger inherit opened handles 0, // priority flags; 0 - normal priority NULL, // pointer to new environment block; NULL - use this process environment NULL, // pointer to current directory name; NULL - use this process correct directory &startup_info, // pointer to STARTUPINFO that specifies main window appearance &debugger_info // pointer to PROCESS_INFORMATION that will contain the new process identification );
914   Объявляет — bool debugger_run_ok = false;
915   Если ( created )
917     Объявляет — DWORD ret_code = ::WaitForSingleObject( dbg_init_done_ev, INFINITE );
918     Записывает в debugger_run_ok значение ( ret_code == WAIT_OBJECT_0 )
921   Вызывает safe_handle_obj.close_handle()
923   Если ( !created || !debugger_run_ok )
924     Возвращает false
926   Если ( break_or_continue )
927     Вызывает debugger_break()
929   Возвращает true
931   Ветка препроцессора — #elif defined(BOOST_UNIX_BASED_DEBUG) // ********************** UNIX
933     Объявляет — char init_done_lock_fn[] = "/tmp/btl_dbg_init_done_XXXXXX";
934     Объявляет — const mode_t cur_umask = ::umask( S_IRWXO | S_IRWXG );
935     Объявляет — fd_holder init_done_lock_fd( ::mkstemp( init_done_lock_fn ) );
936     Вызывает ::umask( cur_umask )
938     Если ( init_done_lock_fd == -1 )
939       Возвращает false
941     Объявляет — pid_t child_pid = fork();
943     Если ( child_pid == -1 )
944       Возвращает false
946     Если ( child_pid != 0 )
947       Объявляет — dbg_startup_info dsi;
949       Объявляет — process_info pi( child_pid );
950       Если ( pi.binary_path().is_empty() )
951         Вызывает ::exit( -1 )
953       Записывает в dsi.pid значение child_pid
954       Записывает в dsi.break_or_continue значение break_or_continue
955       Записывает в dsi.binary_path значение pi.binary_path()
956       Записывает в dsi.display значение ::getenv( "DISPLAY" )
957       Записывает в dsi.init_done_lock значение init_done_lock_fn
959       Объявляет — dbg_starter starter = s_info.m_dbg_starter_reg[s_info.p_dbg];
960       Если ( !!starter )
961         Вызывает starter( dsi )
963       Вызывает ::perror( "Boost.Test execution monitor failed to start a debugger:" )
965       Вызывает ::exit( -1 )
970     Цикл с условием — while( ::access( init_done_lock_fn, F_OK ) == 0 )
971       Объявляет — struct timeval to = { 0, 100 };
973       Вызывает ::select( 0, 0, 0, 0, &to )
979     Если ( break_or_continue )
980       Вызывает debugger_break()
982     Возвращает true
984     Ветка препроцессора — #else // ****************************************************** default
985       Операция — (void) break_or_continue
986       Возвращает false
```

<a id="sym-1755299"></a>

## boost::debug::detect_memory_leaks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 998 · function

```
void boost::debug::detect_memory_leaks(bool on_off,unit_test::const_string report_file)
```

AST · строки 998–1024

```
1000 Вызывает boost::ignore_unused( on_off )
1002 Ветка препроцессора — #ifdef BOOST_MS_CRT_BASED_DEBUG
1003   Объявляет — int flags = _CrtSetDbgFlag( _CRTDBG_REPORT_FLAG );
1005   Если ( !on_off )
1006     Обновляет flags операцией &= с ~_CRTDBG_LEAK_CHECK_DF
1007   Иначе
1008     Обновляет flags операцией |= с _CRTDBG_LEAK_CHECK_DF
1009     Вызывает _CrtSetReportMode(_CRT_WARN, _CRTDBG_MODE_FILE)
1011     Если ( report_file.is_empty() )
1012       Вызывает _CrtSetReportFile(_CRT_WARN, _CRTDBG_FILE_STDERR)
1013     Иначе
1014       Объявляет — HANDLE hreport_f = ::CreateFileA( report_file.begin(), GENERIC_WRITE, FILE_SHARE_WRITE, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
1016       Вызывает _CrtSetReportFile(_CRT_WARN, hreport_f )
1020   Вызывает _CrtSetDbgFlag ( flags )
1021   Ветка препроцессора — #else
1022     Вызывает boost::ignore_unused( report_file )
```

<a id="sym-1755300"></a>

## boost::debug::break_memory_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/debug.ipp, строка 1034 · function

```
void boost::debug::break_memory_alloc(long mem_alloc_order_num)
```

AST · строки 1034–1043

```
1036 Вызывает boost::ignore_unused( mem_alloc_order_num )
1038 Ветка препроцессора — #ifdef BOOST_MS_CRT_BASED_DEBUG
1040   Если ( mem_alloc_order_num > 1 )
1041     Вызывает _CrtSetBreakAlloc( mem_alloc_order_num )
```

<a id="sym-1755301"></a>

## boost::unit_test::decorator::BOOST_TEST_SINGLETON_CONS_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 38 · function

```
boost::unit_test::decorator::BOOST_TEST_SINGLETON_CONS_IMPL(collector_t)
```

Границы Ctags · строки 38–47

```
44 Вызывает m_tu_decorators_stack.begin()->push_back( d.clone() )
46 Возвращает *this
```

<a id="sym-1755302"></a>

## boost::unit_test::decorator::collector_t::store_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 52 · function

```
void boost::unit_test::decorator::collector_t::store_in(test_unit & tu)
```

AST · строки 52–58

```
54 Вызывает tu.p_decorators.value.insert( tu.p_decorators.value.end(), m_tu_decorators_stack.begin()->begin(), m_tu_decorators_stack.begin()->end() )
```

<a id="sym-1755303"></a>

## boost::unit_test::decorator::collector_t::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 63 · function

```
void boost::unit_test::decorator::collector_t::reset()
```

AST · строки 63–72

```
65 Если (m_tu_decorators_stack.size() > 1)
66   Вызывает m_tu_decorators_stack.erase(m_tu_decorators_stack.begin())
68 Иначе
69   Вызывает assert(m_tu_decorators_stack.size() == 1)
70   Вызывает m_tu_decorators_stack.begin()->clear()
```

<a id="sym-1755304"></a>

## boost::unit_test::decorator::collector_t::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 75 · function

```
void boost::unit_test::decorator::collector_t::stack()
```

AST · строки 75–79

```
77 Вызывает assert(m_tu_decorators_stack.size() >= 1)
78 Вызывает m_tu_decorators_stack.insert(m_tu_decorators_stack.begin(), std::vector<base_ptr>())
```

<a id="sym-1755305"></a>

## boost::unit_test::decorator::collector_t::get_lazy_decorators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 84 · function

```
std::vector<base_ptr> boost::unit_test::decorator::collector_t::get_lazy_decorators() const
```

AST · строки 84–87

```
86 Возвращает *m_tu_decorators_stack.begin()
```

<a id="sym-1755306"></a>

## boost::unit_test::decorator::base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 96 · function

```
collector_t & boost::unit_test::decorator::base::operator *() const
```

AST · строки 96–99

```
98 Возвращает collector_t::instance() * *this
```

<a id="sym-1755307"></a>

## boost::unit_test::decorator::stack_decorator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 106 · function

```
collector_t & boost::unit_test::decorator::stack_decorator::operator *() const
```

AST · строки 106–111

```
108 Объявляет — collector_t& instance = collector_t::instance();
109 Вызывает instance.stack()
110 Возвращает instance * *this
```

<a id="sym-1755308"></a>

## boost::unit_test::decorator::stack_decorator::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 114 · function

```
void boost::unit_test::decorator::stack_decorator::apply(test_unit &)
```

AST · строки 114–117

```
115 Пустое тело функции.
```

<a id="sym-1755309"></a>

## boost::unit_test::decorator::label::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 124 · function

```
void boost::unit_test::decorator::label::apply(test_unit & tu)
```

Передаёт управление tu.add_label с аргументами  m_label . Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает tu.add_label( m_label )
```

<a id="sym-1755310"></a>

## boost::unit_test::decorator::expected_failures::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 136 · function

```
void boost::unit_test::decorator::expected_failures::apply(test_unit & tu)
```

Передаёт управление tu.increase_exp_fail с аргументами  m_exp_fail . Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает tu.increase_exp_fail( m_exp_fail )
```

<a id="sym-1755311"></a>

## boost::unit_test::decorator::timeout::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 148 · function

```
void boost::unit_test::decorator::timeout::apply(test_unit & tu)
```

Выполняет присваивание tu.p_timeout.value из m_timeout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в tu.p_timeout.value значение m_timeout
```

<a id="sym-1755312"></a>

## boost::unit_test::decorator::description::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 160 · function

```
void boost::unit_test::decorator::description::apply(test_unit & tu)
```

AST · строки 160–163

```
162 Обновляет tu.p_description.value операцией += с m_description
```

<a id="sym-1755313"></a>

## boost::unit_test::decorator::depends_on::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 172 · function

```
void boost::unit_test::decorator::depends_on::apply(test_unit & tu)
```

AST с фрагментами · строки 172–194

```
174 Ветка препроцессора — #if !BOOST_TEST_SUPPORT_TOKEN_ITERATOR
175   Вызывает BOOST_TEST_SETUP_ASSERT( false, "depends_on decorator is not supported on this platform" )
176   Ветка препроцессора — #else
177     Объявляет — utils::string_token_iterator tit( m_dependency, (utils::dropped_delimeters = "/", utils::kept_delimeters = utils::dt_none) );
179     Объявляет — test_unit* dep = &framework::master_test_suite();
180     Цикл с условием — while( tit != utils::string_token_iterator() )
181       Вызывает BOOST_TEST_SETUP_ASSERT( dep->p_type == TUT_SUITE, std::string( "incorrect dependency specification " ) + m_dependency )
183       Объявляет — test_unit_id next_id = static_cast<test_suite*>(dep)->get( *tit );
185       Вызывает BOOST_TEST_SETUP_ASSERT( next_id != INV_TEST_UNIT_ID, std::string( "incorrect dependency specification " ) + m_dependency )
188       Записывает в dep значение &framework::get( next_id, TUT_ANY )
189       Операция — ++tit
192     Вызывает tu.depends_on( dep )
```

<a id="sym-1755314"></a>

## boost::unit_test::decorator::enable_if_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 203 · function

```
void boost::unit_test::decorator::enable_if_impl::apply_impl(test_unit & tu,bool condition)
```

AST · строки 203–210

```
205 Вызывает BOOST_TEST_SETUP_ASSERT(tu.p_default_status == test_unit::RS_INHERIT, "Can't apply multiple enabled/disabled decorators " "to the same test unit " + tu.full_name())
209 Записывает в tu.p_default_status.value значение condition ? test_unit::RS_ENABLED : test_unit::RS_DISABLED
```

<a id="sym-1755315"></a>

## boost::unit_test::decorator::fixture_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 219 · function

```
void boost::unit_test::decorator::fixture_t::apply(test_unit & tu)
```

Передаёт управление tu.p_fixtures.value.push_back с аргументами  m_impl . Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает tu.p_fixtures.value.push_back( m_impl )
```

<a id="sym-1755316"></a>

## boost::unit_test::decorator::precondition::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/decorator.ipp, строка 231 · function

```
void boost::unit_test::decorator::precondition::apply(test_unit & tu)
```

Передаёт управление tu.add_precondition с аргументами  m_precondition . Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает tu.add_precondition( m_precondition )
```

<a id="sym-1755317"></a>

## _set_invalid_parameter_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 119 · function

```
_invalid_parameter_handler _set_invalid_parameter_handler(_invalid_parameter_handler arg)
```

AST · строки 119–122

```
121 Возвращает arg
```

<a id="sym-1755318"></a>

## __anoncd09a02c0111::_set_se_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 128 · function

```
void __anoncd09a02c0111::_set_se_translator(void *)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1755319"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 236 · function

```
void boost::throw_exception(std::exception const & e)
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает abort()
```

<a id="sym-1755320"></a>

## boost::detail::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 268 · function

```
ErrorInfo::value_type boost::detail::extract(boost::exception const * ex)
```

AST · строки 268–276

```
270 Если ( !ex )
271   Возвращает 0
273 Объявляет — typename ErrorInfo::value_type const * val = boost::get_error_info<ErrorInfo>( *ex );
275 Возвращает val ? *val : 0
```

<a id="sym-1755321"></a>

## boost::detail::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 282 · function

```
void BOOST_TEST_PRINTF_ATTRIBUTE_CHECK (3,0) boost::detail::report_error(execution_exception::error_code ec,boost::exception const * be,char const * format,va_list * args)
```

AST · строки 282–295

```
284 Объявляет — static const int REPORT_ERROR_BUFFER_SIZE = 4096;
285 Объявляет — static char buf[REPORT_ERROR_BUFFER_SIZE];
287 Вызывает BOOST_TEST_VSNPRINTF( buf, sizeof(buf)-1, format, *args )
288 Записывает в buf[sizeof(buf)-1] значение 0
290 Вызывает va_end( *args )
292 Вызывает BOOST_TEST_I_THROW(execution_exception( ec, buf, execution_exception::location( extract<throw_file>( be ), (size_t)extract<throw_line>( be ), extract<throw_function>( be ) ) ))
```

<a id="sym-1755322"></a>

## boost::detail::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 301 · function

```
void BOOST_TEST_PRINTF_ATTRIBUTE_CHECK (3,4) boost::detail::report_error(execution_exception::error_code ec,boost::exception const * be,char const * format,...)
```

AST · строки 301–307

```
303 Объявляет — va_list args;
304 Вызывает va_start( args, format )
306 Вызывает report_error( ec, be, format, &args )
```

<a id="sym-1755323"></a>

## boost::detail::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 315 · function

```
void BOOST_TEST_PRINTF_ATTRIBUTE_CHECK (2,3) boost::detail::report_error(execution_exception::error_code ec,char const * format,...)
```

AST · строки 315–321

```
317 Объявляет — va_list args;
318 Вызывает va_start( args, format )
320 Вызывает report_error( ec, 0, format, &args )
```

<a id="sym-1755324"></a>

## boost::detail::do_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 327 · function

```
int boost::detail::do_invoke(Tr const & tr,Functor const & F)
```

AST · строки 327–330

```
329 Возвращает tr ? (*tr)( F ) : F()
```

<a id="sym-1755325"></a>

## boost::detail::fpe_except_guard::fpe_except_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 335 · function

```
boost::detail::fpe_except_guard::fpe_except_guard(unsigned detect_fpe)
```

AST · строки 335–342

```
336 Инициализирует — : m_detect_fpe( detect_fpe )
339 Записывает в m_previously_enabled значение fpe::disable( fpe::BOOST_FPE_ALL )
340 Если ( m_previously_enabled != fpe::BOOST_FPE_INV && detect_fpe != fpe::BOOST_FPE_OFF )
341   Вызывает fpe::enable( detect_fpe )
```

<a id="sym-1755326"></a>

## boost::detail::fpe_except_guard::~fpe_except_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 343 · function

```
boost::detail::fpe_except_guard::~fpe_except_guard()
```

AST · строки 343–349

```
345 Если ( m_detect_fpe != fpe::BOOST_FPE_OFF )
346   Вызывает fpe::disable( m_detect_fpe )
347 Если ( m_previously_enabled != fpe::BOOST_FPE_INV )
348   Вызывает fpe::enable( m_previously_enabled )
```

<a id="sym-1755327"></a>

## boost::detail::typeid_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 363 · function

```
std::string boost::detail::typeid_name(T const & t)
```

AST · строки 363–366

```
365 Возвращает boost::core::demangle(typeid(t).name())
```

<a id="sym-1755328"></a>

## boost::detail::system_signal_exception::system_signal_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 386 · function

```
boost::detail::system_signal_exception::system_signal_exception()
```

AST · строки 386–389

```
387 Инициализирует — : m_sig_info( 0 ) , m_context( 0 )
389 Пустое тело функции.
```

<a id="sym-1755329"></a>

## boost::detail::system_signal_exception::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 392 · function

```
void boost::detail::system_signal_exception::operator ()(siginfo_t * i,void * c)
```

AST · строки 392–396

```
394 Записывает в m_sig_info значение i
395 Записывает в m_context значение c
```

<a id="sym-1755330"></a>

## boost::detail::system_signal_exception::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 397 · prototype

```
void boost::detail::system_signal_exception::report() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1756.md#sym-1755331) · [вариант 2](symbols-1756.md#sym-1755357) · [вариант 3](symbols-1756.md#sym-1755361)

<a id="sym-1755331"></a>

## boost::detail::system_signal_exception::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 408 · function

```
void boost::detail::system_signal_exception::report() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING)
```

AST с фрагментами · строки 408–664

```
410 Если ( !m_sig_info )
411   Завершает вызов без значения
413 Выбор ветви — switch( m_sig_info->si_code )
414   Ветка препроцессора — #ifdef __VXWORKS__
416     Операция — #define si_addr si_value.sival_int
417     Операция — #define si_band si_value.sival_int
418     Ветка препроцессора — #else
419       Ветка SI_USER
420         Вызывает report_error( execution_exception::system_error, "signal: generated by kill() (or family); uid=%d; pid=%d", (int)m_sig_info->si_uid, (int)m_sig_info->si_pid )
423         Выходит из ближайшего цикла или switch — break;
425   Ветка SI_QUEUE
426     Вызывает report_error( execution_exception::system_error, "signal: sent by sigqueue()" )
428     Выходит из ближайшего цикла или switch — break;
429   Ветка SI_TIMER
430     Вызывает report_error( execution_exception::system_error, "signal: the expiration of a timer set by timer_settimer()" )
432     Выходит из ближайшего цикла или switch — break;
434   Ветка препроцессора — #ifdef SI_ASYNCIO
435     Ветка SI_ASYNCIO
436       Вызывает report_error( execution_exception::system_error, "signal: generated by the completion of an asynchronous I/O request" )
438       Выходит из ближайшего цикла или switch — break;
440   Ветка препроцессора — #ifdef SI_MESGQ
441     Ветка SI_MESGQ
442       Вызывает report_error( execution_exception::system_error, "signal: generated by the the arrival of a message on an empty message queue" )
444       Выходит из ближайшего цикла или switch — break;
446   Ветка default
447     Выходит из ближайшего цикла или switch — break;
450 Выбор ветви — switch( m_sig_info->si_signo )
451   Ветка SIGILL
452     Выбор ветви — switch( m_sig_info->si_code )
453       Ветка препроцессора — #ifndef BOOST_TEST_LIMITED_SIGNAL_DETAILS
454         Ветка ILL_ILLOPC
455           Вызывает report_error( execution_exception::system_fatal_error, "signal: illegal opcode; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
458           Выходит из ближайшего цикла или switch — break;
459         Ветка ILL_ILLTRP
460           Вызывает report_error( execution_exception::system_fatal_error, "signal: illegal trap; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
463           Выходит из ближайшего цикла или switch — break;
464         Ветка ILL_PRVREG
465           Вызывает report_error( execution_exception::system_fatal_error, "signal: privileged register; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
468           Выходит из ближайшего цикла или switch — break;
469         Ветка ILL_BADSTK
470           Вызывает report_error( execution_exception::system_fatal_error, "signal: internal stack error; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
473           Выходит из ближайшего цикла или switch — break;
475       Ветка ILL_ILLOPN
476         Вызывает report_error( execution_exception::system_fatal_error, "signal: illegal operand; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
479         Выходит из ближайшего цикла или switch — break;
480       Ветка ILL_ILLADR
481         Вызывает report_error( execution_exception::system_fatal_error, "signal: illegal addressing mode; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
484         Выходит из ближайшего цикла или switch — break;
485       Ветка ILL_PRVOPC
486         Вызывает report_error( execution_exception::system_fatal_error, "signal: privileged opcode; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
489         Выходит из ближайшего цикла или switch — break;
490       Ветка ILL_COPROC
491         Вызывает report_error( execution_exception::system_fatal_error, "signal: co-processor error; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
494         Выходит из ближайшего цикла или switch — break;
495       Ветка default
496         Вызывает report_error( execution_exception::system_fatal_error, "signal: SIGILL, si_code: %d (illegal instruction; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR ")", m_sig_info->si_code, (uintptr_t) m_sig_info->si_addr )
499         Выходит из ближайшего цикла или switch — break;
501     Выходит из ближайшего цикла или switch — break;
503   Ветка SIGFPE
504     Выбор ветви — switch( m_sig_info->si_code )
505       Ветка FPE_INTDIV
506         Вызывает report_error( execution_exception::system_error, "signal: integer divide by zero; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
509         Выходит из ближайшего цикла или switch — break;
510       Ветка FPE_INTOVF
511         Вызывает report_error( execution_exception::system_error, "signal: integer overflow; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
514         Выходит из ближайшего цикла или switch — break;
515       Ветка FPE_FLTDIV
516         Вызывает report_error( execution_exception::system_error, "signal: floating point divide by zero; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
519         Выходит из ближайшего цикла или switch — break;
520       Ветка FPE_FLTOVF
521         Вызывает report_error( execution_exception::system_error, "signal: floating point overflow; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
524         Выходит из ближайшего цикла или switch — break;
525       Ветка FPE_FLTUND
526         Вызывает report_error( execution_exception::system_error, "signal: floating point underflow; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
529         Выходит из ближайшего цикла или switch — break;
530       Ветка FPE_FLTRES
531         Вызывает report_error( execution_exception::system_error, "signal: floating point inexact result; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
534         Выходит из ближайшего цикла или switch — break;
535       Ветка FPE_FLTINV
536         Вызывает report_error( execution_exception::system_error, "signal: invalid floating point operation; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
539         Выходит из ближайшего цикла или switch — break;
540       Ветка FPE_FLTSUB
541         Вызывает report_error( execution_exception::system_error, "signal: subscript out of range; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR, (uintptr_t) m_sig_info->si_addr )
544         Выходит из ближайшего цикла или switch — break;
545       Ветка default
546         Вызывает report_error( execution_exception::system_error, "signal: SIGFPE, si_code: %d (errnoneous arithmetic operations; address of failing instruction: 0x%" BOOST_TEST_PRIxPTR ")", m_sig_info->si_code, (uintptr_t) m_sig_info->si_addr )
549         Выходит из ближайшего цикла или switch — break;
551     Выходит из ближайшего цикла или switch — break;
553   Ветка SIGSEGV
554     Выбор ветви — switch( m_sig_info->si_code )
555       Ветка препроцессора — #ifndef BOOST_TEST_LIMITED_SIGNAL_DETAILS
556         Ветка SEGV_MAPERR
557           Вызывает report_error( execution_exception::system_fatal_error, "memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ": no mapping at fault address", (uintptr_t) m_sig_info->si_addr )
560           Выходит из ближайшего цикла или switch — break;
561         Ветка SEGV_ACCERR
562           Вызывает report_error( execution_exception::system_fatal_error, "memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ": invalid permissions", (uintptr_t) m_sig_info->si_addr )
565           Выходит из ближайшего цикла или switch — break;
567       Ветка default
568         Вызывает report_error( execution_exception::system_fatal_error, "signal: SIGSEGV, si_code: %d (memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ")", m_sig_info->si_code, (uintptr_t) m_sig_info->si_addr )
571         Выходит из ближайшего цикла или switch — break;
573     Выходит из ближайшего цикла или switch — break;
575   Ветка SIGBUS
576     Выбор ветви — switch( m_sig_info->si_code )
577       Ветка препроцессора — #ifndef BOOST_TEST_LIMITED_SIGNAL_DETAILS
578         Ветка BUS_ADRALN
579           Вызывает report_error( execution_exception::system_fatal_error, "memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ": invalid address alignment", (uintptr_t) m_sig_info->si_addr )
582           Выходит из ближайшего цикла или switch — break;
583         Ветка BUS_ADRERR
584           Вызывает report_error( execution_exception::system_fatal_error, "memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ": non-existent physical address", (uintptr_t) m_sig_info->si_addr )
587           Выходит из ближайшего цикла или switch — break;
588         Ветка BUS_OBJERR
589           Вызывает report_error( execution_exception::system_fatal_error, "memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ": object specific hardware error", (uintptr_t) m_sig_info->si_addr )
592           Выходит из ближайшего цикла или switch — break;
594       Ветка default
595         Вызывает report_error( execution_exception::system_fatal_error, "signal: SIGSEGV, si_code: %d (memory access violation at address: 0x%" BOOST_TEST_PRIxPTR ")", m_sig_info->si_code, (uintptr_t) m_sig_info->si_addr )
598         Выходит из ближайшего цикла или switch — break;
600     Выходит из ближайшего цикла или switch — break;
602   Ветка препроцессора — #if defined(BOOST_TEST_CATCH_SIGPOLL)
604     Ветка SIGPOLL
605       Выбор ветви — switch( m_sig_info->si_code )
606         Ветка препроцессора — #ifndef BOOST_TEST_LIMITED_SIGNAL_DETAILS
607           Ветка POLL_IN
608             Вызывает report_error( execution_exception::system_error, "data input available; band event %d", (int)m_sig_info->si_band )
611             Выходит из ближайшего цикла или switch — break;
612           Ветка POLL_OUT
613             Вызывает report_error( execution_exception::system_error, "output buffers available; band event %d", (int)m_sig_info->si_band )
616             Выходит из ближайшего цикла или switch — break;
617           Ветка POLL_MSG
618             Вызывает report_error( execution_exception::system_error, "input message available; band event %d", (int)m_sig_info->si_band )
621             Выходит из ближайшего цикла или switch — break;
622           Ветка POLL_ERR
623             Вызывает report_error( execution_exception::system_error, "i/o error; band event %d", (int)m_sig_info->si_band )
626             Выходит из ближайшего цикла или switch — break;
627           Ветка POLL_PRI
628             Вызывает report_error( execution_exception::system_error, "high priority input available; band event %d", (int)m_sig_info->si_band )
631             Выходит из ближайшего цикла или switch — break;
632           Ветка препроцессора — #if defined(POLL_ERR) && defined(POLL_HUP) && (POLL_ERR - POLL_HUP)
633             Ветка POLL_HUP
634               Вызывает report_error( execution_exception::system_error, "device disconnected; band event %d", (int)m_sig_info->si_band )
637               Выходит из ближайшего цикла или switch — break;
640         Ветка default
641           Вызывает report_error( execution_exception::system_error, "signal: SIGPOLL, si_code: %d (asynchronous I/O event occurred; band event %d)", m_sig_info->si_code, (int)m_sig_info->si_band )
644           Выходит из ближайшего цикла или switch — break;
646       Выходит из ближайшего цикла или switch — break;
650   Ветка SIGABRT
651     Вызывает report_error( execution_exception::system_error, "signal: SIGABRT (application abort requested)" )
653     Выходит из ближайшего цикла или switch — break;
655   Ветка SIGALRM
656     Вызывает report_error( execution_exception::timeout_error, "signal: SIGALRM (timeout while executing function)" )
658     Выходит из ближайшего цикла или switch — break;
660   Ветка default
661     Вызывает report_error( execution_exception::system_error, "unrecognized signal %d", m_sig_info->si_signo )
```

<a id="sym-1755332"></a>

## boost::detail::boost_execution_monitor_jumping_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 674 · prototype

```
void boost::detail::boost_execution_monitor_jumping_signal_handler(int sig,siginfo_t * info,void * context)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755346)

<a id="sym-1755333"></a>

## boost::detail::boost_execution_monitor_attaching_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 675 · prototype

```
void boost::detail::boost_execution_monitor_attaching_signal_handler(int sig,siginfo_t * info,void * context)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755347)

<a id="sym-1755334"></a>

## boost::detail::signal_action::signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 682 · prototype

```
boost::detail::signal_action::signal_action()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755337)

Комментарий исходника

```
Constructor
```

<a id="sym-1755335"></a>

## boost::detail::signal_action::signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 683 · prototype

```
boost::detail::signal_action::signal_action(int sig,bool install,bool attach_dbg,char * alt_stack)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755338)

<a id="sym-1755336"></a>

## boost::detail::signal_action::~signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 684 · prototype

```
boost::detail::signal_action::~signal_action()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755339)

<a id="sym-1755337"></a>

## boost::detail::signal_action::signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 696 · function

```
boost::detail::signal_action::signal_action()
```

AST · строки 696–698

```
697 Инициализирует — : m_installed( false )
698 Пустое тело функции.
```

<a id="sym-1755338"></a>

## boost::detail::signal_action::signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 702 · function

```
boost::detail::signal_action::signal_action(int sig,bool install,bool attach_dbg,char * alt_stack)
```

AST · строки 702–729

```
703 Инициализирует — : m_sig( sig ) , m_installed( install )
706 Если ( !install )
707   Завершает вызов без значения
709 Вызывает std::memset( &m_new_action, 0, sizeof(struct sigaction) )
711 Вызывает BOOST_TEST_SYS_ASSERT( ::sigaction( m_sig , sigaction_ptr(), &m_new_action ) != -1 )
713 Если ( m_new_action.sa_sigaction || m_new_action.sa_handler )
714   Записывает в m_installed значение false
715   Завершает вызов без значения
718 Обновляет m_new_action.sa_flags операцией |= с SA_SIGINFO
719 Записывает в m_new_action.sa_sigaction значение attach_dbg ? &boost_execution_monitor_attaching_signal_handler : &boost_execution_monitor_jumping_signal_handler
721 Вызывает BOOST_TEST_SYS_ASSERT( sigemptyset( &m_new_action.sa_mask ) != -1 )
723 Ветка препроцессора — #ifdef BOOST_TEST_USE_ALT_STACK
724   Если ( alt_stack )
725     Обновляет m_new_action.sa_flags операцией |= с SA_ONSTACK
728 Вызывает BOOST_TEST_SYS_ASSERT( ::sigaction( m_sig, &m_new_action, &m_old_action ) != -1 )
```

<a id="sym-1755339"></a>

## boost::detail::signal_action::~signal_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 733 · function

```
boost::detail::signal_action::~signal_action()
```

AST · строки 733–737

```
735 Если ( m_installed )
736   Вызывает ::sigaction( m_sig, &m_old_action , sigaction_ptr() )
```

<a id="sym-1755340"></a>

## boost::detail::signal_handler::signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 748 · prototype

```
boost::detail::signal_handler::signal_handler(bool catch_system_errors,bool detect_fpe,unsigned long int timeout_microseconds,bool attach_dbg,char * alt_stack)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755344)

Комментарий исходника

```
Constructor
```

<a id="sym-1755341"></a>

## boost::detail::signal_handler::~signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 755 · prototype

```
boost::detail::signal_handler::~signal_handler()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755345)

Комментарий исходника

```
Destructor
```

<a id="sym-1755342"></a>

## boost::detail::signal_handler::jump_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 758 · function

```
sigjmp_buf & boost::detail::signal_handler::jump_buffer()
```

Границы Ctags · строки 758–763

```
760 Вызывает assert( !!s_active_handler )
762 Возвращает s_active_handler->m_sigjmp_buf
```

<a id="sym-1755343"></a>

## boost::detail::signal_handler::sys_sig

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 765 · function

```
system_signal_exception & boost::detail::signal_handler::sys_sig()
```

Границы Ctags · строки 765–770

```
767 Вызывает assert( !!s_active_handler )
769 Возвращает s_active_handler->m_sys_sig
```

<a id="sym-1755344"></a>

## boost::detail::signal_handler::signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 799 · function

```
boost::detail::signal_handler::signal_handler(bool catch_system_errors,bool detect_fpe,unsigned long int timeout_microseconds,bool attach_dbg,char * alt_stack)
```

AST · строки 799–838

```
804 Инициализирует — : m_prev_handler( s_active_handler ) , m_timeout_microseconds( timeout_microseconds ) , m_ILL_action ( SIGILL , catch_system_errors, attach_dbg, alt_stack ) , m_FPE_action ( SIGFPE , detect_fpe , attach_dbg, alt_stack ) , m_SEGV_action( SIGSEGV, catch_system_errors, attach_dbg, alt_stack ) , m_BUS_action ( SIGBUS , catch_system_errors, attach_dbg, alt_stack ) #ifdef BOOST_TEST_CATCH_SIGPOLL , m_POLL_action( SIGPOLL, catch_system_errors, attach_dbg, alt_stack ) #endif , m_ABRT_action( SIGABRT, catch_system_errors, attach_dbg, alt_stack ) , m_ALRM_action( SIGALRM, timeout_microseconds > 0, attach_dbg, alt_stack )
816 Записывает в s_active_handler значение this
818 Если ( m_timeout_microseconds > 0 )
819   Вызывает ::alarm( 0 )
820   Вызывает ::alarm( static_cast<unsigned int>(std::ceil(timeout_microseconds / 1E6) ))
823 Ветка препроцессора — #ifdef BOOST_TEST_USE_ALT_STACK
824   Если ( alt_stack )
825     Объявляет — stack_t sigstk;
826     Вызывает std::memset( &sigstk, 0, sizeof(stack_t) )
828     Вызывает BOOST_TEST_SYS_ASSERT( ::sigaltstack( 0, &sigstk ) != -1 )
830     Если ( sigstk.ss_flags & SS_DISABLE )
831       Записывает в sigstk.ss_sp значение alt_stack
832       Записывает в sigstk.ss_size значение BOOST_TEST_ALT_STACK_SIZE
833       Записывает в sigstk.ss_flags значение 0
834       Вызывает BOOST_TEST_SYS_ASSERT( ::sigaltstack( &sigstk, 0 ) != -1 )
```

<a id="sym-1755345"></a>

## boost::detail::signal_handler::~signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 842 · function

```
boost::detail::signal_handler::~signal_handler()
```

AST · строки 842–870

```
844 Вызывает assert( s_active_handler == this )
846 Если ( m_timeout_microseconds > 0 )
847   Вызывает ::alarm( 0 )
849 Ветка препроцессора — #ifdef BOOST_TEST_USE_ALT_STACK
850   Ветка препроцессора — #ifdef __GNUC__
854     Объявляет — stack_t sigstk = { 0, 0, 0 };
855     Ветка препроцессора — #else
856       Объявляет — stack_t sigstk = { };
859   Записывает в sigstk.ss_size значение MINSIGSTKSZ
860   Записывает в sigstk.ss_flags значение SS_DISABLE
861   Если ( ::sigaltstack( &sigstk, 0 ) == -1 )
862     Объявляет — int error_n = errno;
863     Операция — std::cerr << "******** errors disabling the alternate stack:" << std::endl << "\t#error:" << error_n << std::endl << "\t" << std::strerror( error_n ) << std::endl
869 Записывает в s_active_handler значение m_prev_handler
```

<a id="sym-1755346"></a>

## boost::detail::boost_execution_monitor_jumping_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 880 · function

```
void boost::detail::boost_execution_monitor_jumping_signal_handler(int sig,siginfo_t * info,void * context)
```

AST · строки 880–885

```
882 Вызывает signal_handler::sys_sig()( info, context )
884 Вызывает siglongjmp( signal_handler::jump_buffer(), sig )
```

<a id="sym-1755347"></a>

## boost::detail::boost_execution_monitor_attaching_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 889 · function

```
void boost::detail::boost_execution_monitor_attaching_signal_handler(int sig,siginfo_t * info,void * context)
```

AST · строки 889–896

```
891 Если ( !debug::attach_debugger( false ) )
892   Вызывает boost_execution_monitor_jumping_signal_handler( sig, info, context )
895 Вызывает BOOST_TEST_SYS_ASSERT( ::signal( sig, SIG_DFL ) != SIG_ERR )
```

<a id="sym-1755348"></a>

## boost::execution_monitor::catch_signals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 909 · function

```
int boost::execution_monitor::catch_signals(boost::function<int ()> const & F)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING)
```

AST · строки 909–934

```
911 Объявляет — using namespace detail;
913 Ветка препроцессора — #if defined(__CYGWIN__)
914   Записывает в p_catch_system_errors.value значение false
917 Ветка препроцессора — #ifdef BOOST_TEST_USE_ALT_STACK
918   Если ( !!p_use_alt_stack && !m_alt_stack )
919     Вызывает m_alt_stack.reset( new char[BOOST_TEST_ALT_STACK_SIZE] )
920   Ветка препроцессора — #else
921     Записывает в p_use_alt_stack.value значение false
924 Объявляет — signal_handler local_signal_handler( p_catch_system_errors, p_catch_system_errors || (p_detect_fp_exceptions != fpe::BOOST_FPE_OFF), p_timeout, p_auto_start_dbg, !p_use_alt_stack ? 0 : m_alt_stack.get() );
930 Если ( !sigsetjmp( signal_handler::jump_buffer(), 1 ) )
931   Возвращает detail::do_invoke( m_custom_translators , F )
932 Иначе
933   Вызывает BOOST_TEST_I_THROW( local_signal_handler.sys_sig() )
```

<a id="sym-1755349"></a>

## boost::__anoncd09a02c0211::_set_se_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 945 · function

```
void boost::__anoncd09a02c0211::_set_se_translator(void *)
```

AST · строки 945–945

```
945 Пустое тело функции.
```

<a id="sym-1755350"></a>

## boost::detail::system_signal_exception::system_signal_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 957 · function

```
boost::detail::system_signal_exception::system_signal_exception(execution_monitor * em)
```

AST · строки 957–963

```
958 Инициализирует — : m_em( em ) , m_se_id( 0 ) , m_fault_address( 0 ) , m_dir( false ) , m_timeout( false )
963 Пустое тело функции.
```

<a id="sym-1755351"></a>

## boost::detail::system_signal_exception::set_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 965 · prototype

```
void boost::detail::system_signal_exception::set_timed_out()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755355)

<a id="sym-1755352"></a>

## boost::detail::system_signal_exception::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 966 · prototype

```
void boost::detail::system_signal_exception::report() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1756.md#sym-1755331) · [вариант 2](symbols-1756.md#sym-1755357) · [вариант 3](symbols-1756.md#sym-1755361)

<a id="sym-1755353"></a>

## boost::detail::system_signal_exception::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 967 · prototype

```
int boost::detail::system_signal_exception::operator ()(unsigned id,_EXCEPTION_POINTERS * exps)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755356)

<a id="sym-1755354"></a>

## boost::detail::seh_catch_preventer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 983 · function

```
void boost::detail::seh_catch_preventer(unsigned,_EXCEPTION_POINTERS *)
```

AST · строки 983–986

```
985 Выбрасывает исключение — throw;
```

<a id="sym-1755355"></a>

## boost::detail::system_signal_exception::set_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 992 · function

```
void boost::detail::system_signal_exception::set_timed_out()
```

Выполняет присваивание m_timeout из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 992–995

```
994 Записывает в m_timeout значение true
```

<a id="sym-1755356"></a>

## boost::detail::system_signal_exception::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1000 · function

```
int boost::detail::system_signal_exception::operator ()(unsigned id,_EXCEPTION_POINTERS * exps)
```

AST с фрагментами · строки 1000–1044

```
1002 Объявляет — const unsigned MSFT_CPP_EXCEPT = 0xE06d7363;
1005 Если ( id == MSFT_CPP_EXCEPT )
1006   Возвращает EXCEPTION_CONTINUE_SEARCH
1009 Если ( !m_em->p_catch_system_errors )
1010   Если ( !m_em->p_detect_fp_exceptions )
1011     Возвращает EXCEPTION_CONTINUE_SEARCH
1013   Выбор ветви — switch( id )
1014     Ветка EXCEPTION_FLT_DIVIDE_BY_ZERO
1015     Ветка EXCEPTION_FLT_STACK_CHECK
1016     Ветка EXCEPTION_FLT_DENORMAL_OPERAND
1017     Ветка EXCEPTION_FLT_INEXACT_RESULT
1018     Ветка EXCEPTION_FLT_OVERFLOW
1019     Ветка EXCEPTION_FLT_UNDERFLOW
1020     Ветка EXCEPTION_FLT_INVALID_OPERATION
1021     Ветка STATUS_FLOAT_MULTIPLE_FAULTS
1022     Ветка STATUS_FLOAT_MULTIPLE_TRAPS
1023       Выходит из ближайшего цикла или switch — break;
1024     Ветка default
1025       Возвращает EXCEPTION_CONTINUE_SEARCH
1029 Если ( !!m_em->p_auto_start_dbg && debug::attach_debugger( false ) )
1030   Записывает в m_em->p_catch_system_errors.value значение false
1031   Ветка препроцессора — #if BOOST_WORKAROUND( BOOST_MSVC, <= 1310)
1032     Вызывает _set_se_translator( &seh_catch_preventer )
1034   Возвращает EXCEPTION_CONTINUE_EXECUTION
1037 Записывает в m_se_id значение id
1038 Если ( m_se_id == EXCEPTION_ACCESS_VIOLATION && exps->ExceptionRecord->NumberParameters == 2 )
1039   Записывает в m_fault_address значение (void*)exps->ExceptionRecord->ExceptionInformation[1]
1040   Записывает в m_dir значение exps->ExceptionRecord->ExceptionInformation[0] == 0
1043 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1755357"></a>

## boost::detail::system_signal_exception::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1049 · function

```
void boost::detail::system_signal_exception::report() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING) → #elif defined(BOOST_SEH_BASED_SIGNAL_HANDLING)
```

AST с фрагментами · строки 1049–1158

```
1051 Выбор ветви — switch( m_se_id )
1053   Ветка EXCEPTION_ACCESS_VIOLATION
1054     Если ( !m_fault_address )
1055       Вызывает detail::report_error( execution_exception::system_fatal_error, "memory access violation" )
1056     Иначе
1057       Вызывает detail::report_error( execution_exception::system_fatal_error, "memory access violation occurred at address 0x%" BOOST_TEST_PRIxPTR ", while attempting to %s", m_fault_address, m_dir ? " read inaccessible data" : " write to an inaccessible (or protected) address" )
1064     Выходит из ближайшего цикла или switch — break;
1067   Ветка EXCEPTION_ILLEGAL_INSTRUCTION
1068     Вызывает detail::report_error( execution_exception::system_fatal_error, "illegal instruction" )
1069     Выходит из ближайшего цикла или switch — break;
1071   Ветка EXCEPTION_PRIV_INSTRUCTION
1072     Вызывает detail::report_error( execution_exception::system_fatal_error, "tried to execute an instruction whose operation is not allowed in the current machine mode" )
1073     Выходит из ближайшего цикла или switch — break;
1075   Ветка EXCEPTION_IN_PAGE_ERROR
1076     Вызывает detail::report_error( execution_exception::system_fatal_error, "access to a memory page that is not present" )
1077     Выходит из ближайшего цикла или switch — break;
1079   Ветка EXCEPTION_STACK_OVERFLOW
1080     Вызывает detail::report_error( execution_exception::system_fatal_error, "stack overflow" )
1081     Выходит из ближайшего цикла или switch — break;
1083   Ветка EXCEPTION_NONCONTINUABLE_EXCEPTION
1084     Вызывает detail::report_error( execution_exception::system_fatal_error, "tried to continue execution after a non continuable exception occurred" )
1085     Выходит из ближайшего цикла или switch — break;
1088   Ветка EXCEPTION_DATATYPE_MISALIGNMENT
1089     Вызывает detail::report_error( execution_exception::system_error, "data misalignment" )
1090     Выходит из ближайшего цикла или switch — break;
1092   Ветка EXCEPTION_INT_DIVIDE_BY_ZERO
1093     Вызывает detail::report_error( execution_exception::system_error, "integer divide by zero" )
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка EXCEPTION_INT_OVERFLOW
1097     Вызывает detail::report_error( execution_exception::system_error, "integer overflow" )
1098     Выходит из ближайшего цикла или switch — break;
1100   Ветка EXCEPTION_ARRAY_BOUNDS_EXCEEDED
1101     Вызывает detail::report_error( execution_exception::system_error, "array bounds exceeded" )
1102     Выходит из ближайшего цикла или switch — break;
1104   Ветка EXCEPTION_FLT_DIVIDE_BY_ZERO
1105     Вызывает detail::report_error( execution_exception::system_error, "floating point divide by zero" )
1106     Выходит из ближайшего цикла или switch — break;
1108   Ветка EXCEPTION_FLT_STACK_CHECK
1109     Вызывает detail::report_error( execution_exception::system_error, "stack overflowed or underflowed as the result of a floating-point operation" )
1111     Выходит из ближайшего цикла или switch — break;
1113   Ветка EXCEPTION_FLT_DENORMAL_OPERAND
1114     Вызывает detail::report_error( execution_exception::system_error, "operand of floating point operation is denormal" )
1116     Выходит из ближайшего цикла или switch — break;
1118   Ветка EXCEPTION_FLT_INEXACT_RESULT
1119     Вызывает detail::report_error( execution_exception::system_error, "result of a floating-point operation cannot be represented exactly" )
1121     Выходит из ближайшего цикла или switch — break;
1123   Ветка EXCEPTION_FLT_OVERFLOW
1124     Вызывает detail::report_error( execution_exception::system_error, "exponent of a floating-point operation is greater than the magnitude allowed by the corresponding type" )
1126     Выходит из ближайшего цикла или switch — break;
1128   Ветка EXCEPTION_FLT_UNDERFLOW
1129     Вызывает detail::report_error( execution_exception::system_error, "exponent of a floating-point operation is less than the magnitude allowed by the corresponding type" )
1131     Выходит из ближайшего цикла или switch — break;
1133   Ветка EXCEPTION_FLT_INVALID_OPERATION
1134     Вызывает detail::report_error( execution_exception::system_error, "floating point error" )
1135     Выходит из ближайшего цикла или switch — break;
1137   Ветка STATUS_FLOAT_MULTIPLE_FAULTS
1138     Вызывает detail::report_error( execution_exception::system_error, "multiple floating point errors" )
1139     Выходит из ближайшего цикла или switch — break;
1141   Ветка STATUS_FLOAT_MULTIPLE_TRAPS
1142     Вызывает detail::report_error( execution_exception::system_error, "multiple floating point errors" )
1143     Выходит из ближайшего цикла или switch — break;
1145   Ветка EXCEPTION_BREAKPOINT
1146     Вызывает detail::report_error( execution_exception::system_error, "breakpoint encountered" )
1147     Выходит из ближайшего цикла или switch — break;
1149   Ветка default
1150     Если ( m_timeout )
1151       Вызывает detail::report_error(execution_exception::timeout_error, "timeout while executing function")
1153     Иначе
1154       Вызывает detail::report_error( execution_exception::system_error, "unrecognized exception. Id: 0x%" BOOST_TEST_PRIxPTR, m_se_id )
1156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755358"></a>

## boost::detail::assert_reporting_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1167 · function

```
int BOOST_TEST_CALL_DECL boost::detail::assert_reporting_function(int reportType,char * userMessage,int *)
```

AST · строки 1167–1174

```
1170 Если ( reportType == BOOST_TEST_CRT_ASSERT || reportType == BOOST_TEST_CRT_ERROR )
1171   Вызывает detail::report_error( reportType == BOOST_TEST_CRT_ASSERT ? execution_exception::user_error : execution_exception::system_error, userMessage )
1173 Возвращает 0
```

<a id="sym-1755359"></a>

## boost::detail::invalid_param_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1179 · function

```
void BOOST_TEST_CALL_DECL boost::detail::invalid_param_handler(wchar_t const *,wchar_t const *,wchar_t const *,unsigned,uintptr_t)
```

Передаёт управление detail::report_error с аргументами  execution_exception::user_error, "Invalid parameter detected by C runtime library" . Сам вызов записан как отдельная инструкция.

AST · строки 1179–1187

```
1185 Вызывает detail::report_error( execution_exception::user_error, "Invalid parameter detected by C runtime library" )
```

<a id="sym-1755360"></a>

## boost::execution_monitor::catch_signals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1198 · function

```
int boost::execution_monitor::catch_signals(boost::function<int ()> const & F)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING) → #elif defined(BOOST_SEH_BASED_SIGNAL_HANDLING)
```

AST с фрагментами · строки 1198–1280

```
1200 Объявляет — _invalid_parameter_handler old_iph = _invalid_parameter_handler();
1201 Объявляет — BOOST_TEST_CRT_HOOK_TYPE old_crt_hook = 0;
1203 Если ( p_catch_system_errors )
1204   Записывает в old_crt_hook значение BOOST_TEST_CRT_SET_HOOK( &detail::assert_reporting_function )
1206   Записывает в old_iph значение _set_invalid_parameter_handler( reinterpret_cast<_invalid_parameter_handler>( &detail::invalid_param_handler ) )
1208 Иначе
1208   Если ( !p_detect_fp_exceptions )
1209     Ветка препроцессора — #if BOOST_WORKAROUND( BOOST_MSVC, <= 1310)
1210       Вызывает _set_se_translator( &detail::seh_catch_preventer )
1214 Ветка препроцессора — #if defined(BOOST_TEST_WIN32_WAITABLE_TIMERS)
1215   Объявляет — HANDLE htimer = INVALID_HANDLE_VALUE;
1216   Объявляет — BOOL bTimerSuccess = FALSE;
1218   Если ( p_timeout )
1219     Записывает в htimer значение ::CreateWaitableTimer( NULL, TRUE, NULL)
1224     Если ( htimer != INVALID_HANDLE_VALUE )
1225       Объявляет — LARGE_INTEGER liDueTime;
1226       Записывает в liDueTime.QuadPart значение - static_cast<LONGLONG>(p_timeout) * 10ll
1228       Записывает в bTimerSuccess значение ::SetWaitableTimer( htimer, &liDueTime, 0, 0, 0, FALSE)
1239 Объявляет — detail::system_signal_exception SSE( this );
1241 Объявляет — int ret_val = 0;
1243 Объявляет — bool l_catch_system_errors = p_catch_system_errors;
1245 Операция — __try { __try { ret_val = detail::do_invoke( m_custom_translators, F ); } __except( SSE( GetExceptionCode(), GetExceptionInformation() ) ) { throw SSE; } // we check for time outs: we do not have any signaling facility on Win32 // however, we signal a timeout as a hard error as for the other operating systems // and throw the signal error handler if( bTimerSuccess && htimer != INVALID_HANDLE_VALUE) { if (::WaitForSingleObject(htimer, 0) == WAIT_OBJECT_0) { SSE.set_timed_out(); throw SSE; } } } __finally { #if defined(BOOST_TEST_WIN32_WAITABLE_TIMERS) if( htimer != INVALID_HANDLE_VALUE ) { ::CloseHandle(htimer); } #endif if( l_catch_system_errors ) { BOOST_TEST_CRT_SET_HOOK( old_crt_hook ); _set_invalid_parameter_handler( old_iph ); } }
1279 Возвращает ret_val
```

<a id="sym-1755361"></a>

## boost::detail::system_signal_exception::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1290 · function

```
void boost::detail::system_signal_exception::report() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING) → #elif defined(BOOST_SEH_BASED_SIGNAL_HANDLING) → #else // default signal handler
```

AST · строки 1290–1290

```
1290 Пустое тело функции.
```

<a id="sym-1755362"></a>

## boost::execution_monitor::catch_signals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1296 · function

```
int boost::execution_monitor::catch_signals(boost::function<int ()> const & F)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_TEST_EXECUTION_MONITOR_IPP_012205GER
#if defined(BOOST_SIGACTION_BASED_SIGNAL_HANDLING) → #elif defined(BOOST_SEH_BASED_SIGNAL_HANDLING) → #else // default signal handler
```

Возвращает результат detail::do_invoke с аргументами  m_custom_translators , F . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1296–1299

```
1298 Возвращает detail::do_invoke( m_custom_translators , F )
```

<a id="sym-1755363"></a>

## boost::execution_monitor::execution_monitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1309 · function

```
boost::execution_monitor::execution_monitor()
```

AST · строки 1309–1315

```
1310 Инициализирует — : p_catch_system_errors( true ) , p_auto_start_dbg( false ) , p_timeout( 0 ) , p_use_alt_stack( true ) , p_detect_fp_exceptions( fpe::BOOST_FPE_OFF )
1315 Пустое тело функции.
```

<a id="sym-1755364"></a>

## boost::execution_monitor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1320 · function

```
int boost::execution_monitor::execute(boost::function<int ()> const & F)
```

AST с фрагментами · строки 1320–1407

```
1322 Если ( debug::under_debugger() )
1323   Записывает в p_catch_system_errors.value значение false
1325 Операция — BOOST_TEST_I_TRY { detail::fpe_except_guard G( p_detect_fp_exceptions ); boost::ignore_unused( G )
1329 Возвращает catch_signals( F )
```

<a id="sym-1755365"></a>

## boost::detail::forward::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1414 · function

```
boost::detail::forward::forward(boost::function<void ()> const & F)
```

AST · строки 1414–1414

```
1414 Инициализирует — : m_F( F )
1414 Пустое тело функции.
```

<a id="sym-1755366"></a>

## boost::detail::forward::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1416 · function

```
int boost::detail::forward::operator ()()
```

AST · строки 1416–1416

```
1416 Вызывает m_F()
1416 Возвращает 0
```

<a id="sym-1755367"></a>

## boost::execution_monitor::vexecute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1423 · function

```
void boost::execution_monitor::vexecute(boost::function<void ()> const & F)
```

AST · строки 1423–1426

```
1425 Вызывает execute( detail::forward( F ) )
```

<a id="sym-1755368"></a>

## boost::system_error::system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1432 · function

```
boost::system_error::system_error(char const * exp)
```

Границы Ctags · строки 1432–1439

```
1439 Пустое тело функции.
```

<a id="sym-1755369"></a>

## boost::execution_exception::execution_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1447 · function

```
boost::execution_exception::execution_exception(error_code ec_,const_string what_msg_,location const & location_)
```

AST · строки 1447–1451

```
1448 Инициализирует — : m_error_code( ec_ ) , m_what( what_msg_.empty() ? BOOST_TEST_L( "uncaught exception, system error or abort requested" ) : what_msg_ ) , m_location( location_ )
1451 Пустое тело функции.
```

<a id="sym-1755370"></a>

## boost::execution_exception::location::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1455 · function

```
boost::execution_exception::location::location(char const * file_name,size_t line_num,char const * func)
```

Границы Ctags · строки 1455–1459

```
1459 Пустое тело функции.
```

<a id="sym-1755371"></a>

## boost::execution_exception::location::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1461 · function

```
boost::execution_exception::location::location(const_string file_name,size_t line_num,char const * func)
```

Границы Ctags · строки 1461–1465

```
1465 Пустое тело функции.
```

<a id="sym-1755372"></a>

## boost::fpe::enable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1476 · function

```
unsigned boost::fpe::enable(unsigned mask)
```

AST с фрагментами · строки 1476–1508

```
1478 Вызывает boost::ignore_unused(mask)
1479 Ветка препроцессора — #if defined(BOOST_TEST_FPE_SUPPORT_WITH_SEH__)
1480   Вызывает _clearfp()
1482   Ветка препроцессора — #if BOOST_WORKAROUND( BOOST_MSVC, <= 1310)
1483     Объявляет — unsigned old_cw = ::_controlfp( 0, 0 );
1484     Вызывает ::_controlfp( old_cw & ~mask, BOOST_FPE_ALL )
1485     Ветка препроцессора — #else
1486       Объявляет — unsigned old_cw;
1487       Если ( ::_controlfp_s( &old_cw, 0, 0 ) != 0 )
1488         Возвращает BOOST_FPE_INV
1491       Если ( ::_controlfp_s( 0, old_cw & ~mask, BOOST_FPE_ALL ) != 0 )
1492         Возвращает BOOST_FPE_INV
1494   Возвращает ~old_cw & BOOST_FPE_ALL
1496   Ветка препроцессора — #elif defined(BOOST_TEST_FPE_SUPPORT_WITH_GLIBC_EXTENSIONS__)
1498     Если (BOOST_FPE_ALL == BOOST_FPE_OFF)
1500       Возвращает BOOST_FPE_OFF
1501     Вызывает feclearexcept(BOOST_FPE_ALL)
1502     Объявляет — int res = feenableexcept( mask );
1503     Возвращает res == -1 ? (unsigned)BOOST_FPE_INV : (unsigned)res
1504     Ветка препроцессора — #else
1506       Возвращает BOOST_FPE_OFF
```

<a id="sym-1755373"></a>

## boost::fpe::disable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/execution_monitor.ipp, строка 1513 · function

```
unsigned boost::fpe::disable(unsigned mask)
```

AST с фрагментами · строки 1513–1544

```
1515 Вызывает boost::ignore_unused(mask)
1517 Ветка препроцессора — #if defined(BOOST_TEST_FPE_SUPPORT_WITH_SEH__)
1518   Вызывает _clearfp()
1519   Ветка препроцессора — #if BOOST_WORKAROUND( BOOST_MSVC, <= 1310)
1520     Объявляет — unsigned old_cw = ::_controlfp( 0, 0 );
1521     Вызывает ::_controlfp( old_cw | mask, BOOST_FPE_ALL )
1522     Ветка препроцессора — #else
1523       Объявляет — unsigned old_cw;
1524       Если ( ::_controlfp_s( &old_cw, 0, 0 ) != 0 )
1525         Возвращает BOOST_FPE_INV
1528       Если ( ::_controlfp_s( 0, old_cw | mask, BOOST_FPE_ALL ) != 0 )
1529         Возвращает BOOST_FPE_INV
1531   Возвращает ~old_cw & BOOST_FPE_ALL
1533   Ветка препроцессора — #elif defined(BOOST_TEST_FPE_SUPPORT_WITH_GLIBC_EXTENSIONS__)
1534     Если (BOOST_FPE_ALL == BOOST_FPE_OFF)
1536       Возвращает BOOST_FPE_INV
1537     Вызывает feclearexcept(BOOST_FPE_ALL)
1538     Объявляет — int res = fedisableexcept( mask );
1539     Возвращает res == -1 ? (unsigned)BOOST_FPE_INV : (unsigned)res
1540     Ветка препроцессора — #else
1542       Возвращает BOOST_FPE_INV
```

<a id="sym-1755374"></a>

## boost::unit_test::framework::impl::order_info::order_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 83 · function

```
boost::unit_test::framework::impl::order_info::order_info()
```

AST · строки 83–83

```
83 Инициализирует — : depth(-1)
83 Пустое тело функции.
```

<a id="sym-1755375"></a>

## boost::unit_test::framework::impl::get_tu_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 95 · function

```
test_unit_id boost::unit_test::framework::impl::get_tu_parent(test_unit_id tu_id)
```

AST · строки 95–98

```
97 Возвращает framework::get( tu_id, TUT_ANY ).p_parent_id
```

<a id="sym-1755376"></a>

## boost::unit_test::framework::impl::tu_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 103 · function

```
int boost::unit_test::framework::impl::tu_depth(test_unit_id tu_id,test_unit_id master_tu_id,order_info_per_tu & tuoi)
```

AST · строки 103–114

```
105 Если ( tu_id == master_tu_id )
106   Возвращает 0
108 Объявляет — order_info& info = tuoi[tu_id];
110 Если ( info.depth == -1 )
111   Записывает в info.depth значение tu_depth( get_tu_parent( tu_id ), master_tu_id, tuoi ) + 1
113 Возвращает info.depth
```

<a id="sym-1755377"></a>

## boost::unit_test::framework::impl::collect_dependant_siblings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 119 · function

```
void boost::unit_test::framework::impl::collect_dependant_siblings(test_unit_id from,test_unit_id to,test_unit_id master_tu_id,order_info_per_tu & tuoi)
```

AST · строки 119–144

```
121 Объявляет — int from_depth = tu_depth( from, master_tu_id, tuoi );
122 Объявляет — int to_depth = tu_depth( to, master_tu_id, tuoi );
124 Цикл с условием — while(from_depth > to_depth)
125   Записывает в from значение get_tu_parent( from )
126   Операция — --from_depth
129 Цикл с условием — while(from_depth < to_depth)
130   Записывает в to значение get_tu_parent( to )
131   Операция — --to_depth
134 Цикл с условием — while(true)
135   Объявляет — test_unit_id from_parent = get_tu_parent( from );
136   Объявляет — test_unit_id to_parent = get_tu_parent( to );
137   Если ( from_parent == to_parent )
138     Выходит из ближайшего цикла или switch — break;
139   Записывает в from значение from_parent
140   Записывает в to значение to_parent
143 Вызывает tuoi[from].dependant_siblings.push_back( to )
```

<a id="sym-1755378"></a>

## boost::unit_test::framework::impl::assign_sibling_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 149 · function

```
counter_t boost::unit_test::framework::impl::assign_sibling_rank(test_unit_id tu_id,order_info_per_tu & tuoi)
```

AST с фрагментами · строки 149–169

```
151 Объявляет — test_unit& tu = framework::get( tu_id, TUT_ANY );
153 Вызывает BOOST_TEST_SETUP_ASSERT( tu.p_sibling_rank != (std::numeric_limits<counter_t>::max)(), "Cyclic dependency detected involving test unit \"" + tu.full_name() + "\"" )
156 Если ( tu.p_sibling_rank != 0 )
157   Возвращает tu.p_sibling_rank
159 Объявляет — order_info const& info = tuoi[tu_id];
162 Записывает в tu.p_sibling_rank.value значение (std::numeric_limits<counter_t>::max)()
164 Объявляет — counter_t new_rank = 1;
165 Обновляет BOOST_TEST_FOREACH( test_unit_id, sibling_id, info.dependant_siblings ) операцией new_rank = с (std::max)(new_rank, assign_sibling_rank( sibling_id, tuoi ) + 1)
168 Возвращает tu.p_sibling_rank.value = new_rank
```

<a id="sym-1755379"></a>

## boost::unit_test::framework::impl::invoke_init_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 178 · function

```
void boost::unit_test::framework::impl::invoke_init_func(init_unit_test_func init_func)
```

AST · строки 178–188

```
180 Ветка препроцессора — #ifdef BOOST_TEST_ALTERNATIVE_INIT_API
181   Вызывает BOOST_TEST_I_ASSRT( (*init_func)(), std::runtime_error( "test module initialization failed" ) )
182   Ветка препроцессора — #else
183     Объявляет — test_suite* manual_test_units = (*init_func)( framework::master_test_suite().argc, framework::master_test_suite().argv );
185     Если ( manual_test_units )
186       Вызывает framework::master_test_suite().add( manual_test_units )
```

<a id="sym-1755380"></a>

## boost::unit_test::framework::impl::name_filter::component::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 196 · function

```
boost::unit_test::framework::impl::name_filter::component::component(const_string name)
```

AST · строки 196–216

```
198 Если ( name == "*" )
199   Записывает в m_kind значение SFK_ALL
200 Иначе
200   Если ( first_char( name ) == '*' && last_char( name ) == '*' )
201     Записывает в m_kind значение SFK_SUBSTR
202     Записывает в m_name значение name.substr( 1, name.size()-1 )
204   Иначе
204     Если ( first_char( name ) == '*' )
205       Записывает в m_kind значение SFK_TRAILING
206       Записывает в m_name значение name.substr( 1 )
208     Иначе
208       Если ( last_char( name ) == '*' )
209         Записывает в m_kind значение SFK_LEADING
210         Записывает в m_name значение name.substr( 0, name.size()-1 )
212       Иначе
213         Записывает в m_kind значение SFK_MATCH
214         Записывает в m_name значение name
```

<a id="sym-1755381"></a>

## boost::unit_test::framework::impl::name_filter::component::pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 218 · function

```
bool boost::unit_test::framework::impl::name_filter::component::pass(test_unit const & tu) const
```

AST · строки 218–235

```
220 Объявляет — const_string name( tu.p_name );
222 Выбор ветви — switch( m_kind )
223   Ветка default
224   Ветка SFK_ALL
225     Возвращает true
226   Ветка SFK_LEADING
227     Возвращает name.substr( 0, m_name.size() ) == m_name
228   Ветка SFK_TRAILING
229     Возвращает name.size() >= m_name.size() && name.substr( name.size() - m_name.size() ) == m_name
230   Ветка SFK_SUBSTR
231     Возвращает name.find( m_name ) != const_string::npos
232   Ветка SFK_MATCH
233     Возвращает m_name == tu.p_name.get()
```

<a id="sym-1755382"></a>

## boost::unit_test::framework::impl::name_filter::name_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 244 · function

```
boost::unit_test::framework::impl::name_filter::name_filter(test_unit_id_list & targ_list,const_string filter_expr)
```

AST с фрагментами · строки 244–259

```
244 Инициализирует — : m_targ_list( targ_list ), m_depth( 0 )
246 Ветка препроцессора — #ifdef BOOST_TEST_SUPPORT_TOKEN_ITERATOR
247   Объявляет — utils::string_token_iterator tit( filter_expr, (utils::dropped_delimeters = "/", utils::kept_delimeters = utils::dt_none) );
250   Цикл с условием — while( tit != utils::string_token_iterator() )
251     Вызывает m_components.push_back( std::vector<component>( utils::string_token_iterator( *tit, (utils::dropped_delimeters = ",", utils::kept_delimeters = utils::dt_none) ), utils::string_token_iterator() )
256     Операция — ++tit
```

<a id="sym-1755383"></a>

## boost::unit_test::framework::impl::name_filter::filter_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 262 · function

```
bool boost::unit_test::framework::impl::name_filter::filter_unit(test_unit const & tu)
```

AST · строки 262–274

```
265 Если ( m_depth == 0 )
266   Возвращает true
269 Объявляет — std::vector<component> const& filters = m_components[m_depth-1];
272 Объявляет — using namespace boost::placeholders;
273 Возвращает std::find_if( filters.begin(), filters.end(), bind( &component::pass, _1, boost::ref(tu) ) ) != filters.end()
```

<a id="sym-1755384"></a>

## boost::unit_test::framework::impl::name_filter::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 277 · function

```
void boost::unit_test::framework::impl::name_filter::visit(test_case const & tc)
```

AST · строки 277–282

```
280 Если ( m_depth == m_components.size() && filter_unit( tc ) )
281   Вызывает m_targ_list.push_back( tc.p_id )
```

<a id="sym-1755385"></a>

## boost::unit_test::framework::impl::name_filter::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 283 · function

```
bool boost::unit_test::framework::impl::name_filter::test_suite_start(test_suite const & ts)
```

AST · строки 283–296

```
285 Если ( !filter_unit( ts ) )
286   Возвращает false
288 Если ( m_depth < m_components.size() )
289   Операция — ++m_depth
290   Возвращает true
293 Вызывает m_targ_list.push_back( ts.p_id )
295 Возвращает false
```

<a id="sym-1755386"></a>

## boost::unit_test::framework::impl::name_filter::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 297 · function

```
void boost::unit_test::framework::impl::name_filter::test_suite_finish(test_suite const &)
```

AST · строки 297–300

```
299 Операция — --m_depth
```

<a id="sym-1755387"></a>

## boost::unit_test::framework::impl::label_filter::label_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 316 · function

```
boost::unit_test::framework::impl::label_filter::label_filter(test_unit_id_list & targ_list,const_string label)
```

AST · строки 316–319

```
317 Инициализирует — : m_targ_list( targ_list ) , m_label( label )
319 Пустое тело функции.
```

<a id="sym-1755388"></a>

## boost::unit_test::framework::impl::label_filter::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 323 · function

```
bool boost::unit_test::framework::impl::label_filter::visit(test_unit const & tu)
```

AST · строки 323–332

```
325 Если ( tu.has_label( m_label ) )
327   Вызывает m_targ_list.push_back( tu.p_id )
328   Возвращает false
331 Возвращает true
```

<a id="sym-1755389"></a>

## boost::unit_test::framework::impl::set_run_status::set_run_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 345 · function

```
boost::unit_test::framework::impl::set_run_status::set_run_status(test_unit::run_status rs,test_unit_id_list * dep_collector=0)
```

AST · строки 345–348

```
346 Инициализирует — : m_new_status( rs ) , m_dep_collector( dep_collector )
348 Пустое тело функции.
```

<a id="sym-1755390"></a>

## boost::unit_test::framework::impl::set_run_status::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 351 · function

```
bool boost::unit_test::framework::impl::set_run_status::visit(test_unit const & tu)
```

AST с фрагментами · строки 351–368

```
353 Записывает в const_cast<test_unit&>(tu).p_run_status.value значение m_new_status == test_unit::RS_INVALID ? tu.p_default_status : m_new_status
354 Если ( m_dep_collector )
355   Вызывает BOOST_TEST_FOREACH( test_unit_id, dep_id, tu.p_dependencies.get() )
356   Объявляет — test_unit const& dep = framework::get( dep_id, TUT_ANY );
358   Если ( dep.p_run_status == tu.p_run_status )
359     Переходит к следующей итерации — continue;
361   Вызывает BOOST_TEST_FRAMEWORK_MESSAGE( "Including test " << dep.p_type_name << ' ' << dep.full_name() << " as a dependency of test " << tu.p_type_name << ' ' << tu.full_name() )
364   Вызывает m_dep_collector->push_back( dep_id )
367 Возвращает true
```

<a id="sym-1755391"></a>

## boost::unit_test::framework::impl::add_filtered_test_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 381 · function

```
void boost::unit_test::framework::impl::add_filtered_test_units(test_unit_id master_tu_id,const_string filter,test_unit_id_list & targ)
```

AST · строки 381–393

```
384 Если ( filter[0] == '@' )
385   Вызывает filter.trim_left( 1 )
386   Объявляет — label_filter lf( targ, filter );
387   Вызывает traverse_test_tree( master_tu_id, lf, true )
389 Иначе
390   Объявляет — name_filter nf( targ, filter );
391   Вызывает traverse_test_tree( master_tu_id, nf, true )
```

<a id="sym-1755392"></a>

## boost::unit_test::framework::impl::parse_filters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 398 · function

```
bool boost::unit_test::framework::impl::parse_filters(test_unit_id master_tu_id,test_unit_id_list & tu_to_enable,test_unit_id_list & tu_to_disable)
```

AST с фрагментами · строки 398–438

```
401 Объявляет — bool had_selector_filter = false;
403 Объявляет — std::vector<std::string> const& filters = runtime_config::get<std::vector<std::string> >( runtime_config::btrt_run_filters );
405 Вложенное определение — BOOST_TEST_FOREACH( const_string, filter, filters ) {
437 Возвращает had_selector_filter
```

<a id="sym-1755393"></a>

## boost::unit_test::framework::impl::random_shuffle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 444 · function

```
void boost::unit_test::framework::impl::random_shuffle(RandomIt first,RandomIt last,RandomFunc & r)
```

AST · строки 444–455

```
446 Операция — typedef typename std::iterator_traits<RandomIt>::difference_type difference_type;
447 Объявляет — difference_type n = last - first;
448 Цикл — for (difference_type i = n-1; i > 0; --i)
449   Объявляет — difference_type j = r(i+1);
450   Если (j != i)
451     Объявляет — using std::swap;
452     Вызывает swap(first[i], first[j])
```

<a id="sym-1755394"></a>

## boost::unit_test::framework::impl::global_fixture_handle::global_fixture_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 462 · function

```
boost::unit_test::framework::impl::global_fixture_handle::global_fixture_handle(test_unit_fixture * fixture)
```

AST · строки 462–462

```
462 Инициализирует — : m_global_fixture(fixture)
462 Пустое тело функции.
```

<a id="sym-1755395"></a>

## boost::unit_test::framework::impl::global_fixture_handle::~global_fixture_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 463 · function

```
boost::unit_test::framework::impl::global_fixture_handle::~global_fixture_handle()
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-1755396"></a>

## boost::unit_test::framework::impl::global_fixture_handle::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 465 · function

```
void boost::unit_test::framework::impl::global_fixture_handle::setup()
```

Передаёт управление m_global_fixture->setup без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 465–467

```
466 Вызывает m_global_fixture->setup()
```

<a id="sym-1755397"></a>

## boost::unit_test::framework::impl::global_fixture_handle::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 468 · function

```
void boost::unit_test::framework::impl::global_fixture_handle::teardown()
```

Передаёт управление m_global_fixture->teardown без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 468–470

```
469 Вызывает m_global_fixture->teardown()
```

<a id="sym-1755398"></a>

## boost::unit_test::framework::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 487 · function

```
boost::unit_test::framework::state::state()
```

AST · строки 487–497

```
488 Инициализирует — : m_master_test_suite( 0 ) , m_curr_test_unit( INV_TEST_UNIT_ID ) , m_next_test_case_id( MIN_TEST_CASE_ID ) , m_next_test_suite_id( MIN_TEST_SUITE_ID ) , m_test_in_progress( false ) , m_context_idx( 0 ) , m_log_sinks( ) , m_report_sink( std::cerr )
496 Пустое тело функции.
```

<a id="sym-1755399"></a>

## boost::unit_test::framework::state::~state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 499 · function

```
boost::unit_test::framework::state::~state()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 499–499

```
499 Вызывает clear()
```

<a id="sym-1755400"></a>

## boost::unit_test::framework::state::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 501 · function

```
void boost::unit_test::framework::state::clear()
```

AST · строки 501–513

```
503 Цикл с условием — while( !m_test_units.empty() )
504   Объявляет — test_unit_store::value_type const& tu = *m_test_units.begin();
505   Объявляет — test_unit const* tu_ptr = tu.second;
508   Если ( ut_detail::test_id_2_unit_type( tu.second->p_id ) == TUT_SUITE )
509     Операция — delete static_cast<test_suite const*>(tu_ptr)
510   Иначе
511     Операция — delete static_cast<test_case const*>(tu_ptr)
```

<a id="sym-1755401"></a>

## boost::unit_test::framework::state::set_tu_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 515 · function

```
void boost::unit_test::framework::state::set_tu_id(test_unit & tu,test_unit_id id)
```

Выполняет присваивание tu.p_id.value из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–515

```
515 Записывает в tu.p_id.value значение id
```

<a id="sym-1755402"></a>

## boost::unit_test::framework::state::deduce_siblings_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 520 · function

```
void boost::unit_test::framework::state::deduce_siblings_order(test_unit_id tu_id,test_unit_id master_tu_id,impl::order_info_per_tu & tuoi)
```

AST с фрагментами · строки 520–542

```
522 Объявляет — test_unit& tu = framework::get( tu_id, TUT_ANY );
525 Вызывает BOOST_TEST_FOREACH( test_unit_id, dep_id, tu.p_dependencies.get() )
526 Вызывает collect_dependant_siblings( tu_id, dep_id, master_tu_id, tuoi )
528 Если ( tu.p_type != TUT_SUITE )
529   Завершает вызов без значения
531 Объявляет — test_suite& ts = static_cast<test_suite&>(tu);
534 Вызывает BOOST_TEST_FOREACH( test_unit_id, chld_id, ts.m_children )
535 Вызывает deduce_siblings_order( chld_id, master_tu_id, tuoi )
537 Вызывает ts.m_ranked_children.clear()
538 Вызывает BOOST_TEST_FOREACH( test_unit_id, chld_id, ts.m_children )
539 Объявляет — counter_t rank = assign_sibling_rank( chld_id, tuoi );
540 Вызывает ts.m_ranked_children.insert( std::make_pair( rank, chld_id ) )
```

<a id="sym-1755403"></a>

## boost::unit_test::framework::state::finalize_default_run_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 549 · function

```
bool boost::unit_test::framework::state::finalize_default_run_status(test_unit_id tu_id,test_unit::run_status parent_status)
```

AST с фрагментами · строки 549–566

```
551 Объявляет — test_unit& tu = framework::get( tu_id, TUT_ANY );
553 Если ( tu.p_default_status == test_suite::RS_INHERIT )
554   Записывает в tu.p_default_status.value значение parent_status
557 Если ( tu.p_type == TUT_SUITE )
558   Объявляет — bool has_enabled_child = false;
559   Вызывает BOOST_TEST_FOREACH( test_unit_id, chld_id, static_cast<test_suite const&>(tu).m_children )
560   Обновляет has_enabled_child операцией |= с finalize_default_run_status( chld_id, tu.p_default_status )
562   Записывает в tu.p_default_status.value значение has_enabled_child ? test_suite::RS_ENABLED : test_suite::RS_DISABLED
565 Возвращает tu.p_default_status == test_suite::RS_ENABLED
```

<a id="sym-1755404"></a>

## boost::unit_test::framework::state::finalize_run_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 570 · function

```
bool boost::unit_test::framework::state::finalize_run_status(test_unit_id tu_id)
```

AST с фрагментами · строки 570–584

```
572 Объявляет — test_unit& tu = framework::get( tu_id, TUT_ANY );
575 Если ( tu.p_type == TUT_SUITE )
576   Объявляет — bool has_enabled_child = false;
577   Вызывает BOOST_TEST_FOREACH( test_unit_id, chld_id, static_cast<test_suite const&>(tu).m_children)
578   Обновляет has_enabled_child операцией |= с finalize_run_status( chld_id )
580   Записывает в tu.p_run_status.value значение has_enabled_child ? test_suite::RS_ENABLED : test_suite::RS_DISABLED
583 Возвращает tu.is_enabled()
```

<a id="sym-1755405"></a>

## boost::unit_test::framework::state::deduce_run_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 588 · function

```
void boost::unit_test::framework::state::deduce_run_status(test_unit_id master_tu_id)
```

AST · строки 588–647

```
590 Объявляет — using namespace framework::impl;
591 Объявляет — test_unit_id_list tu_to_enable;
592 Объявляет — test_unit_id_list tu_to_disable;
595 Объявляет — bool had_selector_filter = !runtime_config::get<std::vector<std::string> >( runtime_config::btrt_run_filters ).empty() && parse_filters( master_tu_id, tu_to_enable, tu_to_disable );
599 Объявляет — set_run_status initial_setter( had_selector_filter ? test_unit::RS_DISABLED : test_unit::RS_INVALID );
600 Вызывает traverse_test_tree( master_tu_id, initial_setter, true )
603 Цикл с условием — while( !tu_to_enable.empty() )
604   Объявляет — test_unit& tu = framework::get( tu_to_enable.back(), TUT_ANY );
606   Вызывает tu_to_enable.pop_back()
609   Если ( tu.is_enabled() )
610     Переходит к следующей итерации — continue;
613   Объявляет — set_run_status enabler( test_unit::RS_ENABLED, &tu_to_enable );
614   Вызывает traverse_test_tree( tu.p_id, enabler, true )
617   Объявляет — test_unit_id parent_id = tu.p_parent_id;
618   Цикл с условием — while( parent_id != INV_TEST_UNIT_ID && parent_id != master_tu_id )
625     Объявляет — test_unit& tu_parent = framework::get( parent_id, TUT_ANY );
626     Вызывает enabler.visit( tu_parent )
627     Записывает в parent_id значение tu_parent.p_parent_id
632 Цикл с условием — while( !tu_to_disable.empty() )
633   Объявляет — test_unit const& tu = framework::get( tu_to_disable.back(), TUT_ANY );
635   Вызывает tu_to_disable.pop_back()
638   Если ( !tu.is_enabled() )
639     Переходит к следующей итерации — continue;
641   Объявляет — set_run_status disabler( test_unit::RS_DISABLED );
642   Вызывает traverse_test_tree( tu.p_id, disabler, true )
646 Вызывает finalize_run_status( master_tu_id )
```

<a id="sym-1755406"></a>

## boost::unit_test::framework::state::random_generator_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 655 · function

```
size_t boost::unit_test::framework::state::random_generator_helper::operator ()(size_t i) const
```

AST · строки 655–657

```
656 Возвращает std::rand() % i
```

<a id="sym-1755407"></a>

## boost::unit_test::framework::state::execute_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 661 · function

```
execution_result boost::unit_test::framework::state::execute_test_tree(test_unit_id tu_id,unsigned long int timeout_microseconds=0,random_generator_helper const * const p_random_generator=0)
```

AST с фрагментами · строки 661–848

```
665 Объявляет — test_unit const& tu = framework::get( tu_id, TUT_ANY );
667 Объявляет — execution_result result = unit_test_monitor_t::test_ok;
669 Если ( !tu.is_enabled() )
670   Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, m_observers )
671   Вызывает to->test_unit_skipped( tu, "disabled" )
672   Возвращает result
677 Если ( timeout_microseconds == TIMEOUT_EXCEEDED )
679   Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, m_observers )
680   Вызывает to->test_unit_skipped( tu, "timeout for the test unit is exceeded" )
682   Возвращает unit_test_monitor_t::os_timeout
684 Иначе
684   Если ( timeout_microseconds == 0 || (tu.p_timeout > 0 && timeout_microseconds > (tu.p_timeout * 1000000) ) )
685     Записывает в timeout_microseconds значение tu.p_timeout * 1000000
688 Объявляет — test_tools::assertion_result const precondition_res = tu.check_preconditions();
689 Если ( !precondition_res )
691   Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, m_observers )
692   Вызывает to->test_unit_skipped( tu, precondition_res.message() )
697   Возвращает unit_test_monitor_t::test_ok
701 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, m_observers )
702 Вызывает to->test_unit_start( tu )
705 Вызывает BOOST_TEST_FOREACH( test_unit_fixture_ptr, F, tu.p_fixtures.get() )
706 Объявляет — ut_detail::test_unit_id_restore restore_current_test_unit(m_curr_test_unit, tu.p_id);
707 Записывает в result значение unit_test_monitor.execute_and_translate( boost::bind( &test_unit_fixture::setup, F ) )
708 Если ( result != unit_test_monitor_t::test_ok )
709   Выходит из ближайшего цикла или switch — break;
710 Объявляет — test_results const& test_rslt = unit_test::results_collector.results( m_curr_test_unit );
711 Если ( test_rslt.aborted() )
712   Записывает в result значение unit_test_monitor_t::test_setup_failure
713   Выходит из ближайшего цикла или switch — break;
719 Объявляет — unsigned long elapsed_microseconds = 0;
721 Если ( result == unit_test_monitor_t::test_ok )
723   Объявляет — boost::unit_test::timer::timer tu_timer;
726   Объявляет — const random_generator_helper& rand_gen = p_random_generator ? *p_random_generator : random_generator_helper();
728   Если ( tu.p_type == TUT_SUITE )
729     Объявляет — test_suite const& ts = static_cast<test_suite const&>( tu );
731     Если ( runtime_config::get<unsigned>( runtime_config::btrt_random_seed ) == 0 )
732       Операция — typedef std::pair<counter_t,test_unit_id> value_type;
734       Вызывает BOOST_TEST_FOREACH( value_type, chld, ts.m_ranked_children )
736       Объявляет — unsigned long int chld_timeout = child_timeout( timeout_microseconds, static_cast<unsigned long int>( microsecond_wall_time(tu_timer.elapsed()) ));
740       Записывает в result значение (std::min)( result, execute_test_tree( chld.second, chld_timeout, &rand_gen ) )
742       Если ( unit_test_monitor.is_critical_error( result ) )
743         Выходит из ближайшего цикла или switch — break;
746       Записывает в elapsed_microseconds значение static_cast<unsigned long int>( microsecond_wall_time(tu_timer.elapsed()) )
748       Если ( (timeout_microseconds > 0) && (elapsed_microseconds > timeout_microseconds) && (timeout_microseconds != TIMEOUT_EXCEEDED ) )
749         Вложенное определение — BOOST_TEST_FOREACH( test_observer*, to, m_observers ) {
752         Записывает в result значение (std::min)( result, unit_test_monitor_t::os_timeout )
753         Записывает в timeout_microseconds значение TIMEOUT_EXCEEDED
760     Иначе
763       Объявляет — test_unit_id_list children_with_the_same_rank;
765       Операция — typedef test_suite::children_per_rank::const_iterator it_type;
766       Объявляет — it_type it = ts.m_ranked_children.begin();
767       Цикл с условием — while( it != ts.m_ranked_children.end() )
768         Вызывает children_with_the_same_rank.clear()
770         Объявляет — std::pair<it_type,it_type> range = ts.m_ranked_children.equal_range( it->first );
771         Записывает в it значение range.first
772         Цикл с условием — while( it != range.second )
773           Вызывает children_with_the_same_rank.push_back( it->second )
774           Операция — it++
777         Вызывает impl::random_shuffle( children_with_the_same_rank.begin(), children_with_the_same_rank.end(), rand_gen )
779         Вложенное определение — BOOST_TEST_FOREACH( test_unit_id, chld, children_with_the_same_rank ) {
805   Иначе
806     Объявляет — test_case const& tc = static_cast<test_case const&>( tu );
809     Записывает в m_context_idx значение 0
812     Объявляет — ut_detail::test_unit_id_restore restore_current_test_unit(m_curr_test_unit, tc.p_id);
815     Записывает в result значение unit_test_monitor.execute_and_translate( tc.p_test_func, timeout_microseconds )
816     Записывает в elapsed_microseconds значение static_cast<unsigned long int>( microsecond_wall_time(tu_timer.elapsed()) )
819     Вызывает m_context.clear()
826 Если ( !unit_test_monitor.is_critical_error( result ) )
828   Вызывает BOOST_TEST_REVERSE_FOREACH( test_unit_fixture_ptr, F, tu.p_fixtures.get() )
829   Объявляет — ut_detail::test_unit_id_restore restore_current_test_unit(m_curr_test_unit, tu.p_id);
830   Записывает в result значение (std::min)( result, unit_test_monitor.execute_and_translate( boost::bind( &test_unit_fixture::teardown, F ), 0 ) )
832   Если ( unit_test_monitor.is_critical_error( result ) )
833     Выходит из ближайшего цикла или switch — break;
838 Если ( unit_test_monitor.is_critical_error( result ) )
839   Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, m_observers )
840   Вызывает to->test_aborted()
844 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_REVERSE_FOREACH( test_observer*, to, m_observers )
845 Вызывает to->test_unit_finish( tu, elapsed_microseconds )
847 Возвращает result
```

<a id="sym-1755408"></a>

## boost::unit_test::framework::state::child_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 852 · function

```
unsigned long int boost::unit_test::framework::state::child_timeout(unsigned long tu_timeout_microseconds,unsigned long elpsed_microsec)
```

AST · строки 852–860

```
854 Если ( tu_timeout_microseconds == 0UL || tu_timeout_microseconds == TIMEOUT_EXCEEDED)
855   Возвращает tu_timeout_microseconds
857 Возвращает tu_timeout_microseconds > elpsed_microsec ? tu_timeout_microseconds - elpsed_microsec : TIMEOUT_EXCEEDED
```

<a id="sym-1755409"></a>

## boost::unit_test::framework::state::priority_order::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 863 · function

```
bool boost::unit_test::framework::state::priority_order::operator ()(test_observer * lhs,test_observer * rhs) const
```

AST · строки 863–867

```
865 Возвращает (lhs->priority() < rhs->priority()) || ((lhs->priority() == rhs->priority()) && std::less<test_observer*>()(lhs, rhs))
```

<a id="sym-1755410"></a>

## boost::unit_test::framework::state::context_frame::context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 874 · function

```
boost::unit_test::framework::state::context_frame::context_frame(std::string const & d,int id,bool sticky)
```

AST · строки 874–878

```
875 Инициализирует — : descr( d ) , frame_id( id ) , is_sticky( sticky )
878 Пустое тело функции.
```

<a id="sym-1755411"></a>

## boost::unit_test::framework::impl::__anon42bbbebf0211::s_frk_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 915 · function

```
framework::state & boost::unit_test::framework::impl::__anon42bbbebf0211::s_frk_state()
```

Границы Ctags · строки 915–915

```
915 Объявляет — static framework::state* the_inst = 0;
915 Если (!the_inst)
915   Записывает в the_inst значение new framework::state
915 Возвращает *the_inst
```

<a id="sym-1755412"></a>

## boost::unit_test::framework::impl::setup_for_execution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 923 · function

```
void boost::unit_test::framework::impl::setup_for_execution(test_unit const & tu)
```

AST · строки 923–926

```
925 Вызывает s_frk_state().deduce_run_status( tu.p_id )
```

<a id="sym-1755413"></a>

## boost::unit_test::framework::impl::sum_to_first_only::sum_to_first_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 929 · function

```
boost::unit_test::framework::impl::sum_to_first_only::sum_to_first_only()
```

AST · строки 929–929

```
929 Инициализирует — : is_first(true)
929 Пустое тело функции.
```

<a id="sym-1755414"></a>

## boost::unit_test::framework::impl::sum_to_first_only::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 931 · function

```
T boost::unit_test::framework::impl::sum_to_first_only::operator ()(T const & l_,U const & r_)
```

AST · строки 931–937

```
932 Если (is_first)
933   Записывает в is_first значение false
934   Возвращает l_ + r_.first
936 Возвращает l_ + ", " + r_.first
```

<a id="sym-1755415"></a>

## boost::unit_test::framework::impl::shutdown_loggers_and_reports

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 943 · function

```
void boost::unit_test::framework::impl::shutdown_loggers_and_reports()
```

AST · строки 943–947

```
945 Вызывает s_frk_state().m_log_sinks.clear()
946 Вызывает s_frk_state().m_report_sink.setup( "stderr" )
```

<a id="sym-1755416"></a>

## boost::unit_test::framework::impl::unregister_global_fixture_and_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 950 · function

```
void boost::unit_test::framework::impl::unregister_global_fixture_and_configuration()
```

AST · строки 950–964

```
953 Объявляет — std::set<global_fixture*> gfixture_copy(s_frk_state().m_global_fixtures);
954 Вложенное определение — BOOST_TEST_FOREACH( global_fixture*, tuf, gfixture_copy ) {
957 Вызывает s_frk_state().m_global_fixtures.clear()
959 Объявляет — state::observer_store gobserver_copy(s_frk_state().m_observers);
960 Вложенное определение — BOOST_TEST_FOREACH( test_observer*, to, gobserver_copy ) {
963 Вызывает s_frk_state().m_observers.clear()
```

<a id="sym-1755417"></a>

## boost::unit_test::framework::impl::setup_loggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 967 · function

```
void boost::unit_test::framework::impl::setup_loggers()
```

AST с фрагментами · строки 967–1150

```
970 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_I_TRY {
972 Ветка препроцессора — #ifdef BOOST_TEST_SUPPORT_TOKEN_ITERATOR
973   Объявляет — bool has_combined_logger = runtime_config::has( runtime_config::btrt_combined_logger ) && !runtime_config::get< std::vector<std::string> >( runtime_config::btrt_combined_logger ).empty();
975   Ветка препроцессора — #else
976     Объявляет — bool has_combined_logger = false;
979 Если ( !has_combined_logger )
980   Вызывает unit_test_log.set_threshold_level( runtime_config::get<log_level>( runtime_config::btrt_log_level ) )
981   Объявляет — const output_format format = runtime_config::get<output_format>( runtime_config::btrt_log_format );
982   Вызывает unit_test_log.set_format( format )
984   Объявляет — runtime_config::stream_holder& stream_logger = s_frk_state().m_log_sinks[format];
985   Если ( runtime_config::has( runtime_config::btrt_log_sink ) )
987     Объявляет — boost::function< void () > log_cleaner = boost::bind( &unit_test_log_t::set_stream, &unit_test_log, boost::ref(std::cout) );
991     Вызывает stream_logger.setup( runtime_config::get<std::string>( runtime_config::btrt_log_sink ), log_cleaner )
994   Вызывает unit_test_log.set_stream( stream_logger.ref() )
995   Вызывает unit_test_log.configure()
997 Иначе
1000   Объявляет — const std::vector<std::string>& v_output_format = runtime_config::get< std::vector<std::string> >( runtime_config::btrt_combined_logger ) ;
1002   Объявляет — static const std::pair<const char*, log_level> all_log_levels[] = { std::make_pair( "all" , log_successful_tests ), std::make_pair( "success" , log_successful_tests ), std::make_pair( "test_suite" , log_test_units ), std::make_pair( "unit_scope" , log_test_units ), std::make_pair( "message" , log_messages ), std::make_pair( "warning" , log_warnings ), std::make_pair( "error" , log_all_errors ), std::make_pair( "cpp_exception" , log_cpp_exception_errors ), std::make_pair( "system_error" , log_system_errors ), std::make_pair( "fatal_error" , log_fatal_errors ), std::make_pair( "nothing" , log_nothing ) };
1016   Объявляет — static const std::pair<const char*, output_format> all_formats[] = { std::make_pair( "HRF" , OF_CLF ), std::make_pair( "CLF" , OF_CLF ), std::make_pair( "XML" , OF_XML ), std::make_pair( "JUNIT", OF_JUNIT ) };
1024   Объявляет — bool is_first = true;
1026   Вложенное определение — BOOST_TEST_FOREACH( const_string, current_multi_config, v_output_format ) {
```

<a id="sym-1755418"></a>

## boost::unit_test::framework::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1163 · function

```
void boost::unit_test::framework::init(init_unit_test_func init_func,int argc,char * argv[])
```

AST с фрагментами · строки 1163–1214

```
1165 Объявляет — using namespace impl;
1168 Вызывает runtime_config::init( argc, argv )
1171 Вызывает impl::setup_loggers()
1174 Вызывает results_reporter::set_level( runtime_config::get<report_level>( runtime_config::btrt_report_level ) )
1175 Вызывает results_reporter::set_format( runtime_config::get<output_format>( runtime_config::btrt_report_format ) )
1177 Если ( runtime_config::has( runtime_config::btrt_report_sink ) )
1178   Объявляет — boost::function< void () > report_cleaner = boost::bind( &results_reporter::set_stream, boost::ref(std::cerr) );
1181   Вызывает s_frk_state().m_report_sink.setup( runtime_config::get<std::string>( runtime_config::btrt_report_sink ), report_cleaner )
1185 Вызывает results_reporter::set_stream( s_frk_state().m_report_sink.ref() )
1188 Вызывает register_observer( results_collector )
1189 Вызывает register_observer( unit_test_log )
1191 Если ( runtime_config::get<bool>( runtime_config::btrt_show_progress ) )
1192   Вызывает progress_monitor.set_stream( std::cout )
1193   Вызывает register_observer( progress_monitor )
1197 Объявляет — unsigned long detect_mem_leak = runtime_config::get<unsigned long>( runtime_config::btrt_detect_mem_leaks );
1198 Если ( detect_mem_leak > 0 )
1199   Вызывает debug::detect_memory_leaks( true, runtime_config::get<std::string>( runtime_config::btrt_report_mem_leaks ) )
1200   Вызывает debug::break_memory_alloc( (long)detect_mem_leak )
1204 Записывает в master_test_suite().argc значение argc
1205 Записывает в master_test_suite().argv значение argv
1208 Операция — BOOST_TEST_I_TRY { s_frk_state().m_aux_em.vexecute( boost::bind( &impl::invoke_init_func, init_func ) )
```

<a id="sym-1755419"></a>

## boost::unit_test::framework::finalize_setup_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1219 · function

```
void boost::unit_test::framework::finalize_setup_phase(test_unit_id master_tu_id)
```

AST с фрагментами · строки 1219–1251

```
1221 Если ( master_tu_id == INV_TEST_UNIT_ID )
1222   Записывает в master_tu_id значение master_test_suite().p_id
1226 Объявляет — class apply_decorators : public test_tree_visitor { private: // test_tree_visitor interface bool test_suite_start( test_suite const& ts) BOOST_OVERRIDE { const_cast<test_suite&>(ts).generate(); const_cast<test_suite&>(ts).check_for_duplicate_test_cases(); return test_tree_visitor::test_suite_start(ts); } bool visit( test_unit const& tu ) BOOST_OVERRIDE { BOOST_TEST_FOREACH( decorator::base_ptr, d, tu.p_decorators.get() ) d->apply( const_cast<test_unit&>(tu) ); return true; } } ad;
1245 Вызывает traverse_test_tree( master_tu_id, ad, true )
1248 Объявляет — impl::order_info_per_tu tuoi;
1249 Вызывает impl::s_frk_state().deduce_siblings_order( master_tu_id, master_tu_id, tuoi )
1250 Вызывает impl::s_frk_state().finalize_default_run_status( master_tu_id, test_unit::RS_INVALID )
```

<a id="sym-1755420"></a>

## boost::unit_test::framework::finalize_setup_phase::apply_decorators::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1230 · function

```
bool boost::unit_test::framework::finalize_setup_phase::apply_decorators::test_suite_start(test_suite const & ts)
```

AST · строки 1230–1235

```
1232 Вызывает const_cast<test_suite&>(ts).generate()
1233 Вызывает const_cast<test_suite&>(ts).check_for_duplicate_test_cases()
1234 Возвращает test_tree_visitor::test_suite_start(ts)
```

<a id="sym-1755421"></a>

## boost::unit_test::framework::finalize_setup_phase::apply_decorators::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1237 · function

```
bool boost::unit_test::framework::finalize_setup_phase::apply_decorators::visit(test_unit const & tu)
```

Границы Ctags с фрагментами · строки 1237–1243

```
1239 Вызывает BOOST_TEST_FOREACH( decorator::base_ptr, d, tu.p_decorators.get() ) d->apply( const_cast<test_unit&>(tu) )
1242 Возвращает true
```

<a id="sym-1755422"></a>

## boost::unit_test::framework::test_in_progress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1258 · function

```
bool boost::unit_test::framework::test_in_progress()
```

AST · строки 1258–1261

```
1260 Возвращает impl::s_frk_state().m_test_in_progress
```

<a id="sym-1755423"></a>

## boost::unit_test::framework::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1270 · function

```
void boost::unit_test::framework::shutdown()
```

AST с фрагментами · строки 1270–1300

```
1274 Вызывает impl::shutdown_loggers_and_reports()
1277 Вызывает impl::unregister_global_fixture_and_configuration()
1282 Ветка препроцессора — # if BOOST_WORKAROUND(BOOST_MSVC, <= 1600 ) && !defined(_DLL) && defined(_DEBUG)
1283   Ветка препроцессора — # if BOOST_WORKAROUND(BOOST_MSVC, < 1600 )
1284     Операция — #define _Next next
1285     Операция — #define _MemPtr memPtr
1287   Объявляет — __type_info_node* pNode = __type_info_root_node._Next;
1288   Объявляет — __type_info_node* tmpNode = &__type_info_root_node;
1290   Цикл — for( ; pNode!=NULL; pNode = tmpNode )
1291     Записывает в tmpNode значение pNode->_Next
1292     Операция — delete pNode->_MemPtr
1293     Операция — delete pNode
1295   Ветка препроцессора — # if BOOST_WORKAROUND(BOOST_MSVC, < 1600 )
1296     Операция — #undef _Next
1297     Операция — #undef _MemPtr
```

<a id="sym-1755424"></a>

## boost::unit_test::framework::register_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1309 · function

```
void boost::unit_test::framework::register_test_unit(test_case * tc)
```

AST · строки 1309–1323

```
1311 Вызывает BOOST_TEST_SETUP_ASSERT( tc->p_id == INV_TEST_UNIT_ID, BOOST_TEST_L( "test case already registered" ) )
1313 Объявляет — test_unit_id new_id = impl::s_frk_state().m_next_test_case_id;
1315 Вызывает BOOST_TEST_SETUP_ASSERT( new_id != MAX_TEST_CASE_ID, BOOST_TEST_L( "too many test cases" ) )
1317 Операция — typedef state::test_unit_store::value_type map_value_type;
1319 Вызывает impl::s_frk_state().m_test_units.insert( map_value_type( new_id, tc ) )
1320 Операция — impl::s_frk_state().m_next_test_case_id++
1322 Вызывает impl::s_frk_state().set_tu_id( *tc, new_id )
```

<a id="sym-1755425"></a>

## boost::unit_test::framework::register_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1332 · function

```
void boost::unit_test::framework::register_test_unit(test_suite * ts)
```

AST · строки 1332–1346

```
1334 Вызывает BOOST_TEST_SETUP_ASSERT( ts->p_id == INV_TEST_UNIT_ID, BOOST_TEST_L( "test suite already registered" ) )
1336 Объявляет — test_unit_id new_id = impl::s_frk_state().m_next_test_suite_id;
1338 Вызывает BOOST_TEST_SETUP_ASSERT( new_id != MAX_TEST_SUITE_ID, BOOST_TEST_L( "too many test suites" ) )
1340 Операция — typedef state::test_unit_store::value_type map_value_type;
1342 Вызывает impl::s_frk_state().m_test_units.insert( map_value_type( new_id, ts ) )
1343 Операция — impl::s_frk_state().m_next_test_suite_id++
1345 Вызывает impl::s_frk_state().set_tu_id( *ts, new_id )
```

<a id="sym-1755426"></a>

## boost::unit_test::framework::deregister_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1355 · function

```
void boost::unit_test::framework::deregister_test_unit(test_unit * tu)
```

AST · строки 1355–1358

```
1357 Вызывает impl::s_frk_state().m_test_units.erase( tu->p_id )
```

<a id="sym-1755427"></a>

## boost::unit_test::framework::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1367 · function

```
void boost::unit_test::framework::clear()
```

AST · строки 1367–1370

```
1369 Вызывает impl::s_frk_state().clear()
```

<a id="sym-1755428"></a>

## boost::unit_test::framework::register_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1379 · function

```
void boost::unit_test::framework::register_observer(test_observer & to)
```

AST · строки 1379–1382

```
1381 Вызывает impl::s_frk_state().m_observers.insert( &to )
```

<a id="sym-1755429"></a>

## boost::unit_test::framework::deregister_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1391 · function

```
void boost::unit_test::framework::deregister_observer(test_observer & to)
```

AST · строки 1391–1394

```
1393 Вызывает impl::s_frk_state().m_observers.erase( &to )
```

<a id="sym-1755430"></a>

## boost::unit_test::framework::register_global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1403 · function

```
void boost::unit_test::framework::register_global_fixture(global_fixture & tuf)
```

AST · строки 1403–1406

```
1405 Вызывает impl::s_frk_state().m_global_fixtures.insert( &tuf )
```

<a id="sym-1755431"></a>

## boost::unit_test::framework::deregister_global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1415 · function

```
void boost::unit_test::framework::deregister_global_fixture(global_fixture & tuf)
```

AST · строки 1415–1418

```
1417 Вызывает impl::s_frk_state().m_global_fixtures.erase( &tuf )
```

<a id="sym-1755432"></a>

## boost::unit_test::framework::add_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1427 · function

```
int boost::unit_test::framework::add_context(::boost::unit_test::lazy_ostream const & context_descr,bool sticky)
```

AST · строки 1427–1436

```
1429 Объявляет — std::stringstream buffer;
1430 Вызывает context_descr( buffer )
1431 Объявляет — int res_idx = impl::s_frk_state().m_context_idx++;
1433 Вызывает impl::s_frk_state().m_context.push_back( state::context_frame( buffer.str(), res_idx, sticky ) )
1435 Возвращает res_idx
```

<a id="sym-1755433"></a>

## boost::unit_test::framework::frame_with_id::frame_with_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1445 · function

```
boost::unit_test::framework::frame_with_id::frame_with_id(int id)
```

AST · строки 1445–1445

```
1445 Инициализирует — : m_id( id )
1445 Пустое тело функции.
```

<a id="sym-1755434"></a>

## boost::unit_test::framework::frame_with_id::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1447 · function

```
bool boost::unit_test::framework::frame_with_id::operator ()(state::context_frame const & f)
```

Результат определяет оператор == для левого операнда f.frame_id и правого операнда m_id.

AST · строки 1447–1450

```
1449 Возвращает f.frame_id == m_id
```

<a id="sym-1755435"></a>

## boost::unit_test::framework::clear_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1457 · function

```
void boost::unit_test::framework::clear_context(int frame_id)
```

AST · строки 1457–1472

```
1459 Если ( frame_id == -1 )
1460   Цикл — for( int i=static_cast<int>(impl::s_frk_state().m_context.size())-1; i>=0; i-- )
1461     Если ( !impl::s_frk_state().m_context[i].is_sticky )
1462       Вызывает impl::s_frk_state().m_context.erase( impl::s_frk_state().m_context.begin()+i )
1465 Иначе
1466   Объявляет — state::context_data::iterator it = std::find_if( impl::s_frk_state().m_context.begin(), impl::s_frk_state().m_context.end(), frame_with_id( frame_id ) );
1469   Если ( it != impl::s_frk_state().m_context.end() )
1470     Вызывает impl::s_frk_state().m_context.erase( it )
```

<a id="sym-1755436"></a>

## boost::unit_test::framework::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1481 · function

```
context_generator boost::unit_test::framework::get_context()
```

Возвращает результат context_generator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1481–1484

```
1483 Возвращает context_generator()
```

<a id="sym-1755437"></a>

## boost::unit_test::framework::context_generator::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1493 · function

```
bool boost::unit_test::framework::context_generator::is_empty() const
```

AST · строки 1493–1496

```
1495 Возвращает impl::s_frk_state().m_context.empty()
```

<a id="sym-1755438"></a>

## boost::unit_test::framework::context_generator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1501 · function

```
const_string boost::unit_test::framework::context_generator::next() const
```

AST · строки 1501–1504

```
1503 Возвращает m_curr_frame < impl::s_frk_state().m_context.size() ? impl::s_frk_state().m_context[m_curr_frame++].descr : const_string()
```

<a id="sym-1755439"></a>

## boost::unit_test::framework::master_test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1513 · function

```
master_test_suite_t & boost::unit_test::framework::master_test_suite()
```

AST · строки 1513–1519

```
1515 Если ( !impl::s_frk_state().m_master_test_suite )
1516   Записывает в impl::s_frk_state().m_master_test_suite значение new master_test_suite_t
1518 Возвращает *impl::s_frk_state().m_master_test_suite
```

<a id="sym-1755440"></a>

## boost::unit_test::framework::impl::master_test_suite_name_setter::master_test_suite_name_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1523 · function

```
boost::unit_test::framework::impl::master_test_suite_name_setter::master_test_suite_name_setter(const_string name)
```

AST · строки 1523–1525

```
1524 Вызывает assign_op( master_test_suite().p_name.value, name.trim( "\"" ), 0 )
```

<a id="sym-1755441"></a>

## boost::unit_test::framework::current_auto_test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1536 · function

```
test_suite & boost::unit_test::framework::current_auto_test_suite(test_suite * ts,bool push_or_pop)
```

AST · строки 1536–1547

```
1538 Если ( impl::s_frk_state().m_auto_test_suites.empty() )
1539   Вызывает impl::s_frk_state().m_auto_test_suites.push_back( &framework::master_test_suite() )
1541 Если ( !push_or_pop )
1542   Вызывает impl::s_frk_state().m_auto_test_suites.pop_back()
1543 Иначе
1543   Если ( ts )
1544     Вызывает impl::s_frk_state().m_auto_test_suites.push_back( ts )
1546 Возвращает *impl::s_frk_state().m_auto_test_suites.back()
```

<a id="sym-1755442"></a>

## boost::unit_test::framework::current_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1556 · function

```
test_case const & boost::unit_test::framework::current_test_case()
```

AST · строки 1556–1559

```
1558 Возвращает get<test_case>( impl::s_frk_state().m_curr_test_unit )
```

<a id="sym-1755443"></a>

## boost::unit_test::framework::current_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1563 · function

```
test_unit const & boost::unit_test::framework::current_test_unit()
```

AST · строки 1563–1566

```
1565 Возвращает *impl::s_frk_state().m_test_units[impl::s_frk_state().m_curr_test_unit]
```

<a id="sym-1755444"></a>

## boost::unit_test::framework::current_test_case_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1571 · function

```
test_unit_id boost::unit_test::framework::current_test_case_id()
```

AST · строки 1571–1574

```
1573 Возвращает impl::s_frk_state().m_curr_test_unit
```

<a id="sym-1755445"></a>

## boost::unit_test::framework::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1583 · function

```
test_unit & boost::unit_test::framework::get(test_unit_id id,test_unit_type t)
```

AST · строки 1583–1590

```
1585 Объявляет — test_unit* res = impl::s_frk_state().m_test_units[id];
1587 Вызывает BOOST_TEST_I_ASSRT( (res->p_type & t) != 0, internal_error( "Invalid test unit type" ) )
1589 Возвращает *res
```

<a id="sym-1755446"></a>

## boost::unit_test::framework::swap_on_delete::swap_on_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1600 · function

```
boost::unit_test::framework::swap_on_delete::swap_on_delete(Cont & c1,Cont & c2)
```

AST · строки 1600–1600

```
1600 Инициализирует — : m_c1(c1), m_c2(c2)
1600 Пустое тело функции.
```

<a id="sym-1755447"></a>

## boost::unit_test::framework::swap_on_delete::~swap_on_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1601 · function

```
boost::unit_test::framework::swap_on_delete::~swap_on_delete()
```

Передаёт управление m_c1.swap с аргументами m_c2. Сам вызов записан как отдельная инструкция.

AST · строки 1601–1603

```
1602 Вызывает m_c1.swap(m_c2)
```

<a id="sym-1755448"></a>

## boost::unit_test::framework::register_observer_helper::register_observer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1610 · function

```
boost::unit_test::framework::register_observer_helper::register_observer_helper(test_observer & observer)
```

AST · строки 1610–1614

```
1611 Инициализирует — : m_observer(observer)
1613 Вызывает register_obs()
```

<a id="sym-1755449"></a>

## boost::unit_test::framework::register_observer_helper::~register_observer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1616 · function

```
boost::unit_test::framework::register_observer_helper::~register_observer_helper()
```

AST · строки 1616–1619

```
1617 Если (m_registered)
1618   Вызывает deregister_observer( m_observer )
```

<a id="sym-1755450"></a>

## boost::unit_test::framework::register_observer_helper::deregister_obs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1621 · function

```
void boost::unit_test::framework::register_observer_helper::deregister_obs()
```

AST · строки 1621–1624

```
1622 Записывает в m_registered значение false
1623 Вызывает deregister_observer( m_observer )
```

<a id="sym-1755451"></a>

## boost::unit_test::framework::register_observer_helper::register_obs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1626 · function

```
void boost::unit_test::framework::register_observer_helper::register_obs()
```

AST · строки 1626–1629

```
1627 Записывает в m_registered значение true
1628 Вызывает register_observer( m_observer )
```

<a id="sym-1755452"></a>

## boost::unit_test::framework::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1637 · function

```
void boost::unit_test::framework::run(test_unit_id id,bool continue_test)
```

AST с фрагментами · строки 1637–1750

```
1639 Если ( id == INV_TEST_UNIT_ID )
1640   Записывает в id значение master_test_suite().p_id
1643 Вызывает impl::s_frk_state().deduce_run_status( id )
1645 Объявляет — test_case_counter tcc;
1646 Вызывает traverse_test_tree( id, tcc )
1648 Вызывает BOOST_TEST_SETUP_ASSERT( tcc.p_count != 0 , runtime_config::get<std::vector<std::string> >( runtime_config::btrt_run_filters ).empty() ? BOOST_TEST_L( "test tree is empty" ) : BOOST_TEST_L( "no test cases matching filter or all test cases were disabled" ) )
1652 Объявляет — bool was_in_progress = framework::test_in_progress();
1653 Объявляет — bool call_start_finish = !continue_test || !was_in_progress;
1654 Объявляет — bool init_ok = true;
1655 Объявляет — const_string setup_error;
1657 Объявляет — framework_init_observer_t local_init_observer;
1658 Объявляет — register_observer_helper init_observer_helper( local_init_observer );
1660 Если ( call_start_finish )
1662   Записывает в impl::s_frk_state().m_test_in_progress значение false
1664   Вложенное определение — BOOST_TEST_FOREACH( test_observer*, to, impl::s_frk_state().m_observers ) {
1679   Вложенное определение — BOOST_TEST_I_CATCH( execution_exception, ex ) {
```

<a id="sym-1755453"></a>

## boost::unit_test::framework::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1755 · function

```
void boost::unit_test::framework::run(test_unit const * tu,bool continue_test)
```

Передаёт управление run с аргументами  tu->p_id, continue_test . Сам вызов записан как отдельная инструкция.

AST · строки 1755–1758

```
1757 Вызывает run( tu->p_id, continue_test )
```

<a id="sym-1755454"></a>

## boost::unit_test::framework::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1767 · function

```
void boost::unit_test::framework::assertion_result(unit_test::assertion_result ar)
```

AST с фрагментами · строки 1767–1771

```
1769 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, impl::s_frk_state().m_observers )
1770 Вызывает to->assertion_result( ar )
```

<a id="sym-1755455"></a>

## boost::unit_test::framework::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1780 · function

```
void boost::unit_test::framework::exception_caught(execution_exception const & ex)
```

AST с фрагментами · строки 1780–1784

```
1782 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, impl::s_frk_state().m_observers )
1783 Вызывает to->exception_caught( ex )
```

<a id="sym-1755456"></a>

## boost::unit_test::framework::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1793 · function

```
void boost::unit_test::framework::test_unit_aborted(test_unit const & tu)
```

AST с фрагментами · строки 1793–1797

```
1795 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, impl::s_frk_state().m_observers )
1796 Вызывает to->test_unit_aborted( tu )
```

<a id="sym-1755457"></a>

## boost::unit_test::framework::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/framework.ipp, строка 1804 · function

```
void boost::unit_test::framework::test_aborted()
```

AST с фрагментами · строки 1804–1808

```
1806 Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( test_observer*, to, impl::s_frk_state().m_observers )
1807 Вызывает to->test_aborted( )
```

<a id="sym-1755458"></a>

## boost::unit_test::output::s_replace_chars::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 56 · function

```
void boost::unit_test::output::s_replace_chars::operator ()(T & to_replace)
```

AST · строки 56–62

```
58 Если (to_replace == '/')
59   Записывает в to_replace значение '.'
60 Иначе
60   Если (to_replace == ' ')
61     Записывает в to_replace значение '_'
```

<a id="sym-1755459"></a>

## boost::unit_test::output::tu_name_normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 65 · function

```
std::string boost::unit_test::output::tu_name_normalize(std::string full_name)
```

AST · строки 65–70

```
68 Вызывает std::for_each(full_name.begin(), full_name.end(), s_replace_chars())
69 Возвращает full_name
```

<a id="sym-1755460"></a>

## boost::unit_test::output::tu_name_remove_newlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 72 · function

```
std::string boost::unit_test::output::tu_name_remove_newlines(std::string full_name)
```

AST · строки 72–76

```
74 Вызывает full_name.erase(std::remove(full_name.begin(), full_name.end(), '\n'), full_name.end())
75 Возвращает full_name
```

<a id="sym-1755461"></a>

## boost::unit_test::output::file_basename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 78 · function

```
const_string boost::unit_test::output::file_basename(const_string filename)
```

AST · строки 78–88

```
80 Объявляет — const_string path_sep( "\\/" );
81 Объявляет — const_string::iterator it = unit_test::utils::find_last_of( filename.begin(), filename.end(), path_sep.begin(), path_sep.end() );
83 Если ( it != filename.end() )
84   Вызывает filename.trim_left( it + 1 )
86 Возвращает filename
```

<a id="sym-1755462"></a>

## boost::unit_test::output::junit_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 95 · function

```
void boost::unit_test::output::junit_log_formatter::log_start(std::ostream &,counter_t)
```

AST · строки 95–100

```
97 Вызывает map_tests.clear()
98 Вызывает list_path_to_root.clear()
99 Вызывает runner_log_entry.clear()
```

<a id="sym-1755463"></a>

## boost::unit_test::output::junit_result_helper::junit_result_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 111 · function

```
boost::unit_test::output::junit_result_helper::junit_result_helper(std::ostream & stream,test_unit const & ts,junit_log_formatter::map_trace_t const & mt,junit_impl::junit_log_helper const & runner_log_,bool display_build_info)
```

AST · строки 111–123

```
117 Инициализирует — : m_stream(stream) , m_ts( ts ) , m_map_test( mt ) , runner_log( runner_log_ ) , m_id( 0 ) , m_display_build_info(display_build_info)
123 Пустое тело функции.
```

<a id="sym-1755464"></a>

## boost::unit_test::output::junit_result_helper::add_log_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 125 · function

```
void boost::unit_test::output::junit_result_helper::add_log_entry(assertion_entry const & log) const
```

AST · строки 125–149

```
127 Объявляет — std::string entry_type;
128 Если ( log.log_entry == assertion_entry::log_entry_failure )
129   Записывает в entry_type значение "failure"
131 Иначе
131   Если ( log.log_entry == assertion_entry::log_entry_error )
132     Записывает в entry_type значение "error"
134   Иначе
135     Завершает вызов без значения
138 Операция — m_stream << "<" << entry_type << " message" << utils::attr_value() << log.logentry_message << " type" << utils::attr_value() << log.logentry_type << ">"
144 Если (!log.output.empty())
145   Операция — m_stream << utils::cdata() << "\n" + log.output
148 Операция — m_stream << "</" << entry_type << ">"
```

<a id="sym-1755465"></a>

## boost::unit_test::output::junit_result_helper::conditional_cdata_helper::conditional_cdata_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 156 · function

```
boost::unit_test::output::junit_result_helper::conditional_cdata_helper::conditional_cdata_helper(std::ostream & ostr_,std::string field_)
```

AST · строки 156–160

```
157 Инициализирует — : ostr(ostr_) , field(field_) , empty(true)
160 Пустое тело функции.
```

<a id="sym-1755466"></a>

## boost::unit_test::output::junit_result_helper::conditional_cdata_helper::~conditional_cdata_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 162 · function

```
boost::unit_test::output::junit_result_helper::conditional_cdata_helper::~conditional_cdata_helper()
```

AST · строки 162–166

```
163 Если (!empty)
164   Операция — ostr << BOOST_TEST_L( "]]>" ) << "</" << field << '>' << std::endl
```

<a id="sym-1755467"></a>

## boost::unit_test::output::junit_result_helper::conditional_cdata_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 168 · function

```
void boost::unit_test::output::junit_result_helper::conditional_cdata_helper::operator ()(const std::string & s)
```

AST · строки 168–179

```
169 Объявляет — bool current_empty = s.empty();
170 Если (empty)
171   Если (!current_empty)
172     Записывает в empty значение false
173     Операция — ostr << '<' << field << '>' << BOOST_TEST_L( "<![CDATA[" )
176 Если (!current_empty)
177   Операция — ostr << s
```

<a id="sym-1755468"></a>

## boost::unit_test::output::junit_result_helper::build_skipping_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 182 · function

```
std::list<std::string> boost::unit_test::output::junit_result_helper::build_skipping_chain(test_unit const & tu) const
```

AST · строки 182–209

```
186 Вызывает assert(m_map_test.count(tu.p_id) == 0 || results_collector.results( tu.p_id ).p_skipped)
188 Объявляет — std::list<std::string> out;
190 Объявляет — test_unit_id id(tu.p_id);
191 Цикл с условием — while( id != m_ts.p_id && id != INV_TEST_UNIT_ID)
192   Объявляет — test_unit const& tu_hierarchy = boost::unit_test::framework::get( id, TUT_ANY );
193   Вызывает out.push_back("- disabled test unit: '" + tu_name_remove_newlines(tu_hierarchy.full_name()) + "'\n")
194   Если (m_map_test.count(id) > 0)
197     Выходит из ближайшего цикла или switch — break;
199   Записывает в id значение tu_hierarchy.p_parent_id
201 Объявляет — junit_log_formatter::map_trace_t::const_iterator it_element_stack(m_map_test.find(id));
202 Если ( it_element_stack != m_map_test.end() )
204   Вызывает out.push_back("- reason: '" + it_element_stack->second.skipping_reason + "'")
205   Вызывает out.push_front("Test case disabled because of the following chain of decision:\n")
208 Возвращает out
```

<a id="sym-1755469"></a>

## boost::unit_test::output::junit_result_helper::get_class_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 211 · function

```
std::string boost::unit_test::output::junit_result_helper::get_class_name(test_unit const & tu_class) const
```

AST · строки 211–226

```
212 Объявляет — std::string classname;
213 Объявляет — test_unit_id id(tu_class.p_parent_id);
214 Цикл с условием — while( id != m_ts.p_id && id != INV_TEST_UNIT_ID )
215   Объявляет — test_unit const& tu = boost::unit_test::framework::get( id, TUT_ANY );
216   Записывает в classname значение tu_name_normalize(tu.p_name) + "." + classname
217   Записывает в id значение tu.p_parent_id
221 Если (!classname.empty() && *classname.rbegin() == '.')
222   Вызывает classname.erase(classname.size()-1)
225 Возвращает classname
```

<a id="sym-1755470"></a>

## boost::unit_test::output::junit_result_helper::write_testcase_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 228 · function

```
void boost::unit_test::output::junit_result_helper::write_testcase_header(test_unit const & tu,test_results const * tr,int nb_assertions) const
```

AST · строки 228–259

```
232 Объявляет — std::string name;
233 Объявляет — std::string classname;
235 Если (tu.p_id == m_ts.p_id )
236   Записывает в name значение "boost_test"
238 Иначе
239   Записывает в classname значение get_class_name(tu)
240   Записывает в name значение tu_name_normalize(tu.p_name)
243 Если ( tu.p_type == TUT_SUITE )
244   Если (tr->p_timed_out)
245     Обновляет name операцией += с "-timed-execution"
246   Иначе
247     Обновляет name операцией += с "-setup-teardown"
250 Операция — m_stream << "<testcase assertions" << utils::attr_value() << nb_assertions
251 Если (!classname.empty())
252   Операция — m_stream << " classname" << utils::attr_value() << classname
255 Операция — m_stream << " name" << utils::attr_value() << name << " time" << utils::attr_value() << double(tr->p_duration_microseconds) * 1E-6 << ">" << std::endl
```

<a id="sym-1755471"></a>

## boost::unit_test::output::junit_result_helper::write_testcase_system_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 261 · function

```
void boost::unit_test::output::junit_result_helper::write_testcase_system_out(junit_impl::junit_log_helper const & detailed_log,test_unit const * tu,bool skipped) const
```

AST · строки 261–296

```
266 Объявляет — conditional_cdata_helper system_out_helper(m_stream, "system-out");
269 Если ( skipped )
270   Объявляет — std::list<std::string> skipping_decision_chain = build_skipping_chain(*tu);
271   Цикл — for(list_str_citerator it(skipping_decision_chain.begin()), ite(skipping_decision_chain.end()); it != ite; ++it)
275     Вызывает system_out_helper(*it)
280 Цикл — for(list_str_citerator it(detailed_log.system_out.begin()), ite(detailed_log.system_out.end()); it != ite; ++it)
284   Вызывает system_out_helper(*it)
288 Цикл — for(vect_assertion_entry_citerator it(detailed_log.assertion_entries.begin()); it != detailed_log.assertion_entries.end(); ++it)
292   Если (it->log_entry != assertion_entry::log_entry_info)
293     Переходит к следующей итерации — continue;
294   Вызывает system_out_helper(it->output)
```

<a id="sym-1755472"></a>

## boost::unit_test::output::junit_result_helper::write_testcase_system_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 298 · function

```
void boost::unit_test::output::junit_result_helper::write_testcase_system_err(junit_impl::junit_log_helper const & detailed_log,test_unit const * tu,test_results const * tr) const
```

AST · строки 298–348

```
303 Объявляет — bool has_failed = (tr != 0) ? !tr->p_skipped && !tr->passed() : false;
304 Если (!detailed_log.system_err.empty() || has_failed)
306   Объявляет — std::ostringstream o;
307   Если (has_failed)
308     Операция — o << "Failures detected in:" << std::endl
310   Иначе
311     Операция — o << "ERROR STREAM:" << std::endl
314   Если (tu->p_type == TUT_SUITE)
315     Если ( tu->p_id == m_ts.p_id )
316       Операция — o << " boost.test global setup/teardown" << std::endl
317     Иначе
318       Операция — o << "- test suite: " << tu_name_remove_newlines(tu->full_name()) << std::endl
321   Иначе
322     Операция — o << "- test case: " << tu_name_remove_newlines(tu->full_name())
323     Если (!tu->p_description.value.empty())
324       Операция — o << " '" << tu->p_description << "'"
326     Операция — o << std::endl << "- file: " << file_basename(tu->p_file_name) << std::endl << "- line: " << tu->p_line_num << std::endl
332   Если (!detailed_log.system_err.empty())
333     Операция — o << std::endl << "STDERR BEGIN: ------------" << std::endl
335   Цикл — for(list_str_citerator it(detailed_log.system_err.begin()), ite(detailed_log.system_err.end()); it != ite; ++it)
339     Операция — o << *it
342   Если (!detailed_log.system_err.empty())
343     Операция — o << std::endl << "STDERR END    ------------" << std::endl
345   Объявляет — conditional_cdata_helper system_err_helper(m_stream, "system-err");
346   Вызывает system_err_helper(o.str())
```

<a id="sym-1755473"></a>

## boost::unit_test::output::junit_result_helper::get_nb_assertions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 350 · function

```
int boost::unit_test::output::junit_result_helper::get_nb_assertions(junit_impl::junit_log_helper const & detailed_log,test_unit const & tu,test_results const * tr) const
```

AST · строки 350–369

```
353 Объявляет — int nb_assertions(-1);
354 Если ( tu.p_type == TUT_SUITE )
355   Записывает в nb_assertions значение 0
356   Цикл — for(vect_assertion_entry_citerator it(detailed_log.assertion_entries.begin()); it != detailed_log.assertion_entries.end(); ++it)
360     Если (it->log_entry != assertion_entry::log_entry_info)
361       Операция — nb_assertions++
364 Иначе
365   Записывает в nb_assertions значение static_cast<int>(tr->p_assertions_passed + tr->p_assertions_failed)
368 Возвращает nb_assertions
```

<a id="sym-1755474"></a>

## boost::unit_test::output::junit_result_helper::output_detailed_logs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 371 · function

```
void boost::unit_test::output::junit_result_helper::output_detailed_logs(junit_impl::junit_log_helper const & detailed_log,test_unit const & tu,bool skipped,test_results const * tr) const
```

AST · строки 371–398

```
376 Объявляет — int nb_assertions = get_nb_assertions(detailed_log, tu, tr);
377 Если (!nb_assertions && tu.p_type == TUT_SUITE)
378   Завершает вызов без значения
380 Вызывает write_testcase_header(tu, tr, nb_assertions)
382 Если ( skipped )
383   Операция — m_stream << "<skipped/>" << std::endl
385 Иначе
387   Цикл — for(vect_assertion_entry_citerator it(detailed_log.assertion_entries.begin()); it != detailed_log.assertion_entries.end(); ++it)
391     Вызывает add_log_entry(*it)
395 Вызывает write_testcase_system_out(detailed_log, &tu, skipped)
396 Вызывает write_testcase_system_err(detailed_log, &tu, tr)
397 Операция — m_stream << "</testcase>" << std::endl
```

<a id="sym-1755475"></a>

## boost::unit_test::output::junit_result_helper::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 400 · function

```
void boost::unit_test::output::junit_result_helper::visit(test_case const & tc)
```

AST · строки 400–413

```
403 Объявляет — test_results const& tr = results_collector.results( tc.p_id );
404 Объявляет — junit_log_formatter::map_trace_t::const_iterator it_find = m_map_test.find(tc.p_id);
405 Если (it_find == m_map_test.end())
408   Вызывает output_detailed_logs(junit_impl::junit_log_helper(), tc, true, &tr)
410 Иначе
411   Вызывает output_detailed_logs(it_find->second, tc, tr.p_skipped, &tr)
```

<a id="sym-1755476"></a>

## boost::unit_test::output::junit_result_helper::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 415 · function

```
bool boost::unit_test::output::junit_result_helper::test_suite_start(test_suite const & ts)
```

AST · строки 415–472

```
417 Объявляет — test_results const& tr = results_collector.results( ts.p_id );
420 Если ( m_ts.p_id == ts.p_id )
421   Операция — m_stream << "<testsuite"
429   Операция — m_stream // << "disabled=\"" << tr.p_test_cases_skipped << "\" " << " tests" << utils::attr_value() << tr.p_test_cases_passed + tr.p_test_cases_failed // + tr.p_test_cases_aborted // aborted is also failed, we avoid counting it twice << " skipped" << utils::attr_value() << tr.p_test_cases_skipped << " errors" << utils::attr_value() << tr.p_test_cases_aborted << " failures" << utils::attr_value() << tr.p_test_cases_failed + tr.p_test_suites_timed_out + tr.p_test_cases_timed_out - tr.p_test_cases_aborted // failed is not aborted in the Junit sense << " id" << utils::attr_value() << m_id++ << " name" << utils::attr_value() << tu_name_normalize(ts.p_name) << " time" << utils::attr_value() << (tr.p_duration_microseconds * 1E-6) << ">" << std::endl
447   Если (m_display_build_info)
449     Операция — m_stream << "<properties>" << std::endl
450     Операция — m_stream << "<property name=\"platform\" value" << utils::attr_value() << BOOST_PLATFORM << " />" << std::endl
451     Операция — m_stream << "<property name=\"compiler\" value" << utils::attr_value() << BOOST_COMPILER << " />" << std::endl
452     Операция — m_stream << "<property name=\"stl\" value" << utils::attr_value() << BOOST_STDLIB << " />" << std::endl
454     Объявляет — std::ostringstream o;
455     Операция — o << BOOST_VERSION/100000 << "." << BOOST_VERSION/100 % 1000 << "." << BOOST_VERSION % 100
456     Операция — m_stream << "<property name=\"boost\" value" << utils::attr_value() << o.str() << " />" << std::endl
457     Операция — m_stream << "</properties>" << std::endl
461 Если ( !tr.p_skipped )
465   Объявляет — junit_log_formatter::map_trace_t::const_iterator it_find = m_map_test.find(ts.p_id);
466   Если (it_find != m_map_test.end())
467     Вызывает output_detailed_logs(it_find->second, ts, false, &tr)
471 Возвращает true
```

<a id="sym-1755477"></a>

## boost::unit_test::output::junit_result_helper::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 474 · function

```
void boost::unit_test::output::junit_result_helper::test_suite_finish(test_suite const & ts)
```

AST · строки 474–483

```
476 Если ( m_ts.p_id == ts.p_id )
477   Вызывает write_testcase_system_out(runner_log, 0, false)
478   Вызывает write_testcase_system_err(runner_log, 0, 0)
480   Операция — m_stream << "</testsuite>"
481   Завершает вызов без значения
```

<a id="sym-1755478"></a>

## boost::unit_test::output::junit_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 498 · function

```
void boost::unit_test::output::junit_log_formatter::log_finish(std::ostream & ostr)
```

AST · строки 498–521

```
500 Операция — ostr << "<?xml version=\"1.0\" encoding=\"UTF-8\"?>" << std::endl
503 Если (!map_tests.empty())
504   Объявляет — test_unit* root = &boost::unit_test::framework::get( map_tests.begin()->first, TUT_ANY );
507   Цикл с условием — while(root->p_parent_id != INV_TEST_UNIT_ID && map_tests.count(root->p_parent_id) > 0)
508     Записывает в root значение &boost::unit_test::framework::get( root->p_parent_id, TUT_ANY )
510   Объявляет — junit_result_helper ch( ostr, *root, map_tests, this->runner_log_entry, m_display_build_info );
511   Вызывает traverse_test_tree( root->p_id, ch, true )
513 Иначе
514   Операция — ostr << "<testsuites errors=\"1\">"
515   Операция — ostr << "<testsuite errors=\"1\" name=\"boost-test-framework\">"
516   Операция — ostr << "<testcase assertions=\"1\" name=\"test-setup\">"
517   Операция — ostr << "<system-out>Incorrect setup: no test case executed</system-out>"
518   Операция — ostr << "</testcase></testsuite></testsuites>"
520 Завершает вызов без значения
```

<a id="sym-1755479"></a>

## boost::unit_test::output::junit_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 526 · function

```
void boost::unit_test::output::junit_log_formatter::log_build_info(std::ostream &,bool log_build_info)
```

Выполняет присваивание m_display_build_info из log_build_info. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 526–529

```
528 Записывает в m_display_build_info значение log_build_info
```

<a id="sym-1755480"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 534 · function

```
void boost::unit_test::output::junit_log_formatter::test_unit_start(std::ostream &,test_unit const & tu)
```

AST · строки 534–538

```
536 Вызывает list_path_to_root.push_back( tu.p_id )
537 Вызывает map_tests.insert(std::make_pair(tu.p_id, junit_impl::junit_log_helper()))
```

<a id="sym-1755481"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 546 · function

```
void boost::unit_test::output::junit_log_formatter::test_unit_finish(std::ostream &,test_unit const & tu,unsigned long)
```

AST · строки 546–552

```
549 Вызывает boost::ignore_unused( tu )
550 Вызывает assert( tu.p_id == list_path_to_root.back() )
551 Вызывает list_path_to_root.pop_back()
```

<a id="sym-1755482"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 555 · function

```
void boost::unit_test::output::junit_log_formatter::test_unit_aborted(std::ostream &,test_unit const & tu)
```

AST · строки 555–560

```
557 Вызывает boost::ignore_unused( tu )
558 Вызывает assert( tu.p_id == list_path_to_root.back() )
```

<a id="sym-1755483"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 565 · function

```
void boost::unit_test::output::junit_log_formatter::test_unit_timed_out(std::ostream &,test_unit const & tu)
```

AST · строки 565–579

```
567 Если (tu.p_type == TUT_SUITE)
571   Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
572   Объявляет — junit_impl::junit_log_helper::assertion_entry entry;
573   Записывает в entry.logentry_message значение "test-suite time out"
574   Записывает в entry.logentry_type значение "execution timeout"
575   Записывает в entry.log_entry значение junit_impl::junit_log_helper::assertion_entry::log_entry_error
576   Записывает в entry.output значение "the current suite exceeded the allocated execution time"
577   Вызывает last_entry.assertion_entries.push_back(entry)
```

<a id="sym-1755484"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 584 · function

```
void boost::unit_test::output::junit_log_formatter::test_unit_skipped(std::ostream &,test_unit const & tu,const_string reason)
```

AST · строки 584–591

```
589 Объявляет — junit_impl::junit_log_helper& v = map_tests[tu.p_id];
590 Вызывает v.skipping_reason.assign(reason.begin(), reason.end())
```

<a id="sym-1755485"></a>

## boost::unit_test::output::junit_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 596 · function

```
void boost::unit_test::output::junit_log_formatter::log_exception_start(std::ostream &,log_checkpoint_data const & checkpoint_data,execution_exception const & ex)
```

AST · строки 596–659

```
598 Объявляет — std::ostringstream o;
599 Объявляет — execution_exception::location const& loc = ex.where();
601 Записывает в m_is_last_assertion_or_error значение false
603 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
605 Объявляет — junit_impl::junit_log_helper::assertion_entry entry;
607 Записывает в entry.logentry_message значение "unexpected exception"
608 Записывает в entry.log_entry значение junit_impl::junit_log_helper::assertion_entry::log_entry_error
610 Выбор ветви — switch(ex.code())
612   Ветка execution_exception::cpp_exception_error
613     Записывает в entry.logentry_type значение "uncaught exception"
614     Выходит из ближайшего цикла или switch — break;
615   Ветка execution_exception::timeout_error
616     Записывает в entry.logentry_type значение "execution timeout"
617     Выходит из ближайшего цикла или switch — break;
618   Ветка execution_exception::user_error
619     Записывает в entry.logentry_type значение "user, assert() or CRT error"
620     Выходит из ближайшего цикла или switch — break;
621   Ветка execution_exception::user_fatal_error
623     Записывает в entry.logentry_type значение "user fatal error"
624     Выходит из ближайшего цикла или switch — break;
625   Ветка execution_exception::system_error
626     Записывает в entry.logentry_type значение "system error"
627     Выходит из ближайшего цикла или switch — break;
628   Ветка execution_exception::system_fatal_error
629     Записывает в entry.logentry_type значение "system fatal error"
630     Выходит из ближайшего цикла или switch — break;
631   Ветка default
632     Записывает в entry.logentry_type значение "no error"
633     Выходит из ближайшего цикла или switch — break;
636 Операция — o << "UNCAUGHT EXCEPTION:" << std::endl
637 Если ( !loc.m_function.is_empty() )
638   Операция — o << "- function: \"" << loc.m_function << "\"" << std::endl
640 Операция — o << "- file: " << file_basename(loc.m_file_name) << std::endl << "- line: " << loc.m_line_num << std::endl << std::endl
644 Операция — o << "\nEXCEPTION STACK TRACE: --------------\n" << ex.what() << "\n-------------------------------------"
647 Если ( !checkpoint_data.m_file_name.is_empty() )
648   Операция — o << std::endl << std::endl << "Last checkpoint:" << std::endl << "- message: \"" << checkpoint_data.m_message << "\"" << std::endl << "- file: " << file_basename(checkpoint_data.m_file_name) << std::endl << "- line: " << checkpoint_data.m_line_num << std::endl
656 Записывает в entry.output значение o.str()
658 Вызывает last_entry.assertion_entries.push_back(entry)
```

<a id="sym-1755486"></a>

## boost::unit_test::output::junit_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 664 · function

```
void boost::unit_test::output::junit_log_formatter::log_exception_finish(std::ostream &)
```

AST · строки 664–669

```
667 Вызывает assert(!get_current_log_entry().assertion_entries.back().sealed)
668 Записывает в get_current_log_entry().assertion_entries.back().sealed значение true
```

<a id="sym-1755487"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 674 · function

```
void boost::unit_test::output::junit_log_formatter::log_entry_start(std::ostream &,log_entry_data const & entry_data,log_entry_types let)
```

AST · строки 674–742

```
676 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
677 Записывает в last_entry.skipping значение false
678 Записывает в m_is_last_assertion_or_error значение true
679 Выбор ветви — switch(let)
681   Ветка unit_test_log_formatter::BOOST_UTL_ET_INFO
683     Если (m_log_level_internal > log_successful_tests)
684       Записывает в last_entry.skipping значение true
685       Выходит из ближайшего цикла или switch — break;
687     Операция — BOOST_FALLTHROUGH
689   Ветка unit_test_log_formatter::BOOST_UTL_ET_MESSAGE
691     Если (m_log_level_internal > log_messages)
692       Записывает в last_entry.skipping значение true
693       Выходит из ближайшего цикла или switch — break;
695     Операция — BOOST_FALLTHROUGH
697   Ветка unit_test_log_formatter::BOOST_UTL_ET_WARNING
699     Если (m_log_level_internal > log_warnings)
700       Записывает в last_entry.skipping значение true
701       Выходит из ближайшего цикла или switch — break;
703     Объявляет — std::ostringstream o;
704     Объявляет — junit_impl::junit_log_helper::assertion_entry entry;
706     Записывает в entry.log_entry значение junit_impl::junit_log_helper::assertion_entry::log_entry_info
707     Записывает в entry.logentry_message значение "info"
708     Записывает в entry.logentry_type значение "message"
710     Операция — o << (let == unit_test_log_formatter::BOOST_UTL_ET_WARNING ? "WARNING:" : (let == unit_test_log_formatter::BOOST_UTL_ET_MESSAGE ? "MESSAGE:" : "INFO:")) << std::endl << "- file   : " << file_basename(entry_data.m_file_name) << std::endl << "- line   : " << entry_data.m_line_num << std::endl << "- message: "
718     Обновляет entry.output операцией += с o.str()
719     Вызывает last_entry.assertion_entries.push_back(entry)
720     Выходит из ближайшего цикла или switch — break;
722   Ветка default
723   Ветка unit_test_log_formatter::BOOST_UTL_ET_ERROR
724   Ветка unit_test_log_formatter::BOOST_UTL_ET_FATAL_ERROR
726     Объявляет — std::ostringstream o;
727     Объявляет — junit_impl::junit_log_helper::assertion_entry entry;
728     Записывает в entry.log_entry значение junit_impl::junit_log_helper::assertion_entry::log_entry_failure
729     Записывает в entry.logentry_message значение "failure"
730     Записывает в entry.logentry_type значение (let == unit_test_log_formatter::BOOST_UTL_ET_ERROR ? "assertion error" : "fatal error")
732     Операция — o << "ASSERTION FAILURE:" << std::endl << "- file   : " << file_basename(entry_data.m_file_name) << std::endl << "- line   : " << entry_data.m_line_num << std::endl << "- message: "
737     Обновляет entry.output операцией += с o.str()
738     Вызывает last_entry.assertion_entries.push_back(entry)
739     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755488"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 747 · function

```
void boost::unit_test::output::junit_log_formatter::log_entry_value(std::ostream &,const_string value)
```

AST · строки 747–766

```
749 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
750 Если (last_entry.skipping)
751   Завершает вызов без значения
753 Вызывает assert(last_entry.assertion_entries.empty() || !last_entry.assertion_entries.back().sealed)
755 Если (!last_entry.assertion_entries.empty())
757   Объявляет — junit_impl::junit_log_helper::assertion_entry& log_entry = last_entry.assertion_entries.back();
758   Обновляет log_entry.output операцией += с value
760 Иначе
764   Вызывает last_entry.system_out.push_back(std::string(value.begin(), value.end()))
```

<a id="sym-1755489"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 771 · function

```
void boost::unit_test::output::junit_log_formatter::log_entry_finish(std::ostream &)
```

AST · строки 771–789

```
773 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
774 Если (!last_entry.skipping)
776   Вызывает assert(last_entry.assertion_entries.empty() || !last_entry.assertion_entries.back().sealed)
778   Если (!last_entry.assertion_entries.empty())
779     Объявляет — junit_impl::junit_log_helper::assertion_entry& log_entry = last_entry.assertion_entries.back();
780     Обновляет log_entry.output операцией += с "\n\n"
781     Записывает в log_entry.sealed значение true
783   Иначе
784     Вызывает last_entry.system_out.push_back("\n\n")
788 Записывает в last_entry.skipping значение false
```

<a id="sym-1755490"></a>

## boost::unit_test::output::junit_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 794 · function

```
void boost::unit_test::output::junit_log_formatter::entry_context_start(std::ostream &,log_level)
```

AST · строки 794–812

```
796 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
797 Если (last_entry.skipping)
798   Завершает вызов без значения
800 Объявляет — std::vector< junit_impl::junit_log_helper::assertion_entry > &v_failure_or_error = last_entry.assertion_entries;
801 Вызывает assert(!v_failure_or_error.back().sealed)
803 Объявляет — junit_impl::junit_log_helper::assertion_entry& last_log_entry = v_failure_or_error.back();
804 Если (m_is_last_assertion_or_error)
806   Обновляет last_log_entry.output операцией += с "\n- context:\n"
808 Иначе
810   Обновляет last_log_entry.output операцией += с "\n\nCONTEXT:\n"
```

<a id="sym-1755491"></a>

## boost::unit_test::output::junit_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 817 · function

```
void boost::unit_test::output::junit_log_formatter::entry_context_finish(std::ostream &,log_level)
```

AST · строки 817–824

```
820 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
821 Если (last_entry.skipping)
822   Завершает вызов без значения
823 Вызывает assert(!get_current_log_entry().assertion_entries.back().sealed)
```

<a id="sym-1755492"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 829 · function

```
void boost::unit_test::output::junit_log_formatter::log_entry_context(std::ostream &,log_level,const_string context_descr)
```

AST · строки 829–840

```
831 Объявляет — junit_impl::junit_log_helper& last_entry = get_current_log_entry();
832 Если (last_entry.skipping)
833   Завершает вызов без значения
835 Вызывает assert(!last_entry.assertion_entries.back().sealed)
836 Объявляет — junit_impl::junit_log_helper::assertion_entry& last_log_entry = get_current_log_entry().assertion_entries.back();
838 Обновляет last_log_entry.output операцией += с (m_is_last_assertion_or_error ? "  - '": "- '") + std::string(context_descr.begin(), context_descr.end()) + "'\n"
```

<a id="sym-1755493"></a>

## boost::unit_test::output::junit_log_formatter::get_default_stream_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/junit_log_formatter.ipp, строка 846 · function

```
std::string boost::unit_test::output::junit_log_formatter::get_default_stream_description() const
```

AST · строки 846–870

```
847 Объявляет — std::string name = framework::master_test_suite().p_name.value;
849 Объявляет — static const std::string to_replace[] = { " ", "\"", "/", "\\", ":"};
850 Объявляет — static const std::string replacement[] = { "_", "_" , "_", "_" , "_"};
852 Записывает в name значение unit_test::utils::replace_all_occurrences_of( name, to_replace, to_replace + sizeof(to_replace)/sizeof(to_replace[0]), replacement, replacement + sizeof(replacement)/sizeof(replacement[0]))
857 Объявляет — std::ifstream check_init((name + ".xml").c_str());
858 Если (!check_init)
859   Возвращает name + ".xml"
861 Объявляет — int index = 0;
862 Цикл — for(; index < 100; index++)
863   Объявляет — std::string candidate = name + "_" + utils::string_cast(index) + ".xml";
864   Объявляет — std::ifstream file(candidate.c_str());
865   Если (!file)
866     Возвращает candidate
869 Возвращает name + ".xml"
```

<a id="sym-1755494"></a>

## boost::unit_test::output::__anonf73a61130111::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 52 · function

```
std::ostream & boost::unit_test::output::__anonf73a61130111::operator <<(utils::custom_printer<quote> const & p,T const & value)
```

AST · строки 52–57

```
54 Операция — *p << '"' << value << '"'
56 Возвращает *p
```

<a id="sym-1755495"></a>

## boost::unit_test::output::__anonf73a61130111::print_stat_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 62 · function

```
void boost::unit_test::output::__anonf73a61130111::print_stat_value(std::ostream & ostr,counter_t v,counter_t indent,counter_t total,const_string name,const_string res)
```

AST · строки 62–72

```
64 Если ( v == 0 )
65   Завершает вызов без значения
67 Если ( total > 0 )
68   Операция — ostr << std::setw( static_cast<int>(indent) ) << "" << v << ' ' << name << ( v != 1 ? "s" : "" ) << " out of " << total << ' ' << res << '\n'
70 Иначе
71   Операция — ostr << std::setw( static_cast<int>(indent) ) << "" << v << ' ' << res << ' ' << name << ( v != 1 ? "s" : "" ) << '\n'
```

<a id="sym-1755496"></a>

## boost::unit_test::output::plain_report_formatter::results_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 83 · function

```
void boost::unit_test::output::plain_report_formatter::results_report_start(std::ostream & ostr)
```

AST · строки 83–88

```
85 Записывает в m_indent значение 0
86 Записывает в m_color_output значение runtime_config::get<bool>( runtime_config::btrt_color_output )
87 Операция — ostr << '\n'
```

<a id="sym-1755497"></a>

## boost::unit_test::output::plain_report_formatter::results_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 93 · function

```
void boost::unit_test::output::plain_report_formatter::results_report_finish(std::ostream & ostr)
```

Передаёт управление ostr.flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает ostr.flush()
```

<a id="sym-1755498"></a>

## boost::unit_test::output::plain_report_formatter::test_unit_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 101 · function

```
void boost::unit_test::output::plain_report_formatter::test_unit_report_start(test_unit const & tu,std::ostream & ostr)
```

AST · строки 101–150

```
103 Объявляет — test_results const& tr = results_collector.results( tu.p_id );
105 Объявляет — const_string descr;
107 Если ( tr.passed() )
108   Записывает в descr значение "has passed"
109 Иначе
109   Если ( tr.p_skipped )
110     Записывает в descr значение "was skipped"
111   Иначе
111     Если ( tr.p_timed_out )
112       Записывает в descr значение "has timed out"
113     Иначе
113       Если ( tr.p_aborted )
114         Записывает в descr значение "was aborted"
115       Иначе
116         Записывает в descr значение "has failed"
118 Операция — ostr << std::setw( static_cast<int>(m_indent) ) << "" << "Test " << tu.p_type_name << ' ' << quote() << tu.full_name() << ' ' << descr
121 Если ( tr.p_skipped )
122   Операция — ostr << "\n"
123   Обновляет m_indent операцией += с 2
124   Завершает вызов без значения
128 Объявляет — counter_t total_assertions = tr.p_assertions_passed + tr.p_assertions_failed;
129 Объявляет — counter_t total_tc = tr.p_test_cases_passed + tr.p_test_cases_warned + tr.p_test_cases_failed + tr.p_test_cases_skipped + tr.p_test_cases_timed_out;
131 Если ( total_assertions > 0 || total_tc > 0 || tr.p_warnings_failed > 0)
132   Операция — ostr << " with:"
134 Операция — ostr << '\n'
135 Обновляет m_indent операцией += с 2
137 Вызывает print_stat_value( ostr, tr.p_test_cases_passed , m_indent, total_tc , "test case", "passed" )
138 Вызывает print_stat_value( ostr, tr.p_test_cases_warned , m_indent, total_tc , "test case", "passed with warnings" )
139 Вызывает print_stat_value( ostr, tr.p_test_cases_failed , m_indent, total_tc , "test case", "failed" )
140 Вызывает print_stat_value( ostr, tr.p_test_cases_timed_out, m_indent, total_tc , "test case", "timed-out" )
141 Вызывает print_stat_value( ostr, tr.p_test_suites_timed_out, m_indent, tr.p_test_suites, "test suite", "timed-out" )
142 Вызывает print_stat_value( ostr, tr.p_test_cases_skipped, m_indent, total_tc , "test case", "skipped" )
143 Вызывает print_stat_value( ostr, tr.p_test_cases_aborted, m_indent, total_tc , "test case", "aborted" )
144 Вызывает print_stat_value( ostr, tr.p_assertions_passed , m_indent, total_assertions, "assertion", "passed" )
145 Вызывает print_stat_value( ostr, tr.p_assertions_failed , m_indent, total_assertions, "assertion", "failed" )
146 Вызывает print_stat_value( ostr, tr.p_warnings_failed , m_indent, 0 , "warning" , "failed" )
147 Вызывает print_stat_value( ostr, tr.p_expected_failures , m_indent, 0 , "failure" , "expected" )
149 Операция — ostr << '\n'
```

<a id="sym-1755499"></a>

## boost::unit_test::output::plain_report_formatter::test_unit_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 155 · function

```
void boost::unit_test::output::plain_report_formatter::test_unit_report_finish(test_unit const &,std::ostream &)
```

AST · строки 155–158

```
157 Обновляет m_indent операцией -= с 2
```

<a id="sym-1755500"></a>

## boost::unit_test::output::plain_report_formatter::do_confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/plain_report_formatter.ipp, строка 163 · function

```
void boost::unit_test::output::plain_report_formatter::do_confirmation_report(test_unit const & tu,std::ostream & ostr)
```

AST · строки 163–208

```
165 Объявляет — test_results const& tr = results_collector.results( tu.p_id );
167 Если ( tr.passed() )
168   Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, ostr, term_attr::BRIGHT, term_color::GREEN )
170   Операция — ostr << "*** No errors detected\n"
171   Завершает вызов без значения
174 Вызывает BOOST_TEST_SCOPE_SETCOLOR( m_color_output, ostr, term_attr::BRIGHT, term_color::RED )
176 Если ( tr.p_skipped )
177   Операция — ostr << "*** The test " << tu.p_type_name << ' ' << quote() << tu.full_name() << " was skipped" << "; see standard output for details\n"
179   Завершает вызов без значения
182 Если ( tr.p_timed_out )
183   Операция — ostr << "*** The test " << tu.p_type_name << ' ' << quote() << tu.full_name() << " has timed out" << "; see standard output for details\n"
185   Завершает вызов без значения
188 Если ( tr.p_aborted )
189   Операция — ostr << "*** The test " << tu.p_type_name << ' ' << quote() << tu.full_name() << " was aborted" << "; see standard output for details\n"
193 Если ( tr.p_assertions_failed == 0 )
194   Если ( !tr.p_aborted )
195     Операция — ostr << "*** Errors were detected in the test " << tu.p_type_name << ' ' << quote() << tu.full_name() << "; see standard output for details\n"
197   Завершает вызов без значения
200 Объявляет — counter_t num_failures = tr.p_assertions_failed;
202 Операция — ostr << "*** " << num_failures << " failure" << ( num_failures != 1 ? "s are" : " is" ) << " detected"
204 Если ( tr.p_expected_failures > 0 )
205   Операция — ostr << " (" << tr.p_expected_failures << " failure" << ( tr.p_expected_failures != 1 ? "s are" : " is" ) << " expected)"
207 Операция — ostr << " in the test " << tu.p_type_name << " " << quote() << tu.full_name() << "\n"
```

<a id="sym-1755501"></a>

## boost::unit_test::progress_display::progress_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 43 · function

```
boost::unit_test::progress_display::progress_display(counter_t expected_count,std::ostream & os)
```

AST · строки 43–57

```
44 Инициализирует — : m_os(os) , m_count( 0 ) , m_expected_count( expected_count ) , m_next_tic_count( 0 ) , m_tic( 0 )
51 Операция — m_os << "\n0%   10   20   30   40   50   60   70   80   90   100%" << "\n|----|----|----|----|----|----|----|----|----|----|" << std::endl
55 Если ( !m_expected_count )
56   Записывает в m_expected_count значение 1
```

<a id="sym-1755502"></a>

## boost::unit_test::progress_display::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 59 · function

```
unsigned long boost::unit_test::progress_display::operator +=(unsigned long increment)
```

AST · строки 59–84

```
61 Если ( (m_count += increment) < m_next_tic_count )
62   Возвращает m_count
67 Объявляет — unsigned int tics_needed = static_cast<unsigned int>( (static_cast<double>(m_count)/m_expected_count)*50.0 );
70 Тело цикла — do
71   Операция — m_os << '*' << std::flush
70 Условие продолжения — ( ++m_tic < tics_needed )
74 Записывает в m_next_tic_count значение static_cast<unsigned long>((m_tic/50.0) * m_expected_count)
76 Если ( m_count == m_expected_count )
77   Если ( m_tic < 51 )
78     Операция — m_os << '*'
80   Операция — m_os << std::endl
83 Возвращает m_count
```

<a id="sym-1755503"></a>

## boost::unit_test::progress_display::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 85 · function

```
unsigned long boost::unit_test::progress_display::operator ++()
```

AST · строки 85–85

```
85 Возвращает operator+=( 1 )
```

<a id="sym-1755504"></a>

## boost::unit_test::progress_display::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 86 · function

```
unsigned long boost::unit_test::progress_display::count() const
```

AST · строки 86–86

```
86 Возвращает m_count
```

<a id="sym-1755505"></a>

## boost::unit_test::progress_display::BOOST_DELETED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 90 · prototype

```
progress_display (progress_display const &) boost::unit_test::progress_display::BOOST_DELETED_FUNCTION(progress_display & operator=(progress_display const &))
```

[Одноимённые определения макроса](macros.md#macro-68)

<a id="sym-1755506"></a>

## boost::unit_test::__anonbd835b0d0111::progress_monitor_impl::progress_monitor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 104 · function

```
boost::unit_test::__anonbd835b0d0111::progress_monitor_impl::progress_monitor_impl()
```

AST · строки 104–108

```
105 Инициализирует — : m_stream( &std::cout ) , m_color_output( false )
107 Пустое тело функции.
```

<a id="sym-1755507"></a>

## boost::unit_test::__anonbd835b0d0111::s_pm_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 115 · function

```
progress_monitor_impl & boost::unit_test::__anonbd835b0d0111::s_pm_impl()
```

Границы Ctags · строки 115–115

```
115 Объявляет — static progress_monitor_impl the_inst;
115 Возвращает the_inst
```

<a id="sym-1755508"></a>

## boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 124 · function

```
boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL(progress_monitor_t)
```

Границы Ctags · строки 124–136

```
131 Записывает в s_pm_impl().m_color_output значение runtime_config::get<bool>( runtime_config::btrt_color_output )
133 Вызывает PM_SCOPED_COLOR()
135 Вызывает s_pm_impl().m_progress_display.reset( new progress_display( test_cases_amount, *s_pm_impl().m_stream ) )
```

<a id="sym-1755509"></a>

## boost::unit_test::progress_monitor_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 141 · function

```
void boost::unit_test::progress_monitor_t::test_aborted()
```

AST · строки 141–146

```
143 Вызывает PM_SCOPED_COLOR()
145 Обновляет (*s_pm_impl().m_progress_display) операцией += с s_pm_impl().m_progress_display->count()
```

<a id="sym-1755510"></a>

## boost::unit_test::progress_monitor_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 151 · function

```
void boost::unit_test::progress_monitor_t::test_unit_finish(test_unit const & tu,unsigned long)
```

AST · строки 151–157

```
153 Вызывает PM_SCOPED_COLOR()
155 Если ( tu.p_type == TUT_CASE )
156   Операция — ++(*s_pm_impl().m_progress_display)
```

<a id="sym-1755511"></a>

## boost::unit_test::progress_monitor_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 162 · function

```
void boost::unit_test::progress_monitor_t::test_unit_skipped(test_unit const & tu,const_string)
```

AST · строки 162–170

```
164 Вызывает PM_SCOPED_COLOR()
166 Объявляет — test_case_counter tcc;
167 Вызывает traverse_test_tree( tu, tcc )
169 Обновляет (*s_pm_impl().m_progress_display) операцией += с tcc.p_count
```

<a id="sym-1755512"></a>

## boost::unit_test::progress_monitor_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/progress_monitor.ipp, строка 175 · function

```
void boost::unit_test::progress_monitor_t::set_stream(std::ostream & ostr)
```

AST · строки 175–178

```
177 Записывает в s_pm_impl().m_stream значение &ostr
```

<a id="sym-1755513"></a>

## boost::unit_test::test_results::test_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 44 · function

```
boost::unit_test::test_results::test_results()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает clear()
```

<a id="sym-1755514"></a>

## boost::unit_test::test_results::passed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 52 · function

```
bool boost::unit_test::test_results::passed() const
```

AST · строки 52–63

```
56 Возвращает !p_skipped && p_test_cases_failed == 0 && p_assertions_failed <= p_expected_failures && // p_test_cases_skipped == 0 && !p_timed_out && p_test_cases_timed_out == 0 && !aborted()
```

<a id="sym-1755515"></a>

## boost::unit_test::test_results::aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 68 · function

```
bool boost::unit_test::test_results::aborted() const
```

AST · строки 68–71

```
70 Возвращает p_aborted
```

<a id="sym-1755516"></a>

## boost::unit_test::test_results::skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 76 · function

```
bool boost::unit_test::test_results::skipped() const
```

AST · строки 76–79

```
78 Возвращает p_skipped
```

<a id="sym-1755517"></a>

## boost::unit_test::test_results::result_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 84 · function

```
int boost::unit_test::test_results::result_code() const
```

AST · строки 84–90

```
86 Возвращает passed() ? exit_success : ( (p_assertions_failed > p_expected_failures || p_skipped || p_timed_out || p_test_cases_timed_out ) ? exit_test_failure : exit_exception_failure )
```

<a id="sym-1755518"></a>

## boost::unit_test::test_results::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 95 · function

```
void boost::unit_test::test_results::operator +=(test_results const & tr)
```

AST · строки 95–109

```
97 Обновляет p_test_suites.value операцией += с tr.p_test_suites
98 Обновляет p_assertions_passed.value операцией += с tr.p_assertions_passed
99 Обновляет p_assertions_failed.value операцией += с tr.p_assertions_failed
100 Обновляет p_warnings_failed.value операцией += с tr.p_warnings_failed
101 Обновляет p_test_cases_passed.value операцией += с tr.p_test_cases_passed
102 Обновляет p_test_cases_warned.value операцией += с tr.p_test_cases_warned
103 Обновляет p_test_cases_failed.value операцией += с tr.p_test_cases_failed
104 Обновляет p_test_cases_skipped.value операцией += с tr.p_test_cases_skipped
105 Обновляет p_test_cases_aborted.value операцией += с tr.p_test_cases_aborted
106 Обновляет p_test_cases_timed_out.value операцией += с tr.p_test_cases_timed_out
107 Обновляет p_test_suites_timed_out.value операцией += с tr.p_test_suites_timed_out
108 Обновляет p_duration_microseconds.value операцией += с tr.p_duration_microseconds
```

<a id="sym-1755519"></a>

## boost::unit_test::test_results::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 114 · function

```
void boost::unit_test::test_results::clear()
```

AST · строки 114–132

```
116 Записывает в p_test_suites.value значение 0
117 Записывает в p_assertions_passed.value значение 0
118 Записывает в p_assertions_failed.value значение 0
119 Записывает в p_warnings_failed.value значение 0
120 Записывает в p_expected_failures.value значение 0
121 Записывает в p_test_cases_passed.value значение 0
122 Записывает в p_test_cases_warned.value значение 0
123 Записывает в p_test_cases_failed.value значение 0
124 Записывает в p_test_cases_skipped.value значение 0
125 Записывает в p_test_cases_aborted.value значение 0
126 Записывает в p_test_cases_timed_out.value значение 0
127 Записывает в p_test_suites_timed_out.value значение 0
128 Записывает в p_duration_microseconds.value значение 0
129 Записывает в p_aborted.value значение false
130 Записывает в p_skipped.value значение false
131 Записывает в p_timed_out.value значение false
```

<a id="sym-1755520"></a>

## boost::unit_test::__anon2320b1690111::s_rc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 146 · function

```
results_collector_impl & boost::unit_test::__anon2320b1690111::s_rc_impl()
```

Границы Ctags · строки 146–146

```
146 Объявляет — static results_collector_impl the_inst;
146 Возвращает the_inst
```

<a id="sym-1755521"></a>

## boost::unit_test::__anon2320b1690111::clear_subtree_result::clear_subtree_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 151 · function

```
boost::unit_test::__anon2320b1690111::clear_subtree_result::clear_subtree_result(results_collector_impl & store)
```

AST · строки 151–153

```
152 Инициализирует — : m_store( store )
153 Пустое тело функции.
```

<a id="sym-1755522"></a>

## boost::unit_test::__anon2320b1690111::clear_subtree_result::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 156 · function

```
bool boost::unit_test::__anon2320b1690111::clear_subtree_result::visit(test_unit const & tu)
```

AST · строки 156–164

```
158 Операция — typedef std::map<test_unit_id,test_results>::iterator iterator;
159 Объявляет — iterator found = m_store.m_results_store.find(tu.p_id);
160 Если (found != m_store.m_results_store.end())
161   Вызывает m_store.m_results_store.erase( found )
163 Возвращает true
```

<a id="sym-1755523"></a>

## boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 173 · function

```
boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL(results_collector_t)
```

Границы Ctags · строки 173–183

```
181 Объявляет — clear_subtree_result tree_clear(s_rc_impl());
182 Вызывает traverse_test_tree( id, tree_clear )
```

<a id="sym-1755524"></a>

## boost::unit_test::results_collector_t::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 188 · function

```
void boost::unit_test::results_collector_t::test_unit_start(test_unit const & tu)
```

AST · строки 188–196

```
191 Объявляет — test_results& tr = s_rc_impl().m_results_store[tu.p_id];
193 Вызывает tr.clear()
195 Записывает в tr.p_expected_failures.value значение tu.p_expected_failures
```

<a id="sym-1755525"></a>

## boost::unit_test::results_collect_helper::results_collect_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 202 · function

```
boost::unit_test::results_collect_helper::results_collect_helper(test_results & tr,test_unit const & ts)
```

AST · строки 202–202

```
202 Инициализирует — : m_tr( tr ), m_ts( ts )
202 Пустое тело функции.
```

<a id="sym-1755526"></a>

## boost::unit_test::results_collect_helper::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 204 · function

```
void boost::unit_test::results_collect_helper::visit(test_case const & tc)
```

AST · строки 204–227

```
206 Объявляет — test_results const& tr = results_collector.results( tc.p_id );
207 Обновляет m_tr операцией += с tr
209 Если ( tr.passed() )
210   Если ( tr.p_warnings_failed )
211     Операция — m_tr.p_test_cases_warned.value++
212   Иначе
213     Операция — m_tr.p_test_cases_passed.value++
215 Иначе
215   Если ( tr.p_timed_out )
216     Операция — m_tr.p_test_cases_timed_out.value++
218   Иначе
218     Если ( tr.p_skipped || !tc.is_enabled() )
219       Операция — m_tr.p_test_cases_skipped.value++
221     Иначе
222       Если ( tr.p_aborted )
223         Операция — m_tr.p_test_cases_aborted.value++
225       Операция — m_tr.p_test_cases_failed.value++
```

<a id="sym-1755527"></a>

## boost::unit_test::results_collect_helper::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 228 · function

```
bool boost::unit_test::results_collect_helper::test_suite_start(test_suite const & ts)
```

AST · строки 228–239

```
230 Если ( m_ts.p_id == ts.p_id )
231   Возвращает true
233 Обновляет m_tr операцией += с results_collector.results( ts.p_id )
234 Операция — m_tr.p_test_suites.value++
236 Если ( results_collector.results( ts.p_id ).p_timed_out )
237   Операция — m_tr.p_test_suites_timed_out.value++
238 Возвращает false
```

<a id="sym-1755528"></a>

## boost::unit_test::results_collector_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 250 · function

```
void boost::unit_test::results_collector_t::test_unit_finish(test_unit const & tu,unsigned long elapsed_in_microseconds)
```

AST · строки 250–267

```
252 Объявляет — test_results & tr = s_rc_impl().m_results_store[tu.p_id];
253 Если ( tu.p_type == TUT_SUITE )
254   Объявляет — results_collect_helper ch( tr, tu );
255   Вызывает traverse_test_tree( tu, ch, true )
257 Иначе
258   Объявляет — bool num_failures_match = tr.p_aborted || tr.p_assertions_failed >= tr.p_expected_failures;
259   Если ( !num_failures_match )
260     Вызывает BOOST_TEST_FRAMEWORK_MESSAGE( "Test case " << tu.full_name() << " has fewer failures than expected" )
262   Объявляет — bool check_any_assertions = tr.p_aborted || (tr.p_assertions_failed != 0) || (tr.p_assertions_passed != 0);
263   Если ( !check_any_assertions )
264     Вызывает BOOST_TEST_FRAMEWORK_MESSAGE( "Test case " << tu.full_name() << " did not check any assertions" )
266 Записывает в tr.p_duration_microseconds.value значение elapsed_in_microseconds
```

<a id="sym-1755529"></a>

## boost::unit_test::results_collector_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 272 · function

```
void boost::unit_test::results_collector_t::test_unit_skipped(test_unit const & tu,const_string)
```

AST · строки 272–285

```
274 Объявляет — test_results& tr = s_rc_impl().m_results_store[tu.p_id];
275 Вызывает tr.clear()
277 Записывает в tr.p_skipped.value значение true
279 Если ( tu.p_type == TUT_SUITE )
280   Объявляет — test_case_counter tcc(true);
281   Вызывает traverse_test_tree( tu, tcc, true )
283   Записывает в tr.p_test_cases_skipped.value значение tcc.p_count
```

<a id="sym-1755530"></a>

## boost::unit_test::results_collector_t::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 290 · function

```
void boost::unit_test::results_collector_t::test_unit_timed_out(test_unit const & tu)
```

AST · строки 290–294

```
292 Объявляет — test_results& tr = s_rc_impl().m_results_store[tu.p_id];
293 Записывает в tr.p_timed_out.value значение true
```

<a id="sym-1755531"></a>

## boost::unit_test::results_collector_t::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 299 · function

```
void boost::unit_test::results_collector_t::assertion_result(unit_test::assertion_result ar)
```

AST · строки 299–311

```
301 Объявляет — test_results& tr = s_rc_impl().m_results_store[framework::current_test_case_id()];
303 Выбор ветви — switch( ar )
304   Ветка AR_PASSED
304     Операция — tr.p_assertions_passed.value++
304     Выходит из ближайшего цикла или switch — break;
305   Ветка AR_FAILED
305     Операция — tr.p_assertions_failed.value++
305     Выходит из ближайшего цикла или switch — break;
306   Ветка AR_TRIGGERED
306     Операция — tr.p_warnings_failed.value++
306     Выходит из ближайшего цикла или switch — break;
309 Если ( tr.p_assertions_failed == 1 )
310   Вызывает first_failed_assertion()
```

<a id="sym-1755532"></a>

## boost::unit_test::results_collector_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 316 · function

```
void boost::unit_test::results_collector_t::exception_caught(execution_exception const & ex)
```

AST · строки 316–324

```
318 Объявляет — test_results& tr = s_rc_impl().m_results_store[framework::current_test_case_id()];
320 Операция — tr.p_assertions_failed.value++
321 Если ( ex.code() == execution_exception::timeout_error )
322   Записывает в tr.p_timed_out.value значение true
```

<a id="sym-1755533"></a>

## boost::unit_test::results_collector_t::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 329 · function

```
void boost::unit_test::results_collector_t::test_unit_aborted(test_unit const & tu)
```

AST · строки 329–332

```
331 Записывает в s_rc_impl().m_results_store[tu.p_id].p_aborted.value значение true
```

<a id="sym-1755534"></a>

## boost::unit_test::results_collector_t::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_collector.ipp, строка 337 · function

```
test_results const & boost::unit_test::results_collector_t::results(test_unit_id id) const
```

AST · строки 337–340

```
339 Возвращает s_rc_impl().m_results_store[id]
```

<a id="sym-1755535"></a>

## boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::results_reporter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 54 · function

```
boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::results_reporter_impl()
```

AST · строки 54–59

```
55 Инициализирует — : m_stream( &std::cerr ) , m_stream_state_saver( new io_saver_type( std::cerr ) ) , m_report_level( CONFIRMATION_REPORT ) , m_formatter( new output::plain_report_formatter )
59 Пустое тело функции.
```

<a id="sym-1755536"></a>

## boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 62 · function

```
void boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::visit(test_case const & tc)
```

AST · строки 62–66

```
64 Вызывает m_formatter->test_unit_report_start( tc, *m_stream )
65 Вызывает m_formatter->test_unit_report_finish( tc, *m_stream )
```

<a id="sym-1755537"></a>

## boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 67 · function

```
bool boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::test_suite_start(test_suite const & ts)
```

AST · строки 67–76

```
69 Вызывает m_formatter->test_unit_report_start( ts, *m_stream )
71 Если ( m_report_level == DETAILED_REPORT && !results_collector.results( ts.p_id ).p_skipped )
72   Возвращает true
74 Вызывает m_formatter->test_unit_report_finish( ts, *m_stream )
75 Возвращает false
```

<a id="sym-1755538"></a>

## boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 77 · function

```
void boost::unit_test::results_reporter::__anon562f63f50111::results_reporter_impl::test_suite_finish(test_suite const & ts)
```

Передаёт управление m_formatter->test_unit_report_finish с аргументами  ts, *m_stream . Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает m_formatter->test_unit_report_finish( ts, *m_stream )
```

<a id="sym-1755539"></a>

## boost::unit_test::results_reporter::__anon562f63f50111::s_rr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 91 · function

```
results_reporter_impl & boost::unit_test::results_reporter::__anon562f63f50111::s_rr_impl()
```

Границы Ctags · строки 91–91

```
91 Объявляет — static results_reporter_impl the_inst;
91 Возвращает the_inst
```

<a id="sym-1755540"></a>

## boost::unit_test::results_reporter::set_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 100 · function

```
void boost::unit_test::results_reporter::set_level(report_level l)
```

AST · строки 100–104

```
102 Если ( l != INV_REPORT_LEVEL )
103   Записывает в s_rr_impl().m_report_level значение l
```

<a id="sym-1755541"></a>

## boost::unit_test::results_reporter::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 109 · function

```
void boost::unit_test::results_reporter::set_stream(std::ostream & ostr)
```

AST · строки 109–113

```
111 Записывает в s_rr_impl().m_stream значение &ostr
112 Вызывает s_rr_impl().m_stream_state_saver.reset( new io_saver_type( ostr ) )
```

<a id="sym-1755542"></a>

## boost::unit_test::results_reporter::get_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 118 · function

```
std::ostream & boost::unit_test::results_reporter::get_stream()
```

AST · строки 118–121

```
120 Возвращает *s_rr_impl().m_stream
```

<a id="sym-1755543"></a>

## boost::unit_test::results_reporter::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 126 · function

```
void boost::unit_test::results_reporter::set_format(output_format rf)
```

AST · строки 126–137

```
128 Выбор ветви — switch( rf )
129   Ветка default
130   Ветка OF_CLF
131     Вызывает set_format( new output::plain_report_formatter )
132     Выходит из ближайшего цикла или switch — break;
133   Ветка OF_XML
134     Вызывает set_format( new output::xml_report_formatter )
135     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755544"></a>

## boost::unit_test::results_reporter::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 142 · function

```
void boost::unit_test::results_reporter::set_format(results_reporter::format * f)
```

AST · строки 142–146

```
144 Если ( f )
145   Вызывает s_rr_impl().m_formatter.reset( f )
```

<a id="sym-1755545"></a>

## boost::unit_test::results_reporter::make_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/results_reporter.ipp, строка 155 · function

```
void boost::unit_test::results_reporter::make_report(report_level l,test_unit_id id)
```

AST · строки 155–187

```
157 Если ( l == INV_REPORT_LEVEL )
158   Записывает в l значение s_rr_impl().m_report_level
160 Если ( l == NO_REPORT )
161   Завершает вызов без значения
163 Если ( id == INV_TEST_UNIT_ID )
164   Записывает в id значение framework::master_test_suite().p_id
166 Вызывает s_rr_impl().m_stream_state_saver->restore()
168 Объявляет — report_level bkup = s_rr_impl().m_report_level;
169 Записывает в s_rr_impl().m_report_level значение l
171 Вызывает s_rr_impl().m_formatter->results_report_start( *s_rr_impl().m_stream )
173 Выбор ветви — switch( l )
174   Ветка CONFIRMATION_REPORT
175     Вызывает s_rr_impl().m_formatter->do_confirmation_report( framework::get<test_unit>( id ), *s_rr_impl().m_stream )
176     Выходит из ближайшего цикла или switch — break;
177   Ветка SHORT_REPORT
178   Ветка DETAILED_REPORT
179     Вызывает traverse_test_tree( id, s_rr_impl() )
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
182     Выходит из ближайшего цикла или switch — break;
185 Вызывает s_rr_impl().m_formatter->results_report_finish( *s_rr_impl().m_stream )
186 Записывает в s_rr_impl().m_report_level значение bkup
```

<a id="sym-1755546"></a>

## boost::unit_test::framework_init_observer_t::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 33 · function

```
void boost::unit_test::framework_init_observer_t::clear()
```

Выполняет присваивание m_has_failure из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в m_has_failure значение false
```

<a id="sym-1755547"></a>

## boost::unit_test::framework_init_observer_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 41 · function

```
void boost::unit_test::framework_init_observer_t::test_start(counter_t,test_unit_id)
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает clear()
```

<a id="sym-1755548"></a>

## boost::unit_test::framework_init_observer_t::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 49 · function

```
void boost::unit_test::framework_init_observer_t::assertion_result(unit_test::assertion_result ar)
```

AST · строки 49–56

```
51 Выбор ветви — switch( ar )
52   Ветка AR_FAILED
52     Записывает в m_has_failure значение true
52     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755549"></a>

## boost::unit_test::framework_init_observer_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 61 · function

```
void boost::unit_test::framework_init_observer_t::exception_caught(execution_exception const &)
```

Выполняет присваивание m_has_failure из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в m_has_failure значение true
```

<a id="sym-1755550"></a>

## boost::unit_test::framework_init_observer_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 67 · function

```
void boost::unit_test::framework_init_observer_t::test_aborted()
```

Выполняет присваивание m_has_failure из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в m_has_failure значение true
```

<a id="sym-1755551"></a>

## boost::unit_test::framework_init_observer_t::has_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_framework_init_observer.ipp, строка 76 · function

```
bool boost::unit_test::framework_init_observer_t::has_failed() const
```

AST · строки 76–79

```
78 Возвращает m_has_failure
```

<a id="sym-1755552"></a>

## test_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_main.ipp, строка 28 · prototype

```
int test_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1638.md#sym-1637236)

<a id="sym-1755553"></a>

## test_main_caller::test_main_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_main.ipp, строка 31 · function

```
test_main_caller::test_main_caller(int argc,char ** argv)
```

AST · строки 31–31

```
31 Инициализирует — : m_argc( argc ), m_argv( argv )
31 Пустое тело функции.
```

<a id="sym-1755554"></a>

## test_main_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_main.ipp, строка 33 · function

```
void test_main_caller::operator ()()
```

AST · строки 33–38

```
34 Объявляет — int test_main_result = test_main( m_argc, m_argv );
37 Вызывает BOOST_CHECK( test_main_result == 0 || test_main_result == boost::exit_success )
```

<a id="sym-1755555"></a>

## init_unit_test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_main.ipp, строка 51 · function

```
::boost::unit_test::test_suite * init_unit_test_suite(int argc,char * argv[])
```

AST · строки 51–59

```
52 Объявляет — using namespace ::boost::unit_test;
54 Записывает в framework::master_test_suite().p_name.value значение "Test Program"
56 Вызывает framework::master_test_suite().add( BOOST_TEST_CASE( test_main_caller( argc, argv ) ) )
58 Возвращает 0
```

<a id="sym-1755556"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 79 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,bool t)
```

AST · строки 79–82

```
81 Операция — ostr << std::boolalpha << t
```

<a id="sym-1755557"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 85 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,char t)
```

AST с фрагментами · строки 85–97

```
87 Если ( (std::isprint)( static_cast<unsigned char>(t) ) )
88   Операция — ostr << '\'' << t << '\''
89 Иначе
90   Операция — ostr << std::hex
91 Ветка препроцессора — #if BOOST_TEST_USE_STD_LOCALE
92   Фрагмент с неоднозначным синтаксисом — <<
92   Операция — std::showbase #else << "0x" #endif << static_cast<int>(t)
```

<a id="sym-1755558"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 102 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,unsigned char t)
```

AST с фрагментами · строки 102–112

```
104 Операция — ostr << std::hex
106 Ветка препроцессора — #if BOOST_TEST_USE_STD_LOCALE
107   Фрагмент с неоднозначным синтаксисом — <<
107   Операция — std::showbase #else << "0x" #endif << static_cast<int>(t)
```

<a id="sym-1755559"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 117 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,wchar_t r)
```

AST · строки 117–128

```
119 Объявляет — std::mbstate_t state;
120 Объявляет — std::string mb(MB_CUR_MAX, '\0');
121 Объявляет — std::size_t ret = std::wcrtomb(&mb[0], r, &state);
122 Если ( ret > 0)
123   Операция — ostr << mb
125 Иначе
126   Операция — ostr << "(wchar_t unable to convert)"
```

<a id="sym-1755560"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 133 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,char const * t)
```

AST · строки 133–136

```
135 Операция — ostr << ( t ? t : "null string" )
```

<a id="sym-1755561"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 141 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,wchar_t const * t)
```

AST · строки 141–149

```
143 Если (t)
144   Операция — ostr << static_cast<const void*>(t)
146 Иначе
147   Операция — ostr << "null w-string"
```

<a id="sym-1755562"></a>

## boost::test_tools::tt_detail::format_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 164 · function

```
void boost::test_tools::tt_detail::format_report(OutStream & os,assertion_result const & pr,unit_test::lazy_ostream const & assertion_descr,tool_level tl,check_type ct,std::size_t num_args,va_list args,char const * prefix,char const * suffix)
```

AST с фрагментами · строки 164–319

```
169 Объявляет — using namespace unit_test;
171 Выбор ветви — switch( ct )
172   Ветка CHECK_PRED
173     Операция — os << prefix << assertion_descr << suffix
175     Если ( !pr.has_empty_message() )
176       Операция — os << ". " << pr.message()
177     Выходит из ближайшего цикла или switch — break;
179   Ветка CHECK_BUILT_ASSERTION
180     Операция — os << prefix << assertion_descr << suffix
182     Если ( tl != PASS )
183       Объявляет — const_string details_message = pr.message();
185       Если ( !details_message.is_empty() )
186         Операция — os << details_message
189     Выходит из ближайшего цикла или switch — break;
192   Ветка CHECK_MSG
193     Если ( tl == PASS )
194       Операция — os << prefix << "'" << assertion_descr << "'" << suffix
195     Иначе
196       Операция — os << assertion_descr
198     Если ( !pr.has_empty_message() )
199       Операция — os << ". " << pr.message()
200     Выходит из ближайшего цикла или switch — break;
202   Ветка CHECK_EQUAL
203   Ветка CHECK_NE
204   Ветка CHECK_LT
205   Ветка CHECK_LE
206   Ветка CHECK_GT
207   Ветка CHECK_GE
208     Объявляет — char const* arg1_descr = va_arg( args, char const* );
209     Объявляет — lazy_ostream const* arg1_val = va_arg( args, lazy_ostream const* );
210     Объявляет — char const* arg2_descr = va_arg( args, char const* );
211     Объявляет — lazy_ostream const* arg2_val = va_arg( args, lazy_ostream const* );
213     Операция — os << prefix << arg1_descr << check_str[ct-CHECK_EQUAL] << arg2_descr << suffix
215     Если ( tl != PASS )
216       Операция — os << " [" << *arg1_val << rever_str[ct-CHECK_EQUAL] << *arg2_val << "]"
218     Если ( !pr.has_empty_message() )
219       Операция — os << ". " << pr.message()
220     Выходит из ближайшего цикла или switch — break;
223   Ветка CHECK_CLOSE
224   Ветка CHECK_CLOSE_FRACTION
225     Объявляет — char const* arg1_descr = va_arg( args, char const* );
226     Объявляет — lazy_ostream const* arg1_val = va_arg( args, lazy_ostream const* );
227     Объявляет — char const* arg2_descr = va_arg( args, char const* );
228     Объявляет — lazy_ostream const* arg2_val = va_arg( args, lazy_ostream const* );
229     Фрагмент с неоднозначным синтаксисом — va_arg( args, char const* )
229     Операция — ;
230     Объявляет — lazy_ostream const* toler_val = va_arg( args, lazy_ostream const* );
232     Операция — os << "difference{" << pr.message() << "} between " << arg1_descr << "{" << *arg1_val << "} and " << arg2_descr << "{" << *arg2_val << ( tl == PASS ? "} doesn't exceed " : "} exceeds " ) << *toler_val
237     Если ( ct == CHECK_CLOSE )
238       Операция — os << "%"
239     Выходит из ближайшего цикла или switch — break;
241   Ветка CHECK_SMALL
242     Объявляет — char const* arg1_descr = va_arg( args, char const* );
243     Объявляет — lazy_ostream const* arg1_val = va_arg( args, lazy_ostream const* );
244     Фрагмент с неоднозначным синтаксисом — va_arg( args, char const* )
244     Операция — ;
245     Объявляет — lazy_ostream const* toler_val = va_arg( args, lazy_ostream const* );
247     Операция — os << "absolute value of " << arg1_descr << "{" << *arg1_val << "}" << ( tl == PASS ? " doesn't exceed " : " exceeds " ) << *toler_val
251     Если ( !pr.has_empty_message() )
252       Операция — os << ". " << pr.message()
253     Выходит из ближайшего цикла или switch — break;
256   Ветка CHECK_PRED_WITH_ARGS
257     Объявляет — std::vector< std::pair<char const*, lazy_ostream const*> > args_copy;
258     Вызывает args_copy.reserve( num_args )
259     Цикл — for( std::size_t i = 0; i < num_args; ++i )
260       Объявляет — char const* desc = va_arg( args, char const* );
261       Объявляет — lazy_ostream const* value = va_arg( args, lazy_ostream const* );
262       Вызывает args_copy.push_back( std::make_pair( desc, value ) )
265     Операция — os << prefix << assertion_descr
268     Операция — os << "( "
269     Цикл — for( std::size_t i = 0; i < num_args; ++i )
270       Операция — os << args_copy[i].first
272       Если ( i != num_args-1 )
273         Операция — os << ", "
275     Операция — os << " )" << suffix
277     Если ( tl != PASS )
278       Операция — os << " for ( "
279       Цикл — for( std::size_t i = 0; i < num_args; ++i )
280         Операция — os << *args_copy[i].second
282         Если ( i != num_args-1 )
283           Операция — os << ", "
285       Операция — os << " )"
288     Если ( !pr.has_empty_message() )
289       Операция — os << ". " << pr.message()
290     Выходит из ближайшего цикла или switch — break;
293   Ветка CHECK_EQUAL_COLL
294     Объявляет — char const* left_begin_descr = va_arg( args, char const* );
295     Объявляет — char const* left_end_descr = va_arg( args, char const* );
296     Объявляет — char const* right_begin_descr = va_arg( args, char const* );
297     Объявляет — char const* right_end_descr = va_arg( args, char const* );
299     Операция — os << prefix << "{ " << left_begin_descr << ", " << left_end_descr << " } == { " << right_begin_descr << ", " << right_end_descr << " }" << suffix
303     Если ( !pr.has_empty_message() )
304       Операция — os << ". " << pr.message()
305     Выходит из ближайшего цикла или switch — break;
308   Ветка CHECK_BITWISE_EQUAL
309     Объявляет — char const* left_descr = va_arg( args, char const* );
310     Объявляет — char const* right_descr = va_arg( args, char const* );
312     Операция — os << prefix << left_descr << " =.= " << right_descr << suffix
314     Если ( !pr.has_empty_message() )
315       Операция — os << ". " << pr.message()
316     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755563"></a>

## boost::test_tools::tt_detail::report_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 329 · function

```
bool boost::test_tools::tt_detail::report_assertion(assertion_result const & ar,lazy_ostream const & assertion_descr,const_string file_name,std::size_t line_num,tool_level tl,check_type ct,std::size_t num_args,...)
```

AST · строки 329–417

```
337 Объявляет — using namespace unit_test;
339 Если ( !framework::test_in_progress() )
348   Вызывает framework::test_aborted()
349   Возвращает false
353 Если ( !!ar )
354   Записывает в tl значение PASS
356 Объявляет — log_level ll;
357 Объявляет — char const* prefix;
358 Объявляет — char const* suffix;
360 Выбор ветви — switch( tl )
361   Ветка PASS
362     Записывает в ll значение log_successful_tests
363     Записывает в prefix значение "check "
364     Записывает в suffix значение " has passed"
365     Выходит из ближайшего цикла или switch — break;
366   Ветка WARN
367     Записывает в ll значение log_warnings
368     Записывает в prefix значение "condition "
369     Записывает в suffix значение " is not satisfied"
370     Выходит из ближайшего цикла или switch — break;
371   Ветка CHECK
372     Записывает в ll значение log_all_errors
373     Записывает в prefix значение "check "
374     Записывает в suffix значение " has failed"
375     Выходит из ближайшего цикла или switch — break;
376   Ветка REQUIRE
377     Записывает в ll значение log_fatal_errors
378     Записывает в prefix значение "critical check "
379     Записывает в suffix значение " has failed"
380     Выходит из ближайшего цикла или switch — break;
381   Ветка default
382     Возвращает true
385 Операция — unit_test_log << unit_test::log::begin( file_name, line_num ) << ll
386 Объявляет — va_list args;
387 Вызывает va_start( args, num_args )
389 Вызывает format_report( unit_test_log, ar, assertion_descr, tl, ct, num_args, args, prefix, suffix )
391 Вызывает va_end( args )
392 Операция — unit_test_log << unit_test::log::end()
394 Выбор ветви — switch( tl )
395   Ветка PASS
396     Вызывает framework::assertion_result( AR_PASSED )
397     Возвращает true
399   Ветка WARN
400     Вызывает framework::assertion_result( AR_TRIGGERED )
401     Возвращает false
403   Ветка CHECK
404     Вызывает framework::assertion_result( AR_FAILED )
405     Возвращает false
407   Ветка REQUIRE
408     Вызывает framework::assertion_result( AR_FAILED )
409     Вызывает framework::test_unit_aborted( framework::current_test_unit() )
410     Вызывает BOOST_TEST_I_THROW( execution_aborted() )
413     Вызывает BOOST_TEST_UNREACHABLE_RETURN(false)
416 Возвращает true
```

<a id="sym-1755564"></a>

## boost::test_tools::tt_detail::format_assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 426 · function

```
assertion_result boost::test_tools::tt_detail::format_assertion_result(const_string expr_val,const_string details)
```

AST · строки 426–448

```
428 Объявляет — assertion_result res(false);
430 Объявляет — bool starts_new_line = first_char( expr_val ) == '\n';
432 Если ( !starts_new_line && !expr_val.is_empty() )
433   Операция — res.message().stream() << " [" << expr_val << "]"
435 Если ( !details.is_empty() )
436   Если ( first_char(details) != '[' )
437     Операция — res.message().stream() << ": "
438   Иначе
439     Операция — res.message().stream() << " "
441   Операция — res.message().stream() << details
444 Если ( starts_new_line )
445   Операция — res.message().stream() << "." << expr_val
447 Возвращает res
```

<a id="sym-1755565"></a>

## boost::test_tools::tt_detail::prod_report_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 453 · function

```
BOOST_TEST_DECL std::string boost::test_tools::tt_detail::prod_report_format(assertion_result const & ar,unit_test::lazy_ostream const & assertion_descr,check_type ct,std::size_t num_args,...)
```

AST · строки 453–465

```
455 Объявляет — std::ostringstream msg_buff;
457 Объявляет — va_list args;
458 Вызывает va_start( args, num_args )
460 Вызывает format_report( msg_buff, ar, assertion_descr, CHECK, ct, num_args, args, "assertion ", " failed" )
462 Вызывает va_end( args )
464 Возвращает msg_buff.str()
```

<a id="sym-1755566"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 470 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(char const * left,char const * right)
```

AST · строки 470–473

```
472 Возвращает (left && right) ? std::strcmp( left, right ) == 0 : (left == right)
```

<a id="sym-1755567"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 480 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(wchar_t const * left,wchar_t const * right)
```

AST · строки 480–483

```
482 Возвращает (left && right) ? std::wcscmp( left, right ) == 0 : (left == right)
```

<a id="sym-1755568"></a>

## boost::test_tools::tt_detail::is_defined_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 490 · function

```
bool boost::test_tools::tt_detail::is_defined_impl(const_string symbol_name,const_string symbol_value)
```

AST · строки 490–494

```
492 Вызывает symbol_value.trim_left( 2 )
493 Возвращает symbol_name != symbol_value
```

<a id="sym-1755569"></a>

## boost::test_tools::tt_detail::context_frame::context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 502 · function

```
boost::test_tools::tt_detail::context_frame::context_frame(::boost::unit_test::lazy_ostream const & context_descr)
```

AST · строки 502–505

```
503 Инициализирует — : m_frame_id( unit_test::framework::add_context( context_descr, true ) )
504 Пустое тело функции.
```

<a id="sym-1755570"></a>

## boost::test_tools::tt_detail::context_frame::~context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 509 · function

```
boost::test_tools::tt_detail::context_frame::~context_frame()
```

Передаёт управление unit_test::framework::clear_context с аргументами  m_frame_id . Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает unit_test::framework::clear_context( m_frame_id )
```

<a id="sym-1755571"></a>

## boost::test_tools::tt_detail::context_frame::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 516 · function

```
boost::test_tools::tt_detail::context_frame::operator bool()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 516–519

```
518 Возвращает true
```

<a id="sym-1755572"></a>

## boost::test_tools::output_test_stream::Impl::get_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 536 · function

```
char boost::test_tools::output_test_stream::Impl::get_char()
```

AST · строки 536–544

```
538 Объявляет — char res = 0;
539 Тело цикла — do
540   Вызывает m_pattern.get( res )
539 Условие продолжения — ( m_text_or_binary && res == '\r' && !m_pattern.fail() && !m_pattern.eof() )
543 Возвращает res
```

<a id="sym-1755573"></a>

## boost::test_tools::output_test_stream::Impl::check_and_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 546 · function

```
void boost::test_tools::output_test_stream::Impl::check_and_fill(assertion_result & res)
```

AST · строки 546–550

```
548 Если ( !res.p_predicate_value )
549   Операция — res.message() << "Output content: \"" << m_synced_string << '\"'
```

<a id="sym-1755574"></a>

## boost::test_tools::output_test_stream::output_test_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 555 · function

```
boost::test_tools::output_test_stream::output_test_stream(const_string pattern_file_name,bool match_or_save,bool text_or_binary)
```

AST · строки 555–571

```
556 Инициализирует — : m_pimpl( new Impl )
558 Если ( !pattern_file_name.is_empty() )
559   Объявляет — std::ios::openmode m = match_or_save ? std::ios::in : std::ios::out;
560   Если ( !text_or_binary )
561     Обновляет m операцией |= с std::ios::binary
563   Вызывает m_pimpl->m_pattern.open( pattern_file_name.begin(), m )
565   Если ( !m_pimpl->m_pattern.is_open() )
566     Вызывает BOOST_TEST_FRAMEWORK_MESSAGE( "Can't open pattern file " << pattern_file_name << " for " << (match_or_save ? "reading" : "writing") )
569 Записывает в m_pimpl->m_match_or_save значение match_or_save
570 Записывает в m_pimpl->m_text_or_binary значение text_or_binary
```

<a id="sym-1755575"></a>

## boost::test_tools::output_test_stream::~output_test_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 575 · function

```
boost::test_tools::output_test_stream::~output_test_stream()
```

AST · строки 575–578

```
577 Операция — delete m_pimpl
```

<a id="sym-1755576"></a>

## boost::test_tools::output_test_stream::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 583 · function

```
assertion_result boost::test_tools::output_test_stream::is_empty(bool flush_stream)
```

AST · строки 583–595

```
585 Вызывает sync()
587 Объявляет — assertion_result res( m_pimpl->m_synced_string.empty() );
589 Вызывает m_pimpl->check_and_fill( res )
591 Если ( flush_stream )
592   Вызывает flush()
594 Возвращает res
```

<a id="sym-1755577"></a>

## boost::test_tools::output_test_stream::check_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 600 · function

```
assertion_result boost::test_tools::output_test_stream::check_length(std::size_t length_,bool flush_stream)
```

AST · строки 600–612

```
602 Вызывает sync()
604 Объявляет — assertion_result res( m_pimpl->m_synced_string.length() == length_ );
606 Вызывает m_pimpl->check_and_fill( res )
608 Если ( flush_stream )
609   Вызывает flush()
611 Возвращает res
```

<a id="sym-1755578"></a>

## boost::test_tools::output_test_stream::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 617 · function

```
assertion_result boost::test_tools::output_test_stream::is_equal(const_string arg,bool flush_stream)
```

AST · строки 617–629

```
619 Вызывает sync()
621 Объявляет — assertion_result res( const_string( m_pimpl->m_synced_string ) == arg );
623 Вызывает m_pimpl->check_and_fill( res )
625 Если ( flush_stream )
626   Вызывает flush()
628 Возвращает res
```

<a id="sym-1755579"></a>

## boost::test_tools::pretty_print_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 633 · function

```
std::string boost::test_tools::pretty_print_log(std::string str)
```

AST · строки 633–642

```
635 Объявляет — static const std::string to_replace[] = { "\r", "\n" };
636 Объявляет — static const std::string replacement[] = { "\\r", "\\n" };
638 Возвращает unit_test::utils::replace_all_occurrences_of( str, to_replace, to_replace + sizeof(to_replace)/sizeof(to_replace[0]), replacement, replacement + sizeof(replacement)/sizeof(replacement[0]))
```

<a id="sym-1755580"></a>

## boost::test_tools::output_test_stream::match_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 645 · function

```
assertion_result boost::test_tools::output_test_stream::match_pattern(bool flush_stream)
```

AST · строки 645–811

```
647 Объявляет — const std::string::size_type n_chars_presuffix = 10;
648 Вызывает sync()
650 Объявляет — assertion_result result( true );
652 Объявляет — const std::string stream_string_repr = get_stream_string_representation();
654 Если ( !m_pimpl->m_pattern.is_open() )
655   Записывает в result значение false
656   Операция — result.message() << "Pattern file can't be opened!"
658 Иначе
659   Если ( m_pimpl->m_match_or_save )
661     Объявляет — int offset = 0;
662     Объявляет — std::vector<char> last_elements;
663     Цикл — for ( std::string::size_type i = 0; static_cast<int>(i + offset) < static_cast<int>(stream_string_repr.length()); ++i )
665       Объявляет — char c = m_pimpl->get_char();
667       Если ( last_elements.size() <= n_chars_presuffix )
668         Вызывает last_elements.push_back( c )
670       Иначе
671         Записывает в last_elements[ i % last_elements.size() ] значение c
674       Объявляет — bool is_same = !m_pimpl->m_pattern.fail() && !m_pimpl->m_pattern.eof() && (stream_string_repr[i+offset] == c);
678       Если ( !is_same )
680         Записывает в result значение false
682         Объявляет — std::string::size_type prefix_size = (std::min)( i + offset, n_chars_presuffix );
684         Объявляет — std::string::size_type suffix_size = (std::min)( stream_string_repr.length() - i - offset, n_chars_presuffix );
688         Объявляет — std::string substr = stream_string_repr.substr(0, i+offset);
689         Объявляет — std::size_t line = std::count(substr.begin(), substr.end(), '\n');
690         Объявляет — std::size_t column = i + offset - substr.rfind('\n');
692         Операция — result.message() << "Mismatch at position " << i << " (line " << line << ", column " << column << "): '" << pretty_print_log(std::string(1, stream_string_repr[i+offset])) << "' != '" << pretty_print_log(std::string(1, c)) << "' :\n"
700         Объявляет — std::string sub_str_prefix(pretty_print_log(stream_string_repr.substr( i + offset - prefix_size, prefix_size )));
703         Объявляет — std::string sub_str_suffix(stream_string_repr.substr( i + offset, suffix_size));
704         Операция — result.message() << "... " << sub_str_prefix + pretty_print_log(sub_str_suffix) << " ..." << '\n'
706         Операция — result.message() << "... "
707         Цикл — for( std::size_t j = 0; j < last_elements.size() ; j++ )
708           Операция — result.message() << pretty_print_log(std::string(1, last_elements[(i + j + 1) % last_elements.size()]))
710         Объявляет — std::vector<char> last_elements_ordered;
711         Вызывает last_elements_ordered.push_back(c)
712         Цикл — for( std::string::size_type counter = 0; counter < suffix_size - 1 ; counter++ )
713           Объявляет — char c2 = m_pimpl->get_char();
715           Если ( m_pimpl->m_pattern.fail() || m_pimpl->m_pattern.eof() )
716             Выходит из ближайшего цикла или switch — break;
718           Операция — result.message() << pretty_print_log(std::string(1, c2))
720           Вызывает last_elements_ordered.push_back(c2)
725         Объявляет — std::size_t max_nb_char_in_common = 0;
726         Объявляет — std::size_t best_pattern_start_index = 0;
727         Объявляет — std::size_t best_stream_start_index = 0;
728         Цикл — for( std::size_t pattern_start_index = best_pattern_start_index; pattern_start_index < last_elements_ordered.size(); pattern_start_index++ )
731           Цикл — for( std::size_t stream_start_index = best_stream_start_index; stream_start_index < sub_str_suffix.size(); stream_start_index++ )
735             Объявляет — std::size_t max_size = (std::min)( last_elements_ordered.size() - pattern_start_index, sub_str_suffix.size() - stream_start_index );
736             Если ( max_nb_char_in_common > max_size )
737               Выходит из ближайшего цикла или switch — break;
739             Объявляет — std::size_t nb_char_in_common = 0;
740             Цикл — for( std::size_t k = 0; k < max_size; k++)
741               Если ( last_elements_ordered[pattern_start_index + k] == sub_str_suffix[stream_start_index + k] )
742                 Операция — nb_char_in_common ++
743               Иначе
744                 Выходит из ближайшего цикла или switch — break;
747             Если ( nb_char_in_common > max_nb_char_in_common )
748               Записывает в max_nb_char_in_common значение nb_char_in_common
749               Записывает в best_pattern_start_index значение pattern_start_index
750               Записывает в best_stream_start_index значение stream_start_index
756         Операция — result.message() << " ...\n... "
757         Цикл — for( std::string::size_type j = 0; j < sub_str_prefix.size(); j++)
758           Операция — result.message() << ' '
761         Операция — result.message() << '~'
763         Цикл — for( std::size_t k = 1; k < (std::max)(best_pattern_start_index, best_stream_start_index); k++ )
764           Объявляет — std::string s1(pretty_print_log(std::string(1, last_elements_ordered[(std::min)(k, best_pattern_start_index)])));
765           Объявляет — std::string s2(pretty_print_log(std::string(1, sub_str_suffix[(std::min)(k, best_stream_start_index)])));
766           Цикл — for( int h = static_cast<int>((std::max)(s1.size(), s2.size())); h > 0; h--)
767             Операция — result.message() << "~"
770         Если ( m_pimpl->m_pattern.eof() )
771           Операция — result.message() << "    (reference string shorter than current stream)"
774         Операция — result.message() << "\n"
777         Если ( m_pimpl->m_pattern.eof() )
778           Выходит из ближайшего цикла или switch — break;
782         Цикл — for(std::string::size_type counter = 0; counter < last_elements_ordered.size() - 1 ; counter++)
783           Записывает в last_elements[ (i + 1 + counter) % last_elements.size() ] значение last_elements_ordered[counter + 1]
785         Обновляет i операцией += с last_elements_ordered.size()-1
786         Обновляет offset операцией += с best_stream_start_index - best_pattern_start_index
800   Иначе
801     Вызывает m_pimpl->m_pattern.write( stream_string_repr.c_str(), static_cast<std::streamsize>( stream_string_repr.length() ) )
803     Вызывает m_pimpl->m_pattern.flush()
807 Если ( flush_stream )
808   Вызывает flush()
810 Возвращает result
```

<a id="sym-1755581"></a>

## boost::test_tools::output_test_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 816 · function

```
void boost::test_tools::output_test_stream::flush()
```

AST · строки 816–825

```
818 Вызывает m_pimpl->m_synced_string.erase()
820 Ветка препроцессора — #ifndef BOOST_NO_STRINGSTREAM
821   Вызывает str( std::string() )
822   Ветка препроцессора — #else
823     Вызывает seekp( 0, std::ios::beg )
```

<a id="sym-1755582"></a>

## boost::test_tools::output_test_stream::get_stream_string_representation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 829 · function

```
std::string boost::test_tools::output_test_stream::get_stream_string_representation() const
```

AST · строки 829–831

```
830 Возвращает m_pimpl->m_synced_string
```

<a id="sym-1755583"></a>

## boost::test_tools::output_test_stream::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 836 · function

```
std::size_t boost::test_tools::output_test_stream::length()
```

AST · строки 836–841

```
838 Вызывает sync()
840 Возвращает m_pimpl->m_synced_string.length()
```

<a id="sym-1755584"></a>

## boost::test_tools::output_test_stream::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tools.ipp, строка 846 · function

```
void boost::test_tools::output_test_stream::sync()
```

AST · строки 846–854

```
848 Ветка препроцессора — #ifdef BOOST_NO_STRINGSTREAM
849   Вызывает m_pimpl->m_synced_string.assign( str(), pcount() )
850   Вызывает freeze( false )
851   Ветка препроцессора — #else
852     Записывает в m_pimpl->m_synced_string значение str()
```

<a id="sym-1755585"></a>

## boost::unit_test::test_unit::test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 49 · function

```
boost::unit_test::test_unit::test_unit(const_string name,const_string file_name,std::size_t line_num,test_unit_type t)
```

AST · строки 49–63

```
50 Инициализирует — : p_type( t ) , p_type_name( t == TUT_CASE ? "case" : "suite" ) , p_file_name( file_name ) , p_line_num( line_num ) , p_id( INV_TEST_UNIT_ID ) , p_parent_id( INV_TEST_UNIT_ID ) , p_name( std::string( name.begin(), name.size() ) ) , p_timeout( 0 ) , p_expected_failures( 0 ) , p_default_status( RS_INHERIT ) , p_run_status( RS_INVALID ) , p_sibling_rank(0)
62 Пустое тело функции.
```

<a id="sym-1755586"></a>

## boost::unit_test::test_unit::test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 67 · function

```
boost::unit_test::test_unit::test_unit(const_string module_name)
```

AST · строки 67–80

```
68 Инициализирует — : p_type( TUT_SUITE ) , p_type_name( "module" ) , p_line_num( 0 ) , p_id( INV_TEST_UNIT_ID ) , p_parent_id( INV_TEST_UNIT_ID ) , p_name( std::string( module_name.begin(), module_name.size() ) ) , p_timeout( 0 ) , p_expected_failures( 0 ) , p_default_status( RS_INHERIT ) , p_run_status( RS_INVALID ) , p_sibling_rank(0)
79 Пустое тело функции.
```

<a id="sym-1755587"></a>

## boost::unit_test::test_unit::~test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 84 · function

```
boost::unit_test::test_unit::~test_unit()
```

Передаёт управление framework::deregister_test_unit с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает framework::deregister_test_unit( this )
```

<a id="sym-1755588"></a>

## boost::unit_test::test_unit::depends_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 92 · function

```
void boost::unit_test::test_unit::depends_on(test_unit * tu)
```

AST · строки 92–98

```
94 Вызывает BOOST_TEST_SETUP_ASSERT( p_id != framework::master_test_suite().p_id, "Can't add dependency to the master test suite" )
97 Вызывает p_dependencies.value.push_back( tu->p_id )
```

<a id="sym-1755589"></a>

## boost::unit_test::test_unit::add_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 103 · function

```
void boost::unit_test::test_unit::add_precondition(precondition_t const & pc)
```

Передаёт управление p_preconditions.value.push_back с аргументами  pc . Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает p_preconditions.value.push_back( pc )
```

<a id="sym-1755590"></a>

## boost::unit_test::test_unit::check_preconditions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 111 · function

```
test_tools::assertion_result boost::unit_test::test_unit::check_preconditions() const
```

AST с фрагментами · строки 111–148

```
113 Вызывает BOOST_TEST_FOREACH( test_unit_id, dep_id, p_dependencies.get() )
114 Объявляет — test_unit const& dep = framework::get( dep_id, TUT_ANY );
116 Если ( !dep.is_enabled() )
117   Объявляет — test_tools::assertion_result res(false);
118   Операция — res.message() << "dependency test " << dep.p_type_name << " \"" << dep.full_name() << "\" is disabled"
119   Возвращает res
122 Объявляет — test_results const& test_rslt = unit_test::results_collector.results( dep_id );
123 Если ( !test_rslt.passed() )
124   Объявляет — test_tools::assertion_result res(false);
125   Операция — res.message() << "dependency test " << dep.p_type_name << " \"" << dep.full_name() << (test_rslt.skipped() ? "\" was skipped":"\" has failed")
126   Возвращает res
129 Если ( test_rslt.p_test_cases_skipped > 0 )
130   Объявляет — test_tools::assertion_result res(false);
131   Операция — res.message() << "dependency test " << dep.p_type_name << " \"" << dep.full_name() << "\" has skipped test cases"
132   Возвращает res
136 Вызывает BOOST_TEST_FOREACH( precondition_t, precondition, p_preconditions.get() )
137 Объявляет — test_tools::assertion_result res = precondition( p_id );
138 Если ( !res )
139   Объявляет — test_tools::assertion_result res_out(false);
140   Операция — res_out.message() << "precondition failed"
141   Если ( !res.has_empty_message() )
142     Операция — res_out.message() << ": " << res.message()
143   Возвращает res_out
147 Возвращает true
```

<a id="sym-1755591"></a>

## boost::unit_test::test_unit::increase_exp_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 153 · function

```
void boost::unit_test::test_unit::increase_exp_fail(counter_t num)
```

AST · строки 153–159

```
155 Обновляет p_expected_failures.value операцией += с num
157 Если ( p_parent_id != INV_TEST_UNIT_ID )
158   Вызывает framework::get<test_suite>( p_parent_id ).increase_exp_fail( num )
```

<a id="sym-1755592"></a>

## boost::unit_test::test_unit::full_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 164 · function

```
std::string boost::unit_test::test_unit::full_name() const
```

AST · строки 164–175

```
166 Если ( p_parent_id == INV_TEST_UNIT_ID || p_parent_id == framework::master_test_suite().p_id )
167   Возвращает p_name
169 Объявляет — std::string res = framework::get<test_suite>( p_parent_id ).full_name();
170 Вызывает res.append("/")
172 Вызывает res.append( p_name )
174 Возвращает res
```

<a id="sym-1755593"></a>

## boost::unit_test::test_unit::add_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 180 · function

```
void boost::unit_test::test_unit::add_label(const_string l)
```

AST · строки 180–183

```
182 Вызывает p_labels.value.push_back( std::string() + l )
```

<a id="sym-1755594"></a>

## boost::unit_test::test_unit::has_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 188 · function

```
bool boost::unit_test::test_unit::has_label(const_string l) const
```

AST · строки 188–191

```
190 Возвращает std::find( p_labels->begin(), p_labels->end(), l ) != p_labels->end()
```

<a id="sym-1755595"></a>

## boost::unit_test::test_case::test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 199 · function

```
boost::unit_test::test_case::test_case(const_string name,boost::function<void ()> const & test_func)
```

AST · строки 199–204

```
200 Инициализирует — : test_unit( name, "", 0, static_cast<test_unit_type>(type) ) , p_test_func( test_func )
203 Вызывает framework::register_test_unit( this )
```

<a id="sym-1755596"></a>

## boost::unit_test::test_case::test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 208 · function

```
boost::unit_test::test_case::test_case(const_string name,const_string file_name,std::size_t line_num,boost::function<void ()> const & test_func)
```

AST · строки 208–213

```
209 Инициализирует — : test_unit( name, file_name, line_num, static_cast<test_unit_type>(type) ) , p_test_func( test_func )
212 Вызывает framework::register_test_unit( this )
```

<a id="sym-1755597"></a>

## boost::unit_test::test_suite::test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 223 · function

```
boost::unit_test::test_suite::test_suite(const_string name,const_string file_name,std::size_t line_num)
```

AST · строки 223–227

```
224 Инициализирует — : test_unit( ut_detail::normalize_test_case_name( name ), file_name, line_num, static_cast<test_unit_type>(type) )
226 Вызывает framework::register_test_unit( this )
```

<a id="sym-1755598"></a>

## boost::unit_test::test_suite::test_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 231 · function

```
boost::unit_test::test_suite::test_suite(const_string module_name)
```

AST · строки 231–235

```
232 Инициализирует — : test_unit( module_name )
234 Вызывает framework::register_test_unit( this )
```

<a id="sym-1755599"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 240 · function

```
void boost::unit_test::test_suite::add(test_unit * tu,counter_t expected_failures,unsigned timeout)
```

AST · строки 240–252

```
242 Записывает в tu->p_timeout.value значение timeout
244 Вызывает m_children.push_back( tu->p_id )
245 Записывает в tu->p_parent_id.value значение p_id
247 Если ( tu->p_expected_failures != 0 )
248   Вызывает increase_exp_fail( tu->p_expected_failures )
250 Если ( expected_failures )
251   Вызывает tu->increase_exp_fail( expected_failures )
```

<a id="sym-1755600"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 257 · function

```
void boost::unit_test::test_suite::add(test_unit_generator const & gen,unsigned timeout)
```

AST · строки 257–262

```
259 Объявляет — test_unit* tu;
260 Цикл с условием — while((tu = gen.next()) != 0)
261   Вызывает add( tu, 0, timeout )
```

<a id="sym-1755601"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 267 · function

```
void boost::unit_test::test_suite::add(test_unit_generator const & gen,decorator::collector_t & decorators)
```

AST · строки 267–275

```
269 Объявляет — test_unit* tu;
270 Цикл с условием — while((tu = gen.next()) != 0)
271   Вызывает decorators.store_in( *tu )
272   Вызывает add( tu, 0 )
274 Вызывает decorators.reset()
```

<a id="sym-1755602"></a>

## boost::unit_test::test_suite::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 280 · function

```
void boost::unit_test::test_suite::add(boost::shared_ptr<test_unit_generator> gen_ptr,decorator::collector_t & decorators)
```

AST · строки 280–285

```
282 Объявляет — std::pair<boost::shared_ptr<test_unit_generator>, std::vector<decorator::base_ptr> > tmp_p(gen_ptr, decorators.get_lazy_decorators() );
283 Вызывает m_generators.push_back(tmp_p)
284 Вызывает decorators.reset()
```

<a id="sym-1755603"></a>

## boost::unit_test::test_suite::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 290 · function

```
void boost::unit_test::test_suite::generate()
```

AST · строки 290–315

```
292 Операция — typedef std::pair<boost::shared_ptr<test_unit_generator>, std::vector<decorator::base_ptr> > element_t;
294 Цикл — for(std::vector<element_t>::iterator it(m_generators.begin()), ite(m_generators.end()); it < ite; ++it)
298   Объявляет — test_unit* tu;
299   Цикл с условием — while((tu = it->first->next()) != 0)
300     Вызывает tu->p_decorators.value.insert( tu->p_decorators.value.end(), it->second.begin(), it->second.end() )
302     Вызывает add( tu, 0 )
306 Вызывает m_generators.clear()
308 Ветка препроцессора — #if 0
309   Объявляет — test_unit* tu;
310   Цикл с условием — while((tu = gen.next()) != 0)
311     Вызывает decorators.store_in( *tu )
312     Вызывает add( tu, 0 )
```

<a id="sym-1755604"></a>

## boost::unit_test::test_suite::check_for_duplicate_test_cases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 320 · function

```
void boost::unit_test::test_suite::check_for_duplicate_test_cases()
```

AST · строки 320–337

```
322 Объявляет — std::set<std::string> names;
323 Цикл — for( test_unit_id_list::const_iterator it(m_children.begin()), ite(m_children.end()); it < ite; ++it)
326   Объявляет — std::string name = framework::get(*it, TUT_ANY).p_name;
327   Объявляет — std::pair<std::set<std::string>::iterator, bool> ret = names.insert(name);
328   Вызывает BOOST_TEST_SETUP_ASSERT(ret.second, "test unit with name '" + name + std::string("' registered multiple times in the test suite '") + this->p_name.value + "'")
336 Завершает вызов без значения
```

<a id="sym-1755605"></a>

## boost::unit_test::test_suite::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 342 · function

```
void boost::unit_test::test_suite::remove(test_unit_id id)
```

AST · строки 342–348

```
344 Объявляет — test_unit_id_list::iterator it = std::find( m_children.begin(), m_children.end(), id );
346 Если ( it != m_children.end() )
347   Вызывает m_children.erase( it )
```

<a id="sym-1755606"></a>

## boost::unit_test::test_suite::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 353 · function

```
test_unit_id boost::unit_test::test_suite::get(const_string tu_name) const
```

AST · строки 353–361

```
355 Вложенное определение — BOOST_TEST_FOREACH( test_unit_id, id, m_children ) {
360 Возвращает INV_TEST_UNIT_ID
```

<a id="sym-1755607"></a>

## boost::unit_test::master_test_suite_t::master_test_suite_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 369 · function

```
boost::unit_test::master_test_suite_t::master_test_suite_t()
```

AST · строки 369–375

```
370 Инициализирует — : test_suite( "Master Test Suite" ) , argc( 0 ) , argv( 0 )
374 Записывает в p_default_status.value значение RS_ENABLED
```

<a id="sym-1755608"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 382 · function

```
void boost::unit_test::traverse_test_tree(test_case const & tc,test_tree_visitor & V,bool ignore_status)
```

AST · строки 382–386

```
384 Если ( tc.is_enabled() || ignore_status )
385   Вызывает V.visit( tc )
```

<a id="sym-1755609"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 391 · function

```
void boost::unit_test::traverse_test_tree(test_suite const & suite,test_tree_visitor & V,bool ignore_status)
```

AST · строки 391–414

```
394 Если ( !ignore_status && !suite.is_enabled() )
395   Завершает вызов без значения
398 Если ( !V.test_suite_start( suite ) )
399   Завершает вызов без значения
402 Объявляет — std::size_t total_children = suite.m_children.size();
403 Цикл — for( std::size_t i=0; i < total_children; )
405   Вызывает traverse_test_tree( suite.m_children[i], V, ignore_status )
406   Если ( total_children > suite.m_children.size() )
407     Записывает в total_children значение suite.m_children.size()
408   Иначе
409     Операция — ++i
413 Вызывает V.test_suite_finish( suite )
```

<a id="sym-1755610"></a>

## boost::unit_test::traverse_test_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 419 · function

```
void boost::unit_test::traverse_test_tree(test_unit_id id,test_tree_visitor & V,bool ignore_status)
```

AST · строки 419–425

```
421 Если ( ut_detail::test_id_2_unit_type( id ) == TUT_CASE )
422   Вызывает traverse_test_tree( framework::get<test_case>( id ), V, ignore_status )
423 Иначе
424   Вызывает traverse_test_tree( framework::get<test_suite>( id ), V, ignore_status )
```

<a id="sym-1755611"></a>

## boost::unit_test::ut_detail::normalize_test_case_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 436 · function

```
std::string boost::unit_test::ut_detail::normalize_test_case_name(const_string name)
```

AST · строки 436–463

```
438 Объявляет — std::string norm_name( name.begin(), name.end() );
440 Если ( name[0] == '&' )
441   Записывает в norm_name значение norm_name.substr( 1 )
444 Объявляет — std::size_t first_not_space = norm_name.find_first_not_of(' ');
445 Если ( first_not_space )
446   Вызывает norm_name.erase(0, first_not_space)
449 Объявляет — std::size_t last_not_space = norm_name.find_last_not_of(' ');
450 Если ( last_not_space !=std::string::npos )
451   Вызывает norm_name.erase(last_not_space + 1)
455 Объявляет — static const char to_replace[] = { ':', '*', '@', '+', '!', '/', ',' };
456 Цикл — for(std::size_t index = 0; index < sizeof(to_replace)/sizeof(to_replace[0]); index++)
459   Вызывает std::replace(norm_name.begin(), norm_name.end(), to_replace[index], '_')
462 Возвращает norm_name
```

<a id="sym-1755612"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 471 · function

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(test_case * tc,decorator::collector_t & decorators,counter_t exp_fail)
```

AST · строки 471–477

```
473 Вызывает framework::current_auto_test_suite().add( tc, exp_fail )
475 Вызывает decorators.store_in( *tc )
476 Вызывает decorators.reset()
```

<a id="sym-1755613"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 481 · function

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(const_string ts_name,const_string ts_file,std::size_t ts_line,decorator::collector_t & decorators)
```

AST · строки 481–500

```
483 Объявляет — test_unit_id id = framework::current_auto_test_suite().get( ts_name );
485 Объявляет — test_suite* ts;
487 Если ( id != INV_TEST_UNIT_ID )
488   Записывает в ts значение &framework::get<test_suite>( id )
489   Вызывает BOOST_ASSERT( ts->p_parent_id == framework::current_auto_test_suite().p_id )
491 Иначе
492   Записывает в ts значение new test_suite( ts_name, ts_file, ts_line )
493   Вызывает framework::current_auto_test_suite().add( ts )
496 Вызывает decorators.store_in( *ts )
497 Вызывает decorators.reset()
499 Вызывает framework::current_auto_test_suite( ts )
```

<a id="sym-1755614"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 504 · function

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(test_unit_generator const & tc_generator,decorator::collector_t & decorators)
```

AST · строки 504–507

```
506 Вызывает framework::current_auto_test_suite().add( tc_generator, decorators )
```

<a id="sym-1755615"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 511 · function

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(boost::shared_ptr<test_unit_generator> tc_generator,decorator::collector_t & decorators)
```

AST · строки 511–514

```
513 Вызывает framework::current_auto_test_suite().add( tc_generator, decorators )
```

<a id="sym-1755616"></a>

## boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 519 · function

```
boost::unit_test::ut_detail::auto_test_unit_registrar::auto_test_unit_registrar(int)
```

Передаёт управление framework::current_auto_test_suite с аргументами  0, false . Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает framework::current_auto_test_suite( 0, false )
```

<a id="sym-1755617"></a>

## boost::unit_test::global_fixture::global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 532 · function

```
boost::unit_test::global_fixture::global_fixture()
```

AST · строки 532–536

```
532 Инициализирует — : registered(false)
534 Вызывает framework::register_global_fixture( *this )
535 Записывает в registered значение true
```

<a id="sym-1755618"></a>

## boost::unit_test::global_fixture::unregister_from_framework

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 538 · function

```
void boost::unit_test::global_fixture::unregister_from_framework()
```

AST · строки 538–545

```
541 Если (registered)
542   Вызывает framework::deregister_global_fixture( *this )
544 Записывает в registered значение false
```

<a id="sym-1755619"></a>

## boost::unit_test::global_fixture::~global_fixture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 547 · function

```
boost::unit_test::global_fixture::~global_fixture()
```

Передаёт управление this->unregister_from_framework без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает this->unregister_from_framework()
```

<a id="sym-1755620"></a>

## boost::unit_test::global_configuration::global_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 556 · function

```
boost::unit_test::global_configuration::global_configuration()
```

AST · строки 556–560

```
556 Инициализирует — : registered(false)
558 Вызывает framework::register_observer( *this )
559 Записывает в registered значение true
```

<a id="sym-1755621"></a>

## boost::unit_test::global_configuration::unregister_from_framework

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 562 · function

```
void boost::unit_test::global_configuration::unregister_from_framework()
```

AST · строки 562–570

```
566 Если (registered)
567   Вызывает framework::deregister_observer( *this )
569 Записывает в registered значение false
```

<a id="sym-1755622"></a>

## boost::unit_test::global_configuration::~global_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/test_tree.ipp, строка 572 · function

```
boost::unit_test::global_configuration::~global_configuration()
```

Передаёт управление this->unregister_from_framework без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает this->unregister_from_framework()
```

<a id="sym-1755623"></a>

## boost::unit_test::ut_detail::entry_value_collector::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 51 · function

```
entry_value_collector const & boost::unit_test::ut_detail::entry_value_collector::operator <<(lazy_ostream const & v) const
```

AST · строки 51–56

```
53 Операция — unit_test_log << v
55 Возвращает *this
```

<a id="sym-1755624"></a>

## boost::unit_test::ut_detail::entry_value_collector::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 61 · function

```
entry_value_collector const & boost::unit_test::ut_detail::entry_value_collector::operator <<(const_string v) const
```

AST · строки 61–66

```
63 Операция — unit_test_log << v
65 Возвращает *this
```

<a id="sym-1755625"></a>

## boost::unit_test::ut_detail::entry_value_collector::~entry_value_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 70 · function

```
boost::unit_test::ut_detail::entry_value_collector::~entry_value_collector()
```

AST · строки 70–74

```
72 Если ( m_last )
73   Операция — unit_test_log << log::end()
```

<a id="sym-1755626"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::unit_test_log_data_helper_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 98 · function

```
boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::unit_test_log_data_helper_impl(unit_test_log_formatter * p_log_formatter,output_format format,bool enabled=false)
```

AST · строки 98–108

```
99 Инициализирует — : m_enabled( enabled ) , m_format( format ) , m_stream( &std::cout ) , m_stream_state_saver( new io_saver_type( std::cout ) ) , m_log_formatter() , m_entry_in_progress( false )
106 Вызывает m_log_formatter.reset(p_log_formatter)
107 Вызывает m_log_formatter->set_log_level(log_all_errors)
```

<a id="sym-1755627"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 111 · function

```
std::ostream & boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::stream()
```

Границы Ctags · строки 111–114

```
113 Возвращает *m_stream
```

<a id="sym-1755628"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::get_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 116 · function

```
log_level boost::unit_test::__anon5b3a49d10111::unit_test_log_data_helper_impl::get_log_level() const
```

Возвращает результат m_log_formatter->get_log_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает m_log_formatter->get_log_level()
```

<a id="sym-1755629"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::unit_test_log_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 124 · function

```
boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::unit_test_log_impl()
```

AST · строки 124–129

```
126 Вызывает m_log_formatter_data.push_back( unit_test_log_data_helper_impl(new output::compiler_log_formatter, OF_CLF, true) )
127 Вызывает m_log_formatter_data.push_back( unit_test_log_data_helper_impl(new output::xml_log_formatter, OF_XML, false) )
128 Вызывает m_log_formatter_data.push_back( unit_test_log_data_helper_impl(new output::junit_log_formatter, OF_JUNIT, false) )
```

<a id="sym-1755630"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::has_entry_in_progress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 140 · function

```
bool boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::has_entry_in_progress() const
```

AST · строки 140–150

```
141 Цикл — for( vp_formatter_data_t::const_iterator it(m_active_log_formatter_data.begin()), ite(m_active_log_formatter_data.end()); it < ite; ++it)
145   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
146   Если ( current_logger_data.m_entry_in_progress )
147     Возвращает true
149 Возвращает false
```

<a id="sym-1755631"></a>

## boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::set_checkpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 155 · function

```
void boost::unit_test::__anon5b3a49d10111::unit_test_log_impl::set_checkpoint(const_string file,std::size_t line_num,const_string msg)
```

AST · строки 155–160

```
157 Вызывает assign_op( m_checkpoint_data.m_message, msg, 0 )
158 Записывает в m_checkpoint_data.m_file_name значение file
159 Записывает в m_checkpoint_data.m_line_num значение line_num
```

<a id="sym-1755632"></a>

## boost::unit_test::__anon5b3a49d10111::s_log_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 163 · function

```
unit_test_log_impl & boost::unit_test::__anon5b3a49d10111::s_log_impl()
```

Границы Ctags · строки 163–163

```
163 Объявляет — static unit_test_log_impl the_inst;
163 Возвращает the_inst
```

<a id="sym-1755633"></a>

## boost::unit_test::__anon5b3a49d10111::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 169 · function

```
void boost::unit_test::__anon5b3a49d10111::log_entry_context(log_level l,unit_test_log_data_helper_impl & current_logger_data)
```

AST · строки 169–182

```
171 Объявляет — framework::context_generator const& context = framework::get_context();
172 Если ( context.is_empty() )
173   Завершает вызов без значения
175 Объявляет — const_string frame;
176 Вызывает current_logger_data.m_log_formatter->entry_context_start( current_logger_data.stream(), l )
177 Цикл с условием — while( !(frame=context.next()).is_empty() )
179   Вызывает current_logger_data.m_log_formatter->log_entry_context( current_logger_data.stream(), l, frame )
181 Вызывает current_logger_data.m_log_formatter->entry_context_finish( current_logger_data.stream(), l )
```

<a id="sym-1755634"></a>

## boost::unit_test::__anon5b3a49d10111::clear_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 187 · function

```
void boost::unit_test::__anon5b3a49d10111::clear_entry_context()
```

Передаёт управление framework::clear_context без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает framework::clear_context()
```

<a id="sym-1755635"></a>

## boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 200 · function

```
boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL(unit_test_log_t)
```

Границы Ctags · строки 200–220

```
208 Вызывает s_log_impl().m_active_log_formatter_data.clear()
209 Цикл — for( unit_test_log_impl::v_formatter_data_t::iterator it(s_log_impl().m_log_formatter_data.begin()), ite(s_log_impl().m_log_formatter_data.end()); it < ite; ++it)
214   Если ( !it->m_enabled || it->get_log_level() == log_nothing )
215     Переходит к следующей итерации — continue;
217   Вызывает s_log_impl().m_active_log_formatter_data.push_back(&*it)
218   Записывает в it->m_entry_in_progress значение false
```

<a id="sym-1755636"></a>

## boost::unit_test::unit_test_log_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 225 · function

```
void boost::unit_test::unit_test_log_t::test_start(counter_t test_cases_amount,test_unit_id)
```

AST · строки 225–240

```
227 Вызывает configure()
228 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
229 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
231   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
233   Вызывает current_logger_data.m_log_formatter->log_start( current_logger_data.stream(), test_cases_amount )
234   Вызывает current_logger_data.m_log_formatter->log_build_info( current_logger_data.stream(), runtime_config::get<bool>( runtime_config::btrt_build_info ))
```

<a id="sym-1755637"></a>

## boost::unit_test::unit_test_log_t::test_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 245 · function

```
void boost::unit_test::unit_test_log_t::test_finish()
```

AST · строки 245–254

```
247 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
248 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
250   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
251   Вызывает current_logger_data.m_log_formatter->log_finish( current_logger_data.stream() )
252   Вызывает current_logger_data.stream().flush()
```

<a id="sym-1755638"></a>

## boost::unit_test::unit_test_log_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 259 · function

```
void boost::unit_test::unit_test_log_t::test_aborted()
```

AST · строки 259–262

```
261 Операция — BOOST_TEST_LOG_ENTRY( log_messages ) << "Test is aborted"
```

<a id="sym-1755639"></a>

## boost::unit_test::unit_test_log_t::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 267 · function

```
void boost::unit_test::unit_test_log_t::test_unit_start(test_unit const & tu)
```

AST · строки 267–280

```
269 Если ( s_log_impl().has_entry_in_progress() )
270   Операция — *this << log::end()
272 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
273 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
275   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
276   Если ( current_logger_data.get_log_level() > log_test_units )
277     Переходит к следующей итерации — continue;
278   Вызывает current_logger_data.m_log_formatter->test_unit_start( current_logger_data.stream(), tu )
```

<a id="sym-1755640"></a>

## boost::unit_test::unit_test_log_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 285 · function

```
void boost::unit_test::unit_test_log_t::test_unit_finish(test_unit const & tu,unsigned long elapsed)
```

AST · строки 285–301

```
287 Вызывает s_log_impl().m_checkpoint_data.clear()
289 Если ( s_log_impl().has_entry_in_progress() )
290   Операция — *this << log::end()
292 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
293 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
295   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
296   Если ( current_logger_data.get_log_level() > log_test_units )
297     Переходит к следующей итерации — continue;
299   Вызывает current_logger_data.m_log_formatter->test_unit_finish( current_logger_data.stream(), tu, elapsed )
```

<a id="sym-1755641"></a>

## boost::unit_test::unit_test_log_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 306 · function

```
void boost::unit_test::unit_test_log_t::test_unit_skipped(test_unit const & tu,const_string reason)
```

AST · строки 306–320

```
308 Если ( s_log_impl().has_entry_in_progress() )
309   Операция — *this << log::end()
311 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
312 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
314   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
315   Если ( current_logger_data.get_log_level() > log_test_units )
316     Переходит к следующей итерации — continue;
318   Вызывает current_logger_data.m_log_formatter->test_unit_skipped( current_logger_data.stream(), tu, reason )
```

<a id="sym-1755642"></a>

## boost::unit_test::unit_test_log_t::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 323 · function

```
void boost::unit_test::unit_test_log_t::test_unit_aborted(test_unit const & tu)
```

AST · строки 323–337

```
325 Если ( s_log_impl().has_entry_in_progress() )
326   Операция — *this << log::end()
328 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
329 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
331   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
332   Если ( current_logger_data.get_log_level() > log_test_units )
333     Переходит к следующей итерации — continue;
335   Вызывает current_logger_data.m_log_formatter->test_unit_aborted(current_logger_data.stream(), tu )
```

<a id="sym-1755643"></a>

## boost::unit_test::unit_test_log_t::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 340 · function

```
void boost::unit_test::unit_test_log_t::test_unit_timed_out(test_unit const & tu)
```

AST · строки 340–354

```
342 Если ( s_log_impl().has_entry_in_progress() )
343   Операция — *this << log::end()
345 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
346 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
348   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
349   Если ( current_logger_data.get_log_level() > log_test_units )
350     Переходит к следующей итерации — continue;
352   Вызывает current_logger_data.m_log_formatter->test_unit_timed_out(current_logger_data.stream(), tu )
```

<a id="sym-1755644"></a>

## boost::unit_test::unit_test_log_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 359 · function

```
void boost::unit_test::unit_test_log_t::exception_caught(execution_exception const & ex)
```

AST · строки 359–384

```
361 Объявляет — log_level l = ex.code() <= execution_exception::cpp_exception_error ? log_cpp_exception_errors : (ex.code() <= execution_exception::timeout_error ? log_system_errors : log_fatal_errors );
366 Если ( s_log_impl().has_entry_in_progress() )
367   Операция — *this << log::end()
369 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
370 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
372   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
374   Если ( l >= current_logger_data.get_log_level() )
376     Вызывает current_logger_data.m_log_formatter->log_exception_start( current_logger_data.stream(), s_log_impl().m_checkpoint_data, ex )
378     Вызывает log_entry_context( l, current_logger_data )
380     Вызывает current_logger_data.m_log_formatter->log_exception_finish( current_logger_data.stream() )
383 Вызывает clear_entry_context()
```

<a id="sym-1755645"></a>

## boost::unit_test::unit_test_log_t::set_checkpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 389 · function

```
void boost::unit_test::unit_test_log_t::set_checkpoint(const_string file,std::size_t line_num,const_string msg)
```

AST · строки 389–392

```
391 Вызывает s_log_impl().set_checkpoint( file, line_num, msg )
```

<a id="sym-1755646"></a>

## boost::unit_test::set_unix_slash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 397 · function

```
char boost::unit_test::set_unix_slash(char in)
```

AST · строки 397–400

```
399 Возвращает in == '\\' ? '/' : in
```

<a id="sym-1755647"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 403 · function

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log::begin const & b)
```

AST · строки 403–427

```
405 Если ( s_log_impl().has_entry_in_progress() )
406   Операция — *this << log::end()
408 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
409 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
411   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
412   Вызывает current_logger_data.m_stream_state_saver->restore()
415 Вызывает s_log_impl().m_entry_data.clear()
417 Вызывает assign_op( s_log_impl().m_entry_data.m_file_name, b.m_file_name, 0 )
420 Вызывает std::transform( s_log_impl().m_entry_data.m_file_name.begin(), s_log_impl().m_entry_data.m_file_name.end(), s_log_impl().m_entry_data.m_file_name.begin(), &set_unix_slash )
424 Записывает в s_log_impl().m_entry_data.m_line_num значение b.m_line_num
426 Возвращает *this
```

<a id="sym-1755648"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 432 · function

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log::end const &)
```

AST · строки 432–453

```
434 Если ( s_log_impl().has_entry_in_progress() )
435   Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
436   Объявляет — log_level l = s_log_impl().m_entry_data.m_level;
437   Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
439     Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
440     Если ( current_logger_data.m_entry_in_progress )
441       Если ( l >= current_logger_data.get_log_level() )
442         Вызывает log_entry_context( l, current_logger_data )
444       Вызывает current_logger_data.m_log_formatter->log_entry_finish( current_logger_data.stream() )
446     Записывает в current_logger_data.m_entry_in_progress значение false
450 Вызывает clear_entry_context()
452 Возвращает *this
```

<a id="sym-1755649"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 458 · function

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(log_level l)
```

AST · строки 458–463

```
460 Записывает в s_log_impl().m_entry_data.m_level значение l
462 Возвращает *this
```

<a id="sym-1755650"></a>

## boost::unit_test::unit_test_log_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 468 · function

```
ut_detail::entry_value_collector boost::unit_test::unit_test_log_t::operator ()(log_level l)
```

AST · строки 468–473

```
470 Операция — *this << l
472 Возвращает ut_detail::entry_value_collector()
```

<a id="sym-1755651"></a>

## boost::unit_test::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 478 · function

```
bool boost::unit_test::log_entry_start(unit_test_log_data_helper_impl & current_logger_data)
```

AST · строки 478–514

```
480 Если ( current_logger_data.m_entry_in_progress )
481   Возвращает true
483 Выбор ветви — switch( s_log_impl().m_entry_data.m_level )
484   Ветка log_successful_tests
485     Вызывает current_logger_data.m_log_formatter->log_entry_start( current_logger_data.stream(), s_log_impl().m_entry_data, unit_test_log_formatter::BOOST_UTL_ET_INFO )
487     Выходит из ближайшего цикла или switch — break;
488   Ветка log_messages
489     Вызывает current_logger_data.m_log_formatter->log_entry_start( current_logger_data.stream(), s_log_impl().m_entry_data, unit_test_log_formatter::BOOST_UTL_ET_MESSAGE )
491     Выходит из ближайшего цикла или switch — break;
492   Ветка log_warnings
493     Вызывает current_logger_data.m_log_formatter->log_entry_start( current_logger_data.stream(), s_log_impl().m_entry_data, unit_test_log_formatter::BOOST_UTL_ET_WARNING )
495     Выходит из ближайшего цикла или switch — break;
496   Ветка log_all_errors
497   Ветка log_cpp_exception_errors
498   Ветка log_system_errors
499     Вызывает current_logger_data.m_log_formatter->log_entry_start( current_logger_data.stream(), s_log_impl().m_entry_data, unit_test_log_formatter::BOOST_UTL_ET_ERROR )
501     Выходит из ближайшего цикла или switch — break;
502   Ветка log_fatal_errors
503     Вызывает current_logger_data.m_log_formatter->log_entry_start( current_logger_data.stream(), s_log_impl().m_entry_data, unit_test_log_formatter::BOOST_UTL_ET_FATAL_ERROR )
505     Выходит из ближайшего цикла или switch — break;
506   Ветка log_nothing
507   Ветка log_test_units
508   Ветка invalid_log_level
509     Возвращает false
512 Записывает в current_logger_data.m_entry_in_progress значение true
513 Возвращает true
```

<a id="sym-1755652"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 519 · function

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(const_string value)
```

AST · строки 519–535

```
521 Если (value.empty())
522   Возвращает *this
525 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
526 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
528   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
529   Если ( s_log_impl().m_entry_data.m_level >= current_logger_data.get_log_level() )
530     Если ( log_entry_start(current_logger_data) )
531       Вызывает current_logger_data.m_log_formatter->log_entry_value( current_logger_data.stream(), value )
534 Возвращает *this
```

<a id="sym-1755653"></a>

## boost::unit_test::unit_test_log_t::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 540 · function

```
unit_test_log_t & boost::unit_test::unit_test_log_t::operator <<(lazy_ostream const & value)
```

AST · строки 540–557

```
542 Если (value.empty())
543   Возвращает *this
546 Объявляет — vp_logger_t& vloggers = s_log_impl().m_active_log_formatter_data;
547 Цикл — for( vp_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
549   Объявляет — unit_test_log_data_helper_impl& current_logger_data = **it;
550   Если ( s_log_impl().m_entry_data.m_level >= current_logger_data.get_log_level() )
551     Если ( log_entry_start(current_logger_data) )
552       Вызывает current_logger_data.m_log_formatter->log_entry_value( current_logger_data.stream(), value )
556 Возвращает *this
```

<a id="sym-1755654"></a>

## boost::unit_test::unit_test_log_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 562 · function

```
void boost::unit_test::unit_test_log_t::set_stream(std::ostream & str)
```

AST · строки 562–575

```
564 Если ( s_log_impl().has_entry_in_progress() )
565   Завершает вызов без значения
567 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
568 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
570   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
572   Записывает в current_logger_data.m_stream значение &str
573   Вызывает current_logger_data.m_stream_state_saver.reset( new io_saver_type( str ) )
```

<a id="sym-1755655"></a>

## boost::unit_test::unit_test_log_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 580 · function

```
void boost::unit_test::unit_test_log_t::set_stream(output_format log_format,std::ostream & str)
```

AST · строки 580–595

```
582 Если ( s_log_impl().has_entry_in_progress() )
583   Завершает вызов без значения
585 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
586 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
588   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
589   Если ( current_logger_data.m_format == log_format)
590     Записывает в current_logger_data.m_stream значение &str
591     Вызывает current_logger_data.m_stream_state_saver.reset( new io_saver_type( str ) )
592     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755656"></a>

## boost::unit_test::unit_test_log_t::get_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 598 · function

```
std::ostream * boost::unit_test::unit_test_log_t::get_stream(output_format log_format) const
```

AST · строки 598–609

```
600 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
601 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
603   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
604   Если ( current_logger_data.m_format == log_format)
605     Возвращает current_logger_data.m_stream
608 Возвращает 0
```

<a id="sym-1755657"></a>

## boost::unit_test::unit_test_log_t::set_threshold_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 614 · function

```
log_level boost::unit_test::unit_test_log_t::set_threshold_level(log_level lev)
```

AST · строки 614–628

```
616 Если ( s_log_impl().has_entry_in_progress() || lev == invalid_log_level )
617   Возвращает invalid_log_level
619 Объявляет — log_level ret = log_nothing;
620 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
621 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
623   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
624   Записывает в ret значение (std::min)(ret, current_logger_data.m_log_formatter->get_log_level())
625   Вызывает current_logger_data.m_log_formatter->set_log_level( lev )
627 Возвращает ret
```

<a id="sym-1755658"></a>

## boost::unit_test::unit_test_log_t::set_threshold_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 633 · function

```
log_level boost::unit_test::unit_test_log_t::set_threshold_level(output_format log_format,log_level lev)
```

AST · строки 633–650

```
635 Если ( s_log_impl().has_entry_in_progress() || lev == invalid_log_level )
636   Возвращает invalid_log_level
638 Объявляет — log_level ret = log_nothing;
639 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
640 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
642   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
643   Если ( current_logger_data.m_format == log_format)
644     Записывает в ret значение current_logger_data.m_log_formatter->get_log_level()
645     Вызывает current_logger_data.m_log_formatter->set_log_level( lev )
646     Выходит из ближайшего цикла или switch — break;
649 Возвращает ret
```

<a id="sym-1755659"></a>

## boost::unit_test::unit_test_log_t::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 655 · function

```
void boost::unit_test::unit_test_log_t::set_format(output_format log_format)
```

AST · строки 655–666

```
657 Если ( s_log_impl().has_entry_in_progress() )
658   Завершает вызов без значения
660 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
661 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
663   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
664   Записывает в current_logger_data.m_enabled значение current_logger_data.m_format == log_format
```

<a id="sym-1755660"></a>

## boost::unit_test::unit_test_log_t::add_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 671 · function

```
void boost::unit_test::unit_test_log_t::add_format(output_format log_format)
```

AST · строки 671–685

```
673 Если ( s_log_impl().has_entry_in_progress() )
674   Завершает вызов без значения
676 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
677 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
679   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
680   Если ( current_logger_data.m_format == log_format)
681     Записывает в current_logger_data.m_enabled значение true
682     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1755661"></a>

## boost::unit_test::unit_test_log_t::get_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 690 · function

```
unit_test_log_formatter * boost::unit_test::unit_test_log_t::get_formatter(output_format log_format)
```

AST · строки 690–701

```
692 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
693 Цикл — for( v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
695   Объявляет — unit_test_log_data_helper_impl& current_logger_data = *it;
696   Если ( current_logger_data.m_format == log_format)
697     Возвращает current_logger_data.m_log_formatter.get()
700 Возвращает 0
```

<a id="sym-1755662"></a>

## boost::unit_test::unit_test_log_t::add_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 705 · function

```
void boost::unit_test::unit_test_log_t::add_formatter(unit_test_log_formatter * the_formatter)
```

AST · строки 705–721

```
708 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
709 Цикл — for(v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
711   Если ( it->m_format == OF_CUSTOM_LOGGER)
712     Вызывает s_log_impl().m_log_formatter_data.erase(it)
713     Выходит из ближайшего цикла или switch — break;
717 Если ( the_formatter )
718   Вызывает s_log_impl().m_active_log_formatter_data.clear()
719   Вызывает vloggers.push_back( unit_test_log_data_helper_impl(the_formatter, OF_CUSTOM_LOGGER, true) )
```

<a id="sym-1755663"></a>

## boost::unit_test::unit_test_log_t::set_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 724 · function

```
void boost::unit_test::unit_test_log_t::set_formatter(unit_test_log_formatter * the_formatter)
```

AST · строки 724–753

```
726 Если ( s_log_impl().has_entry_in_progress() )
727   Завершает вызов без значения
730 Объявляет — log_level current_level = invalid_log_level;
731 Объявляет — std::ostream *current_stream = 0;
732 Объявляет — output_format previous_format = OF_INVALID;
733 Объявляет — v_logger_t& vloggers = s_log_impl().m_log_formatter_data;
734 Цикл — for(v_logger_t::iterator it(vloggers.begin()), ite(vloggers.end()); it < ite; ++it)
736   Если ( it->m_enabled )
737     Если ( current_level == invalid_log_level || it->m_format < previous_format || it->m_format == OF_CUSTOM_LOGGER)
738       Записывает в current_level значение it->get_log_level()
739       Записывает в current_stream значение &(it->stream())
740       Записывает в previous_format значение it->m_format
745 Если ( the_formatter )
746   Вызывает add_formatter(the_formatter)
747   Вызывает set_format(OF_CUSTOM_LOGGER)
748   Вызывает set_threshold_level(OF_CUSTOM_LOGGER, current_level)
749   Вызывает set_stream(OF_CUSTOM_LOGGER, *current_stream)
752 Вызывает configure()
```

<a id="sym-1755664"></a>

## boost::unit_test::unit_test_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 762 · function

```
void boost::unit_test::unit_test_log_formatter::log_entry_value(std::ostream & ostr,lazy_ostream const & value)
```

AST · строки 762–765

```
764 Вызывает log_entry_value( ostr, (wrap_stringstream().ref() << value).str() )
```

<a id="sym-1755665"></a>

## boost::unit_test::unit_test_log_formatter::set_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 768 · function

```
void boost::unit_test::unit_test_log_formatter::set_log_level(log_level new_log_level)
```

Выполняет присваивание m_log_level из new_log_level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 768–771

```
770 Записывает в m_log_level значение new_log_level
```

<a id="sym-1755666"></a>

## boost::unit_test::unit_test_log_formatter::get_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_log.ipp, строка 774 · function

```
log_level boost::unit_test::unit_test_log_formatter::get_log_level() const
```

AST · строки 774–777

```
776 Возвращает m_log_level
```

<a id="sym-1755667"></a>

## boost::unit_test::ut_detail::hrf_content_reporter::hrf_content_reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 58 · function

```
boost::unit_test::ut_detail::hrf_content_reporter::hrf_content_reporter(std::ostream & os)
```

AST · строки 58–58

```
58 Инициализирует — : m_os( os ), m_indent( -4 )
58 Пустое тело функции.
```

<a id="sym-1755668"></a>

## boost::unit_test::ut_detail::hrf_content_reporter::report_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 61 · function

```
void boost::unit_test::ut_detail::hrf_content_reporter::report_test_unit(test_unit const & tu)
```

AST · строки 61–70

```
63 Операция — m_os << std::setw( m_indent ) << "" << tu.p_name
64 Операция — m_os << (tu.p_default_status == test_unit::RS_ENABLED ? "*" : " ")
66 Если ( !tu.p_description->empty() )
67   Операция — m_os << ": " << tu.p_description
69 Операция — m_os << "\n"
```

<a id="sym-1755669"></a>

## boost::unit_test::ut_detail::hrf_content_reporter::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 71 · function

```
void boost::unit_test::ut_detail::hrf_content_reporter::visit(test_case const & tc)
```

Передаёт управление report_test_unit с аргументами  tc . Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает report_test_unit( tc )
```

<a id="sym-1755670"></a>

## boost::unit_test::ut_detail::hrf_content_reporter::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 72 · function

```
bool boost::unit_test::ut_detail::hrf_content_reporter::test_suite_start(test_suite const & ts)
```

AST · строки 72–78

```
74 Если ( m_indent >= 0 )
75   Вызывает report_test_unit( ts )
76 Обновляет m_indent операцией += с 4
77 Возвращает true
```

<a id="sym-1755671"></a>

## boost::unit_test::ut_detail::hrf_content_reporter::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 79 · function

```
void boost::unit_test::ut_detail::hrf_content_reporter::test_suite_finish(test_suite const &)
```

AST · строки 79–82

```
81 Обновляет m_indent операцией -= с 4
```

<a id="sym-1755672"></a>

## boost::unit_test::ut_detail::dot_content_reporter::dot_content_reporter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 94 · function

```
boost::unit_test::ut_detail::dot_content_reporter::dot_content_reporter(std::ostream & os)
```

AST · строки 94–94

```
94 Инициализирует — : m_os( os )
94 Пустое тело функции.
```

<a id="sym-1755673"></a>

## boost::unit_test::ut_detail::dot_content_reporter::report_test_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 97 · function

```
void boost::unit_test::ut_detail::dot_content_reporter::report_test_unit(test_unit const & tu)
```

AST с фрагментами · строки 97–135

```
99 Объявляет — bool master_ts = tu.p_parent_id == INV_TEST_UNIT_ID;
101 Операция — m_os << "tu" << tu.p_id
103 Операция — m_os << (master_ts ? "[shape=ellipse,peripheries=2" : "[shape=Mrecord" )
105 Операция — m_os << ",fontname=Helvetica"
107 Операция — m_os << (tu.p_default_status == test_unit::RS_ENABLED ? ",color=green" : ",color=yellow")
109 Если ( master_ts )
110   Операция — m_os << ",label=\"" << tu.p_name << "\"];\n"
111 Иначе
112   Операция — m_os << ",label=\"" << tu.p_name << "|" << tu.p_file_name << "(" << tu.p_line_num << ")"
113   Если ( tu.p_timeout > 0 )
114     Операция — m_os << "|timeout=" << tu.p_timeout
115   Если ( tu.p_expected_failures != 0 )
116     Операция — m_os << "|expected failures=" << tu.p_expected_failures
117   Если ( !tu.p_labels->empty() )
118     Операция — m_os << "|labels:"
120     Фрагмент с неоднозначным синтаксисом — BOOST_TEST_FOREACH( std::string const&, l, tu.p_labels.get() )
121     Операция — m_os << " @" << l
123   Операция — m_os << "\"];\n"
126 Если ( !master_ts )
127   Операция — m_os << "tu" << tu.p_parent_id << " -> " << "tu" << tu.p_id << ";\n"
129 Вызывает BOOST_TEST_FOREACH( test_unit_id, dep_id, tu.p_dependencies.get() )
130 Объявляет — test_unit const& dep = framework::get( dep_id, TUT_ANY );
132 Операция — m_os << "tu" << tu.p_id << " -> " << "tu" << dep.p_id << "[color=red,style=dotted,constraint=false];\n"
```

<a id="sym-1755674"></a>

## boost::unit_test::ut_detail::dot_content_reporter::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 136 · function

```
void boost::unit_test::ut_detail::dot_content_reporter::visit(test_case const & tc)
```

Передаёт управление report_test_unit с аргументами  tc . Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает report_test_unit( tc )
```

<a id="sym-1755675"></a>

## boost::unit_test::ut_detail::dot_content_reporter::test_suite_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 140 · function

```
bool boost::unit_test::ut_detail::dot_content_reporter::test_suite_start(test_suite const & ts)
```

AST · строки 140–150

```
142 Если ( ts.p_parent_id == INV_TEST_UNIT_ID )
143   Операция — m_os << "digraph G {rankdir=LR;\n"
145 Вызывает report_test_unit( ts )
147 Операция — m_os << "{\n"
149 Возвращает true
```

<a id="sym-1755676"></a>

## boost::unit_test::ut_detail::dot_content_reporter::test_suite_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 151 · function

```
void boost::unit_test::ut_detail::dot_content_reporter::test_suite_finish(test_suite const & ts)
```

AST · строки 151–156

```
153 Операция — m_os << "}\n"
154 Если ( ts.p_parent_id == INV_TEST_UNIT_ID )
155   Операция — m_os << "}\n"
```

<a id="sym-1755677"></a>

## boost::unit_test::ut_detail::labels_collector::labels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 166 · function

```
std::set<std::string> const & boost::unit_test::ut_detail::labels_collector::labels() const
```

Границы Ctags · строки 166–166

```
166 Возвращает m_labels
```

<a id="sym-1755678"></a>

## boost::unit_test::ut_detail::labels_collector::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 169 · function

```
bool boost::unit_test::ut_detail::labels_collector::visit(test_unit const & tu)
```

AST · строки 169–173

```
171 Вызывает m_labels.insert( tu.p_labels->begin(), tu.p_labels->end() )
172 Возвращает true
```

<a id="sym-1755679"></a>

## boost::unit_test::ut_detail::framework_shutdown_helper::~framework_shutdown_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 180 · function

```
boost::unit_test::ut_detail::framework_shutdown_helper::~framework_shutdown_helper()
```

AST · строки 180–187

```
181 Защищённый блок — try
182   Вызывает framework::shutdown()
184   Обработчик исключения — catch(...)
185     Операция — std::cerr << "Boost.Test shutdown exception caught" << std::endl
```

<a id="sym-1755680"></a>

## boost::unit_test::unit_test_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 199 · function

```
int BOOST_TEST_DECL boost::unit_test::unit_test_main(init_unit_test_func init_func,int argc,char * argv[])
```

AST с фрагментами · строки 199–281

```
201 Объявляет — int result_code = 0;
203 Объявляет — ut_detail::framework_shutdown_helper shutdown_helper;
204 Вызывает boost::ignore_unused(shutdown_helper)
206 Операция — BOOST_TEST_I_TRY { framework::init( init_func, argc, argv )
210 Если ( runtime_config::get<bool>( runtime_config::btrt_wait_for_debugger ) )
211   Операция — results_reporter::get_stream() << "Press any key to continue..." << std::endl
215   Вызывает (std::getchar)()
216   Операция — results_reporter::get_stream() << "Continuing..." << std::endl
219 Вызывает framework::finalize_setup_phase()
221 Объявляет — output_format list_cont = runtime_config::get<output_format>( runtime_config::btrt_list_content );
222 Если ( list_cont != unit_test::OF_INVALID )
223   Если ( list_cont == unit_test::OF_DOT )
224     Объявляет — ut_detail::dot_content_reporter reporter( results_reporter::get_stream() );
226     Вызывает traverse_test_tree( framework::master_test_suite().p_id, reporter, true )
228   Иначе
229     Объявляет — ut_detail::hrf_content_reporter reporter( results_reporter::get_stream() );
231     Вызывает traverse_test_tree( framework::master_test_suite().p_id, reporter, true )
234   Возвращает boost::exit_success
237 Если ( runtime_config::get<bool>( runtime_config::btrt_list_labels ) )
238   Объявляет — ut_detail::labels_collector collector;
240   Вызывает traverse_test_tree( framework::master_test_suite().p_id, collector, true )
242   Операция — results_reporter::get_stream() << "Available labels:\n  "
243   Вызывает std::copy( collector.labels().begin(), collector.labels().end(), std::ostream_iterator<std::string>( results_reporter::get_stream(), "\n  " ) )
245   Операция — results_reporter::get_stream() << "\n"
247   Возвращает boost::exit_success
250 Вызывает framework::run()
252 Записывает в result_code значение !runtime_config::get<bool>( runtime_config::btrt_result_code ) ? boost::exit_success : results_collector.results( framework::master_test_suite().p_id ).result_code()
```

<a id="sym-1755681"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_main.ipp, строка 293 · function

```
int BOOST_TEST_CALL_DECL main(int argc,char * argv[])
```

AST · строки 293–307

```
296 Ветка препроцессора — #ifdef BOOST_TEST_ALTERNATIVE_INIT_API
297   Объявляет — extern bool init_unit_test();
299   Объявляет — boost::unit_test::init_unit_test_func init_func = &init_unit_test;
300   Ветка препроцессора — #else
301     Объявляет — extern ::boost::unit_test::test_suite* init_unit_test_suite( int argc, char* argv[] );
303     Объявляет — boost::unit_test::init_unit_test_func init_func = &init_unit_test_suite;
306 Возвращает ::boost::unit_test::unit_test_main( init_func, argc, argv )
```

<a id="sym-1755682"></a>

## boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_monitor.ipp, строка 33 · function

```
boost::unit_test::BOOST_TEST_SINGLETON_CONS_IMPL(unit_test_monitor_t)
```

Границы Ctags с фрагментами · строки 33–69

```
42 Операция — BOOST_TEST_I_TRY { p_catch_system_errors.value = runtime_config::get<bool>( runtime_config::btrt_catch_sys_errors )
44 Записывает в p_timeout.value значение timeout_microseconds
45 Записывает в p_auto_start_dbg.value значение runtime_config::get<bool>( runtime_config::btrt_auto_start_dbg )
46 Записывает в p_use_alt_stack.value значение runtime_config::get<bool>( runtime_config::btrt_use_alt_stack )
47 Записывает в p_detect_fp_exceptions.value значение runtime_config::get<bool>( runtime_config::btrt_detect_fp_except )
49 Вызывает vexecute( func )
```

<a id="sym-1755683"></a>

## boost::unit_test::runtime_config::__anon4fe34b030111::register_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_parameters.ipp, строка 108 · function

```
void boost::unit_test::runtime_config::__anon4fe34b030111::register_parameters(rt::parameters_store & store)
```

Текст тела в диапазоне Ctags · строки 108–647

```
110 Строка реализации — rt::option auto_start_dbg( btrt_auto_start_dbg, (
111 Строка реализации — rt::description = "Automatically attaches debugger in case of system level failure (signal).",
112 Строка реализации — rt::env_var = "BOOST_TEST_AUTO_START_DBG",
114 Строка реализации — rt::help = "Specifies whether Boost.Test should attempt "
115 Строка реализации — "to attach a debugger when fatal system error occurs. At the moment this feature "
116 Строка реализации — "is only available on a few selected platforms: Win32 and *nix. There is a "
117 Строка реализации — "default debugger configured for these platforms. You can manually configure "
118 Строка реализации — "different debugger. For more details on how to configure the debugger see the "
119 Строка реализации — "Boost.Test debug API, specifically the function boost::debug::set_debugger."
120 Строка реализации — ));
122 Строка реализации — auto_start_dbg.add_cla_id( "--", btrt_auto_start_dbg, "=" );
123 Строка реализации — auto_start_dbg.add_cla_id( "-", "d", " " );
124 Строка реализации — store.add( auto_start_dbg );
128 Строка реализации — rt::parameter<std::string> break_exec_path( btrt_break_exec_path, (
129 Строка реализации — rt::description = "For the exception safety testing allows to break at specific execution path.",
130 Строка реализации — rt::env_var = "BOOST_TEST_BREAK_EXEC_PATH"
131 Директива препроцессора — #ifndef BOOST_NO_CXX11_LAMBDAS
132 Строка реализации — ,
133 Строка реализации — rt::callback = [](rt::cstring) {
134 Строка реализации — BOOST_TEST_SETUP_ASSERT( false, "parameter break_exec_path is disabled in this release" );
136 Директива препроцессора — #endif
137 Строка реализации — ));
139 Строка реализации — break_exec_path.add_cla_id( "--", btrt_break_exec_path, "=" );
140 Строка реализации — store.add( break_exec_path );
144 Строка реализации — rt::option build_info( btrt_build_info, (
145 Строка реализации — rt::description = "Displays library build information.",
146 Строка реализации — rt::env_var = "BOOST_TEST_BUILD_INFO",
147 Строка реализации — rt::help = "Displays library build information, including: platform, "
148 Строка реализации — "compiler, STL version and Boost version."
149 Строка реализации — ));
151 Строка реализации — build_info.add_cla_id( "--", btrt_build_info, "=" );
152 Строка реализации — build_info.add_cla_id( "-", "i", " " );
153 Строка реализации — store.add( build_info );
157 Строка реализации — rt::option catch_sys_errors( btrt_catch_sys_errors, (
158 Строка реализации — rt::description = "Allows to switch between catching and ignoring system errors (signals).",
159 Строка реализации — rt::env_var = "BOOST_TEST_CATCH_SYSTEM_ERRORS",
160 Строка реализации — rt::default_value =
161 Директива препроцессора — #ifdef BOOST_TEST_DEFAULTS_TO_CORE_DUMP
162 Строка реализации — false,
163 Директива препроцессора — #else
164 Строка реализации — true,
165 Директива препроцессора — #endif
166 Строка реализации — rt::help = "If option " + btrt_catch_sys_errors + " has value 'no' the frameworks does not attempt to catch "
167 Строка реализации — "asynchronous system failure events (signals on *NIX platforms or structured exceptions on Windows). "
168 Строка реализации — " Default value is "
169 Директива препроцессора — #ifdef BOOST_TEST_DEFAULTS_TO_CORE_DUMP
170 Строка реализации — "no."
171 Директива препроцессора — #else
172 Строка реализации — "true."
173 Директива препроцессора — #endif
174 Строка реализации — ));
176 Строка реализации — catch_sys_errors.add_cla_id( "--", btrt_catch_sys_errors, "=", true );
177 Строка реализации — catch_sys_errors.add_cla_id( "-", "s", " " );
178 Строка реализации — store.add( catch_sys_errors );
182 Строка реализации — rt::option color_output( btrt_color_output, (
183 Строка реализации — rt::description = "Enables color output of the framework log and report messages.",
184 Строка реализации — rt::env_var = "BOOST_TEST_COLOR_OUTPUT",
185 Строка реализации — rt::default_value = true,
186 Строка реализации — rt::help = "Produces color output for logs, reports and help. "
187 Строка реализации — "Defaults to true. "
188 Строка реализации — ));
190 Строка реализации — color_output.add_cla_id( "--", btrt_color_output, "=", true );
191 Строка реализации — color_output.add_cla_id( "-", "x", " " );
192 Строка реализации — store.add( color_output );
196 Строка реализации — rt::option detect_fp_except( btrt_detect_fp_except, (
197 Строка реализации — rt::description = "Enables/disables floating point exceptions traps.",
198 Строка реализации — rt::env_var = "BOOST_TEST_DETECT_FP_EXCEPTIONS",
199 Строка реализации — rt::help = "Enables/disables hardware traps for the floating "
200 Строка реализации — "point exceptions (if supported on your platfrom)."
201 Строка реализации — ));
203 Строка реализации — detect_fp_except.add_cla_id( "--", btrt_detect_fp_except, "=", true );
204 Строка реализации — store.add( detect_fp_except );
208 Строка реализации — rt::parameter<unsigned long> detect_mem_leaks( btrt_detect_mem_leaks, (
209 Строка реализации — rt::description = "Turns on/off memory leaks detection (optionally breaking on specified alloc order number).",
210 Строка реализации — rt::env_var = "BOOST_TEST_DETECT_MEMORY_LEAK",
211 Строка реализации — rt::default_value = 1L,
212 Строка реализации — rt::optional_value = 1L,
213 Строка реализации — rt::value_hint = "<alloc order number>",
214 Строка реализации — rt::help = "Enables/disables memory leaks detection. "
215 Строка реализации — "This parameter has optional long integer value. The default value is 1, which "
216 Строка реализации — "enables the memory leak detection. The value 0 disables memory leak detection. "
217 Строка реализации — "Any value N greater than 1 is treated as leak allocation number and tells the "
218 Строка реализации — "framework to setup runtime breakpoint at Nth heap allocation. If value is "
219 Строка реализации — "omitted the default value is assumed."
220 Строка реализации — ));
222 Строка реализации — detect_mem_leaks.add_cla_id( "--", btrt_detect_mem_leaks, "=" );
223 Строка реализации — store.add( detect_mem_leaks );
227 Строка реализации — rt::enum_parameter<unit_test::output_format> list_content( btrt_list_content, (
228 Строка реализации — rt::description = "Lists the content of test tree - names of all test suites and test cases.",
229 Строка реализации — rt::env_var = "BOOST_TEST_LIST_CONTENT",
230 Строка реализации — rt::default_value = OF_INVALID,
231 Строка реализации — rt::optional_value = OF_CLF,
232 Строка реализации — rt::enum_values<unit_test::output_format>::value =
233 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
235 Строка реализации — { "HRF", OF_CLF },
236 Строка реализации — { "DOT", OF_DOT }
237 Строка реализации — },
238 Директива препроцессора — #else
239 Строка реализации — rt::enum_values_list<unit_test::output_format>()
240 Строка реализации — ( "HRF", OF_CLF )
241 Строка реализации — ( "DOT", OF_DOT )
242 Строка реализации — ,
243 Директива препроцессора — #endif
244 Строка реализации — rt::help = "Lists the test suites and cases "
245 Строка реализации — "of the test module instead of executing the test cases. The format of the "
246 Строка реализации — "desired output can be passed to the command. Currently the "
247 Строка реализации — "framework supports two formats: human readable format (HRF) and dot graph "
248 Строка реализации — "format (DOT). If value is omitted HRF value is assumed."
249 Строка реализации — ));
250 Строка реализации — list_content.add_cla_id( "--", btrt_list_content, "=" );
251 Строка реализации — store.add( list_content );
255 Строка реализации — rt::option list_labels( btrt_list_labels, (
256 Строка реализации — rt::description = "Lists all available labels.",
257 Строка реализации — rt::env_var = "BOOST_TEST_LIST_LABELS",
258 Строка реализации — rt::help = "Option " + btrt_list_labels + " instructs the framework to list all the the labels "
259 Строка реализации — "defined in the test module instead of executing the test cases."
260 Строка реализации — ));
262 Строка реализации — list_labels.add_cla_id( "--", btrt_list_labels, "=" );
263 Строка реализации — store.add( list_labels );
267 Строка реализации — rt::enum_parameter<unit_test::output_format> log_format( btrt_log_format, (
268 Строка реализации — rt::description = "Specifies log format.",
269 Строка реализации — rt::env_var = "BOOST_TEST_LOG_FORMAT",
270 Строка реализации — rt::default_value = OF_CLF,
271 Строка реализации — rt::enum_values<unit_test::output_format>::value =
272 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
274 Строка реализации — { "HRF", OF_CLF },
275 Строка реализации — { "CLF", OF_CLF },
276 Строка реализации — { "XML", OF_XML },
277 Строка реализации — { "JUNIT", OF_JUNIT },
278 Строка реализации — },
279 Директива препроцессора — #else
280 Строка реализации — rt::enum_values_list<unit_test::output_format>()
281 Строка реализации — ( "HRF", OF_CLF )
282 Строка реализации — ( "CLF", OF_CLF )
283 Строка реализации — ( "XML", OF_XML )
284 Строка реализации — ( "JUNIT", OF_JUNIT )
285 Строка реализации — ,
286 Директива препроцессора — #endif
287 Строка реализации — rt::help = "Set the frameowrk's log format to one "
288 Строка реализации — "of the formats supplied by the framework. The only acceptable values for this "
289 Строка реализации — "parameter are the names of the output formats supplied by the framework. By "
290 Строка реализации — "default the framework uses human readable format (HRF) for testing log. This "
291 Строка реализации — "format is similar to compiler error format. Alternatively you can specify XML "
292 Строка реализации — "or JUNIT as log format, which are easier to process by testing automation tools."
293 Строка реализации — ));
295 Строка реализации — log_format.add_cla_id( "--", btrt_log_format, "=" );
296 Строка реализации — log_format.add_cla_id( "-", "f", " " );
297 Строка реализации — store.add( log_format );
301 Строка реализации — rt::enum_parameter<unit_test::log_level> log_level( btrt_log_level, (
302 Строка реализации — rt::description = "Specifies the logging level of the test execution.",
303 Строка реализации — rt::env_var = "BOOST_TEST_LOG_LEVEL",
304 Строка реализации — rt::default_value = log_all_errors,
305 Строка реализации — rt::enum_values<unit_test::log_level>::value =
306 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
308 Строка реализации — { "all"           , log_successful_tests },
309 Строка реализации — { "success"       , log_successful_tests },
310 Строка реализации — { "test_suite"    , log_test_units },
311 Строка реализации — { "unit_scope"    , log_test_units },
312 Строка реализации — { "message"       , log_messages },
313 Строка реализации — { "warning"       , log_warnings },
314 Строка реализации — { "error"         , log_all_errors },
315 Строка реализации — { "cpp_exception" , log_cpp_exception_errors },
316 Строка реализации — { "system_error"  , log_system_errors },
317 Строка реализации — { "fatal_error"   , log_fatal_errors },
318 Строка реализации — { "nothing"       , log_nothing }
319 Строка реализации — },
320 Директива препроцессора — #else
321 Строка реализации — rt::enum_values_list<unit_test::log_level>()
322 Строка реализации — ( "all"           , log_successful_tests )
323 Строка реализации — ( "success"       , log_successful_tests )
324 Строка реализации — ( "test_suite"    , log_test_units )
325 Строка реализации — ( "unit_scope"    , log_test_units )
326 Строка реализации — ( "message"       , log_messages )
327 Строка реализации — ( "warning"       , log_warnings )
328 Строка реализации — ( "error"         , log_all_errors )
329 Строка реализации — ( "cpp_exception" , log_cpp_exception_errors )
330 Строка реализации — ( "system_error"  , log_system_errors )
331 Строка реализации — ( "fatal_error"   , log_fatal_errors )
332 Строка реализации — ( "nothing"       , log_nothing )
333 Строка реализации — ,
334 Директива препроцессора — #endif
335 Строка реализации — rt::help = "Set the framework's log level. "
336 Строка реализации — "The log level defines the verbosity of the testing logs produced by a test "
337 Строка реализации — "module. The verbosity ranges from a complete log, when all assertions "
338 Строка реализации — "(both successful and failing) are reported, all notifications about "
339 Строка реализации — "test units start and finish are included, to an empty log when nothing "
340 Строка реализации — "is reported to a testing log stream."
341 Строка реализации — ));
343 Строка реализации — log_level.add_cla_id( "--", btrt_log_level, "=" );
344 Строка реализации — log_level.add_cla_id( "-", "l", " " );
345 Строка реализации — store.add( log_level );
349 Строка реализации — rt::parameter<std::string> log_sink( btrt_log_sink, (
350 Строка реализации — rt::description = "Specifies log sink: stdout (default), stderr or file name.",
351 Строка реализации — rt::env_var = "BOOST_TEST_LOG_SINK",
352 Строка реализации — rt::value_hint = "<stderr|stdout|file name>",
353 Строка реализации — rt::help = "Sets the log sink - the location "
354 Строка реализации — "where Boost.Test writes the logs of the test execution. It allows to easily redirect the "
355 Строка реализации — "test logs to file or standard streams. By default testing log is "
356 Строка реализации — "directed to standard output."
357 Строка реализации — ));
359 Строка реализации — log_sink.add_cla_id( "--", btrt_log_sink, "=" );
360 Строка реализации — log_sink.add_cla_id( "-", "k", " " );
361 Строка реализации — store.add( log_sink );
365 Строка реализации — rt::enum_parameter<unit_test::output_format> output_format( btrt_output_format, (
366 Строка реализации — rt::description = "Specifies output format (both log and report).",
367 Строка реализации — rt::env_var = "BOOST_TEST_OUTPUT_FORMAT",
368 Строка реализации — rt::enum_values<unit_test::output_format>::value =
369 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
371 Строка реализации — { "HRF", OF_CLF },
372 Строка реализации — { "CLF", OF_CLF },
373 Строка реализации — { "XML", OF_XML }
374 Строка реализации — },
375 Директива препроцессора — #else
376 Строка реализации — rt::enum_values_list<unit_test::output_format>()
377 Строка реализации — ( "HRF", OF_CLF )
378 Строка реализации — ( "CLF", OF_CLF )
379 Строка реализации — ( "XML", OF_XML )
380 Строка реализации — ,
381 Директива препроцессора — #endif
382 Строка реализации — rt::help = "Combines an effect of " + btrt_report_format +
383 Строка реализации — " and " + btrt_log_format + " parameters. If this parameter is specified, "
384 Строка реализации — "it overrides the value of other two parameters. This parameter does not "
385 Строка реализации — "have a default value. The only acceptable values are string names of "
386 Строка реализации — "output formats: HRF - human readable format and XML - XML formats for "
387 Строка реализации — "automation tools processing."
388 Строка реализации — ));
390 Строка реализации — output_format.add_cla_id( "--", btrt_output_format, "=" );
391 Строка реализации — output_format.add_cla_id( "-", "o", " " );
392 Строка реализации — store.add( output_format );
396 Строка реализации — rt::parameter<std::string,rt::REPEATABLE_PARAM> combined_logger( btrt_combined_logger, (
397 Строка реализации — rt::description = "Specifies log level and sink for one or several log format",
398 Строка реализации — rt::env_var = "BOOST_TEST_LOGGER",
399 Строка реализации — rt::value_hint = "log_format,log_level,log_sink[:log_format,log_level,log_sink]",
400 Строка реализации — rt::help = "Specify one or more logging definition, which include the logger type, level and sink. "
401 Строка реализации — "The log format, level and sink follow the same format as for the argument '--" + btrt_log_format +
402 Строка реализации — "', '--" + btrt_log_level + "' and '--" + btrt_log_sink + "' respetively. "
403 Строка реализации — "This command can take several logging definition separated by a ':', or be repeated "
404 Строка реализации — "on the command line."
405 Строка реализации — ));
407 Строка реализации — combined_logger.add_cla_id( "--", btrt_combined_logger, "=" );
408 Строка реализации — store.add( combined_logger );
412 Строка реализации — rt::parameter<unsigned> random_seed( btrt_random_seed, (
413 Строка реализации — rt::description = "Allows to switch between sequential and random order of test units execution."
414 Строка реализации — " Optionally allows to specify concrete seed for random number generator.",
415 Строка реализации — rt::env_var = "BOOST_TEST_RANDOM",
416 Строка реализации — rt::default_value = 0U,
417 Строка реализации — rt::optional_value = 1U,
418 Строка реализации — rt::value_hint = "<seed>",
419 Строка реализации — rt::help = "Instructs the framework to execute the "
420 Строка реализации — "test cases in random order. This parameter accepts an optional unsigned "
421 Строка реализации — "integer argument. If parameter is specified without the argument value testing "
422 Строка реализации — "order is randomized based on current time. Alternatively you can specify "
423 Строка реализации — "any positive value greater than 1 and it will be used as random seed for "
424 Строка реализации — "the run. "
425 Строка реализации — "By default, the test cases are executed in an "
426 Строка реализации — "order defined by their declaration and the optional dependencies among the test units."
427 Строка реализации — ));
429 Строка реализации — random_seed.add_cla_id( "--", btrt_random_seed, "=" );
430 Строка реализации — store.add( random_seed );
434 Строка реализации — rt::enum_parameter<unit_test::output_format> report_format( btrt_report_format, (
435 Строка реализации — rt::description = "Specifies the test report format.",
436 Строка реализации — rt::env_var = "BOOST_TEST_REPORT_FORMAT",
437 Строка реализации — rt::default_value = OF_CLF,
438 Строка реализации — rt::enum_values<unit_test::output_format>::value =
439 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
441 Строка реализации — { "HRF", OF_CLF },
442 Строка реализации — { "CLF", OF_CLF },
443 Строка реализации — { "XML", OF_XML }
444 Строка реализации — },
445 Директива препроцессора — #else
446 Строка реализации — rt::enum_values_list<unit_test::output_format>()
447 Строка реализации — ( "HRF", OF_CLF )
448 Строка реализации — ( "CLF", OF_CLF )
449 Строка реализации — ( "XML", OF_XML )
450 Строка реализации — ,
451 Директива препроцессора — #endif
452 Строка реализации — rt::help = "Set the framework's report format "
453 Строка реализации — "to one of the formats supplied by the framework. The only acceptable values "
454 Строка реализации — "for this parameter are the names of the output formats. By default the framework "
455 Строка реализации — "uses human readable format (HRF) for results reporting. Alternatively you can "
456 Строка реализации — "specify XML as report format. This format is easier to process by testing "
457 Строка реализации — "automation tools."
458 Строка реализации — ));
460 Строка реализации — report_format.add_cla_id( "--", btrt_report_format, "=" );
461 Строка реализации — report_format.add_cla_id( "-", "m", " " );
462 Строка реализации — store.add( report_format );
466 Строка реализации — rt::enum_parameter<unit_test::report_level> report_level( btrt_report_level, (
467 Строка реализации — rt::description = "Specifies test report level.",
468 Строка реализации — rt::env_var = "BOOST_TEST_REPORT_LEVEL",
469 Строка реализации — rt::default_value = CONFIRMATION_REPORT,
470 Строка реализации — rt::enum_values<unit_test::report_level>::value =
471 Директива препроцессора — #if defined(BOOST_TEST_CLA_NEW_API)
473 Строка реализации — { "confirm",  CONFIRMATION_REPORT },
474 Строка реализации — { "short",    SHORT_REPORT },
475 Строка реализации — { "detailed", DETAILED_REPORT },
476 Строка реализации — { "no",       NO_REPORT }
477 Строка реализации — },
478 Директива препроцессора — #else
479 Строка реализации — rt::enum_values_list<unit_test::report_level>()
480 Строка реализации — ( "confirm",  CONFIRMATION_REPORT )
481 Строка реализации — ( "short",    SHORT_REPORT )
482 Строка реализации — ( "detailed", DETAILED_REPORT )
483 Строка реализации — ( "no",       NO_REPORT )
484 Строка реализации — ,
485 Директива препроцессора — #endif
486 Строка реализации — rt::help = "Set the verbosity level of the "
487 Строка реализации — "result report generated by the testing framework. Use value 'no' to "
488 Строка реализации — "disable the results report completely."
489 Строка реализации — ));
491 Строка реализации — report_level.add_cla_id( "--", btrt_report_level, "=" );
492 Строка реализации — report_level.add_cla_id( "-", "r", " " );
493 Строка реализации — store.add( report_level );
497 Строка реализации — rt::parameter<std::string> report_mem_leaks( btrt_report_mem_leaks, (
498 Строка реализации — rt::description = "File where to report memory leaks to.",
499 Строка реализации — rt::env_var = "BOOST_TEST_REPORT_MEMORY_LEAKS_TO",
500 Строка реализации — rt::default_value = std::string(),
501 Строка реализации — rt::value_hint = "<file name>",
502 Строка реализации — rt::help = "Parameter " + btrt_report_mem_leaks + " allows to specify a file where to report "
503 Строка реализации — "memory leaks to. The parameter does not have default value. If it is not specified, "
504 Строка реализации — "memory leaks (if any) are reported to the standard error stream."
505 Строка реализации — ));
507 Строка реализации — report_mem_leaks.add_cla_id( "--", btrt_report_mem_leaks, "=" );
508 Строка реализации — store.add( report_mem_leaks );
512 Строка реализации — rt::parameter<std::string> report_sink( btrt_report_sink, (
513 Строка реализации — rt::description = "Specifies report sink: stderr(default), stdout or file name.",
514 Строка реализации — rt::env_var = "BOOST_TEST_REPORT_SINK",
515 Строка реализации — rt::value_hint = "<stderr|stdout|file name>",
516 Строка реализации — rt::help = "Sets the result report sink - "
517 Строка реализации — "the location where the framework writes the result report to. "
518 Строка реализации — "The sink may be a a file or a standard "
519 Строка реализации — "stream. The default is 'stderr': the "
520 Строка реализации — "standard error stream."
521 Строка реализации — ));
523 Строка реализации — report_sink.add_cla_id( "--", btrt_report_sink, "=" );
524 Строка реализации — report_sink.add_cla_id( "-", "e", " " );
525 Строка реализации — store.add( report_sink );
529 Строка реализации — rt::option result_code( btrt_result_code, (
530 Строка реализации — rt::description = "Disables test modules's result code generation.",
531 Строка реализации — rt::env_var = "BOOST_TEST_RESULT_CODE",
532 Строка реализации — rt::default_value = true,
533 Строка реализации — rt::help = "The 'no' argument value for the parameter " + btrt_result_code + " instructs the "
534 Строка реализации — "framework to always return zero result code. This can be used for test programs "
535 Строка реализации — "executed within IDE. By default this parameter has value 'yes'."
536 Строка реализации — ));
538 Строка реализации — result_code.add_cla_id( "--", btrt_result_code, "=", true );
539 Строка реализации — result_code.add_cla_id( "-", "c", " " );
540 Строка реализации — store.add( result_code );
544 Строка реализации — rt::parameter<std::string,rt::REPEATABLE_PARAM> tests_to_run( btrt_run_filters, (
545 Строка реализации — rt::description = "Filters which tests to execute.",
546 Строка реализации — rt::env_var = "BOOST_TEST_RUN_FILTERS",
547 Строка реализации — rt::value_hint = "<test unit filter>",
548 Строка реализации — rt::help = "Filters which test units to execute. "
549 Строка реализации — "The framework supports both 'selection filters', which allow to select "
550 Строка реализации — "which test units to enable from the set of available test units, and 'disabler "
551 Строка реализации — "filters', which allow to disable some test units. Boost.test also supports "
552 Строка реализации — "enabling/disabling test units at compile time. These settings identify the default "
553 Строка реализации — "set of test units to run. Parameter " + btrt_run_filters + " is used to change this default. "
554 Строка реализации — "This parameter is repeatable, so you can specify more than one filter if necessary."
555 Строка реализации — ));
557 Строка реализации — tests_to_run.add_cla_id( "--", btrt_run_filters, "=" );
558 Строка реализации — tests_to_run.add_cla_id( "-", "t", " " );
559 Строка реализации — store.add( tests_to_run );
563 Строка реализации — rt::option save_test_pattern( btrt_save_test_pattern, (
564 Строка реализации — rt::description = "Allows to switch between saving or matching test pattern file.",
565 Строка реализации — rt::env_var = "BOOST_TEST_SAVE_PATTERN",
566 Строка реализации — rt::help = "Parameter " + btrt_save_test_pattern + " facilitates switching mode of operation for "
567 Строка реализации — "testing output streams.\n\nThis parameter serves no particular purpose within the "
568 Строка реализации — "framework itself. It can be used by test modules relying on output_test_stream to "
569 Строка реализации — "implement testing logic. Default mode is 'match' (false)."
570 Строка реализации — ));
572 Строка реализации — save_test_pattern.add_cla_id( "--", btrt_save_test_pattern, "=" );
573 Строка реализации — store.add( save_test_pattern );
577 Строка реализации — rt::option show_progress( btrt_show_progress, (
578 Строка реализации — rt::description = "Turns on progress display.",
579 Строка реализации — rt::env_var = "BOOST_TEST_SHOW_PROGRESS",
580 Строка реализации — rt::help = "Instructs the framework to display the progress of the tests. "
581 Строка реализации — "This feature is turned off by default."
582 Строка реализации — ));
584 Строка реализации — show_progress.add_cla_id( "--", btrt_show_progress, "=" );
585 Строка реализации — show_progress.add_cla_id( "-", "p", " " );
586 Строка реализации — store.add( show_progress );
590 Строка реализации — rt::option use_alt_stack( btrt_use_alt_stack, (
591 Строка реализации — rt::description = "Turns on/off usage of an alternative stack for signal handling.",
592 Строка реализации — rt::env_var = "BOOST_TEST_USE_ALT_STACK",
593 Строка реализации — rt::default_value = true,
594 Строка реализации — rt::help = "Instructs the framework to use an alternative "
595 Строка реализации — "stack for operating system's signals handling (on platforms where this is supported). "
596 Строка реализации — "The feature is enabled by default, but can be disabled using this command line switch."
597 Строка реализации — ));
599 Строка реализации — use_alt_stack.add_cla_id( "--", btrt_use_alt_stack, "=", true );
600 Строка реализации — store.add( use_alt_stack );
604 Строка реализации — rt::option wait_for_debugger( btrt_wait_for_debugger, (
605 Строка реализации — rt::description = "Forces test module to wait for button to be pressed before starting test run.",
606 Строка реализации — rt::env_var = "BOOST_TEST_WAIT_FOR_DEBUGGER",
607 Строка реализации — rt::help = "Instructs the framework to pause before starting "
608 Строка реализации — "test units execution, so that you can attach a debugger to the test module process. "
609 Строка реализации — "This feature is turned off by default."
610 Строка реализации — ));
612 Строка реализации — wait_for_debugger.add_cla_id( "--", btrt_wait_for_debugger, "=" );
613 Строка реализации — wait_for_debugger.add_cla_id( "-", "w", " " );
614 Строка реализации — store.add( wait_for_debugger );
618 Строка реализации — rt::parameter<std::string> help( btrt_help, (
619 Строка реализации — rt::description = "Help for framework parameters.",
620 Строка реализации — rt::optional_value = std::string(),
621 Строка реализации — rt::value_hint = "<parameter name>",
622 Строка реализации — rt::help = "Displays help on the framework's parameters. "
623 Строка реализации — "The parameter accepts an optional argument value. If present, an argument value is "
624 Строка реализации — "interpreted as a parameter name (name guessing works as well, so for example "
625 Строка реализации — "'--help=rand' displays help on the parameter 'random'). If the parameter name is unknown "
626 Строка реализации — "or ambiguous error is reported. If argument value is absent, a summary of all "
627 Строка реализации — "framework's parameter is displayed."
628 Строка реализации — ));
629 Строка реализации — help.add_cla_id( "--", btrt_help, "=" );
630 Строка реализации — store.add( help );
634 Строка реализации — rt::option usage( btrt_usage, (
635 Строка реализации — rt::description = "Short message explaining usage of Boost.Test parameters."
636 Строка реализации — ));
637 Строка реализации — usage.add_cla_id( "-", "?", " " );
638 Строка реализации — store.add( usage );
642 Строка реализации — rt::option version( btrt_version, (
643 Строка реализации — rt::description = "Prints Boost.Test version and exits."
644 Строка реализации — ));
645 Строка реализации — version.add_cla_id( "--", btrt_version, " " );
646 Строка реализации — store.add( version );
```

<a id="sym-1755684"></a>

## boost::unit_test::runtime_config::__anon4fe34b030111::register_parameters::__anon4fe34b030202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_parameters.ipp, строка 133 · function

```
boost::unit_test::runtime_config::__anon4fe34b030111::register_parameters::__anon4fe34b030202(rt::cstring)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — []
134 Вызывает BOOST_TEST_SETUP_ASSERT( false, "parameter break_exec_path is disabled in this release" )
```

<a id="sym-1755685"></a>

## boost::unit_test::runtime_config::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_parameters.ipp, строка 657 · function

```
void boost::unit_test::runtime_config::init(int & argc,char ** argv)
```

AST с фрагментами · строки 657–745

```
659 Объявляет — shared_ptr<rt::cla::parser> parser;
661 Операция — BOOST_TEST_I_TRY { // Initialize parameters list if( s_parameters_store.is_empty() ) register_parameters( s_parameters_store )
667 Вызывает s_arguments_store.clear()
670 Вызывает parser.reset( new rt::cla::parser( s_parameters_store, (rt::end_of_params = "--", rt::negation_prefix = "no_") )
671 Записывает в argc значение parser->parse( argc, argv, s_arguments_store )
674 Вызывает rt::env::fetch_absent( s_parameters_store, s_arguments_store )
677 Вызывает rt::finalize_arguments( s_parameters_store, s_arguments_store )
680 Объявляет — bool use_color = true;
681 Если ( s_arguments_store.has(btrt_color_output ) )
682   Записывает в use_color значение runtime_config::get<bool>(runtime_config::btrt_color_output)
686 Если ( runtime_config::get<bool>( btrt_version ) )
687   Вызывает parser->version( std::cerr )
688   Вызывает BOOST_TEST_I_THROW( framework::nothing_to_test( boost::exit_success ) )
690 Иначе
690   Если ( runtime_config::get<bool>( btrt_usage ) )
691     Вызывает parser->usage( std::cerr, runtime::cstring(), use_color )
692     Вызывает BOOST_TEST_I_THROW( framework::nothing_to_test( boost::exit_success ) )
694   Иначе
694     Если ( s_arguments_store.has( btrt_help ) )
695       Вызывает parser->help(std::cerr, s_parameters_store, runtime_config::get<std::string>( btrt_help ), use_color )
699       Вызывает BOOST_TEST_I_THROW( framework::nothing_to_test( boost::exit_success ) )
703 Если ( s_arguments_store.has( btrt_output_format ) )
704   Объявляет — unit_test::output_format of = s_arguments_store.get<unit_test::output_format>( btrt_output_format );
705   Вызывает s_arguments_store.set( btrt_report_format, of )
706   Вызывает s_arguments_store.set( btrt_log_format, of )
```

<a id="sym-1755686"></a>

## boost::unit_test::runtime_config::argument_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_parameters.ipp, строка 750 · function

```
rt::arguments_store const & boost::unit_test::runtime_config::argument_store()
```

AST · строки 750–753

```
752 Возвращает s_arguments_store
```

<a id="sym-1755687"></a>

## boost::unit_test::runtime_config::save_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/unit_test_parameters.ipp, строка 758 · function

```
bool boost::unit_test::runtime_config::save_pattern()
```

AST · строки 758–761

```
760 Возвращает runtime_config::get<bool>( btrt_save_test_pattern )
```

<a id="sym-1755688"></a>

## boost::unit_test::output::tu_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 40 · function

```
const_string boost::unit_test::output::tu_type_name(test_unit const & tu)
```

AST · строки 40–43

```
42 Возвращает tu.p_type == TUT_CASE ? "TestCase" : "TestSuite"
```

<a id="sym-1755689"></a>

## boost::unit_test::output::xml_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 50 · function

```
void boost::unit_test::output::xml_log_formatter::log_start(std::ostream & ostr,counter_t)
```

AST · строки 50–53

```
52 Операция — ostr << "<TestLog>"
```

<a id="sym-1755690"></a>

## boost::unit_test::output::xml_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 58 · function

```
void boost::unit_test::output::xml_log_formatter::log_finish(std::ostream & ostr)
```

AST · строки 58–61

```
60 Операция — ostr << "</TestLog>"
```

<a id="sym-1755691"></a>

## boost::unit_test::output::xml_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 66 · function

```
void boost::unit_test::output::xml_log_formatter::log_build_info(std::ostream & ostr,bool log_build_info)
```

AST · строки 66–78

```
68 Если ( log_build_info )
69   Операция — ostr << "<BuildInfo" << " platform" << utils::attr_value() << BOOST_PLATFORM << " compiler" << utils::attr_value() << BOOST_COMPILER << " stl" << utils::attr_value() << BOOST_STDLIB << " boost=\"" << BOOST_VERSION/100000 << "." << BOOST_VERSION/100 % 1000 << "." << BOOST_VERSION % 100 << '\"' << "/>"
```

<a id="sym-1755692"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 83 · function

```
void boost::unit_test::output::xml_log_formatter::test_unit_start(std::ostream & ostr,test_unit const & tu)
```

AST · строки 83–92

```
85 Операция — ostr << "<" << tu_type_name( tu ) << " name" << utils::attr_value() << tu.p_name.get()
87 Если ( !tu.p_file_name.empty() )
88   Операция — ostr << BOOST_TEST_L( " file" ) << utils::attr_value() << tu.p_file_name << BOOST_TEST_L( " line" ) << utils::attr_value() << tu.p_line_num
91 Операция — ostr << ">"
```

<a id="sym-1755693"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 97 · function

```
void boost::unit_test::output::xml_log_formatter::test_unit_finish(std::ostream & ostr,test_unit const & tu,unsigned long elapsed)
```

AST · строки 97–103

```
99 Если ( tu.p_type == TUT_CASE )
100   Операция — ostr << "<TestingTime>" << elapsed << "</TestingTime>"
102 Операция — ostr << "</" << tu_type_name( tu ) << ">"
```

<a id="sym-1755694"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 108 · function

```
void boost::unit_test::output::xml_log_formatter::test_unit_skipped(std::ostream & ostr,test_unit const & tu,const_string reason)
```

AST · строки 108–115

```
110 Операция — ostr << "<" << tu_type_name( tu ) << " name" << utils::attr_value() << tu.p_name.get() << " skipped" << utils::attr_value() << "yes" << " reason" << utils::attr_value() << reason << "/>"
```

<a id="sym-1755695"></a>

## boost::unit_test::output::xml_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 120 · function

```
void boost::unit_test::output::xml_log_formatter::log_exception_start(std::ostream & ostr,log_checkpoint_data const & checkpoint_data,execution_exception const & ex)
```

AST · строки 120–139

```
122 Объявляет — execution_exception::location const& loc = ex.where();
124 Операция — ostr << "<Exception file" << utils::attr_value() << loc.m_file_name << " line" << utils::attr_value() << loc.m_line_num
127 Если ( !loc.m_function.is_empty() )
128   Операция — ostr << " function" << utils::attr_value() << loc.m_function
130 Операция — ostr << ">" << utils::cdata() << ex.what()
132 Если ( !checkpoint_data.m_file_name.is_empty() )
133   Операция — ostr << "<LastCheckpoint file" << utils::attr_value() << checkpoint_data.m_file_name << " line" << utils::attr_value() << checkpoint_data.m_line_num << ">" << utils::cdata() << checkpoint_data.m_message << "</LastCheckpoint>"
```

<a id="sym-1755696"></a>

## boost::unit_test::output::xml_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 144 · function

```
void boost::unit_test::output::xml_log_formatter::log_exception_finish(std::ostream & ostr)
```

AST · строки 144–147

```
146 Операция — ostr << "</Exception>"
```

<a id="sym-1755697"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 152 · function

```
void boost::unit_test::output::xml_log_formatter::log_entry_start(std::ostream & ostr,log_entry_data const & entry_data,log_entry_types let)
```

AST · строки 152–163

```
154 Объявляет — static literal_string xml_tags[] = { "Info", "Message", "Warning", "Error", "FatalError" };
156 Записывает в m_curr_tag значение xml_tags[let]
157 Операция — ostr << '<' << m_curr_tag << BOOST_TEST_L( " file" ) << utils::attr_value() << entry_data.m_file_name << BOOST_TEST_L( " line" ) << utils::attr_value() << entry_data.m_line_num << BOOST_TEST_L( "><![CDATA[" )
162 Записывает в m_value_closed значение false
```

<a id="sym-1755698"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 168 · function

```
void boost::unit_test::output::xml_log_formatter::log_entry_value(std::ostream & ostr,const_string value)
```

Передаёт управление utils::print_escaped_cdata с аргументами  ostr, value . Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает utils::print_escaped_cdata( ostr, value )
```

<a id="sym-1755699"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 176 · function

```
void boost::unit_test::output::xml_log_formatter::log_entry_finish(std::ostream & ostr)
```

AST · строки 176–186

```
178 Если ( !m_value_closed )
179   Операция — ostr << BOOST_TEST_L( "]]>" )
180   Записывает в m_value_closed значение true
183 Операция — ostr << BOOST_TEST_L( "</" ) << m_curr_tag << BOOST_TEST_L( ">" )
185 Вызывает m_curr_tag.clear()
```

<a id="sym-1755700"></a>

## boost::unit_test::output::xml_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 191 · function

```
void boost::unit_test::output::xml_log_formatter::entry_context_start(std::ostream & ostr,log_level)
```

AST · строки 191–199

```
193 Если ( !m_value_closed )
194   Операция — ostr << BOOST_TEST_L( "]]>" )
195   Записывает в m_value_closed значение true
198 Операция — ostr << BOOST_TEST_L( "<Context>" )
```

<a id="sym-1755701"></a>

## boost::unit_test::output::xml_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 204 · function

```
void boost::unit_test::output::xml_log_formatter::entry_context_finish(std::ostream & ostr,log_level)
```

AST · строки 204–207

```
206 Операция — ostr << BOOST_TEST_L( "</Context>" )
```

<a id="sym-1755702"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_log_formatter.ipp, строка 212 · function

```
void boost::unit_test::output::xml_log_formatter::log_entry_context(std::ostream & ostr,log_level,const_string context_descr)
```

AST · строки 212–215

```
214 Операция — ostr << BOOST_TEST_L( "<Frame>" ) << utils::cdata() << context_descr << BOOST_TEST_L( "</Frame>" )
```

<a id="sym-1755703"></a>

## boost::unit_test::output::xml_report_formatter::results_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_report_formatter.ipp, строка 35 · function

```
void boost::unit_test::output::xml_report_formatter::results_report_start(std::ostream & ostr)
```

AST · строки 35–38

```
37 Операция — ostr << "<TestResult>"
```

<a id="sym-1755704"></a>

## boost::unit_test::output::xml_report_formatter::results_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_report_formatter.ipp, строка 43 · function

```
void boost::unit_test::output::xml_report_formatter::results_report_finish(std::ostream & ostr)
```

AST · строки 43–46

```
45 Операция — ostr << "</TestResult>"
```

<a id="sym-1755705"></a>

## boost::unit_test::output::xml_report_formatter::test_unit_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_report_formatter.ipp, строка 52 · function

```
void boost::unit_test::output::xml_report_formatter::test_unit_report_start(test_unit const & tu,std::ostream & ostr)
```

AST · строки 52–90

```
54 Объявляет — test_results const& tr = results_collector.results( tu.p_id );
56 Объявляет — const_string descr;
58 Если ( tr.passed() )
59   Записывает в descr значение "passed"
60 Иначе
60   Если ( tr.p_skipped )
61     Записывает в descr значение "skipped"
62   Иначе
62     Если ( tr.p_timed_out )
63       Записывает в descr значение "timed-out"
64     Иначе
64       Если ( tr.p_aborted )
65         Записывает в descr значение "aborted"
66       Иначе
67         Записывает в descr значение "failed"
69 Операция — ostr << '<' << ( tu.p_type == TUT_CASE ? "TestCase" : "TestSuite" ) << " name" << utils::attr_value() << tu.p_name.get() << " result" << utils::attr_value() << descr << " assertions_passed" << utils::attr_value() << tr.p_assertions_passed << " assertions_failed" << utils::attr_value() << tr.p_assertions_failed << " warnings_failed" << utils::attr_value() << tr.p_warnings_failed << " expected_failures" << utils::attr_value() << tr.p_expected_failures
78 Если ( tu.p_type == TUT_SUITE )
79   Операция — ostr << " test_cases_passed" << utils::attr_value() << tr.p_test_cases_passed << " test_cases_passed_with_warnings" << utils::attr_value() << tr.p_test_cases_warned << " test_cases_failed" << utils::attr_value() << tr.p_test_cases_failed << " test_cases_skipped" << utils::attr_value() << tr.p_test_cases_skipped << " test_cases_aborted" << utils::attr_value() << tr.p_test_cases_aborted << " test_cases_timed_out" << utils::attr_value() << tr.p_test_cases_timed_out << " test_suites_timed_out"<< utils::attr_value() << tr.p_test_suites_timed_out
89 Операция — ostr << '>'
```

<a id="sym-1755706"></a>

## boost::unit_test::output::xml_report_formatter::test_unit_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_report_formatter.ipp, строка 95 · function

```
void boost::unit_test::output::xml_report_formatter::test_unit_report_finish(test_unit const & tu,std::ostream & ostr)
```

AST · строки 95–98

```
97 Операция — ostr << "</" << ( tu.p_type == TUT_CASE ? "TestCase" : "TestSuite" ) << '>'
```

<a id="sym-1755707"></a>

## boost::unit_test::output::xml_report_formatter::do_confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/impl/xml_report_formatter.ipp, строка 103 · function

```
void boost::unit_test::output::xml_report_formatter::do_confirmation_report(test_unit const & tu,std::ostream & ostr)
```

AST · строки 103–107

```
105 Вызывает test_unit_report_start( tu, ostr )
106 Вызывает test_unit_report_finish( tu, ostr )
```

<a id="sym-1755708"></a>

## test_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 76 · prototype

```
test_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1638.md#sym-1637236)

<a id="sym-1755709"></a>

## boost::minimal_test::errors_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 83 · function

```
unit_test::counter_t & boost::minimal_test::errors_counter()
```

Границы Ctags · строки 83–83

```
83 Объявляет — static unit_test::counter_t ec = 0;
83 Возвращает ec
```

<a id="sym-1755710"></a>

## boost::minimal_test::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 86 · function

```
void boost::minimal_test::report_error(const char * msg,const char * file,int line,const_string func_name,bool is_msg=false)
```

AST · строки 86–100

```
88 Операция — ++errors_counter()
89 Операция — std::cerr << file << "(" << line << "): "
91 Если ( is_msg )
92   Операция — std::cerr << msg
93 Иначе
94   Операция — std::cerr << "test " << msg << " failed"
96 Если ( func_name != "(unknown)" )
97   Операция — std::cerr << " in function: '" << func_name << "'"
99 Операция — std::cerr << std::endl
```

<a id="sym-1755711"></a>

## boost::minimal_test::report_critical_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 103 · function

```
void boost::minimal_test::report_critical_error(const char * msg,const char * file,int line,const_string func_name,bool is_msg=false)
```

AST · строки 103–108

```
105 Вызывает report_error( msg, file, line, func_name, is_msg )
107 Выбрасывает исключение — throw boost::execution_aborted();
```

<a id="sym-1755712"></a>

## boost::minimal_test::caller::caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 113 · function

```
boost::minimal_test::caller::caller(int argc,char ** argv)
```

AST · строки 113–114

```
114 Инициализирует — : m_argc( argc ), m_argv( argv )
114 Пустое тело функции.
```

<a id="sym-1755713"></a>

## boost::minimal_test::caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 117 · function

```
int boost::minimal_test::caller::operator ()()
```

Возвращает результат test_main с аргументами  m_argc, m_argv . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает test_main( m_argc, m_argv )
```

<a id="sym-1755714"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/minimal.hpp, строка 130 · function

```
int BOOST_TEST_CALL_DECL main(int argc,char * argv[])
```

AST · строки 130–156

```
132 Объявляет — using namespace boost::minimal_test;
134 Защищённый блок — try
135   Объявляет — ::boost::execution_monitor ex_mon;
136   Объявляет — int run_result = ex_mon.execute( caller( argc, argv ) );
138   Вызывает BOOST_CHECK( run_result == 0 || run_result == boost::exit_success )
140   Обработчик исключения — catch( boost::execution_exception const& exex )
141     Если ( exex.code() != boost::execution_exception::no_error )
142       Вызывает BOOST_ERROR( (std::string( "exception \"" ) + exex.what() + "\" caught").c_str() )
143     Операция — std::cerr << "\n**** Testing aborted."
146 Если ( boost::minimal_test::errors_counter() != 0 )
147   Операция — std::cerr << "\n**** " << errors_counter() << " error" << (errors_counter() > 1 ? "s" : "" ) << " detected\n"
150   Возвращает boost::exit_test_failure
153 Операция — std::cout << "\n**** no errors detected\n"
155 Возвращает boost::exit_success
```

<a id="sym-1755715"></a>

## boost::unit_test::output::compiler_log_formatter::compiler_log_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 36 · function

```
boost::unit_test::output::compiler_log_formatter::compiler_log_formatter()
```

AST · строки 36–36

```
36 Инициализирует — : m_color_output( false ), m_color_state()
36 Пустое тело функции.
```

<a id="sym-1755716"></a>

## boost::unit_test::output::compiler_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 39 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_start(std::ostream &,counter_t test_cases_amount)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755267)

Комментарий исходника

```
Formatter interface
```

<a id="sym-1755717"></a>

## boost::unit_test::output::compiler_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 40 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755268)

<a id="sym-1755718"></a>

## boost::unit_test::output::compiler_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 41 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_build_info(std::ostream &,bool)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755269)

<a id="sym-1755719"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 43 · prototype

```
void boost::unit_test::output::compiler_log_formatter::test_unit_start(std::ostream &,test_unit const & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755270)

<a id="sym-1755720"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 44 · prototype

```
void boost::unit_test::output::compiler_log_formatter::test_unit_finish(std::ostream &,test_unit const & tu,unsigned long elapsed)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755271)

<a id="sym-1755721"></a>

## boost::unit_test::output::compiler_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 45 · prototype

```
void boost::unit_test::output::compiler_log_formatter::test_unit_skipped(std::ostream &,test_unit const & tu,const_string reason)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755272)

<a id="sym-1755722"></a>

## boost::unit_test::output::compiler_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 47 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_exception_start(std::ostream &,log_checkpoint_data const &,execution_exception const & ex)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755273)

<a id="sym-1755723"></a>

## boost::unit_test::output::compiler_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 48 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_exception_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755274)

<a id="sym-1755724"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 50 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_entry_start(std::ostream &,log_entry_data const &,log_entry_types let)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755275)

<a id="sym-1755725"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 51 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_entry_value(std::ostream &,const_string value)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755276)

<a id="sym-1755726"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 52 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_entry_value(std::ostream &,lazy_ostream const & value)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755277)

<a id="sym-1755727"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 53 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_entry_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755278)

<a id="sym-1755728"></a>

## boost::unit_test::output::compiler_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 55 · prototype

```
void boost::unit_test::output::compiler_log_formatter::entry_context_start(std::ostream &,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755280)

<a id="sym-1755729"></a>

## boost::unit_test::output::compiler_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 56 · prototype

```
void boost::unit_test::output::compiler_log_formatter::log_entry_context(std::ostream &,log_level l,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755282)

<a id="sym-1755730"></a>

## boost::unit_test::output::compiler_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 57 · prototype

```
void boost::unit_test::output::compiler_log_formatter::entry_context_finish(std::ostream &,log_level l)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755281)

<a id="sym-1755731"></a>

## boost::unit_test::output::compiler_log_formatter::print_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/compiler_log_formatter.hpp, строка 60 · prototype

```
void boost::unit_test::output::compiler_log_formatter::print_prefix(std::ostream &,const_string file,std::size_t line)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755279)

<a id="sym-1755732"></a>

## boost::unit_test::output::junit_impl::junit_log_helper::assertion_entry::assertion_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 49 · function

```
boost::unit_test::output::junit_impl::junit_log_helper::assertion_entry::assertion_entry()
```

AST · строки 49–50

```
49 Инициализирует — : sealed(false)
50 Пустое тело функции.
```

<a id="sym-1755733"></a>

## boost::unit_test::output::junit_impl::junit_log_helper::junit_log_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 70 · function

```
boost::unit_test::output::junit_impl::junit_log_helper::junit_log_helper()
```

AST · строки 70–71

```
70 Инициализирует — : skipping(false)
71 Пустое тело функции.
```

<a id="sym-1755734"></a>

## boost::unit_test::output::junit_impl::junit_log_helper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 73 · function

```
void boost::unit_test::output::junit_impl::junit_log_helper::clear()
```

AST · строки 73–79

```
74 Вызывает assertion_entries.clear()
75 Вызывает system_out.clear()
76 Вызывает system_err.clear()
77 Вызывает skipping_reason.clear()
78 Записывает в skipping значение false
```

<a id="sym-1755735"></a>

## boost::unit_test::output::junit_log_formatter::junit_log_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 92 · function

```
boost::unit_test::output::junit_log_formatter::junit_log_formatter()
```

AST · строки 92–99

```
92 Инициализирует — : m_display_build_info(false)
97 Записывает в this->m_log_level значение log_successful_tests
98 Записывает в m_log_level_internal значение log_messages
```

<a id="sym-1755736"></a>

## boost::unit_test::output::junit_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 102 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_start(std::ostream &,counter_t test_cases_amount)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755462)

Комментарий исходника

```
Formatter interface
```

<a id="sym-1755737"></a>

## boost::unit_test::output::junit_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 103 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755478)

<a id="sym-1755738"></a>

## boost::unit_test::output::junit_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 104 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_build_info(std::ostream &,bool)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755479)

<a id="sym-1755739"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 106 · prototype

```
void boost::unit_test::output::junit_log_formatter::test_unit_start(std::ostream &,test_unit const & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755480)

<a id="sym-1755740"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 107 · prototype

```
void boost::unit_test::output::junit_log_formatter::test_unit_finish(std::ostream &,test_unit const & tu,unsigned long elapsed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755741"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 108 · prototype

```
void boost::unit_test::output::junit_log_formatter::test_unit_skipped(std::ostream &,test_unit const & tu,const_string reason)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755484)

<a id="sym-1755742"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 109 · prototype

```
void boost::unit_test::output::junit_log_formatter::test_unit_aborted(std::ostream & os,test_unit const & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755482)

<a id="sym-1755743"></a>

## boost::unit_test::output::junit_log_formatter::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 110 · prototype

```
void boost::unit_test::output::junit_log_formatter::test_unit_timed_out(std::ostream & os,test_unit const & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755483)

<a id="sym-1755744"></a>

## boost::unit_test::output::junit_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 112 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_exception_start(std::ostream &,log_checkpoint_data const &,execution_exception const & ex)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755485)

<a id="sym-1755745"></a>

## boost::unit_test::output::junit_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 113 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_exception_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755486)

<a id="sym-1755746"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 115 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_entry_start(std::ostream &,log_entry_data const &,log_entry_types let)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755487)

<a id="sym-1755747"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 118 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_entry_value(std::ostream &,const_string value)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755488)

<a id="sym-1755748"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 119 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_entry_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755489)

<a id="sym-1755749"></a>

## boost::unit_test::output::junit_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 121 · prototype

```
void boost::unit_test::output::junit_log_formatter::entry_context_start(std::ostream &,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755490)

<a id="sym-1755750"></a>

## boost::unit_test::output::junit_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 122 · prototype

```
void boost::unit_test::output::junit_log_formatter::log_entry_context(std::ostream &,log_level,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755492)

<a id="sym-1755751"></a>

## boost::unit_test::output::junit_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 123 · prototype

```
void boost::unit_test::output::junit_log_formatter::entry_context_finish(std::ostream &,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755491)

<a id="sym-1755752"></a>

## boost::unit_test::output::junit_log_formatter::set_log_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 126 · function

```
void boost::unit_test::output::junit_log_formatter::set_log_level(log_level ll)
```

AST · строки 126–134

```
128 Если (ll > log_successful_tests && ll < log_messages)
129   Записывает в ll значение log_successful_tests
130 Иначе
130   Если (ll > log_all_errors)
131     Записывает в ll значение log_all_errors
133 Записывает в this->m_log_level_internal значение ll
```

<a id="sym-1755753"></a>

## boost::unit_test::output::junit_log_formatter::get_default_stream_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 139 · prototype

```
std::string boost::unit_test::output::junit_log_formatter::get_default_stream_description() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755493)

Комментарий исходника

```
! Instead of a regular stream, returns a file name corresponding to
! the current master test suite. If the file already exists, adds an index
! to it.
```

<a id="sym-1755754"></a>

## boost::unit_test::output::junit_log_formatter::get_current_log_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/junit_log_formatter.hpp, строка 147 · function

```
junit_impl::junit_log_helper & boost::unit_test::output::junit_log_formatter::get_current_log_entry()
```

Границы Ctags · строки 147–152

```
148 Если (list_path_to_root.empty())
149   Возвращает runner_log_entry
150 Объявляет — map_trace_t::iterator it = map_tests.find(list_path_to_root.back());
151 Возвращает (it == map_tests.end() ? runner_log_entry : it->second)
```

<a id="sym-1755755"></a>

## boost::unit_test::output::plain_report_formatter::plain_report_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 36 · function

```
boost::unit_test::output::plain_report_formatter::plain_report_formatter()
```

AST · строки 36–36

```
36 Инициализирует — : m_indent( 0 ), m_color_output( false )
36 Пустое тело функции.
```

<a id="sym-1755756"></a>

## boost::unit_test::output::plain_report_formatter::results_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 39 · prototype

```
void boost::unit_test::output::plain_report_formatter::results_report_start(std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755496)

Комментарий исходника

```
Formatter interface
```

<a id="sym-1755757"></a>

## boost::unit_test::output::plain_report_formatter::results_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 40 · prototype

```
void boost::unit_test::output::plain_report_formatter::results_report_finish(std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755497)

<a id="sym-1755758"></a>

## boost::unit_test::output::plain_report_formatter::test_unit_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 42 · prototype

```
void boost::unit_test::output::plain_report_formatter::test_unit_report_start(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755498)

<a id="sym-1755759"></a>

## boost::unit_test::output::plain_report_formatter::test_unit_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 43 · prototype

```
void boost::unit_test::output::plain_report_formatter::test_unit_report_finish(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755499)

<a id="sym-1755760"></a>

## boost::unit_test::output::plain_report_formatter::do_confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/plain_report_formatter.hpp, строка 45 · prototype

```
void boost::unit_test::output::plain_report_formatter::do_confirmation_report(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755500)

<a id="sym-1755761"></a>

## boost::unit_test::output::xml_log_formatter::log_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 40 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_start(std::ostream &,counter_t test_cases_amount)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755689)

Комментарий исходника

```
Formatter interface
```

<a id="sym-1755762"></a>

## boost::unit_test::output::xml_log_formatter::log_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 41 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755690)

<a id="sym-1755763"></a>

## boost::unit_test::output::xml_log_formatter::log_build_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 42 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_build_info(std::ostream &,bool)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755691)

<a id="sym-1755764"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 44 · prototype

```
void boost::unit_test::output::xml_log_formatter::test_unit_start(std::ostream &,test_unit const & tu)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755692)

<a id="sym-1755765"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 45 · prototype

```
void boost::unit_test::output::xml_log_formatter::test_unit_finish(std::ostream &,test_unit const & tu,unsigned long elapsed)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755693)

<a id="sym-1755766"></a>

## boost::unit_test::output::xml_log_formatter::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 46 · prototype

```
void boost::unit_test::output::xml_log_formatter::test_unit_skipped(std::ostream &,test_unit const & tu,const_string reason)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755694)

<a id="sym-1755767"></a>

## boost::unit_test::output::xml_log_formatter::log_exception_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 48 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_exception_start(std::ostream &,log_checkpoint_data const &,execution_exception const & ex)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755695)

<a id="sym-1755768"></a>

## boost::unit_test::output::xml_log_formatter::log_exception_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 49 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_exception_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755696)

<a id="sym-1755769"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 51 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_entry_start(std::ostream &,log_entry_data const &,log_entry_types let)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755697)

<a id="sym-1755770"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 53 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_entry_value(std::ostream &,const_string value)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755698)

<a id="sym-1755771"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 54 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_entry_finish(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755699)

<a id="sym-1755772"></a>

## boost::unit_test::output::xml_log_formatter::entry_context_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 56 · prototype

```
void boost::unit_test::output::xml_log_formatter::entry_context_start(std::ostream &,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755700)

<a id="sym-1755773"></a>

## boost::unit_test::output::xml_log_formatter::log_entry_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 57 · prototype

```
void boost::unit_test::output::xml_log_formatter::log_entry_context(std::ostream &,log_level,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755702)

<a id="sym-1755774"></a>

## boost::unit_test::output::xml_log_formatter::entry_context_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_log_formatter.hpp, строка 58 · prototype

```
void boost::unit_test::output::xml_log_formatter::entry_context_finish(std::ostream &,log_level)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755701)

<a id="sym-1755775"></a>

## boost::unit_test::output::xml_report_formatter::results_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_report_formatter.hpp, строка 37 · prototype

```
void boost::unit_test::output::xml_report_formatter::results_report_start(std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755703)

Комментарий исходника

```
Formatter interface
```

<a id="sym-1755776"></a>

## boost::unit_test::output::xml_report_formatter::results_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_report_formatter.hpp, строка 38 · prototype

```
void boost::unit_test::output::xml_report_formatter::results_report_finish(std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755704)

<a id="sym-1755777"></a>

## boost::unit_test::output::xml_report_formatter::test_unit_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_report_formatter.hpp, строка 40 · prototype

```
void boost::unit_test::output::xml_report_formatter::test_unit_report_start(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755705)

<a id="sym-1755778"></a>

## boost::unit_test::output::xml_report_formatter::test_unit_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_report_formatter.hpp, строка 41 · prototype

```
void boost::unit_test::output::xml_report_formatter::test_unit_report_finish(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755706)

<a id="sym-1755779"></a>

## boost::unit_test::output::xml_report_formatter::do_confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/output/xml_report_formatter.hpp, строка 43 · prototype

```
void boost::unit_test::output::xml_report_formatter::do_confirmation_report(test_unit const &,std::ostream & ostr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755707)

<a id="sym-1755780"></a>

## boost::unit_test::ut_detail::param_test_case_generator::param_test_case_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 57 · function

```
boost::unit_test::ut_detail::param_test_case_generator::param_test_case_generator(boost::function<void (ParamType)> const & test_func,const_string tc_name,const_string tc_file,std::size_t tc_line,ParamIter par_begin,ParamIter par_end)
```

AST · строки 57–70

```
63 Инициализирует — : m_test_func( test_func ) , m_tc_name( ut_detail::normalize_test_case_name( tc_name ) ) , m_tc_file( tc_file ) , m_tc_line( tc_line ) , m_par_begin( par_begin ) , m_par_end( par_end ) , m_index( 0 )
70 Пустое тело функции.
```

<a id="sym-1755781"></a>

## boost::unit_test::ut_detail::param_test_case_generator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 72 · function

```
test_unit * boost::unit_test::ut_detail::param_test_case_generator::next() const
```

AST · строки 72–83

```
74 Если ( m_par_begin == m_par_end )
75   Возвращает (test_unit*)0
77 Объявляет — test_unit* res = new test_case( m_tc_name + "_" + utils::string_cast(m_index), m_tc_file, m_tc_line, boost::bind( m_test_func, *m_par_begin ) );
79 Операция — ++m_par_begin
80 Операция — ++m_index
82 Возвращает res
```

<a id="sym-1755782"></a>

## boost::unit_test::ut_detail::user_param_tc_method_invoker::user_param_tc_method_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 103 · function

```
boost::unit_test::ut_detail::user_param_tc_method_invoker::user_param_tc_method_invoker(shared_ptr<UserTestCase> inst,test_method test_method)
```

AST · строки 103–104

```
104 Инициализирует — : m_inst( inst ), m_test_method( test_method )
104 Пустое тело функции.
```

<a id="sym-1755783"></a>

## boost::unit_test::ut_detail::user_param_tc_method_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 106 · function

```
void boost::unit_test::ut_detail::user_param_tc_method_invoker::operator ()(ParamType p)
```

AST · строки 106–106

```
106 Вызывает ((*m_inst).*m_test_method)( p )
```

<a id="sym-1755784"></a>

## boost::unit_test::make_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 119 · function

```
ut_detail::param_test_case_generator<ParamType,ParamIter> boost::unit_test::make_test_case(boost::function<void (ParamType)> const & test_func,const_string tc_name,const_string tc_file,std::size_t tc_line,ParamIter par_begin,ParamIter par_end)
```

AST · строки 119–127

```
126 Возвращает ut_detail::param_test_case_generator<ParamType,ParamIter>( test_func, tc_name, tc_file, tc_line, par_begin, par_end )
```

<a id="sym-1755785"></a>

## boost::unit_test::make_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 134 · function

```
ut_detail::param_test_case_generator<BOOST_DEDUCED_TYPENAME remove_const<BOOST_DEDUCED_TYPENAME remove_reference<ParamType>::type>::type,ParamIter> boost::unit_test::make_test_case(void (* test_func)(ParamType),const_string tc_name,const_string tc_file,std::size_t tc_line,ParamIter par_begin,ParamIter par_end)
```

AST с фрагментами · строки 134–143

```
141 Операция — typedef BOOST_DEDUCED_TYPENAME remove_const<BOOST_DEDUCED_TYPENAME
141 Операция — remove_reference<ParamType>::type>::type param_value_type
142 Возвращает ut_detail::param_test_case_generator<param_value_type,ParamIter>( test_func, tc_name, tc_file, tc_line, par_begin, par_end )
```

<a id="sym-1755786"></a>

## boost::unit_test::make_test_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/parameterized_test.hpp, строка 150 · function

```
ut_detail::param_test_case_generator<BOOST_DEDUCED_TYPENAME remove_const<BOOST_DEDUCED_TYPENAME remove_reference<ParamType>::type>::type,ParamIter> boost::unit_test::make_test_case(void (UserTestCase::* test_method)(ParamType),const_string tc_name,const_string tc_file,std::size_t tc_line,boost::shared_ptr<UserTestCase> const & user_test_case,ParamIter par_begin,ParamIter par_end)
```

AST с фрагментами · строки 150–166

```
158 Операция — typedef BOOST_DEDUCED_TYPENAME remove_const<BOOST_DEDUCED_TYPENAME
158 Операция — remove_reference<ParamType>::type>::type param_value_type
159 Возвращает ut_detail::param_test_case_generator<param_value_type,ParamIter>( ut_detail::user_param_tc_method_invoker<UserTestCase,ParamType>( user_test_case, test_method ), tc_name, tc_file, tc_line, par_begin, par_end )
```

<a id="sym-1755787"></a>

## boost::prg_exec_monitor_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/prg_exec_monitor.hpp, строка 59 · prototype

```
int BOOST_TEST_DECL boost::prg_exec_monitor_main(int (* cpp_main)(int argc,char * argv[]),int argc,char * argv[])
```

[Разбор связанной реализации](symbols-1756.md#sym-1755285)

Комментарий исходника

```
@brief Wrapper around the main function

Call this routine instead of your own main body implementation directly. This routine impements all the monitoring
functionality. THe monitor behavior is configurable by using the environment variable BOOST_TEST_CATCH_SYSTEM_ERRORS.
If set to string value "no", the monitor will not attempt to catch system errors (signals)
@param[in] cpp_main main function body. Should have the same signature as regular main function
@param[in] argc, argv command line arguments
```

<a id="sym-1755788"></a>

## cpp_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/prg_exec_monitor.hpp, строка 70 · prototype

```
int cpp_main(int argc,char * argv[])
```

Употребления имени в той же области · [строка 23](symbols-1638.md#sym-1637234)

Комментарий исходника

```
prototype for user's cpp_main()
```

<a id="sym-1755789"></a>

## main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/prg_exec_monitor.hpp, строка 73 · function

```
int BOOST_TEST_CALL_DECL main(int argc,char * argv[])
```

AST · строки 73–76

```
75 Возвращает ::boost::prg_exec_monitor_main( &cpp_main, argc, argv )
```

<a id="sym-1755790"></a>

## boost::unit_test::progress_monitor_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 37 · prototype

```
void boost::unit_test::progress_monitor_t::test_start(counter_t test_cases_amount,test_unit_id)
```

Комментарий исходника

```
@name Test observer interface
@{
```

<a id="sym-1755791"></a>

## boost::unit_test::progress_monitor_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 38 · prototype

```
void boost::unit_test::progress_monitor_t::test_aborted()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755509)

<a id="sym-1755792"></a>

## boost::unit_test::progress_monitor_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 40 · prototype

```
void boost::unit_test::progress_monitor_t::test_unit_finish(test_unit const &,unsigned long)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755510)

<a id="sym-1755793"></a>

## boost::unit_test::progress_monitor_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 41 · prototype

```
void boost::unit_test::progress_monitor_t::test_unit_skipped(test_unit const &,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755511)

<a id="sym-1755794"></a>

## boost::unit_test::progress_monitor_t::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 43 · function

```
int boost::unit_test::progress_monitor_t::priority()
```

Границы Ctags · строки 43–43

```
43 Возвращает 4
```

<a id="sym-1755795"></a>

## boost::unit_test::progress_monitor_t::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/progress_monitor.hpp, строка 48 · prototype

```
void boost::unit_test::progress_monitor_t::set_stream(std::ostream &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755512)

Комментарий исходника

```
@name Configuration
@{
```

<a id="sym-1755796"></a>

## boost::unit_test::__anon8b5c22270111::first_failed_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 41 · function

```
void boost::unit_test::__anon8b5c22270111::first_failed_assertion()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1755797"></a>

## boost::unit_test::test_results::test_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 54 · prototype

```
boost::unit_test::test_results::test_results()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755513)

<a id="sym-1755798"></a>

## boost::unit_test::test_results::passed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 83 · prototype

```
bool boost::unit_test::test_results::passed() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755514)

Комментарий исходника

```
Returns true if test unit passed
```

<a id="sym-1755799"></a>

## boost::unit_test::test_results::skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 89 · prototype

```
bool boost::unit_test::test_results::skipped() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755516)

Комментарий исходника

```
Returns true if test unit skipped

For test suites, this indicates if the test suite itself has been marked as
skipped, and not if the test suite contains any skipped test.
```

<a id="sym-1755800"></a>

## boost::unit_test::test_results::aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 92 · prototype

```
bool boost::unit_test::test_results::aborted() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755515)

Комментарий исходника

```
Returns true if the test unit was aborted (hard failure)
```

<a id="sym-1755801"></a>

## boost::unit_test::test_results::result_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 102 · prototype

```
int boost::unit_test::test_results::result_code() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755517)

Комментарий исходника

```
Produces result code for the test unit execution

This methhod return one of the result codes defined in @c boost/cstdlib.hpp
@returns
- @c boost::exit_success on success,
- @c boost::exit_exception_failure in case test unit
was aborted for any reason (including uncaught exception)
- and @c boost::exit_test_failure otherwise
```

<a id="sym-1755802"></a>

## boost::unit_test::test_results::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 107 · prototype

```
void boost::unit_test::test_results::operator +=(test_results const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755518)

Комментарий исходника

```
! Combines the results of the current instance with another
!
! Only the counters are updated and the @c p_aborted and @c p_skipped are left unchanged.
```

<a id="sym-1755803"></a>

## boost::unit_test::test_results::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 110 · prototype

```
void boost::unit_test::test_results::clear()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755519)

Комментарий исходника

```
! Resets the current state of the result
```

<a id="sym-1755804"></a>

## boost::unit_test::results_collector_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 124 · prototype

```
void boost::unit_test::results_collector_t::test_start(counter_t,test_unit_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755805"></a>

## boost::unit_test::results_collector_t::test_unit_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 126 · prototype

```
void boost::unit_test::results_collector_t::test_unit_start(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755524)

<a id="sym-1755806"></a>

## boost::unit_test::results_collector_t::test_unit_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 127 · prototype

```
void boost::unit_test::results_collector_t::test_unit_finish(test_unit const &,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755807"></a>

## boost::unit_test::results_collector_t::test_unit_skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 128 · prototype

```
void boost::unit_test::results_collector_t::test_unit_skipped(test_unit const &,const_string)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755529)

<a id="sym-1755808"></a>

## boost::unit_test::results_collector_t::test_unit_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 129 · prototype

```
void boost::unit_test::results_collector_t::test_unit_aborted(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755533)

<a id="sym-1755809"></a>

## boost::unit_test::results_collector_t::test_unit_timed_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 130 · prototype

```
void boost::unit_test::results_collector_t::test_unit_timed_out(test_unit const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755530)

<a id="sym-1755810"></a>

## boost::unit_test::results_collector_t::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 132 · prototype

```
void boost::unit_test::results_collector_t::assertion_result(unit_test::assertion_result)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755531)

<a id="sym-1755811"></a>

## boost::unit_test::results_collector_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 133 · prototype

```
void boost::unit_test::results_collector_t::exception_caught(execution_exception const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755532)

<a id="sym-1755812"></a>

## boost::unit_test::results_collector_t::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 135 · function

```
int boost::unit_test::results_collector_t::priority()
```

Границы Ctags · строки 135–135

```
135 Возвращает 3
```

<a id="sym-1755813"></a>

## boost::unit_test::results_collector_t::results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_collector.hpp, строка 140 · prototype

```
test_results const & boost::unit_test::results_collector_t::results(test_unit_id tu_id) const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755534)

Комментарий исходника

```
Results access per test unit

@param[in] tu_id id of a test unit
```

<a id="sym-1755814"></a>

## boost::unit_test::results_reporter::format::~format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 46 · function

```
boost::unit_test::results_reporter::format::~format()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1755815"></a>

## boost::unit_test::results_reporter::format::results_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 48 · prototype

```
void boost::unit_test::results_reporter::format::results_report_start(std::ostream & ostr)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755816"></a>

## boost::unit_test::results_reporter::format::results_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 49 · prototype

```
void boost::unit_test::results_reporter::format::results_report_finish(std::ostream & ostr)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755817"></a>

## boost::unit_test::results_reporter::format::test_unit_report_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 51 · prototype

```
void boost::unit_test::results_reporter::format::test_unit_report_start(test_unit const &,std::ostream & ostr)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755818"></a>

## boost::unit_test::results_reporter::format::test_unit_report_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 52 · prototype

```
void boost::unit_test::results_reporter::format::test_unit_report_finish(test_unit const &,std::ostream & ostr)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755819"></a>

## boost::unit_test::results_reporter::format::do_confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 54 · prototype

```
void boost::unit_test::results_reporter::format::do_confirmation_report(test_unit const &,std::ostream & ostr)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1755820"></a>

## boost::unit_test::results_reporter::set_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 73 · prototype

```
BOOST_TEST_DECL void boost::unit_test::results_reporter::set_level(report_level l)
```

Комментарий исходника

```
There are only four possible levels for results report:
- confirmation report (boost::unit_test::CONFIRMATION_REPORT). This report level only produces short confirmation
message about test module pass/fail status
- short report (boost::unit_test::SHORT_REPORT). This report level produces short summary report for failed/passed
assertions and test units.
- detailed report (boost::unit_test::DETAILED_REPORT). This report level produces detailed report per test unit for
passed/failed assertions and uncaught exceptions
- no report (boost::unit_test::NO_REPORT). This report level produces no results report. This is used for test modules
running as part of some kind of continues integration framework
@param[in] l report level
```

<a id="sym-1755821"></a>

## boost::unit_test::results_reporter::set_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 79 · prototype

```
BOOST_TEST_DECL void boost::unit_test::results_reporter::set_stream(std::ostream &)
```

Комментарий исходника

```
By default std::cerr is used. Use this function to set a different stream. The framework
refers to the stream by reference, so you need to make sure the stream object lifetime exceeds the testing main scope.
```

<a id="sym-1755822"></a>

## boost::unit_test::results_reporter::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 87 · prototype

```
BOOST_TEST_DECL void boost::unit_test::results_reporter::set_format(output_format of)
```

Комментарий исходника

```
The framework implements two results report formats:
- plain human readable format (boost::unit_test::OF_CLF)
- XML format (boost::unit_test::OF_XML)
@param[in] of one of the presefined enumeration values for output formats
```

<a id="sym-1755823"></a>

## boost::unit_test::results_reporter::set_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 94 · prototype

```
BOOST_TEST_DECL void boost::unit_test::results_reporter::set_format(results_reporter::format * f)
```

Комментарий исходника

```
The framework takes ownership of the pointer passed as an argument. So this should be a pointer to
a heap allocated object
@param[in] f pointer to heap allocated instance of custom report formatter class
```

<a id="sym-1755824"></a>

## boost::unit_test::results_reporter::get_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 99 · prototype

```
BOOST_TEST_DECL std::ostream & boost::unit_test::results_reporter::get_stream()
```

Комментарий исходника

```
@brief Access to configured results reporter stream

Use this stream to report additional information abut test module execution
```

<a id="sym-1755825"></a>

## boost::unit_test::results_reporter::make_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 107 · prototype

```
BOOST_TEST_DECL void boost::unit_test::results_reporter::make_report(report_level l=INV_REPORT_LEVEL,test_unit_id=INV_TEST_UNIT_ID)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1756.md#sym-1755826) · [строка 111](symbols-1756.md#sym-1755827) · [строка 113](symbols-1756.md#sym-1755828)

<a id="sym-1755826"></a>

## boost::unit_test::results_reporter::confirmation_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 108 · function

```
void boost::unit_test::results_reporter::confirmation_report(test_unit_id id=INV_TEST_UNIT_ID)
```

Передаёт управление make_report с аргументами  CONFIRMATION_REPORT, id . Сам вызов записан как отдельная инструкция.

AST · строки 108–109

```
109 Вызывает make_report( CONFIRMATION_REPORT, id )
```

<a id="sym-1755827"></a>

## boost::unit_test::results_reporter::short_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 110 · function

```
void boost::unit_test::results_reporter::short_report(test_unit_id id=INV_TEST_UNIT_ID)
```

Передаёт управление make_report с аргументами  SHORT_REPORT, id . Сам вызов записан как отдельная инструкция.

AST · строки 110–111

```
111 Вызывает make_report( SHORT_REPORT, id )
```

<a id="sym-1755828"></a>

## boost::unit_test::results_reporter::detailed_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/results_reporter.hpp, строка 112 · function

```
void boost::unit_test::results_reporter::detailed_report(test_unit_id id=INV_TEST_UNIT_ID)
```

Передаёт управление make_report с аргументами  DETAILED_REPORT, id . Сам вызов записан как отдельная инструкция.

AST · строки 112–113

```
113 Вызывает make_report( DETAILED_REPORT, id )
```

<a id="sym-1755829"></a>

## boost::unit_test::framework_init_observer_t::framework_init_observer_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 37 · function

```
boost::unit_test::framework_init_observer_t::framework_init_observer_t()
```

AST · строки 37–37

```
37 Инициализирует — : m_has_failure( false )
37 Пустое тело функции.
```

<a id="sym-1755830"></a>

## boost::unit_test::framework_init_observer_t::test_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 39 · prototype

```
void boost::unit_test::framework_init_observer_t::test_start(counter_t,test_unit_id)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755547)

<a id="sym-1755831"></a>

## boost::unit_test::framework_init_observer_t::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 41 · prototype

```
void boost::unit_test::framework_init_observer_t::assertion_result(unit_test::assertion_result)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755548)

<a id="sym-1755832"></a>

## boost::unit_test::framework_init_observer_t::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 42 · prototype

```
void boost::unit_test::framework_init_observer_t::exception_caught(execution_exception const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755549)

<a id="sym-1755833"></a>

## boost::unit_test::framework_init_observer_t::test_aborted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 43 · prototype

```
void boost::unit_test::framework_init_observer_t::test_aborted()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755550)

<a id="sym-1755834"></a>

## boost::unit_test::framework_init_observer_t::priority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 45 · function

```
int boost::unit_test::framework_init_observer_t::priority()
```

Границы Ctags · строки 45–45

```
45 Возвращает 0
```

<a id="sym-1755835"></a>

## boost::unit_test::framework_init_observer_t::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 47 · prototype

```
void boost::unit_test::framework_init_observer_t::clear()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755546)

<a id="sym-1755836"></a>

## boost::unit_test::framework_init_observer_t::has_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/test_framework_init_observer.hpp, строка 50 · prototype

```
bool boost::unit_test::framework_init_observer_t::has_failed() const
```

[Разбор связанной реализации](symbols-1756.md#sym-1755551)

Комментарий исходника

```
Indicates if a failure has been recorded so far
```

<a id="sym-1755837"></a>

## boost::test_tools::assertion::expression_base::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 243 · function

```
ExprType & boost::test_tools::assertion::expression_base::operator &&(T const &)
```

AST с фрагментами · строки 243–248

```
245 Вызывает BOOST_MPL_ASSERT_MSG(false, CANT_USE_LOGICAL_OPERATOR_AND_WITHIN_THIS_TESTING_TOOL, () )
247 Возвращает *static_cast<ExprType*>(this)
```

<a id="sym-1755838"></a>

## boost::test_tools::assertion::expression_base::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 250 · function

```
boost::test_tools::assertion::expression_base::operator bool()
```

Границы Ctags с фрагментами · строки 250–255

```
252 Вызывает BOOST_MPL_ASSERT_MSG(false, CANT_USE_TERNARY_OPERATOR_WITHIN_THIS_TESTING_TOOL, () )
254 Возвращает false
```

<a id="sym-1755839"></a>

## boost::test_tools::assertion::value_expr::value_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 272 · function

```
boost::test_tools::assertion::value_expr::value_expr(value_expr && ve)
```

AST · строки 272–274

```
273 Инициализирует — : m_value( std::forward<T>(ve.m_value) )
274 Пустое тело функции.
```

<a id="sym-1755840"></a>

## boost::test_tools::assertion::value_expr::value_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 275 · function

```
boost::test_tools::assertion::value_expr::value_expr(T && val)
```

AST · строки 275–277

```
276 Инициализирует — : m_value( std::forward<T>(val) )
277 Пустое тело функции.
```

<a id="sym-1755841"></a>

## boost::test_tools::assertion::value_expr::value_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 279 · function

```
boost::test_tools::assertion::value_expr::value_expr(T const & val)
```

AST · строки 279–281

```
280 Инициализирует — : m_value( val )
281 Пустое тело функции.
```

<a id="sym-1755842"></a>

## boost::test_tools::assertion::value_expr::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 285 · function

```
T const & boost::test_tools::assertion::value_expr::value() const
```

Границы Ctags · строки 285–288

```
287 Возвращает m_value
```

<a id="sym-1755843"></a>

## boost::test_tools::assertion::value_expr::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 289 · function

```
void boost::test_tools::assertion::value_expr::report(std::ostream & ostr) const
```

AST · строки 289–292

```
291 Операция — ostr << tt_detail::print_helper( value() )
```

<a id="sym-1755844"></a>

## boost::test_tools::assertion::value_expr::BOOST_TEST_FOR_EACH_MUT_OP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 306 · function

```
boost::test_tools::assertion::value_expr::BOOST_TEST_FOR_EACH_MUT_OP(ADD_OP_SUPPORT)
```

Границы Ctags · строки 306–319

```
312 Объявляет — assertion_result res( value() );
313 Если ( no_message || res )
314   Возвращает res
316 Вызывает format_message( res.message(), value() )
318 Возвращает tt_detail::format_assertion_result( "", res.message().str() )
```

<a id="sym-1755845"></a>

## boost::test_tools::assertion::value_expr::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 323 · function

```
void boost::test_tools::assertion::value_expr::format_message(wrap_stringstream & ostr,U const & v)
```

AST · строки 323–326

```
325 Операция — ostr << "['" << tt_detail::print_helper(v) << "' evaluates to false]"
```

<a id="sym-1755846"></a>

## boost::test_tools::assertion::value_expr::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 327 · function

```
void boost::test_tools::assertion::value_expr::format_message(wrap_stringstream &,bool)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1755847"></a>

## boost::test_tools::assertion::value_expr::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 328 · function

```
void boost::test_tools::assertion::value_expr::format_message(wrap_stringstream &,assertion_result const &)
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-1755848"></a>

## boost::test_tools::assertion::binary_expr::binary_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 347 · function

```
boost::test_tools::assertion::binary_expr::binary_expr(binary_expr && be)
```

AST · строки 347–350

```
348 Инициализирует — : m_lhs( std::forward<LExpr>(be.m_lhs) ) , m_rhs( std::forward<Rhs>(be.m_rhs) )
350 Пустое тело функции.
```

<a id="sym-1755849"></a>

## boost::test_tools::assertion::binary_expr::binary_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 351 · function

```
boost::test_tools::assertion::binary_expr::binary_expr(LExpr && lhs,Rhs && rhs)
```

AST · строки 351–354

```
352 Инициализирует — : m_lhs( std::forward<LExpr>(lhs) ) , m_rhs( std::forward<Rhs>(rhs) )
354 Пустое тело функции.
```

<a id="sym-1755850"></a>

## boost::test_tools::assertion::binary_expr::binary_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 356 · function

```
boost::test_tools::assertion::binary_expr::binary_expr(LExpr const & lhs,Rhs const & rhs)
```

AST · строки 356–359

```
357 Инициализирует — : m_lhs( lhs ) , m_rhs( rhs )
359 Пустое тело функции.
```

<a id="sym-1755851"></a>

## boost::test_tools::assertion::binary_expr::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 363 · function

```
result_type boost::test_tools::assertion::binary_expr::value() const
```

AST · строки 363–366

```
365 Возвращает OP::eval( m_lhs.value(), m_rhs )
```

<a id="sym-1755852"></a>

## boost::test_tools::assertion::binary_expr::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 367 · function

```
void boost::test_tools::assertion::binary_expr::report(std::ostream & ostr) const
```

Возвращает результат OP::report с аргументами  ostr, m_lhs, m_rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает OP::report( ostr, m_lhs, m_rhs )
```

<a id="sym-1755853"></a>

## boost::test_tools::assertion::binary_expr::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 372 · function

```
assertion_result boost::test_tools::assertion::binary_expr::evaluate(bool no_message=false) const
```

AST · строки 372–382

```
374 Объявляет — assertion_result const expr_res( value() );
375 Если ( no_message || expr_res )
376   Возвращает expr_res
378 Объявляет — wrap_stringstream buff;
379 Вызывает report( buff.stream() )
381 Возвращает tt_detail::format_assertion_result( buff.stream().str(), expr_res.message() )
```

<a id="sym-1755854"></a>

## boost::test_tools::assertion::binary_expr::lhs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 385 · function

```
LExpr const & boost::test_tools::assertion::binary_expr::lhs() const
```

Границы Ctags · строки 385–385

```
385 Возвращает m_lhs
```

<a id="sym-1755855"></a>

## boost::test_tools::assertion::binary_expr::rhs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 386 · function

```
Rhs const & boost::test_tools::assertion::binary_expr::rhs() const
```

Границы Ctags · строки 386–386

```
386 Возвращает m_rhs
```

<a id="sym-1755856"></a>

## boost::test_tools::assertion::seed::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion.hpp, строка 404 · function

```
value_expr<T> boost::test_tools::assertion::seed::operator ->*(T && v) const
```

AST · строки 404–407

```
406 Возвращает value_expr<T>( std::forward<T>( v ) )
```

<a id="sym-1755857"></a>

## boost::test_tools::assertion_result::dummy::nonnull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 45 · function

```
void boost::test_tools::assertion_result::dummy::nonnull()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1755858"></a>

## boost::test_tools::assertion_result::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 52 · function

```
boost::test_tools::assertion_result::assertion_result(bool pv_)
```

AST · строки 52–54

```
53 Инициализирует — : p_predicate_value( pv_ )
54 Пустое тело функции.
```

<a id="sym-1755859"></a>

## boost::test_tools::assertion_result::assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 57 · function

```
boost::test_tools::assertion_result::assertion_result(BoolConvertable const & pv_)
```

AST · строки 57–57

```
57 Инициализирует — : p_predicate_value( !!pv_ )
57 Пустое тело функции.
```

<a id="sym-1755860"></a>

## boost::test_tools::assertion_result::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 60 · function

```
bool boost::test_tools::assertion_result::operator !() const
```

Возвращает результат применения оператора ! к p_predicate_value.

AST · строки 60–60

```
60 Возвращает !p_predicate_value
```

<a id="sym-1755861"></a>

## boost::test_tools::assertion_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 61 · function

```
void boost::test_tools::assertion_result::operator =(bool pv_)
```

Выполняет присваивание p_predicate_value.value из pv_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в p_predicate_value.value значение pv_
```

<a id="sym-1755862"></a>

## boost::test_tools::assertion_result::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 62 · function

```
boost::test_tools::assertion_result::operator safe_bool() const
```

Границы Ctags · строки 62–62

```
62 Возвращает !!p_predicate_value ? &dummy::nonnull : 0
```

<a id="sym-1755863"></a>

## boost::test_tools::assertion_result::has_empty_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 68 · function

```
bool boost::test_tools::assertion_result::has_empty_message() const
```

Возвращает результат применения оператора ! к m_message.

AST · строки 68–68

```
68 Возвращает !m_message
```

<a id="sym-1755864"></a>

## boost::test_tools::assertion_result::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 69 · function

```
wrap_stringstream & boost::test_tools::assertion_result::message()
```

Границы Ctags · строки 69–75

```
71 Если ( !m_message )
72   Вызывает m_message.reset( new wrap_stringstream )
74 Возвращает *m_message
```

<a id="sym-1755865"></a>

## boost::test_tools::assertion_result::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/assertion_result.hpp, строка 76 · function

```
const_string boost::test_tools::assertion_result::message() const
```

AST · строки 76–76

```
76 Возвращает !m_message ? const_string() : const_string( m_message->str() )
```

<a id="sym-1755866"></a>

## boost::test_tools::assertion::op::lexicographic_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 71 · function

```
boost::test_tools::assertion::op::lexicographic_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 71–127

```
73 Объявляет — assertion_result ar( true );
75 Операция — typedef unit_test::bt_iterator_traits<Lhs> t_Lhs_iterator;
76 Операция — typedef unit_test::bt_iterator_traits<Rhs> t_Rhs_iterator;
78 Объявляет — typename t_Lhs_iterator::const_iterator first1 = t_Lhs_iterator::begin(lhs);
79 Объявляет — typename t_Rhs_iterator::const_iterator first2 = t_Rhs_iterator::begin(rhs);
80 Объявляет — typename t_Lhs_iterator::const_iterator last1 = t_Lhs_iterator::end(lhs);
81 Объявляет — typename t_Rhs_iterator::const_iterator last2 = t_Rhs_iterator::end(rhs);
82 Объявляет — std::size_t pos = 0;
84 Цикл — for( ; (first1 != last1) && (first2 != last2); ++first1, ++first2, ++pos )
85   Объявляет — assertion_result const& element_ar = OP::eval(*first1, *first2);
86   Если ( !can_be_equal && element_ar )
87     Возвращает ar
89   Объявляет — assertion_result const& reverse_ar = OP::eval(*first2, *first1);
90   Если ( element_ar && !reverse_ar )
91     Возвращает ar
93   Если ( element_ar || !reverse_ar )
94     Переходит к следующей итерации — continue;
98   Записывает в ar значение false
99   Операция — ar.message() << "\nFailure at position " << pos << ":"
100   Операция — ar.message() << "\n  - condition [" << tt_detail::print_helper(*first1) << OP::forward() << tt_detail::print_helper(*first2) << "] is false"
101   Если (!element_ar.has_empty_message())
102     Операция — ar.message() << ": " << element_ar.message()
103   Операция — ar.message() << "\n  - inverse condition [" << tt_detail::print_helper(*first2) << OP::forward() << tt_detail::print_helper(*first1) << "] is true"
104   Если (!reverse_ar.has_empty_message())
105     Операция — ar.message() << ": " << reverse_ar.message()
106   Возвращает ar
109 Если ( first1 != last1 )
110   Если ( prefer_shorter )
111     Записывает в ar значение false
112     Операция — ar.message() << "\nFirst collection has extra trailing elements."
115 Иначе
115   Если ( first2 != last2 )
116     Если ( !prefer_shorter )
117       Записывает в ar значение false
118       Операция — ar.message() << "\nSecond collection has extra trailing elements."
121   Иначе
121     Если ( !can_be_equal )
122       Записывает в ar значение false
123       Операция — ar.message() << "\nCollections appear to be equal."
126 Возвращает ar
```

<a id="sym-1755867"></a>

## boost::test_tools::assertion::op::lexicographic_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 135 · function

```
boost::enable_if_c<(unit_test::is_cstring<Lhs>::value||unit_test::is_cstring<Rhs>::value),assertion_result>::type boost::test_tools::assertion::op::lexicographic_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 135–143

```
137 Операция — typedef typename unit_test::deduce_cstring_transform<Lhs>::type lhs_char_type;
138 Операция — typedef typename unit_test::deduce_cstring_transform<Rhs>::type rhs_char_type;
140 Возвращает lexicographic_compare<OP, can_be_equal, prefer_shorter>( lhs_char_type(lhs), rhs_char_type(rhs))
```

<a id="sym-1755868"></a>

## boost::test_tools::assertion::op::element_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 157 · function

```
boost::test_tools::assertion::op::element_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 157–190

```
159 Операция — typedef unit_test::bt_iterator_traits<Lhs> t_Lhs_iterator;
160 Операция — typedef unit_test::bt_iterator_traits<Rhs> t_Rhs_iterator;
162 Объявляет — assertion_result ar( true );
164 Если ( t_Lhs_iterator::size(lhs) != t_Rhs_iterator::size(rhs) )
165   Записывает в ar значение false
166   Операция — ar.message() << "\nCollections size mismatch: " << t_Lhs_iterator::size(lhs) << " != " << t_Rhs_iterator::size(rhs)
167   Возвращает ar
170 Объявляет — typename t_Lhs_iterator::const_iterator left = t_Lhs_iterator::begin(lhs);
171 Объявляет — typename t_Rhs_iterator::const_iterator right = t_Rhs_iterator::begin(rhs);
172 Объявляет — std::size_t pos = 0;
174 Цикл — for( ; pos < t_Lhs_iterator::size(lhs); ++left, ++right, ++pos )
175   Объявляет — assertion_result const element_ar = OP::eval( *left, *right );
176   Если ( element_ar )
177     Переходит к следующей итерации — continue;
179   Записывает в ar значение false
180   Операция — ar.message() << "\n  - mismatch at position " << pos << ": [" << tt_detail::print_helper(*left) << OP::forward() << tt_detail::print_helper(*right) << "] is false"
185   Если (!element_ar.has_empty_message())
186     Операция — ar.message() << ": " << element_ar.message()
189 Возвращает ar
```

<a id="sym-1755869"></a>

## boost::test_tools::assertion::op::element_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 198 · function

```
boost::enable_if_c<(unit_test::is_cstring<Lhs>::value||unit_test::is_cstring<Rhs>::value),assertion_result>::type boost::test_tools::assertion::op::element_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 198–205

```
200 Операция — typedef typename unit_test::deduce_cstring_transform<Lhs>::type lhs_char_type;
201 Операция — typedef typename unit_test::deduce_cstring_transform<Rhs>::type rhs_char_type;
203 Возвращает element_compare<OP>(lhs_char_type(lhs), rhs_char_type(rhs))
```

<a id="sym-1755870"></a>

## boost::test_tools::assertion::op::non_equality_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 215 · function

```
assertion_result boost::test_tools::assertion::op::non_equality_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 215–238

```
217 Операция — typedef unit_test::bt_iterator_traits<Lhs> t_Lhs_iterator;
218 Операция — typedef unit_test::bt_iterator_traits<Rhs> t_Rhs_iterator;
220 Объявляет — assertion_result ar( true );
222 Если ( t_Lhs_iterator::size(lhs) != t_Rhs_iterator::size(rhs) )
223   Возвращает ar
225 Объявляет — typename t_Lhs_iterator::const_iterator left = t_Lhs_iterator::begin(lhs);
226 Объявляет — typename t_Rhs_iterator::const_iterator right = t_Rhs_iterator::begin(rhs);
227 Объявляет — typename t_Lhs_iterator::const_iterator end = t_Lhs_iterator::end(lhs);
229 Цикл — for( ; left != end; ++left, ++right )
230   Если ( OP::eval( *left, *right ) )
231     Возвращает ar
234 Записывает в ar значение false
235 Операция — ar.message() << "\nCollections appear to be equal"
237 Возвращает ar
```

<a id="sym-1755871"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 299 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::EQ<L,R>> *,mpl::true_)
```

AST · строки 299–302

```
301 Возвращает assertion::op::element_compare<op::EQ<L, R> >( lhs, rhs )
```

<a id="sym-1755872"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 308 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::EQ<L,R>> *,mpl::false_)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 308–311

```
310 Возвращает lhs == rhs
```

<a id="sym-1755873"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 317 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::NE<L,R>> *,mpl::true_)
```

AST · строки 317–320

```
319 Возвращает assertion::op::non_equality_compare<op::NE<L, R> >( lhs, rhs )
```

<a id="sym-1755874"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 326 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::NE<L,R>> *,mpl::false_)
```

Результат определяет оператор != для левого операнда lhs и правого операнда rhs.

AST · строки 326–329

```
328 Возвращает lhs != rhs
```

<a id="sym-1755875"></a>

## boost::test_tools::assertion::op::lexicographic_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 335 · function

```
assertion_result boost::test_tools::assertion::op::lexicographic_compare(Lhs const & lhs,Rhs const & rhs)
```

AST · строки 335–338

```
337 Возвращает assertion::op::lexicographic_compare<OP, cctraits<OP>::can_be_equal, cctraits<OP>::prefer_short>( lhs, rhs )
```

<a id="sym-1755876"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 344 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<OP> *,mpl::true_)
```

AST · строки 344–347

```
346 Возвращает lexicographic_compare<OP>( lhs, rhs )
```

<a id="sym-1755877"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 353 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::LT<L,R>> *,mpl::false_)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 353–356

```
355 Возвращает lhs < rhs
```

<a id="sym-1755878"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 362 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::LE<L,R>> *,mpl::false_)
```

Результат определяет оператор <= для левого операнда lhs и правого операнда rhs.

AST · строки 362–365

```
364 Возвращает lhs <= rhs
```

<a id="sym-1755879"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 371 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::GT<L,R>> *,mpl::false_)
```

Результат определяет оператор > для левого операнда lhs и правого операнда rhs.

AST · строки 371–374

```
373 Возвращает lhs > rhs
```

<a id="sym-1755880"></a>

## boost::test_tools::assertion::op::compare_collections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/collection_comparison_op.hpp, строка 380 · function

```
assertion_result boost::test_tools::assertion::op::compare_collections(Lhs const & lhs,Rhs const & rhs,boost::type<op::GE<L,R>> *,mpl::false_)
```

Результат определяет оператор >= для левого операнда lhs и правого операнда rhs.

AST · строки 380–383

```
382 Возвращает lhs >= rhs
```

<a id="sym-1755881"></a>

## boost::test_tools::tt_detail::context_frame::context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/context.hpp, строка 48 · prototype

```
boost::test_tools::tt_detail::context_frame::context_frame(::boost::unit_test::lazy_ostream const & context_descr)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755569)

<a id="sym-1755882"></a>

## boost::test_tools::tt_detail::context_frame::~context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/context.hpp, строка 49 · prototype

```
boost::test_tools::tt_detail::context_frame::~context_frame()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755570)

<a id="sym-1755883"></a>

## boost::test_tools::tt_detail::context_frame::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/context.hpp, строка 51 · prototype

```
boost::test_tools::tt_detail::context_frame::operator bool()
```

[Разбор связанной реализации](symbols-1756.md#sym-1755571)

<a id="sym-1755884"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/bitwise_manip.hpp, строка 43 · function

```
unit_test::lazy_ostream & boost::test_tools::operator <<(unit_test::lazy_ostream & o,bitwise)
```

AST · строки 43–43

```
43 Возвращает o
```

<a id="sym-1755885"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/bitwise_manip.hpp, строка 47 · function

```
std::ostream & boost::test_tools::operator <<(std::ostream & o,bitwise)
```

AST · строки 47–47

```
47 Возвращает o
```

<a id="sym-1755886"></a>

## boost::test_tools::tt_detail::bitwise_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/bitwise_manip.hpp, строка 61 · function

```
assertion_result boost::test_tools::tt_detail::bitwise_compare(Lhs const & lhs,Rhs const & rhs,E const & expr)
```

AST · строки 61–96

```
63 Объявляет — assertion_result pr( true );
65 Объявляет — std::size_t left_bit_size = sizeof(Lhs)*CHAR_BIT;
66 Объявляет — std::size_t right_bit_size = sizeof(Rhs)*CHAR_BIT;
68 Объявляет — static Lhs const leftOne( 1 );
69 Объявляет — static Rhs const rightOne( 1 );
71 Объявляет — std::size_t total_bits = left_bit_size < right_bit_size ? left_bit_size : right_bit_size;
73 Цикл — for( std::size_t counter = 0; counter < total_bits; ++counter )
74   Если ( (lhs & ( leftOne << counter )) != (rhs & (rightOne << counter)) )
75     Если ( pr )
76       Операция — pr.message() << " ["
77       Вызывает expr.report( pr.message().stream() )
78       Операция — pr.message() << "]. Bitwise comparison failed"
79       Записывает в pr значение false
81     Операция — pr.message() << "\nMismatch at position " << counter
85 Если ( left_bit_size != right_bit_size )
86   Если ( pr )
87     Операция — pr.message() << " ["
88     Вызывает expr.report( pr.message().stream() )
89     Операция — pr.message() << "]. Bitwise comparison failed"
90     Записывает в pr значение false
92   Операция — pr.message() << "\nOperands bit sizes mismatch: " << left_bit_size << " != " << right_bit_size
95 Возвращает pr
```

<a id="sym-1755887"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/bitwise_manip.hpp, строка 108 · function

```
assertion_result boost::test_tools::tt_detail::operator <<(assertion_evaluate_t<assertion::binary_expr<T1,T2,assertion::op::EQ<T3,T4>>> const & ae,bitwise)
```

AST · строки 108–111

```
110 Возвращает bitwise_compare( ae.m_e.lhs().value(), ae.m_e.rhs(), ae.m_e )
```

<a id="sym-1755888"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/bitwise_manip.hpp, строка 116 · function

```
assertion_type boost::test_tools::tt_detail::operator <<(assertion_type const &,bitwise)
```

Возвращает результат assertion_type с аргументами CHECK_BUILT_ASSERTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает assertion_type(CHECK_BUILT_ASSERTION)
```

<a id="sym-1755889"></a>

## boost::test_tools::tt_detail::report_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/fwd.hpp, строка 86 · prototype

```
BOOST_TEST_DECL bool boost::test_tools::tt_detail::report_assertion(assertion_result const & pr,unit_test::lazy_ostream const & assertion_descr,const_string file_name,std::size_t line_num,tool_level tl,check_type ct,std::size_t num_args,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755890"></a>

## boost::test_tools::tt_detail::format_assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/fwd.hpp, строка 94 · prototype

```
BOOST_TEST_DECL assertion_result boost::test_tools::tt_detail::format_assertion_result(const_string expr_val,const_string details)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755891"></a>

## boost::test_tools::tt_detail::format_fpc_report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/fwd.hpp, строка 99 · prototype

```
BOOST_TEST_DECL assertion_result boost::test_tools::tt_detail::format_fpc_report(const_string expr_val,const_string details)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755892"></a>

## boost::test_tools::tt_detail::is_defined_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/fwd.hpp, строка 104 · prototype

```
BOOST_TEST_DECL bool boost::test_tools::tt_detail::is_defined_impl(const_string symbol_name,const_string symbol_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755893"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/fwd.hpp, строка 109 · prototype

```
BOOST_TEST_DECL assertion_result boost::test_tools::tt_detail::equal_impl(char const * left,char const * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755894"></a>

## boost::test_tools::tt_detail::assertion_evaluation_context::assertion_evaluation_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 37 · function

```
boost::test_tools::tt_detail::assertion_evaluation_context::assertion_evaluation_context(bool has_report=false)
```

AST · строки 37–39

```
38 Инициализирует — : m_has_report(has_report)
39 Пустое тело функции.
```

<a id="sym-1755895"></a>

## boost::test_tools::tt_detail::assertion_evaluate_t::assertion_evaluate_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 53 · function

```
boost::test_tools::tt_detail::assertion_evaluate_t::assertion_evaluate_t(E const & e)
```

AST · строки 53–54

```
53 Инициализирует — : m_e( e ), m_evaluate( true )
54 Пустое тело функции.
```

<a id="sym-1755896"></a>

## boost::test_tools::tt_detail::assertion_evaluate_t::operator assertion_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 56 · function

```
boost::test_tools::tt_detail::assertion_evaluate_t::operator assertion_result()
```

Возвращает результат m_e.evaluate с аргументами  m_evaluate . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает m_e.evaluate( m_evaluate )
```

<a id="sym-1755897"></a>

## boost::test_tools::tt_detail::assertion_evaluate_t::stack_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 59 · function

```
assertion_evaluate_t<E> boost::test_tools::tt_detail::assertion_evaluate_t::stack_context(context_holder context) const
```

AST · строки 59–65

```
60 Объявляет — assertion_evaluate_t<E> added_context(*this);
62 Вызывает added_context.m_context_holder.push_back(context)
63 Записывает в added_context.m_evaluate значение !context->m_has_report
64 Возвращает added_context
```

<a id="sym-1755898"></a>

## boost::test_tools::tt_detail::assertion_evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 76 · function

```
assertion_evaluate_t<E> boost::test_tools::tt_detail::assertion_evaluate(E const & e)
```

AST · строки 76–76

```
76 Возвращает assertion_evaluate_t<E>( e )
```

<a id="sym-1755899"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 82 · function

```
assertion_evaluate_t<E> boost::test_tools::tt_detail::operator <<(assertion_evaluate_t<E> const & ae,T const &)
```

AST · строки 82–82

```
82 Возвращает ae
```

<a id="sym-1755900"></a>

## boost::test_tools::tt_detail::assertion_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 91 · function

```
unit_test::lazy_ostream const & boost::test_tools::tt_detail::assertion_text(unit_test::lazy_ostream const & et,unit_test::lazy_ostream const & s)
```

AST · строки 91–95

```
92 Если (!s.empty())
93   Возвращает s
94 Возвращает et
```

<a id="sym-1755901"></a>

## boost::test_tools::tt_detail::assertion_type::assertion_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 104 · function

```
boost::test_tools::tt_detail::assertion_type::assertion_type(check_type ct=CHECK_MSG)
```

AST · строки 104–105

```
104 Инициализирует — : m_check_type(ct)
105 Пустое тело функции.
```

<a id="sym-1755902"></a>

## boost::test_tools::tt_detail::assertion_type::operator check_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 107 · function

```
boost::test_tools::tt_detail::assertion_type::operator check_type()
```

Границы Ctags · строки 107–107

```
107 Возвращает m_check_type
```

<a id="sym-1755903"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/indirections.hpp, строка 115 · function

```
assertion_type boost::test_tools::tt_detail::operator <<(assertion_type const & at,T const &)
```

AST · строки 115–115

```
115 Возвращает at
```

<a id="sym-1755904"></a>

## boost::test_tools::tt_detail::it_pair::it_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 37 · function

```
boost::test_tools::tt_detail::it_pair::it_pair(It const & b,It const & e)
```

AST · строки 37–41

```
37 Инициализирует — : m_begin( b ), m_size( 0 )
39 Объявляет — It tmp = b;
40 Цикл с условием — while( tmp != e )
40   Операция — ++m_size
40   Операция — ++tmp
```

<a id="sym-1755905"></a>

## boost::test_tools::tt_detail::it_pair::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 43 · function

```
It boost::test_tools::tt_detail::it_pair::begin() const
```

AST · строки 43–43

```
43 Возвращает m_begin
```

<a id="sym-1755906"></a>

## boost::test_tools::tt_detail::it_pair::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 44 · function

```
It boost::test_tools::tt_detail::it_pair::end() const
```

AST · строки 44–44

```
44 Возвращает m_begin + m_size
```

<a id="sym-1755907"></a>

## boost::test_tools::tt_detail::it_pair::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 45 · function

```
size_t boost::test_tools::tt_detail::it_pair::size() const
```

AST · строки 45–45

```
45 Возвращает m_size
```

<a id="sym-1755908"></a>

## boost::test_tools::tt_detail::make_it_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 56 · function

```
it_pair<It> boost::test_tools::tt_detail::make_it_pair(It const & b,It const & e)
```

AST · строки 56–56

```
56 Возвращает it_pair<It>( b, e )
```

<a id="sym-1755909"></a>

## boost::test_tools::tt_detail::make_it_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/it_pair.hpp, строка 62 · function

```
it_pair<T const * > boost::test_tools::tt_detail::make_it_pair(T const * b,T const * e)
```

AST · строки 62–62

```
62 Возвращает it_pair<T const*>( b, e )
```

<a id="sym-1755910"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/lexicographic_manip.hpp, строка 43 · function

```
unit_test::lazy_ostream & boost::test_tools::operator <<(unit_test::lazy_ostream & o,lexicographic)
```

AST · строки 43–43

```
43 Возвращает o
```

<a id="sym-1755911"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/lexicographic_manip.hpp, строка 47 · function

```
std::ostream & boost::test_tools::operator <<(std::ostream & o,lexicographic)
```

AST · строки 47–47

```
47 Возвращает o
```

<a id="sym-1755912"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/lexicographic_manip.hpp, строка 55 · function

```
assertion_result boost::test_tools::tt_detail::operator <<(assertion_evaluate_t<assertion::binary_expr<T1,T2,OP>> const & ae,lexicographic)
```

AST · строки 55–59

```
57 Операция — typedef typename OP::elem_op elem_op;
58 Возвращает assertion::op::lexicographic_compare<elem_op>( ae.m_e.lhs().value(), ae.m_e.rhs() )
```

<a id="sym-1755913"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/lexicographic_manip.hpp, строка 64 · function

```
assertion_type boost::test_tools::tt_detail::operator <<(assertion_type const &,lexicographic)
```

Возвращает результат assertion_type с аргументами CHECK_BUILT_ASSERTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает assertion_type(CHECK_BUILT_ASSERTION)
```

<a id="sym-1755914"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/per_element_manip.hpp, строка 43 · function

```
unit_test::lazy_ostream & boost::test_tools::operator <<(unit_test::lazy_ostream & o,per_element)
```

AST · строки 43–43

```
43 Возвращает o
```

<a id="sym-1755915"></a>

## boost::test_tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/per_element_manip.hpp, строка 47 · function

```
std::ostream & boost::test_tools::operator <<(std::ostream & o,per_element)
```

AST · строки 47–47

```
47 Возвращает o
```

<a id="sym-1755916"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/per_element_manip.hpp, строка 55 · function

```
assertion_result boost::test_tools::tt_detail::operator <<(assertion_evaluate_t<assertion::binary_expr<T1,T2,OP>> const & ae,per_element)
```

AST · строки 55–59

```
57 Операция — typedef typename OP::elem_op elem_op;
58 Возвращает assertion::op::element_compare<elem_op>( ae.m_e.lhs().value(), ae.m_e.rhs() )
```

<a id="sym-1755917"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/per_element_manip.hpp, строка 64 · function

```
assertion_type boost::test_tools::tt_detail::operator <<(assertion_type const &,per_element)
```

Возвращает результат assertion_type с аргументами CHECK_BUILT_ASSERTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает assertion_type(CHECK_BUILT_ASSERTION)
```

<a id="sym-1755918"></a>

## boost::test_tools::tt_detail::impl::boost_test_print_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 52 · function

```
std::ostream & boost::test_tools::tt_detail::impl::boost_test_print_type(std::ostream & ostr,T const & t)
```

Границы Ctags · строки 52–57

```
53 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::has_left_shift<std::ostream,T>::value), "Type has to implement operator<< to be printable")
55 Операция — ostr << t
56 Возвращает ostr
```

<a id="sym-1755919"></a>

## boost::test_tools::tt_detail::impl::boost_test_print_type_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 61 · function

```
std::ostream & boost::test_tools::tt_detail::impl::boost_test_print_type_impl::operator ()(std::ostream & ostr,R const & r) const
```

Возвращает результат boost_test_print_type с аргументами ostr, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–63

```
62 Возвращает boost_test_print_type(ostr, r)
```

<a id="sym-1755920"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 83 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,T const & t)
```

AST · строки 83–95

```
85 Операция — typedef typename mpl::or_<is_array<T>,is_function<T>,is_abstract<T> >::type cant_use_nl;
87 Объявляет — std::streamsize old_precision = set_precision( ostr, cant_use_nl() );
90 Объявляет — using boost::test_tools::tt_detail::boost_test_print_type;
91 Вызывает boost_test_print_type(ostr, t)
93 Если ( old_precision != (std::streamsize)-1 )
94   Вызывает ostr.precision( old_precision )
```

<a id="sym-1755921"></a>

## boost::test_tools::tt_detail::print_log_value::set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 97 · function

```
std::streamsize boost::test_tools::tt_detail::print_log_value::set_precision(std::ostream & ostr,mpl::false_)
```

AST · строки 97–116

```
99 Если ( std::numeric_limits<T>::is_specialized && std::numeric_limits<T>::radix == 2 )
100   Возвращает ostr.precision( 2 + std::streamsize(std::numeric_limits<T>::digits) * 301/1000 )
101 Иначе
101   Если ( std::numeric_limits<T>::is_specialized && std::numeric_limits<T>::radix == 10 )
102     Ветка препроцессора — #ifdef BOOST_NO_CXX11_NUMERIC_LIMITS
106       Возвращает ostr.precision( 2 + std::numeric_limits<T>::digits10 )
107       Ветка препроцессора — #else
110         Возвращает ostr.precision( std::numeric_limits<T>::max_digits10 )
115 Возвращает (std::streamsize)-1
```

<a id="sym-1755922"></a>

## boost::test_tools::tt_detail::print_log_value::set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 118 · function

```
std::streamsize boost::test_tools::tt_detail::print_log_value::set_precision(std::ostream &,mpl::true_)
```

AST · строки 118–118

```
118 Возвращает (std::streamsize)-1
```

<a id="sym-1755923"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 126 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,T const * t)
```

AST · строки 126–129

```
128 Операция — ostr << t
```

<a id="sym-1755924"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 137 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,bool t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755556)

<a id="sym-1755925"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 144 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,char t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755557)

<a id="sym-1755926"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 151 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,unsigned char t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755558)

<a id="sym-1755927"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 158 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,wchar_t t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755559)

<a id="sym-1755928"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 165 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,char const * t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755560)

<a id="sym-1755929"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 172 · prototype

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,wchar_t const * t)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755561)

<a id="sym-1755930"></a>

## boost::test_tools::tt_detail::print_log_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 179 · function

```
void boost::test_tools::tt_detail::print_log_value::operator ()(std::ostream & ostr,std::nullptr_t)
```

AST · строки 179–181

```
180 Операция — ostr << "nullptr"
```

<a id="sym-1755931"></a>

## boost::test_tools::tt_detail::print_helper_t::print_helper_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 195 · function

```
boost::test_tools::tt_detail::print_helper_t::print_helper_t(T const & t)
```

AST · строки 195–195

```
195 Инициализирует — : m_t( t )
195 Пустое тело функции.
```

<a id="sym-1755932"></a>

## boost::test_tools::tt_detail::print_helper_t::print_helper_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 206 · function

```
boost::test_tools::tt_detail::print_helper_t::print_helper_t(T const * t)
```

AST · строки 206–206

```
206 Инициализирует — : m_t( t )
206 Пустое тело функции.
```

<a id="sym-1755933"></a>

## boost::test_tools::tt_detail::print_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 216 · function

```
print_helper_t<T> boost::test_tools::tt_detail::print_helper(T const & t)
```

AST · строки 216–219

```
218 Возвращает print_helper_t<T>( t )
```

<a id="sym-1755934"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/print_helper.hpp, строка 225 · function

```
std::ostream & boost::test_tools::tt_detail::operator <<(std::ostream & ostr,print_helper_t<T> const & ph)
```

AST · строки 225–230

```
227 Вызывает print_log_value<T>()( ostr, ph.m_t )
229 Возвращает ostr
```

<a id="sym-1755935"></a>

## boost::test_tools::tt_detail::tolerance_manip::tolerance_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 44 · function

```
boost::test_tools::tt_detail::tolerance_manip::tolerance_manip(FPT const & tol)
```

AST · строки 44–44

```
44 Инициализирует — : m_value( tol )
44 Пустое тело функции.
```

<a id="sym-1755936"></a>

## boost::test_tools::tt_detail::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 55 · function

```
tolerance_manip<FPT> boost::test_tools::tt_detail::operator %(FPT v,tolerance_manip_delay const &)
```

AST · строки 55–61

```
57 Вызывает BOOST_STATIC_ASSERT_MSG( (fpc::tolerance_based<FPT>::value), "tolerance should be specified using a floating points type" )
60 Возвращает tolerance_manip<FPT>( FPT(v / 100) )
```

<a id="sym-1755937"></a>

## boost::test_tools::tt_detail::tolerance_evaluation_context::tolerance_evaluation_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 65 · function

```
boost::test_tools::tt_detail::tolerance_evaluation_context::tolerance_evaluation_context(FPT tol)
```

AST · строки 65–68

```
66 Инициализирует — : assertion_evaluation_context( true ) // has report , m_tolerance_context(tol)
68 Пустое тело функции.
```

<a id="sym-1755938"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 77 · function

```
assertion_evaluate_t<E> boost::test_tools::tt_detail::operator <<(assertion_evaluate_t<E> const & ae,tolerance_manip<FPT> const & tol)
```

AST с фрагментами · строки 77–83

```
79 Возвращает ae.stack_context( typename assertion_evaluate_t<E>::context_holder( new tolerance_evaluation_context<FPT>( tol.m_value )) )
```

<a id="sym-1755939"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 89 · function

```
unit_test::lazy_ostream & boost::test_tools::tt_detail::operator <<(unit_test::lazy_ostream & o,tolerance_manip<FPT> const &)
```

AST · строки 89–89

```
89 Возвращает o
```

<a id="sym-1755940"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 94 · function

```
std::ostream & boost::test_tools::tt_detail::operator <<(std::ostream & o,tolerance_manip<FPT> const &)
```

AST · строки 94–94

```
94 Возвращает o
```

<a id="sym-1755941"></a>

## boost::test_tools::tt_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 101 · function

```
assertion_type boost::test_tools::tt_detail::operator <<(assertion_type const &,tolerance_manip<FPT> const &)
```

Возвращает результат assertion_type с аргументами CHECK_BUILT_ASSERTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает assertion_type(CHECK_BUILT_ASSERTION)
```

<a id="sym-1755942"></a>

## boost::test_tools::tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 117 · function

```
tt_detail::tolerance_manip<FPT> boost::test_tools::tolerance(FPT v)
```

AST · строки 117–123

```
119 Вызывает BOOST_STATIC_ASSERT_MSG( (fpc::tolerance_based<FPT>::value), "tolerance only for floating points" )
122 Возвращает tt_detail::tolerance_manip<FPT>( v )
```

<a id="sym-1755943"></a>

## boost::test_tools::tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 130 · function

```
tt_detail::tolerance_manip<FPT> boost::test_tools::tolerance(fpc::percent_tolerance_t<FPT> v)
```

AST · строки 130–136

```
132 Вызывает BOOST_STATIC_ASSERT_MSG( (fpc::tolerance_based<FPT>::value), "tolerance only for floating points" )
135 Возвращает tt_detail::tolerance_manip<FPT>( static_cast<FPT>(v.m_value / 100) )
```

<a id="sym-1755944"></a>

## boost::test_tools::tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/detail/tolerance_manip.hpp, строка 142 · function

```
tt_detail::tolerance_manip_delay boost::test_tools::tolerance()
```

Возвращает результат tt_detail::tolerance_manip_delay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает tt_detail::tolerance_manip_delay()
```

<a id="sym-1755945"></a>

## boost::math::fpc::is_abstract_class_or_function::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 60 · prototype

```
char boost::math::fpc::is_abstract_class_or_function::test(U (*)[1])
```

Реализация для этой записи пока не установлена.

<a id="sym-1755946"></a>

## boost::math::fpc::is_abstract_class_or_function::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 61 · prototype

```
Two boost::math::fpc::is_abstract_class_or_function::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755947"></a>

## boost::math::fpc::percent_tolerance_t::percent_tolerance_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 109 · function

```
boost::math::fpc::percent_tolerance_t::percent_tolerance_t(FPT v)
```

AST · строки 109–109

```
109 Инициализирует — : m_value( v )
109 Пустое тело функции.
```

<a id="sym-1755948"></a>

## boost::math::fpc::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 117 · function

```
std::ostream & boost::math::fpc::operator <<(std::ostream & out,percent_tolerance_t<FPT> t)
```

Границы Ctags · строки 117–120

```
119 Возвращает out << t.m_value
```

<a id="sym-1755949"></a>

## boost::math::fpc::percent_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 126 · function

```
percent_tolerance_t<FPT> boost::math::fpc::percent_tolerance(FPT v)
```

AST · строки 126–129

```
128 Возвращает percent_tolerance_t<FPT>( v )
```

<a id="sym-1755950"></a>

## boost::math::fpc::fpc_detail::fpt_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 142 · function

```
FPT boost::math::fpc::fpc_detail::fpt_abs(FPT fpv)
```

AST · строки 142–145

```
144 Возвращает fpv < static_cast<FPT>(0) ? -fpv : fpv
```

<a id="sym-1755951"></a>

## boost::math::fpc::fpc_detail::fpt_specialized_limits::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 152 · function

```
FPT boost::math::fpc::fpc_detail::fpt_specialized_limits::min_value()
```

AST · строки 152–152

```
152 Возвращает (std::numeric_limits<FPT>::min)()
```

<a id="sym-1755952"></a>

## boost::math::fpc::fpc_detail::fpt_specialized_limits::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 153 · function

```
FPT boost::math::fpc::fpc_detail::fpt_specialized_limits::max_value()
```

AST · строки 153–153

```
153 Возвращает (std::numeric_limits<FPT>::max)()
```

<a id="sym-1755953"></a>

## boost::math::fpc::fpc_detail::fpt_non_specialized_limits::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 159 · function

```
FPT boost::math::fpc::fpc_detail::fpt_non_specialized_limits::min_value()
```

AST · строки 159–159

```
159 Возвращает static_cast<FPT>(0)
```

<a id="sym-1755954"></a>

## boost::math::fpc::fpc_detail::fpt_non_specialized_limits::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 160 · function

```
FPT boost::math::fpc::fpc_detail::fpt_non_specialized_limits::max_value()
```

AST · строки 160–160

```
160 Возвращает static_cast<FPT>(1000000)
```

<a id="sym-1755955"></a>

## boost::math::fpc::fpc_detail::safe_fpt_division

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 175 · function

```
FPT boost::math::fpc::fpc_detail::safe_fpt_division(FPT f1,FPT f2)
```

AST · строки 175–187

```
178 Если ( (f2 < static_cast<FPT>(1)) && (f1 > f2*fpt_limits<FPT>::max_value()) )
179   Возвращает fpt_limits<FPT>::max_value()
182 Если ( (fpt_abs(f1) <= fpt_limits<FPT>::min_value()) || ((f2 > static_cast<FPT>(1)) && (f1 < f2*fpt_limits<FPT>::min_value())) )
184   Возвращает static_cast<FPT>(0)
186 Возвращает f1/f2
```

<a id="sym-1755956"></a>

## boost::math::fpc::fpc_detail::fraction_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 193 · function

```
FPT boost::math::fpc::fpc_detail::fraction_tolerance(ToleranceType tolerance)
```

AST · строки 193–196

```
195 Возвращает static_cast<FPT>(tolerance)
```

<a id="sym-1755957"></a>

## boost::math::fpc::fpc_detail::fraction_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 202 · function

```
FPT2 boost::math::fpc::fpc_detail::fraction_tolerance(percent_tolerance_t<FPT> tolerance)
```

AST · строки 202–205

```
204 Возвращает FPT2(tolerance.m_value)*FPT2(0.01)
```

<a id="sym-1755958"></a>

## boost::math::fpc::close_at_tolerance::close_at_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 233 · function

```
boost::math::fpc::close_at_tolerance::close_at_tolerance(ToleranceType tolerance,fpc::strength fpc_strength=FPC_STRONG)
```

AST · строки 233–239

```
234 Инициализирует — : m_fraction_tolerance( fpc_detail::fraction_tolerance<FPT>( tolerance ) ) , m_strength( fpc_strength ) , m_tested_rel_diff( 0 )
238 Вызывает BOOST_ASSERT_MSG( m_fraction_tolerance >= FPT(0), "tolerance must not be negative!" )
```

<a id="sym-1755959"></a>

## boost::math::fpc::close_at_tolerance::fraction_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 243 · function

```
FPT boost::math::fpc::close_at_tolerance::fraction_tolerance() const
```

AST · строки 243–243

```
243 Возвращает m_fraction_tolerance
```

<a id="sym-1755960"></a>

## boost::math::fpc::close_at_tolerance::strength

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 246 · function

```
fpc::strength boost::math::fpc::close_at_tolerance::strength() const
```

AST · строки 246–246

```
246 Возвращает m_strength
```

<a id="sym-1755961"></a>

## boost::math::fpc::close_at_tolerance::tested_rel_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 249 · function

```
FPT boost::math::fpc::close_at_tolerance::tested_rel_diff() const
```

AST · строки 249–249

```
249 Возвращает m_tested_rel_diff
```

<a id="sym-1755962"></a>

## boost::math::fpc::close_at_tolerance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 262 · function

```
bool boost::math::fpc::close_at_tolerance::operator ()(FPT left,FPT right) const
```

AST · строки 262–274

```
264 Объявляет — FPT diff = fpc_detail::fpt_abs<FPT>( left - right );
265 Объявляет — FPT fraction_of_right = fpc_detail::safe_fpt_division( diff, fpc_detail::fpt_abs( right ) );
266 Объявляет — FPT fraction_of_left = fpc_detail::safe_fpt_division( diff, fpc_detail::fpt_abs( left ) );
268 Объявляет — FPT max_rel_diff = (std::max)( fraction_of_left, fraction_of_right );
269 Объявляет — FPT min_rel_diff = (std::min)( fraction_of_left, fraction_of_right );
271 Записывает в m_tested_rel_diff значение m_strength == FPC_STRONG ? max_rel_diff : min_rel_diff
273 Возвращает m_tested_rel_diff <= m_fraction_tolerance
```

<a id="sym-1755963"></a>

## boost::math::fpc::small_with_tolerance::small_with_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 300 · function

```
boost::math::fpc::small_with_tolerance::small_with_tolerance(FPT tolerance)
```

AST · строки 300–304

```
301 Инициализирует — : m_tolerance( tolerance )
303 Вызывает BOOST_ASSERT( m_tolerance >= FPT(0) )
```

<a id="sym-1755964"></a>

## boost::math::fpc::small_with_tolerance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 307 · function

```
bool boost::math::fpc::small_with_tolerance::operator ()(FPT fpv) const
```

AST · строки 307–310

```
309 Возвращает fpc::fpc_detail::fpt_abs( fpv ) <= m_tolerance
```

<a id="sym-1755965"></a>

## boost::math::fpc::is_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/floating_point_comparison.hpp, строка 323 · function

```
bool boost::math::fpc::is_small(FPT fpv,FPT tolerance)
```

AST · строки 323–326

```
325 Возвращает small_with_tolerance<FPT>( tolerance )( fpv )
```

<a id="sym-1755966"></a>

## boost::test_tools::assertion::op::compare_fpv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_op.hpp, строка 67 · function

```
assertion_result boost::test_tools::assertion::op::compare_fpv(Lhs const & lhs,Rhs const & rhs,OP * cmp_operator)
```

AST · строки 67–96

```
69 Объявляет — assertion_result result_direct_compare = cmp_operator->eval_direct(lhs, rhs);
70 Если (fpctraits<OP>::equality_logical_disjunction)
73   Если ( result_direct_compare )
74     Операция — result_direct_compare.message() << "operation" << OP::forward() << "on arguments yields 'true'."
75     Возвращает result_direct_compare
78   Объявляет — assertion_result result_eq = compare_fpv<FPT>(lhs, rhs, (op::EQ<Lhs, Rhs>*)0);
79   Записывает в result_direct_compare значение result_direct_compare || result_eq
80   Если ( !result_eq )
81     Операция — result_direct_compare.message() << "operation" << op::EQ<Lhs, Rhs>::forward() << "on arguments yields 'false': " << result_eq.message() << "."
83   Возвращает result_direct_compare
85 Если ( !result_direct_compare )
86   Операция — result_direct_compare.message() << "operation" << OP::forward() << " on arguments yields 'false'."
87   Возвращает result_direct_compare
90 Объявляет — assertion_result result_neq = compare_fpv<FPT>(lhs, rhs, (op::NE<Lhs, Rhs>*)0);
91 Записывает в result_direct_compare значение result_direct_compare && result_neq
92 Если ( !result_neq )
93   Операция — result_direct_compare.message() << "operation" << op::NE<Lhs, Rhs>::forward() << "on arguments yields 'false': " << result_neq.message() << "."
95 Возвращает result_direct_compare
```

<a id="sym-1755967"></a>

## boost::test_tools::assertion::op::compare_fpv_near_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_op.hpp, строка 102 · function

```
assertion_result boost::test_tools::assertion::op::compare_fpv_near_zero(FPT const & fpv,op::EQ<Lhs,Rhs> *)
```

AST · строки 102–111

```
104 Объявляет — fpc::small_with_tolerance<FPT> P( fpc_tolerance<FPT>() );
106 Объявляет — assertion_result ar( P( fpv ) );
107 Если ( !ar )
108   Операция — ar.message() << "absolute value exceeds tolerance [|" << fpv << "| > "<< fpc_tolerance<FPT>() << ']'
110 Возвращает ar
```

<a id="sym-1755968"></a>

## boost::test_tools::assertion::op::compare_fpv_near_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_op.hpp, строка 117 · function

```
assertion_result boost::test_tools::assertion::op::compare_fpv_near_zero(FPT const & fpv,op::NE<Lhs,Rhs> *)
```

AST · строки 117–125

```
119 Объявляет — fpc::small_with_tolerance<FPT> P( fpc_tolerance<FPT>() );
121 Объявляет — assertion_result ar( !P( fpv ) );
122 Если ( !ar )
123   Операция — ar.message() << "absolute value is within tolerance [|" << fpv << "| < "<< fpc_tolerance<FPT>() << ']'
124 Возвращает ar
```

<a id="sym-1755969"></a>

## boost::test_tools::assertion::op::compare_fpv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_op.hpp, строка 131 · function

```
assertion_result boost::test_tools::assertion::op::compare_fpv(Lhs const & lhs,Rhs const & rhs,op::EQ<Lhs,Rhs> *)
```

AST · строки 131–148

```
133 Если ( lhs == 0 )
134   Возвращает compare_fpv_near_zero<FPT>( rhs, (op::EQ<Lhs,Rhs>*)0 )
136 Иначе
136   Если ( rhs == 0)
137     Возвращает compare_fpv_near_zero<FPT>( lhs, (op::EQ<Lhs,Rhs>*)0 )
139   Иначе
140     Объявляет — fpc::close_at_tolerance<FPT> P( fpc_tolerance<FPT>(), fpc::FPC_STRONG );
142     Объявляет — assertion_result ar( P( lhs, rhs ) );
143     Если ( !ar )
144       Операция — ar.message() << "relative difference exceeds tolerance [" << P.tested_rel_diff() << " > " << P.fraction_tolerance() << ']'
146     Возвращает ar
```

<a id="sym-1755970"></a>

## boost::test_tools::assertion::op::compare_fpv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_op.hpp, строка 154 · function

```
assertion_result boost::test_tools::assertion::op::compare_fpv(Lhs const & lhs,Rhs const & rhs,op::NE<Lhs,Rhs> *)
```

AST · строки 154–172

```
156 Если ( lhs == 0 )
157   Возвращает compare_fpv_near_zero<FPT>( rhs, (op::NE<Lhs,Rhs>*)0 )
159 Иначе
159   Если ( rhs == 0 )
160     Возвращает compare_fpv_near_zero<FPT>( lhs, (op::NE<Lhs,Rhs>*)0 )
162   Иначе
163     Объявляет — fpc::close_at_tolerance<FPT> P( fpc_tolerance<FPT>(), fpc::FPC_WEAK );
165     Объявляет — assertion_result ar( !P( lhs, rhs ) );
166     Если ( !ar )
167       Операция — ar.message() << "relative difference is within tolerance [" << P.tested_rel_diff() << " < " << fpc_tolerance<FPT>() << ']'
170     Возвращает ar
```

<a id="sym-1755971"></a>

## boost::test_tools::fpc_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_tolerance.hpp, строка 37 · function

```
FPT & boost::test_tools::fpc_tolerance()
```

AST · строки 37–41

```
39 Объявляет — static FPT s_value = 0;
40 Возвращает s_value
```

<a id="sym-1755972"></a>

## boost::test_tools::local_fpc_tolerance::local_fpc_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_tolerance.hpp, строка 47 · function

```
boost::test_tools::local_fpc_tolerance::local_fpc_tolerance(FPT fraction_tolerance)
```

AST · строки 47–50

```
47 Инициализирует — : m_old_tolerance( fpc_tolerance<FPT>() )
49 Записывает в fpc_tolerance<FPT>() значение fraction_tolerance
```

<a id="sym-1755973"></a>

## boost::test_tools::local_fpc_tolerance::~local_fpc_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_tolerance.hpp, строка 52 · function

```
boost::test_tools::local_fpc_tolerance::~local_fpc_tolerance()
```

AST · строки 52–56

```
54 Если ( m_old_tolerance != (FPT)-1 )
55   Записывает в fpc_tolerance<FPT>() значение m_old_tolerance
```

<a id="sym-1755974"></a>

## boost::unit_test::decorator::tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_tolerance.hpp, строка 76 · function

```
fixture_t boost::unit_test::decorator::tolerance(FPT v)
```

AST · строки 76–80

```
78 Возвращает fixture_t( test_unit_fixture_ptr( new unit_test::class_based_fixture<test_tools::local_fpc_tolerance<FPT>,FPT>( v ) ) )
```

<a id="sym-1755975"></a>

## boost::unit_test::decorator::tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/fpc_tolerance.hpp, строка 86 · function

```
fixture_t boost::unit_test::decorator::tolerance(test_tools::fpc::percent_tolerance_t<FPT> v)
```

AST · строки 86–90

```
88 Возвращает fixture_t( test_unit_fixture_ptr( new unit_test::class_based_fixture<test_tools::local_fpc_tolerance<FPT>,FPT>( boost::math::fpc::fpc_detail::fraction_tolerance<FPT>( v ) ) ) )
```

<a id="sym-1755976"></a>

## boost::test_tools::tt_detail::BOOST_PP_REPEAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 92 · function

```
boost::test_tools::tt_detail::BOOST_PP_REPEAT(BOOST_TEST_MAX_PREDICATE_ARITY,IMPL_FRWD,_)
```

Результат определяет оператор == для левого операнда left и правого операнда right.

Границы Ctags · строки 92–108

```
107 Возвращает left == right
```

<a id="sym-1755977"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 112 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(char * left,char const * right)
```

AST · строки 112–112

```
112 Возвращает equal_impl( static_cast<char const*>(left), static_cast<char const*>(right) )
```

<a id="sym-1755978"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 113 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(char const * left,char * right)
```

AST · строки 113–113

```
113 Возвращает equal_impl( static_cast<char const*>(left), static_cast<char const*>(right) )
```

<a id="sym-1755979"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 114 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(char * left,char * right)
```

AST · строки 114–114

```
114 Возвращает equal_impl( static_cast<char const*>(left), static_cast<char const*>(right) )
```

<a id="sym-1755980"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 117 · prototype

```
BOOST_TEST_DECL assertion_result boost::test_tools::tt_detail::equal_impl(wchar_t const * left,wchar_t const * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1755981"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 118 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(wchar_t * left,wchar_t const * right)
```

AST · строки 118–118

```
118 Возвращает equal_impl( static_cast<wchar_t const*>(left), static_cast<wchar_t const*>(right) )
```

<a id="sym-1755982"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 119 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(wchar_t const * left,wchar_t * right)
```

AST · строки 119–119

```
119 Возвращает equal_impl( static_cast<wchar_t const*>(left), static_cast<wchar_t const*>(right) )
```

<a id="sym-1755983"></a>

## boost::test_tools::tt_detail::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 120 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl(wchar_t * left,wchar_t * right)
```

AST · строки 120–120

```
120 Возвращает equal_impl( static_cast<wchar_t const*>(left), static_cast<wchar_t const*>(right) )
```

<a id="sym-1755984"></a>

## boost::test_tools::tt_detail::equal_impl_frwd::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 128 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl_frwd::call_impl(Left const & left,Right const & right,mpl::false_) const
```

Возвращает результат equal_impl с аргументами  left, right . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает equal_impl( left, right )
```

<a id="sym-1755985"></a>

## boost::test_tools::tt_detail::equal_impl_frwd::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 135 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl_frwd::call_impl(Left const & left,Right const & right,mpl::true_) const
```

AST · строки 135–138

```
137 Возвращает (*this)( right, &left[0] )
```

<a id="sym-1755986"></a>

## boost::test_tools::tt_detail::equal_impl_frwd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 142 · function

```
assertion_result boost::test_tools::tt_detail::equal_impl_frwd::operator ()(Left const & left,Right const & right) const
```

AST · строки 142–146

```
144 Операция — typedef typename is_array<Left>::type left_is_array;
145 Возвращает call_impl( left, right, left_is_array() )
```

<a id="sym-1755987"></a>

## boost::test_tools::tt_detail::ne_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 153 · function

```
assertion_result boost::test_tools::tt_detail::ne_impl::operator ()(Left const & left,Right const & right)
```

AST · строки 153–156

```
155 Возвращает !equal_impl_frwd()( left, right )
```

<a id="sym-1755988"></a>

## boost::test_tools::tt_detail::lt_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 163 · function

```
assertion_result boost::test_tools::tt_detail::lt_impl::operator ()(Left const & left,Right const & right)
```

Результат определяет оператор < для левого операнда left и правого операнда right.

AST · строки 163–166

```
165 Возвращает left < right
```

<a id="sym-1755989"></a>

## boost::test_tools::tt_detail::le_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 173 · function

```
assertion_result boost::test_tools::tt_detail::le_impl::operator ()(Left const & left,Right const & right)
```

Результат определяет оператор <= для левого операнда left и правого операнда right.

AST · строки 173–176

```
175 Возвращает left <= right
```

<a id="sym-1755990"></a>

## boost::test_tools::tt_detail::gt_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 183 · function

```
assertion_result boost::test_tools::tt_detail::gt_impl::operator ()(Left const & left,Right const & right)
```

Результат определяет оператор > для левого операнда left и правого операнда right.

AST · строки 183–186

```
185 Возвращает left > right
```

<a id="sym-1755991"></a>

## boost::test_tools::tt_detail::ge_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 193 · function

```
assertion_result boost::test_tools::tt_detail::ge_impl::operator ()(Left const & left,Right const & right)
```

Результат определяет оператор >= для левого операнда left и правого операнда right.

AST · строки 193–196

```
195 Возвращает left >= right
```

<a id="sym-1755992"></a>

## boost::test_tools::tt_detail::equal_coll_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 203 · function

```
assertion_result boost::test_tools::tt_detail::equal_coll_impl::operator ()(Left left_begin,Left left_end,Right right_begin,Right right_end)
```

AST · строки 203–241

```
205 Объявляет — assertion_result pr( true );
206 Объявляет — std::size_t pos = 0;
208 Цикл — for( ; left_begin != left_end && right_begin != right_end; ++left_begin, ++right_begin, ++pos )
209   Если ( *left_begin != *right_begin )
210     Записывает в pr значение false
211     Операция — pr.message() << "\nMismatch at position " << pos << ": " << ::boost::test_tools::tt_detail::print_helper(*left_begin) << " != " << ::boost::test_tools::tt_detail::print_helper(*right_begin)
218 Если ( left_begin != left_end )
219   Объявляет — std::size_t r_size = pos;
220   Цикл с условием — while( left_begin != left_end )
221     Операция — ++pos
222     Операция — ++left_begin
225   Записывает в pr значение false
226   Операция — pr.message() << "\nCollections size mismatch: " << pos << " != " << r_size
229 Если ( right_begin != right_end )
230   Объявляет — std::size_t l_size = pos;
231   Цикл с условием — while( right_begin != right_end )
232     Операция — ++pos
233     Операция — ++right_begin
236   Записывает в pr значение false
237   Операция — pr.message() << "\nCollections size mismatch: " << l_size << " != " << pos
240 Возвращает pr
```

<a id="sym-1755993"></a>

## boost::test_tools::tt_detail::bitwise_equal_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 248 · function

```
assertion_result boost::test_tools::tt_detail::bitwise_equal_impl::operator ()(Left const & left,Right const & right)
```

AST · строки 248–273

```
250 Объявляет — assertion_result pr( true );
252 Объявляет — std::size_t left_bit_size = sizeof(Left)*CHAR_BIT;
253 Объявляет — std::size_t right_bit_size = sizeof(Right)*CHAR_BIT;
255 Объявляет — static Left const leftOne( 1 );
256 Объявляет — static Right const rightOne( 1 );
258 Объявляет — std::size_t total_bits = left_bit_size < right_bit_size ? left_bit_size : right_bit_size;
260 Цикл — for( std::size_t counter = 0; counter < total_bits; ++counter )
261   Если ( ( left & ( leftOne << counter ) ) != ( right & ( rightOne << counter ) ) )
262     Записывает в pr значение false
263     Операция — pr.message() << "\nMismatch at position " << counter
267 Если ( left_bit_size != right_bit_size )
268   Записывает в pr значение false
269   Операция — pr.message() << "\nOperands bit sizes mismatch: " << left_bit_size << " != " << right_bit_size
272 Возвращает pr
```

<a id="sym-1755994"></a>

## boost::test_tools::check_is_close_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 302 · function

```
assertion_result boost::test_tools::check_is_close_t::operator ()(FPT1 left,FPT2 right,ToleranceType tolerance) const
```

AST · строки 302–313

```
304 Операция — typedef typename tt_detail::comp_supertype<FPT1,FPT2>::type super_type;
305 Объявляет — fpc::close_at_tolerance<super_type> pred( tolerance, fpc::FPC_STRONG );
307 Объявляет — assertion_result ar( pred( static_cast<super_type>(left), static_cast<super_type>(right) ) );
309 Если ( !ar )
310   Операция — ar.message() << pred.tested_rel_diff()
312 Возвращает ar
```

<a id="sym-1755995"></a>

## boost::test_tools::check_is_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 320 · function

```
assertion_result boost::test_tools::check_is_close(FPT1 left,FPT2 right,ToleranceType tolerance)
```

AST · строки 320–323

```
322 Возвращает check_is_close_t()( left, right, tolerance )
```

<a id="sym-1755996"></a>

## boost::test_tools::check_is_small_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 337 · function

```
bool boost::test_tools::check_is_small_t::operator ()(FPT fpv,FPT tolerance) const
```

Возвращает результат fpc::is_small с аргументами  fpv, tolerance . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает fpc::is_small( fpv, tolerance )
```

<a id="sym-1755997"></a>

## boost::test_tools::check_is_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/old/impl.hpp, строка 347 · function

```
bool boost::test_tools::check_is_small(FPT fpv,FPT tolerance)
```

Возвращает результат fpc::is_small с аргументами  fpv, tolerance . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает fpc::is_small( fpv, tolerance )
```

<a id="sym-1755998"></a>

## boost::test_tools::output_test_stream::output_test_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 49 · prototype

```
boost::test_tools::output_test_stream::output_test_stream(const_string pattern_file_name=const_string (),bool match_or_save=true,bool text_or_binary=true)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755574)

Комментарий исходника

```
! Constructor
!
!@param[in] pattern_file_name indicates the name of the file for matching. If the
!           string is empty, the standard input or output streams are used instead
!           (depending on match_or_save)
!@param[in] match_or_save if true, the pattern file will be read, otherwise it will be
!           written
!@param[in] text_or_binary if false, opens the stream in binary mode. Otherwise the stream
!           is opened with default flags and the carriage returns are ignored.
```

<a id="sym-1755999"></a>

## boost::test_tools::output_test_stream::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 59 · prototype

```
assertion_result boost::test_tools::output_test_stream::is_empty(bool flush_stream=true)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755576)

Комментарий исходника

```
! Checks if the stream is empty
!
!@param[in] flush_stream if true, flushes the stream after the call
```

<a id="sym-1756000"></a>

## boost::test_tools::output_test_stream::check_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/test/tools/output_test_stream.hpp, строка 66 · prototype

```
assertion_result boost::test_tools::output_test_stream::check_length(std::size_t length,bool flush_stream=true)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755577)

Комментарий исходника

```
! Checks the length of the stream
!
!@param[in] length target length
!@param[in] flush_stream if true, flushes the stream after the call. Set to false to call
!           additional checks on the same content.
```

