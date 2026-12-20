# Записи 1726001–1727000

[По модулям](README.md) · [Предыдущий том](symbols-1726.md) · [Следующий том](symbols-1728.md)

<a id="sym-1726001"></a>

## boost::poly_collection::detail::head_closure_class::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 100 · function

```
return_type<Args &&...> boost::poly_collection::detail::head_closure_class::call(mp11::index_sequence<I...>,Args &&...args)
```

AST · строки 100–103

```
102 Возвращает f(std::get<I>(std::move(t))...,std::forward<Args>(args)...)
```

<a id="sym-1726002"></a>

## boost::poly_collection::detail::head_closure_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 106 · function

```
return_type<Args &&...> boost::poly_collection::detail::head_closure_class::operator ()(Args &&...args)
```

AST · строки 106–111

```
108 Возвращает call( mp11::make_index_sequence<sizeof...(HeadArgs)>{}, std::forward<Args>(args)...)
```

<a id="sym-1726003"></a>

## boost::poly_collection::detail::head_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 118 · function

```
head_closure_class<F,Args &&...> boost::poly_collection::detail::head_closure(const F & f,Args &&...args)
```

AST · строки 118–121

```
120 Возвращает {f,std::forward_as_tuple(std::forward<Args>(args)...)}
```

<a id="sym-1726004"></a>

## boost::poly_collection::detail::cast_return_class::cast_return_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 126 · function

```
boost::poly_collection::detail::cast_return_class::cast_return_class(const F & f)
```

AST · строки 126–126

```
126 Инициализирует — :f(f)
126 Пустое тело функции.
```

<a id="sym-1726005"></a>

## boost::poly_collection::detail::cast_return_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 129 · function

```
ReturnType boost::poly_collection::detail::cast_return_class::operator ()(Args &&...args) const
```

AST · строки 129–132

```
131 Возвращает static_cast<ReturnType>(f(std::forward<Args>(args)...))
```

<a id="sym-1726006"></a>

## boost::poly_collection::detail::cast_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 138 · function

```
cast_return_class<ReturnType,F> boost::poly_collection::detail::cast_return(const F & f)
```

AST · строки 138–141

```
140 Возвращает {f}
```

<a id="sym-1726007"></a>

## boost::poly_collection::detail::deref_to_class::deref_to_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 146 · function

```
boost::poly_collection::detail::deref_to_class::deref_to_class(const F & f)
```

AST · строки 146–146

```
146 Инициализирует — :f(f)
146 Пустое тело функции.
```

<a id="sym-1726008"></a>

## boost::poly_collection::detail::deref_to_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 149 · function

```
decltype(std::declval<F> ()(* args...)) boost::poly_collection::detail::deref_to_class::operator ()(Args &&...args)
```

Возвращает результат f с аргументами *args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает f(*args...)
```

<a id="sym-1726009"></a>

## boost::poly_collection::detail::deref_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 158 · function

```
deref_to_class<F> boost::poly_collection::detail::deref_to(const F & f)
```

AST · строки 158–161

```
160 Возвращает {f}
```

<a id="sym-1726010"></a>

## boost::poly_collection::detail::deref_1st_to_class::deref_1st_to_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 166 · function

```
boost::poly_collection::detail::deref_1st_to_class::deref_1st_to_class(const F & f)
```

AST · строки 166–166

```
166 Инициализирует — :f(f)
166 Пустое тело функции.
```

<a id="sym-1726011"></a>

## boost::poly_collection::detail::deref_1st_to_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 169 · function

```
decltype(std::declval<F> ()(* arg,std::forward<Args> (args)...)) boost::poly_collection::detail::deref_1st_to_class::operator ()(Arg && arg,Args &&...args)
```

AST · строки 169–173

```
172 Возвращает f(*arg,std::forward<Args>(args)...)
```

<a id="sym-1726012"></a>

## boost::poly_collection::detail::deref_1st_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 179 · function

```
deref_1st_to_class<F> boost::poly_collection::detail::deref_1st_to(const F & f)
```

AST · строки 179–182

```
181 Возвращает {f}
```

<a id="sym-1726013"></a>

## boost::poly_collection::detail::transparent_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/functional.hpp, строка 187 · function

```
auto boost::poly_collection::detail::transparent_equal_to::operator ()(T && x,U && y) const
```

AST · строки 187–192

```
191 Возвращает std::forward<T>(x)==std::forward<U>(y)
```

<a id="sym-1726014"></a>

## std::is_void::is_final_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/is_final.hpp, строка 41 · function

```
bool std::is_void::is_final_f()
```

AST · строки 41–45

```
43 Объявляет — using namespace ::boost::poly_collection::detail::is_final_fallback;
44 Возвращает is_final<T>::value
```

<a id="sym-1726015"></a>

## std::is_void::is_invocable_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/is_invocable.hpp, строка 55 · function

```
bool std::is_void::is_invocable_f()
```

AST · строки 55–59

```
57 Объявляет — using namespace ::boost::poly_collection::detail::is_invocable_fallback;
58 Возвращает is_invocable<F,Args...>::value
```

<a id="sym-1726016"></a>

## std::is_void::is_invocable_r_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/is_invocable.hpp, строка 62 · function

```
bool std::is_void::is_invocable_r_f()
```

AST · строки 62–66

```
64 Объявляет — using namespace ::boost::poly_collection::detail::is_invocable_fallback;
65 Возвращает is_invocable_r<R,F,Args...>::value
```

<a id="sym-1726017"></a>

## boost::poly_collection::detail::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 61 · function

```
boost::poly_collection::detail::iterator_impl::iterator_impl(const_segment_map_iterator mapit,const_segment_map_iterator mapend)
```

AST · строки 61–67

```
63 Инициализирует — : mapit{mapit},mapend{mapend}
66 Вызывает next_segment_position()
```

<a id="sym-1726018"></a>

## boost::poly_collection::detail::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 69 · function

```
boost::poly_collection::detail::iterator_impl::iterator_impl(const_segment_map_iterator mapit_,const_segment_map_iterator mapend_,const_segment_base_iterator segpos_)
```

AST · строки 69–78

```
71 Инициализирует — : mapit{mapit_},mapend{mapend_},segpos{segpos_}
74 Если (mapit!=mapend&&segpos==sentinel())
75   Операция — ++mapit
76   Вызывает next_segment_position()
```

<a id="sym-1726019"></a>

## boost::poly_collection::detail::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 81 · prototype

```
boost::poly_collection::detail::iterator_impl::iterator_impl()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726020"></a>

## boost::poly_collection::detail::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 82 · prototype

```
boost::poly_collection::detail::iterator_impl::iterator_impl(const iterator_impl &)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726021"></a>

## boost::poly_collection::detail::iterator_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 83 · prototype

```
iterator_impl & boost::poly_collection::detail::iterator_impl::operator =(const iterator_impl &)
```

Явное объявление · строки 83–83

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726022"></a>

## boost::poly_collection::detail::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 86 · function

```
boost::poly_collection::detail::iterator_impl::iterator_impl(const iterator_impl<PolyCollection,Const2> & x)
```

AST · строки 86–87

```
86 Инициализирует — : mapit{x.mapit},mapend{x.mapend},segpos{x.segpos}
87 Пустое тело функции.
```

<a id="sym-1726023"></a>

## boost::poly_collection::detail::iterator_impl::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 97 · function

```
value_type & boost::poly_collection::detail::iterator_impl::dereference() const
```

Границы Ctags · строки 97–98

```
98 Возвращает const_cast<value_type&>(*segpos)
```

<a id="sym-1726024"></a>

## boost::poly_collection::detail::iterator_impl::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 99 · function

```
bool boost::poly_collection::detail::iterator_impl::equal(const iterator_impl & x) const
```

Результат определяет оператор == для левого операнда segpos и правого операнда x.segpos.

AST · строки 99–99

```
99 Возвращает segpos==x.segpos
```

<a id="sym-1726025"></a>

## boost::poly_collection::detail::iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 101 · function

```
void boost::poly_collection::detail::iterator_impl::increment()
```

AST · строки 101–107

```
103 Если (++segpos==sentinel())
104   Операция — ++mapit
105   Вызывает next_segment_position()
```

<a id="sym-1726026"></a>

## boost::poly_collection::detail::iterator_impl::next_segment_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 109 · function

```
void boost::poly_collection::detail::iterator_impl::next_segment_position()
```

AST · строки 109–116

```
111 Цикл — for(;mapit!=mapend;++mapit)
112   Записывает в segpos значение segment().begin()
113   Если (segpos!=sentinel())
113     Завершает вызов без значения
115 Записывает в segpos значение nullptr
```

<a id="sym-1726027"></a>

## boost::poly_collection::detail::iterator_impl::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 118 · function

```
segment_type & boost::poly_collection::detail::iterator_impl::segment()
```

Границы Ctags · строки 118–119

```
119 Возвращает const_cast<segment_type&>(mapit->second)
```

<a id="sym-1726028"></a>

## boost::poly_collection::detail::iterator_impl::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 120 · function

```
const segment_type & boost::poly_collection::detail::iterator_impl::segment() const
```

Границы Ctags · строки 120–120

```
120 Возвращает mapit->second
```

<a id="sym-1726029"></a>

## boost::poly_collection::detail::iterator_impl::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 122 · function

```
const_segment_base_sentinel boost::poly_collection::detail::iterator_impl::sentinel() const
```

AST · строки 122–123

```
123 Возвращает segment().sentinel()
```

<a id="sym-1726030"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 157 · function

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl(const_segment_map_iterator mapit,Iterator it)
```

AST файла · строки 157–162

```
159 Инициализирует — : local_iterator_impl::iterator_adaptor_{BaseIterator(it)}, mapit{mapit}
162 Пустое тело функции.
```

<a id="sym-1726031"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 167 · prototype

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726032"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 168 · prototype

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl(const local_iterator_impl &)
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726033"></a>

## boost::poly_collection::detail::local_iterator_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 169 · prototype

```
local_iterator_impl & boost::poly_collection::detail::local_iterator_impl::operator =(const local_iterator_impl &)
```

Явное объявление · строки 169–169

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726034"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 177 · function

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl(const local_iterator_impl<PolyCollection,BaseIterator2> & x)
```

AST файла · строки 177–180

```
178 Инициализирует — : local_iterator_impl::iterator_adaptor_{x.base()}, mapit{x.mapit}
180 Пустое тело функции.
```

<a id="sym-1726035"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 189 · function

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl(const local_iterator_impl<PolyCollection,BaseIterator2> & x)
```

AST файла · строки 189–192

```
190 Инициализирует — : local_iterator_impl::iterator_adaptor_{BaseIterator(x.base())}, mapit{x.mapit}
192 Пустое тело функции.
```

<a id="sym-1726036"></a>

## boost::poly_collection::detail::local_iterator_impl::local_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 202 · function

```
boost::poly_collection::detail::local_iterator_impl::local_iterator_impl(const local_iterator_impl<PolyCollection,BaseIterator2> & x)
```

AST файла · строки 202–206

```
203 Инициализирует — : local_iterator_impl::iterator_adaptor_{ base_iterator_from(x.segment(),x.base())}, mapit{x.mapit}
206 Пустое тело функции.
```

<a id="sym-1726037"></a>

## boost::poly_collection::detail::local_iterator_impl::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 212 · function

```
std::iterator_traits<BaseIterator>::reference boost::poly_collection::detail::local_iterator_impl::operator [](DifferenceType n) const
```

AST · строки 212–212

```
212 Возвращает *(*this+n)
```

<a id="sym-1726038"></a>

## boost::poly_collection::detail::local_iterator_impl::base_iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 222 · function

```
BaseIterator boost::poly_collection::detail::local_iterator_impl::base_iterator_from(const segment_type & s,BaseIterator2 it)
```

AST · строки 222–227

```
225 Объявляет — segment_base_iterator bit=s.begin();
226 Возвращает BaseIterator{bit+(it-static_cast<BaseIterator2>(bit))}
```

<a id="sym-1726039"></a>

## boost::poly_collection::detail::local_iterator_impl::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 229 · function

```
base_iterator boost::poly_collection::detail::local_iterator_impl::base() const
```

Возвращает результат local_iterator_impl::iterator_adaptor_::base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает local_iterator_impl::iterator_adaptor_::base()
```

<a id="sym-1726040"></a>

## boost::poly_collection::detail::local_iterator_impl::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 234 · function

```
const typename PolyCollection::type_index & boost::poly_collection::detail::local_iterator_impl::type_info() const
```

Границы Ctags · строки 234–237

```
236 Возвращает mapit->first
```

<a id="sym-1726041"></a>

## boost::poly_collection::detail::local_iterator_impl::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 239 · function

```
segment_type & boost::poly_collection::detail::local_iterator_impl::segment()
```

Границы Ctags · строки 239–242

```
241 Возвращает const_cast<segment_type&>(mapit->second)
```

<a id="sym-1726042"></a>

## boost::poly_collection::detail::local_iterator_impl::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_impl.hpp, строка 244 · function

```
const segment_type & boost::poly_collection::detail::local_iterator_impl::segment() const
```

Границы Ctags · строки 244–247

```
246 Возвращает mapit->second
```

<a id="sym-1726043"></a>

## boost::poly_collection::detail::iterator_traits::base_segment_info_iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 87 · function

```
base_segment_info_iterator boost::poly_collection::detail::iterator_traits::base_segment_info_iterator_from(iterator it)
```

AST · строки 87–87

```
87 Возвращает it.mapit
```

<a id="sym-1726044"></a>

## boost::poly_collection::detail::iterator_traits::base_segment_info_iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 90 · function

```
base_segment_info_iterator boost::poly_collection::detail::iterator_traits::base_segment_info_iterator_from(local_base_iterator it)
```

AST · строки 90–91

```
91 Возвращает it.mapit
```

<a id="sym-1726045"></a>

## boost::poly_collection::detail::iterator_traits::end_base_segment_info_iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 94 · function

```
base_segment_info_iterator boost::poly_collection::detail::iterator_traits::end_base_segment_info_iterator_from(iterator it)
```

AST · строки 94–94

```
94 Возвращает it.mapend
```

<a id="sym-1726046"></a>

## boost::poly_collection::detail::iterator_traits::local_base_iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 97 · function

```
local_base_iterator boost::poly_collection::detail::iterator_traits::local_base_iterator_from(iterator it)
```

AST · строки 97–100

```
99 Возвращает {it.mapit,model_type::nonconst_iterator(it.segpos)}
```

<a id="sym-1726047"></a>

## boost::poly_collection::detail::iterator_traits::iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 103 · function

```
iterator boost::poly_collection::detail::iterator_traits::iterator_from(local_base_iterator lbit,base_segment_info_iterator mapend)
```

AST · строки 103–107

```
106 Возвращает {lbit.mapit,mapend.base(),lbit.base()}
```

<a id="sym-1726048"></a>

## boost::poly_collection::detail::iterator_traits::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/iterator_traits.hpp, строка 110 · function

```
decltype(model_type::template index<T> ()) boost::poly_collection::detail::iterator_traits::index()
```

AST · строки 110–113

```
112 Возвращает model_type::template index<T>()
```

<a id="sym-1726049"></a>

## boost::poly_collection::detail::packed_segment::final_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 49 · prototype

```
M::final_type boost::poly_collection::detail::packed_segment::final_type_helper(M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726050"></a>

## boost::poly_collection::detail::packed_segment::final_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 50 · prototype

```
Concrete boost::poly_collection::detail::packed_segment::final_type_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726051"></a>

## boost::poly_collection::detail::packed_segment::~packed_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 76 · prototype

```
boost::poly_collection::detail::packed_segment::~packed_segment()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726052"></a>

## boost::poly_collection::detail::packed_segment::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 78 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::make(const segment_allocator_type & al)
```

Возвращает результат new_ с аргументами al,al. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает new_(al,al)
```

<a id="sym-1726053"></a>

## boost::poly_collection::detail::packed_segment::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 83 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::copy() const
```

AST · строки 83–86

```
85 Возвращает new_(s.get_allocator(),store{s})
```

<a id="sym-1726054"></a>

## boost::poly_collection::detail::packed_segment::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 88 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::copy(const Allocator & al) const
```

Возвращает результат new_ с аргументами al,store{s,al}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает new_(al,store{s,al})
```

<a id="sym-1726055"></a>

## boost::poly_collection::detail::packed_segment::empty_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 93 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::empty_copy(const Allocator & al) const
```

Возвращает результат new_ с аргументами al,al. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает new_(al,al)
```

<a id="sym-1726056"></a>

## boost::poly_collection::detail::packed_segment::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 98 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::move(const Allocator & al)
```

AST · строки 98–101

```
100 Возвращает new_(al,store{std::move(s),al})
```

<a id="sym-1726057"></a>

## boost::poly_collection::detail::packed_segment::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 103 · function

```
bool boost::poly_collection::detail::packed_segment::equal(const segment_backend & x) const
```

AST · строки 103–106

```
105 Возвращает s==static_cast<const packed_segment&>(x).s
```

<a id="sym-1726058"></a>

## boost::poly_collection::detail::packed_segment::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 108 · function

```
Allocator boost::poly_collection::detail::packed_segment::get_allocator() const
```

Возвращает результат s.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает s.get_allocator()
```

<a id="sym-1726059"></a>

## boost::poly_collection::detail::packed_segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 110 · function

```
base_iterator boost::poly_collection::detail::packed_segment::begin() const
```

Возвращает результат nv_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает nv_begin()
```

<a id="sym-1726060"></a>

## boost::poly_collection::detail::packed_segment::nv_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 112 · function

```
base_iterator boost::poly_collection::detail::packed_segment::nv_begin() const
```

AST · строки 112–115

```
114 Возвращает {value_ptr(s.data()),sizeof(store_value_type)}
```

<a id="sym-1726061"></a>

## boost::poly_collection::detail::packed_segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 117 · function

```
base_iterator boost::poly_collection::detail::packed_segment::end() const
```

Возвращает результат nv_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает nv_end()
```

<a id="sym-1726062"></a>

## boost::poly_collection::detail::packed_segment::nv_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 119 · function

```
base_iterator boost::poly_collection::detail::packed_segment::nv_end() const
```

AST · строки 119–122

```
121 Возвращает {value_ptr(s.data()+s.size()),sizeof(store_value_type)}
```

<a id="sym-1726063"></a>

## boost::poly_collection::detail::packed_segment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 124 · function

```
bool boost::poly_collection::detail::packed_segment::empty() const
```

Возвращает результат nv_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает nv_empty()
```

<a id="sym-1726064"></a>

## boost::poly_collection::detail::packed_segment::nv_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 125 · function

```
bool boost::poly_collection::detail::packed_segment::nv_empty() const
```

Возвращает результат s.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает s.empty()
```

<a id="sym-1726065"></a>

## boost::poly_collection::detail::packed_segment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 126 · function

```
std::size_t boost::poly_collection::detail::packed_segment::size() const
```

Возвращает результат nv_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает nv_size()
```

<a id="sym-1726066"></a>

## boost::poly_collection::detail::packed_segment::nv_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 127 · function

```
std::size_t boost::poly_collection::detail::packed_segment::nv_size() const
```

Возвращает результат s.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает s.size()
```

<a id="sym-1726067"></a>

## boost::poly_collection::detail::packed_segment::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 128 · function

```
std::size_t boost::poly_collection::detail::packed_segment::max_size() const
```

Возвращает результат nv_max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает nv_max_size()
```

<a id="sym-1726068"></a>

## boost::poly_collection::detail::packed_segment::nv_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 129 · function

```
std::size_t boost::poly_collection::detail::packed_segment::nv_max_size() const
```

Возвращает результат s.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает s.max_size()
```

<a id="sym-1726069"></a>

## boost::poly_collection::detail::packed_segment::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 130 · function

```
std::size_t boost::poly_collection::detail::packed_segment::capacity() const
```

Возвращает результат nv_capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает nv_capacity()
```

<a id="sym-1726070"></a>

## boost::poly_collection::detail::packed_segment::nv_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 131 · function

```
std::size_t boost::poly_collection::detail::packed_segment::nv_capacity() const
```

Возвращает результат s.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает s.capacity()
```

<a id="sym-1726071"></a>

## boost::poly_collection::detail::packed_segment::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 132 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::reserve(std::size_t n)
```

Возвращает результат nv_reserve с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает nv_reserve(n)
```

<a id="sym-1726072"></a>

## boost::poly_collection::detail::packed_segment::nv_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 133 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::nv_reserve(std::size_t n)
```

AST · строки 133–134

```
134 Вызывает s.reserve(n)
134 Возвращает sentinel()
```

<a id="sym-1726073"></a>

## boost::poly_collection::detail::packed_segment::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 135 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::shrink_to_fit()
```

Возвращает результат nv_shrink_to_fit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает nv_shrink_to_fit()
```

<a id="sym-1726074"></a>

## boost::poly_collection::detail::packed_segment::nv_shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 136 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::nv_shrink_to_fit()
```

AST · строки 136–137

```
137 Вызывает s.shrink_to_fit()
137 Возвращает sentinel()
```

<a id="sym-1726075"></a>

## boost::poly_collection::detail::packed_segment::nv_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 140 · function

```
range boost::poly_collection::detail::packed_segment::nv_emplace(Iterator p,Args &&...args)
```

AST · строки 140–146

```
142 Возвращает range_from( s.emplace( iterator_from(p), value_holder_emplacing_ctor,std::forward<Args>(args)...))
```

<a id="sym-1726076"></a>

## boost::poly_collection::detail::packed_segment::nv_emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 149 · function

```
range boost::poly_collection::detail::packed_segment::nv_emplace_back(Args &&...args)
```

AST · строки 149–153

```
151 Вызывает s.emplace_back(value_holder_emplacing_ctor,std::forward<Args>(args)...)
152 Возвращает range_from(s.size()-1)
```

<a id="sym-1726077"></a>

## boost::poly_collection::detail::packed_segment::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 155 · function

```
range boost::poly_collection::detail::packed_segment::push_back(const_value_pointer x)
```

AST · строки 155–156

```
156 Возвращает nv_push_back(const_concrete_ref(x))
```

<a id="sym-1726078"></a>

## boost::poly_collection::detail::packed_segment::nv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 158 · function

```
range boost::poly_collection::detail::packed_segment::nv_push_back(const Concrete & x)
```

AST · строки 158–162

```
160 Вызывает s.emplace_back(x)
161 Возвращает range_from(s.size()-1)
```

<a id="sym-1726079"></a>

## boost::poly_collection::detail::packed_segment::push_back_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 164 · function

```
range boost::poly_collection::detail::packed_segment::push_back_move(value_pointer x)
```

AST · строки 164–165

```
165 Возвращает nv_push_back(std::move(concrete_ref(x)))
```

<a id="sym-1726080"></a>

## boost::poly_collection::detail::packed_segment::nv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 167 · function

```
range boost::poly_collection::detail::packed_segment::nv_push_back(Concrete && x)
```

AST · строки 167–171

```
169 Вызывает s.emplace_back(std::move(x))
170 Возвращает range_from(s.size()-1)
```

<a id="sym-1726081"></a>

## boost::poly_collection::detail::packed_segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 173 · function

```
range boost::poly_collection::detail::packed_segment::insert(const_base_iterator p,const_value_pointer x)
```

AST · строки 173–174

```
174 Возвращает nv_insert(const_iterator(p),const_concrete_ref(x))
```

<a id="sym-1726082"></a>

## boost::poly_collection::detail::packed_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 176 · function

```
range boost::poly_collection::detail::packed_segment::nv_insert(const_iterator p,const Concrete & x)
```

AST · строки 176–179

```
178 Возвращает range_from(s.emplace(iterator_from(p),x))
```

<a id="sym-1726083"></a>

## boost::poly_collection::detail::packed_segment::insert_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 181 · function

```
range boost::poly_collection::detail::packed_segment::insert_move(const_base_iterator p,value_pointer x)
```

AST · строки 181–182

```
182 Возвращает nv_insert(const_iterator(p),std::move(concrete_ref(x)))
```

<a id="sym-1726084"></a>

## boost::poly_collection::detail::packed_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 184 · function

```
range boost::poly_collection::detail::packed_segment::nv_insert(const_iterator p,Concrete && x)
```

AST · строки 184–187

```
186 Возвращает range_from(s.emplace(iterator_from(p),std::move(x)))
```

<a id="sym-1726085"></a>

## boost::poly_collection::detail::packed_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 190 · function

```
range boost::poly_collection::detail::packed_segment::nv_insert(InputIterator first,InputIterator last)
```

AST · строки 190–194

```
192 Возвращает nv_insert( const_iterator(concrete_ptr(s.data()+s.size())),first,last)
```

<a id="sym-1726086"></a>

## boost::poly_collection::detail::packed_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 197 · function

```
range boost::poly_collection::detail::packed_segment::nv_insert(const_iterator p,InputIterator first,InputIterator last)
```

AST с фрагментами · строки 197–208

```
199 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_LIBSTDCXX_VERSION,<40900)
202   Объявляет — auto n=const_store_value_type_ptr(p)-s.data();
203   Вызывает s.insert(s.begin()+n,first,last)
204   Возвращает range_from(static_cast<std::size_t>(n))
205   Ветка препроцессора — #else
206     Возвращает range_from(s.insert(iterator_from(p),first,last))
```

<a id="sym-1726087"></a>

## boost::poly_collection::detail::packed_segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 210 · function

```
range boost::poly_collection::detail::packed_segment::erase(const_base_iterator p)
```

AST · строки 210–211

```
211 Возвращает nv_erase(const_iterator(p))
```

<a id="sym-1726088"></a>

## boost::poly_collection::detail::packed_segment::nv_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 213 · function

```
range boost::poly_collection::detail::packed_segment::nv_erase(const_iterator p)
```

AST · строки 213–216

```
215 Возвращает range_from(s.erase(iterator_from(p)))
```

<a id="sym-1726089"></a>

## boost::poly_collection::detail::packed_segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 218 · function

```
range boost::poly_collection::detail::packed_segment::erase(const_base_iterator first,const_base_iterator last)
```

AST · строки 218–219

```
219 Возвращает nv_erase(const_iterator(first),const_iterator(last))
```

<a id="sym-1726090"></a>

## boost::poly_collection::detail::packed_segment::nv_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 221 · function

```
range boost::poly_collection::detail::packed_segment::nv_erase(const_iterator first,const_iterator last)
```

AST · строки 221–224

```
223 Возвращает range_from(s.erase(iterator_from(first),iterator_from(last)))
```

<a id="sym-1726091"></a>

## boost::poly_collection::detail::packed_segment::erase_till_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 226 · function

```
range boost::poly_collection::detail::packed_segment::erase_till_end(const_base_iterator first)
```

AST · строки 226–229

```
228 Возвращает range_from(s.erase(iterator_from(first),s.end()))
```

<a id="sym-1726092"></a>

## boost::poly_collection::detail::packed_segment::erase_from_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 231 · function

```
range boost::poly_collection::detail::packed_segment::erase_from_begin(const_base_iterator last)
```

AST · строки 231–234

```
233 Возвращает range_from(s.erase(s.begin(),iterator_from(last)))
```

<a id="sym-1726093"></a>

## boost::poly_collection::detail::packed_segment::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 236 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::clear()
```

Возвращает результат nv_clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает nv_clear()
```

<a id="sym-1726094"></a>

## boost::poly_collection::detail::packed_segment::nv_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 237 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::nv_clear()
```

AST · строки 237–237

```
237 Вызывает s.clear()
237 Возвращает sentinel()
```

<a id="sym-1726095"></a>

## boost::poly_collection::detail::packed_segment::new_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 241 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::packed_segment::new_(segment_allocator_type al,Args &&...args)
```

AST · строки 241–253

```
244 Объявляет — auto p=std::allocator_traits<segment_allocator_type>::allocate(al,1);
245 Защищённый блок — try
246   Операция — ::new ((void*)p) packed_segment{std::forward<Args>(args)...}
248   Обработчик исключения — catch(...)
249     Вызывает std::allocator_traits<segment_allocator_type>::deallocate(al,p,1)
250     Выбрасывает исключение — throw;
252 Возвращает {p,&delete_}
```

<a id="sym-1726096"></a>

## boost::poly_collection::detail::packed_segment::delete_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 255 · function

```
void boost::poly_collection::detail::packed_segment::delete_(segment_backend * p)
```

AST · строки 255–261

```
257 Объявляет — auto q=static_cast<packed_segment*>(p);
258 Объявляет — auto al=segment_allocator_type{q->s.get_allocator()};
259 Вызывает q->~packed_segment()
260 Вызывает std::allocator_traits<segment_allocator_type>::deallocate(al,q,1)
```

<a id="sym-1726097"></a>

## boost::poly_collection::detail::packed_segment::packed_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 263 · function

```
boost::poly_collection::detail::packed_segment::packed_segment(const Allocator & al)
```

AST · строки 263–263

```
263 Инициализирует — :s{typename store::allocator_type{al}}
263 Пустое тело функции.
```

<a id="sym-1726098"></a>

## boost::poly_collection::detail::packed_segment::packed_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 264 · function

```
boost::poly_collection::detail::packed_segment::packed_segment(store && s)
```

AST · строки 264–264

```
264 Инициализирует — :s{std::move(s)}
264 Пустое тело функции.
```

<a id="sym-1726099"></a>

## boost::poly_collection::detail::packed_segment::concrete_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 266 · function

```
Concrete & boost::poly_collection::detail::packed_segment::concrete_ref(value_pointer p)
```

Границы Ctags · строки 266–269

```
268 Возвращает *static_cast<Concrete*>(p)
```

<a id="sym-1726100"></a>

## boost::poly_collection::detail::packed_segment::const_concrete_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 271 · function

```
const Concrete & boost::poly_collection::detail::packed_segment::const_concrete_ref(const_value_pointer p)
```

Границы Ctags · строки 271–274

```
273 Возвращает *static_cast<const Concrete*>(p)
```

<a id="sym-1726101"></a>

## boost::poly_collection::detail::packed_segment::concrete_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 276 · function

```
Concrete * boost::poly_collection::detail::packed_segment::concrete_ptr(store_value_type * p)
```

AST · строки 276–280

```
278 Возвращает reinterpret_cast<Concrete*>( static_cast<value_holder_base<final_type>*>(p))
```

<a id="sym-1726102"></a>

## boost::poly_collection::detail::packed_segment::const_concrete_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 282 · function

```
const Concrete * boost::poly_collection::detail::packed_segment::const_concrete_ptr(const store_value_type * p)
```

AST · строки 282–285

```
284 Возвращает concrete_ptr(const_cast<store_value_type*>(p))
```

<a id="sym-1726103"></a>

## boost::poly_collection::detail::packed_segment::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 287 · function

```
value_type * boost::poly_collection::detail::packed_segment::value_ptr(const store_value_type * p)
```

AST · строки 287–290

```
289 Возвращает const_cast<value_type*>(Model::value_ptr(const_concrete_ptr(p)))
```

<a id="sym-1726104"></a>

## boost::poly_collection::detail::packed_segment::const_store_value_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 292 · function

```
const store_value_type * boost::poly_collection::detail::packed_segment::const_store_value_type_ptr(const Concrete * p)
```

AST · строки 292–297

```
295 Возвращает static_cast<const store_value_type*>( reinterpret_cast<const value_holder_base<final_type>*>(p))
```

<a id="sym-1726105"></a>

## boost::poly_collection::detail::packed_segment::iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 305 · function

```
store_iterator boost::poly_collection::detail::packed_segment::iterator_from(const_base_iterator p)
```

AST · строки 305–308

```
307 Возвращает iterator_from(static_cast<const_iterator>(p))
```

<a id="sym-1726106"></a>

## boost::poly_collection::detail::packed_segment::iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 310 · function

```
store_iterator boost::poly_collection::detail::packed_segment::iterator_from(const_iterator p)
```

AST · строки 310–313

```
312 Возвращает s.begin()+(const_store_value_type_ptr(p)-s.data())
```

<a id="sym-1726107"></a>

## boost::poly_collection::detail::packed_segment::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 315 · function

```
base_sentinel boost::poly_collection::detail::packed_segment::sentinel() const
```

AST · строки 315–321

```
317 Возвращает base_iterator{ value_ptr(s.data()+s.size()), sizeof(store_value_type) }
```

<a id="sym-1726108"></a>

## boost::poly_collection::detail::packed_segment::range_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 323 · function

```
range boost::poly_collection::detail::packed_segment::range_from(const_store_iterator it) const
```

AST · строки 323–329

```
325 Возвращает { {value_ptr(s.data()+(it-s.begin())),sizeof(store_value_type)}, sentinel() }
```

<a id="sym-1726109"></a>

## boost::poly_collection::detail::packed_segment::range_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/packed_segment.hpp, строка 331 · function

```
range boost::poly_collection::detail::packed_segment::range_from(std::size_t n) const
```

AST · строки 331–337

```
333 Возвращает { {value_ptr(s.data()+n),sizeof(store_value_type)}, sentinel() }
```

<a id="sym-1726110"></a>

## boost::poly_collection::common_impl::poly_collection::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 152 · function

```
decltype(Model::template index<T> ()) boost::poly_collection::common_impl::poly_collection::index()
```

AST · строки 152–153

```
153 Возвращает Model::template index<T>()
```

<a id="sym-1726111"></a>

## boost::poly_collection::common_impl::poly_collection::subindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 155 · function

```
decltype(Model::subindex (x)) boost::poly_collection::common_impl::poly_collection::subindex(const T & x)
```

Возвращает результат Model::subindex с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–156

```
156 Возвращает Model::subindex(x)
```

<a id="sym-1726112"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::const_base_segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 181 · prototype

```
boost::poly_collection::common_impl::poly_collection::const_base_segment_info::const_base_segment_info(const const_base_segment_info &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726113"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 182 · prototype

```
const_base_segment_info & boost::poly_collection::common_impl::poly_collection::const_base_segment_info::operator =(const const_base_segment_info &)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726114"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 184 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::const_base_segment_info::begin() const
```

AST · строки 184–185

```
185 Возвращает {it,it->second.begin()}
```

<a id="sym-1726115"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 186 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::const_base_segment_info::end() const
```

AST · строки 186–187

```
187 Возвращает {it,it->second.end()}
```

<a id="sym-1726116"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 188 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает begin()
```

<a id="sym-1726117"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 189 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает end()
```

<a id="sym-1726118"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 192 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_base_segment_info::begin() const
```

AST · строки 192–193

```
193 Возвращает const_local_iterator<T>{begin()}
```

<a id="sym-1726119"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 195 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_base_segment_info::end() const
```

AST · строки 195–196

```
196 Возвращает const_local_iterator<T>{end()}
```

<a id="sym-1726120"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 198 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cbegin() const
```

AST · строки 198–198

```
198 Возвращает begin<T>()
```

<a id="sym-1726121"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 200 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_base_segment_info::cend() const
```

AST · строки 200–200

```
200 Возвращает end<T>()
```

<a id="sym-1726122"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 202 · function

```
const type_index & boost::poly_collection::common_impl::poly_collection::const_base_segment_info::type_info() const
```

Границы Ctags · строки 202–202

```
202 Возвращает it->first
```

<a id="sym-1726123"></a>

## boost::poly_collection::common_impl::poly_collection::const_base_segment_info::const_base_segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 207 · function

```
boost::poly_collection::common_impl::poly_collection::const_base_segment_info::const_base_segment_info(const_segment_map_iterator it)
```

AST · строки 207–207

```
207 Инициализирует — :it{it}
207 Пустое тело функции.
```

<a id="sym-1726124"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::base_segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 215 · prototype

```
boost::poly_collection::common_impl::poly_collection::base_segment_info::base_segment_info(const base_segment_info &)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726125"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 216 · prototype

```
base_segment_info & boost::poly_collection::common_impl::poly_collection::base_segment_info::operator =(const base_segment_info &)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726126"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 221 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::base_segment_info::begin()
```

AST · строки 221–222

```
222 Возвращает {this->it,this->it->second.begin()}
```

<a id="sym-1726127"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 223 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::base_segment_info::end()
```

AST · строки 223–224

```
224 Возвращает {this->it,this->it->second.end()}
```

<a id="sym-1726128"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 227 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::base_segment_info::begin()
```

AST · строки 227–227

```
227 Возвращает local_iterator<T>{begin()}
```

<a id="sym-1726129"></a>

## boost::poly_collection::common_impl::poly_collection::base_segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 229 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::base_segment_info::end()
```

AST · строки 229–229

```
229 Возвращает local_iterator<T>{end()}
```

<a id="sym-1726130"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::const_segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 241 · prototype

```
boost::poly_collection::common_impl::poly_collection::const_segment_info::const_segment_info(const const_segment_info &)
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726131"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 242 · prototype

```
const_segment_info & boost::poly_collection::common_impl::poly_collection::const_segment_info::operator =(const const_segment_info &)
```

Явное объявление · строки 242–242

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726132"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 244 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_segment_info::begin() const
```

AST · строки 244–245

```
245 Возвращает {it,it->second.begin()}
```

<a id="sym-1726133"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 246 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_segment_info::end() const
```

AST · строки 246–247

```
247 Возвращает {it,it->second.end()}
```

<a id="sym-1726134"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 248 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_segment_info::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает begin()
```

<a id="sym-1726135"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 249 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::const_segment_info::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает end()
```

<a id="sym-1726136"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_info::const_segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 254 · function

```
boost::poly_collection::common_impl::poly_collection::const_segment_info::const_segment_info(const_segment_map_iterator it)
```

AST · строки 254–254

```
254 Инициализирует — :it{it}
254 Пустое тело функции.
```

<a id="sym-1726137"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info::segment_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 263 · prototype

```
boost::poly_collection::common_impl::poly_collection::segment_info::segment_info(const segment_info &)
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726138"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 264 · prototype

```
segment_info & boost::poly_collection::common_impl::poly_collection::segment_info::operator =(const segment_info &)
```

Явное объявление · строки 264–264

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726139"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 269 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::segment_info::begin()
```

AST · строки 269–270

```
270 Возвращает {this->it,this->it->second.begin()}
```

<a id="sym-1726140"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 271 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::segment_info::end()
```

AST · строки 271–272

```
272 Возвращает {this->it,this->it->second.end()}
```

<a id="sym-1726141"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 291 · function

```
boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl(const_segment_map_iterator it)
```

AST · строки 291–292

```
291 Инициализирует — : segment_info_iterator_impl::iterator_adaptor_{it}
292 Пустое тело функции.
```

<a id="sym-1726142"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 295 · prototype

```
boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726143"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 296 · prototype

```
boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl(const segment_info_iterator_impl &)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726144"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 297 · prototype

```
segment_info_iterator_impl & boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::operator =(const segment_info_iterator_impl &)
```

Явное объявление · строки 297–297

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726145"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 306 · function

```
boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::segment_info_iterator_impl(const segment_info_iterator_impl<SegmentInfo2> & x)
```

AST · строки 306–308

```
307 Инициализирует — : segment_info_iterator_impl::iterator_adaptor_{x.base()}
308 Пустое тело функции.
```

<a id="sym-1726146"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 316 · function

```
segment_info_iterator_impl & boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::operator =(const segment_info_iterator_impl<SegmentInfo2> & x)
```

Границы Ctags · строки 316–321

```
319 Записывает в this->base_reference() значение x.base()
320 Возвращает *this
```

<a id="sym-1726147"></a>

## boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 331 · function

```
SegmentInfo boost::poly_collection::common_impl::poly_collection::segment_info_iterator_impl::dereference() const
```

Возвращает результат this->base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает this->base()
```

<a id="sym-1726148"></a>

## boost::poly_collection::common_impl::poly_collection::nonconst_hlp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 342 · prototype

```
Iterator boost::poly_collection::common_impl::poly_collection::nonconst_hlp(Iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726149"></a>

## boost::poly_collection::common_impl::poly_collection::nonconst_hlp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 343 · prototype

```
iterator boost::poly_collection::common_impl::poly_collection::nonconst_hlp(const_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726150"></a>

## boost::poly_collection::common_impl::poly_collection::nonconst_hlp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 344 · prototype

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::nonconst_hlp(const_local_base_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726151"></a>

## boost::poly_collection::common_impl::poly_collection::nonconst_hlp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 346 · prototype

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::nonconst_hlp(const_local_iterator<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726152"></a>

## boost::poly_collection::common_impl::poly_collection::nonconst_hlp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 347 · prototype

```
base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::nonconst_hlp(const_base_segment_info_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726153"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::const_segment_traversal_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 357 · prototype

```
boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::const_segment_traversal_info(const const_segment_traversal_info &)
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726154"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 358 · prototype

```
const_segment_traversal_info & boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::operator =(const const_segment_traversal_info &)
```

Явное объявление · строки 358–358

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726155"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 361 · function

```
const_base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::begin() const
```

Возвращает результат pmap->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–362

```
362 Возвращает pmap->cbegin()
```

<a id="sym-1726156"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 363 · function

```
const_base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::end() const
```

Возвращает результат pmap->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает pmap->cend()
```

<a id="sym-1726157"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 364 · function

```
const_base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает begin()
```

<a id="sym-1726158"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 365 · function

```
const_base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает end()
```

<a id="sym-1726159"></a>

## boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::const_segment_traversal_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 370 · function

```
boost::poly_collection::common_impl::poly_collection::const_segment_traversal_info::const_segment_traversal_info(const segment_map & map)
```

AST · строки 370–371

```
370 Инициализирует — : pmap{const_cast<segment_map*>(&map)}
371 Пустое тело функции.
```

<a id="sym-1726160"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal_info::segment_traversal_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 379 · prototype

```
boost::poly_collection::common_impl::poly_collection::segment_traversal_info::segment_traversal_info(const segment_traversal_info &)
```

Явное объявление · строки 379–379

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726161"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 380 · prototype

```
segment_traversal_info & boost::poly_collection::common_impl::poly_collection::segment_traversal_info::operator =(const segment_traversal_info &)
```

Явное объявление · строки 380–380

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726162"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal_info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 385 · function

```
base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::segment_traversal_info::begin()
```

Возвращает результат this->pmap->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает this->pmap->cbegin()
```

<a id="sym-1726163"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal_info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 386 · function

```
base_segment_info_iterator boost::poly_collection::common_impl::poly_collection::segment_traversal_info::end()
```

Возвращает результат this->pmap->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает this->pmap->cend()
```

<a id="sym-1726164"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 396 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection()
```

Передаёт управление initialize_map без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–396

```
396 Вызывает initialize_map()
```

<a id="sym-1726165"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 398 · prototype

```
boost::poly_collection::common_impl::poly_collection::poly_collection(const poly_collection &)
```

Явное объявление · строки 398–398

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726166"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 400 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection(poly_collection && x)
```

AST · строки 400–403

```
400 Инициализирует — :poly_collection{x.get_allocator()}
402 Вызывает map.swap(x.map)
```

<a id="sym-1726167"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 405 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection(const allocator_type & al)
```

AST · строки 405–409

```
405 Инициализирует — : map{segment_map_allocator_type{al}}
408 Вызывает initialize_map()
```

<a id="sym-1726168"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 411 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection(const poly_collection & x,const allocator_type & al)
```

AST · строки 411–412

```
411 Инициализирует — : map{x.map,segment_map_allocator_type{al}}
412 Пустое тело функции.
```

<a id="sym-1726169"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 414 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection(poly_collection && x,const allocator_type & al)
```

AST · строки 414–421

```
414 Инициализирует — :map{al}
416 Объявляет — segment_map m2{x.get_allocator()};
417 Вызывает initialize_map(m2)
418 Вызывает m2.swap(x.map)
419 Объявляет — segment_map m3{std::move(m2),al};
420 Вызывает map.swap(m3)
```

<a id="sym-1726170"></a>

## boost::poly_collection::common_impl::poly_collection::poly_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 424 · function

```
boost::poly_collection::common_impl::poly_collection::poly_collection(InputIterator first,InputIterator last,const allocator_type & al=allocator_type{})
```

AST · строки 424–430

```
426 Инициализирует — : poly_collection{segment_map_allocator_type{al}}
429 Вызывает this->insert(first,last)
```

<a id="sym-1726171"></a>

## boost::poly_collection::common_impl::poly_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 434 · prototype

```
poly_collection & boost::poly_collection::common_impl::poly_collection::operator =(const poly_collection &)
```

Явное объявление · строки 434–434

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726172"></a>

## boost::poly_collection::common_impl::poly_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 436 · function

```
poly_collection & boost::poly_collection::common_impl::poly_collection::operator =(poly_collection && x)
```

Границы Ctags · строки 436–445

```
438 Если (this!=std::addressof(x))
439   Объявляет — segment_map m2{x.get_allocator()};
440   Вызывает initialize_map(m2)
441   Вызывает m2.swap(x.map)
442   Записывает в map значение std::move(m2)
444 Возвращает *this
```

<a id="sym-1726173"></a>

## boost::poly_collection::common_impl::poly_collection::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 447 · function

```
allocator_type boost::poly_collection::common_impl::poly_collection::get_allocator() const
```

Возвращает результат map.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает map.get_allocator()
```

<a id="sym-1726174"></a>

## boost::poly_collection::common_impl::poly_collection::register_types

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 457 · function

```
void boost::poly_collection::common_impl::poly_collection::register_types()
```

AST · строки 457–462

```
459 Вызывает mp11::mp_for_each< mp11::mp_transform<mp11::mp_identity,mp11::mp_list<T...>> >(create_segment{map})
```

<a id="sym-1726175"></a>

## boost::poly_collection::common_impl::poly_collection::is_registered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 468 · function

```
bool boost::poly_collection::common_impl::poly_collection::is_registered(const type_index & info) const
```

AST · строки 468–471

```
470 Возвращает map.find(info)!=map.end()
```

<a id="sym-1726176"></a>

## boost::poly_collection::common_impl::poly_collection::is_registered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 479 · function

```
bool boost::poly_collection::common_impl::poly_collection::is_registered() const
```

AST · строки 479–482

```
481 Возвращает is_registered(index<T>())
```

<a id="sym-1726177"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 486 · function

```
iterator boost::poly_collection::common_impl::poly_collection::begin()
```

AST · строки 486–486

```
486 Возвращает {map.begin(),map.end()}
```

<a id="sym-1726178"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 487 · function

```
iterator boost::poly_collection::common_impl::poly_collection::end()
```

AST · строки 487–487

```
487 Возвращает {map.end(),map.end()}
```

<a id="sym-1726179"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 488 · function

```
const_iterator boost::poly_collection::common_impl::poly_collection::begin() const
```

AST · строки 488–488

```
488 Возвращает {map.begin(),map.end()}
```

<a id="sym-1726180"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 489 · function

```
const_iterator boost::poly_collection::common_impl::poly_collection::end() const
```

AST · строки 489–489

```
489 Возвращает {map.end(),map.end()}
```

<a id="sym-1726181"></a>

## boost::poly_collection::common_impl::poly_collection::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 490 · function

```
const_iterator boost::poly_collection::common_impl::poly_collection::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает begin()
```

<a id="sym-1726182"></a>

## boost::poly_collection::common_impl::poly_collection::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 491 · function

```
const_iterator boost::poly_collection::common_impl::poly_collection::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает end()
```

<a id="sym-1726183"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 493 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::begin(const type_index & info)
```

AST · строки 493–497

```
495 Объявляет — auto it=get_map_iterator_for(info);
496 Возвращает {it,segment(it).begin()}
```

<a id="sym-1726184"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 499 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::end(const type_index & info)
```

AST · строки 499–503

```
501 Объявляет — auto it=get_map_iterator_for(info);
502 Возвращает {it,segment(it).end()}
```

<a id="sym-1726185"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 505 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::begin(const type_index & info) const
```

AST · строки 505–509

```
507 Объявляет — auto it=get_map_iterator_for(info);
508 Возвращает {it,segment(it).begin()}
```

<a id="sym-1726186"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 511 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::end(const type_index & info) const
```

AST · строки 511–515

```
513 Объявляет — auto it=get_map_iterator_for(info);
514 Возвращает {it,segment(it).end()}
```

<a id="sym-1726187"></a>

## boost::poly_collection::common_impl::poly_collection::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 517 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::cbegin(const type_index & info) const
```

Возвращает результат begin с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–518

```
518 Возвращает begin(info)
```

<a id="sym-1726188"></a>

## boost::poly_collection::common_impl::poly_collection::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 519 · function

```
const_local_base_iterator boost::poly_collection::common_impl::poly_collection::cend(const type_index & info) const
```

Возвращает результат end с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–520

```
520 Возвращает end(info)
```

<a id="sym-1726189"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 523 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::begin()
```

AST · строки 523–527

```
525 Объявляет — auto it=get_map_iterator_for(index<T>());
526 Возвращает {it,segment(it).template begin<T>()}
```

<a id="sym-1726190"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 530 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::end()
```

AST · строки 530–534

```
532 Объявляет — auto it=get_map_iterator_for(index<T>());
533 Возвращает {it,segment(it).template end<T>()}
```

<a id="sym-1726191"></a>

## boost::poly_collection::common_impl::poly_collection::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 537 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::begin() const
```

AST · строки 537–541

```
539 Объявляет — auto it=get_map_iterator_for(index<T>());
540 Возвращает {it,segment(it).template begin<T>()}
```

<a id="sym-1726192"></a>

## boost::poly_collection::common_impl::poly_collection::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 544 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::end() const
```

AST · строки 544–548

```
546 Объявляет — auto it=get_map_iterator_for(index<T>());
547 Возвращает {it,segment(it).template end<T>()}
```

<a id="sym-1726193"></a>

## boost::poly_collection::common_impl::poly_collection::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 551 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::cbegin() const
```

AST · строки 551–551

```
551 Возвращает begin<T>()
```

<a id="sym-1726194"></a>

## boost::poly_collection::common_impl::poly_collection::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 554 · function

```
const_local_iterator<T> boost::poly_collection::common_impl::poly_collection::cend() const
```

AST · строки 554–554

```
554 Возвращает end<T>()
```

<a id="sym-1726195"></a>

## boost::poly_collection::common_impl::poly_collection::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 556 · function

```
base_segment_info boost::poly_collection::common_impl::poly_collection::segment(const type_index & info)
```

Возвращает результат get_map_iterator_for с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает get_map_iterator_for(info)
```

<a id="sym-1726196"></a>

## boost::poly_collection::common_impl::poly_collection::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 561 · function

```
const_base_segment_info boost::poly_collection::common_impl::poly_collection::segment(const type_index & info) const
```

Возвращает результат get_map_iterator_for с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает get_map_iterator_for(info)
```

<a id="sym-1726197"></a>

## boost::poly_collection::common_impl::poly_collection::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 567 · function

```
segment_info<T> boost::poly_collection::common_impl::poly_collection::segment()
```

AST · строки 567–567

```
567 Возвращает get_map_iterator_for(index<T>())
```

<a id="sym-1726198"></a>

## boost::poly_collection::common_impl::poly_collection::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 570 · function

```
const_segment_info<T> boost::poly_collection::common_impl::poly_collection::segment() const
```

AST · строки 570–571

```
571 Возвращает get_map_iterator_for(index<T>())
```

<a id="sym-1726199"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 573 · function

```
segment_traversal_info boost::poly_collection::common_impl::poly_collection::segment_traversal()
```

AST · строки 573–573

```
573 Возвращает map
```

<a id="sym-1726200"></a>

## boost::poly_collection::common_impl::poly_collection::segment_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 574 · function

```
const_segment_traversal_info boost::poly_collection::common_impl::poly_collection::segment_traversal() const
```

AST · строки 574–574

```
574 Возвращает map
```

<a id="sym-1726201"></a>

## boost::poly_collection::common_impl::poly_collection::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 578 · function

```
bool boost::poly_collection::common_impl::poly_collection::empty() const
```

AST · строки 578–582

```
580 Перебор — for(const auto& x:map)
580   Если (!x.second.empty())
580     Возвращает false
581 Возвращает true
```

<a id="sym-1726202"></a>

## boost::poly_collection::common_impl::poly_collection::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 584 · function

```
bool boost::poly_collection::common_impl::poly_collection::empty(const type_index & info) const
```

AST · строки 584–587

```
586 Возвращает segment(get_map_iterator_for(info)).empty()
```

<a id="sym-1726203"></a>

## boost::poly_collection::common_impl::poly_collection::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 590 · function

```
bool boost::poly_collection::common_impl::poly_collection::empty() const
```

AST · строки 590–593

```
592 Возвращает segment(get_map_iterator_for(index<T>())).template empty<T>()
```

<a id="sym-1726204"></a>

## boost::poly_collection::common_impl::poly_collection::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 595 · function

```
size_type boost::poly_collection::common_impl::poly_collection::size() const
```

AST · строки 595–600

```
597 Объявляет — size_type res=0;
598 Перебор — for(const auto& x:map)
598   Обновляет res операцией += с x.second.size()
599 Возвращает res
```

<a id="sym-1726205"></a>

## boost::poly_collection::common_impl::poly_collection::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 602 · function

```
size_type boost::poly_collection::common_impl::poly_collection::size(const type_index & info) const
```

AST · строки 602–605

```
604 Возвращает segment(get_map_iterator_for(info)).size()
```

<a id="sym-1726206"></a>

## boost::poly_collection::common_impl::poly_collection::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 608 · function

```
size_type boost::poly_collection::common_impl::poly_collection::size() const
```

AST · строки 608–611

```
610 Возвращает segment(get_map_iterator_for(index<T>())).template size<T>()
```

<a id="sym-1726207"></a>

## boost::poly_collection::common_impl::poly_collection::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 613 · function

```
size_type boost::poly_collection::common_impl::poly_collection::max_size(const type_index & info) const
```

AST · строки 613–616

```
615 Возвращает segment(get_map_iterator_for(info)).max_size()
```

<a id="sym-1726208"></a>

## boost::poly_collection::common_impl::poly_collection::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 619 · function

```
size_type boost::poly_collection::common_impl::poly_collection::max_size() const
```

AST · строки 619–622

```
621 Возвращает segment(get_map_iterator_for(index<T>())).template max_size<T>()
```

<a id="sym-1726209"></a>

## boost::poly_collection::common_impl::poly_collection::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 624 · function

```
size_type boost::poly_collection::common_impl::poly_collection::capacity(const type_index & info) const
```

AST · строки 624–627

```
626 Возвращает segment(get_map_iterator_for(info)).capacity()
```

<a id="sym-1726210"></a>

## boost::poly_collection::common_impl::poly_collection::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 630 · function

```
size_type boost::poly_collection::common_impl::poly_collection::capacity() const
```

AST · строки 630–633

```
632 Возвращает segment(get_map_iterator_for(index<T>())).template capacity<T>()
```

<a id="sym-1726211"></a>

## boost::poly_collection::common_impl::poly_collection::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 635 · function

```
void boost::poly_collection::common_impl::poly_collection::reserve(size_type n)
```

AST · строки 635–638

```
637 Перебор — for(auto& x:map)
637   Вызывает x.second.reserve(n)
```

<a id="sym-1726212"></a>

## boost::poly_collection::common_impl::poly_collection::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 640 · function

```
void boost::poly_collection::common_impl::poly_collection::reserve(const type_index & info,size_type n)
```

AST · строки 640–643

```
642 Вызывает segment(get_map_iterator_for(info)).reserve(n)
```

<a id="sym-1726213"></a>

## boost::poly_collection::common_impl::poly_collection::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 646 · function

```
void boost::poly_collection::common_impl::poly_collection::reserve(size_type n)
```

AST · строки 646–651

```
650 Вызывает segment(get_map_iterator_for<T>()).template reserve<T>(n)
```

<a id="sym-1726214"></a>

## boost::poly_collection::common_impl::poly_collection::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 653 · function

```
void boost::poly_collection::common_impl::poly_collection::shrink_to_fit()
```

AST · строки 653–656

```
655 Перебор — for(auto& x:map)
655   Вызывает x.second.shrink_to_fit()
```

<a id="sym-1726215"></a>

## boost::poly_collection::common_impl::poly_collection::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 658 · function

```
void boost::poly_collection::common_impl::poly_collection::shrink_to_fit(const type_index & info)
```

AST · строки 658–661

```
660 Вызывает segment(get_map_iterator_for(info)).shrink_to_fit()
```

<a id="sym-1726216"></a>

## boost::poly_collection::common_impl::poly_collection::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 664 · function

```
void boost::poly_collection::common_impl::poly_collection::shrink_to_fit()
```

AST · строки 664–667

```
666 Вызывает segment(get_map_iterator_for(index<T>())).template shrink_to_fit<T>()
```

<a id="sym-1726217"></a>

## boost::poly_collection::common_impl::poly_collection::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 672 · function

```
iterator boost::poly_collection::common_impl::poly_collection::emplace(Args &&...args)
```

AST · строки 672–679

```
674 Объявляет — auto it=get_map_iterator_for<T>();
675 Возвращает { it,map.end(), segment(it).template emplace_back<T>(std::forward<Args>(args)...) }
```

<a id="sym-1726218"></a>

## boost::poly_collection::common_impl::poly_collection::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 682 · function

```
iterator boost::poly_collection::common_impl::poly_collection::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 682–692

```
684 Объявляет — auto it=get_map_iterator_for<T>();
685 Возвращает { it,map.end(), hint.mapit==it? /* hint in segment */ segment(it).template emplace<T>( hint.segpos,std::forward<Args>(args)...): segment(it).template emplace_back<T>(std::forward<Args>(args)...) }
```

<a id="sym-1726219"></a>

## boost::poly_collection::common_impl::poly_collection::emplace_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 696 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::emplace_pos(local_base_iterator pos,Args &&...args)
```

AST · строки 696–700

```
698 Возвращает emplace_pos<T>( const_local_base_iterator{pos},std::forward<Args>(args)...)
```

<a id="sym-1726220"></a>

## boost::poly_collection::common_impl::poly_collection::emplace_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 704 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::emplace_pos(const_local_base_iterator pos,Args &&...args)
```

AST · строки 704–711

```
706 Вызывает BOOST_ASSERT(pos.type_info()==index<T>())
707 Возвращает { pos.mapit, pos.segment().template emplace<T>(pos.base(),std::forward<Args>(args)...) }
```

<a id="sym-1726221"></a>

## boost::poly_collection::common_impl::poly_collection::emplace_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 715 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::emplace_pos(local_iterator<T> pos,Args &&...args)
```

AST · строки 715–719

```
717 Возвращает emplace_pos( const_local_iterator<T>{pos},std::forward<Args>(args)...)
```

<a id="sym-1726222"></a>

## boost::poly_collection::common_impl::poly_collection::emplace_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 723 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::emplace_pos(const_local_iterator<T> pos,Args &&...args)
```

AST · строки 723–729

```
725 Возвращает { pos.mapit, pos.segment().template emplace<T>(pos.base(),std::forward<Args>(args)...) }
```

<a id="sym-1726223"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 732 · function

```
iterator boost::poly_collection::common_impl::poly_collection::insert(T && x)
```

AST · строки 732–736

```
734 Объявляет — auto it=get_map_iterator_for(x);
735 Возвращает {it,map.end(),push_back(segment(it),std::forward<T>(x))}
```

<a id="sym-1726224"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 743 · function

```
iterator boost::poly_collection::common_impl::poly_collection::insert(const_iterator hint,T && x)
```

AST · строки 743–752

```
745 Объявляет — auto it=get_map_iterator_for(x);
746 Возвращает { it,map.end(), hint.mapit==it? /* hint in segment */ segment(it).insert(hint.segpos,std::forward<T>(x)): push_back(segment(it),std::forward<T>(x)) }
```

<a id="sym-1726225"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 760 · function

```
nonconst_version<local_iterator_impl<BaseIterator>> boost::poly_collection::common_impl::poly_collection::insert(local_iterator_impl<BaseIterator> pos,T && x)
```

AST · строки 760–767

```
762 Вызывает BOOST_ASSERT(pos.type_info()==subindex(x))
763 Возвращает { pos.mapit, pos.segment().insert(pos.base(),std::forward<T>(x)) }
```

<a id="sym-1726226"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 774 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(InputIterator first,InputIterator last)
```

AST · строки 774–777

```
776 Цикл — for(;first!=last;++first)
776   Вызывает insert(*first)
```

<a id="sym-1726227"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 784 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(InputIterator first,InputIterator last)
```

AST · строки 784–792

```
786 Если (first==last)
786   Завершает вызов без значения
790 Объявляет — auto& seg=segment(get_map_iterator_for(*first));
791 Вызывает seg.insert(first,last)
```

<a id="sym-1726228"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 795 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(iterator_impl<Const> first,iterator_impl<Const> last)
```

AST · строки 795–801

```
797 Цикл — for(;first!=last;++first)
798   Объявляет — auto& seg=segment(get_map_iterator_for(*first,first.segment()));
799   Вызывает push_back(seg,*first)
```

<a id="sym-1726229"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 804 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(local_iterator_impl<BaseIterator> first,local_iterator_impl<BaseIterator> last)
```

AST · строки 804–814

```
808 Если (first==last)
808   Завершает вызов без значения
812 Объявляет — auto& seg=segment(get_map_iterator_for(*first,first.segment()));
813 Тело цикла — do
813   Вызывает seg.push_back(*first)
813 Условие продолжения — (++first!=last)
```

<a id="sym-1726230"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 821 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(const_iterator hint,InputIterator first,InputIterator last)
```

AST · строки 821–831

```
823 Цикл — for(;first!=last;++first)
824   Объявляет — auto it=get_map_iterator_for(*first);
825   Если (hint.mapit==it)
826     Записывает в hint значение {it,map.end(),segment(it).insert(hint.segpos,*first)}
827     Операция — ++hint
829   Иначе
829     Вызывает push_back(segment(it),*first)
```

<a id="sym-1726231"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 838 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(const_iterator hint,InputIterator first,InputIterator last)
```

AST · строки 838–848

```
840 Если (first==last)
840   Завершает вызов без значения
844 Объявляет — auto it=get_map_iterator_for(*first);
845 Объявляет — auto& seg=segment(it);
846 Если (hint.mapit==it)
846   Вызывает seg.insert(hint.segpos,first,last)
847 Иначе
847   Вызывает seg.insert(first,last)
```

<a id="sym-1726232"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 851 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(const_iterator hint,iterator_impl<Const> first,iterator_impl<Const> last)
```

AST · строки 851–862

```
854 Цикл — for(;first!=last;++first)
855   Объявляет — auto it=get_map_iterator_for(*first,first.segment());
856   Если (hint.mapit==it)
857     Записывает в hint значение {it,map.end(),segment(it).insert(hint.segpos,*first)}
858     Операция — ++hint
860   Иначе
860     Вызывает push_back(segment(it),*first)
```

<a id="sym-1726233"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 865 · function

```
void boost::poly_collection::common_impl::poly_collection::insert(const_iterator hint,local_iterator_impl<BaseIterator> first,local_iterator_impl<BaseIterator> last)
```

AST · строки 865–885

```
870 Если (first==last)
870   Завершает вызов без значения
874 Объявляет — auto it=get_map_iterator_for(*first,first.segment());
875 Объявляет — auto& seg=segment(it);
876 Если (hint.mapit==it)
877   Тело цикла — do
878     Записывает в hint значение {it,map.end(),seg.insert(hint.segpos,*first)}
879     Операция — ++hint
877   Условие продолжения — (++first!=last)
882 Иначе
883   Тело цикла — do
883     Вызывает push_back(seg,*first)
883   Условие продолжения — (++first!=last)
```

<a id="sym-1726234"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 891 · function

```
local_base_iterator boost::poly_collection::common_impl::poly_collection::insert(const_local_base_iterator pos,InputIterator first,InputIterator last)
```

AST · строки 891–904

```
894 Объявляет — auto& seg=pos.segment();
895 Объявляет — auto it=Model::nonconst_iterator(pos.base());
896 Объявляет — size_type n=0;
898 Цикл — for(;first!=last;++first)
899   Вызывает BOOST_ASSERT(pos.type_info()==subindex(*first))
900   Записывает в it значение std::next(seg.insert(it,*first))
901   Операция — ++n
903 Возвращает {pos.mapit,it-n}
```

<a id="sym-1726235"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 907 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::insert(const_local_iterator<T> pos,InputIterator first,InputIterator last)
```

AST · строки 907–920

```
910 Объявляет — auto& seg=pos.segment();
911 Объявляет — segment_iterator<T> it=Model::nonconst_iterator(pos.base());
912 Объявляет — size_type n=0;
914 Цикл — for(;first!=last;++first)
915   Записывает в it значение std::next( static_cast<segment_iterator<T>>(local_insert<T>(seg,it,*first)))
917   Операция — ++n
919 Возвращает {pos.mapit,it-n}
```

<a id="sym-1726236"></a>

## boost::poly_collection::common_impl::poly_collection::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 923 · function

```
local_iterator<T> boost::poly_collection::common_impl::poly_collection::insert(local_iterator<T> pos,InputIterator first,InputIterator last)
```

Возвращает результат insert с аргументами const_local_iterator<T>{pos},first,last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–927

```
926 Возвращает insert(const_local_iterator<T>{pos},first,last)
```

<a id="sym-1726237"></a>

## boost::poly_collection::common_impl::poly_collection::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 929 · function

```
iterator boost::poly_collection::common_impl::poly_collection::erase(const_iterator pos)
```

AST · строки 929–932

```
931 Возвращает {pos.mapit,pos.mapend,pos.segment().erase(pos.segpos)}
```

<a id="sym-1726238"></a>

## boost::poly_collection::common_impl::poly_collection::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 936 · function

```
nonconst_version<local_iterator_impl<BaseIterator>> boost::poly_collection::common_impl::poly_collection::erase(local_iterator_impl<BaseIterator> pos)
```

AST · строки 936–939

```
938 Возвращает {pos.mapit,pos.segment().erase(pos.base())}
```

<a id="sym-1726239"></a>

## boost::poly_collection::common_impl::poly_collection::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 941 · function

```
iterator boost::poly_collection::common_impl::poly_collection::erase(const_iterator first,const_iterator last)
```

AST · строки 941–973

```
943 Объявляет — const_segment_map_iterator fseg=first.mapit, lseg=last.mapit, end=first.mapend;
947 Если (fseg!=lseg)
950   Вызывает segment(fseg).erase_till_end(first.segpos)
954   Цикл с условием — while(++fseg!=lseg)
954     Вызывает segment(fseg).clear()
958   Если (fseg==end)
959     Возвращает {end,end}
961   Иначе
962     Возвращает {fseg,end,segment(fseg).erase_from_begin(last.segpos)}
965 Иначе
966   Если (first==last)
967     Возвращает {fseg,end,first.segpos}
969   Иначе
970     Возвращает {fseg,end,segment(fseg).erase(first.segpos,last.segpos)}
```

<a id="sym-1726240"></a>

## boost::poly_collection::common_impl::poly_collection::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 977 · function

```
nonconst_version<local_iterator_impl<BaseIterator>> boost::poly_collection::common_impl::poly_collection::erase(local_iterator_impl<BaseIterator> first,local_iterator_impl<BaseIterator> last)
```

AST · строки 977–986

```
981 Вызывает BOOST_ASSERT(first.mapit==last.mapit)
982 Возвращает { first.mapit, first.segment().erase(first.base(),last.base()) }
```

<a id="sym-1726241"></a>

## boost::poly_collection::common_impl::poly_collection::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 988 · function

```
void boost::poly_collection::common_impl::poly_collection::clear()
```

AST · строки 988–991

```
990 Перебор — for(auto& x:map)
990   Вызывает x.second.clear()
```

<a id="sym-1726242"></a>

## boost::poly_collection::common_impl::poly_collection::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 993 · function

```
void boost::poly_collection::common_impl::poly_collection::clear(const type_index & info)
```

AST · строки 993–996

```
995 Вызывает segment(get_map_iterator_for(info)).clear()
```

<a id="sym-1726243"></a>

## boost::poly_collection::common_impl::poly_collection::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 999 · function

```
void boost::poly_collection::common_impl::poly_collection::clear()
```

AST · строки 999–1002

```
1001 Вызывает segment(get_map_iterator_for(index<T>())).template clear<T>()
```

<a id="sym-1726244"></a>

## boost::poly_collection::common_impl::poly_collection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1004 · function

```
void boost::poly_collection::common_impl::poly_collection::swap(poly_collection & x)
```

Передаёт управление map.swap с аргументами x.map. Сам вызов записан как отдельная инструкция.

AST · строки 1004–1004

```
1004 Вызывает map.swap(x.map)
```

<a id="sym-1726245"></a>

## boost::poly_collection::common_impl::poly_collection::create_segment::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1016 · function

```
void boost::poly_collection::common_impl::poly_collection::create_segment::operator ()(TI)
```

AST · строки 1016–1021

```
1018 Операция — using T=typename TI::type;
1019 Вызывает map.insert( index<T>(),segment_type::template make<T>(map.get_allocator()))
```

<a id="sym-1726246"></a>

## boost::poly_collection::common_impl::poly_collection::initialize_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1024 · function

```
void boost::poly_collection::common_impl::poly_collection::initialize_map()
```

Передаёт управление initialize_map с аргументами map. Сам вызов записан как отдельная инструкция.

AST · строки 1024–1024

```
1024 Вызывает initialize_map(map)
```

<a id="sym-1726247"></a>

## boost::poly_collection::common_impl::poly_collection::initialize_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1026 · function

```
void boost::poly_collection::common_impl::poly_collection::initialize_map(segment_map & m)
```

Передаёт управление initialize_map с аргументами  m, std::integral_constant< bool,detail::is_closed_collection<Model>::value>{}. Сам вызов записан как отдельная инструкция.

AST · строки 1026–1032

```
1028 Вызывает initialize_map( m, std::integral_constant< bool,detail::is_closed_collection<Model>::value>{})
```

<a id="sym-1726248"></a>

## boost::poly_collection::common_impl::poly_collection::initialize_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1034 · function

```
void boost::poly_collection::common_impl::poly_collection::initialize_map(segment_map &,std::false_type)
```

AST · строки 1034–1034

```
1034 Пустое тело функции.
```

<a id="sym-1726249"></a>

## boost::poly_collection::common_impl::poly_collection::initialize_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1036 · function

```
void boost::poly_collection::common_impl::poly_collection::initialize_map(segment_map & m,std::true_type)
```

AST · строки 1036–1043

```
1038 Вызывает mp11::mp_for_each< mp11::mp_transform< mp11::mp_identity,typename Model::acceptable_type_list > >(create_segment{m})
```

<a id="sym-1726250"></a>

## boost::poly_collection::common_impl::poly_collection::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1045 · function

```
const std::type_info & boost::poly_collection::common_impl::poly_collection::type_info(const std::type_info & info)
```

Границы Ctags · строки 1045–1048

```
1047 Возвращает info
```

<a id="sym-1726251"></a>

## boost::poly_collection::common_impl::poly_collection::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1051 · function

```
const std::type_info & boost::poly_collection::common_impl::poly_collection::type_info(const TypeIndex & info)
```

Возвращает результат typeid с аргументами void. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 1051–1054

```
1053 Возвращает typeid(void)
```

<a id="sym-1726252"></a>

## boost::poly_collection::common_impl::poly_collection::subtype_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1057 · function

```
const std::type_info & boost::poly_collection::common_impl::poly_collection::subtype_info(const T & x)
```

Возвращает результат subtype_info с аргументами x,std::is_same<type_index,std::type_info>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1057–1060

```
1059 Возвращает subtype_info(x,std::is_same<type_index,std::type_info>{})
```

<a id="sym-1726253"></a>

## boost::poly_collection::common_impl::poly_collection::subtype_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1063 · function

```
const std::type_info & boost::poly_collection::common_impl::poly_collection::subtype_info(const T & x,std::true_type)
```

Возвращает результат subindex с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1063–1067

```
1066 Возвращает subindex(x)
```

<a id="sym-1726254"></a>

## boost::poly_collection::common_impl::poly_collection::subtype_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1070 · function

```
const std::type_info & boost::poly_collection::common_impl::poly_collection::subtype_info(const T & x,std::false_type)
```

Возвращает результат Model::subtype_info с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1070–1074

```
1073 Возвращает Model::subtype_info(x)
```

<a id="sym-1726255"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1081 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const T & x)
```

AST · строки 1081–1089

```
1083 Объявляет — const auto& id=subindex(x);
1084 Объявляет — auto it=map.find(id);
1085 Если (it!=map.end())
1085   Возвращает it
1086 Иначе
1086   Если (id!=index<T>())
1086     Выбрасывает исключение — throw unregistered_type{subtype_info(x)};
1087   Иначе
1087     Возвращает map.insert( index<T>(),segment_type::template make<T>(get_allocator())).first
```

<a id="sym-1726256"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1096 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const T &)
```

AST · строки 1096–1102

```
1098 Объявляет — auto it=map.find(index<T>());
1099 Если (it!=map.end())
1099   Возвращает it
1100 Иначе
1100   Возвращает map.insert( index<T>(),segment_type::template make<T>(get_allocator())).first
```

<a id="sym-1726257"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1109 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const T & x) const
```

AST · строки 1109–1115

```
1111 Объявляет — const auto& id=subindex(x);
1112 Объявляет — auto it=map.find(id);
1113 Если (it==map.end())
1113   Выбрасывает исключение — throw unregistered_type{subtype_info(x)};
1114 Возвращает it
```

<a id="sym-1726258"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1122 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const T &) const
```

AST · строки 1122–1128

```
1124 Операция — static_assert( is_acceptable<T>::value, "type must be move constructible and move assignable");
1127 Возвращает {}
```

<a id="sym-1726259"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1131 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const T & x,const segment_type & seg)
```

AST · строки 1131–1139

```
1134 Объявляет — const auto& id=subindex(x);
1135 Объявляет — auto it=map.find(id);
1136 Если (it!=map.end())
1136   Возвращает it
1137 Иначе
1137   Возвращает map.insert( id,segment_type::make_from_prototype(seg,get_allocator())).first
```

<a id="sym-1726260"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1142 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for()
```

AST · строки 1142–1148

```
1144 Объявляет — auto it=map.find(index<T>());
1145 Если (it!=map.end())
1145   Возвращает it
1146 Иначе
1146   Возвращает map.insert( index<T>(),segment_type::template make<T>(get_allocator())).first
```

<a id="sym-1726261"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1150 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const type_index & info)
```

AST · строки 1150–1154

```
1152 Возвращает const_cast<const poly_collection*>(this)-> get_map_iterator_for(info)
```

<a id="sym-1726262"></a>

## boost::poly_collection::common_impl::poly_collection::get_map_iterator_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1156 · function

```
const_segment_map_iterator boost::poly_collection::common_impl::poly_collection::get_map_iterator_for(const type_index & info) const
```

AST · строки 1156–1161

```
1158 Объявляет — auto it=map.find(info);
1159 Если (it==map.end())
1159   Выбрасывает исключение — throw unregistered_type{type_info(info)};
1160 Возвращает it
```

<a id="sym-1726263"></a>

## boost::poly_collection::common_impl::poly_collection::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1163 · function

```
segment_type & boost::poly_collection::common_impl::poly_collection::segment(const_segment_map_iterator pos)
```

Границы Ctags · строки 1163–1166

```
1165 Возвращает const_cast<segment_type&>(pos->second)
```

<a id="sym-1726264"></a>

## boost::poly_collection::common_impl::poly_collection::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1172 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::push_back(segment_type & seg,T && x)
```

AST · строки 1172–1175

```
1174 Возвращает seg.push_back(std::forward<T>(x))
```

<a id="sym-1726265"></a>

## boost::poly_collection::common_impl::poly_collection::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1182 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::push_back(segment_type & seg,T && x)
```

AST · строки 1182–1187

```
1184 Возвращает subindex(x)==index<T>()? seg.push_back_terminal(std::forward<T>(x)): seg.push_back(std::forward<T>(x))
```

<a id="sym-1726266"></a>

## boost::poly_collection::common_impl::poly_collection::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1194 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::push_back(segment_type & seg,T && x)
```

AST · строки 1194–1197

```
1196 Возвращает seg.push_back_terminal(std::forward<T>(x))
```

<a id="sym-1726267"></a>

## boost::poly_collection::common_impl::poly_collection::local_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1204 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::local_insert(segment_type & seg,BaseIterator pos,U && x)
```

AST · строки 1204–1209

```
1207 Вызывает BOOST_ASSERT(subindex(x)==index<T>())
1208 Возвращает seg.insert(pos,std::forward<U>(x))
```

<a id="sym-1726268"></a>

## boost::poly_collection::common_impl::poly_collection::local_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1216 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::local_insert(segment_type & seg,BaseIterator pos,U && x)
```

AST · строки 1216–1221

```
1219 Если (subindex(x)==index<T>())
1219   Возвращает seg.insert(pos,std::forward<U>(x))
1220 Иначе
1220   Возвращает seg.template emplace<T>(pos,std::forward<U>(x))
```

<a id="sym-1726269"></a>

## boost::poly_collection::common_impl::poly_collection::local_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1228 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::local_insert(segment_type & seg,BaseIterator pos,U && x)
```

AST · строки 1228–1232

```
1231 Возвращает seg.template emplace<T>(pos,std::forward<U>(x))
```

<a id="sym-1726270"></a>

## boost::poly_collection::common_impl::poly_collection::local_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1239 · function

```
segment_base_iterator boost::poly_collection::common_impl::poly_collection::local_insert(segment_type &,BaseIterator,U &&)
```

AST · строки 1239–1246

```
1242 Операция — static_assert( is_constructible<T,U&&>::value, "element must be constructible from type");
1245 Возвращает {}
```

<a id="sym-1726271"></a>

## boost::poly_collection::common_impl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1252 · function

```
bool boost::poly_collection::common_impl::operator ==(const poly_collection<Model,Allocator> & x,const poly_collection<Model,Allocator> & y)
```

AST · строки 1252–1265

```
1256 Объявляет — typename poly_collection<Model,Allocator>::size_type s=0;
1257 Объявляет — const auto &mapx=x.map,&mapy=y.map;
1258 Перебор — for(const auto& p:mapx)
1259   Объявляет — auto ss=p.second.size();
1260   Объявляет — auto it=mapy.find(p.first);
1261   Если (it==mapy.end()?ss!=0:p.second!=it->second)
1261     Возвращает false
1262   Обновляет s операцией += с ss
1264 Возвращает s==y.size()
```

<a id="sym-1726272"></a>

## boost::poly_collection::common_impl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1268 · function

```
bool boost::poly_collection::common_impl::operator !=(const poly_collection<Model,Allocator> & x,const poly_collection<Model,Allocator> & y)
```

AST · строки 1268–1273

```
1272 Возвращает !(x==y)
```

<a id="sym-1726273"></a>

## boost::poly_collection::common_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/poly_collection.hpp, строка 1276 · function

```
void boost::poly_collection::common_impl::swap(poly_collection<Model,Allocator> & x,poly_collection<Model,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1280

```
1279 Вызывает x.swap(y)
```

<a id="sym-1726274"></a>

## boost::poly_collection::detail::segment::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 54 · function

```
segment boost::poly_collection::detail::segment::make(const allocator_type & al)
```

AST · строки 54–57

```
56 Возвращает segment_backend_implementation<T>::make(al)
```

<a id="sym-1726275"></a>

## boost::poly_collection::detail::segment::make_from_prototype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 61 · function

```
segment boost::poly_collection::detail::segment::make_from_prototype(const segment & x,const allocator_type & al)
```

AST · строки 61–64

```
63 Возвращает {from_prototype{},x,al}
```

<a id="sym-1726276"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 66 · function

```
boost::poly_collection::detail::segment::segment(const segment & x)
```

AST · строки 66–67

```
66 Инициализирует — : pimpl{x.impl().copy()}
67 Вызывает set_sentinel()
```

<a id="sym-1726277"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 68 · prototype

```
boost::poly_collection::detail::segment::segment(segment && x)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726278"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 69 · function

```
boost::poly_collection::detail::segment::segment(const segment & x,const allocator_type & al)
```

AST · строки 69–70

```
69 Инициализирует — : pimpl{x.impl().copy(al)}
70 Вызывает set_sentinel()
```

<a id="sym-1726279"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 73 · function

```
boost::poly_collection::detail::segment::segment(segment && x,const allocator_type & al)
```

AST · строки 73–74

```
73 Инициализирует — : pimpl{x.impl().move(al)}
74 Вызывает set_sentinel()
```

<a id="sym-1726280"></a>

## boost::poly_collection::detail::segment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 76 · function

```
segment & boost::poly_collection::detail::segment::operator =(const segment & x)
```

Границы Ctags · строки 76–82

```
78 Записывает в pimpl значение allocator_traits::propagate_on_container_copy_assignment::value? x.impl().copy():x.impl().copy(impl().get_allocator())
80 Вызывает set_sentinel()
81 Возвращает *this
```

<a id="sym-1726281"></a>

## boost::poly_collection::detail::segment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 84 · function

```
segment & boost::poly_collection::detail::segment::operator =(segment && x)
```

Границы Ctags · строки 84–91

```
86 Записывает в pimpl значение x.impl().move( allocator_traits::propagate_on_container_move_assignment::value? x.impl().get_allocator():impl().get_allocator())
89 Вызывает set_sentinel()
90 Возвращает *this
```

<a id="sym-1726282"></a>

## boost::poly_collection::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 93 · function

```
bool boost::poly_collection::detail::operator ==(const segment & x,const segment & y)
```

AST · строки 93–97

```
95 Если (typeid(*(x.pimpl))!=typeid(*(y.pimpl)))
95   Возвращает false
96 Иначе
96   Возвращает x.impl().equal(y.impl())
```

<a id="sym-1726283"></a>

## boost::poly_collection::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 99 · function

```
bool boost::poly_collection::detail::operator !=(const segment & x,const segment & y)
```

AST · строки 99–99

```
99 Возвращает !(x==y)
```

<a id="sym-1726284"></a>

## boost::poly_collection::detail::segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 101 · function

```
base_iterator boost::poly_collection::detail::segment::begin() const
```

AST · строки 101–101

```
101 Возвращает impl().begin()
```

<a id="sym-1726285"></a>

## boost::poly_collection::detail::segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 103 · function

```
base_iterator boost::poly_collection::detail::segment::begin() const
```

AST · строки 103–103

```
103 Возвращает impl<U>().nv_begin()
```

<a id="sym-1726286"></a>

## boost::poly_collection::detail::segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 104 · function

```
base_iterator boost::poly_collection::detail::segment::end() const
```

AST · строки 104–104

```
104 Возвращает impl().end()
```

<a id="sym-1726287"></a>

## boost::poly_collection::detail::segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 106 · function

```
base_iterator boost::poly_collection::detail::segment::end() const
```

AST · строки 106–106

```
106 Возвращает impl<U>().nv_end()
```

<a id="sym-1726288"></a>

## boost::poly_collection::detail::segment::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 107 · function

```
base_sentinel boost::poly_collection::detail::segment::sentinel() const
```

AST · строки 107–107

```
107 Возвращает snt
```

<a id="sym-1726289"></a>

## boost::poly_collection::detail::segment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 108 · function

```
bool boost::poly_collection::detail::segment::empty() const
```

AST · строки 108–108

```
108 Возвращает impl().empty()
```

<a id="sym-1726290"></a>

## boost::poly_collection::detail::segment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 110 · function

```
bool boost::poly_collection::detail::segment::empty() const
```

AST · строки 110–110

```
110 Возвращает impl<U>().nv_empty()
```

<a id="sym-1726291"></a>

## boost::poly_collection::detail::segment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 111 · function

```
std::size_t boost::poly_collection::detail::segment::size() const
```

AST · строки 111–111

```
111 Возвращает impl().size()
```

<a id="sym-1726292"></a>

## boost::poly_collection::detail::segment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 113 · function

```
std::size_t boost::poly_collection::detail::segment::size() const
```

AST · строки 113–113

```
113 Возвращает impl<U>().nv_size()
```

<a id="sym-1726293"></a>

## boost::poly_collection::detail::segment::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 114 · function

```
std::size_t boost::poly_collection::detail::segment::max_size() const
```

AST · строки 114–114

```
114 Возвращает impl().max_size()
```

<a id="sym-1726294"></a>

## boost::poly_collection::detail::segment::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 116 · function

```
std::size_t boost::poly_collection::detail::segment::max_size() const
```

AST · строки 116–117

```
117 Возвращает impl<U>().nv_max_size()
```

<a id="sym-1726295"></a>

## boost::poly_collection::detail::segment::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 118 · function

```
void boost::poly_collection::detail::segment::reserve(std::size_t n)
```

AST · строки 118–118

```
118 Вызывает filter(impl().reserve(n))
```

<a id="sym-1726296"></a>

## boost::poly_collection::detail::segment::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 120 · function

```
void boost::poly_collection::detail::segment::reserve(std::size_t n)
```

AST · строки 120–120

```
120 Вызывает filter(impl<U>().nv_reserve(n))
```

<a id="sym-1726297"></a>

## boost::poly_collection::detail::segment::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 121 · function

```
std::size_t boost::poly_collection::detail::segment::capacity() const
```

AST · строки 121–121

```
121 Возвращает impl().capacity()
```

<a id="sym-1726298"></a>

## boost::poly_collection::detail::segment::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 123 · function

```
std::size_t boost::poly_collection::detail::segment::capacity() const
```

AST · строки 123–124

```
124 Возвращает impl<U>().nv_capacity()
```

<a id="sym-1726299"></a>

## boost::poly_collection::detail::segment::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 125 · function

```
void boost::poly_collection::detail::segment::shrink_to_fit()
```

AST · строки 125–125

```
125 Вызывает filter(impl().shrink_to_fit())
```

<a id="sym-1726300"></a>

## boost::poly_collection::detail::segment::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 127 · function

```
void boost::poly_collection::detail::segment::shrink_to_fit()
```

AST · строки 127–127

```
127 Вызывает filter(impl<U>().nv_shrink_to_fit())
```

<a id="sym-1726301"></a>

## boost::poly_collection::detail::segment::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 130 · function

```
base_iterator boost::poly_collection::detail::segment::emplace(Iterator it,Args &&...args)
```

AST · строки 130–133

```
132 Возвращает filter(impl<U>().nv_emplace(it,std::forward<Args>(args)...))
```

<a id="sym-1726302"></a>

## boost::poly_collection::detail::segment::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 136 · function

```
base_iterator boost::poly_collection::detail::segment::emplace_back(Args &&...args)
```

AST · строки 136–139

```
138 Возвращает filter(impl<U>().nv_emplace_back(std::forward<Args>(args)...))
```

<a id="sym-1726303"></a>

## boost::poly_collection::detail::segment::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 142 · function

```
base_iterator boost::poly_collection::detail::segment::push_back(const T & x)
```

AST · строки 142–145

```
144 Возвращает filter(impl().push_back(subaddress(x)))
```

<a id="sym-1726304"></a>

## boost::poly_collection::detail::segment::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 153 · function

```
base_iterator boost::poly_collection::detail::segment::push_back(T && x)
```

AST · строки 153–156

```
155 Возвращает filter(impl().push_back_move(subaddress(x)))
```

<a id="sym-1726305"></a>

## boost::poly_collection::detail::segment::push_back_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 159 · function

```
base_iterator boost::poly_collection::detail::segment::push_back_terminal(U && x)
```

AST · строки 159–163

```
161 Возвращает filter( impl<typename std::decay<U>::type>().nv_push_back(std::forward<U>(x)))
```

<a id="sym-1726306"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 166 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_base_iterator it,const T & x)
```

AST · строки 166–169

```
168 Возвращает filter(impl().insert(it,subaddress(x)))
```

<a id="sym-1726307"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 172 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_iterator<U> it,const T & x)
```

AST · строки 172–176

```
174 Возвращает filter( impl<U>().nv_insert(it,*static_cast<const U*>(subaddress(x))))
```

<a id="sym-1726308"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 179 · function

```
base_iterator boost::poly_collection::detail::segment::insert(iterator<U> it,const T & x)
```

Возвращает результат insert с аргументами const_iterator<U>{it},x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает insert(const_iterator<U>{it},x)
```

<a id="sym-1726309"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 190 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_base_iterator it,T && x)
```

AST · строки 190–193

```
192 Возвращает filter(impl().insert_move(it,subaddress(x)))
```

<a id="sym-1726310"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 201 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_iterator<U> it,T && x)
```

AST · строки 201–205

```
203 Возвращает filter( impl<U>().nv_insert(it,std::move(*static_cast<U*>(subaddress(x)))))
```

<a id="sym-1726311"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 213 · function

```
base_iterator boost::poly_collection::detail::segment::insert(iterator<U> it,T && x)
```

AST · строки 213–216

```
215 Возвращает insert(const_iterator<U>{it},std::move(x))
```

<a id="sym-1726312"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 219 · function

```
base_iterator boost::poly_collection::detail::segment::insert(InputIterator first,InputIterator last)
```

AST · строки 219–224

```
221 Возвращает filter( impl<typename std::iterator_traits<InputIterator>::value_type>(). nv_insert(first,last))
```

<a id="sym-1726313"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 227 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_base_iterator it,InputIterator first,InputIterator last)
```

AST · строки 227–234

```
230 Возвращает insert( const_iterator< typename std::iterator_traits<InputIterator>::value_type>(it), first,last)
```

<a id="sym-1726314"></a>

## boost::poly_collection::detail::segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 237 · function

```
base_iterator boost::poly_collection::detail::segment::insert(const_iterator<U> it,InputIterator first,InputIterator last)
```

AST · строки 237–241

```
240 Возвращает filter(impl<U>().nv_insert(it,first,last))
```

<a id="sym-1726315"></a>

## boost::poly_collection::detail::segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 243 · function

```
base_iterator boost::poly_collection::detail::segment::erase(const_base_iterator it)
```

AST · строки 243–246

```
245 Возвращает filter(impl().erase(it))
```

<a id="sym-1726316"></a>

## boost::poly_collection::detail::segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 249 · function

```
base_iterator boost::poly_collection::detail::segment::erase(const_iterator<U> it)
```

AST · строки 249–252

```
251 Возвращает filter(impl<U>().nv_erase(it))
```

<a id="sym-1726317"></a>

## boost::poly_collection::detail::segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 254 · function

```
base_iterator boost::poly_collection::detail::segment::erase(const_base_iterator f,const_base_iterator l)
```

AST · строки 254–257

```
256 Возвращает filter(impl().erase(f,l))
```

<a id="sym-1726318"></a>

## boost::poly_collection::detail::segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 260 · function

```
base_iterator boost::poly_collection::detail::segment::erase(const_iterator<U> f,const_iterator<U> l)
```

AST · строки 260–263

```
262 Возвращает filter(impl<U>().nv_erase(f,l))
```

<a id="sym-1726319"></a>

## boost::poly_collection::detail::segment::erase_till_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 266 · function

```
base_iterator boost::poly_collection::detail::segment::erase_till_end(Iterator f)
```

AST · строки 266–269

```
268 Возвращает filter(impl().erase_till_end(f))
```

<a id="sym-1726320"></a>

## boost::poly_collection::detail::segment::erase_from_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 272 · function

```
base_iterator boost::poly_collection::detail::segment::erase_from_begin(Iterator l)
```

AST · строки 272–275

```
274 Возвращает filter(impl().erase_from_begin(l))
```

<a id="sym-1726321"></a>

## boost::poly_collection::detail::segment::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 277 · function

```
void boost::poly_collection::detail::segment::clear()
```

AST · строки 277–277

```
277 Вызывает filter(impl().clear())
```

<a id="sym-1726322"></a>

## boost::poly_collection::detail::segment::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 279 · function

```
void boost::poly_collection::detail::segment::clear()
```

AST · строки 279–279

```
279 Вызывает filter(impl<U>().nv_clear())
```

<a id="sym-1726323"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 293 · function

```
boost::poly_collection::detail::segment::segment(segment_backend_unique_ptr && pimpl)
```

AST · строки 293–294

```
293 Инициализирует — : pimpl{std::move(pimpl)}
294 Вызывает set_sentinel()
```

<a id="sym-1726324"></a>

## boost::poly_collection::detail::segment::segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 295 · function

```
boost::poly_collection::detail::segment::segment(from_prototype,const segment & x,const allocator_type & al)
```

AST · строки 295–296

```
295 Инициализирует — : pimpl{x.impl().empty_copy(al)}
296 Вызывает set_sentinel()
```

<a id="sym-1726325"></a>

## boost::poly_collection::detail::segment::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 298 · function

```
segment_backend & boost::poly_collection::detail::segment::impl()
```

Границы Ctags · строки 298–298

```
298 Возвращает *pimpl
```

<a id="sym-1726326"></a>

## boost::poly_collection::detail::segment::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 299 · function

```
const segment_backend & boost::poly_collection::detail::segment::impl() const
```

Границы Ctags · строки 299–299

```
299 Возвращает *pimpl
```

<a id="sym-1726327"></a>

## boost::poly_collection::detail::segment::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 302 · function

```
segment_backend_implementation<Concrete> & boost::poly_collection::detail::segment::impl()
```

Границы Ctags · строки 302–305

```
304 Возвращает static_cast<segment_backend_implementation<Concrete>&>(impl())
```

<a id="sym-1726328"></a>

## boost::poly_collection::detail::segment::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 308 · function

```
const segment_backend_implementation<Concrete> & boost::poly_collection::detail::segment::impl() const
```

Границы Ctags · строки 308–312

```
310 Возвращает static_cast<const segment_backend_implementation<Concrete>&>(impl())
```

<a id="sym-1726329"></a>

## boost::poly_collection::detail::segment::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 315 · function

```
void * boost::poly_collection::detail::segment::subaddress(T & x)
```

Возвращает результат Model::subaddress с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает Model::subaddress(x)
```

<a id="sym-1726330"></a>

## boost::poly_collection::detail::segment::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 317 · function

```
const void * boost::poly_collection::detail::segment::subaddress(const T & x)
```

Возвращает результат Model::subaddress с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает Model::subaddress(x)
```

<a id="sym-1726331"></a>

## boost::poly_collection::detail::segment::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 319 · function

```
void boost::poly_collection::detail::segment::set_sentinel()
```

AST · строки 319–319

```
319 Вызывает filter(impl().end())
```

<a id="sym-1726332"></a>

## boost::poly_collection::detail::segment::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 320 · function

```
void boost::poly_collection::detail::segment::filter(base_sentinel x)
```

Выполняет присваивание snt из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–320

```
320 Записывает в snt значение x
```

<a id="sym-1726333"></a>

## boost::poly_collection::detail::segment::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment.hpp, строка 321 · function

```
base_iterator boost::poly_collection::detail::segment::filter(const range & x)
```

AST · строки 321–321

```
321 Записывает в snt значение x.second
321 Возвращает x.first
```

<a id="sym-1726334"></a>

## boost::poly_collection::detail::segment_backend::segment_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 48 · prototype

```
boost::poly_collection::detail::segment_backend::segment_backend()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726335"></a>

## boost::poly_collection::detail::segment_backend::segment_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 49 · prototype

```
boost::poly_collection::detail::segment_backend::segment_backend(const segment_backend &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1726336"></a>

## boost::poly_collection::detail::segment_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 50 · prototype

```
segment_backend & boost::poly_collection::detail::segment_backend::operator =(const segment_backend &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1726337"></a>

## boost::poly_collection::detail::segment_backend::~segment_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 52 · prototype

```
boost::poly_collection::detail::segment_backend::~segment_backend()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726338"></a>

## boost::poly_collection::detail::segment_backend::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 53 · prototype

```
segment_backend_unique_ptr boost::poly_collection::detail::segment_backend::copy() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726339"></a>

## boost::poly_collection::detail::segment_backend::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 54 · prototype

```
segment_backend_unique_ptr boost::poly_collection::detail::segment_backend::copy(const Allocator &) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726340"></a>

## boost::poly_collection::detail::segment_backend::empty_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 55 · prototype

```
segment_backend_unique_ptr boost::poly_collection::detail::segment_backend::empty_copy(const Allocator &) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726341"></a>

## boost::poly_collection::detail::segment_backend::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 56 · prototype

```
segment_backend_unique_ptr boost::poly_collection::detail::segment_backend::move(const Allocator &)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726342"></a>

## boost::poly_collection::detail::segment_backend::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 57 · prototype

```
bool boost::poly_collection::detail::segment_backend::equal(const segment_backend &) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726343"></a>

## boost::poly_collection::detail::segment_backend::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 59 · prototype

```
Allocator boost::poly_collection::detail::segment_backend::get_allocator() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726344"></a>

## boost::poly_collection::detail::segment_backend::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 60 · prototype

```
base_iterator boost::poly_collection::detail::segment_backend::begin() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726345"></a>

## boost::poly_collection::detail::segment_backend::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 61 · prototype

```
base_iterator boost::poly_collection::detail::segment_backend::end() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726346"></a>

## boost::poly_collection::detail::segment_backend::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 62 · prototype

```
bool boost::poly_collection::detail::segment_backend::empty() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726347"></a>

## boost::poly_collection::detail::segment_backend::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 63 · prototype

```
std::size_t boost::poly_collection::detail::segment_backend::size() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726348"></a>

## boost::poly_collection::detail::segment_backend::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 64 · prototype

```
std::size_t boost::poly_collection::detail::segment_backend::max_size() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726349"></a>

## boost::poly_collection::detail::segment_backend::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 65 · prototype

```
std::size_t boost::poly_collection::detail::segment_backend::capacity() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726350"></a>

## boost::poly_collection::detail::segment_backend::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 66 · prototype

```
base_sentinel boost::poly_collection::detail::segment_backend::reserve(std::size_t)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726351"></a>

## boost::poly_collection::detail::segment_backend::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 67 · prototype

```
base_sentinel boost::poly_collection::detail::segment_backend::shrink_to_fit()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726352"></a>

## boost::poly_collection::detail::segment_backend::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 68 · prototype

```
range boost::poly_collection::detail::segment_backend::push_back(const_value_pointer)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726353"></a>

## boost::poly_collection::detail::segment_backend::push_back_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 69 · prototype

```
range boost::poly_collection::detail::segment_backend::push_back_move(value_pointer)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726354"></a>

## boost::poly_collection::detail::segment_backend::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 70 · prototype

```
range boost::poly_collection::detail::segment_backend::insert(const_base_iterator,const_value_pointer)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726355"></a>

## boost::poly_collection::detail::segment_backend::insert_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 71 · prototype

```
range boost::poly_collection::detail::segment_backend::insert_move(const_base_iterator,value_pointer)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726356"></a>

## boost::poly_collection::detail::segment_backend::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 72 · prototype

```
range boost::poly_collection::detail::segment_backend::erase(const_base_iterator)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726357"></a>

## boost::poly_collection::detail::segment_backend::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 73 · prototype

```
range boost::poly_collection::detail::segment_backend::erase(const_base_iterator,const_base_iterator)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726358"></a>

## boost::poly_collection::detail::segment_backend::erase_till_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 74 · prototype

```
range boost::poly_collection::detail::segment_backend::erase_till_end(const_base_iterator)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726359"></a>

## boost::poly_collection::detail::segment_backend::erase_from_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 75 · prototype

```
range boost::poly_collection::detail::segment_backend::erase_from_begin(const_base_iterator)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726360"></a>

## boost::poly_collection::detail::segment_backend::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_backend.hpp, строка 76 · prototype

```
base_sentinel boost::poly_collection::detail::segment_backend::clear()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1726361"></a>

## boost::poly_collection::detail::segment_splitter::info::type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 45 · function

```
const type_index & boost::poly_collection::detail::segment_splitter::info::type_info() const
```

Границы Ctags · строки 45–45

```
45 Возвращает info_
```

<a id="sym-1726362"></a>

## boost::poly_collection::detail::segment_splitter::info::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 46 · function

```
local_base_iterator boost::poly_collection::detail::segment_splitter::info::begin() const
```

AST · строки 46–46

```
46 Возвращает begin_
```

<a id="sym-1726363"></a>

## boost::poly_collection::detail::segment_splitter::info::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 47 · function

```
local_base_iterator boost::poly_collection::detail::segment_splitter::info::end() const
```

AST · строки 47–47

```
47 Возвращает end_
```

<a id="sym-1726364"></a>

## boost::poly_collection::detail::segment_splitter::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 55 · prototype

```
boost::poly_collection::detail::segment_splitter::iterator::iterator()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726365"></a>

## boost::poly_collection::detail::segment_splitter::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 61 · function

```
boost::poly_collection::detail::segment_splitter::iterator::iterator(base_segment_info_iterator it,const PolyCollectionIterator & first,const PolyCollectionIterator & last)
```

AST · строки 61–64

```
63 Инициализирует — : it{it},pfirst{&first},plast{&last}
64 Пустое тело функции.
```

<a id="sym-1726366"></a>

## boost::poly_collection::detail::segment_splitter::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 65 · function

```
boost::poly_collection::detail::segment_splitter::iterator::iterator(const PolyCollectionIterator & first,const PolyCollectionIterator & last)
```

AST · строки 65–69

```
66 Инициализирует — : it{traits::base_segment_info_iterator_from(first)}, pfirst{&first},plast{&last}
69 Пустое тело функции.
```

<a id="sym-1726367"></a>

## boost::poly_collection::detail::segment_splitter::iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 71 · function

```
info boost::poly_collection::detail::segment_splitter::iterator::dereference() const
```

AST · строки 71–80

```
73 Возвращает { it->type_info(), it==traits::base_segment_info_iterator_from(*pfirst)? traits::local_base_iterator_from(*pfirst):it->begin(), it==traits::base_segment_info_iterator_from(*plast)? traits::local_base_iterator_from(*plast):it->end() }
```

<a id="sym-1726368"></a>

## boost::poly_collection::detail::segment_splitter::iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 82 · function

```
bool boost::poly_collection::detail::segment_splitter::iterator::equal(const iterator & x) const
```

Результат определяет оператор == для левого операнда it и правого операнда x.it.

AST · строки 82–82

```
82 Возвращает it==x.it
```

<a id="sym-1726369"></a>

## boost::poly_collection::detail::segment_splitter::iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 83 · function

```
void boost::poly_collection::detail::segment_splitter::iterator::increment()
```

AST · строки 83–83

```
83 Операция — ++it
```

<a id="sym-1726370"></a>

## boost::poly_collection::detail::segment_splitter::segment_splitter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 90 · function

```
boost::poly_collection::detail::segment_splitter::segment_splitter(const PolyCollectionIterator & first,const PolyCollectionIterator & last)
```

AST · строки 90–92

```
91 Инициализирует — : pfirst{&first},plast{&last}
92 Пустое тело функции.
```

<a id="sym-1726371"></a>

## boost::poly_collection::detail::segment_splitter::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 94 · function

```
iterator boost::poly_collection::detail::segment_splitter::begin() const
```

AST · строки 94–94

```
94 Возвращает {*pfirst,*plast}
```

<a id="sym-1726372"></a>

## boost::poly_collection::detail::segment_splitter::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 96 · function

```
iterator boost::poly_collection::detail::segment_splitter::end() const
```

AST · строки 96–101

```
98 Объявляет — auto slast=traits::base_segment_info_iterator_from(*plast);
99 Если (slast!=traits::end_base_segment_info_iterator_from(*plast))
99   Операция — ++slast
100 Возвращает {slast,*plast,*plast}
```

<a id="sym-1726373"></a>

## boost::poly_collection::detail::segment_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 110 · function

```
segment_splitter<PolyCollectionIterator> boost::poly_collection::detail::segment_split(const PolyCollectionIterator & first,const PolyCollectionIterator & last)
```

AST · строки 110–114

```
113 Возвращает {first,last}
```

<a id="sym-1726374"></a>

## boost::poly_collection::detail::for_each_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 120 · function

```
BOOST_FORCEINLINE void boost::poly_collection::detail::for_each_segment(const PolyCollectionIterator & first,const PolyCollectionIterator & last,F && f)
```

AST · строки 120–144

```
123 Операция — using traits=iterator_traits<PolyCollectionIterator>;
124 Операция — using info=typename segment_splitter<PolyCollectionIterator>::info;
126 Объявляет — auto sfirst=traits::base_segment_info_iterator_from(first), slast=traits::base_segment_info_iterator_from(last), send=traits::end_base_segment_info_iterator_from(last);
129 Объявляет — auto lbfirst=traits::local_base_iterator_from(first), lblast=traits::local_base_iterator_from(last);
132 Если (sfirst!=slast)
133   Цикл — for(;;)
134     Вызывает f(info{sfirst->type_info(),lbfirst,sfirst->end()})
135     Операция — ++sfirst
136     Если (sfirst==slast)
136       Выходит из ближайшего цикла или switch — break;
137     Записывает в lbfirst значение sfirst->begin()
139   Если (sfirst!=send)
139     Вызывает f(info{sfirst->type_info(),sfirst->begin(),lblast})
141 Иначе
141   Если (sfirst!=send)
142     Вызывает f(info{sfirst->type_info(),lbfirst,lblast})
```

<a id="sym-1726375"></a>

## boost::poly_collection::detail::for_each_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/segment_split.hpp, строка 147 · function

```
BOOST_FORCEINLINE void boost::poly_collection::detail::for_each_segment(const PolyCollectionIterator & first,const PolyCollectionIterator & last,F && f)
```

AST · строки 147–151

```
150 Перебор — for(auto i:segment_split(first,last))
150   Вызывает f(i)
```

<a id="sym-1726376"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 50 · prototype

```
boost::poly_collection::detail::size_t_map::size_t_map()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726377"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 51 · prototype

```
boost::poly_collection::detail::size_t_map::size_t_map(const size_t_map & x)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726378"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 52 · prototype

```
boost::poly_collection::detail::size_t_map::size_t_map(size_t_map && x)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726379"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 53 · function

```
boost::poly_collection::detail::size_t_map::size_t_map(const allocator_type & al)
```

AST · строки 53–53

```
53 Инициализирует — :v{al}
53 Пустое тело функции.
```

<a id="sym-1726380"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 54 · function

```
boost::poly_collection::detail::size_t_map::size_t_map(const size_t_map & x,const allocator_type & al)
```

AST · строки 54–54

```
54 Инициализирует — :v{x.v,al}
54 Пустое тело функции.
```

<a id="sym-1726381"></a>

## boost::poly_collection::detail::size_t_map::size_t_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 55 · function

```
boost::poly_collection::detail::size_t_map::size_t_map(size_t_map && x,const allocator_type & al)
```

AST · строки 55–55

```
55 Инициализирует — :v{std::move(x.v),al}
55 Пустое тело функции.
```

<a id="sym-1726382"></a>

## boost::poly_collection::detail::size_t_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 56 · prototype

```
size_t_map & boost::poly_collection::detail::size_t_map::operator =(const size_t_map & x)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726383"></a>

## boost::poly_collection::detail::size_t_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 57 · prototype

```
size_t_map & boost::poly_collection::detail::size_t_map::operator =(size_t_map && x)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726384"></a>

## boost::poly_collection::detail::size_t_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 59 · function

```
allocator_type boost::poly_collection::detail::size_t_map::get_allocator() const
```

Возвращает результат v.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает v.get_allocator()
```

<a id="sym-1726385"></a>

## boost::poly_collection::detail::size_t_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 61 · function

```
iterator boost::poly_collection::detail::size_t_map::begin()
```

Возвращает результат v.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает v.begin()
```

<a id="sym-1726386"></a>

## boost::poly_collection::detail::size_t_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 62 · function

```
iterator boost::poly_collection::detail::size_t_map::end()
```

Возвращает результат v.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает v.end()
```

<a id="sym-1726387"></a>

## boost::poly_collection::detail::size_t_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 63 · function

```
const_iterator boost::poly_collection::detail::size_t_map::begin() const
```

Возвращает результат v.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает v.begin()
```

<a id="sym-1726388"></a>

## boost::poly_collection::detail::size_t_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 64 · function

```
const_iterator boost::poly_collection::detail::size_t_map::end() const
```

Возвращает результат v.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает v.end()
```

<a id="sym-1726389"></a>

## boost::poly_collection::detail::size_t_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 65 · function

```
const_iterator boost::poly_collection::detail::size_t_map::cbegin() const
```

Возвращает результат v.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает v.cbegin()
```

<a id="sym-1726390"></a>

## boost::poly_collection::detail::size_t_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 66 · function

```
const_iterator boost::poly_collection::detail::size_t_map::cend() const
```

Возвращает результат v.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает v.cend()
```

<a id="sym-1726391"></a>

## boost::poly_collection::detail::size_t_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 68 · function

```
const_iterator boost::poly_collection::detail::size_t_map::find(const key_type & key) const
```

AST · строки 68–72

```
70 Если (key<v.size())
70   Возвращает v.begin()+key
71 Иначе
71   Возвращает v.end()
```

<a id="sym-1726392"></a>

## boost::poly_collection::detail::size_t_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 75 · function

```
std::pair<iterator,bool> boost::poly_collection::detail::size_t_map::insert(const key_type & key,P && x)
```

AST · строки 75–80

```
77 Вызывает BOOST_ASSERT(key==v.size())
78 Вызывает v.emplace_back(key,std::forward<P>(x))
79 Возвращает {v.end()-1,true}
```

<a id="sym-1726393"></a>

## boost::poly_collection::detail::size_t_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 82 · function

```
void boost::poly_collection::detail::size_t_map::swap(size_t_map & x)
```

Передаёт управление v.swap с аргументами x.v. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает v.swap(x.v)
```

<a id="sym-1726394"></a>

## boost::poly_collection::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/size_t_map.hpp, строка 89 · function

```
void boost::poly_collection::detail::swap(size_t_map<T,Allocator> & x,size_t_map<T,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает x.swap(y)
```

<a id="sym-1726395"></a>

## boost::poly_collection::detail::split_segment::~split_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 78 · prototype

```
boost::poly_collection::detail::split_segment::~split_segment()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726396"></a>

## boost::poly_collection::detail::split_segment::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 80 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::make(const segment_allocator_type & al)
```

Возвращает результат new_ с аргументами al,al. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает new_(al,al)
```

<a id="sym-1726397"></a>

## boost::poly_collection::detail::split_segment::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 85 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::copy() const
```

AST · строки 85–88

```
87 Возвращает new_(s.get_allocator(),store{s})
```

<a id="sym-1726398"></a>

## boost::poly_collection::detail::split_segment::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 90 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::copy(const Allocator & al) const
```

Возвращает результат new_ с аргументами al,store{s,al}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает new_(al,store{s,al})
```

<a id="sym-1726399"></a>

## boost::poly_collection::detail::split_segment::empty_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 95 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::empty_copy(const Allocator & al) const
```

Возвращает результат new_ с аргументами al,al. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает new_(al,al)
```

<a id="sym-1726400"></a>

## boost::poly_collection::detail::split_segment::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 100 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::move(const Allocator & al)
```

AST · строки 100–103

```
102 Возвращает new_(al,store{std::move(s),al})
```

<a id="sym-1726401"></a>

## boost::poly_collection::detail::split_segment::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 105 · function

```
bool boost::poly_collection::detail::split_segment::equal(const segment_backend & x) const
```

AST · строки 105–108

```
107 Возвращает s==static_cast<const split_segment&>(x).s
```

<a id="sym-1726402"></a>

## boost::poly_collection::detail::split_segment::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 110 · function

```
Allocator boost::poly_collection::detail::split_segment::get_allocator() const
```

Возвращает результат s.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–111

```
111 Возвращает s.get_allocator()
```

<a id="sym-1726403"></a>

## boost::poly_collection::detail::split_segment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 112 · function

```
base_iterator boost::poly_collection::detail::split_segment::begin() const
```

Возвращает результат nv_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает nv_begin()
```

<a id="sym-1726404"></a>

## boost::poly_collection::detail::split_segment::nv_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 113 · function

```
base_iterator boost::poly_collection::detail::split_segment::nv_begin() const
```

AST · строки 113–114

```
114 Возвращает base_iterator{value_ptr(i.data())}
```

<a id="sym-1726405"></a>

## boost::poly_collection::detail::split_segment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 115 · function

```
base_iterator boost::poly_collection::detail::split_segment::end() const
```

Возвращает результат nv_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает nv_end()
```

<a id="sym-1726406"></a>

## boost::poly_collection::detail::split_segment::nv_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 116 · function

```
base_iterator boost::poly_collection::detail::split_segment::nv_end() const
```

AST · строки 116–117

```
117 Возвращает base_iterator{value_ptr(i.data()+s.size())}
```

<a id="sym-1726407"></a>

## boost::poly_collection::detail::split_segment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 118 · function

```
bool boost::poly_collection::detail::split_segment::empty() const
```

Возвращает результат nv_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает nv_empty()
```

<a id="sym-1726408"></a>

## boost::poly_collection::detail::split_segment::nv_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 119 · function

```
bool boost::poly_collection::detail::split_segment::nv_empty() const
```

Возвращает результат s.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает s.empty()
```

<a id="sym-1726409"></a>

## boost::poly_collection::detail::split_segment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 120 · function

```
std::size_t boost::poly_collection::detail::split_segment::size() const
```

Возвращает результат nv_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает nv_size()
```

<a id="sym-1726410"></a>

## boost::poly_collection::detail::split_segment::nv_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 121 · function

```
std::size_t boost::poly_collection::detail::split_segment::nv_size() const
```

Возвращает результат s.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает s.size()
```

<a id="sym-1726411"></a>

## boost::poly_collection::detail::split_segment::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 122 · function

```
std::size_t boost::poly_collection::detail::split_segment::max_size() const
```

Возвращает результат nv_max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает nv_max_size()
```

<a id="sym-1726412"></a>

## boost::poly_collection::detail::split_segment::nv_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 123 · function

```
std::size_t boost::poly_collection::detail::split_segment::nv_max_size() const
```

AST · строки 123–123

```
123 Возвращает s.max_size()-1
```

<a id="sym-1726413"></a>

## boost::poly_collection::detail::split_segment::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 124 · function

```
std::size_t boost::poly_collection::detail::split_segment::capacity() const
```

Возвращает результат nv_capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает nv_capacity()
```

<a id="sym-1726414"></a>

## boost::poly_collection::detail::split_segment::nv_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 125 · function

```
std::size_t boost::poly_collection::detail::split_segment::nv_capacity() const
```

Возвращает результат s.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает s.capacity()
```

<a id="sym-1726415"></a>

## boost::poly_collection::detail::split_segment::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 127 · function

```
base_sentinel boost::poly_collection::detail::split_segment::reserve(std::size_t n)
```

Возвращает результат nv_reserve с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает nv_reserve(n)
```

<a id="sym-1726416"></a>

## boost::poly_collection::detail::split_segment::nv_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 129 · function

```
base_sentinel boost::poly_collection::detail::split_segment::nv_reserve(std::size_t n)
```

AST · строки 129–136

```
131 Объявляет — bool rebuild=n>s.capacity();
132 Вызывает i.reserve(n+1)
133 Вызывает s.reserve(n)
134 Если (rebuild)
134   Вызывает rebuild_index()
135 Возвращает sentinel()
```

<a id="sym-1726417"></a>

## boost::poly_collection::detail::split_segment::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 138 · function

```
base_sentinel boost::poly_collection::detail::split_segment::shrink_to_fit()
```

Возвращает результат nv_shrink_to_fit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает nv_shrink_to_fit()
```

<a id="sym-1726418"></a>

## boost::poly_collection::detail::split_segment::nv_shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 140 · function

```
base_sentinel boost::poly_collection::detail::split_segment::nv_shrink_to_fit()
```

AST · строки 140–162

```
142 Защищённый блок — try
143   Объявляет — auto p=s.data();
144   Если (!s.empty())
144     Вызывает s.shrink_to_fit()
145   Иначе
146     Объявляет — store ss{s.get_allocator()};
147     Вызывает ss.reserve(1)
148     Вызывает s.swap(ss)
150   Если (p!=s.data())
151     Объявляет — index ii{{},i.get_allocator()};
152     Вызывает ii.reserve(s.capacity()+1)
153     Вызывает i.swap(ii)
154     Вызывает build_index()
157   Обработчик исключения — catch(...)
158     Вызывает rebuild_index()
159     Выбрасывает исключение — throw;
161 Возвращает sentinel()
```

<a id="sym-1726419"></a>

## boost::poly_collection::detail::split_segment::nv_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 165 · function

```
range boost::poly_collection::detail::split_segment::nv_emplace(Iterator p,Args &&...args)
```

AST · строки 165–173

```
167 Объявляет — auto q=prereserve(p);
168 Объявляет — auto it=s.emplace( iterator_from(q), value_holder_emplacing_ctor,std::forward<Args>(args)...);
171 Вызывает push_index_entry()
172 Возвращает range_from(it)
```

<a id="sym-1726420"></a>

## boost::poly_collection::detail::split_segment::nv_emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 176 · function

```
range boost::poly_collection::detail::split_segment::nv_emplace_back(Args &&...args)
```

AST · строки 176–182

```
178 Вызывает prereserve()
179 Вызывает s.emplace_back(value_holder_emplacing_ctor,std::forward<Args>(args)...)
180 Вызывает push_index_entry()
181 Возвращает range_from(s.size()-1)
```

<a id="sym-1726421"></a>

## boost::poly_collection::detail::split_segment::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 184 · function

```
range boost::poly_collection::detail::split_segment::push_back(const_value_pointer x)
```

AST · строки 184–185

```
185 Возвращает nv_push_back(const_concrete_ref(x))
```

<a id="sym-1726422"></a>

## boost::poly_collection::detail::split_segment::nv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 187 · function

```
range boost::poly_collection::detail::split_segment::nv_push_back(const Concrete & x)
```

AST · строки 187–193

```
189 Вызывает prereserve()
190 Вызывает s.emplace_back(x)
191 Вызывает push_index_entry()
192 Возвращает range_from(s.size()-1)
```

<a id="sym-1726423"></a>

## boost::poly_collection::detail::split_segment::push_back_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 195 · function

```
range boost::poly_collection::detail::split_segment::push_back_move(value_pointer x)
```

AST · строки 195–196

```
196 Возвращает nv_push_back(std::move(concrete_ref(x)))
```

<a id="sym-1726424"></a>

## boost::poly_collection::detail::split_segment::nv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 198 · function

```
range boost::poly_collection::detail::split_segment::nv_push_back(Concrete && x)
```

AST · строки 198–204

```
200 Вызывает prereserve()
201 Вызывает s.emplace_back(std::move(x))
202 Вызывает push_index_entry()
203 Возвращает range_from(s.size()-1)
```

<a id="sym-1726425"></a>

## boost::poly_collection::detail::split_segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 206 · function

```
range boost::poly_collection::detail::split_segment::insert(const_base_iterator p,const_value_pointer x)
```

AST · строки 206–207

```
207 Возвращает nv_insert(const_iterator(p),const_concrete_ref(x))
```

<a id="sym-1726426"></a>

## boost::poly_collection::detail::split_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 209 · function

```
range boost::poly_collection::detail::split_segment::nv_insert(const_iterator p,const Concrete & x)
```

AST · строки 209–215

```
211 Записывает в p значение prereserve(p)
212 Объявляет — auto it=s.emplace(iterator_from(p),x);
213 Вызывает push_index_entry()
214 Возвращает range_from(it)
```

<a id="sym-1726427"></a>

## boost::poly_collection::detail::split_segment::insert_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 217 · function

```
range boost::poly_collection::detail::split_segment::insert_move(const_base_iterator p,value_pointer x)
```

AST · строки 217–218

```
218 Возвращает nv_insert(const_iterator(p),std::move(concrete_ref(x)))
```

<a id="sym-1726428"></a>

## boost::poly_collection::detail::split_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 220 · function

```
range boost::poly_collection::detail::split_segment::nv_insert(const_iterator p,Concrete && x)
```

AST · строки 220–226

```
222 Записывает в p значение prereserve(p)
223 Объявляет — auto it=s.emplace(iterator_from(p),std::move(x));
224 Вызывает push_index_entry()
225 Возвращает range_from(it)
```

<a id="sym-1726429"></a>

## boost::poly_collection::detail::split_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 229 · function

```
range boost::poly_collection::detail::split_segment::nv_insert(InputIterator first,InputIterator last)
```

AST · строки 229–233

```
231 Возвращает nv_insert( const_iterator(concrete_ptr(s.data()+s.size())),first,last)
```

<a id="sym-1726430"></a>

## boost::poly_collection::detail::split_segment::nv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 236 · function

```
range boost::poly_collection::detail::split_segment::nv_insert(const_iterator p,InputIterator first,InputIterator last)
```

Возвращает результат insert с аргументами  p,first,last, typename std::iterator_traits<InputIterator>::iterator_category{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 236–241

```
238 Возвращает insert( p,first,last, typename std::iterator_traits<InputIterator>::iterator_category{})
```

<a id="sym-1726431"></a>

## boost::poly_collection::detail::split_segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 243 · function

```
range boost::poly_collection::detail::split_segment::erase(const_base_iterator p)
```

AST · строки 243–244

```
244 Возвращает nv_erase(const_iterator(p))
```

<a id="sym-1726432"></a>

## boost::poly_collection::detail::split_segment::nv_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 246 · function

```
range boost::poly_collection::detail::split_segment::nv_erase(const_iterator p)
```

AST · строки 246–250

```
248 Вызывает pop_index_entry()
249 Возвращает range_from(s.erase(iterator_from(p)))
```

<a id="sym-1726433"></a>

## boost::poly_collection::detail::split_segment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 252 · function

```
range boost::poly_collection::detail::split_segment::erase(const_base_iterator first,const_base_iterator last)
```

AST · строки 252–253

```
253 Возвращает nv_erase(const_iterator(first),const_iterator(last))
```

<a id="sym-1726434"></a>

## boost::poly_collection::detail::split_segment::nv_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 255 · function

```
range boost::poly_collection::detail::split_segment::nv_erase(const_iterator first,const_iterator last)
```

AST · строки 255–261

```
257 Объявляет — std::size_t n=s.size();
258 Объявляет — auto it=s.erase(iterator_from(first),iterator_from(last));
259 Вызывает pop_index_entry(n-s.size())
260 Возвращает range_from(it)
```

<a id="sym-1726435"></a>

## boost::poly_collection::detail::split_segment::erase_till_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 263 · function

```
range boost::poly_collection::detail::split_segment::erase_till_end(const_base_iterator first)
```

AST · строки 263–269

```
265 Объявляет — std::size_t n=s.size();
266 Объявляет — auto it=s.erase(iterator_from(first),s.end());
267 Вызывает pop_index_entry(n-s.size())
268 Возвращает range_from(it)
```

<a id="sym-1726436"></a>

## boost::poly_collection::detail::split_segment::erase_from_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 271 · function

```
range boost::poly_collection::detail::split_segment::erase_from_begin(const_base_iterator last)
```

AST · строки 271–277

```
273 Объявляет — std::size_t n=s.size();
274 Объявляет — auto it=s.erase(s.begin(),iterator_from(last));
275 Вызывает pop_index_entry(n-s.size())
276 Возвращает range_from(it)
```

<a id="sym-1726437"></a>

## boost::poly_collection::detail::split_segment::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 279 · function

```
base_sentinel boost::poly_collection::detail::split_segment::clear()
```

Возвращает результат nv_clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает nv_clear()
```

<a id="sym-1726438"></a>

## boost::poly_collection::detail::split_segment::nv_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 281 · function

```
base_sentinel boost::poly_collection::detail::split_segment::nv_clear()
```

AST · строки 281–286

```
283 Вызывает s.clear()
284 Цикл — for(std::size_t n=i.size()-1;n--;)
284   Вызывает i.pop_back()
285 Возвращает sentinel()
```

<a id="sym-1726439"></a>

## boost::poly_collection::detail::split_segment::new_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 290 · function

```
segment_backend_unique_ptr boost::poly_collection::detail::split_segment::new_(segment_allocator_type al,Args &&...args)
```

AST · строки 290–302

```
293 Объявляет — auto p=std::allocator_traits<segment_allocator_type>::allocate(al,1);
294 Защищённый блок — try
295   Операция — ::new ((void*)p) split_segment{std::forward<Args>(args)...}
297   Обработчик исключения — catch(...)
298     Вызывает std::allocator_traits<segment_allocator_type>::deallocate(al,p,1)
299     Выбрасывает исключение — throw;
301 Возвращает {p,&delete_}
```

<a id="sym-1726440"></a>

## boost::poly_collection::detail::split_segment::delete_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 304 · function

```
void boost::poly_collection::detail::split_segment::delete_(segment_backend * p)
```

AST · строки 304–310

```
306 Объявляет — auto q=static_cast<split_segment*>(p);
307 Объявляет — auto al=segment_allocator_type{q->s.get_allocator()};
308 Вызывает q->~split_segment()
309 Вызывает std::allocator_traits<segment_allocator_type>::deallocate(al,q,1)
```

<a id="sym-1726441"></a>

## boost::poly_collection::detail::split_segment::split_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 312 · function

```
boost::poly_collection::detail::split_segment::split_segment(const Allocator & al)
```

AST · строки 312–318

```
312 Инициализирует — : s{typename store::allocator_type{al}}, i{{},typename index::allocator_type{al}}
316 Вызывает s.reserve(1)
317 Вызывает build_index()
```

<a id="sym-1726442"></a>

## boost::poly_collection::detail::split_segment::split_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 320 · function

```
boost::poly_collection::detail::split_segment::split_segment(store && s_)
```

AST · строки 320–325

```
320 Инициализирует — : s{std::move(s_)},i{{},typename index::allocator_type{s.get_allocator()}}
323 Вызывает s.reserve(1)
324 Вызывает build_index()
```

<a id="sym-1726443"></a>

## boost::poly_collection::detail::split_segment::prereserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 327 · function

```
void boost::poly_collection::detail::split_segment::prereserve()
```

AST · строки 327–330

```
329 Если (s.size()==s.capacity())
329   Вызывает expand()
```

<a id="sym-1726444"></a>

## boost::poly_collection::detail::split_segment::prereserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 332 · function

```
const_base_iterator boost::poly_collection::detail::split_segment::prereserve(const_base_iterator p)
```

AST · строки 332–340

```
334 Если (s.size()==s.capacity())
335   Объявляет — auto n=p-i.data();
336   Вызывает expand()
337   Возвращает const_base_iterator{i.data()+n}
339 Иначе
339   Возвращает p
```

<a id="sym-1726445"></a>

## boost::poly_collection::detail::split_segment::prereserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 342 · function

```
const_iterator boost::poly_collection::detail::split_segment::prereserve(const_iterator p)
```

AST · строки 342–350

```
344 Если (s.size()==s.capacity())
345   Объявляет — auto n=p-const_concrete_ptr(s.data());
346   Вызывает expand()
347   Возвращает const_concrete_ptr(s.data())+n
349 Иначе
349   Возвращает p
```

<a id="sym-1726446"></a>

## boost::poly_collection::detail::split_segment::prereserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 352 · function

```
const_iterator boost::poly_collection::detail::split_segment::prereserve(const_iterator p,std::size_t m)
```

AST · строки 352–360

```
354 Если (s.size()+m>s.capacity())
355   Объявляет — auto n=p-const_concrete_ptr(s.data());
356   Вызывает expand(m)
357   Возвращает const_concrete_ptr(s.data())+n
359 Иначе
359   Возвращает p
```

<a id="sym-1726447"></a>

## boost::poly_collection::detail::split_segment::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 362 · function

```
void boost::poly_collection::detail::split_segment::expand()
```

AST · строки 362–371

```
364 Объявляет — std::size_t c= s.size()<=1||(s.max_size()-1-s.size())/2<s.size()? s.size()+1: s.size()+s.size()/2;
368 Вызывает i.reserve(c+1)
369 Вызывает s.reserve(c)
370 Вызывает rebuild_index()
```

<a id="sym-1726448"></a>

## boost::poly_collection::detail::split_segment::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 373 · function

```
void boost::poly_collection::detail::split_segment::expand(std::size_t m)
```

AST · строки 373–378

```
375 Вызывает i.reserve(s.size()+m+1)
376 Вызывает s.reserve(s.size()+m)
377 Вызывает rebuild_index()
```

<a id="sym-1726449"></a>

## boost::poly_collection::detail::split_segment::build_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 380 · function

```
void boost::poly_collection::detail::split_segment::build_index(std::size_t start=0)
```

AST · строки 380–385

```
382 Цикл — for(std::size_t n=start,m=s.size();n<=m;++n)
383   Вызывает i.push_back(Model::make_value_type(concrete_ref(s.data()[n])))
384 Операция — ;
```

<a id="sym-1726450"></a>

## boost::poly_collection::detail::split_segment::rebuild_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 387 · function

```
void boost::poly_collection::detail::split_segment::rebuild_index()
```

AST · строки 387–391

```
389 Вызывает i.clear()
390 Вызывает build_index()
```

<a id="sym-1726451"></a>

## boost::poly_collection::detail::split_segment::push_index_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 393 · function

```
void boost::poly_collection::detail::split_segment::push_index_entry()
```

AST · строки 393–396

```
395 Вызывает build_index(s.size())
```

<a id="sym-1726452"></a>

## boost::poly_collection::detail::split_segment::pop_index_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 398 · function

```
void boost::poly_collection::detail::split_segment::pop_index_entry(std::size_t n=1)
```

AST · строки 398–401

```
400 Цикл с условием — while(n--)
400   Вызывает i.pop_back()
```

<a id="sym-1726453"></a>

## boost::poly_collection::detail::split_segment::concrete_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 403 · function

```
Concrete & boost::poly_collection::detail::split_segment::concrete_ref(value_pointer p)
```

Границы Ctags · строки 403–406

```
405 Возвращает *static_cast<Concrete*>(p)
```

<a id="sym-1726454"></a>

## boost::poly_collection::detail::split_segment::concrete_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 408 · function

```
Concrete & boost::poly_collection::detail::split_segment::concrete_ref(store_value_type & r)
```

Границы Ctags · строки 408–411

```
410 Возвращает *concrete_ptr(&r)
```

<a id="sym-1726455"></a>

## boost::poly_collection::detail::split_segment::const_concrete_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 413 · function

```
const Concrete & boost::poly_collection::detail::split_segment::const_concrete_ref(const_value_pointer p)
```

Границы Ctags · строки 413–416

```
415 Возвращает *static_cast<const Concrete*>(p)
```

<a id="sym-1726456"></a>

## boost::poly_collection::detail::split_segment::concrete_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 418 · function

```
Concrete * boost::poly_collection::detail::split_segment::concrete_ptr(store_value_type * p)
```

AST · строки 418–422

```
420 Возвращает reinterpret_cast<Concrete*>( static_cast<value_holder_base<Concrete>*>(p))
```

<a id="sym-1726457"></a>

## boost::poly_collection::detail::split_segment::const_concrete_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 424 · function

```
const Concrete * boost::poly_collection::detail::split_segment::const_concrete_ptr(const store_value_type * p)
```

AST · строки 424–427

```
426 Возвращает concrete_ptr(const_cast<store_value_type*>(p))
```

<a id="sym-1726458"></a>

## boost::poly_collection::detail::split_segment::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 429 · function

```
value_type * boost::poly_collection::detail::split_segment::value_ptr(const value_type * p)
```

AST · строки 429–432

```
431 Возвращает const_cast<value_type*>(p)
```

<a id="sym-1726459"></a>

## boost::poly_collection::detail::split_segment::iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 440 · function

```
store_iterator boost::poly_collection::detail::split_segment::iterator_from(const_base_iterator p)
```

AST · строки 440–443

```
442 Возвращает s.begin()+(p-i.data())
```

<a id="sym-1726460"></a>

## boost::poly_collection::detail::split_segment::iterator_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 445 · function

```
store_iterator boost::poly_collection::detail::split_segment::iterator_from(const_iterator p)
```

AST · строки 445–448

```
447 Возвращает s.begin()+(p-const_concrete_ptr(s.data()))
```

<a id="sym-1726461"></a>

## boost::poly_collection::detail::split_segment::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 450 · function

```
base_sentinel boost::poly_collection::detail::split_segment::sentinel() const
```

AST · строки 450–453

```
452 Возвращает base_iterator{value_ptr(i.data()+s.size())}
```

<a id="sym-1726462"></a>

## boost::poly_collection::detail::split_segment::range_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 455 · function

```
range boost::poly_collection::detail::split_segment::range_from(const_store_iterator it) const
```

AST · строки 455–458

```
457 Возвращает {base_iterator{value_ptr(i.data()+(it-s.begin()))},sentinel()}
```

<a id="sym-1726463"></a>

## boost::poly_collection::detail::split_segment::range_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 460 · function

```
range boost::poly_collection::detail::split_segment::range_from(std::size_t n) const
```

AST · строки 460–463

```
462 Возвращает {base_iterator{value_ptr(i.data()+n)},sentinel()}
```

<a id="sym-1726464"></a>

## boost::poly_collection::detail::split_segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 466 · function

```
range boost::poly_collection::detail::split_segment::insert(const_iterator p,InputIterator first,InputIterator last,std::input_iterator_tag)
```

AST · строки 466–477

```
470 Объявляет — std::size_t n=0;
471 Цикл — for(;first!=last;++first,++n,++p)
472   Записывает в p значение prereserve(p)
473   Вызывает s.emplace(iterator_from(p),*first)
474   Вызывает push_index_entry()
476 Возвращает range_from(iterator_from(p-n))
```

<a id="sym-1726465"></a>

## boost::poly_collection::detail::split_segment::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/split_segment.hpp, строка 480 · function

```
range boost::poly_collection::detail::split_segment::insert(const_iterator p,InputIterator first,InputIterator last,std::forward_iterator_tag)
```

AST · строки 480–498

```
484 Объявляет — auto n=s.size();
485 Объявляет — auto m=static_cast<std::size_t>(std::distance(first,last));
486 Если (m)
487   Записывает в p значение prereserve(p,m)
488   Защищённый блок — try
489     Вызывает s.insert(iterator_from(p),first,last)
491     Обработчик исключения — catch(...)
492       Вызывает build_index(n+1)
493       Выбрасывает исключение — throw;
495   Вызывает build_index(n+1)
497 Возвращает range_from(iterator_from(p))
```

<a id="sym-1726466"></a>

## boost::poly_collection::detail::stride_iterator::stride_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 38 · prototype

```
boost::poly_collection::detail::stride_iterator::stride_iterator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726467"></a>

## boost::poly_collection::detail::stride_iterator::stride_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 39 · function

```
boost::poly_collection::detail::stride_iterator::stride_iterator(Value * p,std::size_t stride)
```

AST · строки 39–39

```
39 Инициализирует — :p{p},stride_{stride}
39 Пустое тело функции.
```

<a id="sym-1726468"></a>

## boost::poly_collection::detail::stride_iterator::stride_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 40 · prototype

```
boost::poly_collection::detail::stride_iterator::stride_iterator(const stride_iterator &)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726469"></a>

## boost::poly_collection::detail::stride_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 41 · prototype

```
stride_iterator & boost::poly_collection::detail::stride_iterator::operator =(const stride_iterator &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726470"></a>

## boost::poly_collection::detail::stride_iterator::stride_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 48 · function

```
boost::poly_collection::detail::stride_iterator::stride_iterator(const stride_iterator<NonConstValue> & x)
```

AST · строки 48–49

```
48 Инициализирует — : p{x.p},stride_{x.stride_}
49 Пустое тело функции.
```

<a id="sym-1726471"></a>

## boost::poly_collection::detail::stride_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 56 · function

```
stride_iterator & boost::poly_collection::detail::stride_iterator::operator =(const stride_iterator<NonConstValue> & x)
```

Границы Ctags · строки 56–60

```
58 Записывает в p значение x.p
58 Записывает в stride_ значение x.stride_
59 Возвращает *this
```

<a id="sym-1726472"></a>

## boost::poly_collection::detail::stride_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 64 · function

```
stride_iterator & boost::poly_collection::detail::stride_iterator::operator =(Value * p_)
```

Границы Ctags · строки 64–64

```
64 Записывает в p значение p_
64 Возвращает *this
```

<a id="sym-1726473"></a>

## boost::poly_collection::detail::stride_iterator::operator Value*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 65 · function

```
boost::poly_collection::detail::stride_iterator::operator Value*() const
```

Границы Ctags · строки 65–65

```
65 Возвращает p
```

<a id="sym-1726474"></a>

## boost::poly_collection::detail::stride_iterator::operator DerivedValue*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 77 · function

```
BOOST_POLY_COLLECTION_NO_SANITIZE boost::poly_collection::detail::stride_iterator::operator DerivedValue*() const
```

Границы Ctags · строки 77–78

```
78 Возвращает static_cast<DerivedValue*>(p)
```

<a id="sym-1726475"></a>

## boost::poly_collection::detail::stride_iterator::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 82 · function

```
std::size_t boost::poly_collection::detail::stride_iterator::stride() const
```

AST · строки 82–82

```
82 Возвращает stride_
```

<a id="sym-1726476"></a>

## boost::poly_collection::detail::stride_iterator::char_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 94 · function

```
char_pointer boost::poly_collection::detail::stride_iterator::char_ptr(Value * p)
```

AST · строки 94–95

```
95 Возвращает reinterpret_cast<char_pointer>(p)
```

<a id="sym-1726477"></a>

## boost::poly_collection::detail::stride_iterator::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 96 · function

```
Value * boost::poly_collection::detail::stride_iterator::value_ptr(char_pointer p)
```

AST · строки 96–97

```
97 Возвращает reinterpret_cast<Value*>(p)
```

<a id="sym-1726478"></a>

## boost::poly_collection::detail::stride_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 101 · function

```
Value & boost::poly_collection::detail::stride_iterator::dereference() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *p
```

<a id="sym-1726479"></a>

## boost::poly_collection::detail::stride_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 102 · function

```
bool boost::poly_collection::detail::stride_iterator::equal(const stride_iterator & x) const
```

Результат определяет оператор == для левого операнда p и правого операнда x.p.

AST · строки 102–102

```
102 Возвращает p==x.p
```

<a id="sym-1726480"></a>

## boost::poly_collection::detail::stride_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 103 · function

```
void boost::poly_collection::detail::stride_iterator::increment()
```

AST · строки 103–103

```
103 Записывает в p значение value_ptr(char_ptr(p)+stride_)
```

<a id="sym-1726481"></a>

## boost::poly_collection::detail::stride_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 104 · function

```
void boost::poly_collection::detail::stride_iterator::decrement()
```

AST · строки 104–104

```
104 Записывает в p значение value_ptr(char_ptr(p)-stride_)
```

<a id="sym-1726482"></a>

## boost::poly_collection::detail::stride_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 106 · function

```
void boost::poly_collection::detail::stride_iterator::advance(Integral n)
```

AST · строки 106–107

```
107 Записывает в p значение value_ptr(char_ptr(p)+n*(std::ptrdiff_t)stride_)
```

<a id="sym-1726483"></a>

## boost::poly_collection::detail::stride_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/stride_iterator.hpp, строка 108 · function

```
std::ptrdiff_t boost::poly_collection::detail::stride_iterator::distance_to(const stride_iterator & x) const
```

AST · строки 108–109

```
109 Возвращает (char_ptr(x.p)-char_ptr(p))/(std::ptrdiff_t)stride_
```

<a id="sym-1726484"></a>

## boost::poly_collection::detail::type_info_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 43 · function

```
std::size_t boost::poly_collection::detail::type_info_hash::operator ()(const std::type_info & i) const
```

Возвращает результат i.hash_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–44

```
44 Возвращает i.hash_code()
```

<a id="sym-1726485"></a>

## boost::poly_collection::detail::type_info_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 49 · function

```
bool boost::poly_collection::detail::type_info_equal_to::operator ()(const std::type_info & i,const std::type_info & j) const
```

Результат определяет оператор == для левого операнда i и правого операнда j.

AST · строки 49–51

```
51 Возвращает i==j
```

<a id="sym-1726486"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 73 · prototype

```
boost::poly_collection::detail::type_info_map::type_info_map()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726487"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 74 · function

```
boost::poly_collection::detail::type_info_map::type_info_map(const type_info_map & x)
```

AST · строки 74–78

```
74 Инициализирует — : map{x.map}, cache{make<cache_type>(std::allocator_traits<cache_allocator_type>:: select_on_container_copy_construction(x.cache.get_allocator()))}
78 Вызывает build_cache(x.cache)
```

<a id="sym-1726488"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 79 · prototype

```
boost::poly_collection::detail::type_info_map::type_info_map(type_info_map && x)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726489"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 80 · function

```
boost::poly_collection::detail::type_info_map::type_info_map(const allocator_type & al)
```

AST · строки 80–81

```
80 Инициализирует — : map{make<map_type>(al)},cache{make<cache_type>(al)}
81 Пустое тело функции.
```

<a id="sym-1726490"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 82 · function

```
boost::poly_collection::detail::type_info_map::type_info_map(const type_info_map & x,const allocator_type & al)
```

AST · строки 82–84

```
82 Инициализирует — : map{make(x.map,al)},cache{make<cache_type>(al)}
84 Вызывает build_cache(x.cache)
```

<a id="sym-1726491"></a>

## boost::poly_collection::detail::type_info_map::type_info_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 85 · function

```
boost::poly_collection::detail::type_info_map::type_info_map(type_info_map && x,const allocator_type & al)
```

AST · строки 85–98

```
85 Инициализирует — : map{make(std::move(x.map),al)}, cache{ al==allocator_type{x.map.get_allocator()}&&x.map.empty()? make(std::move(x.cache),al): make<cache_type>(al) }
93 Если (!(al==allocator_type{x.map.get_allocator()}&&x.map.empty()))
94   Вызывает build_cache(x.cache)
96 Вызывает x.map.clear()
97 Вызывает x.cache.clear()
```

<a id="sym-1726492"></a>

## boost::poly_collection::detail::type_info_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 100 · function

```
type_info_map & boost::poly_collection::detail::type_info_map::operator =(const type_info_map & x)
```

Границы Ctags · строки 100–113

```
102 Если (this!=&x)
102   Защищённый блок — try
103     Записывает в map значение x.map
104     Записывает в cache значение make<cache_type>(map.get_allocator())
105     Вызывает build_cache(x.cache)
107     Обработчик исключения — catch(...)
108       Вызывает map.clear()
109       Вызывает cache.clear()
110       Выбрасывает исключение — throw;
112 Возвращает *this
```

<a id="sym-1726493"></a>

## boost::poly_collection::detail::type_info_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 115 · function

```
type_info_map & boost::poly_collection::detail::type_info_map::operator =(type_info_map && x)
```

Границы Ctags · строки 115–136

```
117 Если (this!=&x)
117   Защищённый блок — try
118     Записывает в map значение std::move(x.map)
119     Если (map.get_allocator()==x.map.get_allocator())
120       Записывает в cache значение std::move(x.cache)
122     Иначе
123       Записывает в cache значение make<cache_type>(map.get_allocator())
124       Вызывает build_cache(x.cache)
125       Вызывает x.cache.clear()
128     Обработчик исключения — catch(...)
129       Вызывает map.clear()
130       Вызывает cache.clear()
131       Вызывает x.map.clear()
132       Вызывает x.cache.clear()
133       Выбрасывает исключение — throw;
135 Возвращает *this
```

<a id="sym-1726494"></a>

## boost::poly_collection::detail::type_info_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 138 · function

```
allocator_type boost::poly_collection::detail::type_info_map::get_allocator() const
```

Возвращает результат map.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает map.get_allocator()
```

<a id="sym-1726495"></a>

## boost::poly_collection::detail::type_info_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 140 · function

```
iterator boost::poly_collection::detail::type_info_map::begin()
```

Возвращает результат map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает map.begin()
```

<a id="sym-1726496"></a>

## boost::poly_collection::detail::type_info_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 141 · function

```
iterator boost::poly_collection::detail::type_info_map::end()
```

Возвращает результат map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает map.end()
```

<a id="sym-1726497"></a>

## boost::poly_collection::detail::type_info_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 142 · function

```
const_iterator boost::poly_collection::detail::type_info_map::begin() const
```

Возвращает результат map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает map.begin()
```

<a id="sym-1726498"></a>

## boost::poly_collection::detail::type_info_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 143 · function

```
const_iterator boost::poly_collection::detail::type_info_map::end() const
```

Возвращает результат map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает map.end()
```

<a id="sym-1726499"></a>

## boost::poly_collection::detail::type_info_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 144 · function

```
const_iterator boost::poly_collection::detail::type_info_map::cbegin() const
```

Возвращает результат map.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает map.cbegin()
```

<a id="sym-1726500"></a>

## boost::poly_collection::detail::type_info_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 145 · function

```
const_iterator boost::poly_collection::detail::type_info_map::cend() const
```

Возвращает результат map.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает map.cend()
```

<a id="sym-1726501"></a>

## boost::poly_collection::detail::type_info_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 147 · function

```
iterator boost::poly_collection::detail::type_info_map::find(const key_type & key)
```

AST · строки 147–154

```
149 Объявляет — auto cit=cache.find(&key);
150 Если (cit!=cache.end())
150   Возвращает cit->second
151 Объявляет — auto mit=map.find(key);
152 Если (mit!=map.end())
152   Вызывает cache.insert({&key,mit})
153 Возвращает mit
```

<a id="sym-1726502"></a>

## boost::poly_collection::detail::type_info_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 156 · function

```
const_iterator boost::poly_collection::detail::type_info_map::find(const key_type & key) const
```

AST · строки 156–161

```
158 Объявляет — auto cit=cache.find(&key);
159 Если (cit!=cache.end())
159   Возвращает cit->second
160 Возвращает map.find(key)
```

<a id="sym-1726503"></a>

## boost::poly_collection::detail::type_info_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 164 · function

```
std::pair<iterator,bool> boost::poly_collection::detail::type_info_map::insert(const key_type & key,P && x)
```

AST · строки 164–171

```
166 Объявляет — auto c=map.bucket_count();
167 Объявляет — auto p=map.emplace(key,std::forward<P>(x));
168 Если (map.bucket_count()!=c)
168   Вызывает rebuild_cache()
169 Вызывает cache.insert({&key,p.first})
170 Возвращает p
```

<a id="sym-1726504"></a>

## boost::poly_collection::detail::type_info_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 173 · function

```
void boost::poly_collection::detail::type_info_map::swap(type_info_map & x)
```

AST · строки 173–173

```
173 Вызывает map.swap(x.map)
173 Вызывает cache.swap(x.cache)
```

<a id="sym-1726505"></a>

## boost::poly_collection::detail::type_info_map::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 191 · function

```
UnorderedMap boost::poly_collection::detail::type_info_map::make(const typename UnorderedMap::allocator_type & al)
```

AST с фрагментами · строки 191–196

```
193 Возвращает UnorderedMap{ 10,typename UnorderedMap::hasher{},typename UnorderedMap::key_equal{},al }
```

<a id="sym-1726506"></a>

## boost::poly_collection::detail::type_info_map::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 199 · function

```
std::decay<UnorderedMap>::type boost::poly_collection::detail::type_info_map::make(UnorderedMap && x,const typename std::decay<UnorderedMap>::type::allocator_type & al)
```

AST с фрагментами · строки 199–216

```
203 Операция — using RawUnorderedMap=typename std::decay<UnorderedMap>::type;
204 Операция — using iterator=typename std::conditional< !std::is_lvalue_reference<UnorderedMap>::value&& !std::is_const<UnorderedMap>::value, std::move_iterator<typename RawUnorderedMap::iterator>, typename RawUnorderedMap::const_iterator >::type;
211 Возвращает RawUnorderedMap{ iterator{x.begin()},iterator{x.end()},0, typename RawUnorderedMap::hasher{},typename RawUnorderedMap::key_equal{}, al }
```

<a id="sym-1726507"></a>

## boost::poly_collection::detail::type_info_map::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 219 · function

```
UnorderedMap boost::poly_collection::detail::type_info_map::make(const typename UnorderedMap::allocator_type & al)
```

AST · строки 219–222

```
221 Возвращает UnorderedMap{al}
```

<a id="sym-1726508"></a>

## boost::poly_collection::detail::type_info_map::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 225 · function

```
std::decay<UnorderedMap>::type boost::poly_collection::detail::type_info_map::make(UnorderedMap && x,const typename std::decay<UnorderedMap>::type::allocator_type & al)
```

AST · строки 225–230

```
229 Возвращает {std::forward<UnorderedMap>(x),al}
```

<a id="sym-1726509"></a>

## boost::poly_collection::detail::type_info_map::build_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 233 · function

```
void boost::poly_collection::detail::type_info_map::build_cache(const cache_type & x)
```

AST · строки 233–236

```
235 Перебор — for(const auto& p:x)
235   Вызывает cache.insert({p.first,map.find(*p.first)})
```

<a id="sym-1726510"></a>

## boost::poly_collection::detail::type_info_map::rebuild_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 238 · function

```
void boost::poly_collection::detail::type_info_map::rebuild_cache()
```

AST · строки 238–241

```
240 Перебор — for(auto& p:cache)
240   Записывает в p.second значение map.find(*p.first)
```

<a id="sym-1726511"></a>

## boost::poly_collection::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_info_map.hpp, строка 248 · function

```
void boost::poly_collection::detail::swap(type_info_map<T,Allocator> & x,type_info_map<T,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает x.swap(y)
```

<a id="sym-1726512"></a>

## boost::poly_collection::detail::restitute_range_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 148 · function

```
decltype(std::declval<F> ()(s.begin (),s.end ())) boost::poly_collection::detail::restitute_range_class::operator ()(SegmentInfo && s)
```

AST · строки 148–159

```
151 Операция — using traits=iterator_traits<decltype(s.begin())>;
152 Операция — using local_iterator=typename traits::template local_iterator<T>;
154 Если (s.type_info()==traits::template index<T>())
155   Возвращает (this->f)( local_iterator{s.begin()},local_iterator{s.end()})
157 Иначе
158   Возвращает super::operator()(std::forward<SegmentInfo>(s))
```

<a id="sym-1726513"></a>

## boost::poly_collection::detail::restitute_range_class::restitute_range_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 165 · function

```
boost::poly_collection::detail::restitute_range_class::restitute_range_class(const F & f)
```

AST · строки 165–165

```
165 Инициализирует — :f(f)
165 Пустое тело функции.
```

<a id="sym-1726514"></a>

## boost::poly_collection::detail::restitute_range_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 168 · function

```
decltype(std::declval<F> ()(s.begin (),s.end ())) boost::poly_collection::detail::restitute_range_class::operator ()(SegmentInfo && s)
```

AST · строки 168–175

```
171 Операция — using traits=iterator_traits<decltype(s.begin())>;
172 Операция — using local_iterator=typename traits::template local_iterator<T>;
174 Возвращает f(local_iterator{s.begin()},local_iterator{s.end()})
```

<a id="sym-1726515"></a>

## boost::poly_collection::detail::restitute_range_class::restitute_range_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 183 · function

```
boost::poly_collection::detail::restitute_range_class::restitute_range_class(const F & f)
```

AST · строки 183–183

```
183 Инициализирует — :f(f)
183 Пустое тело функции.
```

<a id="sym-1726516"></a>

## boost::poly_collection::detail::restitute_range_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 186 · function

```
decltype(std::declval<F> ()(s.begin (),s.end ())) boost::poly_collection::detail::restitute_range_class::operator ()(SegmentInfo && s)
```

AST · строки 186–190

```
189 Возвращает f(s.begin(),s.end())
```

<a id="sym-1726517"></a>

## boost::poly_collection::detail::restitute_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 199 · function

```
mp11::mp_apply<restitute_range_class,mp11::mp_append<mp11::mp_list<is_total_restitution<Model,RestitutionList>,decltype(tail_closure (f,std::forward<Args> (args)...)) >,RestitutionList>> boost::poly_collection::detail::restitute_range(const F & f,Args &&...args)
```

AST · строки 199–211

```
210 Возвращает tail_closure(f,std::forward<Args>(args)...)
```

<a id="sym-1726518"></a>

## boost::poly_collection::detail::restitute_iterator_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 232 · function

```
decltype(std::declval<F> ()(LocalIterator{it},std::forward<Args> (args)...)) boost::poly_collection::detail::restitute_iterator_class::operator ()(const TypeIndex & info,Iterator && it,Args &&...args)
```

AST · строки 232–245

```
237 Если (static_cast<const typename Traits::type_index&>(info)== Traits::template index<T>())
239   Возвращает (this->f)(LocalIterator{it},std::forward<Args>(args)...)
241 Иначе
242   Возвращает super::operator()( info,std::forward<Iterator>(it),std::forward<Args>(args)...)
```

<a id="sym-1726519"></a>

## boost::poly_collection::detail::restitute_iterator_class::restitute_iterator_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 251 · function

```
boost::poly_collection::detail::restitute_iterator_class::restitute_iterator_class(const F & f)
```

AST · строки 251–251

```
251 Инициализирует — :f(f)
251 Пустое тело функции.
```

<a id="sym-1726520"></a>

## boost::poly_collection::detail::restitute_iterator_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 258 · function

```
decltype(std::declval<F> ()(LocalIterator{it},std::forward<Args> (args)...)) boost::poly_collection::detail::restitute_iterator_class::operator ()(const TypeIndex & info,Iterator && it,Args &&...args)
```

AST · строки 258–264

```
263 Возвращает f(LocalIterator{it},std::forward<Args>(args)...)
```

<a id="sym-1726521"></a>

## boost::poly_collection::detail::restitute_iterator_class::restitute_iterator_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 272 · function

```
boost::poly_collection::detail::restitute_iterator_class::restitute_iterator_class(const F & f)
```

AST · строки 272–272

```
272 Инициализирует — :f(f)
272 Пустое тело функции.
```

<a id="sym-1726522"></a>

## boost::poly_collection::detail::restitute_iterator_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 275 · function

```
decltype(std::declval<F> ()(std::forward<Iterator> (it),std::forward<Args> (args)...)) boost::poly_collection::detail::restitute_iterator_class::operator ()(const TypeIndex &,Iterator && it,Args &&...args)
```

AST · строки 275–282

```
281 Возвращает f(std::forward<Iterator>(it),std::forward<Args>(args)...)
```

<a id="sym-1726523"></a>

## boost::poly_collection::detail::restitute_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/type_restitution.hpp, строка 291 · function

```
mp11::mp_apply<restitute_iterator_class,mp11::mp_append<mp11::mp_list<is_total_restitution<Model,RestitutionList>,decltype(tail_closure (f,std::forward<Args> (args)...)) >,RestitutionList>> boost::poly_collection::detail::restitute_iterator(const F & f,Args &&...args)
```

AST · строки 291–303

```
302 Возвращает tail_closure(f,std::forward<Args>(args)...)
```

<a id="sym-1726524"></a>

## boost::poly_collection::detail::value_holder::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 88 · function

```
T * boost::poly_collection::detail::value_holder::data()
```

AST · строки 88–88

```
88 Возвращает reinterpret_cast<T*>(&this->s)
```

<a id="sym-1726525"></a>

## boost::poly_collection::detail::value_holder::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 89 · function

```
const T * boost::poly_collection::detail::value_holder::data() const
```

AST · строки 89–90

```
90 Возвращает reinterpret_cast<const T*>(&this->s)
```

<a id="sym-1726526"></a>

## boost::poly_collection::detail::value_holder::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 92 · function

```
T & boost::poly_collection::detail::value_holder::value()
```

Границы Ctags · строки 92–92

```
92 Возвращает *static_cast<T*>(data())
```

<a id="sym-1726527"></a>

## boost::poly_collection::detail::value_holder::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 93 · function

```
const T & boost::poly_collection::detail::value_holder::value() const
```

Границы Ctags · строки 93–93

```
93 Возвращает *static_cast<const T*>(data())
```

<a id="sym-1726528"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 100 · function

```
boost::poly_collection::detail::value_holder::value_holder(Allocator & al,const U & x)
```

Передаёт управление allocator_copy с аргументами al,x. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
102 Вызывает allocator_copy(al,x)
```

<a id="sym-1726529"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 107 · function

```
boost::poly_collection::detail::value_holder::value_holder(Allocator & al,U && x)
```

AST · строки 107–109

```
109 Вызывает std::allocator_traits<Allocator>::construct(al,data(),std::move(x))
```

<a id="sym-1726530"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 114 · function

```
boost::poly_collection::detail::value_holder::value_holder(Allocator & al,value_holder_emplacing_ctor_t,Args &&...args)
```

AST · строки 114–116

```
115 Вызывает std::allocator_traits<Allocator>::construct( al,data(),std::forward<Args>(args)...)
```

<a id="sym-1726531"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 121 · function

```
boost::poly_collection::detail::value_holder::value_holder(Allocator & al,const value_holder & x)
```

AST · строки 121–123

```
123 Вызывает allocator_copy(al,x.value())
```

<a id="sym-1726532"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 128 · function

```
boost::poly_collection::detail::value_holder::value_holder(Allocator & al,value_holder && x)
```

AST · строки 128–131

```
130 Вызывает std::allocator_traits<Allocator>::construct( al,data(),std::move(x.value()))
```

<a id="sym-1726533"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 138 · function

```
boost::poly_collection::detail::value_holder::value_holder(const U & x)
```

Передаёт управление copy с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
140 Вызывает copy(x)
```

<a id="sym-1726534"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 141 · function

```
boost::poly_collection::detail::value_holder::value_holder(U && x)
```

AST · строки 141–143

```
143 Операция — ::new ((void*)data()) T(std::move(x))
```

<a id="sym-1726535"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 145 · function

```
boost::poly_collection::detail::value_holder::value_holder(value_holder_emplacing_ctor_t,Args &&...args)
```

AST · строки 145–146

```
146 Операция — ::new ((void*)data()) T(std::forward<Args>(args)...)
```

<a id="sym-1726536"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 147 · function

```
boost::poly_collection::detail::value_holder::value_holder(const value_holder & x)
```

AST · строки 147–149

```
149 Вызывает copy(x.value())
```

<a id="sym-1726537"></a>

## boost::poly_collection::detail::value_holder::value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 150 · function

```
boost::poly_collection::detail::value_holder::value_holder(value_holder && x)
```

AST · строки 150–152

```
152 Операция — ::new ((void*)data()) T(std::move(x.value()))
```

<a id="sym-1726538"></a>

## boost::poly_collection::detail::value_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 154 · prototype

```
value_holder & boost::poly_collection::detail::value_holder::operator =(const value_holder & x)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1726539"></a>

## boost::poly_collection::detail::value_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 155 · function

```
value_holder & boost::poly_collection::detail::value_holder::operator =(value_holder && x)
```

Границы Ctags · строки 155–161

```
159 Вызывает move_assign(std::move(x.value()))
160 Возвращает *this
```

<a id="sym-1726540"></a>

## boost::poly_collection::detail::value_holder::~value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 163 · function

```
boost::poly_collection::detail::value_holder::~value_holder()
```

AST · строки 163–163

```
163 Вызывает value().~T()
```

<a id="sym-1726541"></a>

## boost::poly_collection::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 165 · function

```
bool boost::poly_collection::detail::operator ==(const value_holder & x,const value_holder & y)
```

AST · строки 165–169

```
168 Возвращает x.equal(y.value())
```

<a id="sym-1726542"></a>

## boost::poly_collection::detail::value_holder::allocator_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 173 · function

```
void boost::poly_collection::detail::value_holder::allocator_copy(Allocator & al,const Q & x)
```

Передаёт управление allocator_copy с аргументами al,x,is_copy_constructible{}. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает allocator_copy(al,x,is_copy_constructible{})
```

<a id="sym-1726543"></a>

## boost::poly_collection::detail::value_holder::allocator_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 179 · function

```
void boost::poly_collection::detail::value_holder::allocator_copy(Allocator & al,const Q & x,std::true_type)
```

AST · строки 179–182

```
181 Вызывает std::allocator_traits<Allocator>::construct(al,data(),x)
```

<a id="sym-1726544"></a>

## boost::poly_collection::detail::value_holder::allocator_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 185 · function

```
void boost::poly_collection::detail::value_holder::allocator_copy(Allocator &,const Q &,std::false_type)
```

AST · строки 185–188

```
187 Выбрасывает исключение — throw not_copy_constructible{typeid(U)};
```

<a id="sym-1726545"></a>

## boost::poly_collection::detail::value_holder::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 191 · function

```
void boost::poly_collection::detail::value_holder::copy(const Q & x)
```

Передаёт управление copy с аргументами x,is_copy_constructible{}. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает copy(x,is_copy_constructible{})
```

<a id="sym-1726546"></a>

## boost::poly_collection::detail::value_holder::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 194 · function

```
void boost::poly_collection::detail::value_holder::copy(const Q & x,std::true_type)
```

AST · строки 194–197

```
196 Операция — ::new (data()) T(x)
```

<a id="sym-1726547"></a>

## boost::poly_collection::detail::value_holder::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 200 · function

```
void boost::poly_collection::detail::value_holder::copy(const Q &,std::false_type)
```

AST · строки 200–203

```
202 Выбрасывает исключение — throw not_copy_constructible{typeid(U)};
```

<a id="sym-1726548"></a>

## boost::poly_collection::detail::value_holder::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 205 · function

```
void boost::poly_collection::detail::value_holder::move_assign(T && x)
```

AST · строки 205–205

```
205 Вызывает move_assign(std::move(x),is_move_assignable{})
```

<a id="sym-1726549"></a>

## boost::poly_collection::detail::value_holder::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 207 · function

```
void boost::poly_collection::detail::value_holder::move_assign(T && x,std::true_type)
```

AST · строки 207–210

```
209 Записывает в value() значение std::move(x)
```

<a id="sym-1726550"></a>

## boost::poly_collection::detail::value_holder::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 212 · function

```
void boost::poly_collection::detail::value_holder::move_assign(T && x,std::false_type)
```

AST · строки 212–223

```
216 Операция — static_assert(is_nothrow_move_constructible::value, "type should be move assignable or nothrow move constructible");
219 Если (data()!=std::addressof(x))
220   Вызывает value().~T()
221   Операция — ::new (data()) T(std::move(x))
```

<a id="sym-1726551"></a>

## boost::poly_collection::detail::value_holder::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 225 · function

```
bool boost::poly_collection::detail::value_holder::equal(const T & x) const
```

Возвращает результат equal с аргументами x,is_equality_comparable{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает equal(x,is_equality_comparable{})
```

<a id="sym-1726552"></a>

## boost::poly_collection::detail::value_holder::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 227 · function

```
bool boost::poly_collection::detail::value_holder::equal(const T & x,std::true_type) const
```

AST · строки 227–230

```
229 Возвращает value()==x
```

<a id="sym-1726553"></a>

## boost::poly_collection::detail::value_holder::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/value_holder.hpp, строка 232 · function

```
bool boost::poly_collection::detail::value_holder::equal(const T &,std::false_type) const
```

AST · строки 232–235

```
234 Выбрасывает исключение — throw not_equality_comparable{typeid(T)};
```

<a id="sym-1726554"></a>

## boost_poly_collection_invoke_visit_variant2::invoke_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 50 · function

```
decltype(visit (std::forward<F> (f),x)) boost_poly_collection_invoke_visit_variant2::invoke_visit(F && f,const boost::variant2::variant<Ts...> & x)
```

AST · строки 50–54

```
53 Возвращает visit(std::forward<F>(f),x)
```

<a id="sym-1726555"></a>

## boost::poly_collection::detail::invoke_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 104 · function

```
decltype(boost::poly_collection::visit (std::forward<F> (f),x)) boost::poly_collection::detail::invoke_visit(F && f,const fixed_variant_impl::fixed_variant<Ts...> & x)
```

AST · строки 104–108

```
107 Возвращает boost::poly_collection::visit(std::forward<F>(f),x)
```

<a id="sym-1726556"></a>

## boost::poly_collection::detail::invoke_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 114 · function

```
decltype(std::visit (std::forward<F> (f),x)) boost::poly_collection::detail::invoke_visit(F && f,const std::variant<Ts...> & x)
```

AST · строки 114–118

```
117 Возвращает std::visit(std::forward<F>(f),x)
```

<a id="sym-1726557"></a>

## boost::poly_collection::detail::variant_model::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 146 · function

```
type_index boost::poly_collection::detail::variant_model::index()
```

AST · строки 146–149

```
148 Возвращает mp11::mp_find<acceptable_type_list,T>::value
```

<a id="sym-1726558"></a>

## boost::poly_collection::detail::variant_model::subindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 152 · function

```
type_index boost::poly_collection::detail::variant_model::subindex(const T &)
```

AST · строки 152–152

```
152 Возвращает index<T>()
```

<a id="sym-1726559"></a>

## boost::poly_collection::detail::variant_model::subindex_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 159 · function

```
std::size_t boost::poly_collection::detail::variant_model::subindex_lambda::operator ()(I) const
```

AST · строки 159–163

```
161 Возвращает mp11::mp_find< acceptable_type_list,mp11::mp_at<mp11::mp_list<Qs...>,I>>::value
```

<a id="sym-1726560"></a>

## boost::poly_collection::detail::variant_model::subindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 170 · function

```
type_index boost::poly_collection::detail::variant_model::subindex(const V<Qs...> & x)
```

AST · строки 170–177

```
172 Объявляет — static constexpr auto not_found=mp11::mp_size<acceptable_type_list>::value;
173 Объявляет — auto i=x.index();
174 Если (i>=sizeof...(Qs))
174   Возвращает not_found
175 Иначе
175   Возвращает mp11::mp_with_index<sizeof...(Qs)>( i,subindex_lambda<Qs...>{})
```

<a id="sym-1726561"></a>

## boost::poly_collection::detail::variant_model::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 180 · function

```
void * boost::poly_collection::detail::variant_model::subaddress(T & x)
```

Возвращает результат boost::addressof с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает boost::addressof(x)
```

<a id="sym-1726562"></a>

## boost::poly_collection::detail::variant_model::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 183 · function

```
const void * boost::poly_collection::detail::variant_model::subaddress(const T & x)
```

Возвращает результат boost::addressof с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает boost::addressof(x)
```

<a id="sym-1726563"></a>

## boost::poly_collection::detail::variant_model::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 186 · function

```
void * boost::poly_collection::detail::variant_model::subaddress(T & x)
```

AST · строки 186–189

```
188 Возвращает const_cast<void*>(subaddress(const_cast<const T&>(x)))
```

<a id="sym-1726564"></a>

## boost::poly_collection::detail::variant_model::subaddress_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 195 · function

```
const void * boost::poly_collection::detail::variant_model::subaddress_visitor::operator ()(const T & x) const
```

AST · строки 195–198

```
197 Возвращает static_cast<const void*>(boost::addressof(x))
```

<a id="sym-1726565"></a>

## boost::poly_collection::detail::variant_model::subaddress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 203 · function

```
const void * boost::poly_collection::detail::variant_model::subaddress(const T & x)
```

Возвращает результат invoke_visit с аргументами subaddress_visitor{},x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает invoke_visit(subaddress_visitor{},x)
```

<a id="sym-1726566"></a>

## boost::poly_collection::detail::variant_model::subtype_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 209 · function

```
const std::type_info & boost::poly_collection::detail::variant_model::subtype_info(const T & x)
```

Возвращает результат typeid с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 209–212

```
211 Возвращает typeid(x)
```

<a id="sym-1726567"></a>

## boost::poly_collection::detail::variant_model::subtype_info_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 218 · function

```
const std::type_info & boost::poly_collection::detail::variant_model::subtype_info_visitor::operator ()(const T &) const
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 218–218

```
218 Возвращает typeid(T)
```

<a id="sym-1726568"></a>

## boost::poly_collection::detail::variant_model::subtype_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 223 · function

```
const std::type_info & boost::poly_collection::detail::variant_model::subtype_info(const T & x)
```

Возвращает результат invoke_visit с аргументами subtype_info_visitor{},x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 223–226

```
225 Возвращает invoke_visit(subtype_info_visitor{},x)
```

<a id="sym-1726569"></a>

## boost::poly_collection::detail::variant_model::nonconst_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 242 · function

```
base_iterator boost::poly_collection::detail::variant_model::nonconst_iterator(const_base_iterator it)
```

AST · строки 242–246

```
244 Возвращает base_iterator{ const_cast<value_type*>(static_cast<const value_type*>(it)),it.stride()}
```

<a id="sym-1726570"></a>

## boost::poly_collection::detail::variant_model::nonconst_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 249 · function

```
iterator<T> boost::poly_collection::detail::variant_model::nonconst_iterator(const_iterator<T> it)
```

AST · строки 249–252

```
251 Возвращает {const_cast<T*>(static_cast<const T*>(it))}
```

<a id="sym-1726571"></a>

## boost::poly_collection::detail::variant_model::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/detail/variant_model.hpp, строка 263 · function

```
const value_type * boost::poly_collection::detail::variant_model::value_ptr(const T * p)
```

AST · строки 263–266

```
265 Возвращает reinterpret_cast<const final_type<T>*>(p)
```

<a id="sym-1726572"></a>

## boost::poly_collection::unregistered_type::unregistered_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/exception.hpp, строка 25 · function

```
boost::poly_collection::unregistered_type::unregistered_type(const std::type_info & info)
```

AST файла · строки 25–28

```
25 Инициализирует — : std::logic_error{"type not registered"}, pinfo{&info}
28 Пустое тело функции.
```

<a id="sym-1726573"></a>

## boost::poly_collection::not_copy_constructible::not_copy_constructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/exception.hpp, строка 35 · function

```
boost::poly_collection::not_copy_constructible::not_copy_constructible(const std::type_info & info)
```

AST файла · строки 35–38

```
35 Инициализирует — : std::logic_error{"type is not copy constructible"}, pinfo{&info}
38 Пустое тело функции.
```

<a id="sym-1726574"></a>

## boost::poly_collection::not_equality_comparable::not_equality_comparable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/exception.hpp, строка 45 · function

```
boost::poly_collection::not_equality_comparable::not_equality_comparable(const std::type_info & info)
```

AST файла · строки 45–48

```
45 Инициализирует — : std::logic_error{"type does not support equality comparison"}, pinfo{&info}
48 Пустое тело функции.
```

<a id="sym-1726575"></a>

## boost::poly_collection::function_collection::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 33 · function

```
base_type & boost::poly_collection::function_collection::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 33–33

```
33 Возвращает *this
```

<a id="sym-1726576"></a>

## boost::poly_collection::function_collection::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 34 · function

```
const base_type & boost::poly_collection::function_collection::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 34–34

```
34 Возвращает *this
```

<a id="sym-1726577"></a>

## boost::poly_collection::function_collection::function_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 39 · prototype

```
boost::poly_collection::function_collection::function_collection()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726578"></a>

## boost::poly_collection::function_collection::function_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 40 · prototype

```
boost::poly_collection::function_collection::function_collection(const function_collection & x)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726579"></a>

## boost::poly_collection::function_collection::function_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 41 · prototype

```
boost::poly_collection::function_collection::function_collection(function_collection && x)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726580"></a>

## boost::poly_collection::function_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 42 · prototype

```
function_collection & boost::poly_collection::function_collection::operator =(const function_collection & x)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726581"></a>

## boost::poly_collection::function_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 43 · prototype

```
function_collection & boost::poly_collection::function_collection::operator =(function_collection && x)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726582"></a>

## boost::poly_collection::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 51 · function

```
bool boost::poly_collection::operator ==(const function_collection<Signature,Allocator> & x,const function_collection<Signature,Allocator> & y)
```

AST · строки 51–56

```
55 Возвращает x.base()==y.base()
```

<a id="sym-1726583"></a>

## boost::poly_collection::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 59 · function

```
bool boost::poly_collection::operator !=(const function_collection<Signature,Allocator> & x,const function_collection<Signature,Allocator> & y)
```

AST · строки 59–64

```
63 Возвращает !(x==y)
```

<a id="sym-1726584"></a>

## boost::poly_collection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection.hpp, строка 67 · function

```
void boost::poly_collection::swap(function_collection<Signature,Allocator> & x,function_collection<Signature,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 67–72

```
71 Вызывает x.swap(y)
```

<a id="sym-1726585"></a>

## boost::poly_collection::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection_fwd.hpp, строка 37 · prototype

```
bool boost::poly_collection::operator ==(const function_collection<Signature,Allocator> & x,const function_collection<Signature,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726582)

<a id="sym-1726586"></a>

## boost::poly_collection::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection_fwd.hpp, строка 42 · prototype

```
bool boost::poly_collection::operator !=(const function_collection<Signature,Allocator> & x,const function_collection<Signature,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726583)

<a id="sym-1726587"></a>

## boost::poly_collection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/function_collection_fwd.hpp, строка 47 · prototype

```
void boost::poly_collection::swap(function_collection<Signature,Allocator> & x,function_collection<Signature,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726584)

<a id="sym-1726588"></a>

## boost::poly_collection::variant_collection::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 34 · function

```
base_type & boost::poly_collection::variant_collection::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 34–34

```
34 Возвращает *this
```

<a id="sym-1726589"></a>

## boost::poly_collection::variant_collection::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 35 · function

```
const base_type & boost::poly_collection::variant_collection::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 35–35

```
35 Возвращает *this
```

<a id="sym-1726590"></a>

## boost::poly_collection::variant_collection::variant_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 40 · prototype

```
boost::poly_collection::variant_collection::variant_collection()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726591"></a>

## boost::poly_collection::variant_collection::variant_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 41 · prototype

```
boost::poly_collection::variant_collection::variant_collection(const variant_collection & x)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726592"></a>

## boost::poly_collection::variant_collection::variant_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 42 · prototype

```
boost::poly_collection::variant_collection::variant_collection(variant_collection && x)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1726593"></a>

## boost::poly_collection::variant_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 43 · prototype

```
variant_collection & boost::poly_collection::variant_collection::operator =(const variant_collection & x)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726594"></a>

## boost::poly_collection::variant_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 44 · prototype

```
variant_collection & boost::poly_collection::variant_collection::operator =(variant_collection && x)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1726595"></a>

## boost::poly_collection::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 52 · function

```
bool boost::poly_collection::operator ==(const variant_collection<TypeList,Allocator> & x,const variant_collection<TypeList,Allocator> & y)
```

AST · строки 52–57

```
56 Возвращает x.base()==y.base()
```

<a id="sym-1726596"></a>

## boost::poly_collection::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 60 · function

```
bool boost::poly_collection::operator !=(const variant_collection<TypeList,Allocator> & x,const variant_collection<TypeList,Allocator> & y)
```

AST · строки 60–65

```
64 Возвращает !(x==y)
```

<a id="sym-1726597"></a>

## boost::poly_collection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection.hpp, строка 70 · function

```
void boost::poly_collection::swap(variant_collection<TypeList,Allocator> & x,variant_collection<TypeList,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 70–75

```
74 Вызывает x.swap(y)
```

<a id="sym-1726598"></a>

## boost::poly_collection::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection_fwd.hpp, строка 41 · prototype

```
bool boost::poly_collection::operator ==(const variant_collection<TypeList,Allocator> & x,const variant_collection<TypeList,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726595)

<a id="sym-1726599"></a>

## boost::poly_collection::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection_fwd.hpp, строка 46 · prototype

```
bool boost::poly_collection::operator !=(const variant_collection<TypeList,Allocator> & x,const variant_collection<TypeList,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726596)

<a id="sym-1726600"></a>

## boost::poly_collection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/poly_collection/variant_collection_fwd.hpp, строка 51 · prototype

```
void boost::poly_collection::swap(variant_collection<TypeList,Allocator> & x,variant_collection<TypeList,Allocator> & y)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726597)

<a id="sym-1726601"></a>

## boost::polygon::boolean_op::BooleanOp::BooleanOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 29 · function

```
boost::polygon::boolean_op::BooleanOp::BooleanOp()
```

AST · строки 29–29

```
29 Инициализирует — : scanData_(), nextItr_(), nullT_()
29 Записывает в nextItr_ значение scanData_.end()
29 Записывает в nullT_ значение 0
```

<a id="sym-1726602"></a>

## boost::polygon::boolean_op::BooleanOp::BooleanOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 30 · function

```
boost::polygon::boolean_op::BooleanOp::BooleanOp(T nullT)
```

AST · строки 30–30

```
30 Инициализирует — : scanData_(), nextItr_(), nullT_(nullT)
30 Записывает в nextItr_ значение scanData_.end()
```

<a id="sym-1726603"></a>

## boost::polygon::boolean_op::BooleanOp::BooleanOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 31 · function

```
boost::polygon::boolean_op::BooleanOp::BooleanOp(const BooleanOp & that)
```

AST · строки 31–32

```
31 Инициализирует — : scanData_(that.scanData_), nextItr_(), nullT_(that.nullT_)
32 Записывает в nextItr_ значение scanData_.begin()
```

<a id="sym-1726604"></a>

## boost::polygon::boolean_op::BooleanOp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 33 · prototype

```
BooleanOp & boost::polygon::boolean_op::BooleanOp::operator =(const BooleanOp & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726605"></a>

## boost::polygon::boolean_op::BooleanOp::advanceScan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 36 · function

```
void boost::polygon::boolean_op::BooleanOp::advanceScan()
```

AST · строки 36–36

```
36 Записывает в nextItr_ значение scanData_.begin()
```

<a id="sym-1726606"></a>

## boost::polygon::boolean_op::BooleanOp::processInterval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 41 · prototype

```
void boost::polygon::boolean_op::BooleanOp::processInterval(cT & outputContainer,interval_data<Unit> ivl,T deltaCount)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726646)

Комментарий исходника

```
proceses the given interval and T data
appends output edges to cT
```

<a id="sym-1726607"></a>

## boost::polygon::boolean_op::BooleanOp::lookup_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 44 · function

```
ScanData::iterator boost::polygon::boolean_op::BooleanOp::lookup_(Unit pos)
```

AST · строки 44–49

```
45 Если (nextItr_ != scanData_.end() && nextItr_->first >= pos)
46   Возвращает nextItr_
48 Возвращает nextItr_ = scanData_.lower_bound(pos)
```

<a id="sym-1726608"></a>

## boost::polygon::boolean_op::BooleanOp::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 50 · function

```
ScanData::iterator boost::polygon::boolean_op::BooleanOp::insert_(Unit pos,T count)
```

AST · строки 50–52

```
51 Возвращает nextItr_ = scanData_.insert(nextItr_, ElementType(pos, count))
```

<a id="sym-1726609"></a>

## boost::polygon::boolean_op::BooleanOp::evaluateInterval_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 54 · prototype

```
void boost::polygon::boolean_op::BooleanOp::evaluateInterval_(cT & outputContainer,interval_data<Unit> ivl,T beforeCount,T afterCount)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726647)

<a id="sym-1726610"></a>

## boost::polygon::boolean_op::BinaryAnd::BinaryAnd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 59 · function

```
boost::polygon::boolean_op::BinaryAnd::BinaryAnd()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1726611"></a>

## boost::polygon::boolean_op::BinaryAnd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 60 · function

```
bool boost::polygon::boolean_op::BinaryAnd::operator ()(int a,int b)
```

AST · строки 60–60

```
60 Возвращает (a > 0) & (b > 0)
```

<a id="sym-1726612"></a>

## boost::polygon::boolean_op::BinaryOr::BinaryOr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 64 · function

```
boost::polygon::boolean_op::BinaryOr::BinaryOr()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1726613"></a>

## boost::polygon::boolean_op::BinaryOr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 65 · function

```
bool boost::polygon::boolean_op::BinaryOr::operator ()(int a,int b)
```

AST · строки 65–65

```
65 Возвращает (a > 0) | (b > 0)
```

<a id="sym-1726614"></a>

## boost::polygon::boolean_op::BinaryNot::BinaryNot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 69 · function

```
boost::polygon::boolean_op::BinaryNot::BinaryNot()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1726615"></a>

## boost::polygon::boolean_op::BinaryNot::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 70 · function

```
bool boost::polygon::boolean_op::BinaryNot::operator ()(int a,int b)
```

AST · строки 70–70

```
70 Возвращает (a > 0) & !(b > 0)
```

<a id="sym-1726616"></a>

## boost::polygon::boolean_op::BinaryXor::BinaryXor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 74 · function

```
boost::polygon::boolean_op::BinaryXor::BinaryXor()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1726617"></a>

## boost::polygon::boolean_op::BinaryXor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 75 · function

```
bool boost::polygon::boolean_op::BinaryXor::operator ()(int a,int b)
```

AST · строки 75–75

```
75 Возвращает (a > 0) ^ (b > 0)
```

<a id="sym-1726618"></a>

## boost::polygon::boolean_op::BinaryCount::BinaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 88 · function

```
boost::polygon::boolean_op::BinaryCount::BinaryCount()
```

Границы Ctags · строки 88–92

```
92 Записывает в counts_[0] значение counts_[1] = 0
```

<a id="sym-1726619"></a>

## boost::polygon::boolean_op::BinaryCount::BinaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 94 · function

```
boost::polygon::boolean_op::BinaryCount::BinaryCount(int countL,int countR)
```

AST · строки 94–98

```
96 Инициализирует — : counts_()
98 Операция — counts_[0] = countL, counts_[1] = countR
```

<a id="sym-1726620"></a>

## boost::polygon::boolean_op::BinaryCount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 99 · function

```
BinaryCount & boost::polygon::boolean_op::BinaryCount::operator =(int count)
```

Границы Ctags · строки 99–99

```
99 Операция — counts_[0] = count, counts_[1] = count
99 Возвращает *this
```

<a id="sym-1726621"></a>

## boost::polygon::boolean_op::BinaryCount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 100 · prototype

```
BinaryCount & boost::polygon::boolean_op::BinaryCount::operator =(const BinaryCount & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726622"></a>

## boost::polygon::boolean_op::BinaryCount::BinaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 101 · function

```
boost::polygon::boolean_op::BinaryCount::BinaryCount(const BinaryCount & that)
```

AST · строки 101–105

```
103 Инициализирует — : counts_()
105 Записывает в *this значение that
```

<a id="sym-1726623"></a>

## boost::polygon::boolean_op::BinaryCount::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 106 · prototype

```
bool boost::polygon::boolean_op::BinaryCount::operator ==(const BinaryCount & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1726624"></a>

## boost::polygon::boolean_op::BinaryCount::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 107 · function

```
bool boost::polygon::boolean_op::BinaryCount::operator !=(const BinaryCount & that) const
```

AST · строки 107–107

```
107 Возвращает !((*this) == that)
```

<a id="sym-1726625"></a>

## boost::polygon::boolean_op::BinaryCount::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 108 · prototype

```
BinaryCount & boost::polygon::boolean_op::BinaryCount::operator +=(const BinaryCount & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726626"></a>

## boost::polygon::boolean_op::BinaryCount::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 109 · prototype

```
BinaryCount & boost::polygon::boolean_op::BinaryCount::operator -=(const BinaryCount & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726627"></a>

## boost::polygon::boolean_op::BinaryCount::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 110 · prototype

```
BinaryCount boost::polygon::boolean_op::BinaryCount::operator +(const BinaryCount & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1726628"></a>

## boost::polygon::boolean_op::BinaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 111 · prototype

```
BinaryCount boost::polygon::boolean_op::BinaryCount::operator -(const BinaryCount & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1726629"></a>

## boost::polygon::boolean_op::BinaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 112 · prototype

```
BinaryCount boost::polygon::boolean_op::BinaryCount::operator -() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1726630"></a>

## boost::polygon::boolean_op::BinaryCount::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 113 · function

```
int & boost::polygon::boolean_op::BinaryCount::operator [](bool index)
```

Возвращает результат индексирования counts_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts_.

Границы Ctags · строки 113–113

```
113 Возвращает counts_[index]
```

<a id="sym-1726631"></a>

## boost::polygon::boolean_op::BinaryCount::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 116 · function

```
boost::polygon::boolean_op::BinaryCount::operator int() const
```

Границы Ctags · строки 116–116

```
116 Возвращает T()(counts_[0], counts_[1])
```

<a id="sym-1726632"></a>

## boost::polygon::boolean_op::UnaryCount::UnaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 123 · function

```
boost::polygon::boolean_op::UnaryCount::UnaryCount()
```

AST · строки 123–123

```
123 Инициализирует — : count_(0)
123 Пустое тело функции.
```

<a id="sym-1726633"></a>

## boost::polygon::boolean_op::UnaryCount::UnaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 125 · function

```
boost::polygon::boolean_op::UnaryCount::UnaryCount(int count)
```

AST · строки 125–125

```
125 Инициализирует — : count_(count)
125 Пустое тело функции.
```

<a id="sym-1726634"></a>

## boost::polygon::boolean_op::UnaryCount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 126 · function

```
UnaryCount & boost::polygon::boolean_op::UnaryCount::operator =(int count)
```

Границы Ctags · строки 126–126

```
126 Записывает в count_ значение count
126 Возвращает *this
```

<a id="sym-1726635"></a>

## boost::polygon::boolean_op::UnaryCount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 127 · function

```
UnaryCount & boost::polygon::boolean_op::UnaryCount::operator =(const UnaryCount & that)
```

Границы Ctags · строки 127–127

```
127 Записывает в count_ значение that.count_
127 Возвращает *this
```

<a id="sym-1726636"></a>

## boost::polygon::boolean_op::UnaryCount::UnaryCount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 128 · function

```
boost::polygon::boolean_op::UnaryCount::UnaryCount(const UnaryCount & that)
```

AST · строки 128–128

```
128 Инициализирует — : count_(that.count_)
128 Пустое тело функции.
```

<a id="sym-1726637"></a>

## boost::polygon::boolean_op::UnaryCount::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 129 · function

```
bool boost::polygon::boolean_op::UnaryCount::operator ==(const UnaryCount & that) const
```

Результат определяет оператор == для левого операнда count_ и правого операнда that.count_.

AST · строки 129–129

```
129 Возвращает count_ == that.count_
```

<a id="sym-1726638"></a>

## boost::polygon::boolean_op::UnaryCount::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 130 · function

```
bool boost::polygon::boolean_op::UnaryCount::operator !=(const UnaryCount & that) const
```

AST · строки 130–130

```
130 Возвращает !((*this) == that)
```

<a id="sym-1726639"></a>

## boost::polygon::boolean_op::UnaryCount::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 131 · function

```
UnaryCount & boost::polygon::boolean_op::UnaryCount::operator +=(const UnaryCount & that)
```

Границы Ctags · строки 131–131

```
131 Обновляет count_ операцией += с that.count_
131 Возвращает *this
```

<a id="sym-1726640"></a>

## boost::polygon::boolean_op::UnaryCount::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 132 · function

```
UnaryCount & boost::polygon::boolean_op::UnaryCount::operator -=(const UnaryCount & that)
```

Границы Ctags · строки 132–132

```
132 Обновляет count_ операцией -= с that.count_
132 Возвращает *this
```

<a id="sym-1726641"></a>

## boost::polygon::boolean_op::UnaryCount::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 133 · function

```
UnaryCount boost::polygon::boolean_op::UnaryCount::operator +(const UnaryCount & that) const
```

AST · строки 133–133

```
133 Объявляет — UnaryCount tmp(*this);
133 Обновляет tmp операцией += с that
133 Возвращает tmp
```

<a id="sym-1726642"></a>

## boost::polygon::boolean_op::UnaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 134 · function

```
UnaryCount boost::polygon::boolean_op::UnaryCount::operator -(const UnaryCount & that) const
```

AST · строки 134–134

```
134 Объявляет — UnaryCount tmp(*this);
134 Обновляет tmp операцией -= с that
134 Возвращает tmp
```

<a id="sym-1726643"></a>

## boost::polygon::boolean_op::UnaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 135 · function

```
UnaryCount boost::polygon::boolean_op::UnaryCount::operator -() const
```

AST · строки 135–135

```
135 Объявляет — UnaryCount tmp;
135 Возвращает tmp - *this
```

<a id="sym-1726644"></a>

## boost::polygon::boolean_op::UnaryCount::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 138 · function

```
boost::polygon::boolean_op::UnaryCount::operator int() const
```

Границы Ctags · строки 138–138

```
138 Возвращает count_ % 2
```

<a id="sym-1726645"></a>

## boost::polygon::boolean_op::BooleanOp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 144 · function

```
BooleanOp<T,Unit> & boost::polygon::boolean_op::BooleanOp::operator =(const BooleanOp & that)
```

Границы Ctags · строки 144–149

```
145 Записывает в scanData_ значение that.scanData_
146 Записывает в nextItr_ значение scanData_.begin()
147 Записывает в nullT_ значение that.nullT_
148 Возвращает *this
```

<a id="sym-1726646"></a>

## boost::polygon::boolean_op::BooleanOp::processInterval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 154 · function

```
void boost::polygon::boolean_op::BooleanOp::processInterval(cT & outputContainer,interval_data<Unit> ivl,T deltaCount)
```

AST · строки 154–213

```
155 Объявляет — typename ScanData::iterator lowItr = lookup_(ivl.low());
156 Объявляет — typename ScanData::iterator highItr = lookup_(ivl.high());
158 Если (lowItr == scanData_.end())
159   Записывает в lowItr значение insert_(ivl.low(), deltaCount)
160   Записывает в highItr значение insert_(ivl.high(), nullT_)
161   Вызывает evaluateInterval_(outputContainer, ivl, nullT_, deltaCount)
162   Завершает вызов без значения
165 Если (highItr == scanData_.end() || (*highItr).first > ivl.high())
166   Объявляет — T value = nullT_;
167   Если (highItr != scanData_.begin())
168     Операция — --highItr
169     Записывает в value значение highItr->second
171   Записывает в nextItr_ значение highItr
172   Записывает в highItr значение insert_(ivl.high(), value)
175 Если (lowItr->first > ivl.low())
176   Если (lowItr != scanData_.begin())
177     Операция — --lowItr
178     Записывает в nextItr_ значение lowItr
179     Записывает в lowItr значение insert_(ivl.low(), lowItr->second)
180   Иначе
181     Записывает в nextItr_ значение lowItr
182     Записывает в lowItr значение insert_(ivl.low(), nullT_)
186 Цикл — for(typename ScanData::iterator itr = lowItr; itr != highItr; )
187   Объявляет — T beforeCount = itr->second;
188   Объявляет — T afterCount = itr->second += deltaCount;
189   Объявляет — Unit low = itr->first;
190   Операция — ++itr
191   Объявляет — Unit high = itr->first;
192   Вызывает evaluateInterval_(outputContainer, interval_data<Unit>(low, high), beforeCount, afterCount)
195 Если (lowItr != scanData_.begin())
196   Объявляет — typename ScanData::iterator belowLowItr = lowItr;
197   Операция — --belowLowItr
198   Если (belowLowItr->second == lowItr->second)
199     Вызывает scanData_.erase(lowItr)
203 Если (highItr != scanData_.begin())
204   Объявляет — typename ScanData::iterator beforeHighItr = highItr;
205   Операция — --beforeHighItr
206   Если (beforeHighItr->second == highItr->second)
207     Вызывает scanData_.erase(highItr)
208     Записывает в highItr значение beforeHighItr
209     Операция — ++highItr
212 Записывает в nextItr_ значение highItr
```

<a id="sym-1726647"></a>

## boost::polygon::boolean_op::BooleanOp::evaluateInterval_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 217 · function

```
void boost::polygon::boolean_op::BooleanOp::evaluateInterval_(cT & outputContainer,interval_data<Unit> ivl,T beforeCount,T afterCount)
```

AST · строки 217–225

```
219 Объявляет — bool before = (int)beforeCount > 0;
220 Объявляет — bool after = (int)afterCount > 0;
221 Объявляет — int value = (!before & after) - (before & !after);
222 Если (value)
223   Вызывает outputContainer.insert(outputContainer.end(), std::pair<interval_data<Unit>, int>(ivl, value))
```

<a id="sym-1726648"></a>

## boost::polygon::boolean_op::BinaryCount::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 228 · function

```
BinaryCount<T> & boost::polygon::boolean_op::BinaryCount::operator =(const BinaryCount<T> & that)
```

Границы Ctags · строки 228–232

```
229 Записывает в counts_[0] значение that.counts_[0]
230 Записывает в counts_[1] значение that.counts_[1]
231 Возвращает *this
```

<a id="sym-1726649"></a>

## boost::polygon::boolean_op::BinaryCount::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 234 · function

```
bool boost::polygon::boolean_op::BinaryCount::operator ==(const BinaryCount<T> & that) const
```

AST · строки 234–237

```
235 Возвращает counts_[0] == that.counts_[0] && counts_[1] == that.counts_[1]
```

<a id="sym-1726650"></a>

## boost::polygon::boolean_op::BinaryCount::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 239 · function

```
BinaryCount<T> & boost::polygon::boolean_op::BinaryCount::operator +=(const BinaryCount<T> & that)
```

Границы Ctags · строки 239–243

```
240 Обновляет counts_[0] операцией += с that.counts_[0]
241 Обновляет counts_[1] операцией += с that.counts_[1]
242 Возвращает *this
```

<a id="sym-1726651"></a>

## boost::polygon::boolean_op::BinaryCount::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 245 · function

```
BinaryCount<T> & boost::polygon::boolean_op::BinaryCount::operator -=(const BinaryCount<T> & that)
```

Границы Ctags · строки 245–249

```
246 Обновляет counts_[0] операцией += с that.counts_[0]
247 Обновляет counts_[1] операцией += с that.counts_[1]
248 Возвращает *this
```

<a id="sym-1726652"></a>

## boost::polygon::boolean_op::BinaryCount::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 251 · function

```
BinaryCount<T> boost::polygon::boolean_op::BinaryCount::operator +(const BinaryCount<T> & that) const
```

AST · строки 251–255

```
252 Объявляет — BinaryCount retVal(*this);
253 Обновляет retVal операцией += с that
254 Возвращает retVal
```

<a id="sym-1726653"></a>

## boost::polygon::boolean_op::BinaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 257 · function

```
BinaryCount<T> boost::polygon::boolean_op::BinaryCount::operator -(const BinaryCount<T> & that) const
```

AST · строки 257–261

```
258 Объявляет — BinaryCount retVal(*this);
259 Обновляет retVal операцией -= с that
260 Возвращает retVal
```

<a id="sym-1726654"></a>

## boost::polygon::boolean_op::BinaryCount::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 263 · function

```
BinaryCount<T> boost::polygon::boolean_op::BinaryCount::operator -() const
```

AST · строки 263–265

```
264 Возвращает BinaryCount<T>() - *this
```

<a id="sym-1726655"></a>

## boost::polygon::boolean_op::applyBooleanBinaryOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 269 · function

```
void boost::polygon::boolean_op::applyBooleanBinaryOp(std::vector<std::pair<Unit,std::pair<Unit,int>>> & output,iterator_type_1 itr1,iterator_type_1 itr1_end,iterator_type_2 itr2,iterator_type_2 itr2_end,T defaultCount)
```

AST · строки 269–367

```
275 Объявляет — BooleanOp<T, Unit> boolean(defaultCount);
278 Объявляет — std::vector<std::pair<interval_data<Unit>, int> > container;
282 Объявляет — Unit UnitMax = (std::numeric_limits<Unit>::max)();
283 Объявляет — Unit prevCoord = UnitMax;
284 Объявляет — Unit prevPosition = UnitMax;
285 Объявляет — T count(defaultCount);
287 Если (itr1 != itr1_end)
288   Записывает в prevCoord значение (*itr1).first
289   Записывает в prevPosition значение (*itr1).second.first
290   Обновляет count[0] операцией += с (*itr1).second.second
292 Если (itr2 != itr2_end)
293   Если ((*itr2).first < prevCoord || ((*itr2).first == prevCoord && (*itr2).second.first < prevPosition))
295     Записывает в prevCoord значение (*itr2).first
296     Записывает в prevPosition значение (*itr2).second.first
297     Записывает в count значение defaultCount
298     Обновляет count[1] операцией += с (*itr2).second.second
299     Операция — ++itr2
300   Иначе
300     Если ((*itr2).first == prevCoord && (*itr2).second.first == prevPosition)
301       Обновляет count[1] операцией += с (*itr2).second.second
302       Операция — ++itr2
303       Если (itr1 != itr1_end)
303         Операция — ++itr1
304     Иначе
305       Если (itr1 != itr1_end)
305         Операция — ++itr1
307 Иначе
308   Если (itr1 != itr1_end)
308     Операция — ++itr1
311 Цикл с условием — while(itr1 != itr1_end || itr2 != itr2_end)
312   Объявляет — Unit curCoord = UnitMax;
313   Объявляет — Unit curPosition = UnitMax;
314   Объявляет — T curCount(defaultCount);
315   Если (itr1 != itr1_end)
316     Записывает в curCoord значение (*itr1).first
317     Записывает в curPosition значение (*itr1).second.first
318     Обновляет curCount[0] операцией += с (*itr1).second.second
320   Если (itr2 != itr2_end)
321     Если ((*itr2).first < curCoord || ((*itr2).first == curCoord && (*itr2).second.first < curPosition))
323       Записывает в curCoord значение (*itr2).first
324       Записывает в curPosition значение (*itr2).second.first
325       Записывает в curCount значение defaultCount
326       Обновляет curCount[1] операцией += с (*itr2).second.second
327       Операция — ++itr2
328     Иначе
328       Если ((*itr2).first == curCoord && (*itr2).second.first == curPosition)
329         Обновляет curCount[1] операцией += с (*itr2).second.second
330         Операция — ++itr2
331         Если (itr1 != itr1_end)
331           Операция — ++itr1
332       Иначе
333         Если (itr1 != itr1_end)
333           Операция — ++itr1
335   Иначе
336     Операция — ++itr1
339   Если (prevCoord != curCoord)
340     Вызывает boolean.advanceScan()
341     Записывает в prevCoord значение curCoord
342     Записывает в prevPosition значение curPosition
343     Записывает в count значение curCount
344     Переходит к следующей итерации — continue;
346   Если (curPosition != prevPosition && count != defaultCount)
347     Объявляет — interval_data<Unit> ivl(prevPosition, curPosition);
348     Вызывает container.clear()
349     Вызывает boolean.processInterval(container, ivl, count)
350     Цикл — for(std::size_t i = 0; i < container.size(); ++i)
351       Объявляет — std::pair<interval_data<Unit>, int>& element = container[i];
352       Если (!output.empty() && output.back().first == prevCoord && output.back().second.first == element.first.low() && output.back().second.second == element.second * -1)
355         Вызывает output.pop_back()
356       Иначе
357         Вызывает output.push_back(std::pair<Unit, std::pair<Unit, int> >(prevCoord, std::pair<Unit, int>(element.first.low(), element.second)))
360       Вызывает output.push_back(std::pair<Unit, std::pair<Unit, int> >(prevCoord, std::pair<Unit, int>(element.first.high(), element.second * -1)))
364   Записывает в prevPosition значение curPosition
365   Обновляет count операцией += с curCount
```

<a id="sym-1726656"></a>

## boost::polygon::boolean_op::applyBooleanBinaryOp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 370 · function

```
void boost::polygon::boolean_op::applyBooleanBinaryOp(std::vector<std::pair<Unit,std::pair<Unit,int>>> & inputOutput,const std::vector<std::pair<Unit,std::pair<Unit,int>>> & input2,T defaultCount)
```

AST · строки 370–381

```
373 Объявляет — std::vector<std::pair<Unit, std::pair<Unit, int> > > output;
374 Вызывает applyBooleanBinaryOp(output, inputOutput, input2, defaultCount)
375 Если (output.size() < inputOutput.size() / 2)
376   Записывает в inputOutput значение std::vector<std::pair<Unit, std::pair<Unit, int> > >()
377 Иначе
378   Вызывает inputOutput.clear()
380 Вызывает inputOutput.insert(inputOutput.end(), output.begin(), output.end())
```

<a id="sym-1726657"></a>

## boost::polygon::boolean_op::default_arg_workaround::applyBooleanOr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op.hpp, строка 386 · function

```
void boost::polygon::boolean_op::default_arg_workaround::applyBooleanOr(std::vector<std::pair<Unit,std::pair<Unit,int>>> & input)
```

AST · строки 386–434

```
387 Объявляет — BooleanOp<count_type, Unit> booleanOr;
388 Объявляет — std::vector<std::pair<interval_data<Unit>, int> > container;
389 Объявляет — std::vector<std::pair<Unit, std::pair<Unit, int> > > output;
390 Вызывает output.reserve(input.size())
392 Объявляет — Unit UnitMax = (std::numeric_limits<Unit>::max)();
393 Объявляет — Unit prevPos = UnitMax;
394 Объявляет — Unit prevY = UnitMax;
395 Объявляет — int count = 0;
396 Цикл — for(typename std::vector<std::pair<Unit, std::pair<Unit, int> > >::iterator itr = input.begin(); itr != input.end(); ++itr)
398   Объявляет — Unit pos = (*itr).first;
399   Объявляет — Unit y = (*itr).second.first;
400   Если (pos != prevPos)
401     Вызывает booleanOr.advanceScan()
402     Записывает в prevPos значение pos
403     Записывает в prevY значение y
404     Записывает в count значение (*itr).second.second
405     Переходит к следующей итерации — continue;
407   Если (y != prevY && count != 0)
408     Объявляет — interval_data<Unit> ivl(prevY, y);
409     Вызывает container.clear()
410     Вызывает booleanOr.processInterval(container, ivl, count_type(count))
411     Цикл — for(std::size_t i = 0; i < container.size(); ++i)
412       Объявляет — std::pair<interval_data<Unit>, int>& element = container[i];
413       Если (!output.empty() && output.back().first == prevPos && output.back().second.first == element.first.low() && output.back().second.second == element.second * -1)
416         Вызывает output.pop_back()
417       Иначе
418         Вызывает output.push_back(std::pair<Unit, std::pair<Unit, int> >(prevPos, std::pair<Unit, int>(element.first.low(), element.second)))
421       Вызывает output.push_back(std::pair<Unit, std::pair<Unit, int> >(prevPos, std::pair<Unit, int>(element.first.high(), element.second * -1)))
425   Записывает в prevY значение y
426   Обновляет count операцией += с (*itr).second.second
428 Если (output.size() < input.size() / 2)
429   Записывает в input значение std::vector<std::pair<Unit, std::pair<Unit, int> > >()
430 Иначе
431   Вызывает input.clear()
433 Вызывает input.insert(input.end(), output.begin(), output.end())
```

<a id="sym-1726658"></a>

## boost::polygon::boolean_op_45::Count2::Count2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 19 · function

```
boost::polygon::boolean_op_45::Count2::Count2()
```

Границы Ctags · строки 19–23

```
23 Записывает в counts[0] значение counts[1] = 0
```

<a id="sym-1726659"></a>

## boost::polygon::boolean_op_45::Count2::Count2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 25 · function

```
boost::polygon::boolean_op_45::Count2::Count2(int count1,int count2)
```

AST · строки 25–29

```
27 Инициализирует — : counts()
29 Записывает в counts[0] значение count1
29 Записывает в counts[1] значение count2
```

<a id="sym-1726660"></a>

## boost::polygon::boolean_op_45::Count2::Count2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 30 · function

```
boost::polygon::boolean_op_45::Count2::Count2(const Count2 & count)
```

AST · строки 30–34

```
32 Инициализирует — : counts()
34 Записывает в counts[0] значение count.counts[0]
34 Записывает в counts[1] значение count.counts[1]
```

<a id="sym-1726661"></a>

## boost::polygon::boolean_op_45::Count2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 35 · function

```
bool boost::polygon::boolean_op_45::Count2::operator ==(const Count2 & count) const
```

AST · строки 35–35

```
35 Возвращает counts[0] == count.counts[0] && counts[1] == count.counts[1]
```

<a id="sym-1726662"></a>

## boost::polygon::boolean_op_45::Count2::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 36 · function

```
bool boost::polygon::boolean_op_45::Count2::operator !=(const Count2 & count) const
```

AST · строки 36–36

```
36 Возвращает !((*this) == count)
```

<a id="sym-1726663"></a>

## boost::polygon::boolean_op_45::Count2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 37 · function

```
Count2 & boost::polygon::boolean_op_45::Count2::operator =(int count)
```

Границы Ctags · строки 37–37

```
37 Записывает в counts[0] значение counts[1] = count
37 Возвращает *this
```

<a id="sym-1726664"></a>

## boost::polygon::boolean_op_45::Count2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 38 · function

```
Count2 & boost::polygon::boolean_op_45::Count2::operator =(const Count2 & count)
```

Границы Ctags · строки 38–38

```
38 Записывает в counts[0] значение count.counts[0]
38 Записывает в counts[1] значение count.counts[1]
38 Возвращает *this
```

<a id="sym-1726665"></a>

## boost::polygon::boolean_op_45::Count2::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 39 · function

```
int & boost::polygon::boolean_op_45::Count2::operator [](bool index)
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

Границы Ctags · строки 39–39

```
39 Возвращает counts[index]
```

<a id="sym-1726666"></a>

## boost::polygon::boolean_op_45::Count2::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 40 · function

```
int boost::polygon::boolean_op_45::Count2::operator [](bool index) const
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

AST · строки 40–40

```
40 Возвращает counts[index]
```

<a id="sym-1726667"></a>

## boost::polygon::boolean_op_45::Count2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 41 · function

```
Count2 & boost::polygon::boolean_op_45::Count2::operator +=(const Count2 & count)
```

Границы Ctags · строки 41–45

```
42 Обновляет counts[0] операцией += с count[0]
43 Обновляет counts[1] операцией += с count[1]
44 Возвращает *this
```

<a id="sym-1726668"></a>

## boost::polygon::boolean_op_45::Count2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 46 · function

```
Count2 & boost::polygon::boolean_op_45::Count2::operator -=(const Count2 & count)
```

Границы Ctags · строки 46–50

```
47 Обновляет counts[0] операцией -= с count[0]
48 Обновляет counts[1] операцией -= с count[1]
49 Возвращает *this
```

<a id="sym-1726669"></a>

## boost::polygon::boolean_op_45::Count2::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 51 · function

```
Count2 boost::polygon::boolean_op_45::Count2::operator +(const Count2 & count) const
```

AST · строки 51–53

```
52 Возвращает Count2(*this)+=count
```

<a id="sym-1726670"></a>

## boost::polygon::boolean_op_45::Count2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 54 · function

```
Count2 boost::polygon::boolean_op_45::Count2::operator -(const Count2 & count) const
```

AST · строки 54–56

```
55 Возвращает Count2(*this)-=count
```

<a id="sym-1726671"></a>

## boost::polygon::boolean_op_45::Count2::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 57 · function

```
Count2 boost::polygon::boolean_op_45::Count2::invert() const
```

Возвращает результат Count2 с аргументами -counts[0], -counts[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает Count2(-counts[0], -counts[1])
```

<a id="sym-1726672"></a>

## boost::polygon::boolean_op_45::Count1::Count1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 66 · function

```
boost::polygon::boolean_op_45::Count1::Count1()
```

AST · строки 66–66

```
66 Инициализирует — : count_(0)
66 Пустое тело функции.
```

<a id="sym-1726673"></a>

## boost::polygon::boolean_op_45::Count1::Count1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 67 · function

```
boost::polygon::boolean_op_45::Count1::Count1(int count)
```

AST · строки 67–67

```
67 Инициализирует — : count_(count)
67 Пустое тело функции.
```

<a id="sym-1726674"></a>

## boost::polygon::boolean_op_45::Count1::Count1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 68 · function

```
boost::polygon::boolean_op_45::Count1::Count1(const Count1 & count)
```

AST · строки 68–68

```
68 Инициализирует — : count_(count.count_)
68 Пустое тело функции.
```

<a id="sym-1726675"></a>

## boost::polygon::boolean_op_45::Count1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 69 · function

```
bool boost::polygon::boolean_op_45::Count1::operator ==(const Count1 & count) const
```

Результат определяет оператор == для левого операнда count_ и правого операнда count.count_.

AST · строки 69–69

```
69 Возвращает count_ == count.count_
```

<a id="sym-1726676"></a>

## boost::polygon::boolean_op_45::Count1::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 70 · function

```
bool boost::polygon::boolean_op_45::Count1::operator !=(const Count1 & count) const
```

AST · строки 70–70

```
70 Возвращает !((*this) == count)
```

<a id="sym-1726677"></a>

## boost::polygon::boolean_op_45::Count1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 71 · function

```
Count1 & boost::polygon::boolean_op_45::Count1::operator =(int count)
```

Границы Ctags · строки 71–71

```
71 Записывает в count_ значение count
71 Возвращает *this
```

<a id="sym-1726678"></a>

## boost::polygon::boolean_op_45::Count1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 72 · function

```
Count1 & boost::polygon::boolean_op_45::Count1::operator =(const Count1 & count)
```

Границы Ctags · строки 72–72

```
72 Записывает в count_ значение count.count_
72 Возвращает *this
```

<a id="sym-1726679"></a>

## boost::polygon::boolean_op_45::Count1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 73 · function

```
Count1 & boost::polygon::boolean_op_45::Count1::operator +=(const Count1 & count)
```

Границы Ctags · строки 73–76

```
74 Обновляет count_ операцией += с count.count_
75 Возвращает *this
```

<a id="sym-1726680"></a>

## boost::polygon::boolean_op_45::Count1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 77 · function

```
Count1 & boost::polygon::boolean_op_45::Count1::operator -=(const Count1 & count)
```

Границы Ctags · строки 77–80

```
78 Обновляет count_ операцией -= с count.count_
79 Возвращает *this
```

<a id="sym-1726681"></a>

## boost::polygon::boolean_op_45::Count1::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 81 · function

```
Count1 boost::polygon::boolean_op_45::Count1::operator +(const Count1 & count) const
```

AST · строки 81–83

```
82 Возвращает Count1(*this)+=count
```

<a id="sym-1726682"></a>

## boost::polygon::boolean_op_45::Count1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 84 · function

```
Count1 boost::polygon::boolean_op_45::Count1::operator -(const Count1 & count) const
```

AST · строки 84–86

```
85 Возвращает Count1(*this)-=count
```

<a id="sym-1726683"></a>

## boost::polygon::boolean_op_45::Count1::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 87 · function

```
Count1 boost::polygon::boolean_op_45::Count1::invert() const
```

Возвращает результат Count1 с аргументами -count_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает Count1(-count_)
```

<a id="sym-1726684"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 105 · function

```
boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT()
```

AST · строки 105–105

```
105 Инициализирует — : x(), y(), rise(), count()
105 Пустое тело функции.
```

<a id="sym-1726685"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 106 · function

```
boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT(Unit xIn,Unit yIn,int riseIn,CountType countIn=CountType ())
```

AST · строки 106–107

```
106 Инициализирует — : x(xIn), y(yIn), rise(riseIn), count(countIn)
107 Пустое тело функции.
```

<a id="sym-1726686"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 108 · function

```
boost::polygon::boolean_op_45::Scan45ElementT::Scan45ElementT(const Scan45ElementT & that)
```

AST · строки 108–109

```
108 Инициализирует — : x(that.x), y(that.y), rise(that.rise), count(that.count)
109 Пустое тело функции.
```

<a id="sym-1726687"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 110 · function

```
Scan45ElementT & boost::polygon::boolean_op_45::Scan45ElementT::operator =(const Scan45ElementT & that)
```

Границы Ctags · строки 110–113

```
111 Записывает в x значение that.x
111 Записывает в y значение that.y
111 Записывает в rise значение that.rise
111 Записывает в count значение that.count
112 Возвращает *this
```

<a id="sym-1726688"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::evalAtX

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 114 · function

```
Unit boost::polygon::boolean_op_45::Scan45ElementT::evalAtX(Unit xIn) const
```

AST · строки 114–116

```
115 Возвращает y + rise * (xIn - x)
```

<a id="sym-1726689"></a>

## boost::polygon::boolean_op_45::Scan45ElementT::cross

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 118 · function

```
bool boost::polygon::boolean_op_45::Scan45ElementT::cross(Point & crossPoint,const Scan45ElementT & edge,Unit currentX) const
```

AST · строки 118–143

```
119 Объявляет — Unit y1 = evalAtX(currentX);
120 Объявляет — Unit y2 = edge.evalAtX(currentX);
121 Объявляет — int rise1 = rise;
122 Объявляет — int rise2 = edge.rise;
123 Если (rise > edge.rise)
124   Если (y1 > y2)
124     Возвращает false
125 Иначе
125   Если (rise < edge.rise)
126     Если (y2 > y1)
126       Возвращает false
127     Вызывает std::swap(y1, y2)
128     Вызывает std::swap(rise1, rise2)
129   Иначе
129     Возвращает false
130 Если (rise1 == 1)
131   Если (rise2 == 0)
132     Записывает в crossPoint значение Point(currentX + y2 - y1, y2)
133   Иначе
135     Объявляет — Unit delta = (y2 - y1)/2;
136     Записывает в crossPoint значение Point(currentX + delta, y1 + delta)
138 Иначе
140   Записывает в crossPoint значение Point(currentX + y2 - y1, y1)
142 Возвращает true
```

<a id="sym-1726690"></a>

## boost::polygon::boolean_op_45::lessScan45ElementRise::lessScan45ElementRise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 158 · function

```
boost::polygon::boolean_op_45::lessScan45ElementRise::lessScan45ElementRise()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1726691"></a>

## boost::polygon::boolean_op_45::lessScan45ElementRise::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 159 · function

```
bool boost::polygon::boolean_op_45::lessScan45ElementRise::operator () (Scan45Element elm1,Scan45Element elm2) const
```

Результат определяет оператор < для левого операнда elm1.rise и правого операнда elm2.rise.

AST · строки 159–161

```
160 Возвращает elm1.rise < elm2.rise
```

<a id="sym-1726692"></a>

## boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 170 · function

```
boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element()
```

AST · строки 170–170

```
170 Инициализирует — : x_(0), justBefore_(0)
170 Пустое тело функции.
```

<a id="sym-1726693"></a>

## boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 171 · function

```
boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element(Unit * x,int * justBefore)
```

AST · строки 171–171

```
171 Инициализирует — : x_(x), justBefore_(justBefore)
171 Пустое тело функции.
```

<a id="sym-1726694"></a>

## boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 172 · function

```
boost::polygon::boolean_op_45::lessScan45Element::lessScan45Element(const lessScan45Element & that)
```

AST · строки 172–172

```
172 Инициализирует — : x_(that.x_), justBefore_(that.justBefore_)
172 Пустое тело функции.
```

<a id="sym-1726695"></a>

## boost::polygon::boolean_op_45::lessScan45Element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 173 · function

```
lessScan45Element & boost::polygon::boolean_op_45::lessScan45Element::operator =(const lessScan45Element & that)
```

Границы Ctags · строки 173–173

```
173 Записывает в x_ значение that.x_
173 Записывает в justBefore_ значение that.justBefore_
173 Возвращает *this
```

<a id="sym-1726696"></a>

## boost::polygon::boolean_op_45::lessScan45Element::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 174 · function

```
bool boost::polygon::boolean_op_45::lessScan45Element::operator () (const Scan45ElementT<CountType> & elm1,const Scan45ElementT<CountType> & elm2) const
```

AST · строки 174–188

```
176 Объявляет — Unit y1 = elm1.evalAtX(*x_);
177 Объявляет — Unit y2 = elm2.evalAtX(*x_);
178 Если (y1 < y2)
178   Возвращает true
179 Если (y1 == y2)
181   Если (*justBefore_)
182     Возвращает elm1.rise > elm2.rise
183   Иначе
184     Возвращает elm1.rise < elm2.rise
187 Возвращает false
```

<a id="sym-1726697"></a>

## boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 194 · function

```
boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT()
```

AST · строки 194–194

```
194 Инициализирует — : counts()
194 Пустое тело функции.
```

<a id="sym-1726698"></a>

## boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 195 · function

```
boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT(CountType count)
```

AST · строки 195–195

```
195 Инициализирует — : counts()
195 Записывает в counts[0] значение counts[1] = counts[2] = counts[3] = count
```

<a id="sym-1726699"></a>

## boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 196 · function

```
boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT(const CountType & count1,const CountType & count2,const CountType & count3,const CountType & count4)
```

AST · строки 196–202

```
197 Инициализирует — : counts()
198 Записывает в counts[0] значение count1
199 Записывает в counts[1] значение count2
200 Записывает в counts[2] значение count3
201 Записывает в counts[3] значение count4
```

<a id="sym-1726700"></a>

## boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 203 · function

```
boost::polygon::boolean_op_45::Scan45CountT::Scan45CountT(const Scan45CountT & count)
```

AST · строки 203–205

```
203 Инициализирует — : counts()
204 Записывает в (*this) значение count
```

<a id="sym-1726701"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 206 · function

```
bool boost::polygon::boolean_op_45::Scan45CountT::operator ==(const Scan45CountT & count) const
```

AST · строки 206–211

```
207 Цикл — for(unsigned int i = 0; i < 4; ++i)
208   Если (counts[i] != count.counts[i])
208     Возвращает false
210 Возвращает true
```

<a id="sym-1726702"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 212 · function

```
bool boost::polygon::boolean_op_45::Scan45CountT::operator !=(const Scan45CountT & count) const
```

AST · строки 212–212

```
212 Возвращает !((*this) == count)
```

<a id="sym-1726703"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 213 · function

```
Scan45CountT & boost::polygon::boolean_op_45::Scan45CountT::operator =(CountType count)
```

Границы Ctags · строки 213–214

```
214 Записывает в counts[0] значение counts[1] = counts[2] = counts[3] = count
214 Возвращает *this
```

<a id="sym-1726704"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 215 · function

```
Scan45CountT & boost::polygon::boolean_op_45::Scan45CountT::operator =(const Scan45CountT & count)
```

Границы Ctags · строки 215–220

```
216 Цикл — for(unsigned int i = 0; i < 4; ++i)
217   Записывает в counts[i] значение count.counts[i]
219 Возвращает *this
```

<a id="sym-1726705"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 221 · function

```
CountType & boost::polygon::boolean_op_45::Scan45CountT::operator [](int index)
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

Границы Ctags · строки 221–221

```
221 Возвращает counts[index]
```

<a id="sym-1726706"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 222 · function

```
CountType boost::polygon::boolean_op_45::Scan45CountT::operator [](int index) const
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

AST · строки 222–222

```
222 Возвращает counts[index]
```

<a id="sym-1726707"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 223 · function

```
Scan45CountT & boost::polygon::boolean_op_45::Scan45CountT::operator +=(const Scan45CountT & count)
```

Границы Ctags · строки 223–228

```
224 Цикл — for(unsigned int i = 0; i < 4; ++i)
225   Обновляет counts[i] операцией += с count.counts[i]
227 Возвращает *this
```

<a id="sym-1726708"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 229 · function

```
Scan45CountT & boost::polygon::boolean_op_45::Scan45CountT::operator -=(const Scan45CountT & count)
```

Границы Ctags · строки 229–234

```
230 Цикл — for(unsigned int i = 0; i < 4; ++i)
231   Обновляет counts[i] операцией -= с count.counts[i]
233 Возвращает *this
```

<a id="sym-1726709"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 235 · function

```
Scan45CountT boost::polygon::boolean_op_45::Scan45CountT::operator +(const Scan45CountT & count) const
```

AST · строки 235–237

```
236 Возвращает Scan45CountT(*this)+=count
```

<a id="sym-1726710"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 238 · function

```
Scan45CountT boost::polygon::boolean_op_45::Scan45CountT::operator -(const Scan45CountT & count) const
```

AST · строки 238–240

```
239 Возвращает Scan45CountT(*this)-=count
```

<a id="sym-1726711"></a>

## boost::polygon::boolean_op_45::Scan45CountT::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 241 · function

```
Scan45CountT boost::polygon::boolean_op_45::Scan45CountT::invert() const
```

AST · строки 241–243

```
242 Возвращает Scan45CountT(CountType())-=(*this)
```

<a id="sym-1726712"></a>

## boost::polygon::boolean_op_45::Scan45CountT::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 244 · function

```
Scan45CountT & boost::polygon::boolean_op_45::Scan45CountT::operator +=(const Scan45ElementT<CountType> & element)
```

Границы Ctags · строки 244–246

```
245 Обновляет counts[element.rise+1] операцией += с element.count
245 Возвращает *this
```

<a id="sym-1726713"></a>

## boost::polygon::boolean_op_45::Vertex45T::Vertex45T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 273 · function

```
boost::polygon::boolean_op_45::Vertex45T::Vertex45T()
```

AST · строки 273–273

```
273 Инициализирует — : pt(), rise(), count()
273 Пустое тело функции.
```

<a id="sym-1726714"></a>

## boost::polygon::boolean_op_45::Vertex45T::Vertex45T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 274 · function

```
boost::polygon::boolean_op_45::Vertex45T::Vertex45T(const Point & point,int riseIn,ct countIn)
```

AST · строки 274–274

```
274 Инициализирует — : pt(point), rise(riseIn), count(countIn)
274 Пустое тело функции.
```

<a id="sym-1726715"></a>

## boost::polygon::boolean_op_45::Vertex45T::Vertex45T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 275 · function

```
boost::polygon::boolean_op_45::Vertex45T::Vertex45T(const Vertex45T & vertex)
```

AST · строки 275–275

```
275 Инициализирует — : pt(vertex.pt), rise(vertex.rise), count(vertex.count)
275 Пустое тело функции.
```

<a id="sym-1726716"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 276 · function

```
Vertex45T & boost::polygon::boolean_op_45::Vertex45T::operator =(const Vertex45T & vertex)
```

Границы Ctags · строки 276–277

```
277 Записывает в pt значение vertex.pt
277 Записывает в rise значение vertex.rise
277 Записывает в count значение vertex.count
277 Возвращает *this
```

<a id="sym-1726717"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 278 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator ==(const Vertex45T & vertex) const
```

AST · строки 278–279

```
279 Возвращает pt == vertex.pt && rise == vertex.rise && count == vertex.count
```

<a id="sym-1726718"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 280 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator !=(const Vertex45T & vertex) const
```

AST · строки 280–280

```
280 Возвращает !((*this) == vertex)
```

<a id="sym-1726719"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 281 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator <(const Vertex45T & vertex) const
```

AST · строки 281–288

```
282 Если (pt.x() < vertex.pt.x())
282   Возвращает true
283 Если (pt.x() == vertex.pt.x())
284   Если (pt.y() < vertex.pt.y())
284     Возвращает true
285   Если (pt.y() == vertex.pt.y())
285     Возвращает rise < vertex.rise
287 Возвращает false
```

<a id="sym-1726720"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 289 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator >(const Vertex45T & vertex) const
```

AST · строки 289–289

```
289 Возвращает vertex < (*this)
```

<a id="sym-1726721"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 290 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator <=(const Vertex45T & vertex) const
```

AST · строки 290–290

```
290 Возвращает !((*this) > vertex)
```

<a id="sym-1726722"></a>

## boost::polygon::boolean_op_45::Vertex45T::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 291 · function

```
bool boost::polygon::boolean_op_45::Vertex45T::operator >=(const Vertex45T & vertex) const
```

AST · строки 291–291

```
291 Возвращает !((*this) < vertex)
```

<a id="sym-1726723"></a>

## boost::polygon::boolean_op_45::Vertex45T::evalAtX

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 292 · function

```
Unit boost::polygon::boolean_op_45::Vertex45T::evalAtX(Unit xIn) const
```

AST · строки 292–292

```
292 Возвращает pt.y() + rise * (xIn - pt.x())
```

<a id="sym-1726724"></a>

## boost::polygon::boolean_op_45::lessVertex45::lessVertex45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 308 · function

```
boost::polygon::boolean_op_45::lessVertex45::lessVertex45()
```

AST · строки 308–308

```
308 Инициализирует — : x_(0), justBefore_()
308 Пустое тело функции.
```

<a id="sym-1726725"></a>

## boost::polygon::boolean_op_45::lessVertex45::lessVertex45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 310 · function

```
boost::polygon::boolean_op_45::lessVertex45::lessVertex45(Unit * x,int * justBefore)
```

AST · строки 310–310

```
310 Инициализирует — : x_(x), justBefore_(justBefore)
310 Пустое тело функции.
```

<a id="sym-1726726"></a>

## boost::polygon::boolean_op_45::lessVertex45::lessVertex45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 312 · function

```
boost::polygon::boolean_op_45::lessVertex45::lessVertex45(const lessVertex45 & that)
```

AST · строки 312–312

```
312 Инициализирует — : x_(that.x_), justBefore_(that.justBefore_)
312 Пустое тело функции.
```

<a id="sym-1726727"></a>

## boost::polygon::boolean_op_45::lessVertex45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 314 · function

```
lessVertex45 & boost::polygon::boolean_op_45::lessVertex45::operator =(const lessVertex45 & that)
```

Границы Ctags · строки 314–314

```
314 Записывает в x_ значение that.x_
314 Записывает в justBefore_ значение that.justBefore_
314 Возвращает *this
```

<a id="sym-1726728"></a>

## boost::polygon::boolean_op_45::lessVertex45::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 317 · function

```
bool boost::polygon::boolean_op_45::lessVertex45::operator () (const Vertex45T<ct> & elm1,const Vertex45T<ct> & elm2) const
```

AST · строки 317–330

```
318 Объявляет — Unit y1 = elm1.evalAtX(*x_);
319 Объявляет — Unit y2 = elm2.evalAtX(*x_);
320 Если (y1 < y2)
320   Возвращает true
321 Если (y1 == y2)
323   Если (*justBefore_)
324     Возвращает elm1.rise > elm2.rise
325   Иначе
326     Возвращает elm1.rise < elm2.rise
329 Возвращает false
```

<a id="sym-1726729"></a>

## boost::polygon::boolean_op_45::classifyEdge45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 341 · function

```
int boost::polygon::boolean_op_45::classifyEdge45(const Point & prevPt,const Point & nextPt)
```

AST · строки 341–357

```
342 Если (prevPt.x() == nextPt.x())
344   Возвращает predicated_value(prevPt.y() < nextPt.y(), 6, 2)
346 Если (prevPt.y() == nextPt.y())
348   Возвращает predicated_value(prevPt.x() < nextPt.x(), 4, 0)
350 Если (prevPt.x() < nextPt.x())
352   Возвращает predicated_value(prevPt.y() < nextPt.y(), 5, 3)
356 Возвращает predicated_value(prevPt.y() < nextPt.y(), 7, 1)
```

<a id="sym-1726730"></a>

## boost::polygon::boolean_op_45::applyLogic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 360 · function

```
int boost::polygon::boolean_op_45::applyLogic(CountType count1,CountType count2)
```

AST · строки 360–368

```
361 Объявляет — bool l1 = applyLogic<op>(count1);
362 Объявляет — bool l2 = applyLogic<op>(count2);
363 Если (l1 && !l2)
364   Возвращает -1
365 Если (!l1 && l2)
366   Возвращает 1
367 Возвращает 0
```

<a id="sym-1726731"></a>

## boost::polygon::boolean_op_45::applyLogic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 370 · function

```
bool boost::polygon::boolean_op_45::applyLogic(Count2 count)
```

AST · строки 370–388

```
371 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
372   Операция — #pragma warning (push)
373   Операция — #pragma warning (disable: 4127)
375 Если (op == 0)
376   Возвращает count[0] > 0 || count[1] > 0
377 Иначе
377   Если (op == 1)
378     Возвращает count[0] > 0 && count[1] > 0
379   Иначе
379     Если (op == 2)
380       Возвращает count[0] > 0 && !(count[1] > 0)
381     Иначе
381       Если (op == 3)
382         Возвращает (count[0] > 0) ^ (count[1] > 0)
383       Иначе
384         Возвращает false
385 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
386   Операция — #pragma warning (pop)
```

<a id="sym-1726732"></a>

## boost::polygon::boolean_op_45::boolean_op_45_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 393 · function

```
void boost::polygon::boolean_op_45::boolean_op_45_output_functor::operator ()(cT & output,const Count2 & count1,const Count2 & count2,const Point & pt,int rise,direction_1d end)
```

AST · строки 393–402

```
395 Объявляет — int edgeType = applyLogic<op>(count1, count2);
396 Если (edgeType)
397   Объявляет — int multiplier = end == LOW ? -1 : 1;
399   Вызывает output.insert(output.end(), Vertex45(pt, rise, edgeType * multiplier))
```

<a id="sym-1726733"></a>

## boost::polygon::boolean_op_45::applyLogic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 406 · function

```
bool boost::polygon::boolean_op_45::applyLogic(Count1 count)
```

AST · строки 406–422

```
407 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
408   Операция — #pragma warning (push)
409   Операция — #pragma warning (disable: 4127)
411 Если (op == 0)
412   Возвращает count.count_ > 0
413 Иначе
413   Если (op == 1)
414     Возвращает count.count_ > 1
415   Иначе
415     Если (op == 3)
416       Возвращает (count.count_ % 2) != 0
417     Иначе
418       Возвращает false
419 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
420   Операция — #pragma warning (pop)
```

<a id="sym-1726734"></a>

## boost::polygon::boolean_op_45::unary_op_45_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 427 · function

```
void boost::polygon::boolean_op_45::unary_op_45_output_functor::operator ()(cT & output,const Count1 & count1,const Count1 & count2,const Point & pt,int rise,direction_1d end)
```

AST · строки 427–436

```
429 Объявляет — int edgeType = applyLogic<op>(count1, count2);
430 Если (edgeType)
431   Объявляет — int multiplier = end == LOW ? -1 : 1;
433   Вызывает output.insert(output.end(), Vertex45(pt, rise, edgeType * multiplier))
```

<a id="sym-1726735"></a>

## boost::polygon::boolean_op_45::lessScan45Vertex::lessScan45Vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 441 · function

```
boost::polygon::boolean_op_45::lessScan45Vertex::lessScan45Vertex()
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-1726736"></a>

## boost::polygon::boolean_op_45::lessScan45Vertex::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 443 · function

```
bool boost::polygon::boolean_op_45::lessScan45Vertex::operator () (const Scan45Vertex & v1,const Scan45Vertex & v2) const
```

AST · строки 443–445

```
444 Возвращает (v1.first.x() < v2.first.x()) || (v1.first.x() == v2.first.x() && v1.first.y() < v2.first.y())
```

<a id="sym-1726737"></a>

## boost::polygon::boolean_op_45::sortScan45Vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 448 · function

```
void boost::polygon::boolean_op_45::sortScan45Vector(S45V & vec)
```

AST · строки 448–450

```
449 Вызывает polygon_sort(vec.begin(), vec.end(), lessScan45Vertex())
```

<a id="sym-1726738"></a>

## boost::polygon::boolean_op_45::Scan45::getElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 459 · function

```
Scan45Element boost::polygon::boolean_op_45::Scan45::getElement(const Scan45Vertex & vertex,int index)
```

AST · строки 459–461

```
460 Возвращает Scan45Element(vertex.first.x(), vertex.first.y(), index - 1, vertex.second[index])
```

<a id="sym-1726739"></a>

## boost::polygon::boolean_op_45::Scan45::lessScan45Point::lessScan45Point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 468 · function

```
boost::polygon::boolean_op_45::Scan45::lessScan45Point::lessScan45Point()
```

AST · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-1726740"></a>

## boost::polygon::boolean_op_45::Scan45::lessScan45Point::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 469 · function

```
bool boost::polygon::boolean_op_45::Scan45::lessScan45Point::operator () (const Point & v1,const Point & v2) const
```

AST · строки 469–471

```
470 Возвращает (v1.x() < v2.x()) || (v1.x() == v2.x() && v1.y() < v2.y())
```

<a id="sym-1726741"></a>

## boost::polygon::boolean_op_45::Scan45::Scan45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 489 · function

```
boost::polygon::boolean_op_45::Scan45::Scan45()
```

AST · строки 489–493

```
489 Инициализирует — : scanData_(), crossQueue_(), crossVector_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false)
491 Объявляет — lessScan45Element<CountType> lessElm(&x_, &justBefore_);
492 Записывает в scanData_ значение std::set<Scan45ElementT<CountType>, lessScan45Element<CountType> >(lessElm)
```

<a id="sym-1726742"></a>

## boost::polygon::boolean_op_45::Scan45::Scan45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 494 · function

```
boost::polygon::boolean_op_45::Scan45::Scan45(const Scan45 & that)
```

AST · строки 494–496

```
494 Инициализирует — : scanData_(), crossQueue_(), crossVector_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false)
496 Записывает в (*this) значение that
```

<a id="sym-1726743"></a>

## boost::polygon::boolean_op_45::Scan45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 497 · function

```
Scan45 & boost::polygon::boolean_op_45::Scan45::operator =(const Scan45 & that)
```

Границы Ctags · строки 497–508

```
498 Записывает в x_ значение that.x_
499 Записывает в justBefore_ значение that.justBefore_
500 Записывает в crossQueue_ значение that.crossQueue_
501 Записывает в crossVector_ значение that.crossVector_
502 Объявляет — lessScan45Element<CountType> lessElm(&x_, &justBefore_);
503 Записывает в scanData_ значение std::set<Scan45ElementT<CountType>, lessScan45Element<CountType> >(lessElm)
504 Цикл — for(const_iterator itr = that.scanData_.begin(); itr != that.scanData_.end(); ++itr)
505   Вызывает scanData_.insert(scanData_.end(), *itr)
507 Возвращает *this
```

<a id="sym-1726744"></a>

## boost::polygon::boolean_op_45::Scan45::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 513 · function

```
void boost::polygon::boolean_op_45::Scan45::scan(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 513–559

```
515 Цикл с условием — while(inputBegin != inputEnd)
529   Объявляет — Unit nextX = (*inputBegin).first.x();
530   Если (!crossVector_.empty() && crossVector_[0].first.x() < nextX)
530     Записывает в nextX значение crossVector_[0].first.x()
531   Если (nextX != x_)
536     Если (!crossQueue_.empty() && (*crossQueue_.begin()).x() < nextX)
539       Записывает в nextX значение (std::min)(nextX, (*crossQueue_.begin()).x())
542     Записывает в justBefore_ значение true
543     Записывает в x_ значение nextX
544     Вызывает advance_(output)
545     Записывает в justBefore_ значение false
546     Если (!crossVector_.empty() && nextX == (*inputBegin).first.x())
548       Записывает в inputBegin значение mergeCross_(inputBegin, inputEnd)
550     Вызывает processEvent_(output, crossVector_.begin(), crossVector_.end())
551     Вызывает crossVector_.clear()
552   Иначе
555     Записывает в inputBegin значение processEvent_(output, inputBegin, inputEnd)
```

<a id="sym-1726745"></a>

## boost::polygon::boolean_op_45::Scan45::advance_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 565 · function

```
void boost::polygon::boolean_op_45::Scan45::advance_(cT & output)
```

AST · строки 565–656

```
568 Объявляет — std::vector<iterator> eraseVec;
569 Цикл с условием — while(!crossQueue_.empty() && (*crossQueue_.begin()).x() == x_)
573   Объявляет — Point crossPoint = *(crossQueue_.begin());
580   Вызывает crossQueue_.erase(crossQueue_.begin())
581   Объявляет — Scan45Vertex vertex(crossPoint, Scan45Count());
582   Объявляет — iterator lowIter = lookUp_(vertex.first.y());
586   Если (lowIter == scanData_.end() || lowIter->evalAtX(x_) != vertex.first.y())
590     Переходит к следующей итерации — continue;
592   Объявляет — CountType countBelow;
593   Объявляет — iterator searchDownItr = lowIter;
594   Цикл с условием — while(searchDownItr != scanData_.begin() && searchDownItr->evalAtX(x_) == vertex.first.y())
597     Операция — --searchDownItr
598     Записывает в countBelow значение searchDownItr->count
601   Объявляет — Scan45Count count(countBelow);
602   Объявляет — std::size_t numEdges = 0;
603   Объявляет — iterator eraseItrs[3];
604   Цикл с условием — while(lowIter != scanData_.end() && lowIter->evalAtX(x_) == vertex.first.y())
606     Цикл — for(int index = lowIter->rise +1; index >= 0; --index)
607       Записывает в count[index] значение lowIter->count
609     Записывает в eraseItrs[numEdges] значение lowIter
610     Операция — ++numEdges
611     Операция — ++lowIter
613   Если (numEdges == 1)
616     Вызывает findCross_(eraseItrs[0])
617     Переходит к следующей итерации — continue;
620   Объявляет — CountType currentCount = countBelow;
621   Цикл — for(std::size_t i = 0; i < numEdges; ++i)
622     Объявляет — output_functor f;
623     Вызывает f(output, currentCount, eraseItrs[i]->count, crossPoint, eraseItrs[i]->rise, LOW)
624     Записывает в currentCount значение eraseItrs[i]->count
627   Цикл — for(std::size_t i = 0; i < numEdges; ++i)
628     Вызывает eraseVec.push_back(eraseItrs[i])
632   Записывает в vertex.second[2] значение count[2] - countBelow
633   Записывает в vertex.second[1] значение count[1] - count[2]
634   Записывает в vertex.second[0] значение count[0] - count[1]
639   Вызывает crossVector_.push_back(vertex)
642 Объявляет — std::vector<iterator> searchVec;
643 Цикл — for(std::size_t i = 0; i < eraseVec.size(); ++i)
644   Если (eraseVec[i] != scanData_.begin())
645     Объявляет — iterator searchItr = eraseVec[i];
646     Операция — --searchItr
647     Если (searchVec.empty() || searchVec.back() != searchItr)
649       Вызывает searchVec.push_back(searchItr)
651   Вызывает scanData_.erase(eraseVec[i])
653 Цикл — for(std::size_t i = 0; i < searchVec.size(); ++i)
654   Вызывает findCross_(searchVec[i])
```

<a id="sym-1726746"></a>

## boost::polygon::boolean_op_45::Scan45::mergeCross_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 659 · function

```
iT boost::polygon::boolean_op_45::Scan45::mergeCross_(iT inputBegin,iT inputEnd)
```

AST · строки 659–683

```
660 Объявляет — Scan45Vector vec;
661 Вызывает swap(vec, crossVector_)
662 Объявляет — iT mergeEnd = inputBegin;
663 Объявляет — std::size_t mergeCount = 0;
664 Цикл с условием — while(mergeEnd != inputEnd && (*mergeEnd).first.x() == x_)
666   Операция — ++mergeCount
667   Операция — ++mergeEnd
669 Вызывает crossVector_.reserve((std::max)(vec.capacity(), vec.size() + mergeCount))
670 Цикл — for(std::size_t i = 0; i < vec.size(); ++i)
671   Цикл с условием — while(inputBegin != mergeEnd && (*inputBegin).first.y() < vec[i].first.y())
673     Вызывает crossVector_.push_back(*inputBegin)
674     Операция — ++inputBegin
676   Вызывает crossVector_.push_back(vec[i])
678 Цикл с условием — while(inputBegin != mergeEnd)
679   Вызывает crossVector_.push_back(*inputBegin)
680   Операция — ++inputBegin
682 Возвращает inputBegin
```

<a id="sym-1726747"></a>

## boost::polygon::boolean_op_45::Scan45::processEvent_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 686 · function

```
iT boost::polygon::boolean_op_45::Scan45::processEvent_(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 686–790

```
688 Объявляет — CountType verticalCount = CountType();
689 Объявляет — Point prevPoint;
690 Объявляет — iterator prevIter = scanData_.end();
691 Цикл с условием — while(inputBegin != inputEnd && (*inputBegin).first.x() == x_)
695   Объявляет — Scan45Vertex vertex = *inputBegin;
698   Если (verticalCount != CountType() && (prevIter != scanData_.end() && prevIter->evalAtX(x_) < vertex.first.y()))
701     Записывает в vertex значение Scan45Vertex(Point(x_, prevIter->evalAtX(x_)), Scan45Count())
702   Иначе
703     Операция — ++inputBegin
706     Цикл с условием — while(inputBegin != inputEnd && (*inputBegin).first.x() == x_ && (*inputBegin).first.y() == vertex.first.y())
710       Обновляет vertex.second операцией += с (*inputBegin).second
711       Операция — ++inputBegin
716   Объявляет — CountType currentCount = verticalCount;
717   Цикл — for(unsigned int i = 0; i < 3; ++i)
718     Записывает в vertex.second[i] значение currentCount += vertex.second[i]
724   Объявляет — CountType countBelow;
725   Объявляет — iterator lowIter = lookUp_(vertex.first.y());
726   Если (lowIter != scanData_.begin())
728     Операция — --lowIter
729     Записывает в countBelow значение lowIter->count
730     Операция — ++lowIter
734   Объявляет — Scan45Count countAt(countBelow - verticalCount);
736   Если (verticalCount != CountType())
737     Объявляет — output_functor f;
738     Вызывает f(output, countBelow - verticalCount, countBelow, prevPoint, 2, HIGH)
739     Вызывает f(output, countBelow - verticalCount, countBelow, vertex.first, 2, LOW)
741   Записывает в currentCount значение countBelow - verticalCount
742   Цикл с условием — while(lowIter != scanData_.end() && lowIter->evalAtX(x_) == vertex.first.y())
744     Цикл — for(unsigned int i = lowIter->rise + 1; i < 3; ++i)
745       Записывает в countAt[i] значение lowIter->count
747     Объявляет — Point lp(lowIter->x, lowIter->y);
748     Если (lp != vertex.first)
749       Объявляет — output_functor f;
750       Вызывает f(output, currentCount, lowIter->count, vertex.first, lowIter->rise, LOW)
752     Записывает в currentCount значение lowIter->count
753     Объявляет — iterator nextIter = lowIter;
754     Операция — ++nextIter
756     Вызывает scanData_.erase(lowIter)
757     Если (nextIter != scanData_.end())
758       Вызывает findCross_(nextIter)
759     Записывает в lowIter значение nextIter
761   Обновляет verticalCount операцией += с vertex.second[3]
762   Записывает в prevPoint значение vertex.first
764   Записывает в prevIter значение lowIter
769   Обновляет vertex.second операцией += с countAt
773   Цикл — for(int i = 0; i < 3; ++i)
774     Если (vertex.second[i] != countBelow)
777       Объявляет — iterator insertIter = scanData_.insert(scanData_.end(), Scan45ElementT<CountType>(vertex.first.x(), vertex.first.y(), i - 1, vertex.second[i]));
781       Вызывает findCross_(insertIter)
782       Объявляет — output_functor f;
783       Вызывает f(output, countBelow, vertex.second[i], vertex.first, i - 1, HIGH)
785     Записывает в countBelow значение vertex.second[i]
789 Возвращает inputBegin
```

<a id="sym-1726748"></a>

## boost::polygon::boolean_op_45::Scan45::scheduleCross0_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 793 · function

```
void boost::polygon::boolean_op_45::Scan45::scheduleCross0_(iterator iter1,iterator iter2)
```

AST · строки 793–801

```
795 Объявляет — Unit y1 = iter1->evalAtX(x_);
796 Объявляет — Unit y2 = iter2->evalAtX(x_);
797 Объявляет — LongUnit delta = local_abs(LongUnit(y1) - LongUnit(y2));
798 Если (delta + static_cast<LongUnit>(x_) <= (std::numeric_limits<Unit>::max)())
799   Вызывает crossQueue_.insert(crossQueue_.end(), Point(x_ + static_cast<Unit>(delta), y1))
```

<a id="sym-1726749"></a>

## boost::polygon::boolean_op_45::Scan45::scheduleCross1_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 804 · function

```
void boost::polygon::boolean_op_45::Scan45::scheduleCross1_(iterator iter1,iterator iter2)
```

AST · строки 804–835

```
806 Объявляет — Unit y1 = iter1->evalAtX(x_);
807 Объявляет — Unit y2 = iter2->evalAtX(x_);
810 Объявляет — LongUnit delta = y1;
811 Обновляет delta операцией -= с y2
812 Объявляет — Unit UnitMax = (std::numeric_limits<Unit>::max)();
813 Если ((delta & 1) == 1)
815   Если (delta == 1)
818     Объявляет — std::string msg = "GTL 45 Boolean error, precision insufficient to represent edge intersection coordinate value.";
819     Выбрасывает исключение — throw(msg);
820   Иначе
822     Объявляет — LongUnit halfDelta2 = (LongUnit)((((LongUnit)y1) - y2)/2);
824     Если (halfDelta2 + x_ <= UnitMax && halfDelta2 + y2 <= UnitMax)
825       Вызывает crossQueue_.insert(crossQueue_.end(), Point(x_+static_cast<Unit>(halfDelta2), y2+static_cast<Unit>(halfDelta2)))
826       Вызывает crossQueue_.insert(crossQueue_.end(), Point(x_+static_cast<Unit>(halfDelta2), y2+static_cast<Unit>(halfDelta2)+1))
829 Иначе
830   Объявляет — LongUnit halfDelta = (LongUnit)((((LongUnit)y1) - y2)/2);
831   Если (halfDelta + x_ <= UnitMax && halfDelta + y2 <= UnitMax)
832     Вызывает crossQueue_.insert(crossQueue_.end(), Point(x_+static_cast<Unit>(halfDelta), y2+static_cast<Unit>(halfDelta)))
```

<a id="sym-1726750"></a>

## boost::polygon::boolean_op_45::Scan45::findCross_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 837 · function

```
void boost::polygon::boolean_op_45::Scan45::findCross_(iterator iter)
```

AST · строки 837–872

```
839 Объявляет — iterator iteratorBelow = iter;
840 Объявляет — iterator iteratorAbove = iter;
841 Если (iter != scanData_.begin() && iter->rise < 1)
842   Операция — --iteratorBelow
843   Если (iter->rise == 0)
844     Если (iteratorBelow->rise == 1)
845       Вызывает scheduleCross0_(iter, iteratorBelow)
847   Иначе
849     Если (iteratorBelow->rise == 1)
850       Вызывает scheduleCross1_(iter, iteratorBelow)
851     Иначе
851       Если (iteratorBelow->rise == 0)
852         Вызывает scheduleCross0_(iteratorBelow, iter)
856 Операция — ++iteratorAbove
857 Если (iteratorAbove != scanData_.end() && iter->rise > -1)
858   Если (iter->rise == 0)
859     Если (iteratorAbove->rise == -1)
860       Вызывает scheduleCross0_(iter, iteratorAbove)
862   Иначе
864     Если (iteratorAbove->rise == -1)
865       Вызывает scheduleCross1_(iteratorAbove, iter)
866     Иначе
866       Если (iteratorAbove->rise == 0)
867         Вызывает scheduleCross0_(iteratorAbove, iter)
```

<a id="sym-1726751"></a>

## boost::polygon::boolean_op_45::Scan45::lookUp_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 874 · function

```
iterator boost::polygon::boolean_op_45::Scan45::lookUp_(Unit y)
```

AST · строки 874–877

```
876 Возвращает scanData_.lower_bound(Scan45ElementT<CountType>(x_, y, -1+2*justBefore_))
```

<a id="sym-1726752"></a>

## boost::polygon::boolean_op_45::testScan45Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 890 · function

```
bool boost::polygon::boolean_op_45::testScan45Data(streamtype & stdcout)
```

AST · строки 890–926

```
891 Объявляет — Unit x = 0;
892 Объявляет — int justBefore = false;
893 Объявляет — lessScan45Element<Count2> lessElm(&x, &justBefore);
894 Объявляет — std::set<Scan45ElementT<Count2>, lessScan45Element<Count2> > testData(lessElm);
896 Операция — typedef std::set<Scan45ElementT<Count2>, lessScan45Element<Count2> > Scan45Data;
897 Объявляет — typename Scan45Data::iterator itr10 = testData.insert(testData.end(), Scan45Element(0, 10, 1));
898 Объявляет — typename Scan45Data::iterator itr20 = testData.insert(testData.end(), Scan45Element(0, 20, 1));
899 Объявляет — typename Scan45Data::iterator itr30 = testData.insert(testData.end(), Scan45Element(0, 30, -1));
900 Объявляет — typename Scan45Data::iterator itr40 = testData.insert(testData.end(), Scan45Element(0, 40, -1));
901 Объявляет — typename Scan45Data::iterator itrA = testData.lower_bound(Scan45Element(0, 29, -1));
902 Объявляет — typename Scan45Data::iterator itr1 = testData.lower_bound(Scan45Element(0, 10, -1));
903 Записывает в x значение 4
905 Объявляет — typename Scan45Data::iterator itrB = testData.lower_bound(Scan45Element(4, 29, -1));
906 Объявляет — typename Scan45Data::iterator itr2 = testData.lower_bound(Scan45Element(4, 14, -1));
907 Если (itr1 != itr2)
907   Операция — stdcout << "test1 failed\n"
908 Если (itrA == itrB)
908   Операция — stdcout << "test2 failed\n"
910 Вызывает testData.erase(itr20)
911 Вызывает testData.erase(itr30)
912 Записывает в x значение 5
913 Записывает в itr20 значение testData.insert(testData.end(), Scan45Element(0, 20, 1))
914 Записывает в itr30 значение testData.insert(testData.end(), Scan45Element(0, 30, -1))
916 Объявляет — typename Scan45Data::iterator itr = testData.begin();
917 Если (itr != itr10)
917   Операция — stdcout << "test3 failed\n"
918 Операция — ++itr
919 Если (itr != itr30)
919   Операция — stdcout << "test4 failed\n"
920 Операция — ++itr
921 Если (itr != itr20)
921   Операция — stdcout << "test5 failed\n"
922 Операция — ++itr
923 Если (itr != itr40)
923   Операция — stdcout << "test6 failed\n"
924 Операция — stdcout << "done testing Scan45Data\n"
925 Возвращает true
```

<a id="sym-1726753"></a>

## boost::polygon::boolean_op_45::testScan45Rect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 929 · function

```
bool boost::polygon::boolean_op_45::testScan45Rect(stream_type & stdcout)
```

AST · строки 929–976

```
930 Операция — stdcout << "testing Scan45Rect\n"
931 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
932 Объявляет — std::vector<Vertex45 > result;
933 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
934 Объявляет — std::vector<Scan45Vertex> vertices;
936 Объявляет — Count2 count(1, 0);
937 Объявляет — Count2 ncount(-1, 0);
938 Вызывает vertices.push_back(Scan45Vertex(Point(0,0), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
939 Вызывает vertices.push_back(Scan45Vertex(Point(0,10), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
940 Вызывает vertices.push_back(Scan45Vertex(Point(10,0), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
941 Вызывает vertices.push_back(Scan45Vertex(Point(10,10), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
942 Операция — stdcout << "scanning\n"
943 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
944 Операция — stdcout << "done scanning\n"
954 Объявляет — std::vector<Vertex45> reference;
955 Вызывает reference.push_back(Vertex45(Point(0, 0), 0, 1))
956 Вызывает reference.push_back(Vertex45(Point(0, 0), 2, 1))
957 Вызывает reference.push_back(Vertex45(Point(0, 10), 2, -1))
958 Вызывает reference.push_back(Vertex45(Point(0, 10), 0, -1))
959 Вызывает reference.push_back(Vertex45(Point(10, 0), 0, -1))
960 Вызывает reference.push_back(Vertex45(Point(10, 0), 2, -1))
961 Вызывает reference.push_back(Vertex45(Point(10, 10), 2, 1))
962 Вызывает reference.push_back(Vertex45(Point(10, 10), 0, 1))
963 Если (result != reference)
964   Операция — stdcout << "result size == " << result.size() << "\n"
965   Цикл — for(std::size_t i = 0; i < result.size(); ++i)
968   Операция — stdcout << "reference size == " << reference.size() << "\n"
969   Цикл — for(std::size_t i = 0; i < reference.size(); ++i)
972   Возвращает false
974 Операция — stdcout << "done testing Scan45Rect\n"
975 Возвращает true
```

<a id="sym-1726754"></a>

## boost::polygon::boolean_op_45::testScan45P1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 979 · function

```
bool boost::polygon::boolean_op_45::testScan45P1(stream_type & stdcout)
```

AST · строки 979–1026

```
980 Операция — stdcout << "testing Scan45P1\n"
981 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
982 Объявляет — std::vector<Vertex45 > result;
983 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
984 Объявляет — std::vector<Scan45Vertex> vertices;
986 Объявляет — Count2 count(1, 0);
987 Объявляет — Count2 ncount(-1, 0);
988 Вызывает vertices.push_back(Scan45Vertex(Point(0,0), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
989 Вызывает vertices.push_back(Scan45Vertex(Point(0,10), Scan45Count(Count2(0, 0), Count2(0, 0), ncount, ncount)))
990 Вызывает vertices.push_back(Scan45Vertex(Point(10,10), Scan45Count(Count2(0, 0), Count2(0, 0), ncount, ncount)))
991 Вызывает vertices.push_back(Scan45Vertex(Point(10,20), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
992 Операция — stdcout << "scanning\n"
993 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
994 Операция — stdcout << "done scanning\n"
1004 Объявляет — std::vector<Vertex45> reference;
1005 Вызывает reference.push_back(Vertex45(Point(0, 0), 1, 1))
1006 Вызывает reference.push_back(Vertex45(Point(0, 0), 2, 1))
1007 Вызывает reference.push_back(Vertex45(Point(0, 10), 2, -1))
1008 Вызывает reference.push_back(Vertex45(Point(0, 10), 1, -1))
1009 Вызывает reference.push_back(Vertex45(Point(10, 10), 1, -1))
1010 Вызывает reference.push_back(Vertex45(Point(10, 10), 2, -1))
1011 Вызывает reference.push_back(Vertex45(Point(10, 20), 2, 1))
1012 Вызывает reference.push_back(Vertex45(Point(10, 20), 1, 1))
1013 Если (result != reference)
1014   Операция — stdcout << "result size == " << result.size() << "\n"
1015   Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1018   Операция — stdcout << "reference size == " << reference.size() << "\n"
1019   Цикл — for(std::size_t i = 0; i < reference.size(); ++i)
1022   Возвращает false
1024 Операция — stdcout << "done testing Scan45P1\n"
1025 Возвращает true
```

<a id="sym-1726755"></a>

## boost::polygon::boolean_op_45::testScan45P2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1029 · function

```
bool boost::polygon::boolean_op_45::testScan45P2(stream_type & stdcout)
```

AST · строки 1029–1076

```
1030 Операция — stdcout << "testing Scan45P2\n"
1031 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
1032 Объявляет — std::vector<Vertex45 > result;
1033 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1034 Объявляет — std::vector<Scan45Vertex> vertices;
1036 Объявляет — Count2 count(1, 0);
1037 Объявляет — Count2 ncount(-1, 0);
1038 Вызывает vertices.push_back(Scan45Vertex(Point(0,0), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1039 Вызывает vertices.push_back(Scan45Vertex(Point(10,0), Scan45Count(Count2(0, 0), ncount, count, Count2(0, 0))))
1040 Вызывает vertices.push_back(Scan45Vertex(Point(10,10), Scan45Count(Count2(0, 0), ncount, count, Count2(0, 0))))
1041 Вызывает vertices.push_back(Scan45Vertex(Point(20,10), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1042 Операция — stdcout << "scanning\n"
1043 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1044 Операция — stdcout << "done scanning\n"
1054 Объявляет — std::vector<Vertex45> reference;
1055 Вызывает reference.push_back(Vertex45(Point(0, 0), 0, 1))
1056 Вызывает reference.push_back(Vertex45(Point(0, 0), 1, -1))
1057 Вызывает reference.push_back(Vertex45(Point(10, 0), 0, -1))
1058 Вызывает reference.push_back(Vertex45(Point(10, 0), 1, 1))
1059 Вызывает reference.push_back(Vertex45(Point(10, 10), 1, 1))
1060 Вызывает reference.push_back(Vertex45(Point(10, 10), 0, -1))
1061 Вызывает reference.push_back(Vertex45(Point(20, 10), 1, -1))
1062 Вызывает reference.push_back(Vertex45(Point(20, 10), 0, 1))
1063 Если (result != reference)
1064   Операция — stdcout << "result size == " << result.size() << "\n"
1065   Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1068   Операция — stdcout << "reference size == " << reference.size() << "\n"
1069   Цикл — for(std::size_t i = 0; i < reference.size(); ++i)
1072   Возвращает false
1074 Операция — stdcout << "done testing Scan45P2\n"
1075 Возвращает true
```

<a id="sym-1726756"></a>

## boost::polygon::boolean_op_45::testScan45And

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1079 · function

```
bool boost::polygon::boolean_op_45::testScan45And(streamtype & stdcout)
```

AST · строки 1079–1133

```
1080 Операция — stdcout << "testing Scan45And\n"
1081 Объявляет — Scan45<Count2, boolean_op_45_output_functor<1> > scan45;
1082 Объявляет — std::vector<Vertex45 > result;
1083 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1084 Объявляет — std::vector<Scan45Vertex> vertices;
1086 Объявляет — Count2 count(1, 0);
1087 Объявляет — Count2 ncount(-1, 0);
1088 Вызывает vertices.push_back(Scan45Vertex(Point(0,0), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1089 Вызывает vertices.push_back(Scan45Vertex(Point(0,10), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1090 Вызывает vertices.push_back(Scan45Vertex(Point(10,0), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1091 Вызывает vertices.push_back(Scan45Vertex(Point(10,10), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1092 Записывает в count значение Count2(0, 1)
1093 Записывает в ncount значение count.invert()
1094 Вызывает vertices.push_back(Scan45Vertex(Point(2,2), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1095 Вызывает vertices.push_back(Scan45Vertex(Point(2,12), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1096 Вызывает vertices.push_back(Scan45Vertex(Point(12,2), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1097 Вызывает vertices.push_back(Scan45Vertex(Point(12,12), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1098 Вызывает sortScan45Vector(vertices)
1099 Операция — stdcout << "scanning\n"
1100 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1101 Операция — stdcout << "done scanning\n"
1111 Объявляет — std::vector<Vertex45> reference;
1112 Вызывает reference.push_back(Vertex45(Point(2, 2), 0, 1))
1113 Вызывает reference.push_back(Vertex45(Point(2, 2), 2, 1))
1114 Вызывает reference.push_back(Vertex45(Point(2, 10), 2, -1))
1115 Вызывает reference.push_back(Vertex45(Point(2, 10), 0, -1))
1116 Вызывает reference.push_back(Vertex45(Point(10, 2), 0, -1))
1117 Вызывает reference.push_back(Vertex45(Point(10, 2), 2, -1))
1118 Вызывает reference.push_back(Vertex45(Point(10, 10), 2, 1))
1119 Вызывает reference.push_back(Vertex45(Point(10, 10), 0, 1))
1120 Если (result != reference)
1121   Операция — stdcout << "result size == " << result.size() << "\n"
1122   Цикл — for(std::size_t i = 0; i < result.size(); ++i)
1125   Операция — stdcout << "reference size == " << reference.size() << "\n"
1126   Цикл — for(std::size_t i = 0; i < reference.size(); ++i)
1129   Возвращает false
1131 Операция — stdcout << "done testing Scan45And\n"
1132 Возвращает true
```

<a id="sym-1726757"></a>

## boost::polygon::boolean_op_45::testScan45Star1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1136 · function

```
bool boost::polygon::boolean_op_45::testScan45Star1(stream_type & stdcout)
```

AST · строки 1136–1189

```
1137 Операция — stdcout << "testing Scan45Star1\n"
1138 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
1139 Объявляет — std::vector<Vertex45 > result;
1140 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1141 Объявляет — std::vector<Scan45Vertex> vertices;
1143 Объявляет — Count2 count(1, 0);
1144 Объявляет — Count2 ncount(-1, 0);
1145 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, Count2(0, 0), ncount, Count2(0, 0))))
1146 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), Count2(0, 0), ncount)))
1147 Вызывает vertices.push_back(Scan45Vertex(Point(8,16), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
1148 Записывает в count значение Count2(0, 1)
1149 Записывает в ncount значение count.invert()
1150 Вызывает vertices.push_back(Scan45Vertex(Point(12,8), Scan45Count(count, Count2(0, 0), ncount, Count2(0, 0))))
1151 Вызывает vertices.push_back(Scan45Vertex(Point(4,0), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
1152 Вызывает vertices.push_back(Scan45Vertex(Point(4,16), Scan45Count(ncount, Count2(0, 0), Count2(0, 0), ncount)))
1153 Вызывает sortScan45Vector(vertices)
1154 Операция — stdcout << "scanning\n"
1155 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1156 Операция — stdcout << "done scanning\n"
1182 Если (result.size() != 24)
1185   Возвращает false
1187 Операция — stdcout << "done testing Scan45Star1\n"
1188 Возвращает true
```

<a id="sym-1726758"></a>

## boost::polygon::boolean_op_45::testScan45Star2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1192 · function

```
bool boost::polygon::boolean_op_45::testScan45Star2(stream_type & stdcout)
```

AST · строки 1192–1245

```
1193 Операция — stdcout << "testing Scan45Star2\n"
1194 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
1195 Объявляет — std::vector<Vertex45 > result;
1196 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1197 Объявляет — std::vector<Scan45Vertex> vertices;
1199 Объявляет — Count2 count(1, 0);
1200 Объявляет — Count2 ncount(-1, 0);
1201 Вызывает vertices.push_back(Scan45Vertex(Point(0,4), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1202 Вызывает vertices.push_back(Scan45Vertex(Point(16,4), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1203 Вызывает vertices.push_back(Scan45Vertex(Point(8,12), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1204 Записывает в count значение Count2(0, 1)
1205 Записывает в ncount значение count.invert()
1206 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1207 Вызывает vertices.push_back(Scan45Vertex(Point(16,8), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1208 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1209 Вызывает sortScan45Vector(vertices)
1210 Операция — stdcout << "scanning\n"
1211 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1212 Операция — stdcout << "done scanning\n"
1238 Если (result.size() != 24)
1241   Возвращает false
1243 Операция — stdcout << "done testing Scan45Star2\n"
1244 Возвращает true
```

<a id="sym-1726759"></a>

## boost::polygon::boolean_op_45::testScan45Star3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1248 · function

```
bool boost::polygon::boolean_op_45::testScan45Star3(stream_type & stdcout)
```

AST · строки 1248–1311

```
1249 Операция — stdcout << "testing Scan45Star3\n"
1250 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
1251 Объявляет — std::vector<Vertex45 > result;
1252 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1253 Объявляет — std::vector<Scan45Vertex> vertices;
1255 Объявляет — Count2 count(1, 0);
1256 Объявляет — Count2 ncount(-1, 0);
1257 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, Count2(0, 0), ncount, Count2(0, 0))))
1258 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), Count2(0, 0), ncount)))
1259 Вызывает vertices.push_back(Scan45Vertex(Point(8,16), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
1261 Вызывает vertices.push_back(Scan45Vertex(Point(6,0), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1262 Вызывает vertices.push_back(Scan45Vertex(Point(6,14), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1263 Вызывает vertices.push_back(Scan45Vertex(Point(12,0), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1264 Вызывает vertices.push_back(Scan45Vertex(Point(12,14), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1265 Записывает в count значение Count2(0, 1)
1266 Записывает в ncount значение count.invert()
1267 Вызывает vertices.push_back(Scan45Vertex(Point(12,8), Scan45Count(count, Count2(0, 0), ncount, Count2(0, 0))))
1268 Вызывает vertices.push_back(Scan45Vertex(Point(4,0), Scan45Count(Count2(0, 0), Count2(0, 0), count, count)))
1269 Вызывает vertices.push_back(Scan45Vertex(Point(4,16), Scan45Count(ncount, Count2(0, 0), Count2(0, 0), ncount)))
1270 Вызывает sortScan45Vector(vertices)
1271 Операция — stdcout << "scanning\n"
1272 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1273 Операция — stdcout << "done scanning\n"
1303 Если (result.size() != 28)
1306   Возвращает false
1309 Операция — stdcout << "done testing Scan45Star3\n"
1310 Возвращает true
```

<a id="sym-1726760"></a>

## boost::polygon::boolean_op_45::testScan45Star4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1315 · function

```
bool boost::polygon::boolean_op_45::testScan45Star4(stream_type & stdcout)
```

AST · строки 1315–1378

```
1316 Операция — stdcout << "testing Scan45Star4\n"
1317 Объявляет — Scan45<Count2, boolean_op_45_output_functor<0> > scan45;
1318 Объявляет — std::vector<Vertex45 > result;
1319 Операция — typedef std::pair<Point, Scan45Count> Scan45Vertex;
1320 Объявляет — std::vector<Scan45Vertex> vertices;
1322 Объявляет — Count2 count(1, 0);
1323 Объявляет — Count2 ncount(-1, 0);
1324 Вызывает vertices.push_back(Scan45Vertex(Point(0,4), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1325 Вызывает vertices.push_back(Scan45Vertex(Point(16,4), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1326 Вызывает vertices.push_back(Scan45Vertex(Point(8,12), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1328 Вызывает vertices.push_back(Scan45Vertex(Point(0,6), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1329 Вызывает vertices.push_back(Scan45Vertex(Point(0,12), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1330 Вызывает vertices.push_back(Scan45Vertex(Point(16,6), Scan45Count(Count2(0, 0), ncount, Count2(0, 0), ncount)))
1331 Вызывает vertices.push_back(Scan45Vertex(Point(16,12), Scan45Count(Count2(0, 0), count, Count2(0, 0), count)))
1332 Записывает в count значение Count2(0, 1)
1333 Записывает в ncount значение count.invert()
1334 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1335 Вызывает vertices.push_back(Scan45Vertex(Point(16,8), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1336 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1337 Вызывает sortScan45Vector(vertices)
1338 Операция — stdcout << "scanning\n"
1339 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1340 Операция — stdcout << "done scanning\n"
1370 Если (result.size() != 28)
1373   Возвращает false
1376 Операция — stdcout << "done testing Scan45Star4\n"
1377 Возвращает true
```

<a id="sym-1726761"></a>

## boost::polygon::boolean_op_45::testScan45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/boolean_op_45.hpp, строка 1381 · function

```
bool boost::polygon::boolean_op_45::testScan45(stream_type & stdcout)
```

AST · строки 1381–1391

```
1382 Если (!testScan45Rect(stdcout))
1382   Возвращает false
1383 Если (!testScan45P1(stdcout))
1383   Возвращает false
1384 Если (!testScan45P2(stdcout))
1384   Возвращает false
1385 Если (!testScan45And(stdcout))
1385   Возвращает false
1386 Если (!testScan45Star1(stdcout))
1386   Возвращает false
1387 Если (!testScan45Star2(stdcout))
1387   Возвращает false
1388 Если (!testScan45Star3(stdcout))
1388   Возвращает false
1389 Если (!testScan45Star4(stdcout))
1389   Возвращает false
1390 Возвращает true
```

<a id="sym-1726762"></a>

## boost::polygon::iterator_compact_to_points::iterator_compact_to_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 26 · function

```
boost::polygon::iterator_compact_to_points::iterator_compact_to_points()
```

AST · строки 26–26

```
26 Инициализирует — : iter_(), iter_end_(), pt_(), firstX_(), orient_()
26 Пустое тело функции.
```

<a id="sym-1726763"></a>

## boost::polygon::iterator_compact_to_points::iterator_compact_to_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 27 · function

```
boost::polygon::iterator_compact_to_points::iterator_compact_to_points(iterator_type iter,iterator_type iter_end)
```

AST · строки 27–37

```
27 Инициализирует — : iter_(iter), iter_end_(iter_end), pt_(), firstX_(), orient_(HORIZONTAL)
29 Если (iter_ != iter_end_)
30   Записывает в firstX_ значение *iter_
31   Вызывает x(pt_, firstX_)
32   Операция — ++iter_
33   Если (iter_ != iter_end_)
34     Вызывает y(pt_, *iter_)
```

<a id="sym-1726764"></a>

## boost::polygon::iterator_compact_to_points::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 39 · function

```
iterator_compact_to_points & boost::polygon::iterator_compact_to_points::operator ++()
```

Границы Ctags · строки 39–52

```
40 Объявляет — iterator_type prev_iter = iter_;
41 Операция — ++iter_
42 Если (iter_ == iter_end_)
43   Если (x(pt_) != firstX_)
44     Записывает в iter_ значение prev_iter
45     Вызывает x(pt_, firstX_)
47 Иначе
48   Вызывает set(pt_, orient_, *iter_)
49   Вызывает orient_.turn_90()
51 Возвращает *this
```

<a id="sym-1726765"></a>

## boost::polygon::iterator_compact_to_points::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 53 · function

```
const iterator_compact_to_points boost::polygon::iterator_compact_to_points::operator ++(int)
```

AST · строки 53–57

```
54 Объявляет — iterator_compact_to_points tmp(*this);
55 Операция — ++(*this)
56 Возвращает tmp
```

<a id="sym-1726766"></a>

## boost::polygon::iterator_compact_to_points::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 58 · function

```
bool boost::polygon::iterator_compact_to_points::operator ==(const iterator_compact_to_points & that) const
```

AST · строки 58–63

```
59 Если (iter_ == iter_end_)
60   Возвращает iter_ == that.iter_
62 Возвращает (iter_ == that.iter_) && (x(pt_) == x(that.pt_))
```

<a id="sym-1726767"></a>

## boost::polygon::iterator_compact_to_points::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 64 · function

```
bool boost::polygon::iterator_compact_to_points::operator !=(const iterator_compact_to_points & that) const
```

AST · строки 64–69

```
65 Если (iter_ == iter_end_)
66   Возвращает iter_ != that.iter_
68 Возвращает (iter_ != that.iter_) || (x(pt_) != x(that.pt_))
```

<a id="sym-1726768"></a>

## boost::polygon::iterator_compact_to_points::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_compact_to_points.hpp, строка 70 · function

```
reference boost::polygon::iterator_compact_to_points::operator *() const
```

AST · строки 70–70

```
70 Возвращает pt_
```

<a id="sym-1726769"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 30 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set()
```

AST · строки 30–30

```
30 Инициализирует — : rectangle_(), vertex_(), corner_(4), orient_(), is_hole_()
30 Пустое тело функции.
```

<a id="sym-1726770"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 31 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set(const rectangle_type & rectangle,direction_1d dir,orientation_2d orient=HORIZONTAL,bool is_hole=false,bool=false,direction_1d=CLOCKWISE)
```

AST · строки 31–36

```
32 Инициализирует — : rectangle_(), vertex_(), corner_(0), orient_(orient), is_hole_(is_hole)
34 Вызывает assign(rectangle_, rectangle)
35 Если (dir == HIGH)
35   Записывает в corner_ значение 4
```

<a id="sym-1726771"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 37 · function

```
iterator_geometry_to_set & boost::polygon::iterator_geometry_to_set::operator ++()
```

Границы Ctags · строки 37–40

```
38 Операция — ++corner_
39 Возвращает *this
```

<a id="sym-1726772"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 41 · function

```
const iterator_geometry_to_set boost::polygon::iterator_geometry_to_set::operator ++(int)
```

AST · строки 41–45

```
42 Объявляет — iterator_geometry_to_set tmp(*this);
43 Операция — ++(*this)
44 Возвращает tmp
```

<a id="sym-1726773"></a>

## boost::polygon::iterator_geometry_to_set::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 46 · function

```
bool boost::polygon::iterator_geometry_to_set::operator ==(const iterator_geometry_to_set & that) const
```

Результат определяет оператор == для левого операнда corner_ и правого операнда that.corner_.

AST · строки 46–48

```
47 Возвращает corner_ == that.corner_
```

<a id="sym-1726774"></a>

## boost::polygon::iterator_geometry_to_set::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 49 · function

```
bool boost::polygon::iterator_geometry_to_set::operator !=(const iterator_geometry_to_set & that) const
```

AST · строки 49–51

```
50 Возвращает !(*this == that)
```

<a id="sym-1726775"></a>

## boost::polygon::iterator_geometry_to_set::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 52 · function

```
reference boost::polygon::iterator_geometry_to_set::operator *() const
```

AST · строки 52–71

```
53 Если (corner_ == 0)
54   Записывает в vertex_.first значение get(get(rectangle_, orient_.get_perpendicular()), LOW)
55   Записывает в vertex_.second.first значение get(get(rectangle_, orient_), LOW)
56   Записывает в vertex_.second.second значение 1
57   Если (is_hole_)
57     Обновляет vertex_.second.second операцией *= с -1
58 Иначе
58   Если (corner_ == 1)
59     Записывает в vertex_.second.first значение get(get(rectangle_, orient_), HIGH)
60     Записывает в vertex_.second.second значение -1
61     Если (is_hole_)
61       Обновляет vertex_.second.second операцией *= с -1
62   Иначе
62     Если (corner_ == 2)
63       Записывает в vertex_.first значение get(get(rectangle_, orient_.get_perpendicular()), HIGH)
64       Записывает в vertex_.second.first значение get(get(rectangle_, orient_), LOW)
65     Иначе
66       Записывает в vertex_.second.first значение get(get(rectangle_, orient_), HIGH)
67       Записывает в vertex_.second.second значение 1
68       Если (is_hole_)
68         Обновляет vertex_.second.second операцией *= с -1
70 Возвращает vertex_
```

<a id="sym-1726776"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 95 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set()
```

AST · строки 95–95

```
95 Инициализирует — : vertex_(), itrb(), itre(), last_vertex_(), is_hole_(), multiplier_(), first_pt(), second_pt(), pts(), use_wrap(), orient_(), polygon_index(-1)
95 Пустое тело функции.
```

<a id="sym-1726777"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 96 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set(const polygon_type & polygon,direction_1d dir,orientation_2d orient=HORIZONTAL,bool is_hole=false,bool winding_override=false,direction_1d w=CLOCKWISE)
```

AST · строки 96–118

```
96 Инициализирует — : vertex_(), itrb(), itre(), last_vertex_(), is_hole_(is_hole), multiplier_(), first_pt(), second_pt(), pts(), use_wrap(), orient_(orient), polygon_index(0)
100 Записывает в itrb значение begin_points(polygon)
101 Записывает в itre значение end_points(polygon)
102 Записывает в use_wrap значение false
103 Если (itrb == itre || dir == HIGH || ::boost::polygon::size(polygon) < 4)
104   Записывает в polygon_index значение -1
105 Иначе
106   Объявляет — direction_1d wdir = w;
107   Если (!winding_override)
108     Записывает в wdir значение winding(polygon)
109   Записывает в multiplier_ значение wdir == LOW ? -1 : 1
110   Если (is_hole_)
110     Обновляет multiplier_ операцией *= с -1
111   Записывает в first_pt значение pts[0] = *itrb
112   Операция — ++itrb
113   Записывает в second_pt значение pts[1] = *itrb
114   Операция — ++itrb
115   Записывает в pts[2] значение *itrb
116   Вызывает evaluate_()
```

<a id="sym-1726778"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 119 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set(const iterator_geometry_to_set & that)
```

AST · строки 119–136

```
119 Инициализирует — : vertex_(), itrb(), itre(), last_vertex_(), is_hole_(), multiplier_(), first_pt(), second_pt(), pts(), use_wrap(), orient_(), polygon_index(-1)
122 Записывает в vertex_ значение that.vertex_
123 Записывает в itrb значение that.itrb
124 Записывает в itre значение that.itre
125 Записывает в last_vertex_ значение that.last_vertex_
126 Записывает в is_hole_ значение that.is_hole_
127 Записывает в multiplier_ значение that.multiplier_
128 Записывает в first_pt значение that.first_pt
129 Записывает в second_pt значение that.second_pt
130 Записывает в pts[0] значение that.pts[0]
131 Записывает в pts[1] значение that.pts[1]
132 Записывает в pts[2] значение that.pts[2]
133 Записывает в use_wrap значение that.use_wrap
134 Записывает в orient_ значение that.orient_
135 Записывает в polygon_index значение that.polygon_index
```

<a id="sym-1726779"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 137 · function

```
iterator_geometry_to_set & boost::polygon::iterator_geometry_to_set::operator ++()
```

Границы Ctags · строки 137–166

```
138 Операция — ++polygon_index
139 Если (itrb == itre)
140   Если (first_pt == pts[1])
140     Записывает в polygon_index значение -1
141   Иначе
142     Записывает в pts[0] значение pts[1]
143     Записывает в pts[1] значение pts[2]
144     Если (first_pt == pts[2])
145       Записывает в pts[2] значение second_pt
146     Иначе
147       Записывает в pts[2] значение first_pt
150 Иначе
151   Операция — ++itrb
152   Записывает в pts[0] значение pts[1]
153   Записывает в pts[1] значение pts[2]
154   Если (itrb == itre)
155     Если (first_pt == pts[2])
156       Записывает в pts[2] значение second_pt
157     Иначе
158       Записывает в pts[2] значение first_pt
160   Иначе
161     Записывает в pts[2] значение *itrb
164 Вызывает evaluate_()
165 Возвращает *this
```

<a id="sym-1726780"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 167 · function

```
const iterator_geometry_to_set boost::polygon::iterator_geometry_to_set::operator ++(int)
```

AST · строки 167–171

```
168 Объявляет — iterator_geometry_to_set tmp(*this);
169 Операция — ++(*this)
170 Возвращает tmp
```

<a id="sym-1726781"></a>

## boost::polygon::iterator_geometry_to_set::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 172 · function

```
bool boost::polygon::iterator_geometry_to_set::operator ==(const iterator_geometry_to_set & that) const
```

Результат определяет оператор == для левого операнда polygon_index и правого операнда that.polygon_index.

AST · строки 172–174

```
173 Возвращает polygon_index == that.polygon_index
```

<a id="sym-1726782"></a>

## boost::polygon::iterator_geometry_to_set::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 175 · function

```
bool boost::polygon::iterator_geometry_to_set::operator !=(const iterator_geometry_to_set & that) const
```

AST · строки 175–177

```
176 Возвращает !(*this == that)
```

<a id="sym-1726783"></a>

## boost::polygon::iterator_geometry_to_set::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 178 · function

```
reference boost::polygon::iterator_geometry_to_set::operator *() const
```

AST · строки 178–180

```
179 Возвращает vertex_
```

<a id="sym-1726784"></a>

## boost::polygon::iterator_geometry_to_set::evaluate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 182 · function

```
void boost::polygon::iterator_geometry_to_set::evaluate_()
```

AST · строки 182–195

```
183 Записывает в vertex_.first значение pts[1].get(orient_.get_perpendicular())
184 Записывает в vertex_.second.first значение pts[1].get(orient_)
185 Если (pts[1] == pts[2])
186   Записывает в vertex_.second.second значение 0
187 Иначе
187   Если (pts[0].get(HORIZONTAL) != pts[1].get(HORIZONTAL))
188     Записывает в vertex_.second.second значение -1
189   Иначе
189     Если (pts[0].get(VERTICAL) != pts[1].get(VERTICAL))
190       Записывает в vertex_.second.second значение 1
191     Иначе
192       Записывает в vertex_.second.second значение 0
194 Обновляет vertex_.second.second операцией *= с multiplier_
```

<a id="sym-1726785"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 215 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set()
```

AST · строки 215–215

```
215 Инициализирует — : itrb(), itre(), itrhib(), itrhie(), itrhb(), itrhe(), orient_(), is_hole_(), started_holes()
215 Пустое тело функции.
```

<a id="sym-1726786"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 216 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set(const polygon_with_holes_type & polygon,direction_1d dir,orientation_2d orient=HORIZONTAL,bool is_hole=false,bool=false,direction_1d=CLOCKWISE)
```

AST · строки 216–230

```
217 Инициализирует — : itrb(), itre(), itrhib(), itrhie(), itrhb(), itrhe(), orient_(orient), is_hole_(is_hole), started_holes()
219 Записывает в itre значение iterator_geometry_to_set<polygon_90_concept, polygon_with_holes_type>(polygon, HIGH, orient, is_hole_)
220 Записывает в itrhe значение end_holes(polygon)
221 Если (dir == HIGH)
222   Записывает в itrb значение itre
223   Записывает в itrhb значение itrhe
224   Записывает в started_holes значение true
225 Иначе
226   Записывает в itrb значение iterator_geometry_to_set<polygon_90_concept, polygon_with_holes_type>(polygon, LOW, orient, is_hole_)
227   Записывает в itrhb значение begin_holes(polygon)
228   Записывает в started_holes значение false
```

<a id="sym-1726787"></a>

## boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 231 · function

```
boost::polygon::iterator_geometry_to_set::iterator_geometry_to_set(const iterator_geometry_to_set & that)
```

AST · строки 231–244

```
231 Инициализирует — : itrb(), itre(), itrhib(), itrhie(), itrhb(), itrhe(), orient_(), is_hole_(), started_holes()
233 Записывает в itrb значение that.itrb
234 Записывает в itre значение that.itre
235 Если (that.itrhib != that.itrhie)
236   Записывает в itrhib значение that.itrhib
237   Записывает в itrhie значение that.itrhie
239 Записывает в itrhb значение that.itrhb
240 Записывает в itrhe значение that.itrhe
241 Записывает в orient_ значение that.orient_
242 Записывает в is_hole_ значение that.is_hole_
243 Записывает в started_holes значение that.started_holes
```

<a id="sym-1726788"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 245 · function

```
iterator_geometry_to_set & boost::polygon::iterator_geometry_to_set::operator ++()
```

Границы Ctags · строки 245–293

```
247 Если (itrb == itre)
248   Если (itrhib == itrhie)
249     Если (itrhb != itrhe)
250       Записывает в itrhib значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, LOW, orient_, !is_hole_)
252       Записывает в itrhie значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, HIGH, orient_, !is_hole_)
254       Операция — ++itrhb
255     Иначе
264   Иначе
265     Операция — ++itrhib
266     Если (itrhib == itrhie)
267       Если (itrhb != itrhe)
268         Записывает в itrhib значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, LOW, orient_, !is_hole_)
270         Записывает в itrhie значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, HIGH, orient_, !is_hole_)
272         Операция — ++itrhb
273       Иначе
280 Иначе
281   Операция — ++itrb
282   Если (itrb == itre)
283     Если (itrhb != itrhe)
284       Записывает в itrhib значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, LOW, orient_, !is_hole_)
286       Записывает в itrhie значение iterator_geometry_to_set<polygon_90_concept, typename polygon_with_holes_traits<polygon_with_holes_type>::hole_type>(*itrhb, HIGH, orient_, !is_hole_)
288       Операция — ++itrhb
292 Возвращает *this
```

<a id="sym-1726789"></a>

## boost::polygon::iterator_geometry_to_set::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 294 · function

```
const iterator_geometry_to_set boost::polygon::iterator_geometry_to_set::operator ++(int)
```

AST · строки 294–298

```
295 Объявляет — iterator_geometry_to_set tmp(*this);
296 Операция — ++(*this)
297 Возвращает tmp
```

<a id="sym-1726790"></a>

## boost::polygon::iterator_geometry_to_set::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 299 · function

```
bool boost::polygon::iterator_geometry_to_set::operator ==(const iterator_geometry_to_set & that) const
```

AST · строки 299–301

```
300 Возвращает itrb == that.itrb && itrhb == that.itrhb && itrhib == that.itrhib
```

<a id="sym-1726791"></a>

## boost::polygon::iterator_geometry_to_set::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 302 · function

```
bool boost::polygon::iterator_geometry_to_set::operator !=(const iterator_geometry_to_set & that) const
```

AST · строки 302–304

```
303 Возвращает !(*this == that)
```

<a id="sym-1726792"></a>

## boost::polygon::iterator_geometry_to_set::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_geometry_to_set.hpp, строка 305 · function

```
reference boost::polygon::iterator_geometry_to_set::operator *() const
```

AST · строки 305–308

```
306 Если (itrb != itre)
306   Возвращает *itrb
307 Возвращает *itrhib
```

<a id="sym-1726793"></a>

## boost::polygon::iterator_points_to_compact::iterator_points_to_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 25 · function

```
boost::polygon::iterator_points_to_compact::iterator_points_to_compact()
```

AST · строки 25–25

```
25 Инициализирует — : iter_(), iterEnd_(), orient_(), coord_()
25 Пустое тело функции.
```

<a id="sym-1726794"></a>

## boost::polygon::iterator_points_to_compact::iterator_points_to_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 26 · function

```
boost::polygon::iterator_points_to_compact::iterator_points_to_compact(iT iter,iT iterEnd)
```

AST · строки 26–27

```
26 Инициализирует — : iter_(iter), iterEnd_(iterEnd), orient_(HORIZONTAL), coord_()
27 Пустое тело функции.
```

<a id="sym-1726795"></a>

## boost::polygon::iterator_points_to_compact::iterator_points_to_compact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 28 · function

```
boost::polygon::iterator_points_to_compact::iterator_points_to_compact(const iterator_points_to_compact & that)
```

AST · строки 28–29

```
28 Инициализирует — : iter_(that.iter_), iterEnd_(that.iterEnd_), orient_(that.orient_), coord_(that.coord_)
29 Пустое тело функции.
```

<a id="sym-1726796"></a>

## boost::polygon::iterator_points_to_compact::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 31 · function

```
iterator_points_to_compact & boost::polygon::iterator_points_to_compact::operator ++()
```

Границы Ctags · строки 31–41

```
33 Операция — ++iter_
35 Вызывает orient_.turn_90()
40 Возвращает *this
```

<a id="sym-1726797"></a>

## boost::polygon::iterator_points_to_compact::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 42 · function

```
const iterator_points_to_compact boost::polygon::iterator_points_to_compact::operator ++(int)
```

AST · строки 42–46

```
43 Объявляет — iT tmp(*this);
44 Операция — ++(*this)
45 Возвращает tmp
```

<a id="sym-1726798"></a>

## boost::polygon::iterator_points_to_compact::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 47 · function

```
bool boost::polygon::iterator_points_to_compact::operator ==(const iterator_points_to_compact & that) const
```

AST · строки 47–49

```
48 Возвращает (iter_ == that.iter_)
```

<a id="sym-1726799"></a>

## boost::polygon::iterator_points_to_compact::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 50 · function

```
bool boost::polygon::iterator_points_to_compact::operator !=(const iterator_points_to_compact & that) const
```

AST · строки 50–52

```
51 Возвращает (iter_ != that.iter_)
```

<a id="sym-1726800"></a>

## boost::polygon::iterator_points_to_compact::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/iterator_points_to_compact.hpp, строка 53 · function

```
reference boost::polygon::iterator_points_to_compact::operator *() const
```

AST · строки 53–55

```
53 Записывает в coord_ значение get(*iter_, orient_)
54 Возвращает coord_
```

<a id="sym-1726801"></a>

## boost::polygon::MaxCover::Node::Node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 23 · function

```
boost::polygon::MaxCover::Node::Node()
```

AST · строки 23–23

```
23 Инициализирует — : children_(), tracedPaths_(), rect()
23 Пустое тело функции.
```

<a id="sym-1726802"></a>

## boost::polygon::MaxCover::Node::Node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 24 · function

```
boost::polygon::MaxCover::Node::Node(const Rectangle rectIn)
```

AST · строки 24–24

```
24 Инициализирует — : children_(), tracedPaths_(), rect(rectIn)
24 Пустое тело функции.
```

<a id="sym-1726803"></a>

## boost::polygon::MaxCover::Node::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 26 · function

```
iterator boost::polygon::MaxCover::Node::begin()
```

Возвращает результат children_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает children_.begin()
```

<a id="sym-1726804"></a>

## boost::polygon::MaxCover::Node::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 27 · function

```
iterator boost::polygon::MaxCover::Node::end()
```

Возвращает результат children_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает children_.end()
```

<a id="sym-1726805"></a>

## boost::polygon::MaxCover::Node::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 28 · function

```
void boost::polygon::MaxCover::Node::add(Node * child)
```

Передаёт управление children_.push_back с аргументами child. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает children_.push_back(child)
```

<a id="sym-1726806"></a>

## boost::polygon::MaxCover::Node::tracedPath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 29 · function

```
bool boost::polygon::MaxCover::Node::tracedPath(const Interval & ivl) const
```

AST · строки 29–31

```
30 Возвращает tracedPaths_.find(ivl) != tracedPaths_.end()
```

<a id="sym-1726807"></a>

## boost::polygon::MaxCover::Node::addPath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 32 · function

```
void boost::polygon::MaxCover::Node::addPath(const Interval & ivl)
```

AST · строки 32–34

```
33 Вызывает tracedPaths_.insert(tracedPaths_.end(), ivl)
```

<a id="sym-1726808"></a>

## boost::polygon::MaxCover::lessEdgeAssociation::lessEdgeAssociation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 44 · function

```
boost::polygon::MaxCover::lessEdgeAssociation::lessEdgeAssociation()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1726809"></a>

## boost::polygon::MaxCover::lessEdgeAssociation::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 45 · function

```
bool boost::polygon::MaxCover::lessEdgeAssociation::operator () (const EdgeAssociation & elem1,const EdgeAssociation & elem2) const
```

AST · строки 45–49

```
46 Если (elem1.first.first < elem2.first.first)
46   Возвращает true
47 Если (elem1.first.first > elem2.first.first)
47   Возвращает false
48 Возвращает elem1.first.second < elem2.first.second
```

<a id="sym-1726810"></a>

## boost::polygon::MaxCover::getMaxCover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 53 · function

```
void boost::polygon::MaxCover::getMaxCover(cT & outputContainer,Node * node,orientation_2d orient)
```

AST · строки 53–74

```
54 Объявляет — Interval rectIvl = node->rect.get(orient);
55 Если (node->tracedPath(rectIvl))
56   Завершает вызов без значения
58 Вызывает node->addPath(rectIvl)
59 Если (node->begin() == node->end())
61   Вызывает outputContainer.push_back(copy_construct<typename cT::value_type, Rectangle>(node->rect))
62   Завершает вызов без значения
64 Объявляет — bool writeOut = true;
65 Цикл — for(typename Node::iterator itr = node->begin(); itr != node->end(); ++itr)
66   Вызывает getMaxCover(outputContainer, *itr, orient, node->rect)
67   Объявляет — Interval nodeIvl = (*itr)->rect.get(orient);
68   Если (contains(nodeIvl, rectIvl, true))
68     Записывает в writeOut значение false
70 Если (writeOut)
72   Вызывает outputContainer.push_back(copy_construct<typename cT::value_type, Rectangle>(node->rect))
```

<a id="sym-1726811"></a>

## boost::polygon::MaxCover::stack_element::stack_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 77 · function

```
boost::polygon::MaxCover::stack_element::stack_element()
```

AST · строки 77–78

```
77 Инициализирует — : node(), rect(), itr()
78 Пустое тело функции.
```

<a id="sym-1726812"></a>

## boost::polygon::MaxCover::stack_element::stack_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 79 · function

```
boost::polygon::MaxCover::stack_element::stack_element(Node * n,const Rectangle & r,typename Node::iterator i)
```

AST · строки 79–82

```
81 Инициализирует — : node(n), rect(r), itr(i)
82 Пустое тело функции.
```

<a id="sym-1726813"></a>

## boost::polygon::MaxCover::getMaxCover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 89 · function

```
void boost::polygon::MaxCover::getMaxCover(cT & outputContainer,Node * node,orientation_2d orient,Rectangle rect)
```

AST · строки 89–170

```
92 Объявляет — std::vector<stack_element> stack;
93 Объявляет — typename Node::iterator itr = node->begin();
94 Тело цикла — do
97   Объявляет — Interval rectIvl = rect.get(orient);
98   Объявляет — Interval nodeIvl = node->rect.get(orient);
99   Объявляет — bool iresult = intersect(rectIvl, nodeIvl, false);
100   Объявляет — bool tresult = !node->tracedPath(rectIvl);
102   Объявляет — Rectangle nextRect1 = Rectangle(rectIvl, rectIvl);
103   Объявляет — Unit low = rect.get(orient.get_perpendicular()).low();
104   Объявляет — Unit high = node->rect.get(orient.get_perpendicular()).high();
105   Вызывает nextRect1.set(orient.get_perpendicular(), Interval(low, high))
106   Если (iresult && tresult)
107     Вызывает node->addPath(rectIvl)
108     Объявляет — bool writeOut = true;
110     Цикл — for(typename Node::iterator itr2 = node->begin(); itr2 != node->end(); ++itr2)
111       Объявляет — Interval nodeIvl3 = (*itr2)->rect.get(orient);
113       Если (contains(nodeIvl3, rectIvl, true))
113         Записывает в writeOut значение false
116     Объявляет — Rectangle nextRect2 = Rectangle(rectIvl, rectIvl);
117     Объявляет — Unit low2 = rect.get(orient.get_perpendicular()).low();
118     Объявляет — Unit high2 = node->rect.get(orient.get_perpendicular()).high();
119     Вызывает nextRect2.set(orient.get_perpendicular(), Interval(low2, high2))
120     Если (writeOut)
122       Вызывает outputContainer.push_back(copy_construct<typename cT::value_type, Rectangle>(nextRect2))
123     Иначе
127   Если (itr != node->end() && iresult && tresult)
129     Вызывает stack.push_back(stack_element(node, rect, itr))
130     Записывает в rect значение nextRect1
131     Записывает в node значение *itr
132     Записывает в itr значение node->begin()
133   Иначе
134     Если (!stack.empty())
136       Записывает в node значение stack.back().node
137       Записывает в rect значение stack.back().rect
138       Записывает в itr значение stack.back().itr
139       Вызывает stack.pop_back()
140     Иначе
150     Если (itr != node->end())
151       Операция — ++itr
152       Если (itr != node->end())
154         Вызывает stack.push_back(stack_element(node, rect, itr))
155         Объявляет — Interval rectIvl2 = rect.get(orient);
156         Объявляет — Interval nodeIvl2 = node->rect.get(orient);
157         Вызывает intersect(rectIvl2, nodeIvl2, false)
158         Объявляет — Rectangle nextRect2 = Rectangle(rectIvl2, rectIvl2);
159         Объявляет — Unit low2 = rect.get(orient.get_perpendicular()).low();
160         Объявляет — Unit high2 = node->rect.get(orient.get_perpendicular()).high();
161         Вызывает nextRect2.set(orient.get_perpendicular(), Interval(low2, high2))
162         Записывает в rect значение nextRect2
164         Записывает в node значение *itr
165         Записывает в itr значение node->begin()
94 Условие продолжения — (!stack.empty() || itr != node->end())
```

<a id="sym-1726814"></a>

## boost::polygon::MaxCover::computeDag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 209 · function

```
void boost::polygon::MaxCover::computeDag(iT beginNode,iT endNode,orientation_2d orient,std::size_t size)
```

AST · строки 209–256

```
211 Объявляет — std::vector<EdgeAssociation> leadingEdges;
212 Вызывает leadingEdges.reserve(size)
213 Цикл — for(iT iter = beginNode; iter != endNode; ++iter)
214   Объявляет — Node* nodep = &(*iter);
215   Объявляет — Unit leading = nodep->rect.get(orient.get_perpendicular()).low();
216   Объявляет — Interval rectIvl = nodep->rect.get(orient);
217   Вызывает leadingEdges.push_back(EdgeAssociation(std::pair<Unit, Interval>(leading, rectIvl), nodep))
219 Вызывает polygon_sort(leadingEdges.begin(), leadingEdges.end(), lessEdgeAssociation())
220 Объявляет — typename std::vector<EdgeAssociation>::iterator leadingBegin = leadingEdges.begin();
221 Объявляет — iT trailingBegin = beginNode;
222 Цикл с условием — while(leadingBegin != leadingEdges.end())
223   Объявляет — EdgeAssociation& leadingSegment = (*leadingBegin);
224   Объявляет — Unit trailing = (*trailingBegin).rect.get(orient.get_perpendicular()).high();
225   Объявляет — Interval ivl = (*trailingBegin).rect.get(orient);
226   Объявляет — std::pair<Unit, Interval> trailingSegment(trailing, ivl);
227   Если (leadingSegment.first.first < trailingSegment.first)
228     Операция — ++leadingBegin
229     Переходит к следующей итерации — continue;
231   Если (leadingSegment.first.first > trailingSegment.first)
232     Операция — ++trailingBegin
233     Переходит к следующей итерации — continue;
235   Если (leadingSegment.first.second.high() <= trailingSegment.second.low())
236     Операция — ++leadingBegin
237     Переходит к следующей итерации — continue;
239   Если (trailingSegment.second.high() <= leadingSegment.first.second.low())
240     Операция — ++trailingBegin
241     Переходит к следующей итерации — continue;
244   Вызывает (*trailingBegin).add((*leadingBegin).second)
245   Если (leadingSegment.first.second.high() > trailingSegment.second.high())
246     Операция — ++trailingBegin
247     Переходит к следующей итерации — continue;
249   Если (trailingSegment.second.high() > leadingSegment.first.second.high())
250     Операция — ++leadingBegin
251     Переходит к следующей итерации — continue;
253   Операция — ++leadingBegin
254   Операция — ++trailingBegin
```

<a id="sym-1726815"></a>

## boost::polygon::MaxCover::getMaxCover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/max_cover.hpp, строка 259 · function

```
void boost::polygon::MaxCover::getMaxCover(cT & outputContainer,const std::vector<Rectangle> & rects,orientation_2d orient)
```

AST · строки 259–275

```
261 Если (rects.empty())
261   Завершает вызов без значения
262 Объявляет — std::vector<Node> nodes;
264 Если (rects.size() == 1)
265   Вызывает outputContainer.push_back(copy_construct<typename cT::value_type, Rectangle>(rects[0]))
266   Завершает вызов без значения
268 Вызывает nodes.reserve(rects.size())
269 Цикл — for(std::size_t i = 0; i < rects.size(); ++i)
269   Вызывает nodes.push_back(Node(rects[i]))
271 Вызывает computeDag(nodes.begin(), nodes.end(), orient, nodes.size())
272 Цикл — for(std::size_t i = 0; i < nodes.size(); ++i)
273   Вызывает getMaxCover(outputContainer, &(nodes[i]), orient)
```

<a id="sym-1726816"></a>

## boost::polygon::detail::minkowski_offset::convolve_two_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/minkowski.hpp, строка 17 · function

```
void boost::polygon::detail::minkowski_offset::convolve_two_segments(std::vector<point> & figure,const edge & a,const edge & b)
```

AST · строки 17–27

```
18 Вызывает figure.clear()
19 Вызывает figure.push_back(point(a.first))
20 Вызывает figure.push_back(point(a.first))
21 Вызывает figure.push_back(point(a.second))
22 Вызывает figure.push_back(point(a.second))
23 Вызывает convolve(figure[0], b.second)
24 Вызывает convolve(figure[1], b.first)
25 Вызывает convolve(figure[2], b.first)
26 Вызывает convolve(figure[3], b.second)
```

<a id="sym-1726817"></a>

## boost::polygon::detail::minkowski_offset::convolve_two_point_sequences

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/minkowski.hpp, строка 30 · function

```
void boost::polygon::detail::minkowski_offset::convolve_two_point_sequences(polygon_set & result,itrT1 ab,itrT1 ae,itrT2 bb,itrT2 be)
```

AST · строки 30–51

```
31 Если (ab == ae || bb == be)
32   Завершает вызов без значения
33 Объявляет — point first_a = *ab;
34 Объявляет — point prev_a = *ab;
35 Объявляет — std::vector<point> vec;
36 Объявляет — polygon poly;
37 Операция — ++ab
38 Цикл — for( ; ab != ae; ++ab)
39   Объявляет — point first_b = *bb;
40   Объявляет — point prev_b = *bb;
41   Объявляет — itrT2 tmpb = bb;
42   Операция — ++tmpb
43   Цикл — for( ; tmpb != be; ++tmpb)
44     Вызывает convolve_two_segments(vec, std::make_pair(prev_b, *tmpb), std::make_pair(prev_a, *ab))
45     Вызывает set_points(poly, vec.begin(), vec.end())
46     Вызывает result.insert(poly)
47     Записывает в prev_b значение *tmpb
49   Записывает в prev_a значение *ab
```

<a id="sym-1726818"></a>

## boost::polygon::detail::minkowski_offset::convolve_point_sequence_with_polygons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/minkowski.hpp, строка 54 · function

```
void boost::polygon::detail::minkowski_offset::convolve_point_sequence_with_polygons(polygon_set & result,itrT b,itrT e,const std::vector<polygon> & polygons)
```

AST · строки 54–62

```
55 Цикл — for(std::size_t i = 0; i < polygons.size(); ++i)
56   Вызывает convolve_two_point_sequences(result, b, e, begin_points(polygons[i]), end_points(polygons[i]))
57   Цикл — for(typename polygon_with_holes_traits<polygon>::iterator_holes_type itrh = begin_holes(polygons[i]); itrh != end_holes(polygons[i]); ++itrh)
59     Вызывает convolve_two_point_sequences(result, b, e, begin_points(*itrh), end_points(*itrh))
```

<a id="sym-1726819"></a>

## boost::polygon::detail::minkowski_offset::convolve_two_polygon_sets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/minkowski.hpp, строка 64 · function

```
void boost::polygon::detail::minkowski_offset::convolve_two_polygon_sets(polygon_set & result,const polygon_set & a,const polygon_set & b)
```

AST · строки 64–85

```
65 Вызывает result.clear()
66 Объявляет — std::vector<polygon> a_polygons;
67 Объявляет — std::vector<polygon> b_polygons;
68 Вызывает a.get(a_polygons)
69 Вызывает b.get(b_polygons)
70 Цикл — for(std::size_t ai = 0; ai < a_polygons.size(); ++ai)
71   Вызывает convolve_point_sequence_with_polygons(result, begin_points(a_polygons[ai]), end_points(a_polygons[ai]), b_polygons)
73   Цикл — for(typename polygon_with_holes_traits<polygon>::iterator_holes_type itrh = begin_holes(a_polygons[ai]); itrh != end_holes(a_polygons[ai]); ++itrh)
75     Вызывает convolve_point_sequence_with_polygons(result, begin_points(*itrh), end_points(*itrh), b_polygons)
78   Цикл — for(std::size_t bi = 0; bi < b_polygons.size(); ++bi)
79     Объявляет — polygon tmp_poly = a_polygons[ai];
80     Вызывает result.insert(convolve(tmp_poly, *(begin_points(b_polygons[bi]))))
81     Записывает в tmp_poly значение b_polygons[bi]
82     Вызывает result.insert(convolve(tmp_poly, *(begin_points(a_polygons[ai]))))
```

<a id="sym-1726820"></a>

## boost::polygon::polygon_set_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/minkowski.hpp, строка 91 · function

```
polygon_set_data<T> & boost::polygon::polygon_set_data::resize(coordinate_type resizing,bool corner_fill_arc,unsigned int num_circle_segments)
```

AST · строки 91–129

```
92 Объявляет — using namespace ::boost::polygon::operators;
93 Если (!corner_fill_arc)
94   Если (resizing < 0)
95     Возвращает shrink(-resizing)
96   Если (resizing > 0)
97     Возвращает bloat(resizing)
98   Возвращает *this
100 Если (resizing == 0)
100   Возвращает *this
101 Если (empty())
101   Возвращает *this
102 Если (num_circle_segments < 3)
102   Записывает в num_circle_segments значение 4
103 Объявляет — rectangle_data<coordinate_type> rect;
104 Вызывает extents(rect)
105 Если (resizing < 0)
106   Вызывает ::boost::polygon::bloat(rect, 10)
107   Записывает в (*this) значение rect - (*this)
112 Объявляет — std::vector<point_data<coordinate_type> > circle;
113 Объявляет — point_data<double> center(0.0, 0.0), start(0.0, (double)resizing);
114 Вызывает make_arc(circle, start, start, center, std::abs((double)resizing), num_circle_segments)
116 Объявляет — polygon_data<coordinate_type> poly;
117 Вызывает set_points(poly, circle.begin(), circle.end())
118 Объявляет — polygon_set_data<coordinate_type> offset_set;
119 Обновляет offset_set операцией += с poly
120 Объявляет — polygon_set_data<coordinate_type> result;
121 Вызывает detail::minkowski_offset<coordinate_type>::convolve_two_polygon_sets (result, *this, offset_set)
123 Если (resizing < 0)
124   Записывает в result значение result & rect
125   Записывает в result значение result ^ rect
127 Записывает в *this значение result
128 Возвращает *this
```

<a id="sym-1726821"></a>

## boost::polygon::polygon_45_formation::PolyLine45::PolyLine45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 39 · function

```
boost::polygon::polygon_45_formation::PolyLine45::PolyLine45()
```

AST · строки 39–39

```
39 Инициализирует — : points()
39 Пустое тело функции.
```

<a id="sym-1726822"></a>

## boost::polygon::polygon_45_formation::PolyLine45::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 44 · function

```
PolyLine45 & boost::polygon::polygon_45_formation::PolyLine45::set(iT inputBegin,iT inputEnd)
```

Границы Ctags · строки 44–51

```
45 Вызывает points.clear()
46 Цикл с условием — while(inputBegin != inputEnd)
47   Вызывает points.insert(points.end(), *inputBegin)
48   Операция — ++inputBegin
50 Возвращает *this
```

<a id="sym-1726823"></a>

## boost::polygon::polygon_45_formation::PolyLine45::PolyLine45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 54 · function

```
boost::polygon::polygon_45_formation::PolyLine45::PolyLine45(const PolyLine45 & that)
```

AST · строки 54–54

```
54 Инициализирует — : points(that.points)
54 Пустое тело функции.
```

<a id="sym-1726824"></a>

## boost::polygon::polygon_45_formation::PolyLine45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 57 · function

```
PolyLine45 & boost::polygon::polygon_45_formation::PolyLine45::operator =(const PolyLine45 & that)
```

Границы Ctags · строки 57–60

```
58 Записывает в points значение that.points
59 Возвращает *this
```

<a id="sym-1726825"></a>

## boost::polygon::polygon_45_formation::PolyLine45::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 63 · function

```
iterator boost::polygon::polygon_45_formation::PolyLine45::begin() const
```

Возвращает результат points.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает points.begin()
```

<a id="sym-1726826"></a>

## boost::polygon::polygon_45_formation::PolyLine45::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 66 · function

```
iterator boost::polygon::polygon_45_formation::PolyLine45::end() const
```

Возвращает результат points.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает points.end()
```

<a id="sym-1726827"></a>

## boost::polygon::polygon_45_formation::PolyLine45::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 68 · function

```
std::size_t boost::polygon::polygon_45_formation::PolyLine45::size() const
```

Возвращает результат points.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает points.size()
```

<a id="sym-1726828"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 94 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45()
```

AST · строки 94–94

```
94 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), head_(0)
94 Пустое тело функции.
```

<a id="sym-1726829"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 97 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45(const Vertex45 & vertex,ActiveTail45 * otherTailp=0)
```

AST · строки 97–105

```
97 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), head_(0)
99 Записывает в tailp_ значение new PolyLine45
100 Вызывает tailp_->points.push_back(vertex.pt)
101 Объявляет — bool headArray[4] = {false, true, true, true};
102 Объявляет — bool inverted = vertex.count == -1;
103 Записывает в head_ значение headArray[vertex.rise+1] ^ inverted
104 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1726830"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 107 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45(Point point,ActiveTail45 * otherTailp,bool head=true)
```

AST · строки 107–114

```
107 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), head_(0)
109 Записывает в tailp_ значение new PolyLine45
110 Вызывает tailp_->points.push_back(point)
111 Записывает в head_ значение head
112 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1726831"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 115 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45(ActiveTail45 * otherTailp)
```

AST · строки 115–119

```
115 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), head_(0)
117 Записывает в tailp_ значение otherTailp->tailp_
118 Записывает в otherTailp_ значение otherTailp
```

<a id="sym-1726832"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 122 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::ActiveTail45(const ActiveTail45 & that)
```

AST · строки 122–123

```
122 Инициализирует — : tailp_(0), otherTailp_(0), holesList_(), head_(0)
123 Записывает в (*this) значение that
```

<a id="sym-1726833"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::~ActiveTail45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 126 · function

```
boost::polygon::polygon_45_formation::ActiveTail45::~ActiveTail45()
```

Передаёт управление destroyContents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает destroyContents()
```

<a id="sym-1726834"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 131 · function

```
ActiveTail45 & boost::polygon::polygon_45_formation::ActiveTail45::operator =(const ActiveTail45 & that)
```

Границы Ctags · строки 131–137

```
132 Записывает в tailp_ значение new PolyLine45(*(that.tailp_))
133 Записывает в head_ значение that.head_
134 Записывает в otherTailp_ значение that.otherTailp_
135 Записывает в holesList_ значение that.holesList_
136 Возвращает *this
```

<a id="sym-1726835"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 140 · function

```
bool boost::polygon::polygon_45_formation::ActiveTail45::operator ==(const ActiveTail45 & b) const
```

AST · строки 140–142

```
141 Возвращает tailp_ == b.tailp_ && head_ == b.head_
```

<a id="sym-1726836"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::getTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 147 · function

```
PolyLine45 * boost::polygon::polygon_45_formation::ActiveTail45::getTail() const
```

AST · строки 147–147

```
147 Возвращает tailp_
```

<a id="sym-1726837"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::getOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 152 · function

```
PolyLine45 * boost::polygon::polygon_45_formation::ActiveTail45::getOtherTail() const
```

AST · строки 152–152

```
152 Возвращает otherTailp_->tailp_
```

<a id="sym-1726838"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::getOtherActiveTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 157 · function

```
ActiveTail45 * boost::polygon::polygon_45_formation::ActiveTail45::getOtherActiveTail() const
```

AST · строки 157–157

```
157 Возвращает otherTailp_
```

<a id="sym-1726839"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::isOtherTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 162 · function

```
bool boost::polygon::polygon_45_formation::ActiveTail45::isOtherTail(const ActiveTail45 & b) const
```

AST · строки 162–162

```
162 Возвращает &b == otherTailp_
```

<a id="sym-1726840"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::updateTail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 167 · function

```
ActiveTail45 & boost::polygon::polygon_45_formation::ActiveTail45::updateTail(PolyLine45 * newTail)
```

Границы Ctags · строки 167–167

```
167 Записывает в tailp_ значение newTail
167 Возвращает *this
```

<a id="sym-1726841"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 169 · function

```
bool boost::polygon::polygon_45_formation::ActiveTail45::join(ActiveTail45 * tail)
```

AST · строки 169–203

```
170 Если (tail == otherTailp_)
172   Возвращает false
174 Если (tail->head_ == head_)
176   Возвращает false
178 Если (!tailp_)
180   Возвращает false
182 Если (!(otherTailp_->head_))
183   Вызывает otherTailp_->copyHoles(*tail)
184   Вызывает otherTailp_->copyHoles(*this)
185 Иначе
186   Вызывает tail->otherTailp_->copyHoles(*this)
187   Вызывает tail->otherTailp_->copyHoles(*tail)
189 Объявляет — PolyLine45* tail1 = tailp_;
190 Объявляет — PolyLine45* tail2 = tail->tailp_;
191 Если (head_)
191   Вызывает std::swap(tail1, tail2)
192 Вызывает tail1->points.splice(tail1->points.end(), tail2->points)
193 Операция — delete tail2
194 Записывает в otherTailp_->tailp_ значение tail1
195 Записывает в tail->otherTailp_->tailp_ значение tail1
196 Записывает в otherTailp_->otherTailp_ значение tail->otherTailp_
197 Записывает в tail->otherTailp_->otherTailp_ значение otherTailp_
198 Записывает в tailp_ значение 0
199 Записывает в tail->tailp_ значение 0
200 Записывает в tail->otherTailp_ значение 0
201 Записывает в otherTailp_ значение 0
202 Возвращает true
```

<a id="sym-1726842"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::addHole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 208 · function

```
ActiveTail45 * boost::polygon::polygon_45_formation::ActiveTail45::addHole(ActiveTail45 * hole)
```

AST · строки 208–213

```
209 Вызывает holesList_.push_back(hole)
210 Вызывает copyHoles(*hole)
211 Вызывает copyHoles(*(hole->otherTailp_))
212 Возвращает this
```

<a id="sym-1726843"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::getHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 218 · function

```
const std::list<ActiveTail45 * > & boost::polygon::polygon_45_formation::ActiveTail45::getHoles() const
```

Границы Ctags · строки 218–218

```
218 Возвращает holesList_
```

<a id="sym-1726844"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::copyHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 223 · function

```
void boost::polygon::polygon_45_formation::ActiveTail45::copyHoles(ActiveTail45 & that)
```

AST · строки 223–223

```
223 Вызывает holesList_.splice(holesList_.end(), that.holesList_)
```

<a id="sym-1726845"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::solidToRight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 228 · function

```
bool boost::polygon::polygon_45_formation::ActiveTail45::solidToRight() const
```

Возвращает результат применения оператора ! к head_.

AST · строки 228–228

```
228 Возвращает !head_
```

<a id="sym-1726846"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::solidToLeft

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 229 · function

```
bool boost::polygon::polygon_45_formation::ActiveTail45::solidToLeft() const
```

AST · строки 229–229

```
229 Возвращает head_
```

<a id="sym-1726847"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::getPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 234 · function

```
Point boost::polygon::polygon_45_formation::ActiveTail45::getPoint() const
```

AST · строки 234–237

```
235 Если (head_)
235   Возвращает tailp_->points.front()
236 Возвращает tailp_->points.back()
```

<a id="sym-1726848"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::pushPoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 242 · function

```
void boost::polygon::polygon_45_formation::ActiveTail45::pushPoint(Point point)
```

AST · строки 242–292

```
243 Если (head_)
248   Объявляет — typename std::list<Point>::iterator iter = tailp_->points.begin();
249   Если (iter == tailp_->points.end())
250     Вызывает tailp_->points.push_front(point)
251     Завершает вызов без значения
253   Объявляет — Unit firstY = (*iter).y();
254   Объявляет — Unit firstX = (*iter).x();
255   Операция — ++iter
256   Если (iter == tailp_->points.end())
257     Вызывает tailp_->points.push_front(point)
258     Завершает вызов без значения
260   Если ((iter->y() == point.y() && firstY == point.y()) || (iter->x() == point.x() && firstX == point.x()))
262     Операция — --iter
263     Записывает в *iter значение point
264   Иначе
265     Вызывает tailp_->points.push_front(point)
267   Завершает вызов без значения
273 Объявляет — typename std::list<Point>::reverse_iterator iter = tailp_->points.rbegin();
274 Если (iter == tailp_->points.rend())
275   Вызывает tailp_->points.push_back(point)
276   Завершает вызов без значения
278 Объявляет — Unit firstY = (*iter).y();
279 Объявляет — Unit firstX = (*iter).x();
280 Операция — ++iter
281 Если (iter == tailp_->points.rend())
282   Вызывает tailp_->points.push_back(point)
283   Завершает вызов без значения
285 Если ((iter->y() == point.y() && firstY == point.y()) || (iter->x() == point.x() && firstX == point.x()))
287   Операция — --iter
288   Записывает в *iter значение point
289 Иначе
290   Вызывает tailp_->points.push_back(point)
```

<a id="sym-1726849"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::joinChains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 301 · function

```
ActiveTail45 * boost::polygon::polygon_45_formation::ActiveTail45::joinChains(Point point,ActiveTail45 * at1,ActiveTail45 * at2,bool solid,cT & output)
```

AST · строки 301–344

```
303 Если (at1->otherTailp_ == at2)
306   Вызывает at1->pushPoint(point)
307   Вызывает at2->pushPoint(point)
308   Если (solid)
311     Вызывает at1->copyHoles(*(at1->otherTailp_))
316     Операция — typedef typename cT::value_type pType;
317     Вызывает output.push_back(pType())
318     Операция — typedef typename geometry_concept<pType>::type cType;
319     Объявляет — typename PolyLineByConcept<Unit, cType>::type polyData(at1);
320     Вызывает assign(output.back(), polyData)
325     Операция — delete at1->otherTailp_
330     Операция — delete at1
332     Возвращает 0
333   Иначе
335     Возвращает at1
339 Вызывает at1->pushPoint(point)
340 Вызывает at1->join(at2)
341 Операция — delete at1
342 Операция — delete at2
343 Возвращает 0
```

<a id="sym-1726850"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::destroyContents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 346 · function

```
void boost::polygon::polygon_45_formation::ActiveTail45::destroyContents()
```

AST · строки 346–367

```
347 Если (otherTailp_)
349   Если (tailp_)
349     Операция — delete tailp_
350   Записывает в tailp_ значение 0
351   Записывает в otherTailp_->otherTailp_ значение 0
352   Записывает в otherTailp_->tailp_ значение 0
353   Записывает в otherTailp_ значение 0
355 Цикл — for(typename std::list<ActiveTail45*>::iterator itr = holesList_.begin(); itr != holesList_.end(); ++itr)
357   Если (*itr)
358     Если ((*itr)->otherTailp_)
359       Операция — delete (*itr)->otherTailp_
360       Записывает в (*itr)->otherTailp_ значение 0
362     Операция — delete (*itr)
364   Записывает в (*itr) значение 0
366 Вызывает holesList_.clear()
```

<a id="sym-1726851"></a>

## boost::polygon::polygon_45_formation::ActiveTail45::createActiveTail45sAsPair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 373 · function

```
std::pair<ActiveTail45 *,ActiveTail45 * > boost::polygon::polygon_45_formation::ActiveTail45::createActiveTail45sAsPair(Point point,bool solid,ActiveTail45 * phole,bool fractureHoles)
```

AST · строки 373–393

```
375 Объявляет — ActiveTail45* at1 = 0;
376 Объявляет — ActiveTail45* at2 = 0;
377 Если (phole && fractureHoles)
379   Записывает в at1 значение phole
381   Записывает в at2 значение at1->getOtherActiveTail()
382   Вызывает at2->pushPoint(point)
383   Вызывает at1->pushPoint(point)
384 Иначе
385   Записывает в at1 значение new ActiveTail45(point, at2, solid)
386   Записывает в at2 значение new ActiveTail45(at1)
387   Записывает в at1->otherTailp_ значение at2
388   Записывает в at2->head_ значение !solid
389   Если (phole)
390     Вызывает at2->addHole(phole)
392 Возвращает std::pair<ActiveTail45*, ActiveTail45*>(at1, at2)
```

<a id="sym-1726852"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 401 · function

```
boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT()
```

Границы Ctags · строки 401–405

```
405 Записывает в counts[0] значение counts[1] = counts[2] = counts[3] = 0
```

<a id="sym-1726853"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 407 · function

```
boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT(const ct & count1,const ct & count2,const ct & count3,const ct & count4)
```

AST · строки 407–417

```
410 Инициализирует — : counts()
413 Записывает в counts[0] значение count1
414 Записывает в counts[1] значение count2
415 Записывает в counts[2] значение count3
416 Записывает в counts[3] значение count4
```

<a id="sym-1726854"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 418 · function

```
boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT(const Vertex45 & vertex)
```

AST · строки 418–425

```
420 Инициализирует — : counts()
423 Записывает в counts[0] значение counts[1] = counts[2] = counts[3] = 0
424 Обновляет (*this) операцией += с vertex
```

<a id="sym-1726855"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 426 · function

```
boost::polygon::polygon_45_formation::Vertex45CountT::Vertex45CountT(const Vertex45CountT & count)
```

AST · строки 426–432

```
428 Инициализирует — : counts()
431 Записывает в (*this) значение count
```

<a id="sym-1726856"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 433 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CountT::operator ==(const Vertex45CountT & count) const
```

AST · строки 433–438

```
434 Цикл — for(unsigned int i = 0; i < 4; ++i)
435   Если (counts[i] != count.counts[i])
435     Возвращает false
437 Возвращает true
```

<a id="sym-1726857"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 439 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CountT::operator !=(const Vertex45CountT & count) const
```

AST · строки 439–439

```
439 Возвращает !((*this) == count)
```

<a id="sym-1726858"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 440 · function

```
Vertex45CountT & boost::polygon::polygon_45_formation::Vertex45CountT::operator =(ct count)
```

Границы Ctags · строки 440–441

```
441 Записывает в counts[0] значение counts[1] = counts[2] = counts[3] = count
441 Возвращает *this
```

<a id="sym-1726859"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 442 · function

```
Vertex45CountT & boost::polygon::polygon_45_formation::Vertex45CountT::operator =(const Vertex45CountT & count)
```

Границы Ctags · строки 442–447

```
443 Цикл — for(unsigned int i = 0; i < 4; ++i)
444   Записывает в counts[i] значение count.counts[i]
446 Возвращает *this
```

<a id="sym-1726860"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 448 · function

```
ct & boost::polygon::polygon_45_formation::Vertex45CountT::operator [](int index)
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

Границы Ctags · строки 448–448

```
448 Возвращает counts[index]
```

<a id="sym-1726861"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 449 · function

```
ct boost::polygon::polygon_45_formation::Vertex45CountT::operator [](int index) const
```

Возвращает результат индексирования counts значением index. Проверка допустимости индекса внутри оператора [] зависит от типа counts.

AST · строки 449–449

```
449 Возвращает counts[index]
```

<a id="sym-1726862"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 450 · function

```
Vertex45CountT & boost::polygon::polygon_45_formation::Vertex45CountT::operator +=(const Vertex45CountT & count)
```

Границы Ctags · строки 450–455

```
451 Цикл — for(unsigned int i = 0; i < 4; ++i)
452   Обновляет counts[i] операцией += с count.counts[i]
454 Возвращает *this
```

<a id="sym-1726863"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 456 · function

```
Vertex45CountT & boost::polygon::polygon_45_formation::Vertex45CountT::operator -=(const Vertex45CountT & count)
```

Границы Ctags · строки 456–461

```
457 Цикл — for(unsigned int i = 0; i < 4; ++i)
458   Обновляет counts[i] операцией -= с count.counts[i]
460 Возвращает *this
```

<a id="sym-1726864"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 462 · function

```
Vertex45CountT boost::polygon::polygon_45_formation::Vertex45CountT::operator +(const Vertex45CountT & count) const
```

AST · строки 462–464

```
463 Возвращает Vertex45CountT(*this)+=count
```

<a id="sym-1726865"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 465 · function

```
Vertex45CountT boost::polygon::polygon_45_formation::Vertex45CountT::operator -(const Vertex45CountT & count) const
```

AST · строки 465–467

```
466 Возвращает Vertex45CountT(*this)-=count
```

<a id="sym-1726866"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 468 · function

```
Vertex45CountT boost::polygon::polygon_45_formation::Vertex45CountT::invert() const
```

AST · строки 468–470

```
469 Возвращает Vertex45CountT()-=(*this)
```

<a id="sym-1726867"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 471 · function

```
Vertex45CountT & boost::polygon::polygon_45_formation::Vertex45CountT::operator +=(const Vertex45 & element)
```

Границы Ctags · строки 471–473

```
472 Обновляет counts[element.rise+1] операцией += с element.count
472 Возвращает *this
```

<a id="sym-1726868"></a>

## boost::polygon::polygon_45_formation::Vertex45CountT::is_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 474 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CountT::is_45() const
```

AST · строки 474–476

```
475 Возвращает counts[0] != 0 || counts[2] != 0
```

<a id="sym-1726869"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 495 · function

```
boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT()
```

AST · строки 495–495

```
495 Инициализирует — : pt(), count()
495 Пустое тело функции.
```

<a id="sym-1726870"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 496 · function

```
boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT(const Point & point,int riseIn,int countIn)
```

AST · строки 496–498

```
496 Инициализирует — : pt(point), count()
497 Записывает в count[riseIn+1] значение countIn
```

<a id="sym-1726871"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 500 · function

```
boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT(const typename boolean_op_45<Unit>::template Vertex45T<ct2> & vertex)
```

AST · строки 500–502

```
500 Инициализирует — : pt(vertex.pt), count()
501 Записывает в count[vertex.rise+1] значение vertex.count
```

<a id="sym-1726872"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 503 · function

```
boost::polygon::polygon_45_formation::Vertex45CompactT::Vertex45CompactT(const Vertex45CompactT & vertex)
```

AST · строки 503–503

```
503 Инициализирует — : pt(vertex.pt), count(vertex.count)
503 Пустое тело функции.
```

<a id="sym-1726873"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 504 · function

```
Vertex45CompactT & boost::polygon::polygon_45_formation::Vertex45CompactT::operator =(const Vertex45CompactT & vertex)
```

Границы Ctags · строки 504–505

```
505 Записывает в pt значение vertex.pt
505 Записывает в count значение vertex.count
505 Возвращает *this
```

<a id="sym-1726874"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 506 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator ==(const Vertex45CompactT & vertex) const
```

AST · строки 506–507

```
507 Возвращает pt == vertex.pt && count == vertex.count
```

<a id="sym-1726875"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 508 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator !=(const Vertex45CompactT & vertex) const
```

AST · строки 508–508

```
508 Возвращает !((*this) == vertex)
```

<a id="sym-1726876"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 509 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator <(const Vertex45CompactT & vertex) const
```

AST · строки 509–515

```
510 Если (pt.x() < vertex.pt.x())
510   Возвращает true
511 Если (pt.x() == vertex.pt.x())
512   Возвращает pt.y() < vertex.pt.y()
514 Возвращает false
```

<a id="sym-1726877"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 516 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator >(const Vertex45CompactT & vertex) const
```

AST · строки 516–516

```
516 Возвращает vertex < (*this)
```

<a id="sym-1726878"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 517 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator <=(const Vertex45CompactT & vertex) const
```

AST · строки 517–517

```
517 Возвращает !((*this) > vertex)
```

<a id="sym-1726879"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 518 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::operator >=(const Vertex45CompactT & vertex) const
```

AST · строки 518–518

```
518 Возвращает !((*this) < vertex)
```

<a id="sym-1726880"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::haveVertex45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 519 · function

```
bool boost::polygon::polygon_45_formation::Vertex45CompactT::haveVertex45(int index) const
```

Возвращает результат индексирования count значением index. Проверка допустимости индекса внутри оператора [] зависит от типа count.

AST · строки 519–519

```
519 Возвращает count[index]
```

<a id="sym-1726881"></a>

## boost::polygon::polygon_45_formation::Vertex45CompactT::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 520 · function

```
Vertex45T boost::polygon::polygon_45_formation::Vertex45CompactT::operator [](int index) const
```

Возвращает результат Vertex45T с аргументами pt, index-1, count[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–521

```
521 Возвращает Vertex45T(pt, index-1, count[index])
```

<a id="sym-1726882"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 544 · function

```
boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation()
```

AST · строки 544–547

```
544 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(0)
545 Объявляет — lessVertex45 lessElm(&x_, &justBefore_);
546 Записывает в scanData_ значение Polygon45FormationData(lessElm)
```

<a id="sym-1726883"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 548 · function

```
boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation(bool fractureHoles)
```

AST · строки 548–551

```
548 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(fractureHoles)
549 Объявляет — lessVertex45 lessElm(&x_, &justBefore_);
550 Записывает в scanData_ значение Polygon45FormationData(lessElm)
```

<a id="sym-1726884"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 552 · function

```
boost::polygon::polygon_45_formation::Polygon45Formation::Polygon45Formation(const Polygon45Formation & that)
```

AST · строки 552–553

```
552 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false), fractureHoles_(0)
553 Записывает в (*this) значение that
```

<a id="sym-1726885"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 554 · function

```
Polygon45Formation & boost::polygon::polygon_45_formation::Polygon45Formation::operator =(const Polygon45Formation & that)
```

Границы Ctags · строки 554–564

```
555 Записывает в x_ значение that.x_
556 Записывает в justBefore_ значение that.justBefore_
557 Записывает в fractureHoles_ значение that.fractureHoles_
558 Объявляет — lessVertex45 lessElm(&x_, &justBefore_);
559 Записывает в scanData_ значение Polygon45FormationData(lessElm)
560 Цикл — for(const_iterator itr = that.scanData_.begin(); itr != that.scanData_.end(); ++itr)
561   Вызывает scanData_.insert(scanData_.end(), *itr)
563 Возвращает *this
```

<a id="sym-1726886"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 571 · function

```
void boost::polygon::polygon_45_formation::Polygon45Formation::scan(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 571–581

```
573 Цикл с условием — while(inputBegin != inputEnd)
575   Записывает в x_ значение (*inputBegin).pt.x()
579   Записывает в inputBegin значение processEvent_(output, inputBegin, inputEnd)
```

<a id="sym-1726887"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::processPoint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 586 · function

```
std::pair<int,ActiveTail45 * > boost::polygon::polygon_45_formation::Polygon45Formation::processPoint_(cT & output,cT2 & elements,Point point,Vertex45Count & counts,ActiveTail45 ** tails,Vertex45Count & incoming)
```

AST · строки 586–772

```
598 Объявляет — ActiveTail45* returnValue = 0;
599 Объявляет — int returnCount = 0;
600 Цикл — for(int i = 0; i < 3; ++i)
602   Если (counts[i] == -1)
604     Цикл — for(int j = i + 1; j < 4; ++j)
606       Если (counts[j])
607         Если (counts[j] == 1)
610           Вызывает ActiveTail45::joinChains(point, tails[i], tails[j], true, output)
611           Записывает в counts[i] значение 0
612           Записывает в counts[j] значение 0
613           Записывает в tails[i] значение 0
614           Записывает в tails[j] значение 0
616         Выходит из ближайшего цикла или switch — break;
623 Цикл — for(int i = 0; i < 3; ++i)
625   Если (incoming[i] == 1)
627     Цикл — for(int j = i + 1; j < 4; ++j)
629       Если (incoming[j])
630         Если (incoming[j] == -1)
633           Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(point, true, 0, fractureHoles_ != 0);
637           Если (j == 3)
639             Записывает в returnValue значение tailPair.first
640             Записывает в returnCount значение 1
641           Иначе
642             Объявляет — Vertex45 vertex(point, i -1, incoming[i]);
644             Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, -1), tailPair.first))
647           Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, i -1, 1), tailPair.second))
648           Записывает в incoming[i] значение 0
649           Записывает в incoming[j] значение 0
651         Выходит из ближайшего цикла или switch — break;
662 Цикл — for(int i = 0; i < 4; ++i)
664   Если (counts[i] != 0)
665     Если (counts[i] == 1)
667       Цикл — for(int j = 3; j >= 0; --j)
668         Если (incoming[j] != 0)
669           Если (incoming[j] == 1)
673             Вызывает tails[i]->pushPoint(point)
675             Если (j == 3)
676               Записывает в returnValue значение tails[i]
677               Записывает в returnCount значение -1
678             Иначе
679               Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tails[i]))
681             Записывает в tails[i] значение 0
682             Записывает в counts[i] значение 0
683             Записывает в incoming[j] значение 0
685           Выходит из ближайшего цикла или switch — break;
689     Выходит из ближайшего цикла или switch — break;
694 Цикл — for(int i = 3; i >= 0; --i)
695   Если (counts[i] != 0)
696     Если (counts[i] == -1)
697       Цикл — for(int j = 0; j < 4; ++j)
698         Если (incoming[j] != 0)
699           Если (incoming[j] == -1)
702             Вызывает tails[i]->pushPoint(point)
703             Если (j == 3)
704               Записывает в returnValue значение tails[i]
705               Записывает в returnCount значение 1
706             Иначе
708               Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tails[i]))
710             Записывает в tails[i] значение 0
711             Записывает в counts[i] значение 0
712             Записывает в incoming[j] значение 0
714           Выходит из ближайшего цикла или switch — break;
718     Выходит из ближайшего цикла или switch — break;
725 Цикл — for(int i = 0; i < 3; ++i)
726   Если (counts[i] != 0)
727     Цикл — for(int j = i+1; j < 4; ++j)
728       Если (counts[j] != 0)
731         Записывает в returnValue значение ActiveTail45::joinChains(point, tails[i], tails[j], false, output)
732         Записывает в tails[i] значение 0
733         Записывает в tails[j] значение 0
734         Записывает в counts[i] значение 0
735         Записывает в counts[j] значение 0
736         Выходит из ближайшего цикла или switch — break;
739     Выходит из ближайшего цикла или switch — break;
743 Цикл — for(int i = 0; i < 3; ++i)
744   Если (incoming[i] != 0)
745     Цикл — for(int j = i+1; j < 4; ++j)
746       Если (incoming[j] != 0)
749         Объявляет — ActiveTail45* holep = 0;
750         Если (counts[3] == 0)
750           Записывает в holep значение tails[3]
751         Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(point, false, holep, fractureHoles_ != 0);
753         Если (j == 3)
754           Записывает в returnValue значение tailPair.first
755           Записывает в returnCount значение -1
756         Иначе
758           Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tailPair.first))
761         Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, i -1, incoming[i]), tailPair.second))
762         Записывает в incoming[i] значение 0
763         Записывает в incoming[j] значение 0
764         Выходит из ближайшего цикла или switch — break;
767     Выходит из ближайшего цикла или switch — break;
771 Возвращает std::pair<int, ActiveTail45*>(returnCount, returnValue)
```

<a id="sym-1726888"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::processEvent_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 775 · function

```
iT boost::polygon::polygon_45_formation::Polygon45Formation::processEvent_(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 775–882

```
777 Записывает в justBefore_ значение true
781 Объявляет — ActiveTail45* verticalTail = 0;
782 Объявляет — int verticalCount = 0;
783 Объявляет — iT currentIter = inputBegin;
784 Объявляет — std::vector<iterator> elementIters;
785 Объявляет — std::vector<std::pair<Vertex45, ActiveTail45*> > elements;
786 Цикл с условием — while(currentIter != inputEnd && currentIter->pt.x() == x_)
788   Объявляет — Unit currentY = (*currentIter).pt.y();
789   Объявляет — iterator iter = lookUp_(currentY);
791   Объявляет — Vertex45Count counts;
792   Объявляет — ActiveTail45* tails[4] = {0, 0, 0, verticalTail};
794   Цикл с условием — while(iter != scanData_.end() && iter->first.evalAtX(x_) == currentY)
797     Вызывает elementIters.push_back(iter)
798     Объявляет — int index = iter->first.rise + 1;
800     Записывает в counts[index] значение iter->first.count
801     Записывает в tails[index] значение iter->second
802     Операция — ++iter
805   Объявляет — Vertex45Count incoming;
807   Тело цикла — do
809     Объявляет — Vertex45Compact currentVertex(*currentIter);
810     Обновляет incoming операцией += с currentVertex.count
811     Операция — ++currentIter
807   Условие продолжения — (currentIter != inputEnd && currentIter->pt.y() == currentY && currentIter->pt.x() == x_)
825   Если (verticalTail)
826     Записывает в counts[3] значение -verticalCount
828   Обновляет incoming[3] операцией *= с -1
829   Цикл — for(unsigned int i = 0; i < 4; ++i)
829     Обновляет incoming[i] операцией += с counts[i]
831   Объявляет — std::pair<int, ActiveTail45*> result = processPoint_(output, elements, Point(x_, currentY), counts, tails, incoming);
832   Записывает в verticalCount значение result.first
833   Записывает в verticalTail значение result.second
836   Если (verticalTail && !verticalCount)
840     Если (currentIter == inputEnd || currentIter->pt.x() != x_ || currentIter->pt.y() >= iter->first.evalAtX(x_))
844       Если (fractureHoles_)
847         Объявляет — ActiveTail45* at = iter->second;
848         Объявляет — Point point(x_, iter->first.evalAtX(x_));
849         Вызывает verticalTail->getOtherActiveTail()->pushPoint(point)
850         Записывает в iter->second значение verticalTail->getOtherActiveTail()
851         Вызывает at->pushPoint(point)
852         Вызывает verticalTail->join(at)
853         Операция — delete at
854         Операция — delete verticalTail
855         Записывает в verticalTail значение 0
856       Иначе
858         Вызывает iter->second->addHole(verticalTail)
859         Записывает в verticalTail значение 0
866 Цикл — for(typename std::vector<iterator>::iterator iter = elementIters.begin(); iter != elementIters.end(); ++iter)
869   Вызывает scanData_.erase(*iter)
872 Записывает в justBefore_ значение false
875 Цикл — for(typename std::vector<std::pair<Vertex45, ActiveTail45*> >::iterator iter = elements.begin(); iter != elements.end(); ++iter)
878   Вызывает scanData_.insert(scanData_.end(), *iter)
881 Возвращает currentIter
```

<a id="sym-1726889"></a>

## boost::polygon::polygon_45_formation::Polygon45Formation::lookUp_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 884 · function

```
iterator boost::polygon::polygon_45_formation::Polygon45Formation::lookUp_(Unit y)
```

AST · строки 884–887

```
886 Возвращает scanData_.lower_bound(Vertex45(Point(x_, y), -1+2*justBefore_, 0))
```

<a id="sym-1726890"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationRect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 892 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationRect(stream_type & stdcout)
```

AST · строки 892–913

```
893 Операция — stdcout << "testing polygon formation\n"
894 Объявляет — Polygon45Formation pf(true);
895 Объявляет — std::vector<Polygon45> polys;
896 Объявляет — std::vector<Vertex45> data;
897 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
898 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
899 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
900 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
901 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
902 Вызывает data.push_back(Vertex45(Point(10, 0), 2, -1))
903 Вызывает data.push_back(Vertex45(Point(10, 10), 2, 1))
904 Вызывает data.push_back(Vertex45(Point(10, 10), 0, 1))
905 Вызывает polygon_sort(data.begin(), data.end())
906 Вызывает pf.scan(polys, data.begin(), data.end())
907 Операция — stdcout << "result size: " << polys.size() << "\n"
908 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
909   Операция — stdcout << polys[i] << "\n"
911 Операция — stdcout << "done testing polygon formation\n"
912 Возвращает true
```

<a id="sym-1726891"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationP1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 916 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationP1(stream_type & stdcout)
```

AST · строки 916–937

```
917 Операция — stdcout << "testing polygon formation\n"
918 Объявляет — Polygon45Formation pf(true);
919 Объявляет — std::vector<Polygon45> polys;
920 Объявляет — std::vector<Vertex45> data;
921 Вызывает data.push_back(Vertex45(Point(0, 0), 1, 1))
922 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
923 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
924 Вызывает data.push_back(Vertex45(Point(0, 10), 1, -1))
925 Вызывает data.push_back(Vertex45(Point(10, 10), 1, -1))
926 Вызывает data.push_back(Vertex45(Point(10, 10), 2, -1))
927 Вызывает data.push_back(Vertex45(Point(10, 20), 2, 1))
928 Вызывает data.push_back(Vertex45(Point(10, 20), 1, 1))
929 Вызывает polygon_sort(data.begin(), data.end())
930 Вызывает pf.scan(polys, data.begin(), data.end())
931 Операция — stdcout << "result size: " << polys.size() << "\n"
932 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
933   Операция — stdcout << polys[i] << "\n"
935 Операция — stdcout << "done testing polygon formation\n"
936 Возвращает true
```

<a id="sym-1726892"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationP2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 941 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationP2(stream_type & stdcout)
```

AST · строки 941–962

```
942 Операция — stdcout << "testing polygon formation\n"
943 Объявляет — Polygon45Formation pf(true);
944 Объявляет — std::vector<Polygon45> polys;
945 Объявляет — std::vector<Vertex45> data;
946 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
947 Вызывает data.push_back(Vertex45(Point(0, 0), 1, -1))
948 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
949 Вызывает data.push_back(Vertex45(Point(10, 0), 1, 1))
950 Вызывает data.push_back(Vertex45(Point(10, 10), 1, 1))
951 Вызывает data.push_back(Vertex45(Point(10, 10), 0, -1))
952 Вызывает data.push_back(Vertex45(Point(20, 10), 1, -1))
953 Вызывает data.push_back(Vertex45(Point(20, 10), 0, 1))
954 Вызывает polygon_sort(data.begin(), data.end())
955 Вызывает pf.scan(polys, data.begin(), data.end())
956 Операция — stdcout << "result size: " << polys.size() << "\n"
957 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
958   Операция — stdcout << polys[i] << "\n"
960 Операция — stdcout << "done testing polygon formation\n"
961 Возвращает true
```

<a id="sym-1726893"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationStar1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 966 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationStar1(stream_type & stdcout)
```

AST · строки 966–1027

```
967 Операция — stdcout << "testing polygon formation\n"
968 Объявляет — Polygon45Formation pf(true);
969 Объявляет — std::vector<Polygon45> polys;
970 Объявляет — std::vector<Vertex45> data;
972 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
974 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
976 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
978 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
980 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
982 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
984 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
986 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
988 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
990 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
992 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
994 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
996 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
998 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
1000 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
1002 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
1004 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
1006 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
1008 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
1010 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
1012 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
1014 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
1016 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
1018 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
1019 Вызывает polygon_sort(data.begin(), data.end())
1020 Вызывает pf.scan(polys, data.begin(), data.end())
1021 Операция — stdcout << "result size: " << polys.size() << "\n"
1022 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1023   Операция — stdcout << polys[i] << "\n"
1025 Операция — stdcout << "done testing polygon formation\n"
1026 Возвращает true
```

<a id="sym-1726894"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationStar2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1030 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationStar2(stream_type & stdcout)
```

AST · строки 1030–1060

```
1031 Операция — stdcout << "testing polygon formation\n"
1032 Объявляет — Polygon45Formation pf(true);
1033 Объявляет — std::vector<Polygon45> polys;
1034 Объявляет — Scan45 scan45;
1035 Объявляет — std::vector<Vertex45 > result;
1036 Объявляет — std::vector<Scan45Vertex> vertices;
1038 Объявляет — Count2 count(1, 0);
1039 Объявляет — Count2 ncount(-1, 0);
1040 Вызывает vertices.push_back(Scan45Vertex(Point(0,4), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1041 Вызывает vertices.push_back(Scan45Vertex(Point(16,4), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1042 Вызывает vertices.push_back(Scan45Vertex(Point(8,12), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1043 Записывает в count значение Count2(0, 1)
1044 Записывает в ncount значение count.invert()
1045 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1046 Вызывает vertices.push_back(Scan45Vertex(Point(16,8), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1047 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1048 Вызывает sortScan45Vector(vertices)
1049 Операция — stdcout << "scanning\n"
1050 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1052 Вызывает polygon_sort(result.begin(), result.end())
1053 Вызывает pf.scan(polys, result.begin(), result.end())
1054 Операция — stdcout << "result size: " << polys.size() << "\n"
1055 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1056   Операция — stdcout << polys[i] << "\n"
1058 Операция — stdcout << "done testing polygon formation\n"
1059 Возвращает true
```

<a id="sym-1726895"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationStarHole1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1063 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationStarHole1(stream_type & stdcout)
```

AST · строки 1063–1132

```
1064 Операция — stdcout << "testing polygon formation\n"
1065 Объявляет — Polygon45Formation pf(true);
1066 Объявляет — std::vector<Polygon45> polys;
1067 Объявляет — std::vector<Vertex45> data;
1069 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
1071 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
1073 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
1075 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
1077 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
1079 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
1081 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
1083 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
1085 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
1087 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
1089 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
1091 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
1093 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
1095 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
1097 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
1099 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
1101 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
1103 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
1105 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
1107 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
1109 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
1111 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
1113 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
1115 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
1117 Вызывает data.push_back(Vertex45(Point(6, 4), 1, -1))
1118 Вызывает data.push_back(Vertex45(Point(6, 4), 2, -1))
1119 Вызывает data.push_back(Vertex45(Point(6, 8), -1, 1))
1120 Вызывает data.push_back(Vertex45(Point(6, 8), 2, 1))
1121 Вызывает data.push_back(Vertex45(Point(8, 6), -1, -1))
1122 Вызывает data.push_back(Vertex45(Point(8, 6), 1, 1))
1124 Вызывает polygon_sort(data.begin(), data.end())
1125 Вызывает pf.scan(polys, data.begin(), data.end())
1126 Операция — stdcout << "result size: " << polys.size() << "\n"
1127 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1128   Операция — stdcout << polys[i] << "\n"
1130 Операция — stdcout << "done testing polygon formation\n"
1131 Возвращает true
```

<a id="sym-1726896"></a>

## boost::polygon::polygon_45_formation::testPolygon45FormationStarHole2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1135 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45FormationStarHole2(stream_type & stdcout)
```

AST · строки 1135–1204

```
1136 Операция — stdcout << "testing polygon formation\n"
1137 Объявляет — Polygon45Formation pf(false);
1138 Объявляет — std::vector<Polygon45WithHoles> polys;
1139 Объявляет — std::vector<Vertex45> data;
1141 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
1143 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
1145 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
1147 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
1149 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
1151 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
1153 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
1155 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
1157 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
1159 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
1161 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
1163 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
1165 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
1167 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
1169 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
1171 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
1173 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
1175 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
1177 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
1179 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
1181 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
1183 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
1185 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
1187 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
1189 Вызывает data.push_back(Vertex45(Point(6, 4), 1, -1))
1190 Вызывает data.push_back(Vertex45(Point(6, 4), 2, -1))
1191 Вызывает data.push_back(Vertex45(Point(6, 12), -1, 1))
1192 Вызывает data.push_back(Vertex45(Point(6, 12), 2, 1))
1193 Вызывает data.push_back(Vertex45(Point(10, 8), -1, -1))
1194 Вызывает data.push_back(Vertex45(Point(10, 8), 1, 1))
1196 Вызывает polygon_sort(data.begin(), data.end())
1197 Вызывает pf.scan(polys, data.begin(), data.end())
1198 Операция — stdcout << "result size: " << polys.size() << "\n"
1199 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1200   Операция — stdcout << polys[i] << "\n"
1202 Операция — stdcout << "done testing polygon formation\n"
1203 Возвращает true
```

<a id="sym-1726897"></a>

## boost::polygon::polygon_45_formation::testPolygon45Formation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1207 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45Formation(stream_type & stdcout)
```

AST · строки 1207–1248

```
1208 Операция — stdcout << "testing polygon formation\n"
1209 Объявляет — Polygon45Formation pf(false);
1210 Объявляет — std::vector<Polygon45WithHoles> polys;
1211 Объявляет — std::vector<Vertex45> data;
1213 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1214 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1215 Вызывает data.push_back(Vertex45(Point(0, 100), 2, -1))
1216 Вызывает data.push_back(Vertex45(Point(0, 100), 0, -1))
1217 Вызывает data.push_back(Vertex45(Point(100, 0), 0, -1))
1218 Вызывает data.push_back(Vertex45(Point(100, 0), 2, -1))
1219 Вызывает data.push_back(Vertex45(Point(100, 100), 2, 1))
1220 Вызывает data.push_back(Vertex45(Point(100, 100), 0, 1))
1222 Вызывает data.push_back(Vertex45(Point(2, 2), 0, -1))
1223 Вызывает data.push_back(Vertex45(Point(2, 2), 2, -1))
1224 Вызывает data.push_back(Vertex45(Point(2, 10), 2, 1))
1225 Вызывает data.push_back(Vertex45(Point(2, 10), 0, 1))
1226 Вызывает data.push_back(Vertex45(Point(10, 2), 0, 1))
1227 Вызывает data.push_back(Vertex45(Point(10, 2), 2, 1))
1228 Вызывает data.push_back(Vertex45(Point(10, 10), 2, -1))
1229 Вызывает data.push_back(Vertex45(Point(10, 10), 0, -1))
1231 Вызывает data.push_back(Vertex45(Point(2, 12), 0, -1))
1232 Вызывает data.push_back(Vertex45(Point(2, 12), 2, -1))
1233 Вызывает data.push_back(Vertex45(Point(2, 22), 2, 1))
1234 Вызывает data.push_back(Vertex45(Point(2, 22), 0, 1))
1235 Вызывает data.push_back(Vertex45(Point(10, 12), 0, 1))
1236 Вызывает data.push_back(Vertex45(Point(10, 12), 2, 1))
1237 Вызывает data.push_back(Vertex45(Point(10, 22), 2, -1))
1238 Вызывает data.push_back(Vertex45(Point(10, 22), 0, -1))
1240 Вызывает polygon_sort(data.begin(), data.end())
1241 Вызывает pf.scan(polys, data.begin(), data.end())
1242 Операция — stdcout << "result size: " << polys.size() << "\n"
1243 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1244   Операция — stdcout << polys[i] << "\n"
1246 Операция — stdcout << "done testing polygon formation\n"
1247 Возвращает true
```

<a id="sym-1726898"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::Polygon45Tiling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1263 · function

```
boost::polygon::polygon_45_formation::Polygon45Tiling::Polygon45Tiling()
```

AST · строки 1263–1266

```
1263 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false)
1264 Объявляет — lessVertex45 lessElm(&x_, &justBefore_);
1265 Записывает в scanData_ значение Polygon45FormationData(lessElm)
```

<a id="sym-1726899"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::Polygon45Tiling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1267 · function

```
boost::polygon::polygon_45_formation::Polygon45Tiling::Polygon45Tiling(const Polygon45Tiling & that)
```

AST · строки 1267–1268

```
1267 Инициализирует — : scanData_(), x_((std::numeric_limits<Unit>::min)()), justBefore_(false)
1268 Записывает в (*this) значение that
```

<a id="sym-1726900"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1269 · function

```
Polygon45Tiling & boost::polygon::polygon_45_formation::Polygon45Tiling::operator =(const Polygon45Tiling & that)
```

Границы Ctags · строки 1269–1278

```
1270 Записывает в x_ значение that.x_
1271 Записывает в justBefore_ значение that.justBefore_
1272 Объявляет — lessVertex45 lessElm(&x_, &justBefore_);
1273 Записывает в scanData_ значение Polygon45FormationData(lessElm)
1274 Цикл — for(const_iterator itr = that.scanData_.begin(); itr != that.scanData_.end(); ++itr)
1275   Вызывает scanData_.insert(scanData_.end(), *itr)
1277 Возвращает *this
```

<a id="sym-1726901"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1285 · function

```
void boost::polygon::polygon_45_formation::Polygon45Tiling::scan(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 1285–1295

```
1287 Цикл с условием — while(inputBegin != inputEnd)
1289   Записывает в x_ значение (*inputBegin).pt.x()
1293   Записывает в inputBegin значение processEvent_(output, inputBegin, inputEnd)
```

<a id="sym-1726902"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::getVerticalPair_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1300 · function

```
void boost::polygon::polygon_45_formation::Polygon45Tiling::getVerticalPair_(std::pair<ActiveTail45 *,ActiveTail45 * > & verticalPair,iterator previter)
```

AST · строки 1300–1310

```
1302 Объявляет — ActiveTail45* iterTail = (*previter).second;
1303 Объявляет — Point prevPoint(x_, previter->first.evalAtX(x_));
1304 Вызывает iterTail->pushPoint(prevPoint)
1305 Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(prevPoint, true, 0, false);
1307 Записывает в verticalPair.first значение iterTail
1308 Записывает в verticalPair.second значение tailPair.first
1309 Записывает в (*previter).second значение tailPair.second
```

<a id="sym-1726903"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::processPoint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1313 · function

```
std::pair<int,ActiveTail45 * > boost::polygon::polygon_45_formation::Polygon45Tiling::processPoint_(cT & output,cT2 & elements,std::pair<ActiveTail45 *,ActiveTail45 * > & verticalPair,iterator previter,Point point,Vertex45Count & counts,ActiveTail45 ** tails,Vertex45Count & incoming)
```

AST · строки 1313–1544

```
1327 Объявляет — ActiveTail45* returnValue = 0;
1328 Объявляет — std::pair<ActiveTail45*, ActiveTail45*> verticalPairOut;
1329 Записывает в verticalPairOut.first значение 0
1330 Записывает в verticalPairOut.second значение 0
1331 Объявляет — int returnCount = 0;
1332 Цикл — for(int i = 0; i < 3; ++i)
1334   Если (counts[i] == -1)
1336     Цикл — for(int j = i + 1; j < 4; ++j)
1338       Если (counts[j])
1339         Если (counts[j] == 1)
1342           Вызывает ActiveTail45::joinChains(point, tails[i], tails[j], true, output)
1343           Записывает в counts[i] значение 0
1344           Записывает в counts[j] значение 0
1345           Записывает в tails[i] значение 0
1346           Записывает в tails[j] значение 0
1348         Выходит из ближайшего цикла или switch — break;
1355 Цикл — for(int i = 0; i < 3; ++i)
1357   Если (incoming[i] == 1)
1359     Цикл — for(int j = i + 1; j < 4; ++j)
1361       Если (incoming[j])
1362         Если (incoming[j] == -1)
1365           Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(point, true, 0, false);
1369           Если (j == 3)
1371             Записывает в returnValue значение tailPair.first
1372             Записывает в returnCount значение 1
1373           Иначе
1374             Объявляет — Vertex45 vertex(point, i -1, incoming[i]);
1376             Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, -1), tailPair.first))
1379           Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, i -1, 1), tailPair.second))
1380           Записывает в incoming[i] значение 0
1381           Записывает в incoming[j] значение 0
1383         Выходит из ближайшего цикла или switch — break;
1394 Цикл — for(int i = 0; i < 4; ++i)
1396   Если (counts[i] != 0)
1397     Если (counts[i] == 1)
1399       Цикл — for(int j = 3; j >= 0; --j)
1400         Если (incoming[j] != 0)
1401           Если (incoming[j] == 1)
1405             Если (i != 3)
1406               Вызывает tails[i]->pushPoint(point)
1408             Если (j == 3)
1409               Записывает в returnValue значение tails[i]
1410               Записывает в returnCount значение -1
1411             Иначе
1412               Записывает в verticalPairOut.first значение tails[i]
1413               Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(point, true, 0, false);
1415               Записывает в verticalPairOut.second значение tailPair.first
1416               Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tailPair.second))
1419             Записывает в tails[i] значение 0
1420             Записывает в counts[i] значение 0
1421             Записывает в incoming[j] значение 0
1423           Выходит из ближайшего цикла или switch — break;
1427     Выходит из ближайшего цикла или switch — break;
1432 Цикл — for(int i = 3; i >= 0; --i)
1433   Если (counts[i] != 0)
1434     Если (counts[i] == -1)
1435       Цикл — for(int j = 0; j < 4; ++j)
1436         Если (incoming[j] != 0)
1437           Если (incoming[j] == -1)
1440             Если (i == 3)
1442               Если (j == 3)
1443                 Записывает в returnValue значение tails[i]
1444                 Записывает в returnCount значение 1
1445               Иначе
1446                 Вызывает tails[i]->pushPoint(point)
1447                 Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tails[i]))
1449             Иначе
1449               Если (j == 3)
1450                 Если (verticalPair.first == 0)
1451                   Вызывает getVerticalPair_(verticalPair, previter)
1453                 Вызывает ActiveTail45::joinChains(point, tails[i], verticalPair.first, true, output)
1454                 Записывает в returnValue значение verticalPair.second
1455                 Записывает в returnCount значение 1
1456               Иначе
1457                 Если (verticalPair.first == 0)
1458                   Вызывает getVerticalPair_(verticalPair, previter)
1460                 Вызывает ActiveTail45::joinChains(point, tails[i], verticalPair.first, true, output)
1461                 Вызывает verticalPair.second->pushPoint(point)
1462                 Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), verticalPair.second))
1465             Записывает в tails[i] значение 0
1466             Записывает в counts[i] значение 0
1467             Записывает в incoming[j] значение 0
1469           Выходит из ближайшего цикла или switch — break;
1473     Выходит из ближайшего цикла или switch — break;
1480 Цикл — for(int i = 0; i < 3; ++i)
1481   Если (counts[i] != 0)
1482     Цикл — for(int j = i+1; j < 4; ++j)
1483       Если (counts[j] != 0)
1486         Вызывает tails[i]->pushPoint(point)
1487         Записывает в verticalPairOut.first значение tails[i]
1488         Если (j == 3)
1489           Записывает в verticalPairOut.second значение tails[j]
1490         Иначе
1491           Если (verticalPair.first == 0)
1492             Вызывает getVerticalPair_(verticalPair, previter)
1494           Вызывает ActiveTail45::joinChains(point, tails[j], verticalPair.first, true, output)
1495           Записывает в verticalPairOut.second значение verticalPair.second
1497         Записывает в tails[i] значение 0
1498         Записывает в tails[j] значение 0
1499         Записывает в counts[i] значение 0
1500         Записывает в counts[j] значение 0
1501         Выходит из ближайшего цикла или switch — break;
1504     Выходит из ближайшего цикла или switch — break;
1508 Цикл — for(int i = 0; i < 3; ++i)
1509   Если (incoming[i] != 0)
1510     Цикл — for(int j = i+1; j < 4; ++j)
1511       Если (incoming[j] != 0)
1514         Если (verticalPair.first == 0)
1515           Вызывает getVerticalPair_(verticalPair, previter)
1517         Вызывает verticalPair.second->pushPoint(point)
1518         Если (j == 3)
1519           Записывает в returnValue значение verticalPair.first
1520           Записывает в returnCount значение -1
1521         Иначе
1522           Объявляет — std::pair<ActiveTail45*, ActiveTail45*> tailPair = ActiveTail45::createActiveTail45sAsPair(point, true, 0, false);
1525           Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, j -1, incoming[j]), tailPair.second))
1526           Записывает в verticalPairOut.second значение tailPair.first
1527           Записывает в verticalPairOut.first значение verticalPair.first
1530         Вызывает elements.push_back(std::pair<Vertex45, ActiveTail45*>(Vertex45(point, i -1, incoming[i]), verticalPair.second))
1531         Записывает в incoming[i] значение 0
1532         Записывает в incoming[j] значение 0
1533         Выходит из ближайшего цикла или switch — break;
1536     Выходит из ближайшего цикла или switch — break;
1539 Записывает в verticalPair значение verticalPairOut
1543 Возвращает std::pair<int, ActiveTail45*>(returnCount, returnValue)
```

<a id="sym-1726904"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::processEvent_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1547 · function

```
iT boost::polygon::polygon_45_formation::Polygon45Tiling::processEvent_(cT & output,iT inputBegin,iT inputEnd)
```

AST · строки 1547–1646

```
1549 Записывает в justBefore_ значение true
1553 Объявляет — ActiveTail45* verticalTail = 0;
1554 Объявляет — std::pair<ActiveTail45*, ActiveTail45*> verticalPair;
1555 Записывает в verticalPair.first значение 0
1556 Записывает в verticalPair.second значение 0
1557 Объявляет — int verticalCount = 0;
1558 Объявляет — iT currentIter = inputBegin;
1559 Объявляет — std::vector<iterator> elementIters;
1560 Объявляет — std::vector<std::pair<Vertex45, ActiveTail45*> > elements;
1561 Цикл с условием — while(currentIter != inputEnd && currentIter->pt.x() == x_)
1563   Объявляет — Unit currentY = (*currentIter).pt.y();
1564   Объявляет — iterator iter = lookUp_(currentY);
1566   Объявляет — Vertex45Count counts;
1567   Объявляет — ActiveTail45* tails[4] = {0, 0, 0, verticalTail};
1569   Объявляет — iterator previter = iter;
1570   Если (previter != scanData_.end() && previter->first.evalAtX(x_) >= currentY && previter != scanData_.begin())
1573     Операция — --previter
1574   Цикл с условием — while(iter != scanData_.end() && iter->first.evalAtX(x_) == currentY)
1577     Вызывает elementIters.push_back(iter)
1578     Объявляет — int index = iter->first.rise + 1;
1580     Записывает в counts[index] значение iter->first.count
1581     Записывает в tails[index] значение iter->second
1582     Операция — ++iter
1585   Объявляет — Vertex45Count incoming;
1587   Тело цикла — do
1589     Объявляет — Vertex45Compact currentVertex(*currentIter);
1590     Обновляет incoming операцией += с currentVertex.count
1591     Операция — ++currentIter
1587   Условие продолжения — (currentIter != inputEnd && currentIter->pt.y() == currentY && currentIter->pt.x() == x_)
1605   Если (verticalTail)
1606     Записывает в counts[3] значение -verticalCount
1608   Обновляет incoming[3] операцией *= с -1
1609   Цикл — for(unsigned int i = 0; i < 4; ++i)
1609     Обновляет incoming[i] операцией += с counts[i]
1611   Объявляет — std::pair<int, ActiveTail45*> result = processPoint_(output, elements, verticalPair, previter, Point(x_, currentY), counts, tails, incoming);
1613   Записывает в verticalCount значение result.first
1614   Записывает в verticalTail значение result.second
1615   Если (verticalPair.first != 0 && iter != scanData_.end() && (currentIter == inputEnd || currentIter->pt.x() != x_ || currentIter->pt.y() > (*iter).first.evalAtX(x_)))
1619     Объявляет — ActiveTail45* tailabove = (*iter).second;
1620     Объявляет — Point point(x_, (*iter).first.evalAtX(x_));
1621     Вызывает verticalPair.second->pushPoint(point)
1622     Вызывает ActiveTail45::joinChains(point, tailabove, verticalPair.first, true, output)
1623     Записывает в (*iter).second значение verticalPair.second
1624     Записывает в verticalPair.first значение 0
1625     Записывает в verticalPair.second значение 0
1630 Цикл — for(typename std::vector<iterator>::iterator iter = elementIters.begin(); iter != elementIters.end(); ++iter)
1633   Вызывает scanData_.erase(*iter)
1636 Записывает в justBefore_ значение false
1639 Цикл — for(typename std::vector<std::pair<Vertex45, ActiveTail45*> >::iterator iter = elements.begin(); iter != elements.end(); ++iter)
1642   Вызывает scanData_.insert(scanData_.end(), *iter)
1645 Возвращает currentIter
```

<a id="sym-1726905"></a>

## boost::polygon::polygon_45_formation::Polygon45Tiling::lookUp_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1648 · function

```
iterator boost::polygon::polygon_45_formation::Polygon45Tiling::lookUp_(Unit y)
```

AST · строки 1648–1651

```
1650 Возвращает scanData_.lower_bound(Vertex45(Point(x_, y), -1+2*justBefore_, 0))
```

<a id="sym-1726906"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingRect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1656 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingRect(stream_type & stdcout)
```

AST · строки 1656–1677

```
1657 Операция — stdcout << "testing polygon tiling\n"
1658 Объявляет — Polygon45Tiling pf;
1659 Объявляет — std::vector<Polygon45> polys;
1660 Объявляет — std::vector<Vertex45> data;
1661 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1662 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1663 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1664 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
1665 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
1666 Вызывает data.push_back(Vertex45(Point(10, 0), 2, -1))
1667 Вызывает data.push_back(Vertex45(Point(10, 10), 2, 1))
1668 Вызывает data.push_back(Vertex45(Point(10, 10), 0, 1))
1669 Вызывает polygon_sort(data.begin(), data.end())
1670 Вызывает pf.scan(polys, data.begin(), data.end())
1671 Операция — stdcout << "result size: " << polys.size() << "\n"
1672 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1673   Операция — stdcout << polys[i] << "\n"
1675 Операция — stdcout << "done testing polygon tiling\n"
1676 Возвращает true
```

<a id="sym-1726907"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1680 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP1(stream_type & stdcout)
```

AST · строки 1680–1701

```
1681 Операция — stdcout << "testing polygon tiling\n"
1682 Объявляет — Polygon45Tiling pf;
1683 Объявляет — std::vector<Polygon45> polys;
1684 Объявляет — std::vector<Vertex45> data;
1685 Вызывает data.push_back(Vertex45(Point(0, 0), 1, 1))
1686 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1687 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1688 Вызывает data.push_back(Vertex45(Point(0, 10), 1, -1))
1689 Вызывает data.push_back(Vertex45(Point(10, 10), 1, -1))
1690 Вызывает data.push_back(Vertex45(Point(10, 10), 2, -1))
1691 Вызывает data.push_back(Vertex45(Point(10, 20), 2, 1))
1692 Вызывает data.push_back(Vertex45(Point(10, 20), 1, 1))
1693 Вызывает polygon_sort(data.begin(), data.end())
1694 Вызывает pf.scan(polys, data.begin(), data.end())
1695 Операция — stdcout << "result size: " << polys.size() << "\n"
1696 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1697   Операция — stdcout << polys[i] << "\n"
1699 Операция — stdcout << "done testing polygon tiling\n"
1700 Возвращает true
```

<a id="sym-1726908"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1704 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP2(stream_type & stdcout)
```

AST · строки 1704–1725

```
1705 Операция — stdcout << "testing polygon tiling\n"
1706 Объявляет — Polygon45Tiling pf;
1707 Объявляет — std::vector<Polygon45> polys;
1708 Объявляет — std::vector<Vertex45> data;
1709 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1710 Вызывает data.push_back(Vertex45(Point(0, 0), 1, -1))
1711 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
1712 Вызывает data.push_back(Vertex45(Point(10, 0), 1, 1))
1713 Вызывает data.push_back(Vertex45(Point(10, 10), 1, 1))
1714 Вызывает data.push_back(Vertex45(Point(10, 10), 0, -1))
1715 Вызывает data.push_back(Vertex45(Point(20, 10), 1, -1))
1716 Вызывает data.push_back(Vertex45(Point(20, 10), 0, 1))
1717 Вызывает polygon_sort(data.begin(), data.end())
1718 Вызывает pf.scan(polys, data.begin(), data.end())
1719 Операция — stdcout << "result size: " << polys.size() << "\n"
1720 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1721   Операция — stdcout << polys[i] << "\n"
1723 Операция — stdcout << "done testing polygon tiling\n"
1724 Возвращает true
```

<a id="sym-1726909"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1728 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP3(stream_type & stdcout)
```

AST · строки 1728–1751

```
1729 Операция — stdcout << "testing polygon tiling\n"
1730 Объявляет — Polygon45Tiling pf;
1731 Объявляет — std::vector<Polygon45> polys;
1732 Объявляет — std::vector<Vertex45> data;
1733 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1734 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1735 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1736 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
1737 Вызывает data.push_back(Vertex45(Point(20, 0), 0, -1))
1738 Вызывает data.push_back(Vertex45(Point(20, 0), 2, -1))
1739 Вызывает data.push_back(Vertex45(Point(10, 10), 1, -1))
1740 Вызывает data.push_back(Vertex45(Point(10, 10), 0, 1))
1741 Вызывает data.push_back(Vertex45(Point(20, 20), 1, 1))
1742 Вызывает data.push_back(Vertex45(Point(20, 20), 2, 1))
1743 Вызывает polygon_sort(data.begin(), data.end())
1744 Вызывает pf.scan(polys, data.begin(), data.end())
1745 Операция — stdcout << "result size: " << polys.size() << "\n"
1746 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1747   Операция — stdcout << polys[i] << "\n"
1749 Операция — stdcout << "done testing polygon tiling\n"
1750 Возвращает true
```

<a id="sym-1726910"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1754 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP4(stream_type & stdcout)
```

AST · строки 1754–1777

```
1755 Операция — stdcout << "testing polygon tiling p4\n"
1756 Объявляет — Polygon45Tiling pf;
1757 Объявляет — std::vector<Polygon45> polys;
1758 Объявляет — std::vector<Vertex45> data;
1759 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1760 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1761 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1762 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
1763 Вызывает data.push_back(Vertex45(Point(10, 0), -1, 1))
1764 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
1765 Вызывает data.push_back(Vertex45(Point(20, 10), 2, 1))
1766 Вызывает data.push_back(Vertex45(Point(20, 10), 0, 1))
1767 Вызывает data.push_back(Vertex45(Point(20, -10), -1, -1))
1768 Вызывает data.push_back(Vertex45(Point(20, -10), 2, -1))
1769 Вызывает polygon_sort(data.begin(), data.end())
1770 Вызывает pf.scan(polys, data.begin(), data.end())
1771 Операция — stdcout << "result size: " << polys.size() << "\n"
1772 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1773   Операция — stdcout << polys[i] << "\n"
1775 Операция — stdcout << "done testing polygon tiling\n"
1776 Возвращает true
```

<a id="sym-1726911"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1780 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP5(stream_type & stdcout)
```

AST · строки 1780–1810

```
1781 Операция — stdcout << "testing polygon tiling P5\n"
1782 Объявляет — Polygon45Tiling pf;
1783 Объявляет — std::vector<Polygon45> polys;
1784 Объявляет — std::vector<Vertex45> data;
1785 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1786 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1787 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1788 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
1789 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
1790 Вызывает data.push_back(Vertex45(Point(10, 0), 2, -1))
1791 Вызывает data.push_back(Vertex45(Point(10, 10), 2, 1))
1792 Вызывает data.push_back(Vertex45(Point(10, 10), 0, 1))
1794 Вызывает data.push_back(Vertex45(Point(1, 1), 0, -1))
1795 Вызывает data.push_back(Vertex45(Point(1, 1), 1, 1))
1796 Вызывает data.push_back(Vertex45(Point(2, 1), 0, 1))
1797 Вызывает data.push_back(Vertex45(Point(2, 1), 1, -1))
1798 Вызывает data.push_back(Vertex45(Point(2, 2), 1, -1))
1799 Вызывает data.push_back(Vertex45(Point(2, 2), 0, 1))
1800 Вызывает data.push_back(Vertex45(Point(3, 2), 1, 1))
1801 Вызывает data.push_back(Vertex45(Point(3, 2), 0, -1))
1802 Вызывает polygon_sort(data.begin(), data.end())
1803 Вызывает pf.scan(polys, data.begin(), data.end())
1804 Операция — stdcout << "result size: " << polys.size() << "\n"
1805 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1806   Операция — stdcout << polys[i] << "\n"
1808 Операция — stdcout << "done testing polygon tiling\n"
1809 Возвращает true
```

<a id="sym-1726912"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingP6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1813 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingP6(stream_type & stdcout)
```

AST · строки 1813–1844

```
1814 Операция — stdcout << "testing polygon tiling P6\n"
1815 Объявляет — Polygon45Tiling pf;
1816 Объявляет — std::vector<Polygon45> polys;
1817 Объявляет — std::vector<Vertex45> data;
1818 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
1819 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
1820 Вызывает data.push_back(Vertex45(Point(0, 10), 2, -1))
1821 Вызывает data.push_back(Vertex45(Point(0, 10), 0, -1))
1822 Вызывает data.push_back(Vertex45(Point(10, 0), 0, -1))
1823 Вызывает data.push_back(Vertex45(Point(10, 0), 2, -1))
1824 Вызывает data.push_back(Vertex45(Point(10, 10), 2, 1))
1825 Вызывает data.push_back(Vertex45(Point(10, 10), 0, 1))
1827 Вызывает data.push_back(Vertex45(Point(1, 1), 0, -1))
1828 Вызывает data.push_back(Vertex45(Point(1, 1), 2, -1))
1829 Вызывает data.push_back(Vertex45(Point(1, 2), 2, 1))
1830 Вызывает data.push_back(Vertex45(Point(1, 2), 0, 1))
1831 Вызывает data.push_back(Vertex45(Point(2, 1), 0, 1))
1832 Вызывает data.push_back(Vertex45(Point(2, 1), 2, 1))
1833 Вызывает data.push_back(Vertex45(Point(2, 2), 2, -1))
1834 Вызывает data.push_back(Vertex45(Point(2, 2), 0, -1))
1836 Вызывает polygon_sort(data.begin(), data.end())
1837 Вызывает pf.scan(polys, data.begin(), data.end())
1838 Операция — stdcout << "result size: " << polys.size() << "\n"
1839 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1840   Операция — stdcout << polys[i] << "\n"
1842 Операция — stdcout << "done testing polygon tiling\n"
1843 Возвращает true
```

<a id="sym-1726913"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingStar1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1847 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingStar1(stream_type & stdcout)
```

AST · строки 1847–1908

```
1848 Операция — stdcout << "testing polygon tiling star1\n"
1849 Объявляет — Polygon45Tiling pf;
1850 Объявляет — std::vector<Polygon45> polys;
1851 Объявляет — std::vector<Vertex45> data;
1853 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
1855 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
1857 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
1859 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
1861 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
1863 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
1865 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
1867 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
1869 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
1871 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
1873 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
1875 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
1877 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
1879 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
1881 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
1883 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
1885 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
1887 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
1889 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
1891 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
1893 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
1895 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
1897 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
1899 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
1900 Вызывает polygon_sort(data.begin(), data.end())
1901 Вызывает pf.scan(polys, data.begin(), data.end())
1902 Операция — stdcout << "result size: " << polys.size() << "\n"
1903 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1904   Операция — stdcout << polys[i] << "\n"
1906 Операция — stdcout << "done testing polygon tiling\n"
1907 Возвращает true
```

<a id="sym-1726914"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingStar2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1911 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingStar2(stream_type & stdcout)
```

AST · строки 1911–1942

```
1912 Операция — stdcout << "testing polygon tiling\n"
1913 Объявляет — Polygon45Tiling pf;
1914 Объявляет — std::vector<Polygon45> polys;
1916 Объявляет — Scan45 scan45;
1917 Объявляет — std::vector<Vertex45 > result;
1918 Объявляет — std::vector<Scan45Vertex> vertices;
1920 Объявляет — Count2 count(1, 0);
1921 Объявляет — Count2 ncount(-1, 0);
1922 Вызывает vertices.push_back(Scan45Vertex(Point(0,4), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1923 Вызывает vertices.push_back(Scan45Vertex(Point(16,4), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1924 Вызывает vertices.push_back(Scan45Vertex(Point(8,12), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1925 Записывает в count значение Count2(0, 1)
1926 Записывает в ncount значение count.invert()
1927 Вызывает vertices.push_back(Scan45Vertex(Point(0,8), Scan45Count(count, ncount, Count2(0, 0), Count2(0, 0))))
1928 Вызывает vertices.push_back(Scan45Vertex(Point(16,8), Scan45Count(Count2(0, 0), count, ncount, Count2(0, 0))))
1929 Вызывает vertices.push_back(Scan45Vertex(Point(8,0), Scan45Count(ncount, Count2(0, 0), count, Count2(0, 0))))
1930 Вызывает sortScan45Vector(vertices)
1931 Операция — stdcout << "scanning\n"
1932 Вызывает scan45.scan(result, vertices.begin(), vertices.end())
1934 Вызывает polygon_sort(result.begin(), result.end())
1935 Вызывает pf.scan(polys, result.begin(), result.end())
1936 Операция — stdcout << "result size: " << polys.size() << "\n"
1937 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
1938   Операция — stdcout << polys[i] << "\n"
1940 Операция — stdcout << "done testing polygon tiling\n"
1941 Возвращает true
```

<a id="sym-1726915"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingStarHole1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 1945 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingStarHole1(stream_type & stdcout)
```

AST · строки 1945–2014

```
1946 Операция — stdcout << "testing polygon tiling star hole 1\n"
1947 Объявляет — Polygon45Tiling pf;
1948 Объявляет — std::vector<Polygon45> polys;
1949 Объявляет — std::vector<Vertex45> data;
1951 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
1953 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
1955 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
1957 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
1959 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
1961 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
1963 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
1965 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
1967 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
1969 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
1971 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
1973 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
1975 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
1977 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
1979 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
1981 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
1983 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
1985 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
1987 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
1989 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
1991 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
1993 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
1995 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
1997 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
1999 Вызывает data.push_back(Vertex45(Point(6, 4), 1, -1))
2000 Вызывает data.push_back(Vertex45(Point(6, 4), 2, -1))
2001 Вызывает data.push_back(Vertex45(Point(6, 8), -1, 1))
2002 Вызывает data.push_back(Vertex45(Point(6, 8), 2, 1))
2003 Вызывает data.push_back(Vertex45(Point(8, 6), -1, -1))
2004 Вызывает data.push_back(Vertex45(Point(8, 6), 1, 1))
2006 Вызывает polygon_sort(data.begin(), data.end())
2007 Вызывает pf.scan(polys, data.begin(), data.end())
2008 Операция — stdcout << "result size: " << polys.size() << "\n"
2009 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2010   Операция — stdcout << polys[i] << "\n"
2012 Операция — stdcout << "done testing polygon tiling\n"
2013 Возвращает true
```

<a id="sym-1726916"></a>

## boost::polygon::polygon_45_formation::testPolygon45TilingStarHole2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2017 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45TilingStarHole2(stream_type & stdcout)
```

AST · строки 2017–2086

```
2018 Операция — stdcout << "testing polygon tiling star hole 2\n"
2019 Объявляет — Polygon45Tiling pf;
2020 Объявляет — std::vector<Polygon45WithHoles> polys;
2021 Объявляет — std::vector<Vertex45> data;
2023 Вызывает data.push_back(Vertex45(Point(0, 8), -1, 1))
2025 Вызывает data.push_back(Vertex45(Point(0, 8), 1, -1))
2027 Вызывает data.push_back(Vertex45(Point(4, 0), 1, 1))
2029 Вызывает data.push_back(Vertex45(Point(4, 0), 2, 1))
2031 Вызывает data.push_back(Vertex45(Point(4, 4), 2, -1))
2033 Вызывает data.push_back(Vertex45(Point(4, 4), -1, -1))
2035 Вызывает data.push_back(Vertex45(Point(4, 12), 1, 1))
2037 Вызывает data.push_back(Vertex45(Point(4, 12), 2, 1))
2039 Вызывает data.push_back(Vertex45(Point(4, 16), 2, 1))
2041 Вызывает data.push_back(Vertex45(Point(4, 16), -1, -1))
2043 Вызывает data.push_back(Vertex45(Point(6, 2), 1, -1))
2045 Вызывает data.push_back(Vertex45(Point(6, 14), -1, 1))
2047 Вызывает data.push_back(Vertex45(Point(6, 2), -1, 1))
2049 Вызывает data.push_back(Vertex45(Point(6, 14), 1, -1))
2051 Вызывает data.push_back(Vertex45(Point(8, 0), -1, -1))
2053 Вызывает data.push_back(Vertex45(Point(8, 0), 2, -1))
2055 Вызывает data.push_back(Vertex45(Point(8, 4), 2, 1))
2057 Вызывает data.push_back(Vertex45(Point(8, 4), 1, 1))
2059 Вызывает data.push_back(Vertex45(Point(8, 12), -1, -1))
2061 Вызывает data.push_back(Vertex45(Point(8, 12), 2, -1))
2063 Вызывает data.push_back(Vertex45(Point(8, 16), 2, 1))
2065 Вызывает data.push_back(Vertex45(Point(8, 16), 1, 1))
2067 Вызывает data.push_back(Vertex45(Point(12, 8), 1, -1))
2069 Вызывает data.push_back(Vertex45(Point(12, 8), -1, 1))
2071 Вызывает data.push_back(Vertex45(Point(6, 4), 1, -1))
2072 Вызывает data.push_back(Vertex45(Point(6, 4), 2, -1))
2073 Вызывает data.push_back(Vertex45(Point(6, 12), -1, 1))
2074 Вызывает data.push_back(Vertex45(Point(6, 12), 2, 1))
2075 Вызывает data.push_back(Vertex45(Point(10, 8), -1, -1))
2076 Вызывает data.push_back(Vertex45(Point(10, 8), 1, 1))
2078 Вызывает polygon_sort(data.begin(), data.end())
2079 Вызывает pf.scan(polys, data.begin(), data.end())
2080 Операция — stdcout << "result size: " << polys.size() << "\n"
2081 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2082   Операция — stdcout << polys[i] << "\n"
2084 Операция — stdcout << "done testing polygon tiling\n"
2085 Возвращает true
```

<a id="sym-1726917"></a>

## boost::polygon::polygon_45_formation::testPolygon45Tiling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2089 · function

```
bool boost::polygon::polygon_45_formation::testPolygon45Tiling(stream_type & stdcout)
```

AST · строки 2089–2130

```
2090 Операция — stdcout << "testing polygon tiling\n"
2091 Объявляет — Polygon45Tiling pf;
2092 Объявляет — std::vector<Polygon45WithHoles> polys;
2093 Объявляет — std::vector<Vertex45> data;
2095 Вызывает data.push_back(Vertex45(Point(0, 0), 0, 1))
2096 Вызывает data.push_back(Vertex45(Point(0, 0), 2, 1))
2097 Вызывает data.push_back(Vertex45(Point(0, 100), 2, -1))
2098 Вызывает data.push_back(Vertex45(Point(0, 100), 0, -1))
2099 Вызывает data.push_back(Vertex45(Point(100, 0), 0, -1))
2100 Вызывает data.push_back(Vertex45(Point(100, 0), 2, -1))
2101 Вызывает data.push_back(Vertex45(Point(100, 100), 2, 1))
2102 Вызывает data.push_back(Vertex45(Point(100, 100), 0, 1))
2104 Вызывает data.push_back(Vertex45(Point(2, 2), 0, -1))
2105 Вызывает data.push_back(Vertex45(Point(2, 2), 2, -1))
2106 Вызывает data.push_back(Vertex45(Point(2, 10), 2, 1))
2107 Вызывает data.push_back(Vertex45(Point(2, 10), 0, 1))
2108 Вызывает data.push_back(Vertex45(Point(10, 2), 0, 1))
2109 Вызывает data.push_back(Vertex45(Point(10, 2), 2, 1))
2110 Вызывает data.push_back(Vertex45(Point(10, 10), 2, -1))
2111 Вызывает data.push_back(Vertex45(Point(10, 10), 0, -1))
2113 Вызывает data.push_back(Vertex45(Point(2, 12), 0, -1))
2114 Вызывает data.push_back(Vertex45(Point(2, 12), 2, -1))
2115 Вызывает data.push_back(Vertex45(Point(2, 22), 2, 1))
2116 Вызывает data.push_back(Vertex45(Point(2, 22), 0, 1))
2117 Вызывает data.push_back(Vertex45(Point(10, 12), 0, 1))
2118 Вызывает data.push_back(Vertex45(Point(10, 12), 2, 1))
2119 Вызывает data.push_back(Vertex45(Point(10, 22), 2, -1))
2120 Вызывает data.push_back(Vertex45(Point(10, 22), 0, -1))
2122 Вызывает polygon_sort(data.begin(), data.end())
2123 Вызывает pf.scan(polys, data.begin(), data.end())
2124 Операция — stdcout << "result size: " << polys.size() << "\n"
2125 Цикл — for(std::size_t i = 0; i < polys.size(); ++i)
2126   Операция — stdcout << polys[i] << "\n"
2128 Операция — stdcout << "done testing polygon tiling\n"
2129 Возвращает true
```

<a id="sym-1726918"></a>

## boost::polygon::PolyLine45HoleData::PolyLine45HoleData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2147 · function

```
boost::polygon::PolyLine45HoleData::PolyLine45HoleData()
```

AST · строки 2147–2147

```
2147 Инициализирует — : p_(0)
2147 Пустое тело функции.
```

<a id="sym-1726919"></a>

## boost::polygon::PolyLine45HoleData::PolyLine45HoleData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2148 · function

```
boost::polygon::PolyLine45HoleData::PolyLine45HoleData(ActiveTail45 * p)
```

AST · строки 2148–2148

```
2148 Инициализирует — : p_(p)
2148 Пустое тело функции.
```

<a id="sym-1726920"></a>

## boost::polygon::PolyLine45HoleData::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2150 · function

```
iterator boost::polygon::PolyLine45HoleData::begin() const
```

AST · строки 2150–2150

```
2150 Возвращает p_->getTail()->begin()
```

<a id="sym-1726921"></a>

## boost::polygon::PolyLine45HoleData::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2151 · function

```
iterator boost::polygon::PolyLine45HoleData::end() const
```

AST · строки 2151–2151

```
2151 Возвращает p_->getTail()->end()
```

<a id="sym-1726922"></a>

## boost::polygon::PolyLine45HoleData::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2152 · function

```
std::size_t boost::polygon::PolyLine45HoleData::size() const
```

AST · строки 2152–2152

```
2152 Возвращает 0
```

<a id="sym-1726923"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2182 · function

```
boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles()
```

AST · строки 2182–2182

```
2182 Инициализирует — : itr_()
2182 Пустое тело функции.
```

<a id="sym-1726924"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2183 · function

```
boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles(typename ActiveTail45::iteratorHoles itr)
```

AST · строки 2183–2183

```
2183 Инициализирует — : itr_(itr)
2183 Пустое тело функции.
```

<a id="sym-1726925"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2184 · function

```
boost::polygon::PolyLine45PolygonData::iteratorHoles::iteratorHoles(const iteratorHoles & that)
```

AST · строки 2184–2184

```
2184 Инициализирует — : itr_(that.itr_)
2184 Пустое тело функции.
```

<a id="sym-1726926"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2185 · function

```
iteratorHoles & boost::polygon::PolyLine45PolygonData::iteratorHoles::operator =(const iteratorHoles & that)
```

Границы Ctags · строки 2185–2188

```
2186 Записывает в itr_ значение that.itr_
2187 Возвращает *this
```

<a id="sym-1726927"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2189 · function

```
bool boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ==(const iteratorHoles & that)
```

Результат определяет оператор == для левого операнда itr_ и правого операнда that.itr_.

AST · строки 2189–2189

```
2189 Возвращает itr_ == that.itr_
```

<a id="sym-1726928"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2190 · function

```
bool boost::polygon::PolyLine45PolygonData::iteratorHoles::operator !=(const iteratorHoles & that)
```

Результат определяет оператор != для левого операнда itr_ и правого операнда that.itr_.

AST · строки 2190–2190

```
2190 Возвращает itr_ != that.itr_
```

<a id="sym-1726929"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2191 · function

```
iteratorHoles & boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ++()
```

Границы Ctags · строки 2191–2194

```
2192 Операция — ++itr_
2193 Возвращает *this
```

<a id="sym-1726930"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2195 · function

```
const iteratorHoles boost::polygon::PolyLine45PolygonData::iteratorHoles::operator ++(int)
```

AST · строки 2195–2199

```
2196 Объявляет — iteratorHoles tmp = *this;
2197 Операция — ++(*this)
2198 Возвращает tmp
```

<a id="sym-1726931"></a>

## boost::polygon::PolyLine45PolygonData::iteratorHoles::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2200 · function

```
holeType boost::polygon::PolyLine45PolygonData::iteratorHoles::operator *()
```

AST · строки 2200–2202

```
2201 Возвращает *itr_
```

<a id="sym-1726932"></a>

## boost::polygon::PolyLine45PolygonData::PolyLine45PolygonData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2207 · function

```
boost::polygon::PolyLine45PolygonData::PolyLine45PolygonData()
```

AST · строки 2207–2207

```
2207 Инициализирует — : p_(0)
2207 Пустое тело функции.
```

<a id="sym-1726933"></a>

## boost::polygon::PolyLine45PolygonData::PolyLine45PolygonData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2208 · function

```
boost::polygon::PolyLine45PolygonData::PolyLine45PolygonData(ActiveTail45 * p)
```

AST · строки 2208–2208

```
2208 Инициализирует — : p_(p)
2208 Пустое тело функции.
```

<a id="sym-1726934"></a>

## boost::polygon::PolyLine45PolygonData::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2210 · function

```
iterator boost::polygon::PolyLine45PolygonData::begin() const
```

AST · строки 2210–2210

```
2210 Возвращает p_->getTail()->begin()
```

<a id="sym-1726935"></a>

## boost::polygon::PolyLine45PolygonData::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2211 · function

```
iterator boost::polygon::PolyLine45PolygonData::end() const
```

AST · строки 2211–2211

```
2211 Возвращает p_->getTail()->end()
```

<a id="sym-1726936"></a>

## boost::polygon::PolyLine45PolygonData::begin_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2212 · function

```
iteratorHoles boost::polygon::PolyLine45PolygonData::begin_holes() const
```

AST · строки 2212–2212

```
2212 Возвращает iteratorHoles(p_->getHoles().begin())
```

<a id="sym-1726937"></a>

## boost::polygon::PolyLine45PolygonData::end_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2213 · function

```
iteratorHoles boost::polygon::PolyLine45PolygonData::end_holes() const
```

AST · строки 2213–2213

```
2213 Возвращает iteratorHoles(p_->getHoles().end())
```

<a id="sym-1726938"></a>

## boost::polygon::PolyLine45PolygonData::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2214 · function

```
ActiveTail45 * boost::polygon::PolyLine45PolygonData::yield()
```

AST · строки 2214–2214

```
2214 Возвращает p_
```

<a id="sym-1726939"></a>

## boost::polygon::PolyLine45PolygonData::size_holes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2216 · function

```
std::size_t boost::polygon::PolyLine45PolygonData::size_holes() const
```

AST · строки 2216–2216

```
2216 Возвращает 0
```

<a id="sym-1726940"></a>

## boost::polygon::PolyLine45PolygonData::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_formation.hpp, строка 2217 · function

```
std::size_t boost::polygon::PolyLine45PolygonData::size() const
```

AST · строки 2217–2217

```
2217 Возвращает 0
```

<a id="sym-1726941"></a>

## boost::polygon::polygon_45_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 21 · prototype

```
iterator_type boost::polygon::polygon_45_set_traits::begin(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726954)

<a id="sym-1726942"></a>

## boost::polygon::polygon_45_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 22 · prototype

```
iterator_type boost::polygon::polygon_45_set_traits::end(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726955)

<a id="sym-1726943"></a>

## boost::polygon::polygon_45_set_traits::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 25 · prototype

```
void boost::polygon::polygon_45_set_traits::set(polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set,input_iterator_type input_begin,input_iterator_type input_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726944"></a>

## boost::polygon::polygon_45_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 28 · prototype

```
bool boost::polygon::polygon_45_set_traits::clean(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

[Разбор связанной реализации](symbols-1727.md#sym-1726956)

<a id="sym-1726945"></a>

## boost::polygon::compute_45_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 35 · function

```
void boost::polygon::compute_45_set_value::value(value_type & output_,const ltype & lvalue_,const rtype & rvalue_)
```

AST · строки 35–56

```
36 Вызывает output_.set(polygon_45_set_traits<ltype>::begin(lvalue_), polygon_45_set_traits<ltype>::end(lvalue_))
38 Объявляет — value_type rinput_;
39 Вызывает rinput_.set(polygon_45_set_traits<rtype>::begin(rvalue_), polygon_45_set_traits<rtype>::end(rvalue_))
41 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
42   Операция — #pragma warning (push)
43   Операция — #pragma warning (disable: 4127)
45 Если (op_type == 0)
46   Обновляет output_ операцией |= с rinput_
47 Иначе
47   Если (op_type == 1)
48     Обновляет output_ операцией &= с rinput_
49   Иначе
49     Если (op_type == 2)
50       Обновляет output_ операцией ^= с rinput_
51     Иначе
52       Обновляет output_ операцией -= с rinput_
53 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
54   Операция — #pragma warning (pop)
```

<a id="sym-1726946"></a>

## boost::polygon::compute_45_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 62 · function

```
void boost::polygon::compute_45_set_value::value(value_type & output_,const ltype & lvalue_,const polygon_45_set_data<rcoord> & rvalue_)
```

AST · строки 62–80

```
63 Вызывает output_.set(polygon_45_set_traits<ltype>::begin(lvalue_), polygon_45_set_traits<ltype>::end(lvalue_))
65 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
66   Операция — #pragma warning (push)
67   Операция — #pragma warning (disable: 4127)
69 Если (op_type == 0)
70   Обновляет output_ операцией |= с rvalue_
71 Иначе
71   Если (op_type == 1)
72     Обновляет output_ операцией &= с rvalue_
73   Иначе
73     Если (op_type == 2)
74       Обновляет output_ операцией ^= с rvalue_
75     Иначе
76       Обновляет output_ операцией -= с rvalue_
77 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
78   Операция — #pragma warning (pop)
```

<a id="sym-1726947"></a>

## boost::polygon::polygon_45_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 96 · prototype

```
polygon_45_set_view & boost::polygon::polygon_45_set_view::operator =(const polygon_45_set_view &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1726948"></a>

## boost::polygon::polygon_45_set_view::polygon_45_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 98 · function

```
boost::polygon::polygon_45_set_view::polygon_45_set_view(const ltype & lvalue,const rtype & rvalue)
```

AST · строки 98–100

```
99 Инициализирует — : lvalue_(lvalue), rvalue_(rvalue), output_(), evaluated_(false)
100 Пустое тело функции.
```

<a id="sym-1726949"></a>

## boost::polygon::polygon_45_set_view::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 104 · function

```
const value_type & boost::polygon::polygon_45_set_view::value() const
```

Границы Ctags · строки 104–110

```
105 Если (!evaluated_)
106   Записывает в evaluated_ значение true
107   Вызывает compute_45_set_value<value_type, ltype, rtype, op_type>::value(output_, lvalue_, rvalue_)
109 Возвращает output_
```

<a id="sym-1726950"></a>

## boost::polygon::polygon_45_set_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 112 · function

```
iterator_type boost::polygon::polygon_45_set_view::begin() const
```

AST · строки 112–112

```
112 Возвращает value().begin()
```

<a id="sym-1726951"></a>

## boost::polygon::polygon_45_set_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 113 · function

```
iterator_type boost::polygon::polygon_45_set_view::end() const
```

AST · строки 113–113

```
113 Возвращает value().end()
```

<a id="sym-1726952"></a>

## boost::polygon::polygon_45_set_view::dirty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 115 · function

```
bool boost::polygon::polygon_45_set_view::dirty() const
```

AST · строки 115–115

```
115 Возвращает value().dirty()
```

<a id="sym-1726953"></a>

## boost::polygon::polygon_45_set_view::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 116 · function

```
bool boost::polygon::polygon_45_set_view::sorted() const
```

AST · строки 116–116

```
116 Возвращает value().sorted()
```

<a id="sym-1726954"></a>

## boost::polygon::polygon_45_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 131 · function

```
polygon_45_set_traits<polygon_45_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_45_set_traits::begin(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

Возвращает результат polygon_45_set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает polygon_45_set.begin()
```

<a id="sym-1726955"></a>

## boost::polygon::polygon_45_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 137 · function

```
polygon_45_set_traits<polygon_45_set_view<ltype,rtype,op_type>>::iterator_type boost::polygon::polygon_45_set_traits::end(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

Возвращает результат polygon_45_set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает polygon_45_set.end()
```

<a id="sym-1726956"></a>

## boost::polygon::polygon_45_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 142 · function

```
bool boost::polygon::polygon_45_set_traits::clean(const polygon_45_set_view<ltype,rtype,op_type> & polygon_45_set)
```

AST · строки 142–143

```
143 Возвращает polygon_45_set.value().clean()
```

<a id="sym-1726957"></a>

## boost::polygon::self_assignment_boolean_op_45

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 146 · function

```
geometry_type_1 & boost::polygon::self_assignment_boolean_op_45(geometry_type_1 & lvalue_,const geometry_type_2 & rvalue_)
```

Границы Ctags · строки 146–174

```
147 Операция — typedef geometry_type_1 ltype;
148 Операция — typedef geometry_type_2 rtype;
149 Операция — typedef typename polygon_45_set_traits<ltype>::coordinate_type coordinate_type;
150 Операция — typedef polygon_45_set_data<coordinate_type> value_type;
151 Объявляет — value_type output_;
152 Объявляет — value_type rinput_;
153 Вызывает output_.set(polygon_45_set_traits<ltype>::begin(lvalue_), polygon_45_set_traits<ltype>::end(lvalue_))
155 Вызывает rinput_.set(polygon_45_set_traits<rtype>::begin(rvalue_), polygon_45_set_traits<rtype>::end(rvalue_))
157 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
158   Операция — #pragma warning (push)
159   Операция — #pragma warning (disable: 4127)
161 Если (op_type == 0)
162   Обновляет output_ операцией |= с rinput_
163 Иначе
163   Если (op_type == 1)
164     Обновляет output_ операцией &= с rinput_
165   Иначе
165     Если (op_type == 2)
166       Обновляет output_ операцией ^= с rinput_
167     Иначе
168       Обновляет output_ операцией -= с rinput_
169 Ветка препроцессора — #ifdef BOOST_POLYGON_MSVC
170   Операция — #pragma warning (pop)
172 Вызывает polygon_45_set_mutable_traits<geometry_type_1>::set(lvalue_, output_.begin(), output_.end())
173 Возвращает lvalue_
```

<a id="sym-1726958"></a>

## boost::polygon::operators::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 201 · function

```
boost::polygon::operators::operator |(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 201–204

```
202 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 0> (lvalue, rvalue)
```

<a id="sym-1726959"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 214 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 214–217

```
215 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 0> (lvalue, rvalue)
```

<a id="sym-1726960"></a>

## boost::polygon::operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 226 · function

```
boost::polygon::operators::operator *(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 226–229

```
227 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 1> (lvalue, rvalue)
```

<a id="sym-1726961"></a>

## boost::polygon::operators::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 238 · function

```
boost::polygon::operators::operator &(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 238–241

```
239 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 1> (lvalue, rvalue)
```

<a id="sym-1726962"></a>

## boost::polygon::operators::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 250 · function

```
boost::polygon::operators::operator ^(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 250–253

```
251 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 2> (lvalue, rvalue)
```

<a id="sym-1726963"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 263 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 263–266

```
264 Возвращает polygon_45_set_view<geometry_type_1, geometry_type_2, 3> (lvalue, rvalue)
```

<a id="sym-1726964"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 274 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 274–276

```
275 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 0>(lvalue, rvalue)
```

<a id="sym-1726965"></a>

## boost::polygon::operators::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 284 · function

```
boost::polygon::operators::operator |=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 284–286

```
285 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 0>(lvalue, rvalue)
```

<a id="sym-1726966"></a>

## boost::polygon::operators::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 295 · function

```
boost::polygon::operators::operator *=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 295–297

```
296 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 1>(lvalue, rvalue)
```

<a id="sym-1726967"></a>

## boost::polygon::operators::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 305 · function

```
boost::polygon::operators::operator &=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 305–307

```
306 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 1>(lvalue, rvalue)
```

<a id="sym-1726968"></a>

## boost::polygon::operators::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 316 · function

```
boost::polygon::operators::operator ^=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 316–318

```
317 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 2>(lvalue, rvalue)
```

<a id="sym-1726969"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 326 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,const geometry_type_2 & rvalue)
```

AST · строки 326–328

```
327 Возвращает self_assignment_boolean_op_45<geometry_type_1, geometry_type_2, 3>(lvalue, rvalue)
```

<a id="sym-1726970"></a>

## boost::polygon::operators::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 337 · function

```
boost::polygon::operators::operator +=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает resize(lvalue, rvalue)
```

<a id="sym-1726971"></a>

## boost::polygon::operators::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 348 · function

```
boost::polygon::operators::operator -=(geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

Возвращает результат resize с аргументами lvalue, -rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–350

```
349 Возвращает resize(lvalue, -rvalue)
```

<a id="sym-1726972"></a>

## boost::polygon::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 359 · function

```
boost::polygon::operators::operator +(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 359–363

```
360 Объявляет — geometry_type_1 retval(lvalue);
361 Обновляет retval операцией += с rvalue
362 Возвращает retval
```

<a id="sym-1726973"></a>

## boost::polygon::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_set_view.hpp, строка 372 · function

```
boost::polygon::operators::operator -(const geometry_type_1 & lvalue,coordinate_type_1 rvalue)
```

AST · строки 372–376

```
373 Объявляет — geometry_type_1 retval(lvalue);
374 Обновляет retval операцией -= с rvalue
375 Возвращает retval
```

<a id="sym-1726974"></a>

## boost::polygon::polygon_45_touch::merge_property_maps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 19 · function

```
void boost::polygon::polygon_45_touch::merge_property_maps(property_map & mp,const property_map & mp2,bool subtract=false)
```

AST · строки 19–54

```
20 Объявляет — property_map newmp;
21 Вызывает newmp.reserve(mp.size() + mp2.size())
22 Объявляет — std::size_t i = 0;
23 Объявляет — std::size_t j = 0;
24 Цикл с условием — while(i != mp.size() && j != mp2.size())
25   Если (mp[i].first < mp2[j].first)
26     Вызывает newmp.push_back(mp[i])
27     Операция — ++i
28   Иначе
28     Если (mp[i].first > mp2[j].first)
29       Вызывает newmp.push_back(mp2[j])
30       Если (subtract)
30         Обновляет newmp.back().second операцией *= с -1
31       Операция — ++j
32     Иначе
33       Объявляет — int count = mp[i].second;
34       Если (subtract)
34         Обновляет count операцией -= с mp2[j].second
35       Иначе
35         Обновляет count операцией += с mp2[j].second
36       Если (count)
37         Вызывает newmp.push_back(mp[i])
38         Записывает в newmp.back().second значение count
40       Операция — ++i
41       Операция — ++j
44 Цикл с условием — while(i != mp.size())
45   Вызывает newmp.push_back(mp[i])
46   Операция — ++i
48 Цикл с условием — while(j != mp2.size())
49   Вызывает newmp.push_back(mp2[j])
50   Если (subtract)
50     Обновляет newmp.back().second операцией *= с -1
51   Операция — ++j
53 Вызывает mp.swap(newmp)
```

<a id="sym-1726975"></a>

## boost::polygon::polygon_45_touch::CountTouch::CountTouch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 58 · function

```
boost::polygon::polygon_45_touch::CountTouch::CountTouch()
```

AST · строки 58–58

```
58 Инициализирует — : counts()
58 Пустое тело функции.
```

<a id="sym-1726976"></a>

## boost::polygon::polygon_45_touch::CountTouch::CountTouch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 61 · function

```
boost::polygon::polygon_45_touch::CountTouch::CountTouch(const CountTouch & count)
```

AST · строки 61–61

```
61 Инициализирует — : counts(count.counts)
61 Пустое тело функции.
```

<a id="sym-1726977"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 62 · function

```
bool boost::polygon::polygon_45_touch::CountTouch::operator ==(const CountTouch & count) const
```

Результат определяет оператор == для левого операнда counts и правого операнда count.counts.

AST · строки 62–62

```
62 Возвращает counts == count.counts
```

<a id="sym-1726978"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 63 · function

```
bool boost::polygon::polygon_45_touch::CountTouch::operator !=(const CountTouch & count) const
```

AST · строки 63–63

```
63 Возвращает !((*this) == count)
```

<a id="sym-1726979"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 65 · function

```
CountTouch & boost::polygon::polygon_45_touch::CountTouch::operator =(const CountTouch & count)
```

Границы Ctags · строки 65–65

```
65 Записывает в counts значение count.counts
65 Возвращает *this
```

<a id="sym-1726980"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 66 · function

```
int & boost::polygon::polygon_45_touch::CountTouch::operator [](int index)
```

Границы Ctags · строки 66–75

```
67 Объявляет — std::vector<std::pair<int, int> >::iterator itr = std::lower_bound(counts.begin(), counts.end(), std::make_pair(index, int(0)));
70 Если (itr != counts.end() && itr->first == index)
71   Возвращает itr->second
73 Записывает в itr значение counts.insert(itr, std::make_pair(index, int(0)))
74 Возвращает itr->second
```

<a id="sym-1726981"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 85 · function

```
CountTouch & boost::polygon::polygon_45_touch::CountTouch::operator +=(const CountTouch & count)
```

Границы Ctags · строки 85–88

```
86 Вызывает merge_property_maps(counts, count.counts, false)
87 Возвращает *this
```

<a id="sym-1726982"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 89 · function

```
CountTouch & boost::polygon::polygon_45_touch::CountTouch::operator -=(const CountTouch & count)
```

Границы Ctags · строки 89–92

```
90 Вызывает merge_property_maps(counts, count.counts, true)
91 Возвращает *this
```

<a id="sym-1726983"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 93 · function

```
CountTouch boost::polygon::polygon_45_touch::CountTouch::operator +(const CountTouch & count) const
```

AST · строки 93–95

```
94 Возвращает CountTouch(*this)+=count
```

<a id="sym-1726984"></a>

## boost::polygon::polygon_45_touch::CountTouch::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 96 · function

```
CountTouch boost::polygon::polygon_45_touch::CountTouch::operator -(const CountTouch & count) const
```

AST · строки 96–98

```
97 Возвращает CountTouch(*this)-=count
```

<a id="sym-1726985"></a>

## boost::polygon::polygon_45_touch::CountTouch::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 99 · function

```
CountTouch boost::polygon::polygon_45_touch::CountTouch::invert() const
```

AST · строки 99–103

```
100 Объявляет — CountTouch retval;
101 Обновляет retval операцией -= с *this
102 Возвращает retval
```

<a id="sym-1726986"></a>

## boost::polygon::polygon_45_touch::process_previous_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 111 · function

```
void boost::polygon::polygon_45_touch::process_previous_x(cT & output)
```

AST · строки 111–128

```
112 Объявляет — std::map<Unit, std::set<int> >& y_prop_map = output.first.second;
113 Цикл — for(typename std::map<Unit, std::set<int> >::iterator itr = y_prop_map.begin(); itr != y_prop_map.end(); ++itr)
115   Цикл — for(std::set<int>::iterator inner_itr = itr->second.begin(); inner_itr != itr->second.end(); ++inner_itr)
117     Объявляет — std::set<int>& output_edges = (*(output.second))[*inner_itr];
118     Объявляет — std::set<int>::iterator inner_inner_itr = inner_itr;
119     Операция — ++inner_inner_itr
120     Цикл — for( ; inner_inner_itr != itr->second.end(); ++inner_inner_itr)
121       Вызывает output_edges.insert(output_edges.end(), *inner_inner_itr)
122       Объявляет — std::set<int>& output_edges_2 = (*(output.second))[*inner_inner_itr];
123       Вызывает output_edges_2.insert(output_edges_2.end(), *inner_itr)
127 Вызывает y_prop_map.clear()
```

<a id="sym-1726987"></a>

## boost::polygon::polygon_45_touch::touch_45_output_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 132 · function

```
void boost::polygon::polygon_45_touch::touch_45_output_functor::operator ()(cT & output,const CountTouch & count1,const CountTouch & count2,const Point & pt,int,direction_1d)
```

AST · строки 132–151

```
134 Объявляет — Unit& x = output.first.first;
135 Объявляет — std::map<Unit, std::set<int> >& y_prop_map = output.first.second;
136 Если (pt.x() != x)
136   Вызывает process_previous_x(output)
137 Записывает в x значение pt.x()
138 Объявляет — std::set<int>& output_set = y_prop_map[pt.y()];
139 Цикл — for(std::vector<std::pair<int, int> >::const_iterator itr1 = count1.counts.begin(); itr1 != count1.counts.end(); ++itr1)
141   Если (itr1->second > 0)
142     Вызывает output_set.insert(output_set.end(), itr1->first)
145 Цикл — for(std::vector<std::pair<int, int> >::const_iterator itr2 = count2.counts.begin(); itr2 != count2.counts.end(); ++itr2)
147   Если (itr2->second > 0)
148     Вызывает output_set.insert(output_set.end(), itr2->first)
```

<a id="sym-1726988"></a>

## boost::polygon::polygon_45_touch::lessVertex45Compact::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 158 · function

```
bool boost::polygon::polygon_45_touch::lessVertex45Compact::operator ()(const Vertex45Compact & l,const Vertex45Compact & r)
```

Результат определяет оператор < для левого операнда l.first и правого операнда r.first.

AST · строки 158–160

```
159 Возвращает l.first < r.first
```

<a id="sym-1726989"></a>

## boost::polygon::polygon_45_touch::performTouch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 189 · function

```
void boost::polygon::polygon_45_touch::performTouch(graph_type & graph,TouchSetData & tsd)
```

AST · строки 189–217

```
191 Вызывает polygon_sort(tsd.begin(), tsd.end(), lessVertex45Compact())
192 Операция — typedef std::vector<std::pair<Point, typename boolean_op_45<Unit>::template Scan45CountT<CountTouch> > > TSD;
193 Объявляет — TSD tsd_;
194 Вызывает tsd_.reserve(tsd.size())
195 Цикл — for(typename TouchSetData::iterator itr = tsd.begin(); itr != tsd.end(); )
196   Объявляет — typename TouchSetData::iterator itr2 = itr;
197   Операция — ++itr2
198   Цикл — for(; itr2 != tsd.end() && itr2->first == itr->first; ++itr2)
199     Обновляет (itr->second) операцией += с (itr2->second)
201   Вызывает tsd_.push_back(std::make_pair(itr->first, itr->second))
202   Записывает в itr значение itr2
204 Объявляет — std::pair<std::pair<Unit, std::map<Unit, std::set<int> > >, graph_type*> output (std::make_pair(std::make_pair((std::numeric_limits<Unit>::max)(), std::map<Unit, std::set<int> >()), &graph));
206 Объявляет — typename boolean_op_45<Unit>::template Scan45<CountTouch, touch_45_output_functor> scanline;
207 Цикл — for(typename TSD::iterator itr = tsd_.begin(); itr != tsd_.end(); )
208   Объявляет — typename TSD::iterator itr2 = itr;
209   Операция — ++itr2
210   Цикл с условием — while(itr2 != tsd_.end() && itr2->first.x() == itr->first.x())
211     Операция — ++itr2
213   Вызывает scanline.scan(output, itr, itr2)
214   Записывает в itr значение itr2
216 Вызывает process_previous_x(output)
```

<a id="sym-1726990"></a>

## boost::polygon::polygon_45_touch::populateTouchSetData

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_45_touch.hpp, строка 220 · function

```
void boost::polygon::polygon_45_touch::populateTouchSetData(TouchSetData & tsd,iT begin,iT end,int nodeCount)
```

AST с фрагментами · строки 220–231

```
221 Цикл — for( ; begin != end; ++begin)
222   Объявляет — Vertex45Compact vertex;
223   Обновляет vertex.first операцией = typename с Vertex45Compact::first_type(begin->pt.x() * 2, begin->pt.y() * 2)
224   Вызывает tsd.push_back(vertex)
225   Цикл — for(unsigned int i = 0; i < 4; ++i)
226     Если (begin->count[i])
227       Обновляет tsd.back().second[i][nodeCount] операцией += с begin->count[i]
```

<a id="sym-1726991"></a>

## boost::polygon::insert_into_view_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 15 · prototype

```
void boost::polygon::insert_into_view_arg(value_type & dest,const arg_type & arg,orientation_2d orient)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727015)

<a id="sym-1726992"></a>

## boost::polygon::polygon_90_set_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 26 · prototype

```
iterator_type boost::polygon::polygon_90_set_traits::begin(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727010)

<a id="sym-1726993"></a>

## boost::polygon::polygon_90_set_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 27 · prototype

```
iterator_type boost::polygon::polygon_90_set_traits::end(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727011)

<a id="sym-1726994"></a>

## boost::polygon::polygon_90_set_traits::orient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 29 · prototype

```
orientation_2d boost::polygon::polygon_90_set_traits::orient(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727012)

<a id="sym-1726995"></a>

## boost::polygon::polygon_90_set_traits::clean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 31 · prototype

```
bool boost::polygon::polygon_90_set_traits::clean(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727013)

<a id="sym-1726996"></a>

## boost::polygon::polygon_90_set_traits::sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 33 · prototype

```
bool boost::polygon::polygon_90_set_traits::sorted(const polygon_90_set_view<ltype,rtype,op_type> & polygon_set)
```

[Разбор связанной реализации](symbols-1728.md#sym-1727014)

<a id="sym-1726997"></a>

## boost::polygon::compute_90_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 39 · function

```
void boost::polygon::compute_90_set_value::value(value_type & output_,const ltype & lvalue_,const rtype & rvalue_,orientation_2d orient_)
```

AST · строки 39–50

```
40 Объявляет — value_type linput_(orient_);
41 Объявляет — value_type rinput_(orient_);
42 Объявляет — orientation_2d orient_l = polygon_90_set_traits<ltype>::orient(lvalue_);
43 Объявляет — orientation_2d orient_r = polygon_90_set_traits<rtype>::orient(rvalue_);
46 Вызывает insert_into_view_arg(linput_, lvalue_, orient_l)
47 Вызывает insert_into_view_arg(rinput_, rvalue_, orient_r)
48 Вызывает output_.applyBooleanBinaryOp(linput_.begin(), linput_.end(), rinput_.begin(), rinput_.end(), boolean_op::BinaryCount<op_type>())
```

<a id="sym-1726998"></a>

## boost::polygon::compute_90_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 56 · function

```
void boost::polygon::compute_90_set_value::value(value_type & output_,const polygon_90_set_data<lcoord> & lvalue_,const polygon_90_set_data<rcoord> & rvalue_,orientation_2d orient_)
```

AST · строки 56–86

```
58 Объявляет — orientation_2d orient_l = lvalue_.orient();
59 Объявляет — orientation_2d orient_r = rvalue_.orient();
60 Объявляет — value_type linput_(orient_);
61 Объявляет — value_type rinput_(orient_);
64 Если ((orient_ == orient_l) && (orient_== orient_r))
65   Вызывает lvalue_.sort()
66   Вызывает rvalue_.sort()
67   Вызывает output_.applyBooleanBinaryOp(lvalue_.begin(), lvalue_.end(), rvalue_.begin(), rvalue_.end(), boolean_op::BinaryCount<op_type>())
69 Иначе
69   Если ((orient_ != orient_l) && (orient_!= orient_r))
71     Вызывает insert_into_view_arg(linput_, lvalue_, orient_l)
72     Вызывает insert_into_view_arg(rinput_, rvalue_, orient_r)
73     Вызывает output_.applyBooleanBinaryOp(linput_.begin(), linput_.end(), rinput_.begin(), rinput_.end(), boolean_op::BinaryCount<op_type>())
75   Иначе
75     Если (orient_ != orient_l)
76       Вызывает insert_into_view_arg(linput_, lvalue_, orient_l)
77       Вызывает rvalue_.sort()
78       Вызывает output_.applyBooleanBinaryOp(linput_.begin(), linput_.end(), rvalue_.begin(), rvalue_.end(), boolean_op::BinaryCount<op_type>())
80     Иначе
80       Если (orient_ != orient_r)
81         Вызывает insert_into_view_arg(rinput_, rvalue_, orient_r)
82         Вызывает lvalue_.sort()
83         Вызывает output_.applyBooleanBinaryOp(lvalue_.begin(), lvalue_.end(), rinput_.begin(), rinput_.end(), boolean_op::BinaryCount<op_type>())
```

<a id="sym-1726999"></a>

## boost::polygon::compute_90_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 92 · function

```
void boost::polygon::compute_90_set_value::value(value_type & output_,const polygon_90_set_data<lcoord> & lvalue_,const rtype & rvalue_,orientation_2d orient_)
```

AST · строки 92–102

```
94 Объявляет — value_type rinput_(orient_);
95 Вызывает lvalue_.sort()
96 Объявляет — orientation_2d orient_r = polygon_90_set_traits<rtype>::orient(rvalue_);
99 Вызывает insert_into_view_arg(rinput_, rvalue_, orient_r)
100 Вызывает output_.applyBooleanBinaryOp(lvalue_.begin(), lvalue_.end(), rinput_.begin(), rinput_.end(), boolean_op::BinaryCount<op_type>())
```

<a id="sym-1727000"></a>

## boost::polygon::compute_90_set_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/polygon/detail/polygon_90_set_view.hpp, строка 108 · function

```
void boost::polygon::compute_90_set_value::value(value_type & output_,const ltype & lvalue_,const polygon_90_set_data<rcoord> & rvalue_,orientation_2d orient_)
```

AST · строки 108–119

```
110 Объявляет — value_type linput_(orient_);
111 Объявляет — orientation_2d orient_l = polygon_90_set_traits<ltype>::orient(lvalue_);
112 Вызывает insert_into_view_arg(linput_, lvalue_, orient_l)
113 Вызывает rvalue_.sort()
117 Вызывает output_.applyBooleanBinaryOp(linput_.begin(), linput_.end(), rvalue_.begin(), rvalue_.end(), boolean_op::BinaryCount<op_type>())
```

