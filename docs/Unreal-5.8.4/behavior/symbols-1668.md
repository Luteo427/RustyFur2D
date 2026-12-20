# Записи 1667001–1668000

[По модулям](README.md) · [Предыдущий том](symbols-1667.md) · [Следующий том](symbols-1669.md)

<a id="sym-1667001"></a>

## boost::histogram::axis::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 221 · prototype

```
boost::histogram::axis::category(std::initializer_list<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667002"></a>

## boost::histogram::axis::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 225 · prototype

```
boost::histogram::axis::category(std::initializer_list<T>,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667003"></a>

## boost::histogram::axis::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 230 · prototype

```
boost::histogram::axis::category(std::initializer_list<T>,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667004"></a>

## boost::histogram::axis::integer::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 58 · prototype

```
boost::histogram::axis::integer::integer()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667005"></a>

## boost::histogram::axis::integer::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 73 · function

```
boost::histogram::axis::integer::integer(value_type start,value_type stop,metadata_type meta={},options_type options={})
```

AST · строки 73–94

```
75 Инициализирует — : metadata_base(std::move(meta)) , size_(static_cast<index_type>(stop - start)) , min_(start)
78 Операция — static_assert( std::is_integral<value_type>::value || std::is_floating_point<value_type>::value, "integer axis requires floating point or integral type");
82 Операция — static_assert(!(options.test(option::circular) && options.test(option::growth)), "circular and growth options are mutually exclusive");
85 Операция — static_assert( std::is_floating_point<value_type>::value || !((options.test(option::growth) || options.test(option::circular)) && (options.test(option::overflow) || options.test(option::underflow))), "circular or growing integer axis with integral type " "cannot have entries in underflow or overflow bins");
92 Если (!(stop >= start))
93   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("stop >= start required"))
```

<a id="sym-1667006"></a>

## boost::histogram::axis::integer::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 97 · function

```
boost::histogram::axis::integer::integer(const integer & src,index_type begin,index_type end,unsigned merge)
```

AST · строки 97–103

```
98 Инициализирует — : integer(src.value(begin), src.value(end), src.metadata())
99 Если (merge > 1)
100   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot merge bins for integer axis"))
101 Если (options_type::test(option::circular) && !(begin == 0 && end == src.size()))
102   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot shrink circular axis"))
```

<a id="sym-1667007"></a>

## boost::histogram::axis::integer::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 106 · function

```
index_type boost::histogram::axis::integer::index(value_type x) const
```

AST · строки 106–110

```
107 Возвращает index_impl(options_type::test(axis::option::circular), std::is_floating_point<value_type>{}, static_cast<double>(x - min_))
```

<a id="sym-1667008"></a>

## boost::histogram::axis::integer::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 113 · function

```
auto boost::histogram::axis::integer::update(value_type x)
```

AST · строки 113–137

```
114 Объявляет — auto impl = [this](long x) -> std::pair<index_type, index_type> { const auto i = x - min_; if (i >= 0) { const auto k = static_cast<axis::index_type>(i); if (k < size()) return {k, 0}; const auto n = k - size() + 1; size_ += n; return {k, -n}; } const auto k = static_cast<axis::index_type>( detail::static_if<std::is_floating_point<value_type>>( [](auto x) { return std::floor(x); }, [](auto x) { return x; }, i)); min_ += k; size_ -= k; return {0, -k}; };
131 Возвращает detail::static_if<std::is_floating_point<value_type>>( [this, impl](auto x) -> std::pair<index_type, index_type> { if (std::isfinite(x)) return impl(static_cast<long>(std::floor(x))); return {x < 0 ? -1 : this->size(), 0}; }, impl, x)
```

<a id="sym-1667009"></a>

## boost::histogram::axis::integer::update::__anon2b7aa0cf0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 114 · function

```
std::pair<index_type,index_type> boost::histogram::axis::integer::update::__anon2b7aa0cf0102(long x)
```

Лямбда AST · строки 114–129

```
114 Захват лямбды — [this]
115 Объявляет — const auto i = x - min_;
116 Если (i >= 0)
117   Объявляет — const auto k = static_cast<axis::index_type>(i);
118   Если (k < size())
118     Возвращает {k, 0}
119   Объявляет — const auto n = k - size() + 1;
120   Обновляет size_ операцией += с n
121   Возвращает {k, -n}
123 Объявляет — const auto k = static_cast<axis::index_type>( detail::static_if<std::is_floating_point<value_type>>( [](auto x) { return std::floor(x); }, [](auto x) { return x; }, i));
126 Обновляет min_ операцией += с k
127 Обновляет size_ операцией -= с k
128 Возвращает {0, -k}
```

<a id="sym-1667010"></a>

## boost::histogram::axis::integer::update::__anon2b7aa0cf0102::__anon2b7aa0cf0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 125 · function

```
boost::histogram::axis::integer::update::__anon2b7aa0cf0102::__anon2b7aa0cf0202(auto x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1667010)

<a id="sym-1667011"></a>

## boost::histogram::axis::integer::update::__anon2b7aa0cf0102::__anon2b7aa0cf0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 125 · function

```
boost::histogram::axis::integer::update::__anon2b7aa0cf0102::__anon2b7aa0cf0302(auto x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1667011)

<a id="sym-1667012"></a>

## boost::histogram::axis::integer::update::__anon2b7aa0cf0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 132 · function

```
std::pair<index_type,index_type> boost::histogram::axis::integer::update::__anon2b7aa0cf0402(auto x)
```

Лямбда AST · строки 132–135

```
132 Захват лямбды — [this, impl]
133 Если (std::isfinite(x))
133   Возвращает impl(static_cast<long>(std::floor(x)))
134 Возвращает {x < 0 ? -1 : this->size(), 0}
```

<a id="sym-1667013"></a>

## boost::histogram::axis::integer::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 140 · function

```
value_type boost::histogram::axis::integer::value(local_index_type i) const
```

AST · строки 140–147

```
141 Если (!options_type::test(option::circular) && std::is_floating_point<value_type>::value)
143   Если (i < 0)
143     Возвращает detail::lowest<value_type>()
144   Если (i > size())
144     Возвращает detail::highest<value_type>()
146 Возвращает min_ + i
```

<a id="sym-1667014"></a>

## boost::histogram::axis::integer::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 150 · function

```
decltype(auto) boost::histogram::axis::integer::bin(index_type idx) const
```

AST · строки 150–154

```
151 Возвращает detail::static_if<std::is_floating_point<value_type>>( [this](auto idx) { return interval_view<integer>(*this, idx); }, [this](auto idx) { return this->value(idx); }, idx)
```

<a id="sym-1667015"></a>

## boost::histogram::axis::integer::bin::__anon2b7aa0cf0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 152 · function

```
boost::histogram::axis::integer::bin::__anon2b7aa0cf0502(auto idx)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this]
152 Возвращает interval_view<integer>(*this, idx)
```

<a id="sym-1667016"></a>

## boost::histogram::axis::integer::bin::__anon2b7aa0cf0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 153 · function

```
boost::histogram::axis::integer::bin::__anon2b7aa0cf0602(auto idx)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает this->value(idx)
```

<a id="sym-1667017"></a>

## boost::histogram::axis::integer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 157 · function

```
index_type boost::histogram::axis::integer::size() const
```

AST · строки 157–157

```
157 Возвращает size_
```

<a id="sym-1667018"></a>

## boost::histogram::axis::integer::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 160 · function

```
unsigned boost::histogram::axis::integer::options()
```

AST · строки 160–160

```
160 Возвращает options_type::value
```

<a id="sym-1667019"></a>

## boost::histogram::axis::integer::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 163 · function

```
bool boost::histogram::axis::integer::inclusive()
```

AST · строки 163–171

```
168 Объявляет — constexpr bool full_flow = options_type().test(option::underflow | option::overflow);
169 Возвращает full_flow || (std::is_integral<value_type>::value && (options() & (option::growth | option::circular)))
```

<a id="sym-1667020"></a>

## boost::histogram::axis::integer::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 174 · function

```
bool boost::histogram::axis::integer::operator ==(const integer<V,M,O> & o) const
```

AST · строки 174–177

```
175 Возвращает size() == o.size() && min_ == o.min_ && detail::relaxed_equal{}(this->metadata(), o.metadata())
```

<a id="sym-1667021"></a>

## boost::histogram::axis::integer::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 180 · function

```
bool boost::histogram::axis::integer::operator !=(const integer<V,M,O> & o) const
```

AST · строки 180–182

```
181 Возвращает !operator==(o)
```

<a id="sym-1667022"></a>

## boost::histogram::axis::integer::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 185 · function

```
void boost::histogram::axis::integer::serialize(Archive & ar,unsigned)
```

AST · строки 185–189

```
186 Операция — ar& make_nvp("size", size_)
187 Операция — ar& make_nvp("meta", this->metadata())
188 Операция — ar& make_nvp("min", min_)
```

<a id="sym-1667023"></a>

## boost::histogram::axis::integer::index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 194 · function

```
index_type boost::histogram::axis::integer::index_impl(std::false_type,B,double z) const
```

AST · строки 194–197

```
195 Если (z < size())
195   Возвращает z >= 0 ? static_cast<index_type>(z) : -1
196 Возвращает size()
```

<a id="sym-1667024"></a>

## boost::histogram::axis::integer::index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 200 · function

```
index_type boost::histogram::axis::integer::index_impl(std::true_type,std::false_type,double z) const
```

AST · строки 200–202

```
201 Возвращает static_cast<index_type>(z - std::floor(z / size()) * size())
```

<a id="sym-1667025"></a>

## boost::histogram::axis::integer::index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 205 · function

```
index_type boost::histogram::axis::integer::index_impl(std::true_type,std::true_type,double z) const
```

AST · строки 205–208

```
206 Если (std::isfinite(z))
206   Возвращает index_impl(std::true_type{}, std::false_type{}, z)
207 Возвращает z < size() ? -1 : size()
```

<a id="sym-1667026"></a>

## boost::histogram::axis::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 220 · prototype

```
boost::histogram::axis::integer(T,T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667027"></a>

## boost::histogram::axis::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 223 · prototype

```
boost::histogram::axis::integer(T,T,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667028"></a>

## boost::histogram::axis::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/integer.hpp, строка 228 · prototype

```
boost::histogram::axis::integer(T,T,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667029"></a>

## boost::histogram::axis::interval_view::interval_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 24 · function

```
boost::histogram::axis::interval_view::interval_view(const Axis & axis,index_type idx)
```

AST · строки 24–24

```
24 Инициализирует — : axis_(axis), idx_(idx)
24 Пустое тело функции.
```

<a id="sym-1667030"></a>

## boost::histogram::axis::interval_view::interval_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 26 · prototype

```
boost::histogram::axis::interval_view::interval_view(Axis && axis,index_type idx)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1667031"></a>

## boost::histogram::axis::interval_view::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 29 · function

```
decltype(auto) boost::histogram::axis::interval_view::lower() const
```

Возвращает результат axis_.value с аргументами idx_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает axis_.value(idx_)
```

<a id="sym-1667032"></a>

## boost::histogram::axis::interval_view::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 31 · function

```
decltype(auto) boost::histogram::axis::interval_view::upper() const
```

Возвращает результат axis_.value с аргументами idx_ + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает axis_.value(idx_ + 1)
```

<a id="sym-1667033"></a>

## boost::histogram::axis::interval_view::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 33 · function

```
decltype(auto) boost::histogram::axis::interval_view::center() const
```

Возвращает результат axis_.value с аргументами idx_ + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает axis_.value(idx_ + 0.5)
```

<a id="sym-1667034"></a>

## boost::histogram::axis::interval_view::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 35 · function

```
decltype(auto) boost::histogram::axis::interval_view::width() const
```

AST · строки 35–35

```
35 Возвращает upper() - lower()
```

<a id="sym-1667035"></a>

## boost::histogram::axis::interval_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 38 · function

```
bool boost::histogram::axis::interval_view::operator ==(const BinType & rhs) const
```

AST · строки 38–40

```
39 Возвращает lower() == rhs.lower() && upper() == rhs.upper()
```

<a id="sym-1667036"></a>

## boost::histogram::axis::interval_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/interval_view.hpp, строка 43 · function

```
bool boost::histogram::axis::interval_view::operator !=(const BinType & rhs) const
```

AST · строки 43–45

```
44 Возвращает !operator==(rhs)
```

<a id="sym-1667037"></a>

## boost::histogram::axis::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 25 · function

```
boost::histogram::axis::iterator::iterator(const Axis & axis,index_type idx)
```

AST · строки 25–26

```
26 Инициализирует — : iterator::iterator_adaptor_(idx), axis_(axis)
26 Пустое тело функции.
```

<a id="sym-1667038"></a>

## boost::histogram::axis::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 29 · function

```
reference boost::histogram::axis::iterator::operator *() const
```

AST · строки 29–29

```
29 Возвращает axis_.bin(this->base())
```

<a id="sym-1667039"></a>

## boost::histogram::axis::iterator_mixin::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 43 · function

```
const_iterator boost::histogram::axis::iterator_mixin::begin() const
```

AST · строки 43–45

```
44 Возвращает const_iterator(*static_cast<const Derived*>(this), 0)
```

<a id="sym-1667040"></a>

## boost::histogram::axis::iterator_mixin::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 48 · function

```
const_iterator boost::histogram::axis::iterator_mixin::end() const
```

AST · строки 48–51

```
49 Возвращает const_iterator(*static_cast<const Derived*>(this), static_cast<const Derived*>(this)->size())
```

<a id="sym-1667041"></a>

## boost::histogram::axis::iterator_mixin::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 54 · function

```
const_reverse_iterator boost::histogram::axis::iterator_mixin::rbegin() const
```

AST · строки 54–56

```
55 Возвращает std::make_reverse_iterator(end())
```

<a id="sym-1667042"></a>

## boost::histogram::axis::iterator_mixin::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/iterator.hpp, строка 59 · function

```
const_reverse_iterator boost::histogram::axis::iterator_mixin::rend() const
```

AST · строки 59–61

```
60 Возвращает std::make_reverse_iterator(begin())
```

<a id="sym-1667043"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 44 · prototype

```
boost::histogram::axis::metadata_base::metadata_base()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667044"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 45 · prototype

```
boost::histogram::axis::metadata_base::metadata_base(const metadata_base &)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667045"></a>

## boost::histogram::axis::metadata_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 46 · prototype

```
metadata_base & boost::histogram::axis::metadata_base::operator =(const metadata_base &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667046"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 49 · function

```
boost::histogram::axis::metadata_base::metadata_base(metadata_base && o)
```

AST · строки 49–49

```
49 Инициализирует — : data_(std::move(o.data_))
49 Пустое тело функции.
```

<a id="sym-1667047"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 50 · function

```
boost::histogram::axis::metadata_base::metadata_base(metadata_type && o)
```

AST · строки 50–50

```
50 Инициализирует — : data_(std::move(o))
50 Пустое тело функции.
```

<a id="sym-1667048"></a>

## boost::histogram::axis::metadata_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 52 · function

```
metadata_base & boost::histogram::axis::metadata_base::operator =(metadata_base && o)
```

Границы Ctags · строки 52–55

```
53 Записывает в data_ значение std::move(o.data_)
54 Возвращает *this
```

<a id="sym-1667049"></a>

## boost::histogram::axis::metadata_base::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 59 · function

```
metadata_type & boost::histogram::axis::metadata_base::metadata()
```

Границы Ctags · строки 59–59

```
59 Возвращает data_
```

<a id="sym-1667050"></a>

## boost::histogram::axis::metadata_base::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 62 · function

```
metadata_type & boost::histogram::axis::metadata_base::metadata() const
```

Границы Ctags · строки 62–62

```
62 Возвращает data_
```

<a id="sym-1667051"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 76 · prototype

```
boost::histogram::axis::metadata_base::metadata_base()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667052"></a>

## boost::histogram::axis::metadata_base::metadata_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 78 · function

```
boost::histogram::axis::metadata_base::metadata_base(metadata_type &&)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1667053"></a>

## boost::histogram::axis::metadata_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 79 · function

```
metadata_base & boost::histogram::axis::metadata_base::operator =(metadata_type &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 79–79

```
79 Возвращает *this
```

<a id="sym-1667054"></a>

## boost::histogram::axis::metadata_base::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 82 · function

```
metadata_type & boost::histogram::axis::metadata_base::metadata()
```

Границы Ctags · строки 82–84

```
83 Возвращает static_cast<const metadata_base&>(*this).metadata()
```

<a id="sym-1667055"></a>

## boost::histogram::axis::metadata_base::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/metadata_base.hpp, строка 86 · function

```
metadata_type & boost::histogram::axis::metadata_base::metadata() const
```

Границы Ctags · строки 86–89

```
87 Объявляет — static metadata_type data;
88 Возвращает data
```

<a id="sym-1667056"></a>

## boost::histogram::axis::option::bitset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/option.hpp, строка 30 · function

```
auto boost::histogram::axis::option::bitset::test(bitset<B>)
```

AST · строки 30–33

```
32 Возвращает std::integral_constant<bool, static_cast<bool>((Bits & B) == (B + 0))>{}
```

<a id="sym-1667057"></a>

## boost::histogram::axis::option::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/option.hpp, строка 38 · function

```
auto boost::histogram::axis::option::operator |(bitset<B1>,bitset<B2>)
```

AST · строки 38–40

```
39 Возвращает bitset<(B1 | B2)>{}
```

<a id="sym-1667058"></a>

## boost::histogram::axis::option::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/option.hpp, строка 44 · function

```
auto boost::histogram::axis::option::operator &(bitset<B1>,bitset<B2>)
```

AST · строки 44–46

```
45 Возвращает bitset<(B1 & B2)>{}
```

<a id="sym-1667059"></a>

## boost::histogram::axis::option::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/option.hpp, строка 50 · function

```
auto boost::histogram::axis::option::operator -(bitset<B1>,bitset<B2>)
```

AST · строки 50–52

```
51 Возвращает bitset<(B1 & ~B2)>{}
```

<a id="sym-1667060"></a>

## boost::histogram::detail::ostream_any_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 45 · function

```
decltype(os<<t) boost::histogram::detail::ostream_any_impl(OStream & os,const T & t,priority<1>)
```

AST · строки 45–47

```
46 Возвращает os << t
```

<a id="sym-1667061"></a>

## boost::histogram::detail::ostream_any_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 50 · function

```
OStream & boost::histogram::detail::ostream_any_impl(OStream & os,const T &,priority<0>)
```

Границы Ctags · строки 50–52

```
51 Возвращает os << type_name<T>()
```

<a id="sym-1667062"></a>

## boost::histogram::detail::ostream_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 55 · function

```
OStream & boost::histogram::detail::ostream_any(OStream & os,const T & t)
```

Возвращает результат ostream_any_impl с аргументами os, t, priority<1>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–57

```
56 Возвращает ostream_any_impl(os, t, priority<1>{})
```

<a id="sym-1667063"></a>

## boost::histogram::detail::ostream_any_quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 60 · function

```
OStream & boost::histogram::detail::ostream_any_quoted(OStream & os,const std::basic_string<Ts...> & s)
```

Границы Ctags · строки 60–62

```
61 Возвращает os << std::quoted(s)
```

<a id="sym-1667064"></a>

## boost::histogram::detail::ostream_any_quoted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 65 · function

```
OStream & boost::histogram::detail::ostream_any_quoted(OStream & os,const T & t)
```

Возвращает результат ostream_any с аргументами os, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–67

```
66 Возвращает ostream_any(os, t)
```

<a id="sym-1667065"></a>

## boost::histogram::detail::ostream_metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 70 · function

```
std::basic_ostream<Ts...> & boost::histogram::detail::ostream_metadata(std::basic_ostream<Ts...> & os,const T & t,const char * prefix=", ")
```

Границы Ctags · строки 70–80

```
72 Объявляет — std::streamsize count = 0;
74 Объявляет — auto g = make_count_guard(os, count);
75 Вызывает ostream_any(os, t)
77 Если (!count)
77   Возвращает os
78 Операция — os << prefix << "metadata="
79 Возвращает ostream_any_quoted(os, t)
```

<a id="sym-1667066"></a>

## boost::histogram::detail::ostream_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 83 · function

```
void boost::histogram::detail::ostream_options(OStream & os,const unsigned bits)
```

AST · строки 83–105

```
84 Объявляет — bool first = true;
85 Операция — os << ", options="
87 Операция — #define BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM(x) \ if (bits & axis::option::x) { \ if (first) \ first = false; \ else { \ os << " | "; \ } \ os << #x; \ }
97 Вызывает BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM(underflow)
98 Вызывает BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM(overflow)
99 Вызывает BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM(circular)
100 Вызывает BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM(growth)
102 Операция — #undef BOOST_HISTOGRAM_AXIS_OPTION_OSTREAM
104 Если (first)
104   Операция — os << "none"
```

<a id="sym-1667067"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 115 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const null_type &)
```

Границы Ctags · строки 115–117

```
116 Возвращает os
```

<a id="sym-1667068"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 120 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const interval_view<U> & i)
```

Границы Ctags · строки 120–123

```
122 Возвращает os << "[" << i.lower() << ", " << i.upper() << ")"
```

<a id="sym-1667069"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 126 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const polymorphic_bin<U> & i)
```

Границы Ctags · строки 126–130

```
128 Если (i.is_discrete())
128   Возвращает os << static_cast<double>(i)
129 Возвращает os << "[" << i.lower() << ", " << i.upper() << ")"
```

<a id="sym-1667070"></a>

## boost::histogram::axis::transform::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 134 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::transform::operator <<(std::basic_ostream<Ts...> & os,const id &)
```

Границы Ctags · строки 134–136

```
135 Возвращает os
```

<a id="sym-1667071"></a>

## boost::histogram::axis::transform::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 139 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::transform::operator <<(std::basic_ostream<Ts...> & os,const log &)
```

Границы Ctags · строки 139–141

```
140 Возвращает os << "transform::log{}"
```

<a id="sym-1667072"></a>

## boost::histogram::axis::transform::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 144 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::transform::operator <<(std::basic_ostream<Ts...> & os,const sqrt &)
```

Границы Ctags · строки 144–146

```
145 Возвращает os << "transform::sqrt{}"
```

<a id="sym-1667073"></a>

## boost::histogram::axis::transform::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 149 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::transform::operator <<(std::basic_ostream<Ts...> & os,const pow & p)
```

Границы Ctags · строки 149–151

```
150 Возвращает os << "transform::pow{" << p.power << "}"
```

<a id="sym-1667074"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 155 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const regular<Us...> & a)
```

Границы Ctags · строки 155–165

```
157 Операция — os << "regular("
158 Объявляет — const auto pos = os.tellp();
159 Операция — os << a.transform()
160 Если (os.tellp() > pos)
160   Операция — os << ", "
161 Операция — os << a.size() << ", " << a.value(0) << ", " << a.value(a.size())
162 Вызывает detail::ostream_metadata(os, a.metadata())
163 Вызывает detail::ostream_options(os, a.options())
164 Возвращает os << ")"
```

<a id="sym-1667075"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 168 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const integer<Us...> & a)
```

Границы Ctags · строки 168–174

```
170 Операция — os << "integer(" << a.value(0) << ", " << a.value(a.size())
171 Вызывает detail::ostream_metadata(os, a.metadata())
172 Вызывает detail::ostream_options(os, a.options())
173 Возвращает os << ")"
```

<a id="sym-1667076"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 177 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const variable<Us...> & a)
```

Границы Ctags · строки 177–184

```
179 Операция — os << "variable(" << a.value(0)
180 Цикл — for (index_type i = 1, n = a.size(); i <= n; ++i)
180   Операция — os << ", " << a.value(i)
181 Вызывает detail::ostream_metadata(os, a.metadata())
182 Вызывает detail::ostream_options(os, a.options())
183 Возвращает os << ")"
```

<a id="sym-1667077"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 187 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const category<Us...> & a)
```

Границы Ctags · строки 187–197

```
189 Операция — os << "category("
190 Цикл — for (index_type i = 0, n = a.size(); i < n; ++i)
191   Вызывает detail::ostream_any_quoted(os, a.value(i))
192   Операция — os << (i == (a.size() - 1) ? "" : ", ")
194 Вызывает detail::ostream_metadata(os, a.metadata())
195 Вызывает detail::ostream_options(os, a.options())
196 Возвращает os << ")"
```

<a id="sym-1667078"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 200 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const boolean<M> & a)
```

Границы Ctags · строки 200–205

```
202 Операция — os << "boolean("
203 Вызывает detail::ostream_metadata(os, a.metadata(), "")
204 Возвращает os << ")"
```

<a id="sym-1667079"></a>

## boost::histogram::axis::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 208 · function

```
std::basic_ostream<Ts...> & boost::histogram::axis::operator <<(std::basic_ostream<Ts...> & os,const variant<Us...> & v)
```

Границы Ctags · строки 208–212

```
210 Вызывает visit([&os](const auto& x) { detail::ostream_any(os, x); }, v)
211 Возвращает os
```

<a id="sym-1667080"></a>

## boost::histogram::axis::operator <<::__anonbb8feedc0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/ostream.hpp, строка 210 · function

```
boost::histogram::axis::operator <<::__anonbb8feedc0102(const auto& x)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&os]
210 Вызывает detail::ostream_any(os, x)
```

<a id="sym-1667081"></a>

## boost::histogram::axis::polymorphic_bin::polymorphic_bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 36 · function

```
boost::histogram::axis::polymorphic_bin::polymorphic_bin(value_type lower,value_type upper)
```

AST · строки 36–37

```
37 Инициализирует — : lower_or_value_(lower), upper_(upper)
37 Пустое тело функции.
```

<a id="sym-1667082"></a>

## boost::histogram::axis::polymorphic_bin::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 40 · function

```
boost::histogram::axis::polymorphic_bin::operator const value_type&() const
```

Границы Ctags · строки 40–40

```
40 Возвращает lower_or_value_
```

<a id="sym-1667083"></a>

## boost::histogram::axis::polymorphic_bin::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 43 · function

```
value_type boost::histogram::axis::polymorphic_bin::lower() const
```

AST · строки 43–43

```
43 Возвращает lower_or_value_
```

<a id="sym-1667084"></a>

## boost::histogram::axis::polymorphic_bin::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 45 · function

```
value_type boost::histogram::axis::polymorphic_bin::upper() const
```

AST · строки 45–45

```
45 Возвращает upper_
```

<a id="sym-1667085"></a>

## boost::histogram::axis::polymorphic_bin::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 47 · function

```
value_type boost::histogram::axis::polymorphic_bin::center() const
```

AST · строки 47–47

```
47 Возвращает 0.5 * (lower() + upper())
```

<a id="sym-1667086"></a>

## boost::histogram::axis::polymorphic_bin::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 49 · function

```
value_type boost::histogram::axis::polymorphic_bin::width() const
```

AST · строки 49–49

```
49 Возвращает upper() - lower()
```

<a id="sym-1667087"></a>

## boost::histogram::axis::polymorphic_bin::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 52 · function

```
bool boost::histogram::axis::polymorphic_bin::operator ==(const BinType & rhs) const
```

Возвращает результат equal_impl с аргументами rhs, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает equal_impl(rhs, 0)
```

<a id="sym-1667088"></a>

## boost::histogram::axis::polymorphic_bin::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 57 · function

```
bool boost::histogram::axis::polymorphic_bin::operator !=(const BinType & rhs) const
```

AST · строки 57–59

```
58 Возвращает !operator==(rhs)
```

<a id="sym-1667089"></a>

## boost::histogram::axis::polymorphic_bin::is_discrete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 62 · function

```
bool boost::histogram::axis::polymorphic_bin::is_discrete() const
```

Результат определяет оператор == для левого операнда lower_or_value_ и правого операнда upper_.

AST · строки 62–62

```
62 Возвращает lower_or_value_ == upper_
```

<a id="sym-1667090"></a>

## boost::histogram::axis::polymorphic_bin::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 65 · function

```
bool boost::histogram::axis::polymorphic_bin::equal_impl(const polymorphic_bin & rhs,int) const
```

AST · строки 65–67

```
66 Возвращает lower_or_value_ == rhs.lower_or_value_ && upper_ == rhs.upper_
```

<a id="sym-1667091"></a>

## boost::histogram::axis::polymorphic_bin::equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/polymorphic_bin.hpp, строка 75 · function

```
bool boost::histogram::axis::polymorphic_bin::equal_impl(const BinType & rhs,float) const
```

AST · строки 75–77

```
76 Возвращает is_discrete() && static_cast<value_type>(*this) == rhs
```

<a id="sym-1667092"></a>

## boost::histogram::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 42 · function

```
T boost::histogram::detail::operator *(T && t,const one_unit &)
```

AST · строки 42–44

```
43 Возвращает std::forward<T>(t)
```

<a id="sym-1667093"></a>

## boost::histogram::detail::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 47 · function

```
T boost::histogram::detail::operator /(T && t,const one_unit &)
```

AST · строки 47–49

```
48 Возвращает std::forward<T>(t)
```

<a id="sym-1667094"></a>

## boost::histogram::detail::get_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 58 · function

```
R boost::histogram::detail::get_scale(const T & t)
```

AST · строки 58–60

```
59 Возвращает t / get_unit_type<T>()
```

<a id="sym-1667095"></a>

## boost::histogram::axis::transform::id::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 72 · function

```
T boost::histogram::axis::transform::id::forward(T && x)
```

AST · строки 72–74

```
73 Возвращает std::forward<T>(x)
```

<a id="sym-1667096"></a>

## boost::histogram::axis::transform::id::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 78 · function

```
T boost::histogram::axis::transform::id::inverse(T && x)
```

AST · строки 78–80

```
79 Возвращает std::forward<T>(x)
```

<a id="sym-1667097"></a>

## boost::histogram::axis::transform::id::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 83 · function

```
void boost::histogram::axis::transform::id::serialize(Archive &,unsigned)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1667098"></a>

## boost::histogram::axis::transform::log::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 90 · function

```
T boost::histogram::axis::transform::log::forward(T x)
```

Возвращает результат std::log с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает std::log(x)
```

<a id="sym-1667099"></a>

## boost::histogram::axis::transform::log::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 96 · function

```
T boost::histogram::axis::transform::log::inverse(T x)
```

Возвращает результат std::exp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает std::exp(x)
```

<a id="sym-1667100"></a>

## boost::histogram::axis::transform::log::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 101 · function

```
void boost::histogram::axis::transform::log::serialize(Archive &,unsigned)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1667101"></a>

## boost::histogram::axis::transform::sqrt::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 108 · function

```
T boost::histogram::axis::transform::sqrt::forward(T x)
```

Возвращает результат std::sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает std::sqrt(x)
```

<a id="sym-1667102"></a>

## boost::histogram::axis::transform::sqrt::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 114 · function

```
T boost::histogram::axis::transform::sqrt::inverse(T x)
```

AST · строки 114–116

```
115 Возвращает x * x
```

<a id="sym-1667103"></a>

## boost::histogram::axis::transform::sqrt::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 119 · function

```
void boost::histogram::axis::transform::sqrt::serialize(Archive &,unsigned)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1667104"></a>

## boost::histogram::axis::transform::pow::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 127 · function

```
boost::histogram::axis::transform::pow::pow(double p)
```

AST · строки 127–127

```
127 Инициализирует — : power(p)
127 Пустое тело функции.
```

<a id="sym-1667105"></a>

## boost::histogram::axis::transform::pow::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 128 · prototype

```
boost::histogram::axis::transform::pow::pow()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667106"></a>

## boost::histogram::axis::transform::pow::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 132 · function

```
auto boost::histogram::axis::transform::pow::forward(T x) const
```

Возвращает результат std::pow с аргументами x, power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает std::pow(x, power)
```

<a id="sym-1667107"></a>

## boost::histogram::axis::transform::pow::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 138 · function

```
auto boost::histogram::axis::transform::pow::inverse(T x) const
```

Возвращает результат std::pow с аргументами x, 1.0 / power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает std::pow(x, 1.0 / power)
```

<a id="sym-1667108"></a>

## boost::histogram::axis::transform::pow::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 142 · function

```
bool boost::histogram::axis::transform::pow::operator ==(const pow & o) const
```

Результат определяет оператор == для левого операнда power и правого операнда o.power.

AST · строки 142–142

```
142 Возвращает power == o.power
```

<a id="sym-1667109"></a>

## boost::histogram::axis::transform::pow::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 145 · function

```
void boost::histogram::axis::transform::pow::serialize(Archive & ar,unsigned)
```

AST · строки 145–147

```
146 Операция — ar& make_nvp("power", power)
```

<a id="sym-1667110"></a>

## boost::histogram::axis::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 164 · function

```
step_type<T> boost::histogram::axis::step(T t)
```

AST · строки 164–166

```
165 Возвращает step_type<T>{t}
```

<a id="sym-1667111"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 201 · prototype

```
boost::histogram::axis::regular::regular()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667112"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 219 · function

```
boost::histogram::axis::regular::regular(transform_type trans,unsigned n,value_type start,value_type stop,metadata_type meta={},options_type options={})
```

AST · строки 219–241

```
221 Инициализирует — : transform_type(std::move(trans)) , metadata_base(std::move(meta)) , size_(static_cast<index_type>(n)) , min_(this->forward(detail::get_scale(start))) , delta_(this->forward(detail::get_scale(stop)) - min_)
227 Операция — static_assert(std::is_nothrow_move_constructible<transform_type>::value, "transform must be no-throw move constructible");
229 Операция — static_assert(std::is_nothrow_move_assignable<transform_type>::value, "transform must be no-throw move assignable");
231 Операция — static_assert(std::is_floating_point<internal_value_type>::value, "regular axis requires floating point type");
233 Операция — static_assert(!(options.test(option::circular) && options.test(option::growth)), "circular and growth options are mutually exclusive");
235 Если (size() <= 0)
235   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("bins > 0 required"))
236 Если (!std::isfinite(min_) || !std::isfinite(delta_))
237   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("forward transform of start or stop invalid"))
239 Если (delta_ == 0)
240   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("range of axis is zero"))
```

<a id="sym-1667113"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 251 · function

```
boost::histogram::axis::regular::regular(unsigned n,value_type start,value_type stop,metadata_type meta={},options_type options={})
```

AST · строки 251–253

```
253 Инициализирует — : regular({}, n, start, stop, std::move(meta), options)
253 Пустое тело функции.
```

<a id="sym-1667114"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 270 · function

```
boost::histogram::axis::regular::regular(transform_type trans,step_type<T> step,value_type start,value_type stop,metadata_type meta={},options_type options={})
```

AST · строки 270–276

```
272 Инициализирует — : regular(trans, static_cast<index_type>(std::abs(stop - start) / step.value), start, start + static_cast<index_type>(std::abs(stop - start) / step.value) * step.value, std::move(meta), options)
276 Пустое тело функции.
```

<a id="sym-1667115"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 291 · function

```
boost::histogram::axis::regular::regular(step_type<T> step,value_type start,value_type stop,metadata_type meta={},options_type options={})
```

AST · строки 291–293

```
293 Инициализирует — : regular({}, step, start, stop, std::move(meta), options)
293 Пустое тело функции.
```

<a id="sym-1667116"></a>

## boost::histogram::axis::regular::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 296 · function

```
boost::histogram::axis::regular::regular(const regular & src,index_type begin,index_type end,unsigned merge)
```

AST · строки 296–302

```
297 Инициализирует — : regular(src.transform(), (end - begin) / merge, src.value(begin), src.value(end), src.metadata())
299 Вызывает assert((end - begin) % merge == 0)
300 Если (options_type::test(option::circular) && !(begin == 0 && end == src.size()))
301   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot shrink circular axis"))
```

<a id="sym-1667117"></a>

## boost::histogram::axis::regular::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 305 · function

```
const transform_type & boost::histogram::axis::regular::transform() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 305–305

```
305 Возвращает *this
```

<a id="sym-1667118"></a>

## boost::histogram::axis::regular::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 308 · function

```
index_type boost::histogram::axis::regular::index(value_type x) const
```

AST · строки 308–327

```
310 Объявляет — auto z = (this->forward(x / unit_type{}) - min_) / delta_;
311 Если (options_type::test(option::circular))
312   Если (std::isfinite(z))
313     Обновляет z операцией -= с std::floor(z)
314     Возвращает static_cast<index_type>(z * size())
316 Иначе
317   Если (z < 1)
318     Если (z >= 0)
319       Возвращает static_cast<index_type>(z * size())
320     Иначе
321       Возвращает -1
324   Если (!options_type::test(option::overflow) && z == 1)
324     Возвращает size() - 1
326 Возвращает size()
```

<a id="sym-1667119"></a>

## boost::histogram::axis::regular::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 330 · function

```
std::pair<index_type,index_type> boost::histogram::axis::regular::update(value_type x)
```

AST · строки 330–360

```
331 Вызывает assert(options_type::test(option::growth))
332 Объявляет — const auto z = (this->forward(x / unit_type{}) - min_) / delta_;
333 Если (z < 1)
334   Если (z >= 0)
335     Объявляет — const auto i = static_cast<axis::index_type>(z * size());
336     Возвращает {i, 0}
338   Если (z != -std::numeric_limits<internal_value_type>::infinity())
339     Объявляет — const auto stop = min_ + delta_;
340     Объявляет — const auto i = static_cast<axis::index_type>(std::floor(z * size()));
341     Обновляет min_ операцией += с i * (delta_ / size())
342     Записывает в delta_ значение stop - min_
343     Обновляет size_ операцией -= с i
344     Возвращает {0, -i}
347   Возвращает {-1, 0}
350 Если (z < std::numeric_limits<internal_value_type>::infinity())
351   Объявляет — const auto i = static_cast<axis::index_type>(z * size());
352   Объявляет — const auto n = i - size() + 1;
353   Обновляет delta_ операцией /= с size()
354   Обновляет delta_ операцией *= с size() + n
355   Обновляет size_ операцией += с n
356   Возвращает {i, -n}
359 Возвращает {size(), 0}
```

<a id="sym-1667120"></a>

## boost::histogram::axis::regular::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 363 · function

```
value_type boost::histogram::axis::regular::value(real_index_type i) const
```

AST · строки 363–373

```
364 Объявляет — auto z = i / size();
365 Если (!options_type::test(option::circular) && z < 0.0)
366   Записывает в z значение -std::numeric_limits<internal_value_type>::infinity() * delta_
367 Иначе
367   Если (options_type::test(option::circular) || z <= 1.0)
368     Записывает в z значение (1.0 - z) * min_ + z * (min_ + delta_)
369   Иначе
370     Записывает в z значение std::numeric_limits<internal_value_type>::infinity() * delta_
372 Возвращает static_cast<value_type>(this->inverse(z) * unit_type())
```

<a id="sym-1667121"></a>

## boost::histogram::axis::regular::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 376 · function

```
decltype(auto) boost::histogram::axis::regular::bin(index_type idx) const
```

AST · строки 376–378

```
377 Возвращает interval_view<regular>(*this, idx)
```

<a id="sym-1667122"></a>

## boost::histogram::axis::regular::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 381 · function

```
index_type boost::histogram::axis::regular::size() const
```

AST · строки 381–381

```
381 Возвращает size_
```

<a id="sym-1667123"></a>

## boost::histogram::axis::regular::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 384 · function

```
unsigned boost::histogram::axis::regular::options()
```

AST · строки 384–384

```
384 Возвращает options_type::value
```

<a id="sym-1667124"></a>

## boost::histogram::axis::regular::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 387 · function

```
bool boost::histogram::axis::regular::operator ==(const regular<V,T,M,O> & o) const
```

AST · строки 387–391

```
388 Возвращает detail::relaxed_equal{}(transform(), o.transform()) && size() == o.size() && min_ == o.min_ && delta_ == o.delta_ && detail::relaxed_equal{}(this->metadata(), o.metadata())
```

<a id="sym-1667125"></a>

## boost::histogram::axis::regular::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 393 · function

```
bool boost::histogram::axis::regular::operator !=(const regular<V,T,M,O> & o) const
```

AST · строки 393–395

```
394 Возвращает !operator==(o)
```

<a id="sym-1667126"></a>

## boost::histogram::axis::regular::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 398 · function

```
void boost::histogram::axis::regular::serialize(Archive & ar,unsigned)
```

AST · строки 398–404

```
399 Операция — ar& make_nvp("transform", static_cast<transform_type&>(*this))
400 Операция — ar& make_nvp("size", size_)
401 Операция — ar& make_nvp("meta", this->metadata())
402 Операция — ar& make_nvp("min", min_)
403 Операция — ar& make_nvp("delta", delta_)
```

<a id="sym-1667127"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 417 · prototype

```
boost::histogram::axis::regular(unsigned,T,T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667128"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 421 · prototype

```
boost::histogram::axis::regular(unsigned,T,T,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667129"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 425 · prototype

```
boost::histogram::axis::regular(unsigned,T,T,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667130"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 430 · prototype

```
boost::histogram::axis::regular(Tr,unsigned,T,T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667131"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 433 · prototype

```
boost::histogram::axis::regular(Tr,unsigned,T,T,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667132"></a>

## boost::histogram::axis::regular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/regular.hpp, строка 437 · prototype

```
boost::histogram::axis::regular(Tr,unsigned,T,T,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667133"></a>

## boost::histogram::detail::traits_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 38 · prototype

```
axis::option::bitset<Axis::options ()> boost::histogram::detail::traits_options(priority<2>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667134"></a>

## boost::histogram::detail::traits_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 41 · prototype

```
decltype(& Axis::update,axis::option::growth_t{}) boost::histogram::detail::traits_options(priority<1>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667135"></a>

## boost::histogram::detail::traits_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 44 · prototype

```
axis::option::none_t boost::histogram::detail::traits_options(priority<0>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667136"></a>

## boost::histogram::detail::traits_is_inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 47 · prototype

```
std::integral_constant<bool,Axis::inclusive ()> boost::histogram::detail::traits_is_inclusive(priority<1>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667137"></a>

## boost::histogram::detail::traits_is_inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 50 · prototype

```
decltype(traits_options<Axis> (priority<2>{}).test (axis::option::underflow|axis::option::overflow)) boost::histogram::detail::traits_is_inclusive(priority<0>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667138"></a>

## boost::histogram::detail::traits_is_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 55 · prototype

```
std::integral_constant<bool,Axis::ordered ()> boost::histogram::detail::traits_is_ordered(priority<1>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667139"></a>

## boost::histogram::detail::traits_is_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 58 · prototype

```
std::is_arithmetic<ValueType>::type boost::histogram::detail::traits_is_ordered(priority<0>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667140"></a>

## boost::histogram::detail::value_method_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 62 · function

```
decltype(auto) boost::histogram::detail::value_method_switch(I && i,D && d,const A & a,priority<1>)
```

AST · строки 62–65

```
63 Возвращает static_if<std::is_same<J, axis::index_type>>(std::forward<I>(i), std::forward<D>(d), a)
```

<a id="sym-1667141"></a>

## boost::histogram::detail::value_method_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 68 · function

```
double boost::histogram::detail::value_method_switch(I &&,D &&,const A &,priority<0>)
```

AST · строки 68–74

```
71 Возвращает BOOST_THROW_EXCEPTION( std::runtime_error(type_name<A>() + " has no value method")), double{}
```

<a id="sym-1667142"></a>

## boost::histogram::detail::variant_access::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 78 · function

```
auto boost::histogram::detail::variant_access::get_if(Variant * v)
```

AST · строки 78–87

```
79 Операция — using T0 = mp11::mp_first<std::decay_t<Variant>>;
80 Возвращает static_if<std::is_pointer<T0>>( [](auto* vptr) { using TP = mp11::mp_if<std::is_const<std::remove_pointer_t<T0>>, const T*, T*>; auto ptp = variant2::get_if<TP>(vptr); return ptp ? *ptp : nullptr; }, [](auto* vptr) { return variant2::get_if<T>(vptr); }, &(v->impl))
```

<a id="sym-1667143"></a>

## boost::histogram::detail::variant_access::get_if::__anon2700cc780102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 81 · function

```
boost::histogram::detail::variant_access::get_if::__anon2700cc780102(auto* vptr)
```

Лямбда AST · строки 81–85

```
81 Захват лямбды — []
82 Операция — using TP = mp11::mp_if<std::is_const<std::remove_pointer_t<T0>>, const T*, T*>;
83 Объявляет — auto ptp = variant2::get_if<TP>(vptr);
84 Возвращает ptp ? *ptp : nullptr
```

<a id="sym-1667144"></a>

## boost::histogram::detail::variant_access::get_if::__anon2700cc780202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 86 · function

```
boost::histogram::detail::variant_access::get_if::__anon2700cc780202(auto* vptr)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает variant2::get_if<T>(vptr)
```

<a id="sym-1667145"></a>

## boost::histogram::detail::variant_access::visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 90 · function

```
decltype(auto) boost::histogram::detail::variant_access::visit_impl(mp11::mp_identity<T0>,Visitor && vis,Variant && v)
```

AST · строки 90–92

```
91 Возвращает variant2::visit(std::forward<Visitor>(vis), v.impl)
```

<a id="sym-1667146"></a>

## boost::histogram::detail::variant_access::visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 95 · function

```
decltype(auto) boost::histogram::detail::variant_access::visit_impl(mp11::mp_identity<T0 * >,Visitor && vis,Variant && v)
```

AST · строки 95–99

```
96 Возвращает variant2::visit( [&vis](auto&& x) -> decltype(auto) { return std::forward<Visitor>(vis)(*x); }, v.impl)
```

<a id="sym-1667147"></a>

## boost::histogram::detail::variant_access::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 102 · function

```
decltype(auto) boost::histogram::detail::variant_access::visit(Visitor && vis,Variant && v)
```

AST · строки 102–106

```
103 Операция — using T0 = mp11::mp_first<std::decay_t<Variant>>;
104 Возвращает visit_impl(mp11::mp_identity<T0>{}, std::forward<Visitor>(vis), std::forward<Variant>(v))
```

<a id="sym-1667148"></a>

## boost::histogram::detail::metadata_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 115 · function

```
axis::null_type & boost::histogram::detail::metadata_impl(A &&,float)
```

Границы Ctags · строки 115–118

```
116 Объявляет — static axis::null_type null_value;
117 Возвращает null_value
```

<a id="sym-1667149"></a>

## boost::histogram::axis::traits::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 256 · function

```
unsigned boost::histogram::axis::traits::options(const Axis & axis)
```

AST · строки 256–259

```
257 Операция — (void)axis
258 Возвращает get_options<Axis>::value
```

<a id="sym-1667150"></a>

## boost::histogram::axis::traits::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 263 · function

```
unsigned boost::histogram::axis::traits::options(const variant<Ts...> & axis)
```

Возвращает результат axis.options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает axis.options()
```

<a id="sym-1667151"></a>

## boost::histogram::axis::traits::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 274 · function

```
bool boost::histogram::axis::traits::inclusive(const Axis & axis)
```

AST · строки 274–277

```
275 Операция — (void)axis
276 Возвращает is_inclusive<Axis>::value
```

<a id="sym-1667152"></a>

## boost::histogram::axis::traits::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 281 · function

```
bool boost::histogram::axis::traits::inclusive(const variant<Ts...> & axis)
```

Возвращает результат axis.inclusive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает axis.inclusive()
```

<a id="sym-1667153"></a>

## boost::histogram::axis::traits::ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 292 · function

```
bool boost::histogram::axis::traits::ordered(const Axis & axis)
```

AST · строки 292–295

```
293 Операция — (void)axis
294 Возвращает is_ordered<Axis>::value
```

<a id="sym-1667154"></a>

## boost::histogram::axis::traits::ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 299 · function

```
bool boost::histogram::axis::traits::ordered(const variant<Ts...> & axis)
```

Возвращает результат axis.ordered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–301

```
300 Возвращает axis.ordered()
```

<a id="sym-1667155"></a>

## boost::histogram::axis::traits::continuous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 310 · function

```
bool boost::histogram::axis::traits::continuous(const Axis & axis)
```

AST · строки 310–313

```
311 Операция — (void)axis
312 Возвращает is_continuous<Axis>::value
```

<a id="sym-1667156"></a>

## boost::histogram::axis::traits::continuous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 317 · function

```
bool boost::histogram::axis::traits::continuous(const variant<Ts...> & axis)
```

Возвращает результат axis.continuous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает axis.continuous()
```

<a id="sym-1667157"></a>

## boost::histogram::axis::traits::extent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 326 · function

```
index_type boost::histogram::axis::traits::extent(const Axis & axis)
```

AST · строки 326–330

```
327 Объявляет — const auto opt = options(axis);
328 Возвращает axis.size() + (opt & option::underflow ? 1 : 0) + (opt & option::overflow ? 1 : 0)
```

<a id="sym-1667158"></a>

## boost::histogram::axis::traits::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 341 · function

```
decltype(auto) boost::histogram::axis::traits::metadata(Axis && axis)
```

AST · строки 341–343

```
342 Возвращает detail::metadata_impl(std::forward<Axis>(axis), 0)
```

<a id="sym-1667159"></a>

## boost::histogram::axis::traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 356 · function

```
decltype(auto) boost::histogram::axis::traits::value(const Axis & axis,real_index_type index)
```

AST · строки 356–360

```
357 Возвращает detail::value_method_switch( [index](const auto& a) { return a.value(static_cast<index_type>(index)); }, [index](const auto& a) { return a.value(index); }, axis, detail::priority<1>{})
```

<a id="sym-1667160"></a>

## boost::histogram::axis::traits::value::__anon2700cc780302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 358 · function

```
boost::histogram::axis::traits::value::__anon2700cc780302(const auto& a)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [index]
358 Возвращает a.value(static_cast<index_type>(index))
```

<a id="sym-1667161"></a>

## boost::histogram::axis::traits::value::__anon2700cc780402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 359 · function

```
boost::histogram::axis::traits::value::__anon2700cc780402(const auto& a)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [index]
359 Возвращает a.value(index)
```

<a id="sym-1667162"></a>

## boost::histogram::axis::traits::value::__anon2700cc780502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 359 · function

```
boost::histogram::axis::traits::value::__anon2700cc780502(const auto& a)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [index]
359 Возвращает a.value(index)
```

<a id="sym-1667163"></a>

## boost::histogram::axis::traits::value_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 373 · function

```
Result boost::histogram::axis::traits::value_as(const Axis & axis,real_index_type index)
```

AST · строки 373–376

```
374 Возвращает detail::try_cast<Result, std::runtime_error>( axis::traits::value(axis, index))
```

<a id="sym-1667164"></a>

## boost::histogram::axis::traits::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 386 · function

```
axis::index_type boost::histogram::axis::traits::index(const Axis & axis,const U & value)
```

AST · строки 386–389

```
388 Возвращает axis.index(detail::try_cast<value_type<Axis>, std::invalid_argument>(value))
```

<a id="sym-1667165"></a>

## boost::histogram::axis::traits::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 393 · function

```
axis::index_type boost::histogram::axis::traits::index(const variant<Ts...> & axis,const U & value)
```

Возвращает результат axis.index с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–395

```
394 Возвращает axis.index(value)
```

<a id="sym-1667166"></a>

## boost::histogram::axis::traits::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 403 · function

```
unsigned int boost::histogram::axis::traits::rank(const Axis & axis)
```

AST · строки 403–409

```
404 Операция — (void)axis
405 Операция — using T = value_type<Axis>;
407 Возвращает mp11::mp_eval_if_not<detail::is_tuple<T>, mp11::mp_size_t<1>, mp11::mp_size, T>::value
```

<a id="sym-1667167"></a>

## boost::histogram::axis::traits::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 414 · function

```
unsigned int boost::histogram::axis::traits::rank(const axis::variant<Ts...> & axis)
```

AST · строки 414–417

```
415 Возвращает detail::variant_access::visit( [](const auto& a) { return axis::traits::rank(a); }, axis)
```

<a id="sym-1667168"></a>

## boost::histogram::axis::traits::rank::__anon2700cc780602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 416 · function

```
boost::histogram::axis::traits::rank::__anon2700cc780602(const auto& a)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — []
416 Возвращает axis::traits::rank(a)
```

<a id="sym-1667169"></a>

## boost::histogram::axis::traits::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 431 · function

```
std::pair<index_type,index_type> boost::histogram::axis::traits::update(Axis & axis,const U & value)
```

AST · строки 431–441

```
433 Возвращает detail::static_if_c<get_options<Axis>::test(option::growth)>( [&value](auto& a) { return a.update(detail::try_cast<value_type<Axis>, std::invalid_argument>(value)); }, [&value](auto& a) -> std::pair<index_type, index_type> { return {axis::traits::index(a, value), 0}; }, axis)
```

<a id="sym-1667170"></a>

## boost::histogram::axis::traits::update::__anon2700cc780702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 434 · function

```
boost::histogram::axis::traits::update::__anon2700cc780702(auto& a)
```

Лямбда AST · строки 434–436

```
434 Захват лямбды — [&value]
435 Возвращает a.update(detail::try_cast<value_type<Axis>, std::invalid_argument>(value))
```

<a id="sym-1667171"></a>

## boost::histogram::axis::traits::update::__anon2700cc780802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 437 · function

```
std::pair<index_type,index_type> boost::histogram::axis::traits::update::__anon2700cc780802(auto& a)
```

Лямбда AST · строки 437–439

```
437 Захват лямбды — [&value]
438 Возвращает {axis::traits::index(a, value), 0}
```

<a id="sym-1667172"></a>

## boost::histogram::axis::traits::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 445 · function

```
std::pair<index_type,index_type> boost::histogram::axis::traits::update(variant<Ts...> & axis,const U & value)
```

AST · строки 445–447

```
446 Возвращает visit([&value](auto& a) { return a.update(value); }, axis)
```

<a id="sym-1667173"></a>

## boost::histogram::axis::traits::update::__anon2700cc780902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 446 · function

```
boost::histogram::axis::traits::update::__anon2700cc780902(auto& a)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [&value]
446 Возвращает a.update(value)
```

<a id="sym-1667174"></a>

## boost::histogram::axis::traits::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 459 · function

```
decltype(auto) boost::histogram::axis::traits::width(const Axis & axis,index_type index)
```

AST · строки 459–464

```
460 Возвращает detail::value_method_switch( [](const auto&) { return 0; }, [index](const auto& a) { return a.value(index + 1) - a.value(index); }, axis, detail::priority<1>{})
```

<a id="sym-1667175"></a>

## boost::histogram::axis::traits::width::__anon2700cc780a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 461 · function

```
boost::histogram::axis::traits::width::__anon2700cc780a02(const auto&)
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — []
461 Возвращает 0
```

<a id="sym-1667176"></a>

## boost::histogram::axis::traits::width::__anon2700cc780b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 462 · function

```
boost::histogram::axis::traits::width::__anon2700cc780b02(const auto& a)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — [index]
462 Возвращает a.value(index + 1) - a.value(index)
```

<a id="sym-1667177"></a>

## boost::histogram::axis::traits::width::__anon2700cc780c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 463 · function

```
boost::histogram::axis::traits::width::__anon2700cc780c02(const auto& a)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1667177)

<a id="sym-1667178"></a>

## boost::histogram::axis::traits::width_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 475 · function

```
Result boost::histogram::axis::traits::width_as(const Axis & axis,index_type index)
```

AST · строки 475–483

```
476 Возвращает detail::value_method_switch( [](const auto&) { return Result{}; }, [index](const auto& a) { return detail::try_cast<Result, std::runtime_error>(a.value(index + 1) - a.value(index)); }, axis, detail::priority<1>{})
```

<a id="sym-1667179"></a>

## boost::histogram::axis::traits::width_as::__anon2700cc780d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 477 · function

```
boost::histogram::axis::traits::width_as::__anon2700cc780d02(const auto&)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — []
477 Возвращает Result{}
```

<a id="sym-1667180"></a>

## boost::histogram::axis::traits::width_as::__anon2700cc780e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 478 · function

```
boost::histogram::axis::traits::width_as::__anon2700cc780e02(const auto& a)
```

Лямбда AST · строки 478–481

```
478 Захват лямбды — [index]
479 Возвращает detail::try_cast<Result, std::runtime_error>(a.value(index + 1) - a.value(index))
```

<a id="sym-1667181"></a>

## boost::histogram::axis::traits::width_as::__anon2700cc780f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/traits.hpp, строка 482 · function

```
boost::histogram::axis::traits::width_as::__anon2700cc780f02(const auto& a)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1667181)

<a id="sym-1667182"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 68 · prototype

```
boost::histogram::axis::variable::variable()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667183"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 69 · function

```
boost::histogram::axis::variable::variable(allocator_type alloc)
```

AST · строки 69–69

```
69 Инициализирует — : vec_(alloc)
69 Пустое тело функции.
```

<a id="sym-1667184"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 87 · function

```
boost::histogram::axis::variable::variable(It begin,It end,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 87–117

```
89 Инициализирует — : metadata_base(std::move(meta)), vec_(std::move(alloc))
91 Операция — static_assert( std::is_floating_point<value_type>::value, "current version of variable axis requires floating point type; " "if you need a variable axis with an integral type, please submit an issue");
95 Операция — static_assert((!options.test(option::circular) && !options.test(option::growth)) || (options.test(option::circular) ^ options.test(option::growth)), "circular and growth options are mutually exclusive");
99 Объявляет — const auto n = std::distance(begin, end);
100 Если (n < 0)
101   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("end must be reachable by incrementing begin"))
104 Если (n < 2)
104   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("bins > 1 required"))
106 Вызывает vec_.reserve(n)
107 Вызывает vec_.emplace_back(*begin++)
108 Объявляет — bool strictly_ascending = true;
109 Цикл — for (; begin != end; ++begin)
110   Обновляет strictly_ascending операцией &= с vec_.back() < *begin
111   Вызывает vec_.emplace_back(*begin)
114 Если (!strictly_ascending)
115   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("input sequence must be strictly ascending"))
```

<a id="sym-1667185"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 123 · function

```
boost::histogram::axis::variable::variable(It begin,It end,metadata_type meta,A alloc)
```

AST · строки 123–124

```
124 Инициализирует — : variable(begin, end, std::move(meta), {}, std::move(alloc))
124 Пустое тело функции.
```

<a id="sym-1667186"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 134 · function

```
boost::histogram::axis::variable::variable(const U & iterable,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 134–137

```
136 Инициализирует — : variable(std::begin(iterable), std::end(iterable), std::move(meta), options, std::move(alloc))
137 Пустое тело функции.
```

<a id="sym-1667187"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 143 · function

```
boost::histogram::axis::variable::variable(const U & iterable,metadata_type meta,A alloc)
```

AST · строки 143–145

```
144 Инициализирует — : variable(std::begin(iterable), std::end(iterable), std::move(meta), {}, std::move(alloc))
145 Пустое тело функции.
```

<a id="sym-1667188"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 155 · function

```
boost::histogram::axis::variable::variable(std::initializer_list<U> list,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 155–157

```
157 Инициализирует — : variable(list.begin(), list.end(), std::move(meta), options, std::move(alloc))
157 Пустое тело функции.
```

<a id="sym-1667189"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 162 · function

```
boost::histogram::axis::variable::variable(std::initializer_list<U> list,metadata_type meta,A alloc)
```

AST · строки 162–163

```
163 Инициализирует — : variable(list.begin(), list.end(), std::move(meta), {}, std::move(alloc))
163 Пустое тело функции.
```

<a id="sym-1667190"></a>

## boost::histogram::axis::variable::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 166 · function

```
boost::histogram::axis::variable::variable(const variable & src,index_type begin,index_type end,unsigned merge)
```

AST · строки 166–174

```
167 Инициализирует — : metadata_base(src), vec_(src.get_allocator())
168 Вызывает assert((end - begin) % merge == 0)
169 Если (options_type::test(option::circular) && !(begin == 0 && end == src.size()))
170   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot shrink circular axis"))
171 Вызывает vec_.reserve((end - begin) / merge)
172 Объявляет — const auto beg = src.vec_.begin();
173 Цикл — for (index_type i = begin; i <= end; i += merge)
173   Вызывает vec_.emplace_back(*(beg + i))
```

<a id="sym-1667191"></a>

## boost::histogram::axis::variable::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 177 · function

```
index_type boost::histogram::axis::variable::index(value_type x) const
```

AST · строки 177–187

```
178 Если (options_type::test(option::circular))
179   Объявляет — const auto a = vec_[0];
180   Объявляет — const auto b = vec_[size()];
181   Обновляет x операцией -= с std::floor((x - a) / (b - a)) * (b - a)
184 Если (!options_type::test(option::overflow) && x == vec_.back())
184   Возвращает size() - 1
185 Возвращает static_cast<index_type>(std::upper_bound(vec_.begin(), vec_.end(), x) - vec_.begin() - 1)
```

<a id="sym-1667192"></a>

## boost::histogram::axis::variable::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 189 · function

```
std::pair<index_type,index_type> boost::histogram::axis::variable::update(value_type x)
```

AST · строки 189–206

```
190 Объявляет — const auto i = index(x);
191 Если (std::isfinite(x))
192   Если (0 <= i)
193     Если (i < size())
193       Возвращает std::make_pair(i, 0)
194     Объявляет — const auto d = value(size()) - value(size() - 0.5);
195     Записывает в x значение std::nextafter(x, (std::numeric_limits<value_type>::max)())
196     Записывает в x значение (std::max)(x, vec_.back() + d)
197     Вызывает vec_.push_back(x)
198     Возвращает {i, -1}
200   Объявляет — const auto d = value(0.5) - value(0);
201   Записывает в x значение (std::min)(x, value(0) - d)
202   Вызывает vec_.insert(vec_.begin(), x)
203   Возвращает {0, -i}
205 Возвращает {x < 0 ? -1 : size(), 0}
```

<a id="sym-1667193"></a>

## boost::histogram::axis::variable::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 209 · function

```
value_type boost::histogram::axis::variable::value(real_index_type i) const
```

AST · строки 209–226

```
210 Если (options_type::test(option::circular))
211   Объявляет — auto shift = std::floor(i / size());
212   Обновляет i операцией -= с shift * size()
213   Объявляет — double z;
214   Объявляет — const auto k = static_cast<index_type>(std::modf(i, &z));
215   Объявляет — const auto a = vec_[0];
216   Объявляет — const auto b = vec_[size()];
217   Возвращает (1.0 - z) * vec_[k] + z * vec_[k + 1] + shift * (b - a)
219 Если (i < 0)
219   Возвращает detail::lowest<value_type>()
220 Если (i == size())
220   Возвращает vec_.back()
221 Если (i > size())
221   Возвращает detail::highest<value_type>()
222 Объявляет — const auto k = static_cast<index_type>(i);
223 Объявляет — const real_index_type z = i - k;
225 Возвращает (1.0 - z) * vec_[k] + (z == 0 ? 0 : z * vec_[k + 1])
```

<a id="sym-1667194"></a>

## boost::histogram::axis::variable::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 229 · function

```
auto boost::histogram::axis::variable::bin(index_type idx) const
```

AST · строки 229–229

```
229 Возвращает interval_view<variable>(*this, idx)
```

<a id="sym-1667195"></a>

## boost::histogram::axis::variable::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 232 · function

```
index_type boost::histogram::axis::variable::size() const
```

AST · строки 232–232

```
232 Возвращает static_cast<index_type>(vec_.size()) - 1
```

<a id="sym-1667196"></a>

## boost::histogram::axis::variable::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 235 · function

```
unsigned boost::histogram::axis::variable::options()
```

AST · строки 235–235

```
235 Возвращает options_type::value
```

<a id="sym-1667197"></a>

## boost::histogram::axis::variable::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 238 · function

```
bool boost::histogram::axis::variable::operator ==(const variable<V,M,O,A> & o) const
```

AST · строки 238–243

```
239 Объявляет — const auto& a = vec_;
240 Объявляет — const auto& b = o.vec_;
241 Возвращает std::equal(a.begin(), a.end(), b.begin(), b.end()) && detail::relaxed_equal{}(this->metadata(), o.metadata())
```

<a id="sym-1667198"></a>

## boost::histogram::axis::variable::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 246 · function

```
bool boost::histogram::axis::variable::operator !=(const variable<V,M,O,A> & o) const
```

AST · строки 246–248

```
247 Возвращает !operator==(o)
```

<a id="sym-1667199"></a>

## boost::histogram::axis::variable::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 251 · function

```
auto boost::histogram::axis::variable::get_allocator() const
```

Возвращает результат vec_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает vec_.get_allocator()
```

<a id="sym-1667200"></a>

## boost::histogram::axis::variable::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 254 · function

```
void boost::histogram::axis::variable::serialize(Archive & ar,unsigned)
```

AST · строки 254–257

```
255 Операция — ar& make_nvp("seq", vec_)
256 Операция — ar& make_nvp("meta", this->metadata())
```

<a id="sym-1667201"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 269 · prototype

```
boost::histogram::axis::variable(std::initializer_list<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667202"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 273 · prototype

```
boost::histogram::axis::variable(std::initializer_list<T>,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667203"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 278 · prototype

```
boost::histogram::axis::variable(std::initializer_list<T>,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667204"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 284 · prototype

```
boost::histogram::axis::variable(Iterable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667205"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 290 · prototype

```
boost::histogram::axis::variable(Iterable,M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667206"></a>

## boost::histogram::axis::variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variable.hpp, строка 296 · prototype

```
boost::histogram::axis::variable(Iterable,M,const option::bitset<B> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667207"></a>

## boost::histogram::axis::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 47 · prototype

```
boost::histogram::axis::variant::variant()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667208"></a>

## boost::histogram::axis::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 48 · prototype

```
boost::histogram::axis::variant::variant(const variant &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667209"></a>

## boost::histogram::axis::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 49 · prototype

```
variant & boost::histogram::axis::variant::operator =(const variant &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667210"></a>

## boost::histogram::axis::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 50 · prototype

```
boost::histogram::axis::variant::variant(variant &&)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667211"></a>

## boost::histogram::axis::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 51 · prototype

```
variant & boost::histogram::axis::variant::operator =(variant &&)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667212"></a>

## boost::histogram::axis::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 54 · function

```
boost::histogram::axis::variant::variant(T && t)
```

AST · строки 54–54

```
54 Инициализирует — : impl(std::forward<T>(t))
54 Пустое тело функции.
```

<a id="sym-1667213"></a>

## boost::histogram::axis::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 57 · function

```
variant & boost::histogram::axis::variant::operator =(T && t)
```

Границы Ctags · строки 57–60

```
58 Записывает в impl значение std::forward<T>(t)
59 Возвращает *this
```

<a id="sym-1667214"></a>

## boost::histogram::axis::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 63 · function

```
boost::histogram::axis::variant::variant(const variant<Us...> & u)
```

AST с фрагментами · строки 63–65

```
64 Вызывает this->operator=(u)
```

<a id="sym-1667215"></a>

## boost::histogram::axis::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 68 · function

```
variant & boost::histogram::axis::variant::operator =(const variant<Us...> & u)
```

Границы Ctags с фрагментами · строки 68–83

```
69 Вызывает visit( [this](const auto& u) { using U = std::decay_t<decltype(u)>; detail::static_if<is_bounded_type<U>>( [this](const auto& u) { this->operator=(u); }, [](const auto&) { BOOST_THROW_EXCEPTION(std::runtime_error( detail::type_name<U>() + " is not convertible to a bounded type of " + detail::type_name<variant>())); }, u); }, u)
82 Возвращает *this
```

<a id="sym-1667216"></a>

## boost::histogram::axis::variant::operator =::__anoncbfa1a160102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 70 · function

```
boost::histogram::axis::variant::operator =::__anoncbfa1a160102(const auto& u)
```

Лямбда AST с фрагментами · строки 70–80

```
70 Захват лямбды — [this]
71 Операция — using U = std::decay_t<decltype(u)>;
72 Вызывает detail::static_if<is_bounded_type<U>>( [this](const auto& u) { this->operator=(u); }, [](const auto&) { BOOST_THROW_EXCEPTION(std::runtime_error( detail::type_name<U>() + " is not convertible to a bounded type of " + detail::type_name<variant>())); }, u)
```

<a id="sym-1667217"></a>

## boost::histogram::axis::variant::operator =::__anoncbfa1a160102::__anoncbfa1a160202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 73 · function

```
boost::histogram::axis::variant::operator =::__anoncbfa1a160102::__anoncbfa1a160202(const auto& u)
```

Лямбда AST с фрагментами · строки 73–73

```
73 Захват лямбды — [this]
73 Вызывает this->operator=(u)
```

<a id="sym-1667218"></a>

## boost::histogram::axis::variant::operator =::__anoncbfa1a160102::__anoncbfa1a160302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 74 · function

```
boost::histogram::axis::variant::operator =::__anoncbfa1a160102::__anoncbfa1a160302(const auto&)
```

Лямбда AST · строки 74–78

```
74 Захват лямбды — []
75 Вызывает BOOST_THROW_EXCEPTION(std::runtime_error( detail::type_name<U>() + " is not convertible to a bounded type of " + detail::type_name<variant>()))
```

<a id="sym-1667219"></a>

## boost::histogram::axis::variant::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 86 · function

```
index_type boost::histogram::axis::variant::size() const
```

AST · строки 86–88

```
87 Возвращает visit([](const auto& a) -> index_type { return a.size(); }, *this)
```

<a id="sym-1667220"></a>

## boost::histogram::axis::variant::size::__anoncbfa1a160402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 87 · function

```
index_type boost::histogram::axis::variant::size::__anoncbfa1a160402(const auto& a)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает a.size()
```

<a id="sym-1667221"></a>

## boost::histogram::axis::variant::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 91 · function

```
unsigned boost::histogram::axis::variant::options() const
```

AST · строки 91–93

```
92 Возвращает visit([](const auto& a) { return traits::options(a); }, *this)
```

<a id="sym-1667222"></a>

## boost::histogram::axis::variant::options::__anoncbfa1a160502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 92 · function

```
boost::histogram::axis::variant::options::__anoncbfa1a160502(const auto& a)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает traits::options(a)
```

<a id="sym-1667223"></a>

## boost::histogram::axis::variant::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 96 · function

```
bool boost::histogram::axis::variant::inclusive() const
```

AST · строки 96–98

```
97 Возвращает visit([](const auto& a) { return traits::inclusive(a); }, *this)
```

<a id="sym-1667224"></a>

## boost::histogram::axis::variant::inclusive::__anoncbfa1a160602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 97 · function

```
boost::histogram::axis::variant::inclusive::__anoncbfa1a160602(const auto& a)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Возвращает traits::inclusive(a)
```

<a id="sym-1667225"></a>

## boost::histogram::axis::variant::ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 101 · function

```
bool boost::histogram::axis::variant::ordered() const
```

AST · строки 101–103

```
102 Возвращает visit([](const auto& a) { return traits::ordered(a); }, *this)
```

<a id="sym-1667226"></a>

## boost::histogram::axis::variant::ordered::__anoncbfa1a160702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 102 · function

```
boost::histogram::axis::variant::ordered::__anoncbfa1a160702(const auto& a)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает traits::ordered(a)
```

<a id="sym-1667227"></a>

## boost::histogram::axis::variant::continuous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 106 · function

```
bool boost::histogram::axis::variant::continuous() const
```

AST · строки 106–108

```
107 Возвращает visit([](const auto& a) { return traits::continuous(a); }, *this)
```

<a id="sym-1667228"></a>

## boost::histogram::axis::variant::continuous::__anoncbfa1a160802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 107 · function

```
boost::histogram::axis::variant::continuous::__anoncbfa1a160802(const auto& a)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает traits::continuous(a)
```

<a id="sym-1667229"></a>

## boost::histogram::axis::variant::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 112 · function

```
metadata_type & boost::histogram::axis::variant::metadata() const
```

Границы Ctags · строки 112–129

```
113 Возвращает visit( [](const auto& a) -> metadata_type& { using M = decltype(traits::metadata(a)); return detail::static_if<std::is_same<M, metadata_type&>>( [](const auto& a) -> metadata_type& { return traits::metadata(a); }, [](const auto&) -> metadata_type& { BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type")); }, a); }, *this)
```

<a id="sym-1667230"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 114 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160902(const auto& a)
```

Лямбда AST · строки 114–127

```
114 Захват лямбды — []
115 Операция — using M = decltype(traits::metadata(a));
116 Возвращает detail::static_if<std::is_same<M, metadata_type&>>( [](const auto& a) -> metadata_type& { return traits::metadata(a); }, [](const auto&) -> metadata_type& { BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type")); }, a)
```

<a id="sym-1667231"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160902::__anoncbfa1a160a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 117 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160902::__anoncbfa1a160a02(const auto& a)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает traits::metadata(a)
```

<a id="sym-1667232"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160902::__anoncbfa1a160b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 118 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160902::__anoncbfa1a160b02(const auto&)
```

Лямбда AST · строки 118–125

```
118 Захват лямбды — []
119 Вызывает BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type"))
```

<a id="sym-1667233"></a>

## boost::histogram::axis::variant::metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 133 · function

```
metadata_type & boost::histogram::axis::variant::metadata()
```

Границы Ctags · строки 133–150

```
134 Возвращает visit( [](auto& a) -> metadata_type& { using M = decltype(traits::metadata(a)); return detail::static_if<std::is_same<M, metadata_type&>>( [](auto& a) -> metadata_type& { return traits::metadata(a); }, [](auto&) -> metadata_type& { BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type")); }, a); }, *this)
```

<a id="sym-1667234"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 135 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160c02(auto& a)
```

Лямбда AST · строки 135–148

```
135 Захват лямбды — []
136 Операция — using M = decltype(traits::metadata(a));
137 Возвращает detail::static_if<std::is_same<M, metadata_type&>>( [](auto& a) -> metadata_type& { return traits::metadata(a); }, [](auto&) -> metadata_type& { BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type")); }, a)
```

<a id="sym-1667235"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160c02::__anoncbfa1a160d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 138 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160c02::__anoncbfa1a160d02(auto& a)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Возвращает traits::metadata(a)
```

<a id="sym-1667236"></a>

## boost::histogram::axis::variant::metadata::__anoncbfa1a160c02::__anoncbfa1a160e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 139 · function

```
metadata_type & boost::histogram::axis::variant::metadata::__anoncbfa1a160c02::__anoncbfa1a160e02(auto&)
```

Лямбда AST · строки 139–146

```
139 Захват лямбды — []
140 Вызывает BOOST_THROW_EXCEPTION(std::runtime_error( "cannot return metadata of type " + detail::type_name<M>() + " through axis::variant interface which uses type " + detail::type_name<metadata_type>() + "; use boost::histogram::axis::get to obtain a reference " "of this axis type"))
```

<a id="sym-1667237"></a>

## boost::histogram::axis::variant::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 157 · function

```
index_type boost::histogram::axis::variant::index(const U & u) const
```

AST · строки 157–159

```
158 Возвращает visit([&u](const auto& a) { return traits::index(a, u); }, *this)
```

<a id="sym-1667238"></a>

## boost::histogram::axis::variant::index::__anoncbfa1a160f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 158 · function

```
boost::histogram::axis::variant::index::__anoncbfa1a160f02(const auto& a)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [&u]
158 Возвращает traits::index(a, u)
```

<a id="sym-1667239"></a>

## boost::histogram::axis::variant::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 167 · function

```
double boost::histogram::axis::variant::value(real_index_type idx) const
```

AST · строки 167–170

```
168 Возвращает visit([idx](const auto& a) { return traits::value_as<double>(a, idx); }, *this)
```

<a id="sym-1667240"></a>

## boost::histogram::axis::variant::value::__anoncbfa1a161002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 168 · function

```
boost::histogram::axis::variant::value::__anoncbfa1a161002(const auto& a)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [idx]
168 Возвращает traits::value_as<double>(a, idx)
```

<a id="sym-1667241"></a>

## boost::histogram::axis::variant::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 178 · function

```
auto boost::histogram::axis::variant::bin(index_type idx) const
```

AST · строки 178–194

```
179 Возвращает visit( [idx](const auto& a) { return detail::value_method_switch( [idx](const auto& a) { // axis is discrete const double x = traits::value_as<double>(a, idx); return polymorphic_bin<double>(x, x); }, [idx](const auto& a) { // axis is continuous const double x1 = traits::value_as<double>(a, idx); const double x2 = traits::value_as<double>(a, idx + 1); return polymorphic_bin<double>(x1, x2); }, a, detail::priority<1>{}); }, *this)
```

<a id="sym-1667242"></a>

## boost::histogram::axis::variant::bin::__anoncbfa1a161102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 180 · function

```
boost::histogram::axis::variant::bin::__anoncbfa1a161102(const auto& a)
```

Лямбда AST · строки 180–192

```
180 Захват лямбды — [idx]
181 Возвращает detail::value_method_switch( [idx](const auto& a) { // axis is discrete const double x = traits::value_as<double>(a, idx); return polymorphic_bin<double>(x, x); }, [idx](const auto& a) { // axis is continuous const double x1 = traits::value_as<double>(a, idx); const double x2 = traits::value_as<double>(a, idx + 1); return polymorphic_bin<double>(x1, x2); }, a, detail::priority<1>{})
```

<a id="sym-1667243"></a>

## boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 182 · function

```
boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161202(const auto& a)
```

Лямбда AST · строки 182–185

```
182 Захват лямбды — [idx]
183 Объявляет — const double x = traits::value_as<double>(a, idx);
184 Возвращает polymorphic_bin<double>(x, x)
```

<a id="sym-1667244"></a>

## boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 186 · function

```
boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161302(const auto& a)
```

Лямбда AST · строки 186–190

```
186 Захват лямбды — [idx]
187 Объявляет — const double x1 = traits::value_as<double>(a, idx);
188 Объявляет — const double x2 = traits::value_as<double>(a, idx + 1);
189 Возвращает polymorphic_bin<double>(x1, x2)
```

<a id="sym-1667245"></a>

## boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 191 · function

```
boost::histogram::axis::variant::bin::__anoncbfa1a161102::__anoncbfa1a161402(const auto& a)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1667245)

<a id="sym-1667246"></a>

## boost::histogram::axis::variant::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 197 · function

```
void boost::histogram::axis::variant::serialize(Archive & ar,unsigned)
```

AST · строки 197–200

```
198 Объявляет — detail::variant_proxy<variant> p{*this};
199 Операция — ar& make_nvp("variant", p)
```

<a id="sym-1667247"></a>

## boost::histogram::axis::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 215 · function

```
decltype(auto) boost::histogram::axis::visit(Visitor && vis,variant<Us...> & var)
```

Возвращает результат detail::variant_access::visit с аргументами vis, var. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
216 Возвращает detail::variant_access::visit(vis, var)
```

<a id="sym-1667248"></a>

## boost::histogram::axis::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 221 · function

```
decltype(auto) boost::histogram::axis::visit(Visitor && vis,variant<Us...> && var)
```

AST · строки 221–223

```
222 Возвращает detail::variant_access::visit(vis, std::move(var))
```

<a id="sym-1667249"></a>

## boost::histogram::axis::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 227 · function

```
decltype(auto) boost::histogram::axis::visit(Visitor && vis,const variant<Us...> & var)
```

Возвращает результат detail::variant_access::visit с аргументами vis, var. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает detail::variant_access::visit(vis, var)
```

<a id="sym-1667250"></a>

## boost::histogram::axis::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 233 · function

```
auto boost::histogram::axis::get_if(variant<Us...> * v)
```

AST · строки 233–235

```
234 Возвращает detail::variant_access::template get_if<T>(v)
```

<a id="sym-1667251"></a>

## boost::histogram::axis::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 239 · function

```
auto boost::histogram::axis::get_if(const variant<Us...> * v)
```

AST · строки 239–241

```
240 Возвращает detail::variant_access::template get_if<T>(v)
```

<a id="sym-1667252"></a>

## boost::histogram::axis::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 245 · function

```
decltype(auto) boost::histogram::axis::get(variant<Us...> & v)
```

AST · строки 245–249

```
246 Объявляет — auto tp = get_if<T>(&v);
247 Если (!tp)
247   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("T is not the held type"))
248 Возвращает *tp
```

<a id="sym-1667253"></a>

## boost::histogram::axis::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 253 · function

```
decltype(auto) boost::histogram::axis::get(variant<Us...> && v)
```

AST · строки 253–257

```
254 Объявляет — auto tp = get_if<T>(&v);
255 Если (!tp)
255   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("T is not the held type"))
256 Возвращает std::move(*tp)
```

<a id="sym-1667254"></a>

## boost::histogram::axis::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 261 · function

```
decltype(auto) boost::histogram::axis::get(const variant<Us...> & v)
```

AST · строки 261–265

```
262 Объявляет — auto tp = get_if<T>(&v);
263 Если (!tp)
263   Вызывает BOOST_THROW_EXCEPTION(std::runtime_error("T is not the held type"))
264 Возвращает *tp
```

<a id="sym-1667255"></a>

## boost::histogram::axis::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 269 · function

```
decltype(auto) boost::histogram::axis::visit(Visitor && vis,T && var)
```

AST · строки 269–271

```
270 Возвращает std::forward<Visitor>(vis)(std::forward<T>(var))
```

<a id="sym-1667256"></a>

## boost::histogram::axis::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 275 · function

```
decltype(auto) boost::histogram::axis::get(U && u)
```

AST · строки 275–277

```
276 Возвращает std::forward<U>(u)
```

<a id="sym-1667257"></a>

## boost::histogram::axis::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 281 · function

```
auto boost::histogram::axis::get_if(U * u)
```

AST · строки 281–283

```
282 Возвращает reinterpret_cast<T*>(std::is_same<T, std::decay_t<U>>::value ? u : nullptr)
```

<a id="sym-1667258"></a>

## boost::histogram::axis::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 287 · function

```
auto boost::histogram::axis::get_if(const U * u)
```

AST · строки 287–290

```
288 Возвращает reinterpret_cast<const T*>(std::is_same<T, std::decay_t<U>>::value ? u : nullptr)
```

<a id="sym-1667259"></a>

## boost::histogram::axis::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 298 · function

```
bool boost::histogram::axis::operator ==(const variant<Us...> & u,const variant<Vs...> & v)
```

AST · строки 298–300

```
299 Возвращает visit([&](const auto& vi) { return u == vi; }, v)
```

<a id="sym-1667260"></a>

## boost::histogram::axis::operator ==::__anoncbfa1a161502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 299 · function

```
boost::histogram::axis::operator ==::__anoncbfa1a161502(const auto& vi)
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [&]
299 Возвращает u == vi
```

<a id="sym-1667261"></a>

## boost::histogram::axis::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 308 · function

```
bool boost::histogram::axis::operator ==(const variant<Us...> & u,const T & t)
```

AST · строки 308–319

```
309 Операция — using V = variant<Us...>;
310 Возвращает detail::static_if_c<(mp11::mp_contains<V, T>::value || mp11::mp_contains<V, T*>::value || mp11::mp_contains<V, const T*>::value)>( [&](const auto& t) { using U = std::decay_t<decltype(t)>; const U* tp = detail::variant_access::template get_if<U>(&u); return tp && detail::relaxed_equal{}(*tp, t); }, [&](const auto&) { return false; }, t)
```

<a id="sym-1667262"></a>

## boost::histogram::axis::operator ==::__anoncbfa1a161602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 313 · function

```
boost::histogram::axis::operator ==::__anoncbfa1a161602(const auto& t)
```

Лямбда AST · строки 313–317

```
313 Захват лямбды — [&]
314 Операция — using U = std::decay_t<decltype(t)>;
315 Объявляет — const U* tp = detail::variant_access::template get_if<U>(&u);
316 Возвращает tp && detail::relaxed_equal{}(*tp, t)
```

<a id="sym-1667263"></a>

## boost::histogram::axis::operator ==::__anoncbfa1a161702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 318 · function

```
boost::histogram::axis::operator ==::__anoncbfa1a161702(const auto&)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [&]
318 Возвращает false
```

<a id="sym-1667264"></a>

## boost::histogram::axis::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 322 · function

```
bool boost::histogram::axis::operator ==(const T & t,const variant<Us...> & u)
```

Результат определяет оператор == для левого операнда u и правого операнда t.

AST · строки 322–324

```
323 Возвращает u == t
```

<a id="sym-1667265"></a>

## boost::histogram::axis::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 328 · function

```
bool boost::histogram::axis::operator !=(const variant<Us...> & u,const variant<Ts...> & t)
```

AST · строки 328–330

```
329 Возвращает !(u == t)
```

<a id="sym-1667266"></a>

## boost::histogram::axis::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 334 · function

```
bool boost::histogram::axis::operator !=(const variant<Us...> & u,const T & t)
```

AST · строки 334–336

```
335 Возвращает !(u == t)
```

<a id="sym-1667267"></a>

## boost::histogram::axis::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/variant.hpp, строка 340 · function

```
bool boost::histogram::axis::operator !=(const T & t,const variant<Us...> & u)
```

Результат определяет оператор != для левого операнда u и правого операнда t.

AST · строки 340–342

```
341 Возвращает u != t
```

<a id="sym-1667268"></a>

## boost::histogram::detail::accumulator_traits_impl_call_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 34 · prototype

```
accumulator_traits_holder<true,Ts...> boost::histogram::detail::accumulator_traits_impl_call_op(R (T::*)(boost::histogram::weight_type<U>,Ts...))
```

Комментарий исходника

```
member function pointer with weight_type as first argument is better match
```

<a id="sym-1667269"></a>

## boost::histogram::detail::accumulator_traits_impl_call_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 38 · prototype

```
accumulator_traits_holder<true,Ts...> boost::histogram::detail::accumulator_traits_impl_call_op(R (T::*)(boost::histogram::weight_type<U> &,Ts...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1667270"></a>

## boost::histogram::detail::accumulator_traits_impl_call_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 42 · prototype

```
accumulator_traits_holder<true,Ts...> boost::histogram::detail::accumulator_traits_impl_call_op(R (T::*)(boost::histogram::weight_type<U> &&,Ts...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1667271"></a>

## boost::histogram::detail::accumulator_traits_impl_call_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 46 · prototype

```
accumulator_traits_holder<true,Ts...> boost::histogram::detail::accumulator_traits_impl_call_op(R (T::*)(const boost::histogram::weight_type<U> &,Ts...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1667272"></a>

## boost::histogram::detail::accumulator_traits_impl_call_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 51 · prototype

```
accumulator_traits_holder<false,Ts...> boost::histogram::detail::accumulator_traits_impl_call_op(R (T::*)(Ts...))
```

Комментарий исходника

```
member function pointer only considered if all specializations above fail
```

<a id="sym-1667273"></a>

## boost::histogram::detail::accumulator_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 54 · prototype

```
decltype(accumulator_traits_impl_call_op (& T::operator ())) boost::histogram::detail::accumulator_traits_impl(T &,priority<2>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667274"></a>

## boost::histogram::detail::accumulator_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 58 · prototype

```
decltype(std::declval<T &> ()+=std::declval<boost::histogram::weight_type<int>> (),accumulator_traits_holder<true>{}) boost::histogram::detail::accumulator_traits_impl(T &,priority<2>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667275"></a>

## boost::histogram::detail::accumulator_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 64 · prototype

```
decltype(std::declval<T &> ()+=0,accumulator_traits_holder<true>{}) boost::histogram::detail::accumulator_traits_impl(T &,priority<1>)
```

Комментарий исходника

```
fallback for simple arithmetic types that do not implement adding a weight_type
```

<a id="sym-1667276"></a>

## boost::histogram::detail::accumulator_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 68 · prototype

```
accumulator_traits_holder<false> boost::histogram::detail::accumulator_traits_impl(T &,priority<0>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667277"></a>

## boost::histogram::detail::accumulator_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/accumulator_traits.hpp, строка 72 · function

```
accumulator_traits_holder<false,S> boost::histogram::detail::accumulator_traits_impl(boost::accumulators::accumulator_set<S,F,W> &,priority<2>)
```

AST · строки 72–77

```
74 Операция — static_assert(std::is_same<W, void>::value, "accumulator_set with weights is not directly supported, please use " "a wrapper class that implements the Accumulator concept");
```

<a id="sym-1667278"></a>

## boost::histogram::detail::array_wrapper::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 39 · function

```
void boost::histogram::detail::array_wrapper::serialize(Archive & ar,unsigned)
```

AST · строки 39–54

```
40 Вызывает static_if_c<(has_array_optimization<Archive>::value && std::is_trivially_copyable<T>::value)>( [this](auto& ar) { // cannot use and therefore bypass save_array / load_array interface, because // it requires exact type boost::serialization::array_wrapper<T> static_if_c<Archive::is_loading::value>( [this](auto& ar) { ar.load_binary(this->ptr, sizeof(T) * this->size); }, [this](auto& ar) { ar.save_binary(this->ptr, sizeof(T) * this->size); }, ar); }, [this](auto& ar) { for (auto&& x : make_span(this->ptr, this->size)) ar& make_nvp("item", x); }, ar)
```

<a id="sym-1667279"></a>

## boost::histogram::detail::array_wrapper::serialize::__anone100685e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 42 · function

```
boost::histogram::detail::array_wrapper::serialize::__anone100685e0102(auto& ar)
```

Лямбда AST · строки 42–49

```
42 Захват лямбды — [this]
45 Вызывает static_if_c<Archive::is_loading::value>( [this](auto& ar) { ar.load_binary(this->ptr, sizeof(T) * this->size); }, [this](auto& ar) { ar.save_binary(this->ptr, sizeof(T) * this->size); }, ar)
```

<a id="sym-1667280"></a>

## boost::histogram::detail::array_wrapper::serialize::__anone100685e0102::__anone100685e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 46 · function

```
boost::histogram::detail::array_wrapper::serialize::__anone100685e0102::__anone100685e0202(auto& ar)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [this]
46 Вызывает ar.load_binary(this->ptr, sizeof(T) * this->size)
```

<a id="sym-1667281"></a>

## boost::histogram::detail::array_wrapper::serialize::__anone100685e0102::__anone100685e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 47 · function

```
boost::histogram::detail::array_wrapper::serialize::__anone100685e0102::__anone100685e0302(auto& ar)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Вызывает ar.save_binary(this->ptr, sizeof(T) * this->size)
```

<a id="sym-1667282"></a>

## boost::histogram::detail::array_wrapper::serialize::__anone100685e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 50 · function

```
boost::histogram::detail::array_wrapper::serialize::__anone100685e0402(auto& ar)
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — [this]
51 Перебор — for (auto&& x : make_span(this->ptr, this->size))
51   Операция — ar& make_nvp("item", x)
```

<a id="sym-1667283"></a>

## boost::histogram::detail::make_array_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/array_wrapper.hpp, строка 58 · function

```
auto boost::histogram::detail::make_array_wrapper(T * t,std::size_t s)
```

AST · строки 58–60

```
59 Возвращает array_wrapper<T>{t, s}
```

<a id="sym-1667284"></a>

## boost::histogram::detail::atomic_number::atomic_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 26 · prototype

```
boost::histogram::detail::atomic_number::atomic_number()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667285"></a>

## boost::histogram::detail::atomic_number::atomic_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 27 · function

```
boost::histogram::detail::atomic_number::atomic_number(const atomic_number & o)
```

AST · строки 27–27

```
27 Инициализирует — : std::atomic<T>{o.load()}
27 Пустое тело функции.
```

<a id="sym-1667286"></a>

## boost::histogram::detail::atomic_number::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 28 · function

```
atomic_number & boost::histogram::detail::atomic_number::operator =(const atomic_number & o)
```

Границы Ctags · строки 28–31

```
29 Вызывает this->store(o.load())
30 Возвращает *this
```

<a id="sym-1667287"></a>

## boost::histogram::detail::atomic_number::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 34 · function

```
atomic_number & boost::histogram::detail::atomic_number::operator ++()
```

Границы Ctags · строки 34–37

```
35 Вызывает increment_impl(static_cast<base_t&>(*this), priority<1>{})
36 Возвращает *this
```

<a id="sym-1667288"></a>

## boost::histogram::detail::atomic_number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 40 · function

```
atomic_number & boost::histogram::detail::atomic_number::operator +=(const T & x)
```

Границы Ctags · строки 40–43

```
41 Вызывает add_impl(static_cast<base_t&>(*this), x, priority<1>{})
42 Возвращает *this
```

<a id="sym-1667289"></a>

## boost::histogram::detail::atomic_number::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 46 · function

```
atomic_number & boost::histogram::detail::atomic_number::operator *=(const T & x)
```

Границы Ctags · строки 46–49

```
47 Вызывает this->store(this->load() * x)
48 Возвращает *this
```

<a id="sym-1667290"></a>

## boost::histogram::detail::atomic_number::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 52 · function

```
atomic_number & boost::histogram::detail::atomic_number::operator /=(const T & x)
```

Границы Ctags · строки 52–55

```
53 Вызывает this->store(this->load() / x)
54 Возвращает *this
```

<a id="sym-1667291"></a>

## boost::histogram::detail::atomic_number::increment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 60 · function

```
auto boost::histogram::detail::atomic_number::increment_impl(std::atomic<U> & a,priority<1>)
```

AST · строки 60–62

```
61 Возвращает ++a
```

<a id="sym-1667292"></a>

## boost::histogram::detail::atomic_number::increment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 66 · function

```
void boost::histogram::detail::atomic_number::increment_impl(std::atomic<U> &,priority<0>)
```

AST с фрагментами · строки 66–68

```
67 Вызывает this->operator+=(static_cast<U>(1))
```

<a id="sym-1667293"></a>

## boost::histogram::detail::atomic_number::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 72 · function

```
auto boost::histogram::detail::atomic_number::add_impl(std::atomic<U> & a,const U & x,priority<1>)
```

AST · строки 72–75

```
74 Возвращает a += x
```

<a id="sym-1667294"></a>

## boost::histogram::detail::atomic_number::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/atomic_number.hpp, строка 79 · function

```
void boost::histogram::detail::atomic_number::add_impl(std::atomic<U> & a,const U & x,priority<0>)
```

AST · строки 79–86

```
80 Объявляет — U expected = a.load();
84 Цикл с условием — while (!a.compare_exchange_weak(expected, expected + x))
85   Операция — ;
```

<a id="sym-1667295"></a>

## boost::histogram::detail::for_each_axis_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 43 · function

```
void boost::histogram::detail::for_each_axis_impl(dynamic_size,T & t,Unary & p)
```

AST · строки 43–45

```
44 Перебор — for (auto& a : t)
44   Вызывает axis::visit(p, a)
```

<a id="sym-1667296"></a>

## boost::histogram::detail::for_each_axis_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 48 · function

```
void boost::histogram::detail::for_each_axis_impl(N,T & t,Unary & p)
```

Передаёт управление mp11::tuple_for_each с аргументами t, p. Сам вызов записан как отдельная инструкция.

AST · строки 48–50

```
49 Вызывает mp11::tuple_for_each(t, p)
```

<a id="sym-1667297"></a>

## boost::histogram::detail::for_each_axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 54 · function

```
void boost::histogram::detail::for_each_axis(T && t,Unary && p)
```

AST · строки 54–56

```
55 Вызывает for_each_axis_impl(relaxed_tuple_size(t), t, p)
```

<a id="sym-1667298"></a>

## boost::histogram::detail::axis_merger::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 61 · function

```
T boost::histogram::detail::axis_merger::operator ()(const T & a,const U & u)
```

AST · строки 61–68

```
62 Объявляет — const T* bp = ptr_cast<T>(&u);
63 Если (!bp)
63   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes not mergable"))
64 Операция — using O = axis::traits::get_options<T>;
65 Объявляет — constexpr bool discrete_and_growing = axis::traits::is_continuous<T>::value == false && O::test(axis::option::growth);
67 Возвращает impl(mp11::mp_bool<discrete_and_growing>{}, a, *bp)
```

<a id="sym-1667299"></a>

## boost::histogram::detail::axis_merger::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 71 · function

```
T boost::histogram::detail::axis_merger::impl(std::false_type,const T & a,const T & b)
```

AST · строки 71–75

```
72 Если (!relaxed_equal{}(a, b))
73   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes not mergable"))
74 Возвращает a
```

<a id="sym-1667300"></a>

## boost::histogram::detail::axis_merger::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 78 · function

```
T boost::histogram::detail::axis_merger::impl(std::true_type,const T & a,const T & b)
```

AST · строки 78–89

```
79 Если (relaxed_equal{}(axis::traits::metadata(a), axis::traits::metadata(b)))
80   Объявляет — auto r = a;
81   Если (axis::traits::is_ordered<T>::value)
82     Вызывает r.update(b.value(0))
83     Вызывает r.update(b.value(b.size() - 1))
84   Иначе
85     Перебор — for (auto&& v : b)
85       Вызывает r.update(v)
86   Возвращает r
88 Возвращает impl(std::false_type{}, a, b)
```

<a id="sym-1667301"></a>

## boost::histogram::detail::make_empty_dynamic_axes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 94 · function

```
auto boost::histogram::detail::make_empty_dynamic_axes(const T & axes)
```

Возвращает результат make_default с аргументами axes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–96

```
95 Возвращает make_default(axes)
```

<a id="sym-1667302"></a>

## boost::histogram::detail::make_empty_dynamic_axes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 99 · function

```
auto boost::histogram::detail::make_empty_dynamic_axes(const std::tuple<Ts...> &)
```

AST · строки 99–104

```
100 Объявляет — using namespace ::boost::mp11;
101 Операция — using L = mp_unique<axis::variant<Ts...>>;
103 Возвращает std::vector<mp_if_c<(mp_size<L>::value == 1), mp_first<L>, L>>{}
```

<a id="sym-1667303"></a>

## boost::histogram::detail::axes_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 107 · function

```
auto boost::histogram::detail::axes_transform_impl(const T & t,Functor && f,mp11::index_sequence<Is...>)
```

AST · строки 107–109

```
108 Возвращает std::make_tuple(f(Is, std::get<Is>(t))...)
```

<a id="sym-1667304"></a>

## boost::histogram::detail::axes_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 113 · function

```
auto boost::histogram::detail::axes_transform(const std::tuple<Ts...> & old_axes,Functor && f)
```

AST · строки 113–116

```
114 Возвращает axes_transform_impl(old_axes, std::forward<Functor>(f), mp11::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-1667305"></a>

## boost::histogram::detail::axes_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 120 · function

```
T boost::histogram::detail::axes_transform(const T & old_axes,Functor && f)
```

AST · строки 120–125

```
121 Объявляет — T axes = make_default(old_axes);
122 Вызывает axes.reserve(old_axes.size())
123 Вызывает for_each_axis(old_axes, [&](const auto& a) { axes.emplace_back(f(axes.size(), a)); })
124 Возвращает axes
```

<a id="sym-1667306"></a>

## boost::histogram::detail::axes_transform::__anon9cd2c8d00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 123 · function

```
boost::histogram::detail::axes_transform::__anon9cd2c8d00102(const auto& a)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [&]
123 Вызывает axes.emplace_back(f(axes.size(), a))
```

<a id="sym-1667307"></a>

## boost::histogram::detail::axes_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 128 · function

```
std::tuple<Ts...> boost::histogram::detail::axes_transform_impl(const std::tuple<Ts...> & lhs,const std::tuple<Ts...> & rhs,Binary && bin,mp11::index_sequence<Is...>)
```

AST · строки 128–132

```
131 Возвращает std::make_tuple(bin(std::get<Is>(lhs), std::get<Is>(rhs))...)
```

<a id="sym-1667308"></a>

## boost::histogram::detail::axes_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 135 · function

```
std::tuple<Ts...> boost::histogram::detail::axes_transform(const std::tuple<Ts...> & lhs,const std::tuple<Ts...> & rhs,Binary && bin)
```

AST · строки 135–138

```
137 Возвращает axes_transform_impl(lhs, rhs, bin, mp11::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-1667309"></a>

## boost::histogram::detail::axes_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 141 · function

```
T boost::histogram::detail::axes_transform(const T & lhs,const T & rhs,Binary && bin)
```

AST · строки 141–155

```
142 Объявляет — T ax = make_default(lhs);
143 Вызывает ax.reserve(lhs.size())
144 Объявляет — using std::begin;
145 Объявляет — auto ir = begin(rhs);
146 Перебор — for (auto&& li : lhs)
147   Вызывает axis::visit( [&](const auto& li) { axis::visit([&](const auto& ri) { ax.emplace_back(bin(li, ri)); }, *ir); }, li)
152   Операция — ++ir
154 Возвращает ax
```

<a id="sym-1667310"></a>

## boost::histogram::detail::axes_transform::__anon9cd2c8d00202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 148 · function

```
boost::histogram::detail::axes_transform::__anon9cd2c8d00202(const auto& li)
```

Лямбда AST · строки 148–150

```
148 Захват лямбды — [&]
149 Вызывает axis::visit([&](const auto& ri) { ax.emplace_back(bin(li, ri)); }, *ir)
```

<a id="sym-1667311"></a>

## boost::histogram::detail::axes_transform::__anon9cd2c8d00202::__anon9cd2c8d00302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 149 · function

```
boost::histogram::detail::axes_transform::__anon9cd2c8d00202::__anon9cd2c8d00302(const auto& ri)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&]
149 Вызывает ax.emplace_back(bin(li, ri))
```

<a id="sym-1667312"></a>

## boost::histogram::detail::axes_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 158 · function

```
unsigned boost::histogram::detail::axes_rank(const T & axes)
```

AST · строки 158–162

```
159 Объявляет — using std::begin;
160 Объявляет — using std::end;
161 Возвращает static_cast<unsigned>(std::distance(begin(axes), end(axes)))
```

<a id="sym-1667313"></a>

## boost::histogram::detail::axes_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 165 · function

```
unsigned boost::histogram::detail::axes_rank(const std::tuple<Ts...> &)
```

AST · строки 165–167

```
166 Возвращает static_cast<unsigned>(sizeof...(Ts))
```

<a id="sym-1667314"></a>

## boost::histogram::detail::throw_if_axes_is_too_large

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 170 · function

```
void boost::histogram::detail::throw_if_axes_is_too_large(const T & axes)
```

AST · строки 170–177

```
171 Если (axes_rank(axes) > BOOST_HISTOGRAM_DETAIL_AXES_LIMIT)
172   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("length of axis vector exceeds internal buffers, " "recompile with " "-DBOOST_HISTOGRAM_DETAIL_AXES_LIMIT=<new max size> " "to increase internal buffers"))
```

<a id="sym-1667315"></a>

## boost::histogram::detail::throw_if_axes_is_too_large

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 181 · function

```
void boost::histogram::detail::throw_if_axes_is_too_large(const std::tuple<Ts...> &)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1667316"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 184 · function

```
decltype(auto) boost::histogram::detail::axis_get(std::tuple<Ts...> & axes)
```

AST · строки 184–186

```
185 Возвращает std::get<N>(axes)
```

<a id="sym-1667317"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 189 · function

```
decltype(auto) boost::histogram::detail::axis_get(const std::tuple<Ts...> & axes)
```

AST · строки 189–191

```
190 Возвращает std::get<N>(axes)
```

<a id="sym-1667318"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 194 · function

```
decltype(auto) boost::histogram::detail::axis_get(T & axes)
```

Возвращает результат индексирования axes значением N. Проверка допустимости индекса внутри оператора [] зависит от типа axes.

AST · строки 194–196

```
195 Возвращает axes[N]
```

<a id="sym-1667319"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 199 · function

```
decltype(auto) boost::histogram::detail::axis_get(const T & axes)
```

Возвращает результат индексирования axes значением N. Проверка допустимости индекса внутри оператора [] зависит от типа axes.

AST · строки 199–201

```
200 Возвращает axes[N]
```

<a id="sym-1667320"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 204 · function

```
auto boost::histogram::detail::axis_get(std::tuple<Ts...> & axes,const unsigned i)
```

AST · строки 204–208

```
205 Объявляет — constexpr auto S = sizeof...(Ts);
206 Операция — using V = mp11::mp_unique<axis::variant<Ts*...>>;
207 Возвращает mp11::mp_with_index<S>(i, [&axes](auto i) { return V(&std::get<i>(axes)); })
```

<a id="sym-1667321"></a>

## boost::histogram::detail::axis_get::__anon9cd2c8d00402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 207 · function

```
boost::histogram::detail::axis_get::__anon9cd2c8d00402(auto i)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [&axes]
207 Возвращает V(&std::get<i>(axes))
```

<a id="sym-1667322"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 211 · function

```
auto boost::histogram::detail::axis_get(const std::tuple<Ts...> & axes,const unsigned i)
```

AST · строки 211–215

```
212 Объявляет — constexpr auto S = sizeof...(Ts);
213 Операция — using V = mp11::mp_unique<axis::variant<const Ts*...>>;
214 Возвращает mp11::mp_with_index<S>(i, [&axes](auto i) { return V(&std::get<i>(axes)); })
```

<a id="sym-1667323"></a>

## boost::histogram::detail::axis_get::__anon9cd2c8d00502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 214 · function

```
boost::histogram::detail::axis_get::__anon9cd2c8d00502(auto i)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [&axes]
214 Возвращает V(&std::get<i>(axes))
```

<a id="sym-1667324"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 218 · function

```
decltype(auto) boost::histogram::detail::axis_get(T & axes,const unsigned i)
```

Возвращает результат индексирования axes значением i. Проверка допустимости индекса внутри оператора [] зависит от типа axes.

AST · строки 218–220

```
219 Возвращает axes[i]
```

<a id="sym-1667325"></a>

## boost::histogram::detail::axis_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 223 · function

```
decltype(auto) boost::histogram::detail::axis_get(const T & axes,const unsigned i)
```

Возвращает результат индексирования axes значением i. Проверка допустимости индекса внутри оператора [] зависит от типа axes.

AST · строки 223–225

```
224 Возвращает axes[i]
```

<a id="sym-1667326"></a>

## boost::histogram::detail::axes_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 228 · function

```
bool boost::histogram::detail::axes_equal_impl(const T & t,const U & u,mp11::index_sequence<Is...>)
```

AST · строки 228–234

```
229 Объявляет — bool result = true;
231 Операция — (void)std::initializer_list<bool>{ (result &= relaxed_equal{}(std::get<Is>(t), std::get<Is>(u)))...}
233 Возвращает result
```

<a id="sym-1667327"></a>

## boost::histogram::detail::axes_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 237 · function

```
bool boost::histogram::detail::axes_equal_impl(const std::tuple<Ts...> & t,const std::tuple<Us...> & u)
```

AST · строки 237–240

```
238 Возвращает axes_equal_impl( t, u, mp11::make_index_sequence<(std::min)(sizeof...(Ts), sizeof...(Us))>{})
```

<a id="sym-1667328"></a>

## boost::histogram::detail::axes_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 243 · function

```
bool boost::histogram::detail::axes_equal_impl(const std::tuple<Ts...> & t,const U & u)
```

AST · строки 243–252

```
244 Объявляет — using std::begin;
245 Объявляет — auto iu = begin(u);
246 Объявляет — bool result = true;
247 Вызывает mp11::tuple_for_each(t, [&](const auto& ti) { axis::visit([&](const auto& ui) { result &= relaxed_equal{}(ti, ui); }, *iu); ++iu; })
251 Возвращает result
```

<a id="sym-1667329"></a>

## boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 247 · function

```
boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00602(const auto& ti)
```

Лямбда AST · строки 247–250

```
247 Захват лямбды — [&]
248 Вызывает axis::visit([&](const auto& ui) { result &= relaxed_equal{}(ti, ui); }, *iu)
249 Операция — ++iu
```

<a id="sym-1667330"></a>

## boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00602::__anon9cd2c8d00702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 248 · function

```
boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00602::__anon9cd2c8d00702(const auto& ui)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [&]
248 Обновляет result операцией &= с relaxed_equal{}(ti, ui)
```

<a id="sym-1667331"></a>

## boost::histogram::detail::axes_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 255 · function

```
bool boost::histogram::detail::axes_equal_impl(const T & t,const std::tuple<Us...> & u)
```

Возвращает результат axes_equal_impl с аргументами u, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает axes_equal_impl(u, t)
```

<a id="sym-1667332"></a>

## boost::histogram::detail::axes_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 260 · function

```
bool boost::histogram::detail::axes_equal_impl(const T & t,const U & u)
```

AST · строки 260–273

```
261 Объявляет — using std::begin;
262 Объявляет — auto iu = begin(u);
263 Объявляет — bool result = true;
264 Перебор — for (auto&& ti : t)
265   Вызывает axis::visit( [&](const auto& ti) { axis::visit([&](const auto& ui) { result &= relaxed_equal{}(ti, ui); }, *iu); }, ti)
270   Операция — ++iu
272 Возвращает result
```

<a id="sym-1667333"></a>

## boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 266 · function

```
boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00802(const auto& ti)
```

Лямбда AST · строки 266–268

```
266 Захват лямбды — [&]
267 Вызывает axis::visit([&](const auto& ui) { result &= relaxed_equal{}(ti, ui); }, *iu)
```

<a id="sym-1667334"></a>

## boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00802::__anon9cd2c8d00902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 267 · function

```
boost::histogram::detail::axes_equal_impl::__anon9cd2c8d00802::__anon9cd2c8d00902(const auto& ui)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [&]
267 Обновляет result операцией &= с relaxed_equal{}(ti, ui)
```

<a id="sym-1667335"></a>

## boost::histogram::detail::axes_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 276 · function

```
bool boost::histogram::detail::axes_equal(const T & t,const U & u)
```

AST · строки 276–278

```
277 Возвращает axes_rank(t) == axes_rank(u) && axes_equal_impl(t, u)
```

<a id="sym-1667336"></a>

## boost::histogram::detail::axes_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 283 · function

```
std::enable_if_t<!(std::is_same<std::tuple<Ts...>,std::tuple<Us...>>::value)> boost::histogram::detail::axes_assign(std::tuple<Ts...> &,const std::tuple<Us...> &)
```

AST · строки 283–285

```
284 Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot assign axes, types do not match"))
```

<a id="sym-1667337"></a>

## boost::histogram::detail::axes_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 288 · function

```
void boost::histogram::detail::axes_assign(std::tuple<Ts...> & t,const std::tuple<Ts...> & u)
```

Выполняет присваивание t из u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–290

```
289 Записывает в t значение u
```

<a id="sym-1667338"></a>

## boost::histogram::detail::axes_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 293 · function

```
void boost::histogram::detail::axes_assign(std::tuple<Ts...> & t,const U & u)
```

AST · строки 293–305

```
294 Если (sizeof...(Ts) == detail::size(u))
295   Объявляет — using std::begin;
296   Объявляет — auto iu = begin(u);
297   Вызывает mp11::tuple_for_each(t, [&](auto& ti) { using T = std::decay_t<decltype(ti)>; ti = axis::get<T>(*iu); ++iu; })
302   Завершает вызов без значения
304 Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot assign axes, sizes do not match"))
```

<a id="sym-1667339"></a>

## boost::histogram::detail::axes_assign::__anon9cd2c8d00a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 297 · function

```
boost::histogram::detail::axes_assign::__anon9cd2c8d00a02(auto& ti)
```

Лямбда AST · строки 297–301

```
297 Захват лямбды — [&]
298 Операция — using T = std::decay_t<decltype(ti)>;
299 Записывает в ti значение axis::get<T>(*iu)
300 Операция — ++iu
```

<a id="sym-1667340"></a>

## boost::histogram::detail::axes_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 308 · function

```
void boost::histogram::detail::axes_assign(T & t,const std::tuple<Us...> & u)
```

AST · строки 308–314

```
310 Вызывает t.resize(sizeof...(Us))
311 Объявляет — using std::begin;
312 Объявляет — auto it = begin(t);
313 Вызывает mp11::tuple_for_each(u, [&](const auto& ui) { *it++ = ui; })
```

<a id="sym-1667341"></a>

## boost::histogram::detail::axes_assign::__anon9cd2c8d00b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 313 · function

```
boost::histogram::detail::axes_assign::__anon9cd2c8d00b02(const auto& ui)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [&]
313 Записывает в *it++ значение ui
```

<a id="sym-1667342"></a>

## boost::histogram::detail::axes_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 317 · function

```
void boost::histogram::detail::axes_assign(T & t,const U & u)
```

AST · строки 317–319

```
318 Вызывает t.assign(u.begin(), u.end())
```

<a id="sym-1667343"></a>

## boost::histogram::detail::axes_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 322 · function

```
void boost::histogram::detail::axes_serialize(Archive & ar,T & axes)
```

AST · строки 322–324

```
323 Операция — ar& make_nvp("axes", axes)
```

<a id="sym-1667344"></a>

## boost::histogram::detail::axes_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 327 · function

```
void boost::histogram::detail::axes_serialize(Archive & ar,std::tuple<Ts...> & axes)
```

AST · строки 327–337

```
329 Операция — struct proxy { std::tuple<Ts...>& t; void serialize(Archive& ar, unsigned /* version */) { mp11::tuple_for_each(t, [&ar](auto& x) { ar& make_nvp("item", x); }); } }
335 Объявляет — proxy p{axes};
336 Операция — ar& make_nvp("axes", p)
```

<a id="sym-1667345"></a>

## boost::histogram::detail::axes_serialize::proxy::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 331 · function

```
void boost::histogram::detail::axes_serialize::proxy::serialize(Archive & ar,unsigned)
```

AST · строки 331–333

```
332 Вызывает mp11::tuple_for_each(t, [&ar](auto& x) { ar& make_nvp("item", x); })
```

<a id="sym-1667346"></a>

## boost::histogram::detail::axes_serialize::proxy::serialize::__anon9cd2c8d00c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 332 · function

```
boost::histogram::detail::axes_serialize::proxy::serialize::__anon9cd2c8d00c02(auto& x)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [&ar]
332 Операция — ar& make_nvp("item", x)
```

<a id="sym-1667347"></a>

## boost::histogram::detail::bincount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 341 · function

```
std::size_t boost::histogram::detail::bincount(const T & axes)
```

AST · строки 341–350

```
342 Объявляет — std::size_t n = 1;
343 Вызывает for_each_axis(axes, [&n](const auto& a) { const auto old = n; const auto s = axis::traits::extent(a); n *= s; if (s > 0 && n < old) BOOST_THROW_EXCEPTION(std::overflow_error("bincount overflow")); })
349 Возвращает n
```

<a id="sym-1667348"></a>

## boost::histogram::detail::bincount::__anon9cd2c8d00d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 343 · function

```
boost::histogram::detail::bincount::__anon9cd2c8d00d02(const auto& a)
```

Лямбда AST · строки 343–348

```
343 Захват лямбды — [&n]
344 Объявляет — const auto old = n;
345 Объявляет — const auto s = axis::traits::extent(a);
346 Обновляет n операцией *= с s
347 Если (s > 0 && n < old)
347   Вызывает BOOST_THROW_EXCEPTION(std::overflow_error("bincount overflow"))
```

<a id="sym-1667349"></a>

## boost::histogram::detail::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 368 · function

```
std::size_t boost::histogram::detail::offset(const T & axes)
```

AST · строки 368–379

```
369 Объявляет — std::size_t n = 0;
370 Объявляет — auto stride = static_cast<std::size_t>(1);
371 Вызывает for_each_axis(axes, [&](const auto& a) { if (axis::traits::options(a) & axis::option::growth) n = invalid_index; else if (n != invalid_index && axis::traits::options(a) & axis::option::underflow) n += stride; stride *= axis::traits::extent(a); })
378 Возвращает n
```

<a id="sym-1667350"></a>

## boost::histogram::detail::offset::__anon9cd2c8d00e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 371 · function

```
boost::histogram::detail::offset::__anon9cd2c8d00e02(const auto& a)
```

Лямбда AST · строки 371–377

```
371 Захват лямбды — [&]
372 Если (axis::traits::options(a) & axis::option::growth)
373   Записывает в n значение invalid_index
374 Иначе
374   Если (n != invalid_index && axis::traits::options(a) & axis::option::underflow)
375     Обновляет n операцией += с stride
376 Обновляет stride операцией *= с axis::traits::extent(a)
```

<a id="sym-1667351"></a>

## boost::histogram::detail::make_stack_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 383 · function

```
auto boost::histogram::detail::make_stack_buffer(const A & a)
```

AST · строки 383–385

```
384 Возвращает sub_array<T, buffer_size<A>::value>(axes_rank(a))
```

<a id="sym-1667352"></a>

## boost::histogram::detail::make_stack_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 389 · function

```
auto boost::histogram::detail::make_stack_buffer(const A & a,const T & t)
```

AST · строки 389–391

```
390 Возвращает sub_array<T, buffer_size<A>::value>(axes_rank(a), t)
```

<a id="sym-1667353"></a>

## boost::histogram::detail::type_score

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/axes.hpp, строка 435 · function

```
std::size_t boost::histogram::detail::type_score()
```

AST · строки 435–439

```
436 Возвращает sizeof(T) * (std::is_integral<T>::value ? 1 : std::is_floating_point<T>::value ? 10 : 100)
```

<a id="sym-1667354"></a>

## boost::histogram::detail::type_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/common_type.hpp, строка 33 · function

```
std::size_t boost::histogram::detail::type_rank()
```

AST · строки 33–39

```
34 Операция — using T = typename Storage::value_type;
35 Возвращает !std::is_arithmetic<T>::value * 10000 + std::is_floating_point<T>::value * 100 + 10 * sizeof(T) + 2 * is_array_like<Storage>::value + is_vector_like<Storage>::value
38 Операция — ;
```

<a id="sym-1667355"></a>

## boost::histogram::detail::counting_streambuf::counting_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 27 · function

```
boost::histogram::detail::counting_streambuf::counting_streambuf(std::streamsize & c)
```

AST · строки 27–27

```
27 Инициализирует — : p_count(&c)
27 Пустое тело функции.
```

<a id="sym-1667356"></a>

## boost::histogram::detail::counting_streambuf::xsputn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 29 · function

```
std::streamsize boost::histogram::detail::counting_streambuf::xsputn(const char_type *,std::streamsize n)
```

AST · строки 29–32

```
30 Обновляет *p_count операцией += с n
31 Возвращает n
```

<a id="sym-1667357"></a>

## boost::histogram::detail::counting_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 34 · function

```
int_type boost::histogram::detail::counting_streambuf::overflow(int_type ch)
```

AST · строки 34–37

```
35 Операция — ++*p_count
36 Возвращает ch
```

<a id="sym-1667358"></a>

## boost::histogram::detail::count_guard::count_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 49 · function

```
boost::histogram::detail::count_guard::count_guard(bos & os,std::streamsize & s)
```

AST · строки 49–49

```
49 Инициализирует — : csb(s), p_os(&os), p_rdbuf(os.rdbuf(&csb))
49 Пустое тело функции.
```

<a id="sym-1667359"></a>

## boost::histogram::detail::count_guard::count_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 51 · function

```
boost::histogram::detail::count_guard::count_guard(count_guard && o)
```

AST · строки 51–52

```
52 Инициализирует — : csb(o.csb), p_os(boost::exchange(o.p_os, nullptr)), p_rdbuf(o.p_rdbuf)
52 Пустое тело функции.
```

<a id="sym-1667360"></a>

## boost::histogram::detail::count_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 54 · function

```
count_guard & boost::histogram::detail::count_guard::operator =(count_guard && o)
```

Границы Ctags · строки 54–61

```
55 Если (this != &o)
56   Записывает в csb значение std::move(o.csb)
57   Записывает в p_os значение boost::exchange(o.p_os, nullptr)
58   Записывает в p_rdbuf значение o.p_rdbuf
60 Возвращает *this
```

<a id="sym-1667361"></a>

## boost::histogram::detail::count_guard::~count_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 63 · function

```
boost::histogram::detail::count_guard::~count_guard()
```

AST · строки 63–65

```
64 Если (p_os)
64   Вызывает p_os->rdbuf(p_rdbuf)
```

<a id="sym-1667362"></a>

## boost::histogram::detail::make_count_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/counting_streambuf.hpp, строка 69 · function

```
count_guard<C,T> boost::histogram::detail::make_count_guard(std::basic_ostream<C,T> & os,std::streamsize & s)
```

AST · строки 69–71

```
70 Возвращает {os, s}
```

<a id="sym-1667363"></a>

## boost::histogram::detail::detect_base::val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 35 · prototype

```
T && boost::histogram::detail::detect_base::val()
```

Реализация для этой записи пока не установлена.

<a id="sym-1667364"></a>

## boost::histogram::detail::detect_base::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 37 · prototype

```
T & boost::histogram::detail::detect_base::ref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1667365"></a>

## boost::histogram::detail::detect_base::cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 39 · prototype

```
T const & boost::histogram::detail::detect_base::cref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1667366"></a>

## boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 69 · prototype

```
boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT(is_indexable,t[0])
```

[Одноимённые определения макроса](macros.md#macro-83)

<a id="sym-1667367"></a>

## boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT_BINARY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 115 · prototype

```
boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT_BINARY(is_explicitly_convertible,static_cast<U> (t))
```

[Одноимённые определения макроса](macros.md#macro-84)

Комментарий исходника

```
stronger form of std::is_convertible that works with explicit operator T and ctors
```

<a id="sym-1667368"></a>

## boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/detect.hpp, строка 117 · prototype

```
boost::histogram::detail::BOOST_HISTOGRAM_DETAIL_DETECT(is_complete,sizeof (T))
```

[Одноимённые определения макроса](macros.md#macro-83)

<a id="sym-1667369"></a>

## boost::histogram::detail::erf_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/erf_inv.hpp, строка 21 · function

```
double boost::histogram::detail::erf_inv(double x)
```

AST · строки 21–31

```
26 Объявляет — const double x0 = erf_inv<Iterate - 1>(x);
27 Объявляет — const double fx0 = x - std::erf(x0);
28 Объявляет — const double pi = std::acos(-1);
29 Объявляет — double fpx0 = -2.0 / std::sqrt(pi) * std::exp(-x0 * x0);
30 Возвращает x0 - fx0 / fpx0
```

<a id="sym-1667370"></a>

## boost::histogram::detail::erf_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/erf_inv.hpp, строка 34 · function

```
double boost::histogram::detail::erf_inv(double x)
```

AST · строки 34–42

```
38 Объявляет — const double a = std::log((1 - x) * (1 + x));
39 Объявляет — const double b = std::fma(0.5, a, 4.120666747961526);
40 Объявляет — const double c = 6.47272819164 * a;
41 Возвращает std::copysign(std::sqrt(-b + std::sqrt(std::fma(b, b, -c))), x)
```

<a id="sym-1667371"></a>

## boost::histogram::detail::storage_grower::storage_grower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 61 · function

```
boost::histogram::detail::storage_grower::storage_grower(const A & axes)
```

AST · строки 61–61

```
61 Инициализирует — : axes_(axes)
61 Пустое тело функции.
```

<a id="sym-1667372"></a>

## boost::histogram::detail::storage_grower::from_shifts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 63 · function

```
void boost::histogram::detail::storage_grower::from_shifts(const axis::index_type * shifts)
```

AST · строки 63–72

```
64 Объявляет — auto dit = data_;
65 Объявляет — std::size_t s = 1;
66 Вызывает for_each_axis(axes_, [&](const auto& a) { const auto n = axis::traits::extent(a); *dit++ = {0, n - std::abs(*shifts++), s}; s *= n; })
71 Записывает в new_size_ значение s
```

<a id="sym-1667373"></a>

## boost::histogram::detail::storage_grower::from_shifts::__anonc747d2c60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 66 · function

```
boost::histogram::detail::storage_grower::from_shifts::__anonc747d2c60202(const auto& a)
```

Лямбда AST · строки 66–70

```
66 Захват лямбды — [&]
67 Объявляет — const auto n = axis::traits::extent(a);
68 Записывает в *dit++ значение {0, n - std::abs(*shifts++), s}
69 Обновляет s операцией *= с n
```

<a id="sym-1667374"></a>

## boost::histogram::detail::storage_grower::from_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 75 · function

```
void boost::histogram::detail::storage_grower::from_extents(const axis::index_type * old_extents)
```

AST · строки 75–84

```
76 Объявляет — auto dit = data_;
77 Объявляет — std::size_t s = 1;
78 Вызывает for_each_axis(axes_, [&](const auto& a) { const auto n = axis::traits::extent(a); *dit++ = {0, *old_extents++, s}; s *= n; })
83 Записывает в new_size_ значение s
```

<a id="sym-1667375"></a>

## boost::histogram::detail::storage_grower::from_extents::__anonc747d2c60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 78 · function

```
boost::histogram::detail::storage_grower::from_extents::__anonc747d2c60302(const auto& a)
```

Лямбда AST · строки 78–82

```
78 Захват лямбды — [&]
79 Объявляет — const auto n = axis::traits::extent(a);
80 Записывает в *dit++ значение {0, *old_extents++, s}
81 Обновляет s операцией *= с n
```

<a id="sym-1667376"></a>

## boost::histogram::detail::storage_grower::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 87 · function

```
void boost::histogram::detail::storage_grower::apply(S & storage,const axis::index_type * shifts)
```

AST · строки 87–133

```
88 Объявляет — auto new_storage = make_default(storage);
89 Вызывает new_storage.reset(new_size_)
90 Объявляет — const auto dlast = data_ + axes_rank(axes_) - 1;
91 Перебор — for (auto&& x : storage)
92   Объявляет — auto ns = new_storage.begin();
93   Объявляет — auto sit = shifts;
94   Объявляет — auto dit = data_;
95   Вызывает for_each_axis(axes_, [&](const auto& a) { using opt = axis::traits::get_options<std::decay_t<decltype(a)>>; if (opt::test(axis::option::underflow)) { if (dit->idx == 0) { // axis has underflow and we are in the underflow bin: // keep storage pointer unchanged ++dit; ++sit; return; } } if (opt::test(axis::option::overflow)) { if (dit->idx == dit->old_extent - 1) { // axis has overflow and we are in the overflow bin: // move storage pointer to corresponding overflow bin position ns += (axis::traits::extent(a) - 1) * dit->new_stride; ++dit; ++sit; return; } } // we are in a normal bin: // move storage pointer to index position; apply positive shifts if any ns += (dit->idx + (*sit >= 0 ? *sit : 0)) * dit->new_stride; ++dit; ++sit; })
123   Записывает в *ns значение x
125   Записывает в dit значение data_
126   Операция — ++dit->idx
127   Цикл с условием — while (dit != dlast && dit->idx == dit->old_extent)
128     Записывает в dit->idx значение 0
129     Операция — ++(++dit)->idx
132 Записывает в storage значение std::move(new_storage)
```

<a id="sym-1667377"></a>

## boost::histogram::detail::storage_grower::apply::__anonc747d2c60402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 95 · function

```
boost::histogram::detail::storage_grower::apply::__anonc747d2c60402(const auto& a)
```

Лямбда AST · строки 95–121

```
95 Захват лямбды — [&]
96 Операция — using opt = axis::traits::get_options<std::decay_t<decltype(a)>>;
97 Если (opt::test(axis::option::underflow))
98   Если (dit->idx == 0)
101     Операция — ++dit
102     Операция — ++sit
103     Завершает вызов без значения
106 Если (opt::test(axis::option::overflow))
107   Если (dit->idx == dit->old_extent - 1)
110     Обновляет ns операцией += с (axis::traits::extent(a) - 1) * dit->new_stride
111     Операция — ++dit
112     Операция — ++sit
113     Завершает вызов без значения
118 Обновляет ns операцией += с (dit->idx + (*sit >= 0 ? *sit : 0)) * dit->new_stride
119 Операция — ++dit
120 Операция — ++sit
```

<a id="sym-1667378"></a>

## boost::histogram::detail::fill_storage_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 137 · function

```
auto boost::histogram::detail::fill_storage_element_impl(priority<2>,T && t,const Us &...args)
```

Передаёт управление t с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает t(args...)
```

<a id="sym-1667379"></a>

## boost::histogram::detail::fill_storage_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 143 · function

```
auto boost::histogram::detail::fill_storage_element_impl(priority<1>,T && t,const weight_type<U> & w)
```

AST · строки 143–146

```
145 Обновляет t операцией += с w
```

<a id="sym-1667380"></a>

## boost::histogram::detail::fill_storage_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 150 · function

```
auto boost::histogram::detail::fill_storage_element_impl(priority<0>,T && t,const weight_type<U> & w)
```

AST · строки 150–153

```
152 Обновляет t операцией += с w.value
```

<a id="sym-1667381"></a>

## boost::histogram::detail::fill_storage_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 156 · function

```
auto boost::histogram::detail::fill_storage_element_impl(priority<1>,T && t)
```

AST · строки 156–158

```
157 Операция — ++t
```

<a id="sym-1667382"></a>

## boost::histogram::detail::fill_storage_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 161 · function

```
void boost::histogram::detail::fill_storage_element(T && t,const Us &...args)
```

AST · строки 161–163

```
162 Вызывает fill_storage_element_impl(priority<2>{}, std::forward<T>(t), args...)
```

<a id="sym-1667383"></a>

## boost::histogram::detail::fill_storage_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 167 · function

```
void boost::histogram::detail::fill_storage_2(IW,IS,T && t,U && u)
```

AST · строки 167–173

```
168 Вызывает mp11::tuple_apply( [&](const auto&... args) { fill_storage_element(std::forward<T>(t), std::get<IW::value>(u), args...); }, std::get<IS::value>(u).value)
```

<a id="sym-1667384"></a>

## boost::histogram::detail::fill_storage_2::__anonc747d2c60502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 169 · function

```
boost::histogram::detail::fill_storage_2::__anonc747d2c60502(const auto&... args)
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — [&]
170 Вызывает fill_storage_element(std::forward<T>(t), std::get<IW::value>(u), args...)
```

<a id="sym-1667385"></a>

## boost::histogram::detail::fill_storage_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 177 · function

```
void boost::histogram::detail::fill_storage_2(mp11::mp_int<-1>,IS,T && t,const U & u)
```

AST · строки 177–181

```
178 Вызывает mp11::tuple_apply( [&](const auto&... args) { fill_storage_element(std::forward<T>(t), args...); }, std::get<IS::value>(u).value)
```

<a id="sym-1667386"></a>

## boost::histogram::detail::fill_storage_2::__anonc747d2c60602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 179 · function

```
boost::histogram::detail::fill_storage_2::__anonc747d2c60602(const auto&... args)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&]
179 Вызывает fill_storage_element(std::forward<T>(t), args...)
```

<a id="sym-1667387"></a>

## boost::histogram::detail::fill_storage_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 185 · function

```
void boost::histogram::detail::fill_storage_2(IW,mp11::mp_int<-1>,T && t,const U & u)
```

AST · строки 185–187

```
186 Вызывает fill_storage_element(std::forward<T>(t), std::get<IW::value>(u))
```

<a id="sym-1667388"></a>

## boost::histogram::detail::fill_storage_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 191 · function

```
void boost::histogram::detail::fill_storage_2(mp11::mp_int<-1>,mp11::mp_int<-1>,T && t,const U &)
```

AST · строки 191–193

```
192 Вызывает fill_storage_element(std::forward<T>(t))
```

<a id="sym-1667389"></a>

## boost::histogram::detail::fill_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 196 · function

```
auto boost::histogram::detail::fill_storage(IW,IS,Storage & s,const Index idx,const Args & a)
```

AST · строки 196–203

```
197 Если (is_valid(idx))
198   Вызывает assert(idx < s.size())
199   Вызывает fill_storage_2(IW{}, IS{}, s[idx], a)
200   Возвращает s.begin() + idx
202 Возвращает s.end()
```

<a id="sym-1667390"></a>

## boost::histogram::detail::linearize_args::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 208 · function

```
void boost::histogram::detail::linearize_args::impl(mp11::mp_int<N>,Index &,const std::size_t,A &,const Args &)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1667391"></a>

## boost::histogram::detail::linearize_args::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 211 · function

```
void boost::histogram::detail::linearize_args::impl(mp11::mp_int<I>,Index & o,const std::size_t s,A & ax,const Args & args)
```

AST · строки 211–215

```
213 Объявляет — const auto e = linearize(o, s, axis_get<I>(ax), std::get<(S + I)>(args));
214 Вызывает impl(mp11::mp_int<(I + 1)>{}, o, s * e, ax, args)
```

<a id="sym-1667392"></a>

## boost::histogram::detail::linearize_args::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 218 · function

```
void boost::histogram::detail::linearize_args::apply(Index & o,A & ax,const Args & args)
```

Передаёт управление impl с аргументами mp11::mp_int<0>{}, o, 1, ax, args. Сам вызов записан как отдельная инструкция.

AST · строки 218–220

```
219 Вызывает impl(mp11::mp_int<0>{}, o, 1, ax, args)
```

<a id="sym-1667393"></a>

## boost::histogram::detail::linearize_args::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 226 · function

```
void boost::histogram::detail::linearize_args::apply(Index & o,A & ax,const Args & args)
```

AST · строки 226–228

```
227 Вызывает linearize(o, 1, axis_get<0>(ax), std::get<S>(args))
```

<a id="sym-1667394"></a>

## boost::histogram::detail::fill_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 239 · function

```
auto boost::histogram::detail::fill_2(ArgTraits,mp11::mp_false,const std::size_t offset,Storage & st,const Axes & axes,const Args & args)
```

AST с фрагментами · строки 239–246

```
241 Объявляет — mp11::mp_if<has_non_inclusive_axis<Axes>, optional_index, std::size_t> idx{offset};
242 Вызывает linearize_args<ArgTraits::start::value, min<Axes>(ArgTraits::nargs::value)>::apply( idx, axes, args)
244 Возвращает fill_storage(typename ArgTraits::wpos{}, typename ArgTraits::spos{}, st, idx, args)
```

<a id="sym-1667395"></a>

## boost::histogram::detail::fill_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 250 · function

```
auto boost::histogram::detail::fill_2(ArgTraits,mp11::mp_true,const std::size_t,Storage & st,Axes & axes,const Args & args)
```

AST с фрагментами · строки 250–271

```
252 Объявляет — std::array<axis::index_type, ArgTraits::nargs::value> shifts;
254 Объявляет — mp11::mp_if<has_non_inclusive_axis<Axes>, optional_index, std::size_t> idx{0};
255 Объявляет — std::size_t stride = 1;
256 Объявляет — bool update_needed = false;
257 Вызывает mp11::mp_for_each<mp11::mp_iota_c<min<Axes>(ArgTraits::nargs::value)>>([&](auto i) { auto& ax = axis_get<i>(axes); const auto extent = linearize_growth(idx, shifts[i], stride, ax, std::get<(ArgTraits::start::value + i)>(args)); update_needed |= shifts[i] != 0; stride *= extent; })
264 Если (update_needed)
265   Объявляет — storage_grower<Axes> g(axes);
266   Вызывает g.from_shifts(shifts.data())
267   Вызывает g.apply(st, shifts.data())
269 Возвращает fill_storage(typename ArgTraits::wpos{}, typename ArgTraits::spos{}, st, idx, args)
```

<a id="sym-1667396"></a>

## boost::histogram::detail::fill_2::__anonc747d2c60702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 257 · function

```
boost::histogram::detail::fill_2::__anonc747d2c60702(auto i)
```

Лямбда AST · строки 257–263

```
257 Захват лямбды — [&]
258 Объявляет — auto& ax = axis_get<i>(axes);
259 Объявляет — const auto extent = linearize_growth(idx, shifts[i], stride, ax, std::get<(ArgTraits::start::value + i)>(args));
261 Обновляет update_needed операцией |= с shifts[i] != 0
262 Обновляет stride операцией *= с extent
```

<a id="sym-1667397"></a>

## boost::histogram::detail::pack_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 275 · function

```
decltype(auto) boost::histogram::detail::pack_args(IW,IS,const Args & args)
```

AST · строки 275–278

```
276 Возвращает std::make_tuple(tuple_slice<Start, Size>(args), std::get<IW::value>(args), std::get<IS::value>(args))
```

<a id="sym-1667398"></a>

## boost::histogram::detail::pack_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 281 · function

```
decltype(auto) boost::histogram::detail::pack_args(IW,mp11::mp_int<-1>,const Args & args)
```

AST · строки 281–283

```
282 Возвращает std::make_tuple(tuple_slice<Start, Size>(args), std::get<IW::value>(args))
```

<a id="sym-1667399"></a>

## boost::histogram::detail::pack_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 286 · function

```
decltype(auto) boost::histogram::detail::pack_args(mp11::mp_int<-1>,IS,const Args & args)
```

AST · строки 286–288

```
287 Возвращает std::make_tuple(tuple_slice<Start, Size>(args), std::get<IS::value>(args))
```

<a id="sym-1667400"></a>

## boost::histogram::detail::pack_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 291 · function

```
decltype(auto) boost::histogram::detail::pack_args(mp11::mp_int<-1>,mp11::mp_int<-1>,const Args & args)
```

Возвращает результат std::make_tuple с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–293

```
292 Возвращает std::make_tuple(args)
```

<a id="sym-1667401"></a>

## boost::histogram::detail::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 300 · function

```
S::iterator boost::histogram::detail::fill(std::true_type,ArgTraits,const std::size_t offset,S & storage,A & axes,const Args & args)
```

AST с фрагментами · строки 300–331

```
302 Операция — using growing = has_growing_axis<A>;
316 Если (axes_rank(axes) == ArgTraits::nargs::value)
317   Возвращает fill_2(ArgTraits{}, growing{}, offset, storage, axes, args)
318 Иначе
318   Если (axes_rank(axes) == 1 && axis::traits::rank(axis_get<0>(axes)) == ArgTraits::nargs::value)
320     Возвращает fill_2( argument_traits_holder< 1, 0, (ArgTraits::wpos::value >= 0 ? 1 : -1), (ArgTraits::spos::value >= 0 ? (ArgTraits::wpos::value >= 0 ? 2 : 1) : -1), typename ArgTraits::sargs>{}, growing{}, offset, storage, axes, pack_args<ArgTraits::start::value, ArgTraits::nargs::value>( typename ArgTraits::wpos{}, typename ArgTraits::spos{}, args))
328 Возвращает BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments != histogram rank")), storage.end()
```

<a id="sym-1667402"></a>

## boost::histogram::detail::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill.hpp, строка 339 · function

```
S::iterator boost::histogram::detail::fill(std::false_type,ArgTraits,const std::size_t,S & storage,A &,const Args &)
```

Возвращает результат storage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает storage.end()
```

<a id="sym-1667403"></a>

## boost::histogram::detail::to_ptr_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 45 · function

```
auto boost::histogram::detail::to_ptr_size(const T & x)
```

AST · строки 45–49

```
46 Возвращает static_if<std::is_scalar<T>>( [](const auto& x) { return std::make_pair(&x, static_cast<std::size_t>(0)); }, [](const auto& x) { return std::make_pair(dtl::data(x), dtl::size(x)); }, x)
```

<a id="sym-1667404"></a>

## boost::histogram::detail::to_ptr_size::__anon2b1cb1f30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 47 · function

```
boost::histogram::detail::to_ptr_size::__anon2b1cb1f30102(const auto& x)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает std::make_pair(&x, static_cast<std::size_t>(0))
```

<a id="sym-1667405"></a>

## boost::histogram::detail::to_ptr_size::__anon2b1cb1f30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 48 · function

```
boost::histogram::detail::to_ptr_size::__anon2b1cb1f30202(const auto& x)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает std::make_pair(dtl::data(x), dtl::size(x))
```

<a id="sym-1667406"></a>

## boost::histogram::detail::maybe_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 52 · function

```
decltype(auto) boost::histogram::detail::maybe_visit(F && f,V && v)
```

AST · строки 52–59

```
53 Возвращает static_if<is_variant<std::decay_t<V>>>( [](auto&& f, auto&& v) { return variant2::visit(std::forward<F>(f), std::forward<V>(v)); }, [](auto&& f, auto&& v) { return std::forward<F>(f)(std::forward<V>(v)); }, std::forward<F>(f), std::forward<V>(v))
```

<a id="sym-1667407"></a>

## boost::histogram::detail::maybe_visit::__anon2b1cb1f30302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 54 · function

```
boost::histogram::detail::maybe_visit::__anon2b1cb1f30302(auto&& f, auto&& v)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает variant2::visit(std::forward<F>(f), std::forward<V>(v))
```

<a id="sym-1667408"></a>

## boost::histogram::detail::maybe_visit::__anon2b1cb1f30402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 57 · function

```
boost::histogram::detail::maybe_visit::__anon2b1cb1f30402(auto&& f, auto&& v)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает std::forward<F>(f)(std::forward<V>(v))
```

<a id="sym-1667409"></a>

## boost::histogram::detail::index_visitor::index_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 73 · function

```
boost::histogram::detail::index_visitor::index_visitor(Axis & a,std::size_t & str,const std::size_t & sta,const std::size_t & si,const pointer it,axis::index_type * shift)
```

AST · строки 73–75

```
75 Инициализирует — : axis_(a), stride_(str), start_(sta), size_(si), begin_(it), shift_(shift)
75 Пустое тело функции.
```

<a id="sym-1667410"></a>

## boost::histogram::detail::index_visitor::call_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 78 · function

```
void boost::histogram::detail::index_visitor::call_2(std::true_type,pointer it,const T & x) const
```

AST · строки 78–87

```
80 Объявляет — axis::index_type shift;
81 Вызывает linearize_growth(*it, shift, stride_, axis_, try_cast<value_type, std::invalid_argument>(x))
83 Если (shift > 0)
84   Цикл с условием — while (it != begin_)
84     Обновляет *--it операцией += с static_cast<std::size_t>(shift) * stride_
85   Обновляет *shift_ операцией += с shift
```

<a id="sym-1667411"></a>

## boost::histogram::detail::index_visitor::call_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 90 · function

```
void boost::histogram::detail::index_visitor::call_2(std::false_type,pointer it,const T & x) const
```

AST · строки 90–93

```
92 Вызывает linearize(*it, stride_, axis_, try_cast<value_type, std::invalid_argument>(x))
```

<a id="sym-1667412"></a>

## boost::histogram::detail::index_visitor::call_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 96 · function

```
void boost::histogram::detail::index_visitor::call_1(std::false_type,const T & iterable) const
```

AST · строки 96–100

```
98 Объявляет — const auto* tp = dtl::data(iterable) + start_;
99 Цикл — for (auto it = begin_; it != begin_ + size_; ++it)
99   Вызывает call_2(IsGrowing{}, it, *tp++)
```

<a id="sym-1667413"></a>

## boost::histogram::detail::index_visitor::call_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 103 · function

```
void boost::histogram::detail::index_visitor::call_1(std::true_type,const T & value) const
```

AST · строки 103–119

```
110 Объявляет — const auto before = *begin_;
111 Вызывает call_2(IsGrowing{}, begin_, value)
112 Если (is_valid(*begin_))
114   Объявляет — const auto delta = static_cast<std::intptr_t>(*begin_) - static_cast<std::intptr_t>(before);
116   Цикл — for (auto it = begin_ + 1; it != begin_ + size_; ++it)
116     Обновляет *it операцией += с delta
117 Иначе
118   Вызывает std::fill(begin_, begin_ + size_, invalid_index)
```

<a id="sym-1667414"></a>

## boost::histogram::detail::index_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 122 · function

```
void boost::histogram::detail::index_visitor::operator ()(const T & iterable_or_value) const
```

AST · строки 122–126

```
123 Вызывает call_1(mp11::mp_bool<(std::is_convertible<T, value_type>::value || !is_iterable<T>::value)>{}, iterable_or_value)
```

<a id="sym-1667415"></a>

## boost::histogram::detail::fill_n_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 130 · function

```
void boost::histogram::detail::fill_n_indices(Index * indices,const std::size_t start,const std::size_t size,const std::size_t offset,S & storage,Axes & axes,const T * viter)
```

AST · строки 130–163

```
132 Объявляет — axis::index_type extents[buffer_size<Axes>::value];
133 Объявляет — axis::index_type shifts[buffer_size<Axes>::value];
134 Вызывает for_each_axis(axes, [eit = extents, sit = shifts](const auto& a) mutable { *sit++ = 0; *eit++ = axis::traits::extent(a); })
142 Операция — using IsGrowing = has_growing_axis<Axes>;
143 Вызывает std::fill(indices, indices + size, IsGrowing::value ? 0 : offset)
144 Вызывает for_each_axis(axes, [&, stride = static_cast<std::size_t>(1), pshift = shifts](auto& axis) mutable { using Axis = std::decay_t<decltype(axis)>; maybe_visit( index_visitor<Index, Axis, IsGrowing>{axis, stride, start, size, indices, pshift}, *viter++); stride *= static_cast<std::size_t>(axis::traits::extent(axis)); ++pshift; })
154 Объявляет — bool update_needed = false;
155 Вызывает for_each_axis(axes, [&update_needed, eit = extents](const auto& a) mutable { update_needed |= *eit++ != axis::traits::extent(a); })
158 Если (update_needed)
159   Объявляет — storage_grower<Axes> g(axes);
160   Вызывает g.from_extents(extents)
161   Вызывает g.apply(storage, shifts)
```

<a id="sym-1667416"></a>

## boost::histogram::detail::fill_n_indices::__anon2b1cb1f30502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 134 · function

```
boost::histogram::detail::fill_n_indices::__anon2b1cb1f30502(const auto& a)
```

Лямбда AST · строки 134–137

```
134 Захват лямбды — [eit = extents, sit = shifts]
135 Записывает в *sit++ значение 0
136 Записывает в *eit++ значение axis::traits::extent(a)
```

<a id="sym-1667417"></a>

## boost::histogram::detail::fill_n_indices::__anon2b1cb1f30602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 145 · function

```
boost::histogram::detail::fill_n_indices::__anon2b1cb1f30602(auto& axis)
```

Лямбда AST · строки 145–152

```
144 Захват лямбды — [&, stride = static_cast<std::size_t>(1), pshift = shifts]
146 Операция — using Axis = std::decay_t<decltype(axis)>;
147 Вызывает maybe_visit( index_visitor<Index, Axis, IsGrowing>{axis, stride, start, size, indices, pshift}, *viter++)
150 Обновляет stride операцией *= с static_cast<std::size_t>(axis::traits::extent(axis))
151 Операция — ++pshift
```

<a id="sym-1667418"></a>

## boost::histogram::detail::fill_n_indices::__anon2b1cb1f30702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 155 · function

```
boost::histogram::detail::fill_n_indices::__anon2b1cb1f30702(const auto& a)
```

Лямбда AST · строки 155–157

```
155 Захват лямбды — [&update_needed, eit = extents]
156 Обновляет update_needed операцией |= с *eit++ != axis::traits::extent(a)
```

<a id="sym-1667419"></a>

## boost::histogram::detail::fill_n_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 166 · function

```
void boost::histogram::detail::fill_n_storage(S & s,const Index idx,Ts &&...p)
```

AST · строки 166–173

```
167 Если (is_valid(idx))
168   Вызывает assert(idx < s.size())
169   Вызывает fill_storage_element(s[idx], *p.first...)
172 Операция — (void)std::initializer_list<int>{(p.second ? (++p.first, 0) : 0)...}
```

<a id="sym-1667420"></a>

## boost::histogram::detail::fill_n_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 176 · function

```
void boost::histogram::detail::fill_n_storage(S & s,const Index idx,weight_type<T> && w,Ts &&...ps)
```

AST · строки 176–184

```
177 Если (is_valid(idx))
178   Вызывает assert(idx < s.size())
179   Вызывает fill_storage_element(s[idx], weight(*w.value.first), *ps.first...)
181 Если (w.value.second)
181   Операция — ++w.value.first
183 Операция — (void)std::initializer_list<int>{(ps.second ? (++ps.first, 0) : 0)...}
```

<a id="sym-1667421"></a>

## boost::histogram::detail::fill_n_nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 188 · function

```
void boost::histogram::detail::fill_n_nd(const std::size_t offset,S & storage,A & axes,const std::size_t vsize,const T * values,Ts &&...ts)
```

AST · строки 188–229

```
190 Объявляет — constexpr std::size_t buffer_size = 1ul << 14;
191 Объявляет — Index indices[buffer_size];
221 Цикл — for (std::size_t start = 0; start < vsize; start += buffer_size)
222   Объявляет — const std::size_t n = (std::min)(buffer_size, vsize - start);
224   Вызывает fill_n_indices(indices, start, n, offset, storage, axes, values)
226   Перебор — for (auto&& idx : make_span(indices, n))
227     Вызывает fill_n_storage(storage, idx, std::forward<Ts>(ts)...)
```

<a id="sym-1667422"></a>

## boost::histogram::detail::fill_n_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 232 · function

```
void boost::histogram::detail::fill_n_1(const std::size_t offset,S & storage,std::tuple<As...> & axes,const std::size_t vsize,const T * values,Us &&...us)
```

AST · строки 232–237

```
234 Операция — using index_type = mp11::mp_if<has_non_inclusive_axis<std::tuple<As...>>, optional_index, std::size_t>;
236 Вызывает fill_n_nd<index_type>(offset, storage, axes, vsize, values, std::forward<Us>(us)...)
```

<a id="sym-1667423"></a>

## boost::histogram::detail::fill_n_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 240 · function

```
void boost::histogram::detail::fill_n_1(const std::size_t offset,S & storage,A & axes,const std::size_t vsize,const T * values,Us &&...us)
```

AST · строки 240–261

```
242 Объявляет — bool all_inclusive = true;
243 Вызывает for_each_axis(axes, [&](const auto& ax) { all_inclusive &= axis::traits::inclusive(ax); })
245 Если (axes_rank(axes) == 1)
247   Вызывает axis::visit( [&](auto& ax) { std::tuple<decltype(ax)> axes{ax}; fill_n_1(offset, storage, axes, vsize, values, std::forward<Us>(us)...); }, axes[0])
253 Иначе
254   Если (all_inclusive)
255     Вызывает fill_n_nd<std::size_t>(offset, storage, axes, vsize, values, std::forward<Us>(us)...)
257   Иначе
258     Вызывает fill_n_nd<optional_index>(offset, storage, axes, vsize, values, std::forward<Us>(us)...)
```

<a id="sym-1667424"></a>

## boost::histogram::detail::fill_n_1::__anon2b1cb1f30802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 244 · function

```
boost::histogram::detail::fill_n_1::__anon2b1cb1f30802(const auto& ax)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [&]
244 Обновляет all_inclusive операцией &= с axis::traits::inclusive(ax)
```

<a id="sym-1667425"></a>

## boost::histogram::detail::fill_n_1::__anon2b1cb1f30902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 248 · function

```
boost::histogram::detail::fill_n_1::__anon2b1cb1f30902(auto& ax)
```

Лямбда AST · строки 248–251

```
248 Захват лямбды — [&]
249 Объявляет — std::tuple<decltype(ax)> axes{ax};
250 Вызывает fill_n_1(offset, storage, axes, vsize, values, std::forward<Us>(us)...)
```

<a id="sym-1667426"></a>

## boost::histogram::detail::get_total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 264 · function

```
std::size_t boost::histogram::detail::get_total_size(const A & axes,const span<const T,N> & values)
```

AST · строки 264–296

```
268 Вызывает assert(axes_rank(axes) == values.size())
269 Объявляет — constexpr auto unset = static_cast<std::size_t>(-1);
270 Объявляет — std::size_t size = unset;
271 Вызывает for_each_axis(axes, [&size, vit = values.begin()](const auto& ax) mutable { using AV = axis::traits::value_type<std::decay_t<decltype(ax)>>; maybe_visit( [&size](const auto& v) { // v is either convertible to value or a sequence of values using V = std::remove_const_t<std::remove_reference_t<decltype(v)>>; static_if_c<(std::is_convertible<decltype(v), AV>::value || !is_iterable<V>::value)>( [](const auto&) {}, [&size](const auto& v) { const auto n = dtl::size(v); // must repeat this here for msvc :( constexpr auto unset = static_cast<std::size_t>(-1); if (size == unset) size = dtl::size(v); else if (size != n) BOOST_THROW_EXCEPTION( std::invalid_argument("spans must have compatible lengths")); }, v); }, *vit++); })
295 Возвращает size == unset ? 1 : size
```

<a id="sym-1667427"></a>

## boost::histogram::detail::get_total_size::__anon2b1cb1f30a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 271 · function

```
boost::histogram::detail::get_total_size::__anon2b1cb1f30a02(const auto& ax)
```

Лямбда AST · строки 271–293

```
271 Захват лямбды — [&size, vit = values.begin()]
272 Операция — using AV = axis::traits::value_type<std::decay_t<decltype(ax)>>;
273 Вызывает maybe_visit( [&size](const auto& v) { // v is either convertible to value or a sequence of values using V = std::remove_const_t<std::remove_reference_t<decltype(v)>>; static_if_c<(std::is_convertible<decltype(v), AV>::value || !is_iterable<V>::value)>( [](const auto&) {}, [&size](const auto& v) { const auto n = dtl::size(v); // must repeat this here for msvc :( constexpr auto unset = static_cast<std::size_t>(-1); if (size == unset) size = dtl::size(v); else if (size != n) BOOST_THROW_EXCEPTION( std::invalid_argument("spans must have compatible lengths")); }, v); }, *vit++)
```

<a id="sym-1667428"></a>

## boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 274 · function

```
boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02(const auto& v)
```

Лямбда AST · строки 274–291

```
274 Захват лямбды — [&size]
276 Операция — using V = std::remove_const_t<std::remove_reference_t<decltype(v)>>;
277 Вызывает static_if_c<(std::is_convertible<decltype(v), AV>::value || !is_iterable<V>::value)>( [](const auto&) {}, [&size](const auto& v) { const auto n = dtl::size(v); // must repeat this here for msvc :( constexpr auto unset = static_cast<std::size_t>(-1); if (size == unset) size = dtl::size(v); else if (size != n) BOOST_THROW_EXCEPTION( std::invalid_argument("spans must have compatible lengths")); }, v)
```

<a id="sym-1667429"></a>

## boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02::__anon2b1cb1f30c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 279 · function

```
boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02::__anon2b1cb1f30c02(const auto&)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Пустое тело функции.
```

<a id="sym-1667430"></a>

## boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02::__anon2b1cb1f30d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 280 · function

```
boost::histogram::detail::get_total_size::__anon2b1cb1f30a02::__anon2b1cb1f30b02::__anon2b1cb1f30d02(const auto& v)
```

Лямбда AST · строки 280–289

```
280 Захват лямбды — [&size]
281 Объявляет — const auto n = dtl::size(v);
283 Объявляет — constexpr auto unset = static_cast<std::size_t>(-1);
284 Если (size == unset)
285   Записывает в size значение dtl::size(v)
286 Иначе
286   Если (size != n)
287     Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("spans must have compatible lengths"))
```

<a id="sym-1667431"></a>

## boost::histogram::detail::fill_n_check_extra_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 298 · function

```
void boost::histogram::detail::fill_n_check_extra_args(std::size_t)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1667432"></a>

## boost::histogram::detail::fill_n_check_extra_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 301 · function

```
void boost::histogram::detail::fill_n_check_extra_args(std::size_t size,T && x,Ts &&...ts)
```

AST · строки 301–306

```
303 Если (x.second != 0 && x.second != size)
304   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("spans must have compatible lengths"))
305 Вызывает fill_n_check_extra_args(size, std::forward<Ts>(ts)...)
```

<a id="sym-1667433"></a>

## boost::histogram::detail::fill_n_check_extra_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 309 · function

```
void boost::histogram::detail::fill_n_check_extra_args(std::size_t size,weight_type<T> && w,Ts &&...ts)
```

AST · строки 309–311

```
310 Вызывает fill_n_check_extra_args(size, w.value, std::forward<Ts>(ts)...)
```

<a id="sym-1667434"></a>

## boost::histogram::detail::fill_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 314 · function

```
void boost::histogram::detail::fill_n(std::true_type,const std::size_t offset,S & storage,A & axes,const span<const T,N> values,Us &&...us)
```

AST · строки 314–339

```
320 Вызывает static_if<is_convertible_to_any_value_type<A, T>>( [&](const auto& values, auto&&... us) { // T matches one of the axis value types, must be 1D special case if (axes_rank(axes) != 1) BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments must match histogram rank")); fill_n_check_extra_args(values.size(), std::forward<Us>(us)...); fill_n_1(offset, storage, axes, values.size(), &values, std::forward<Us>(us)...); }, [&](const auto& values, auto&&... us) { // generic ND case if (axes_rank(axes) != values.size()) BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments must match histogram rank")); const auto vsize = get_total_size(axes, values); fill_n_check_extra_args(vsize, std::forward<Us>(us)...); fill_n_1(offset, storage, axes, vsize, values.data(), std::forward<Us>(us)...); }, values, std::forward<Us>(us)...)
```

<a id="sym-1667435"></a>

## boost::histogram::detail::fill_n::__anon2b1cb1f30e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 321 · function

```
boost::histogram::detail::fill_n::__anon2b1cb1f30e02(const auto& values, auto&&... us)
```

Лямбда AST · строки 321–328

```
321 Захват лямбды — [&]
323 Если (axes_rank(axes) != 1)
324   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments must match histogram rank"))
326 Вызывает fill_n_check_extra_args(values.size(), std::forward<Us>(us)...)
327 Вызывает fill_n_1(offset, storage, axes, values.size(), &values, std::forward<Us>(us)...)
```

<a id="sym-1667436"></a>

## boost::histogram::detail::fill_n::__anon2b1cb1f30f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 329 · function

```
boost::histogram::detail::fill_n::__anon2b1cb1f30f02(const auto& values, auto&&... us)
```

Лямбда AST · строки 329–337

```
329 Захват лямбды — [&]
331 Если (axes_rank(axes) != values.size())
332   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments must match histogram rank"))
334 Объявляет — const auto vsize = get_total_size(axes, values);
335 Вызывает fill_n_check_extra_args(vsize, std::forward<Us>(us)...)
336 Вызывает fill_n_1(offset, storage, axes, vsize, values.data(), std::forward<Us>(us)...)
```

<a id="sym-1667437"></a>

## boost::histogram::detail::fill_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/fill_n.hpp, строка 343 · function

```
void boost::histogram::detail::fill_n(std::false_type,Ts...)
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-1667438"></a>

## boost::histogram::detail::index_translator::index_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 37 · function

```
boost::histogram::detail::index_translator::index_translator(cref d,cref s)
```

AST · строки 37–37

```
37 Инициализирует — : dst{d}, src{s}
37 Вызывает init(dst, src)
```

<a id="sym-1667439"></a>

## boost::histogram::detail::index_translator::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 40 · function

```
void boost::histogram::detail::index_translator::init(const T & a,const T & b)
```

AST · строки 40–50

```
41 Вызывает std::transform(a.begin(), a.end(), b.begin(), pass_through, [](const auto& a, const auto& b) { return axis::visit( [&](const auto& a) { using U = std::decay_t<decltype(a)>; return relaxed_equal{}(a, axis::get<U>(b)); }, a); })
```

<a id="sym-1667440"></a>

## boost::histogram::detail::index_translator::init::__anon3d7764800102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 42 · function

```
boost::histogram::detail::index_translator::init::__anon3d7764800102(const auto& a, const auto& b)
```

Лямбда AST · строки 42–49

```
42 Захват лямбды — []
43 Возвращает axis::visit( [&](const auto& a) { using U = std::decay_t<decltype(a)>; return relaxed_equal{}(a, axis::get<U>(b)); }, a)
```

<a id="sym-1667441"></a>

## boost::histogram::detail::index_translator::init::__anon3d7764800102::__anon3d7764800202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 44 · function

```
boost::histogram::detail::index_translator::init::__anon3d7764800102::__anon3d7764800202(const auto& a)
```

Лямбда AST · строки 44–47

```
44 Захват лямбды — [&]
45 Операция — using U = std::decay_t<decltype(a)>;
46 Возвращает relaxed_equal{}(a, axis::get<U>(b))
```

<a id="sym-1667442"></a>

## boost::histogram::detail::index_translator::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 53 · function

```
void boost::histogram::detail::index_translator::init(const std::tuple<Ts...> & a,const std::tuple<Ts...> & b)
```

AST · строки 53–58

```
54 Операция — using Seq = mp11::mp_iota_c<sizeof...(Ts)>;
55 Вызывает mp11::mp_for_each<Seq>([&](auto I) { pass_through[I] = relaxed_equal{}(std::get<I>(a), std::get<I>(b)); })
```

<a id="sym-1667443"></a>

## boost::histogram::detail::index_translator::init::__anon3d7764800302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 55 · function

```
boost::histogram::detail::index_translator::init::__anon3d7764800302(auto I)
```

Лямбда AST · строки 55–57

```
55 Захват лямбды — [&]
56 Записывает в pass_through[I] значение relaxed_equal{}(std::get<I>(a), std::get<I>(b))
```

<a id="sym-1667444"></a>

## boost::histogram::detail::index_translator::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 61 · function

```
index_type boost::histogram::detail::index_translator::translate(const T & dst,const T & src,index_type i)
```

AST · строки 61–64

```
62 Вызывает assert(axis::traits::is_continuous<T>::value == false)
63 Возвращает dst.index(src.value(i))
```

<a id="sym-1667445"></a>

## boost::histogram::detail::index_translator::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 67 · function

```
void boost::histogram::detail::index_translator::impl(const std::tuple<Ts...> & a,const std::tuple<Ts...> & b,It i,index_type * j) const
```

AST · строки 67–76

```
69 Операция — using Seq = mp11::mp_iota_c<sizeof...(Ts)>;
70 Вызывает mp11::mp_for_each<Seq>([&](auto I) { if (pass_through[I]) *(j + I) = *(i + I); else *(j + I) = this->translate(std::get<I>(a), std::get<I>(b), *(i + I)); })
```

<a id="sym-1667446"></a>

## boost::histogram::detail::index_translator::impl::__anon3d7764800402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 70 · function

```
boost::histogram::detail::index_translator::impl::__anon3d7764800402(auto I)
```

Лямбда AST · строки 70–75

```
70 Захват лямбды — [&]
71 Если (pass_through[I])
72   Записывает в *(j + I) значение *(i + I)
73 Иначе
74   Записывает в *(j + I) значение this->translate(std::get<I>(a), std::get<I>(b), *(i + I))
```

<a id="sym-1667447"></a>

## boost::histogram::detail::index_translator::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 79 · function

```
void boost::histogram::detail::index_translator::impl(const T & a,const T & b,It i,index_type * j) const
```

AST · строки 79–94

```
80 Объявляет — const bool* p = pass_through;
81 Цикл — for (unsigned k = 0; k < a.size(); ++k, ++i, ++j, ++p)
82   Если (*p)
83     Записывает в *j значение *i
84   Иначе
85     Объявляет — const auto& bk = b[k];
86     Вызывает axis::visit( [&](const auto& ak) { using U = std::decay_t<decltype(ak)>; *j = this->translate(ak, axis::get<U>(bk), *i); }, a[k])
```

<a id="sym-1667448"></a>

## boost::histogram::detail::index_translator::impl::__anon3d7764800502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 87 · function

```
boost::histogram::detail::index_translator::impl::__anon3d7764800502(const auto& ak)
```

Лямбда AST · строки 87–90

```
87 Захват лямбды — [&]
88 Операция — using U = std::decay_t<decltype(ak)>;
89 Записывает в *j значение this->translate(ak, axis::get<U>(bk), *i)
```

<a id="sym-1667449"></a>

## boost::histogram::detail::index_translator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 97 · function

```
auto boost::histogram::detail::index_translator::operator ()(const Indices & seq) const
```

AST · строки 97–101

```
98 Объявляет — auto mi = multi_index_type::create(seq.size());
99 Вызывает impl(dst, src, seq.begin(), mi.begin())
100 Возвращает mi
```

<a id="sym-1667450"></a>

## boost::histogram::detail::make_index_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/index_translator.hpp, строка 105 · function

```
auto boost::histogram::detail::make_index_translator(const Axes & dst,const Axes & src)
```

AST · строки 105–107

```
106 Возвращает index_translator<Axes>{dst, src}
```

<a id="sym-1667451"></a>

## boost::histogram::detail::operator_arrow_dispatch_t::pointer::pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 30 · function

```
boost::histogram::detail::operator_arrow_dispatch_t::pointer::pointer(Reference const & x)
```

AST · строки 30–30

```
30 Инициализирует — : m_ref(x)
30 Пустое тело функции.
```

<a id="sym-1667452"></a>

## boost::histogram::detail::operator_arrow_dispatch_t::pointer::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 31 · function

```
Reference * boost::histogram::detail::operator_arrow_dispatch_t::pointer::operator ->()
```

Возвращает результат std::addressof с аргументами m_ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает std::addressof(m_ref)
```

<a id="sym-1667453"></a>

## boost::histogram::detail::operator_arrow_dispatch_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 36 · function

```
result_type boost::histogram::detail::operator_arrow_dispatch_t::apply(Reference const & x)
```

Возвращает результат pointer с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает pointer(x)
```

<a id="sym-1667454"></a>

## boost::histogram::detail::operator_arrow_dispatch_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 43 · function

```
result_type boost::histogram::detail::operator_arrow_dispatch_t::apply(T & x)
```

Возвращает результат std::addressof с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает std::addressof(x)
```

<a id="sym-1667455"></a>

## boost::histogram::detail::iterator_adaptor::iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 79 · prototype

```
boost::histogram::detail::iterator_adaptor::iterator_adaptor()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667456"></a>

## boost::histogram::detail::iterator_adaptor::iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 81 · function

```
boost::histogram::detail::iterator_adaptor::iterator_adaptor(base_type const & iter)
```

AST · строки 81–81

```
81 Инициализирует — : iter_(iter)
81 Пустое тело функции.
```

<a id="sym-1667457"></a>

## boost::histogram::detail::iterator_adaptor::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 84 · function

```
decltype(auto) boost::histogram::detail::iterator_adaptor::operator *() const
```

AST · строки 84–84

```
84 Возвращает *iter_
```

<a id="sym-1667458"></a>

## boost::histogram::detail::iterator_adaptor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 87 · function

```
Derived & boost::histogram::detail::iterator_adaptor::operator +=(difference_type n)
```

Границы Ctags · строки 87–90

```
88 Обновляет iter_ операцией += с n
89 Возвращает this->derived()
```

<a id="sym-1667459"></a>

## boost::histogram::detail::iterator_adaptor::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 94 · function

```
difference_type boost::histogram::detail::iterator_adaptor::operator -(const iterator_adaptor<Ts...> & x) const
```

AST · строки 94–96

```
95 Возвращает iter_ - x.iter_
```

<a id="sym-1667460"></a>

## boost::histogram::detail::iterator_adaptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 100 · function

```
bool boost::histogram::detail::iterator_adaptor::operator ==(const iterator_adaptor<Ts...> & x) const
```

Результат определяет оператор == для левого операнда iter_ и правого операнда x.iter_.

AST · строки 100–102

```
101 Возвращает iter_ == x.iter_
```

<a id="sym-1667461"></a>

## boost::histogram::detail::iterator_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 104 · function

```
reference boost::histogram::detail::iterator_adaptor::operator [](difference_type n) const
```

AST · строки 104–104

```
104 Возвращает *(this->derived() + n)
```

<a id="sym-1667462"></a>

## boost::histogram::detail::iterator_adaptor::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 105 · function

```
pointer boost::histogram::detail::iterator_adaptor::operator ->() const
```

AST с фрагментами · строки 105–107

```
106 Возвращает operator_arrow_dispatch::apply(this->derived().operator*())
```

<a id="sym-1667463"></a>

## boost::histogram::detail::iterator_adaptor::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 109 · function

```
Derived & boost::histogram::detail::iterator_adaptor::operator -=(difference_type n)
```

Границы Ctags с фрагментами · строки 109–109

```
109 Возвращает this->derived().operator+=(-n)
```

<a id="sym-1667464"></a>

## boost::histogram::detail::iterator_adaptor::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 110 · function

```
Derived & boost::histogram::detail::iterator_adaptor::operator ++()
```

Границы Ctags с фрагментами · строки 110–110

```
110 Возвращает this->derived().operator+=(1)
```

<a id="sym-1667465"></a>

## boost::histogram::detail::iterator_adaptor::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 111 · function

```
Derived & boost::histogram::detail::iterator_adaptor::operator --()
```

Границы Ctags с фрагментами · строки 111–111

```
111 Возвращает this->derived().operator+=(-1)
```

<a id="sym-1667466"></a>

## boost::histogram::detail::iterator_adaptor::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 113 · function

```
Derived boost::histogram::detail::iterator_adaptor::operator ++(int)
```

AST с фрагментами · строки 113–117

```
114 Объявляет — Derived tmp(this->derived());
115 Фрагмент с неоднозначным синтаксисом — operator++()
115 Операция — ;
116 Возвращает tmp
```

<a id="sym-1667467"></a>

## boost::histogram::detail::iterator_adaptor::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 119 · function

```
Derived boost::histogram::detail::iterator_adaptor::operator --(int)
```

AST с фрагментами · строки 119–123

```
120 Объявляет — Derived tmp(this->derived());
121 Фрагмент с неоднозначным синтаксисом — operator--()
121 Операция — ;
122 Возвращает tmp
```

<a id="sym-1667468"></a>

## boost::histogram::detail::iterator_adaptor::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 125 · function

```
Derived boost::histogram::detail::iterator_adaptor::operator +(difference_type n) const
```

AST · строки 125–125

```
125 Возвращает Derived(this->derived()) += n
```

<a id="sym-1667469"></a>

## boost::histogram::detail::iterator_adaptor::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 126 · function

```
Derived boost::histogram::detail::iterator_adaptor::operator -(difference_type n) const
```

AST · строки 126–126

```
126 Возвращает Derived(this->derived()) -= n
```

<a id="sym-1667470"></a>

## boost::histogram::detail::iterator_adaptor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 129 · function

```
bool boost::histogram::detail::iterator_adaptor::operator !=(const iterator_adaptor<Ts...> & x) const
```

AST с фрагментами · строки 129–131

```
130 Возвращает !this->derived().operator==(x)
```

<a id="sym-1667471"></a>

## boost::histogram::detail::iterator_adaptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 134 · function

```
bool boost::histogram::detail::iterator_adaptor::operator <(const iterator_adaptor<Ts...> & x) const
```

Результат определяет оператор < для левого операнда iter_ и правого операнда x.iter_.

AST · строки 134–136

```
135 Возвращает iter_ < x.iter_
```

<a id="sym-1667472"></a>

## boost::histogram::detail::iterator_adaptor::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 139 · function

```
bool boost::histogram::detail::iterator_adaptor::operator >=(const iterator_adaptor<Ts...> & x) const
```

Результат определяет оператор >= для левого операнда iter_ и правого операнда x.iter_.

AST · строки 139–141

```
140 Возвращает iter_ >= x.iter_
```

<a id="sym-1667473"></a>

## boost::histogram::detail::iterator_adaptor::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 144 · function

```
bool boost::histogram::detail::iterator_adaptor::operator >(const iterator_adaptor<Ts...> & x) const
```

Результат определяет оператор > для левого операнда iter_ и правого операнда x.iter_.

AST · строки 144–146

```
145 Возвращает iter_ > x.iter_
```

<a id="sym-1667474"></a>

## boost::histogram::detail::iterator_adaptor::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 149 · function

```
bool boost::histogram::detail::iterator_adaptor::operator <=(const iterator_adaptor<Ts...> & x) const
```

Результат определяет оператор <= для левого операнда iter_ и правого операнда x.iter_.

AST · строки 149–151

```
150 Возвращает iter_ <= x.iter_
```

<a id="sym-1667475"></a>

## boost::histogram::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 153 · function

```
Derived boost::histogram::detail::operator +(difference_type n,const Derived & x)
```

AST · строки 153–153

```
153 Возвращает x + n
```

<a id="sym-1667476"></a>

## boost::histogram::detail::iterator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 155 · function

```
Base const & boost::histogram::detail::iterator_adaptor::base() const
```

Границы Ctags · строки 155–155

```
155 Возвращает iter_
```

<a id="sym-1667477"></a>

## boost::histogram::detail::iterator_adaptor::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 162 · function

```
Derived & boost::histogram::detail::iterator_adaptor::derived()
```

Границы Ctags · строки 162–162

```
162 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1667478"></a>

## boost::histogram::detail::iterator_adaptor::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/iterator_adaptor.hpp, строка 163 · function

```
const Derived & boost::histogram::detail::iterator_adaptor::derived() const
```

Границы Ctags · строки 163–163

```
163 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1667479"></a>

## boost::histogram::detail::safe_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 32 · function

```
bool boost::histogram::detail::safe_increment(T & t)
```

AST · строки 32–38

```
33 Если (t < (std::numeric_limits<T>::max)())
34   Операция — ++t
35   Возвращает true
37 Возвращает false
```

<a id="sym-1667480"></a>

## boost::histogram::detail::safe_radd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 41 · function

```
bool boost::histogram::detail::safe_radd(T & t,const U & u)
```

AST · строки 41–49

```
42 Операция — static_assert(is_unsigned_integral<T>::value, "T must be unsigned integral type");
43 Операция — static_assert(is_unsigned_integral<U>::value, "T must be unsigned integral type");
44 Если (static_cast<T>((std::numeric_limits<T>::max)() - t) >= u)
45   Обновляет t операцией += с static_cast<T>(u)
46   Возвращает true
48 Возвращает false
```

<a id="sym-1667481"></a>

## boost::histogram::detail::large_int::large_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 57 · function

```
boost::histogram::detail::large_int::large_int(const Allocator & a={})
```

AST · строки 57–57

```
57 Инициализирует — : data(1, 0, a)
57 Пустое тело функции.
```

<a id="sym-1667482"></a>

## boost::histogram::detail::large_int::large_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 58 · function

```
boost::histogram::detail::large_int::large_int(std::uint64_t v,const Allocator & a={})
```

AST · строки 58–58

```
58 Инициализирует — : data(1, v, a)
58 Пустое тело функции.
```

<a id="sym-1667483"></a>

## boost::histogram::detail::large_int::large_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 60 · prototype

```
boost::histogram::detail::large_int::large_int(const large_int &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667484"></a>

## boost::histogram::detail::large_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 61 · prototype

```
large_int & boost::histogram::detail::large_int::operator =(const large_int &)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667485"></a>

## boost::histogram::detail::large_int::large_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 62 · prototype

```
boost::histogram::detail::large_int::large_int(large_int &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667486"></a>

## boost::histogram::detail::large_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 63 · prototype

```
large_int & boost::histogram::detail::large_int::operator =(large_int &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667487"></a>

## boost::histogram::detail::large_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 65 · function

```
large_int & boost::histogram::detail::large_int::operator =(std::uint64_t o)
```

Границы Ctags с фрагментами · строки 65–68

```
66 Обновляет data операцией = decltype(data) с (1, o)
67 Возвращает *this
```

<a id="sym-1667488"></a>

## boost::histogram::detail::large_int::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 70 · function

```
large_int & boost::histogram::detail::large_int::operator ++()
```

Границы Ctags · строки 70–82

```
71 Вызывает assert(data.size() > 0u)
72 Объявляет — std::size_t i = 0;
73 Цикл с условием — while (!safe_increment(data[i]))
74   Записывает в data[i] значение 0
75   Операция — ++i
76   Если (i == data.size())
77     Вызывает data.push_back(1)
78     Выходит из ближайшего цикла или switch — break;
81 Возвращает *this
```

<a id="sym-1667489"></a>

## boost::histogram::detail::large_int::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 84 · function

```
large_int & boost::histogram::detail::large_int::operator +=(const large_int & o)
```

Границы Ctags · строки 84–114

```
85 Если (this == &o)
86   Объявляет — auto tmp{o};
87   Возвращает operator+=(tmp)
89 Объявляет — bool carry = false;
90 Объявляет — std::size_t i = 0;
91 Перебор — for (std::uint64_t oi : o.data)
92   Объявляет — auto& di = maybe_extend(i);
93   Если (carry)
94     Если (safe_increment(oi))
95       Записывает в carry значение false
96     Иначе
97       Операция — ++i
98       Переходит к следующей итерации — continue;
101   Если (!safe_radd(di, oi))
102     Вызывает add_remainder(di, oi)
103     Записывает в carry значение true
105   Операция — ++i
107 Цикл с условием — while (carry)
108   Объявляет — auto& di = maybe_extend(i);
109   Если (safe_increment(di))
109     Выходит из ближайшего цикла или switch — break;
110   Записывает в di значение 0
111   Операция — ++i
113 Возвращает *this
```

<a id="sym-1667490"></a>

## boost::histogram::detail::large_int::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 116 · function

```
large_int & boost::histogram::detail::large_int::operator +=(std::uint64_t o)
```

Границы Ctags · строки 116–129

```
117 Вызывает assert(data.size() > 0u)
118 Если (safe_radd(data[0], o))
118   Возвращает *this
119 Вызывает add_remainder(data[0], o)
121 Объявляет — std::size_t i = 1;
122 Цикл с условием — while (true)
123   Объявляет — auto& di = maybe_extend(i);
124   Если (safe_increment(di))
124     Выходит из ближайшего цикла или switch — break;
125   Записывает в di значение 0
126   Операция — ++i
128 Возвращает *this
```

<a id="sym-1667491"></a>

## boost::histogram::detail::large_int::operator double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 131 · function

```
boost::histogram::detail::large_int::operator double() const
```

Границы Ctags · строки 131–138

```
132 Вызывает assert(data.size() > 0u)
133 Объявляет — double result = static_cast<double>(data[0]);
134 Объявляет — std::size_t i = 0;
135 Цикл с условием — while (++i < data.size())
136   Обновляет result операцией += с static_cast<double>(data[i]) * std::pow(2.0, i * 64)
137 Возвращает result
```

<a id="sym-1667492"></a>

## boost::histogram::detail::large_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 140 · function

```
bool boost::histogram::detail::large_int::operator <(const large_int & o) const
```

AST · строки 140–155

```
141 Вызывает assert(data.size() > 0u)
142 Вызывает assert(o.data.size() > 0u)
144 Вызывает assert(data.size() == 1 || data.back() > 0u)
145 Вызывает assert(o.data.size() == 1 || o.data.back() > 0u)
146 Если (data.size() < o.data.size())
146   Возвращает true
147 Если (data.size() > o.data.size())
147   Возвращает false
148 Объявляет — auto s = data.size();
149 Цикл с условием — while (s > 0u)
150   Операция — --s
151   Если (data[s] < o.data[s])
151     Возвращает true
152   Если (data[s] > o.data[s])
152     Возвращает false
154 Возвращает false
```

<a id="sym-1667493"></a>

## boost::histogram::detail::large_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 157 · function

```
bool boost::histogram::detail::large_int::operator ==(const large_int & o) const
```

AST · строки 157–165

```
158 Вызывает assert(data.size() > 0u)
159 Вызывает assert(o.data.size() > 0u)
161 Вызывает assert(data.size() == 1 || data.back() > 0u)
162 Вызывает assert(o.data.size() == 1 || o.data.back() > 0u)
163 Если (data.size() != o.data.size())
163   Возвращает false
164 Возвращает std::equal(data.begin(), data.end(), o.data.begin())
```

<a id="sym-1667494"></a>

## boost::histogram::detail::large_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 168 · function

```
std::enable_if_t<std::is_integral<U>::value,bool> boost::histogram::detail::large_int::operator <(const U & o) const
```

AST · строки 168–172

```
170 Вызывает assert(data.size() > 0u)
171 Возвращает data.size() == 1 && safe_less()(data[0], o)
```

<a id="sym-1667495"></a>

## boost::histogram::detail::large_int::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 175 · function

```
std::enable_if_t<std::is_integral<U>::value,bool> boost::histogram::detail::large_int::operator >(const U & o) const
```

AST · строки 175–180

```
177 Вызывает assert(data.size() > 0u)
178 Вызывает assert(data.size() == 1 || data.back() > 0u)
179 Возвращает data.size() > 1 || safe_less()(o, data[0])
```

<a id="sym-1667496"></a>

## boost::histogram::detail::large_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 183 · function

```
std::enable_if_t<std::is_integral<U>::value,bool> boost::histogram::detail::large_int::operator ==(const U & o) const
```

AST · строки 183–187

```
185 Вызывает assert(data.size() > 0u)
186 Возвращает data.size() == 1 && safe_equal()(data[0], o)
```

<a id="sym-1667497"></a>

## boost::histogram::detail::large_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 190 · function

```
std::enable_if_t<std::is_floating_point<U>::value,bool> boost::histogram::detail::large_int::operator <(const U & o) const
```

AST с фрагментами · строки 190–193

```
192 Возвращает operator double() < o
```

<a id="sym-1667498"></a>

## boost::histogram::detail::large_int::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 196 · function

```
std::enable_if_t<std::is_floating_point<U>::value,bool> boost::histogram::detail::large_int::operator >(const U & o) const
```

AST с фрагментами · строки 196–199

```
198 Возвращает operator double() > o
```

<a id="sym-1667499"></a>

## boost::histogram::detail::large_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 202 · function

```
std::enable_if_t<std::is_floating_point<U>::value,bool> boost::histogram::detail::large_int::operator ==(const U & o) const
```

AST с фрагментами · строки 202–205

```
204 Возвращает operator double() == o
```

<a id="sym-1667500"></a>

## boost::histogram::detail::large_int::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 210 · function

```
std::enable_if_t<(!std::is_arithmetic<U>::value && std::is_convertible<U,double>::value),bool> boost::histogram::detail::large_int::operator <(const U & o) const
```

AST с фрагментами · строки 210–212

```
211 Возвращает operator double() < o
```

<a id="sym-1667501"></a>

## boost::histogram::detail::large_int::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 217 · function

```
std::enable_if_t<(!std::is_arithmetic<U>::value && std::is_convertible<U,double>::value),bool> boost::histogram::detail::large_int::operator >(const U & o) const
```

AST с фрагментами · строки 217–219

```
218 Возвращает operator double() > o
```

<a id="sym-1667502"></a>

## boost::histogram::detail::large_int::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 224 · function

```
std::enable_if_t<(!std::is_arithmetic<U>::value && std::is_convertible<U,double>::value),bool> boost::histogram::detail::large_int::operator ==(const U & o) const
```

AST с фрагментами · строки 224–226

```
225 Возвращает operator double() == o
```

<a id="sym-1667503"></a>

## boost::histogram::detail::large_int::maybe_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 228 · function

```
std::uint64_t & boost::histogram::detail::large_int::maybe_extend(std::size_t i)
```

Границы Ctags · строки 228–231

```
229 Цикл с условием — while (i >= data.size())
229   Вызывает data.push_back(0)
230 Возвращает data[i]
```

<a id="sym-1667504"></a>

## boost::histogram::detail::large_int::add_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 233 · function

```
void boost::histogram::detail::large_int::add_remainder(std::uint64_t & d,const std::uint64_t o)
```

AST · строки 233–241

```
234 Вызывает assert(d > 0u)
238 Объявляет — auto tmp = (std::numeric_limits<std::uint64_t>::max)();
239 Обновляет tmp операцией -= с o
240 Операция — --d -= tmp
```

<a id="sym-1667505"></a>

## boost::histogram::detail::large_int::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/large_int.hpp, строка 244 · function

```
void boost::histogram::detail::large_int::serialize(Archive & ar,unsigned)
```

AST · строки 244–246

```
245 Операция — ar& make_nvp("data", data)
```

<a id="sym-1667506"></a>

## boost::histogram::detail::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 17 · function

```
T boost::histogram::detail::lowest()
```

AST · строки 17–19

```
18 Возвращает std::numeric_limits<T>::lowest()
```

<a id="sym-1667507"></a>

## boost::histogram::detail::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 22 · function

```
double boost::histogram::detail::lowest()
```

AST · строки 22–24

```
23 Возвращает -std::numeric_limits<double>::infinity()
```

<a id="sym-1667508"></a>

## boost::histogram::detail::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 27 · function

```
float boost::histogram::detail::lowest()
```

AST · строки 27–29

```
28 Возвращает -std::numeric_limits<float>::infinity()
```

<a id="sym-1667509"></a>

## boost::histogram::detail::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 32 · function

```
T boost::histogram::detail::highest()
```

AST · строки 32–34

```
33 Возвращает (std::numeric_limits<T>::max)()
```

<a id="sym-1667510"></a>

## boost::histogram::detail::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 37 · function

```
double boost::histogram::detail::highest()
```

AST · строки 37–39

```
38 Возвращает std::numeric_limits<double>::infinity()
```

<a id="sym-1667511"></a>

## boost::histogram::detail::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/limits.hpp, строка 42 · function

```
float boost::histogram::detail::highest()
```

AST · строки 42–44

```
43 Возвращает std::numeric_limits<float>::infinity()
```

<a id="sym-1667512"></a>

## boost::histogram::detail::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 25 · function

```
std::size_t boost::histogram::detail::linearize(Opts,std::size_t & out,const std::size_t stride,const axis::index_type size,const axis::index_type idx)
```

AST · строки 25–34

```
27 Объявляет — constexpr bool u = Opts::test(axis::option::underflow);
28 Объявляет — constexpr bool o = Opts::test(axis::option::overflow);
29 Вызывает assert(idx >= (u ? -1 : 0))
30 Вызывает assert(idx < (o ? size + 1 : size))
31 Вызывает assert(idx >= 0 || static_cast<std::size_t>(-idx * stride) <= out)
32 Обновляет out операцией += с idx * stride
33 Возвращает size + u + o
```

<a id="sym-1667513"></a>

## boost::histogram::detail::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 39 · function

```
std::size_t boost::histogram::detail::linearize(Opts,optional_index & out,const std::size_t stride,const axis::index_type size,const axis::index_type idx)
```

AST · строки 39–51

```
41 Объявляет — constexpr bool u = Opts::test(axis::option::underflow);
42 Объявляет — constexpr bool o = Opts::test(axis::option::overflow);
43 Вызывает assert(idx >= -1)
44 Вызывает assert(idx < size + 1)
45 Объявляет — const bool is_valid = (u || idx >= 0) && (o || idx < size);
46 Если (is_valid)
47   Обновляет out операцией += с idx * stride
48 Иначе
49   Записывает в out значение invalid_index
50 Возвращает size + u + o
```

<a id="sym-1667514"></a>

## boost::histogram::detail::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 54 · function

```
std::size_t boost::histogram::detail::linearize(Index & out,const std::size_t stride,const Axis & ax,const Value & v)
```

AST · строки 54–60

```
57 Объявляет — constexpr auto opts = axis::traits::get_options<Axis>{} & (axis::option::underflow | axis::option::overflow);
59 Возвращает linearize(opts, out, stride, ax.size(), axis::traits::index(ax, v))
```

<a id="sym-1667515"></a>

## boost::histogram::detail::linearize_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 69 · function

```
std::size_t boost::histogram::detail::linearize_growth(Index & out,axis::index_type & shift,const std::size_t stride,Axis & a,const Value & v)
```

AST · строки 69–85

```
71 Объявляет — axis::index_type idx;
72 Записывает в std::tie(idx, shift) значение axis::traits::update(a, v)
73 Объявляет — constexpr bool u = axis::traits::get_options<Axis>::test(axis::option::underflow);
74 Если (u)
74   Операция — ++idx
75 Если (std::is_same<Index, std::size_t>::value)
76   Вызывает assert(idx < axis::traits::extent(a))
77   Обновляет out операцией += с idx * stride
78 Иначе
79   Если (0 <= idx && idx < axis::traits::extent(a))
80     Обновляет out операцией += с idx * stride
81   Иначе
82     Записывает в out значение invalid_index
84 Возвращает axis::traits::extent(a)
```

<a id="sym-1667516"></a>

## boost::histogram::detail::linearize_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 89 · function

```
std::size_t boost::histogram::detail::linearize_index(optional_index & out,const std::size_t stride,const A & ax,const axis::index_type idx)
```

AST · строки 89–101

```
91 Объявляет — const auto opt = axis::traits::get_options<A>();
92 Объявляет — const axis::index_type begin = opt & axis::option::underflow ? -1 : 0;
93 Объявляет — const axis::index_type end = opt & axis::option::overflow ? ax.size() + 1 : ax.size();
94 Объявляет — const axis::index_type extent = end - begin;
96 Если (begin <= idx && idx < end)
97   Обновляет out операцией += с (idx - begin) * stride
98 Иначе
99   Записывает в out значение invalid_index
100 Возвращает extent
```

<a id="sym-1667517"></a>

## boost::histogram::detail::linearize_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 104 · function

```
optional_index boost::histogram::detail::linearize_indices(const A & axes,const multi_index<N> & indices)
```

AST · строки 104–114

```
105 Вызывает assert(axes_rank(axes) == detail::size(indices))
107 Объявляет — optional_index idx{0};
108 Объявляет — auto stride = static_cast<std::size_t>(1);
109 Объявляет — using std::begin;
110 Объявляет — auto i = begin(indices);
111 Вызывает for_each_axis(axes, [&](const auto& a) { stride *= linearize_index(idx, stride, a, *i++); })
113 Возвращает idx
```

<a id="sym-1667518"></a>

## boost::histogram::detail::linearize_indices::__anon529998c20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 112 · function

```
boost::histogram::detail::linearize_indices::__anon529998c20102(const auto& a)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&]
112 Обновляет stride операцией *= с linearize_index(idx, stride, a, *i++)
```

<a id="sym-1667519"></a>

## boost::histogram::detail::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 117 · function

```
std::size_t boost::histogram::detail::linearize(Index & o,const std::size_t s,const axis::variant<Ts...> & a,const Value & v)
```

AST · строки 117–120

```
119 Возвращает axis::visit([&o, &s, &v](const auto& a) { return linearize(o, s, a, v); }, a)
```

<a id="sym-1667520"></a>

## boost::histogram::detail::linearize::__anon529998c20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 119 · function

```
boost::histogram::detail::linearize::__anon529998c20202(const auto& a)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [&o, &s, &v]
119 Возвращает linearize(o, s, a, v)
```

<a id="sym-1667521"></a>

## boost::histogram::detail::linearize_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 123 · function

```
std::size_t boost::histogram::detail::linearize_growth(Index & o,axis::index_type & sh,const std::size_t st,axis::variant<Ts...> & a,const Value & v)
```

AST · строки 123–126

```
125 Возвращает axis::visit([&](auto& a) { return linearize_growth(o, sh, st, a, v); }, a)
```

<a id="sym-1667522"></a>

## boost::histogram::detail::linearize_growth::__anon529998c20302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/linearize.hpp, строка 125 · function

```
boost::histogram::detail::linearize_growth::__anon529998c20302(auto& a)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [&]
125 Возвращает linearize_growth(o, sh, st, a, v)
```

<a id="sym-1667523"></a>

## boost::histogram::detail::make_default_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/make_default.hpp, строка 20 · function

```
T boost::histogram::detail::make_default_impl(const T &,float)
```

AST · строки 20–22

```
21 Возвращает T{}
```

<a id="sym-1667524"></a>

## boost::histogram::detail::make_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/make_default.hpp, строка 25 · function

```
T boost::histogram::detail::make_default(const T & t)
```

Возвращает результат make_default_impl с аргументами t, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает make_default_impl(t, 0)
```

<a id="sym-1667525"></a>

## boost::histogram::detail::null_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 20 · function

```
bool boost::histogram::detail::null_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1667526"></a>

## boost::histogram::detail::null_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 21 · function

```
void boost::histogram::detail::null_mutex::lock()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1667527"></a>

## boost::histogram::detail::null_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 22 · function

```
void boost::histogram::detail::null_mutex::unlock()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1667528"></a>

## boost::histogram::detail::mutex_base::mutex_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 30 · prototype

```
boost::histogram::detail::mutex_base::mutex_base()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667529"></a>

## boost::histogram::detail::mutex_base::mutex_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 32 · function

```
boost::histogram::detail::mutex_base::mutex_base(const mutex_base &)
```

AST · строки 32–32

```
32 Инициализирует — : empty_value<DetailMutex>()
32 Пустое тело функции.
```

<a id="sym-1667530"></a>

## boost::histogram::detail::mutex_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/mutex_base.hpp, строка 34 · function

```
mutex_base & boost::histogram::detail::mutex_base::operator =(const mutex_base &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 34–34

```
34 Возвращает *this
```

<a id="sym-1667531"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 19 · function

```
decltype(c.data ()) boost::histogram::detail::data(C & c)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–21

```
20 Возвращает c.data()
```

<a id="sym-1667532"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 24 · function

```
decltype(c.data ()) boost::histogram::detail::data(const C & c)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает c.data()
```

<a id="sym-1667533"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 29 · function

```
T * boost::histogram::detail::data(T (& array)[N])
```

AST · строки 29–31

```
30 Возвращает array
```

<a id="sym-1667534"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 34 · function

```
const E * boost::histogram::detail::data(std::initializer_list<E> il)
```

Возвращает результат il.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает il.begin()
```

<a id="sym-1667535"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 39 · function

```
const E * boost::histogram::detail::data(const std::valarray<E> & v)
```

Возвращает результат std::begin с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–41

```
40 Возвращает std::begin(v)
```

<a id="sym-1667536"></a>

## boost::histogram::detail::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 44 · function

```
E * boost::histogram::detail::data(std::valarray<E> & v)
```

Возвращает результат std::begin с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает std::begin(v)
```

<a id="sym-1667537"></a>

## boost::histogram::detail::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 49 · function

```
decltype(c.size ()) boost::histogram::detail::size(const C & c)
```

Возвращает результат c.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает c.size()
```

<a id="sym-1667538"></a>

## boost::histogram::detail::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/nonmember_container_access.hpp, строка 54 · function

```
std::size_t boost::histogram::detail::size(const T (&)[N])
```

AST · строки 54–56

```
55 Возвращает N
```

<a id="sym-1667539"></a>

## boost::histogram::detail::normal_cdf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/normal.hpp, строка 17 · function

```
double boost::histogram::detail::normal_cdf(double x)
```

AST · строки 17–19

```
18 Возвращает std::fma(0.5, std::erf(x / std::sqrt(2)), 0.5)
```

<a id="sym-1667540"></a>

## boost::histogram::detail::normal_ppf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/normal.hpp, строка 21 · function

```
double boost::histogram::detail::normal_ppf(double p)
```

AST · строки 21–23

```
22 Возвращает std::sqrt(2) * erf_inv(2 * (p - 0.5))
```

<a id="sym-1667541"></a>

## boost::histogram::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 36 · function

```
bool boost::histogram::detail::operator <(const U & a,const T & b)
```

Результат определяет оператор > для левого операнда b и правого операнда a.

AST · строки 36–36

```
36 Возвращает b > a
```

<a id="sym-1667542"></a>

## boost::histogram::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 37 · function

```
bool boost::histogram::detail::operator >(const U & a,const T & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 37–37

```
37 Возвращает b < a
```

<a id="sym-1667543"></a>

## boost::histogram::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 38 · function

```
bool boost::histogram::detail::operator ==(const U & a,const T & b)
```

Результат определяет оператор == для левого операнда b и правого операнда a.

AST · строки 38–38

```
38 Возвращает b == a
```

<a id="sym-1667544"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 39 · function

```
bool boost::histogram::detail::operator <=(const U & a,const T & b)
```

Результат определяет оператор >= для левого операнда b и правого операнда a.

AST · строки 39–39

```
39 Возвращает b >= a
```

<a id="sym-1667545"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 40 · function

```
bool boost::histogram::detail::operator >=(const U & a,const T & b)
```

Результат определяет оператор <= для левого операнда b и правого операнда a.

AST · строки 40–40

```
40 Возвращает b <= a
```

<a id="sym-1667546"></a>

## boost::histogram::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 41 · function

```
bool boost::histogram::detail::operator !=(const U & a,const T & b)
```

Результат определяет оператор != для левого операнда b и правого операнда a.

AST · строки 41–41

```
41 Возвращает b != a
```

<a id="sym-1667547"></a>

## boost::histogram::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 47 · function

```
if_not_same<T,U> boost::histogram::detail::operator <(const U & a,const T & b)
```

Результат определяет оператор > для левого операнда b и правого операнда a.

AST · строки 47–49

```
48 Возвращает b > a
```

<a id="sym-1667548"></a>

## boost::histogram::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 51 · function

```
if_not_same<T,U> boost::histogram::detail::operator >(const U & a,const T & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 51–53

```
52 Возвращает b < a
```

<a id="sym-1667549"></a>

## boost::histogram::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 55 · function

```
std::enable_if_t<(!has_method_eq<U,T>::value),bool> boost::histogram::detail::operator ==(const U & a,const T & b)
```

Границы Ctags с фрагментами · строки 55–58

```
57 Возвращает b.operator==(a)
```

<a id="sym-1667550"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 60 · function

```
if_not_same<T,U> boost::histogram::detail::operator <=(const U & a,const T & b)
```

Результат определяет оператор >= для левого операнда b и правого операнда a.

AST · строки 60–62

```
61 Возвращает b >= a
```

<a id="sym-1667551"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 64 · function

```
if_not_same<T,U> boost::histogram::detail::operator >=(const U & a,const T & b)
```

Результат определяет оператор <= для левого операнда b и правого операнда a.

AST · строки 64–66

```
65 Возвращает b <= a
```

<a id="sym-1667552"></a>

## boost::histogram::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 68 · function

```
if_not_same<T,U> boost::histogram::detail::operator !=(const U & a,const T & b)
```

Результат определяет оператор != для левого операнда b и правого операнда a.

AST · строки 68–70

```
69 Возвращает b != a
```

<a id="sym-1667553"></a>

## boost::histogram::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 75 · function

```
bool boost::histogram::detail::operator >(const T & a,const T & b)
```

AST с фрагментами · строки 75–75

```
75 Возвращает b.operator<(a)
```

<a id="sym-1667554"></a>

## boost::histogram::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 80 · function

```
bool boost::histogram::detail::operator !=(const T & a,const U & b)
```

AST с фрагментами · строки 80–80

```
80 Возвращает !a.operator==(b)
```

<a id="sym-1667555"></a>

## boost::histogram::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 86 · function

```
if_not_same<T,U> boost::histogram::detail::operator !=(const T & a,const U & b)
```

AST · строки 86–88

```
87 Возвращает !(a == b)
```

<a id="sym-1667556"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 93 · function

```
bool boost::histogram::detail::operator <=(const T & a,const U & b)
```

AST · строки 93–93

```
93 Возвращает !(a > b)
```

<a id="sym-1667557"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 94 · function

```
bool boost::histogram::detail::operator >=(const T & a,const U & b)
```

AST · строки 94–94

```
94 Возвращает !(a < b)
```

<a id="sym-1667558"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 100 · function

```
if_not_same<T,U> boost::histogram::detail::operator <=(const T & a,const U & b)
```

AST · строки 100–102

```
101 Возвращает !(a > b)
```

<a id="sym-1667559"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 104 · function

```
if_not_same<T,U> boost::histogram::detail::operator >=(const T & a,const U & b)
```

AST · строки 104–106

```
105 Возвращает !(a < b)
```

<a id="sym-1667560"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 116 · function

```
bool boost::histogram::detail::operator <=(const T & a,const U & b)
```

AST · строки 116–116

```
116 Возвращает a < b || a == b
```

<a id="sym-1667561"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 117 · function

```
bool boost::histogram::detail::operator >=(const T & a,const U & b)
```

AST · строки 117–117

```
117 Возвращает a > b || a == b
```

<a id="sym-1667562"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 123 · function

```
if_not_same<T,U> boost::histogram::detail::operator <=(const T & a,const U & b)
```

AST · строки 123–125

```
124 Возвращает a < b || a == b
```

<a id="sym-1667563"></a>

## boost::histogram::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/operators.hpp, строка 127 · function

```
if_not_same<T,U> boost::histogram::detail::operator >=(const T & a,const U & b)
```

AST · строки 127–129

```
128 Возвращает a > b || a == b
```

<a id="sym-1667564"></a>

## boost::histogram::detail::optional_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 23 · function

```
optional_index & boost::histogram::detail::optional_index::operator =(std::size_t x)
```

Границы Ctags · строки 23–26

```
24 Записывает в value значение x
25 Возвращает *this
```

<a id="sym-1667565"></a>

## boost::histogram::detail::optional_index::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 28 · function

```
optional_index & boost::histogram::detail::optional_index::operator +=(std::intptr_t x)
```

Границы Ctags · строки 28–32

```
29 Вызывает assert(x >= 0 || static_cast<std::size_t>(-x) <= value)
30 Если (value != invalid_index)
30   Обновляет value операцией += с x
31 Возвращает *this
```

<a id="sym-1667566"></a>

## boost::histogram::detail::optional_index::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 34 · function

```
optional_index & boost::histogram::detail::optional_index::operator +=(const optional_index & x)
```

Границы Ctags · строки 34–38

```
35 Если (value != invalid_index)
35   Возвращает operator+=(x.value)
36 Записывает в value значение invalid_index
37 Возвращает *this
```

<a id="sym-1667567"></a>

## boost::histogram::detail::optional_index::operator std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 40 · function

```
boost::histogram::detail::optional_index::operator std::size_t() const
```

Границы Ctags · строки 40–40

```
40 Возвращает value
```

<a id="sym-1667568"></a>

## boost::histogram::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 42 · function

```
bool boost::histogram::detail::operator <=(std::size_t x,optional_index idx)
```

Результат определяет оператор <= для левого операнда x и правого операнда idx.value.

AST · строки 42–44

```
43 Возвращает x <= idx.value
```

<a id="sym-1667569"></a>

## boost::histogram::detail::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 47 · function

```
bool boost::histogram::detail::is_valid(const std::size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1667570"></a>

## boost::histogram::detail::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/optional_index.hpp, строка 49 · function

```
bool boost::histogram::detail::is_valid(const optional_index x)
```

Результат определяет оператор != для левого операнда x.value и правого операнда invalid_index.

AST · строки 49–49

```
49 Возвращает x.value != invalid_index
```

<a id="sym-1667571"></a>

## boost::histogram::detail::normalize_reduce_commands

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/reduce_command.hpp, строка 45 · function

```
void boost::histogram::detail::normalize_reduce_commands(span<reduce_command> out,span<const reduce_command> in)
```

AST · строки 45–76

```
47 Объявляет — unsigned iaxis = 0;
48 Перебор — for (const auto& o_in : in)
49   Вызывает assert(o_in.merge > 0)
50   Если (o_in.iaxis != reduce_command::unset && o_in.iaxis >= out.size())
51     Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("invalid axis index"))
52   Объявляет — auto& o_out = out.begin()[o_in.iaxis == reduce_command::unset ? iaxis : o_in.iaxis];
53   Если (o_out.merge == 0)
54     Записывает в o_out значение o_in
55   Иначе
57     Если (!((o_in.range == reduce_command::range_t::none) ^ (o_out.range == reduce_command::range_t::none)) || (o_out.merge > 1 && o_in.merge > 1))
60       Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument( "multiple conflicting reduce commands for axis " + std::to_string(o_in.iaxis == reduce_command::unset ? iaxis : o_in.iaxis)))
63     Если (o_in.range != reduce_command::range_t::none)
64       Записывает в o_out.range значение o_in.range
65       Записывает в o_out.begin значение o_in.begin
66       Записывает в o_out.end значение o_in.end
67     Иначе
68       Записывает в o_out.merge значение o_in.merge
71   Операция — ++iaxis
74 Записывает в iaxis значение 0
75 Перебор — for (auto& o : out)
75   Записывает в o.iaxis значение iaxis++
```

<a id="sym-1667572"></a>

## boost::histogram::detail::relaxed_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_equal.hpp, строка 19 · function

```
auto boost::histogram::detail::relaxed_equal::impl(const T & t,const U & u,priority<1>) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 19–22

```
21 Возвращает t == u
```

<a id="sym-1667573"></a>

## boost::histogram::detail::relaxed_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_equal.hpp, строка 26 · function

```
bool boost::histogram::detail::relaxed_equal::impl(const T &,const U &,priority<0>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–28

```
27 Возвращает false
```

<a id="sym-1667574"></a>

## boost::histogram::detail::relaxed_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_equal.hpp, строка 32 · function

```
bool boost::histogram::detail::relaxed_equal::impl(const T &,const T &,priority<0>) const
```

AST · строки 32–34

```
33 Возвращает std::is_empty<T>::value
```

<a id="sym-1667575"></a>

## boost::histogram::detail::relaxed_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_equal.hpp, строка 37 · function

```
bool boost::histogram::detail::relaxed_equal::operator ()(const T & t,const U & u) const
```

Возвращает результат impl с аргументами t, u, priority<1>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает impl(t, u, priority<1>{})
```

<a id="sym-1667576"></a>

## boost::histogram::detail::relaxed_tuple_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_tuple_size.hpp, строка 20 · function

```
dynamic_size boost::histogram::detail::relaxed_tuple_size(const T &)
```

AST · строки 20–22

```
21 Возвращает {}
```

<a id="sym-1667577"></a>

## boost::histogram::detail::relaxed_tuple_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/relaxed_tuple_size.hpp, строка 25 · function

```
std::integral_constant<std::size_t,sizeof...(Ts)> boost::histogram::detail::relaxed_tuple_size(const std::tuple<Ts...> &)
```

AST · строки 25–28

```
27 Возвращает {}
```

<a id="sym-1667578"></a>

## boost::histogram::detail::make_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 19 · function

```
auto boost::histogram::detail::make_unsigned(const T & t)
```

AST · строки 19–22

```
20 Операция — static_assert(std::is_integral<T>::value, "");
21 Возвращает static_cast<std::make_unsigned_t<T>>(t)
```

<a id="sym-1667579"></a>

## boost::histogram::detail::safe_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 32 · function

```
bool boost::histogram::detail::safe_equal::operator ()(const T & t,const U & u) const
```

Возвращает результат impl с аргументами number_category<T>{}, number_category<U>{}, t, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает impl(number_category<T>{}, number_category<U>{}, t, u)
```

<a id="sym-1667580"></a>

## boost::histogram::detail::safe_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 37 · function

```
bool boost::histogram::detail::safe_equal::impl(C1,C2,const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 37–39

```
38 Возвращает t == u
```

<a id="sym-1667581"></a>

## boost::histogram::detail::safe_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 42 · function

```
bool boost::histogram::detail::safe_equal::impl(type<int>,type<unsigned>,const T & t,const U & u) const
```

AST · строки 42–44

```
43 Возвращает t >= 0 && make_unsigned(t) == u
```

<a id="sym-1667582"></a>

## boost::histogram::detail::safe_equal::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 47 · function

```
bool boost::histogram::detail::safe_equal::impl(type<unsigned>,type<int>,const T & t,const U & u) const
```

Возвращает результат impl с аргументами type<int>{}, type<unsigned>{}, u, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает impl(type<int>{}, type<unsigned>{}, u, t)
```

<a id="sym-1667583"></a>

## boost::histogram::detail::safe_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 55 · function

```
bool boost::histogram::detail::safe_less::operator ()(const T & t,const U & u) const
```

Возвращает результат impl с аргументами number_category<T>{}, number_category<U>{}, t, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает impl(number_category<T>{}, number_category<U>{}, t, u)
```

<a id="sym-1667584"></a>

## boost::histogram::detail::safe_less::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 60 · function

```
bool boost::histogram::detail::safe_less::impl(C1,C2,const T & t,const U & u) const
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 60–62

```
61 Возвращает t < u
```

<a id="sym-1667585"></a>

## boost::histogram::detail::safe_less::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 65 · function

```
bool boost::histogram::detail::safe_less::impl(type<int>,type<unsigned>,const T & t,const U & u) const
```

AST · строки 65–67

```
66 Возвращает t < 0 || make_unsigned(t) < u
```

<a id="sym-1667586"></a>

## boost::histogram::detail::safe_less::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 70 · function

```
bool boost::histogram::detail::safe_less::impl(type<unsigned>,type<int>,const T & t,const U & u) const
```

AST · строки 70–72

```
71 Возвращает 0 < u && t < make_unsigned(u)
```

<a id="sym-1667587"></a>

## boost::histogram::detail::safe_greater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/safe_comparison.hpp, строка 78 · function

```
bool boost::histogram::detail::safe_greater::operator ()(const T & t,const U & u) const
```

AST · строки 78–80

```
79 Возвращает safe_less()(u, t)
```

<a id="sym-1667588"></a>

## boost::histogram::detail::square

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/square.hpp, строка 15 · function

```
T boost::histogram::detail::square(T t)
```

AST · строки 15–17

```
16 Возвращает t * t
```

<a id="sym-1667589"></a>

## boost::histogram::detail::static_if_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/static_if.hpp, строка 18 · function

```
decltype(auto) boost::histogram::detail::static_if_impl(std::true_type,T && t,F &&,Args &&...args)
```

AST · строки 18–22

```
21 Возвращает std::forward<T>(t)(std::forward<Args>(args)...)
```

<a id="sym-1667590"></a>

## boost::histogram::detail::static_if_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/static_if.hpp, строка 25 · function

```
decltype(auto) boost::histogram::detail::static_if_impl(std::false_type,T &&,F && f,Args &&...args)
```

AST · строки 25–29

```
28 Возвращает std::forward<F>(f)(std::forward<Args>(args)...)
```

<a id="sym-1667591"></a>

## boost::histogram::detail::static_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/static_if.hpp, строка 32 · function

```
decltype(auto) boost::histogram::detail::static_if_c(Ts &&...ts)
```

AST · строки 32–35

```
34 Возвращает static_if_impl(std::integral_constant<bool, B>{}, std::forward<Ts>(ts)...)
```

<a id="sym-1667592"></a>

## boost::histogram::detail::static_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/static_if.hpp, строка 38 · function

```
decltype(auto) boost::histogram::detail::static_if(Ts &&...ts)
```

AST · строки 38–41

```
40 Возвращает static_if_impl(Bool{}, std::forward<Ts>(ts)...)
```

<a id="sym-1667593"></a>

## boost::histogram::detail::sub_array::swap_element_is_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 22 · function

```
bool boost::histogram::detail::sub_array::swap_element_is_noexcept()
```

AST · строки 22–25

```
23 Объявляет — using std::swap;
24 Возвращает noexcept(swap(std::declval<T&>(), std::declval<T&>()))
```

<a id="sym-1667594"></a>

## boost::histogram::detail::sub_array::sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 37 · prototype

```
boost::histogram::detail::sub_array::sub_array()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667595"></a>

## boost::histogram::detail::sub_array::sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 39 · function

```
boost::histogram::detail::sub_array::sub_array(std::size_t s)
```

AST · строки 39–39

```
39 Инициализирует — : size_(s)
39 Вызывает assert(size_ <= N)
```

<a id="sym-1667596"></a>

## boost::histogram::detail::sub_array::sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 41 · function

```
boost::histogram::detail::sub_array::sub_array(std::size_t s,const T & value)
```

AST · строки 41–45

```
43 Инициализирует — : sub_array(s)
44 Вызывает fill(value)
```

<a id="sym-1667597"></a>

## boost::histogram::detail::sub_array::sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 47 · function

```
boost::histogram::detail::sub_array::sub_array(std::initializer_list<T> il)
```

AST · строки 47–51

```
49 Инициализирует — : sub_array(il.size())
50 Вызывает std::copy(il.begin(), il.end(), data_)
```

<a id="sym-1667598"></a>

## boost::histogram::detail::sub_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 53 · function

```
reference boost::histogram::detail::sub_array::at(size_type pos)
```

AST · строки 53–56

```
54 Если (pos >= size())
54   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range{"pos is out of range"})
55 Возвращает data_[pos]
```

<a id="sym-1667599"></a>

## boost::histogram::detail::sub_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 58 · function

```
const_reference boost::histogram::detail::sub_array::at(size_type pos) const
```

AST · строки 58–61

```
59 Если (pos >= size())
59   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range{"pos is out of range"})
60 Возвращает data_[pos]
```

<a id="sym-1667600"></a>

## boost::histogram::detail::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 63 · function

```
reference boost::histogram::detail::sub_array::operator [](size_type pos)
```

Возвращает результат индексирования data_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 63–63

```
63 Возвращает data_[pos]
```

<a id="sym-1667601"></a>

## boost::histogram::detail::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 64 · function

```
const_reference boost::histogram::detail::sub_array::operator [](size_type pos) const
```

Возвращает результат индексирования data_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 64–64

```
64 Возвращает data_[pos]
```

<a id="sym-1667602"></a>

## boost::histogram::detail::sub_array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 66 · function

```
reference boost::histogram::detail::sub_array::front()
```

Возвращает результат индексирования data_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 66–66

```
66 Возвращает data_[0]
```

<a id="sym-1667603"></a>

## boost::histogram::detail::sub_array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 67 · function

```
const_reference boost::histogram::detail::sub_array::front() const
```

Возвращает результат индексирования data_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа data_.

AST · строки 67–67

```
67 Возвращает data_[0]
```

<a id="sym-1667604"></a>

## boost::histogram::detail::sub_array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 69 · function

```
reference boost::histogram::detail::sub_array::back()
```

AST · строки 69–69

```
69 Возвращает data_[size_ - 1]
```

<a id="sym-1667605"></a>

## boost::histogram::detail::sub_array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 70 · function

```
const_reference boost::histogram::detail::sub_array::back() const
```

AST · строки 70–70

```
70 Возвращает data_[size_ - 1]
```

<a id="sym-1667606"></a>

## boost::histogram::detail::sub_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 72 · function

```
pointer boost::histogram::detail::sub_array::data()
```

AST · строки 72–72

```
72 Возвращает static_cast<pointer>(data_)
```

<a id="sym-1667607"></a>

## boost::histogram::detail::sub_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 73 · function

```
const_pointer boost::histogram::detail::sub_array::data() const
```

AST · строки 73–73

```
73 Возвращает static_cast<const_pointer>(data_)
```

<a id="sym-1667608"></a>

## boost::histogram::detail::sub_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 75 · function

```
iterator boost::histogram::detail::sub_array::begin()
```

AST · строки 75–75

```
75 Возвращает data_
```

<a id="sym-1667609"></a>

## boost::histogram::detail::sub_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 76 · function

```
const_iterator boost::histogram::detail::sub_array::begin() const
```

AST · строки 76–76

```
76 Возвращает data_
```

<a id="sym-1667610"></a>

## boost::histogram::detail::sub_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 78 · function

```
iterator boost::histogram::detail::sub_array::end()
```

AST · строки 78–78

```
78 Возвращает begin() + size_
```

<a id="sym-1667611"></a>

## boost::histogram::detail::sub_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 79 · function

```
const_iterator boost::histogram::detail::sub_array::end() const
```

AST · строки 79–79

```
79 Возвращает begin() + size_
```

<a id="sym-1667612"></a>

## boost::histogram::detail::sub_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 81 · function

```
const_iterator boost::histogram::detail::sub_array::cbegin() const
```

AST · строки 81–81

```
81 Возвращает data_
```

<a id="sym-1667613"></a>

## boost::histogram::detail::sub_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 82 · function

```
const_iterator boost::histogram::detail::sub_array::cend() const
```

AST · строки 82–82

```
82 Возвращает cbegin() + size_
```

<a id="sym-1667614"></a>

## boost::histogram::detail::sub_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 84 · function

```
size_type boost::histogram::detail::sub_array::max_size() const
```

AST · строки 84–84

```
84 Возвращает N
```

<a id="sym-1667615"></a>

## boost::histogram::detail::sub_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 85 · function

```
size_type boost::histogram::detail::sub_array::size() const
```

AST · строки 85–85

```
85 Возвращает size_
```

<a id="sym-1667616"></a>

## boost::histogram::detail::sub_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 86 · function

```
bool boost::histogram::detail::sub_array::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 86–86

```
86 Возвращает size_ == 0
```

<a id="sym-1667617"></a>

## boost::histogram::detail::sub_array::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 88 · function

```
void boost::histogram::detail::sub_array::fill(const_reference value)
```

AST · строки 88–91

```
90 Вызывает std::fill(begin(), end(), value)
```

<a id="sym-1667618"></a>

## boost::histogram::detail::sub_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 93 · function

```
void boost::histogram::detail::sub_array::swap(sub_array & other)
```

AST · строки 93–99

```
94 Объявляет — using std::swap;
95 Объявляет — const size_type s = (std::max)(size(), other.size());
96 Цикл — for (auto i = begin(), j = other.begin(), end = begin() + s; i != end; ++i, ++j)
97   Вызывает swap(*i, *j)
98 Вызывает swap(size_, other.size_)
```

<a id="sym-1667619"></a>

## boost::histogram::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 107 · function

```
bool boost::histogram::detail::operator ==(const sub_array<T,N> & a,const sub_array<T,N> & b)
```

AST · строки 107–109

```
108 Возвращает std::equal(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-1667620"></a>

## boost::histogram::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 112 · function

```
bool boost::histogram::detail::operator !=(const sub_array<T,N> & a,const sub_array<T,N> & b)
```

AST · строки 112–114

```
113 Возвращает !(a == b)
```

<a id="sym-1667621"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/sub_array.hpp, строка 122 · function

```
void std::swap(::boost::histogram::detail::sub_array<T,N> & a,::boost::histogram::detail::sub_array<T,N> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает a.swap(b)
```

<a id="sym-1667622"></a>

## boost::histogram::detail::term_info::env_t::env_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 29 · function

```
boost::histogram::detail::term_info::env_t::env_t(const char * key)
```

AST · строки 29–36

```
30 Ветка препроцессора — #if defined(BOOST_MSVC) // msvc complains about using std::getenv
31   Вызывает _dupenv_s(&data_, &size_, key)
32   Ветка препроцессора — #else
33     Записывает в data_ значение std::getenv(key)
34     Если (data_)
34       Записывает в size_ значение std::strlen(data_)
```

<a id="sym-1667623"></a>

## boost::histogram::detail::term_info::env_t::~env_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 38 · function

```
boost::histogram::detail::term_info::env_t::~env_t()
```

AST · строки 38–42

```
39 Ветка препроцессора — #if defined(BOOST_MSVC)
40   Вызывает std::free(data_)
```

<a id="sym-1667624"></a>

## boost::histogram::detail::term_info::env_t::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 44 · function

```
bool boost::histogram::detail::term_info::env_t::contains(const char * s)
```

AST · строки 44–48

```
45 Объявляет — const std::size_t n = std::strlen(s);
46 Если (size_ < n)
46   Возвращает false
47 Возвращает std::strstr(data_, s)
```

<a id="sym-1667625"></a>

## boost::histogram::detail::term_info::env_t::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 50 · function

```
boost::histogram::detail::term_info::env_t::operator bool()
```

Результат определяет оператор > для левого операнда size_ и правого операнда 0.

Границы Ctags · строки 50–50

```
50 Возвращает size_ > 0
```

<a id="sym-1667626"></a>

## boost::histogram::detail::term_info::env_t::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 52 · function

```
boost::histogram::detail::term_info::env_t::operator int()
```

Границы Ctags · строки 52–52

```
52 Возвращает size_ ? std::atoi(data_) : 0
```

<a id="sym-1667627"></a>

## boost::histogram::detail::term_info::env_t::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 54 · function

```
const char * boost::histogram::detail::term_info::env_t::data() const
```

AST · строки 54–54

```
54 Возвращает data_
```

<a id="sym-1667628"></a>

## boost::histogram::detail::term_info::utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 61 · function

```
bool boost::histogram::detail::term_info::utf8()
```

AST · строки 61–67

```
63 Объявляет — env_t env("LANG");
64 Объявляет — bool b = true;
65 Если (env)
65   Записывает в b значение env.contains("UTF") || env.contains("utf")
66 Возвращает b
```

<a id="sym-1667629"></a>

## boost::histogram::detail::term_info::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/term_info.hpp, строка 69 · function

```
int boost::histogram::detail::term_info::width()
```

AST · строки 69–80

```
70 Объявляет — int w = 0;
71 Ветка препроцессора — #if defined TIOCGWINSZ
72   Объявляет — struct winsize ws;
73   Вызывает ioctl(STDOUT_FILENO, TIOCGWINSZ, &ws)
74   Записывает в w значение (std::max)(static_cast<int>(ws.ws_col), 0)
76 Объявляет — env_t env("COLUMNS");
77 Объявляет — const int col = (std::max)(static_cast<int>(env), 0);
79 Возвращает w == 0 ? col : (std::min)(col, w)
```

<a id="sym-1667630"></a>

## boost::histogram::detail::ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 19 · function

```
T * boost::histogram::detail::ptr_cast(U *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–21

```
20 Возвращает nullptr
```

<a id="sym-1667631"></a>

## boost::histogram::detail::ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 24 · function

```
T * boost::histogram::detail::ptr_cast(T * p)
```

AST · строки 24–26

```
25 Возвращает p
```

<a id="sym-1667632"></a>

## boost::histogram::detail::ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 29 · function

```
const T * boost::histogram::detail::ptr_cast(const T * p)
```

AST · строки 29–31

```
30 Возвращает p
```

<a id="sym-1667633"></a>

## boost::histogram::detail::try_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 34 · function

```
BOOST_NORETURN T boost::histogram::detail::try_cast_impl(std::false_type,std::false_type,U &&)
```

AST · строки 34–36

```
35 Вызывает BOOST_THROW_EXCEPTION(E("type cast error"))
```

<a id="sym-1667634"></a>

## boost::histogram::detail::try_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 40 · function

```
T boost::histogram::detail::try_cast_impl(std::false_type,std::true_type,U && u)
```

AST · строки 40–42

```
41 Возвращает static_cast<T>(u)
```

<a id="sym-1667635"></a>

## boost::histogram::detail::try_cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 46 · function

```
T && boost::histogram::detail::try_cast_impl(std::true_type,std::true_type,T && t)
```

Границы Ctags · строки 46–48

```
47 Возвращает std::forward<T>(t)
```

<a id="sym-1667636"></a>

## boost::histogram::detail::try_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/try_cast.hpp, строка 52 · function

```
T boost::histogram::detail::try_cast(U && u)
```

AST · строки 52–55

```
53 Возвращает try_cast_impl<T, E>(std::is_same<U, T>{}, std::is_convertible<U, T>{}, std::forward<U>(u))
```

<a id="sym-1667637"></a>

## boost::histogram::detail::tuple_slice_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/tuple_slice.hpp, строка 19 · function

```
decltype(auto) boost::histogram::detail::tuple_slice_impl(T && t,mp11::index_sequence<K...>)
```

AST · строки 19–21

```
20 Возвращает std::forward_as_tuple(std::get<(I + K)>(std::forward<T>(t))...)
```

<a id="sym-1667638"></a>

## boost::histogram::detail::tuple_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/tuple_slice.hpp, строка 24 · function

```
decltype(auto) boost::histogram::detail::tuple_slice(Tuple && t)
```

AST · строки 24–28

```
25 Объявляет — constexpr auto S = std::tuple_size<std::decay_t<Tuple>>::value;
26 Операция — static_assert(I + N <= S, "I, N must be a valid subset");
27 Возвращает tuple_slice_impl<I>(std::forward<Tuple>(t), mp11::make_index_sequence<N>{})
```

<a id="sym-1667639"></a>

## boost::histogram::detail::type_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/type_name.hpp, строка 19 · function

```
std::string boost::histogram::detail::type_name_impl(boost::type<T>)
```

AST · строки 19–21

```
20 Возвращает boost::core::demangled_name(BOOST_CORE_TYPEID(T))
```

<a id="sym-1667640"></a>

## boost::histogram::detail::type_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/type_name.hpp, строка 24 · function

```
std::string boost::histogram::detail::type_name_impl(boost::type<T const>)
```

AST · строки 24–26

```
25 Возвращает type_name_impl(boost::type<T>{}) + " const"
```

<a id="sym-1667641"></a>

## boost::histogram::detail::type_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/type_name.hpp, строка 29 · function

```
std::string boost::histogram::detail::type_name_impl(boost::type<T &>)
```

AST · строки 29–31

```
30 Возвращает type_name_impl(boost::type<T>{}) + " &"
```

<a id="sym-1667642"></a>

## boost::histogram::detail::type_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/type_name.hpp, строка 34 · function

```
std::string boost::histogram::detail::type_name_impl(boost::type<T &&>)
```

AST · строки 34–36

```
35 Возвращает type_name_impl(boost::type<T>{}) + " &&"
```

<a id="sym-1667643"></a>

## boost::histogram::detail::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/type_name.hpp, строка 39 · function

```
std::string boost::histogram::detail::type_name()
```

Возвращает результат type_name_impl с аргументами boost::type<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–41

```
40 Возвращает type_name_impl(boost::type<T>{})
```

<a id="sym-1667644"></a>

## boost::histogram::detail::variant_proxy::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/variant_proxy.hpp, строка 30 · function

```
void boost::histogram::detail::variant_proxy::serialize(Archive & ar,unsigned)
```

AST · строки 30–60

```
31 Вызывает detail::static_if_c<Archive::is_loading::value>( [this](auto& ar) { // loading int which = 0; ar >> make_nvp("which", which); constexpr unsigned N = mp11::mp_size<Variant>::value; if (which < 0 || static_cast<unsigned>(which) >= N) // throw if which >= N, can happen if type was removed from variant BOOST_THROW_EXCEPTION( std::runtime_error("variant has fewer types than stored version")); mp11::mp_with_index<N>(static_cast<unsigned>(which), [&ar, this](auto i) { using T = mp11::mp_at_c<Variant, i>; T value; ar >> make_nvp("value", value); this->variant = std::move(value); T* new_address = variant_access::template get_if<T>(&this->variant); ar.reset_object_address(new_address, &value); }); }, [this](auto& ar) { // saving visit( [&ar](const auto& value) { using T = std::decay_t<decltype(value)>; const int which = static_cast<int>(mp11::mp_find<Variant, T>::value); ar << make_nvp("which", which); ar << make_nvp("value", value); }, this->variant); }, ar)
```

<a id="sym-1667645"></a>

## boost::histogram::detail::variant_proxy::serialize::__anon1379a6750102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/variant_proxy.hpp, строка 32 · function

```
boost::histogram::detail::variant_proxy::serialize::__anon1379a6750102(auto& ar)
```

Лямбда AST · строки 32–48

```
32 Захват лямбды — [this]
33 Объявляет — int which = 0;
34 Операция — ar >> make_nvp("which", which)
35 Объявляет — constexpr unsigned N = mp11::mp_size<Variant>::value;
36 Если (which < 0 || static_cast<unsigned>(which) >= N)
38   Вызывает BOOST_THROW_EXCEPTION( std::runtime_error("variant has fewer types than stored version"))
40 Вызывает mp11::mp_with_index<N>(static_cast<unsigned>(which), [&ar, this](auto i) { using T = mp11::mp_at_c<Variant, i>; T value; ar >> make_nvp("value", value); this->variant = std::move(value); T* new_address = variant_access::template get_if<T>(&this->variant); ar.reset_object_address(new_address, &value); })
```

<a id="sym-1667646"></a>

## boost::histogram::detail::variant_proxy::serialize::__anon1379a6750102::__anon1379a6750202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/variant_proxy.hpp, строка 40 · function

```
boost::histogram::detail::variant_proxy::serialize::__anon1379a6750102::__anon1379a6750202(auto i)
```

Лямбда AST · строки 40–47

```
40 Захват лямбды — [&ar, this]
41 Операция — using T = mp11::mp_at_c<Variant, i>;
42 Объявляет — T value;
43 Операция — ar >> make_nvp("value", value)
44 Записывает в this->variant значение std::move(value)
45 Объявляет — T* new_address = variant_access::template get_if<T>(&this->variant);
46 Вызывает ar.reset_object_address(new_address, &value)
```

<a id="sym-1667647"></a>

## boost::histogram::detail::variant_proxy::serialize::__anon1379a6750302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/variant_proxy.hpp, строка 49 · function

```
boost::histogram::detail::variant_proxy::serialize::__anon1379a6750302(auto& ar)
```

Лямбда AST · строки 49–58

```
49 Захват лямбды — [this]
50 Вызывает visit( [&ar](const auto& value) { using T = std::decay_t<decltype(value)>; const int which = static_cast<int>(mp11::mp_find<Variant, T>::value); ar << make_nvp("which", which); ar << make_nvp("value", value); }, this->variant)
```

<a id="sym-1667648"></a>

## boost::histogram::detail::variant_proxy::serialize::__anon1379a6750302::__anon1379a6750402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/detail/variant_proxy.hpp, строка 51 · function

```
boost::histogram::detail::variant_proxy::serialize::__anon1379a6750302::__anon1379a6750402(const auto& value)
```

Лямбда AST · строки 51–56

```
51 Захват лямбды — [&ar]
52 Операция — using T = std::decay_t<decltype(value)>;
53 Объявляет — const int which = static_cast<int>(mp11::mp_find<Variant, T>::value);
54 Операция — ar << make_nvp("which", which)
55 Операция — ar << make_nvp("value", value)
```

<a id="sym-1667649"></a>

## boost::histogram::axis::null_type::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/fwd.hpp, строка 38 · function

```
void boost::histogram::axis::null_type::serialize(Archive &,unsigned)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1667650"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 79 · prototype

```
boost::histogram::histogram::histogram()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667651"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 82 · function

```
boost::histogram::histogram::histogram(histogram<A,S> && rhs)
```

AST · строки 82–87

```
83 Инициализирует — : storage_(std::move(unsafe_access::storage(rhs))) , offset_(unsafe_access::offset(rhs))
85 Вызывает detail::axes_assign(axes_, std::move(unsafe_access::axes(rhs)))
86 Вызывает detail::throw_if_axes_is_too_large(axes_)
```

<a id="sym-1667652"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 90 · function

```
boost::histogram::histogram::histogram(const histogram<A,S> & rhs)
```

AST · строки 90–94

```
91 Инициализирует — : storage_(unsafe_access::storage(rhs)), offset_(unsafe_access::offset(rhs))
92 Вызывает detail::axes_assign(axes_, unsafe_access::axes(rhs))
93 Вызывает detail::throw_if_axes_is_too_large(axes_)
```

<a id="sym-1667653"></a>

## boost::histogram::histogram::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 97 · function

```
histogram & boost::histogram::histogram::operator =(histogram<A,S> && rhs)
```

Границы Ctags · строки 97–103

```
98 Вызывает detail::axes_assign(axes_, std::move(unsafe_access::axes(rhs)))
99 Вызывает detail::throw_if_axes_is_too_large(axes_)
100 Записывает в storage_ значение std::move(unsafe_access::storage(rhs))
101 Записывает в offset_ значение unsafe_access::offset(rhs)
102 Возвращает *this
```

<a id="sym-1667654"></a>

## boost::histogram::histogram::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 106 · function

```
histogram & boost::histogram::histogram::operator =(const histogram<A,S> & rhs)
```

Границы Ctags · строки 106–112

```
107 Вызывает detail::axes_assign(axes_, unsafe_access::axes(rhs))
108 Вызывает detail::throw_if_axes_is_too_large(axes_)
109 Записывает в storage_ значение unsafe_access::storage(rhs)
110 Записывает в offset_ значение unsafe_access::offset(rhs)
111 Возвращает *this
```

<a id="sym-1667655"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 115 · function

```
boost::histogram::histogram::histogram(A && a,Storage s)
```

AST · строки 115–121

```
116 Инициализирует — : axes_(std::forward<A>(a)) , storage_(std::move(s)) , offset_(detail::offset(axes_))
119 Вызывает detail::throw_if_axes_is_too_large(axes_)
120 Вызывает storage_.reset(detail::bincount(axes_))
```

<a id="sym-1667656"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 123 · function

```
boost::histogram::histogram::histogram(Axes axes)
```

AST · строки 123–123

```
123 Инициализирует — : histogram(axes, storage_type())
123 Пустое тело функции.
```

<a id="sym-1667657"></a>

## boost::histogram::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 126 · function

```
boost::histogram::histogram::histogram(As &&...as)
```

AST · строки 126–128

```
127 Инициализирует — : histogram(std::tuple<std::decay_t<As>...>(std::forward<As>(as)...), storage_type())
128 Пустое тело функции.
```

<a id="sym-1667658"></a>

## boost::histogram::histogram::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 131 · function

```
unsigned boost::histogram::histogram::rank() const
```

Возвращает результат detail::axes_rank с аргументами axes_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает detail::axes_rank(axes_)
```

<a id="sym-1667659"></a>

## boost::histogram::histogram::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 134 · function

```
std::size_t boost::histogram::histogram::size() const
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает storage_.size()
```

<a id="sym-1667660"></a>

## boost::histogram::histogram::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 137 · function

```
void boost::histogram::histogram::reset()
```

AST · строки 137–137

```
137 Вызывает storage_.reset(size())
```

<a id="sym-1667661"></a>

## boost::histogram::histogram::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 142 · function

```
decltype(auto) boost::histogram::histogram::axis(std::integral_constant<unsigned,N>={}) const
```

Границы Ctags · строки 142–145

```
143 Вызывает assert(N < rank())
144 Возвращает detail::axis_get<N>(axes_)
```

<a id="sym-1667662"></a>

## boost::histogram::histogram::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 149 · function

```
decltype(auto) boost::histogram::histogram::axis(unsigned i) const
```

AST · строки 149–152

```
150 Вызывает assert(i < rank())
151 Возвращает detail::axis_get(axes_, i)
```

<a id="sym-1667663"></a>

## boost::histogram::histogram::for_each_axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 156 · function

```
auto boost::histogram::histogram::for_each_axis(Unary && unary) const
```

AST · строки 156–158

```
157 Возвращает detail::for_each_axis(axes_, std::forward<Unary>(unary))
```

<a id="sym-1667664"></a>

## boost::histogram::histogram::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 192 · function

```
iterator boost::histogram::histogram::operator ()(const T0 & arg0,const Ts &...args)
```

AST · строки 192–194

```
193 Возвращает operator()(std::forward_as_tuple(arg0, args...))
```

<a id="sym-1667665"></a>

## boost::histogram::histogram::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 198 · function

```
iterator boost::histogram::histogram::operator ()(const std::tuple<Ts...> & args)
```

AST · строки 198–211

```
199 Операция — using arg_traits = detail::argument_traits<std::decay_t<Ts>...>;
200 Операция — using acc_traits = detail::accumulator_traits<value_type>;
201 Объявляет — constexpr bool weight_valid = arg_traits::wpos::value == -1 || acc_traits::weight_support;
203 Операция — static_assert(weight_valid, "error: accumulator does not support weights");
204 Вызывает detail::sample_args_passed_vs_expected<typename arg_traits::sargs, typename acc_traits::args>()
206 Объявляет — constexpr bool sample_valid = std::is_convertible<typename arg_traits::sargs, typename acc_traits::args>::value;
208 Объявляет — std::lock_guard<typename mutex_base::type> guard{mutex_base::get()};
209 Возвращает detail::fill(mp11::mp_bool<(weight_valid && sample_valid)>{}, arg_traits{}, offset_, storage_, axes_, args)
```

<a id="sym-1667666"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 234 · function

```
void boost::histogram::histogram::fill(const Iterable & args)
```

AST · строки 234–243

```
235 Операция — using acc_traits = detail::accumulator_traits<value_type>;
236 Объявляет — constexpr unsigned n_sample_args_expected = std::tuple_size<typename acc_traits::args>::value;
238 Операция — static_assert(n_sample_args_expected == 0, "sample argument is missing but required by accumulator");
240 Объявляет — std::lock_guard<typename mutex_base::type> guard{mutex_base::get()};
241 Вызывает detail::fill_n(mp11::mp_bool<(n_sample_args_expected == 0)>{}, offset_, storage_, axes_, make_span(args))
```

<a id="sym-1667667"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 251 · function

```
void boost::histogram::histogram::fill(const Iterable & args,const weight_type<T> & weights)
```

AST · строки 251–261

```
252 Операция — using acc_traits = detail::accumulator_traits<value_type>;
253 Объявляет — constexpr bool weight_valid = acc_traits::weight_support;
254 Операция — static_assert(weight_valid, "error: accumulator does not support weights");
255 Вызывает detail::sample_args_passed_vs_expected<std::tuple<>, typename acc_traits::args>()
256 Объявляет — constexpr bool sample_valid = std::is_convertible<std::tuple<>, typename acc_traits::args>::value;
258 Объявляет — std::lock_guard<typename mutex_base::type> guard{mutex_base::get()};
259 Вызывает detail::fill_n(mp11::mp_bool<(weight_valid && sample_valid)>{}, offset_, storage_, axes_, make_span(args), weight(detail::to_ptr_size(weights.value)))
```

<a id="sym-1667668"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 269 · function

```
void boost::histogram::histogram::fill(const weight_type<T> & weights,const Iterable & args)
```

Передаёт управление fill с аргументами args, weights. Сам вызов записан как отдельная инструкция.

AST · строки 269–271

```
270 Вызывает fill(args, weights)
```

<a id="sym-1667669"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 279 · function

```
void boost::histogram::histogram::fill(const Iterable & args,const sample_type<std::tuple<Ts...>> & samples)
```

AST · строки 279–294

```
280 Операция — using acc_traits = detail::accumulator_traits<value_type>;
281 Операция — using sample_args_passed = std::tuple<decltype(*detail::to_ptr_size(std::declval<Ts>()).first)...>;
283 Вызывает detail::sample_args_passed_vs_expected<sample_args_passed, typename acc_traits::args>()
285 Объявляет — std::lock_guard<typename mutex_base::type> guard{mutex_base::get()};
286 Вызывает mp11::tuple_apply( // LCOV_EXCL_LINE: gcc-11 is missing this line for no reason [&](const auto&... sargs) { constexpr bool sample_valid = std::is_convertible<sample_args_passed, typename acc_traits::args>::value; detail::fill_n(mp11::mp_bool<(sample_valid)>{}, offset_, storage_, axes_, make_span(args), detail::to_ptr_size(sargs)...); }, samples.value)
```

<a id="sym-1667670"></a>

## boost::histogram::histogram::fill::__anonbaeb312b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 287 · function

```
boost::histogram::histogram::fill::__anonbaeb312b0102(const auto&... sargs)
```

Лямбда AST · строки 287–292

```
287 Захват лямбды — [&]
288 Объявляет — constexpr bool sample_valid = std::is_convertible<sample_args_passed, typename acc_traits::args>::value;
290 Вызывает detail::fill_n(mp11::mp_bool<(sample_valid)>{}, offset_, storage_, axes_, make_span(args), detail::to_ptr_size(sargs)...)
```

<a id="sym-1667671"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 302 · function

```
void boost::histogram::histogram::fill(const sample_type<T> & samples,const Iterable & args)
```

Передаёт управление fill с аргументами args, samples. Сам вызов записан как отдельная инструкция.

AST · строки 302–304

```
303 Вызывает fill(args, samples)
```

<a id="sym-1667672"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 308 · function

```
void boost::histogram::histogram::fill(const Iterable & args,const weight_type<T> & weights,const sample_type<std::tuple<Ts...>> & samples)
```

AST · строки 308–328

```
310 Операция — using acc_traits = detail::accumulator_traits<value_type>;
311 Операция — using sample_args_passed = std::tuple<decltype(*detail::to_ptr_size(std::declval<Ts>()).first)...>;
313 Вызывает detail::sample_args_passed_vs_expected<sample_args_passed, typename acc_traits::args>()
315 Объявляет — std::lock_guard<typename mutex_base::type> guard{mutex_base::get()};
316 Вызывает mp11::tuple_apply( // LCOV_EXCL_LINE: gcc-11 is missing this line for no reason [&](const auto&... sargs) { constexpr bool weight_valid = acc_traits::weight_support; static_assert(weight_valid, "error: accumulator does not support weights"); constexpr bool sample_valid = std::is_convertible<sample_args_passed, typename acc_traits::args>::value; detail::fill_n(mp11::mp_bool<(weight_valid && sample_valid)>{}, offset_, storage_, axes_, make_span(args), weight(detail::to_ptr_size(weights.value)), detail::to_ptr_size(sargs)...); }, samples.value)
```

<a id="sym-1667673"></a>

## boost::histogram::histogram::fill::__anonbaeb312b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 317 · function

```
boost::histogram::histogram::fill::__anonbaeb312b0202(const auto&... sargs)
```

Лямбда AST · строки 317–326

```
317 Захват лямбды — [&]
318 Объявляет — constexpr bool weight_valid = acc_traits::weight_support;
319 Операция — static_assert(weight_valid, "error: accumulator does not support weights");
320 Объявляет — constexpr bool sample_valid = std::is_convertible<sample_args_passed, typename acc_traits::args>::value;
322 Вызывает detail::fill_n(mp11::mp_bool<(weight_valid && sample_valid)>{}, offset_, storage_, axes_, make_span(args), weight(detail::to_ptr_size(weights.value)), detail::to_ptr_size(sargs)...)
```

<a id="sym-1667674"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 331 · function

```
void boost::histogram::histogram::fill(const sample_type<T> & samples,const weight_type<U> & weights,const Iterable & args)
```

Передаёт управление fill с аргументами args, weights, samples. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает fill(args, weights, samples)
```

<a id="sym-1667675"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 337 · function

```
void boost::histogram::histogram::fill(const weight_type<T> & weights,const sample_type<U> & samples,const Iterable & args)
```

Передаёт управление fill с аргументами args, weights, samples. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает fill(args, weights, samples)
```

<a id="sym-1667676"></a>

## boost::histogram::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 343 · function

```
void boost::histogram::histogram::fill(const Iterable & args,const sample_type<T> & samples,const weight_type<U> & weights)
```

Передаёт управление fill с аргументами args, weights, samples. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает fill(args, weights, samples)
```

<a id="sym-1667677"></a>

## boost::histogram::histogram::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 360 · function

```
decltype(auto) boost::histogram::histogram::at(axis::index_type i,Is...is)
```

AST · строки 360–362

```
361 Возвращает at(multi_index_type{i, static_cast<axis::index_type>(is)...})
```

<a id="sym-1667678"></a>

## boost::histogram::histogram::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 366 · function

```
decltype(auto) boost::histogram::histogram::at(axis::index_type i,Is...is) const
```

AST · строки 366–368

```
367 Возвращает at(multi_index_type{i, static_cast<axis::index_type>(is)...})
```

<a id="sym-1667679"></a>

## boost::histogram::histogram::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 371 · function

```
decltype(auto) boost::histogram::histogram::at(const multi_index_type & is)
```

AST · строки 371–380

```
372 Если (rank() != is.size())
373   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments != histogram rank"))
375 Объявляет — const auto idx = detail::linearize_indices(axes_, is);
376 Если (!is_valid(idx))
377   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("at least one index out of bounds"))
378 Вызывает assert(idx < storage_.size())
379 Возвращает storage_[idx]
```

<a id="sym-1667680"></a>

## boost::histogram::histogram::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 383 · function

```
decltype(auto) boost::histogram::histogram::at(const multi_index_type & is) const
```

AST · строки 383–392

```
384 Если (rank() != is.size())
385   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("number of arguments != histogram rank"))
387 Объявляет — const auto idx = detail::linearize_indices(axes_, is);
388 Если (!is_valid(idx))
389   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("at least one index out of bounds"))
390 Вызывает assert(idx < storage_.size())
391 Возвращает storage_[idx]
```

<a id="sym-1667681"></a>

## boost::histogram::histogram::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 395 · function

```
decltype(auto) boost::histogram::histogram::operator [](axis::index_type i)
```

AST · строки 395–399

```
396 Объявляет — const axis::index_type shift = axis::traits::options(axis()) & axis::option::underflow ? 1 : 0;
398 Возвращает storage_[static_cast<std::size_t>(i + shift)]
```

<a id="sym-1667682"></a>

## boost::histogram::histogram::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 402 · function

```
decltype(auto) boost::histogram::histogram::operator [](axis::index_type i) const
```

AST · строки 402–406

```
403 Объявляет — const axis::index_type shift = axis::traits::options(axis()) & axis::option::underflow ? 1 : 0;
405 Возвращает storage_[static_cast<std::size_t>(i + shift)]
```

<a id="sym-1667683"></a>

## boost::histogram::histogram::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 409 · function

```
decltype(auto) boost::histogram::histogram::operator [](const multi_index_type & is)
```

AST · строки 409–411

```
410 Возвращает storage_[detail::linearize_indices(axes_, is)]
```

<a id="sym-1667684"></a>

## boost::histogram::histogram::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 414 · function

```
decltype(auto) boost::histogram::histogram::operator [](const multi_index_type & is) const
```

AST · строки 414–416

```
415 Возвращает storage_[detail::linearize_indices(axes_, is)]
```

<a id="sym-1667685"></a>

## boost::histogram::histogram::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 420 · function

```
bool boost::histogram::histogram::operator ==(const histogram<A,S> & rhs) const
```

AST · строки 420–425

```
422 Возвращает offset_ == unsafe_access::offset(rhs) && detail::axes_equal(axes_, unsafe_access::axes(rhs)) && storage_ == unsafe_access::storage(rhs)
```

<a id="sym-1667686"></a>

## boost::histogram::histogram::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 429 · function

```
bool boost::histogram::histogram::operator !=(const histogram<A,S> & rhs) const
```

AST · строки 429–431

```
430 Возвращает !operator==(rhs)
```

<a id="sym-1667687"></a>

## boost::histogram::histogram::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 450 · function

```
histogram & boost::histogram::histogram::operator +=(const histogram<A,S> & rhs)
```

AST · строки 450–456

```
451 Если (!detail::axes_equal(axes_, unsafe_access::axes(rhs)))
452   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes of histograms differ"))
453 Объявляет — auto rit = unsafe_access::storage(rhs).begin();
454 Перебор — for (auto&& x : storage_)
454   Обновляет x операцией += с *rit++
455 Возвращает *this
```

<a id="sym-1667688"></a>

## boost::histogram::histogram::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 467 · function

```
histogram & boost::histogram::histogram::operator +=(const histogram<axes_type,S> & rhs)
```

AST · строки 467–487

```
468 Объявляет — const auto& raxes = unsafe_access::axes(rhs);
469 Если (detail::axes_equal(axes_, unsafe_access::axes(rhs)))
470   Объявляет — auto rit = unsafe_access::storage(rhs).begin();
471   Перебор — for (auto&& x : storage_)
471     Обновляет x операцией += с *rit++
472   Возвращает *this
475 Если (rank() != detail::axes_rank(raxes))
476   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes have different length"))
477 Объявляет — auto h = histogram<axes_type, storage_type>( detail::axes_transform(axes_, raxes, detail::axis_merger{}), detail::make_default(storage_));
480 Объявляет — const auto& axes = unsafe_access::axes(h);
481 Объявляет — const auto tr1 = detail::make_index_translator(axes, axes_);
482 Перебор — for (auto&& x : indexed(*this, coverage::all))
482   Обновляет h[tr1(x.indices())] операцией += с *x
483 Объявляет — const auto tr2 = detail::make_index_translator(axes, raxes);
484 Перебор — for (auto&& x : indexed(rhs, coverage::all))
484   Обновляет h[tr2(x.indices())] операцией += с *x
485 Записывает в *this значение std::move(h)
486 Возвращает *this
```

<a id="sym-1667689"></a>

## boost::histogram::histogram::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 501 · function

```
histogram & boost::histogram::histogram::operator -=(const histogram<A,S> & rhs)
```

AST · строки 501–507

```
502 Если (!detail::axes_equal(axes_, unsafe_access::axes(rhs)))
503   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes of histograms differ"))
504 Объявляет — auto rit = unsafe_access::storage(rhs).begin();
505 Перебор — for (auto&& x : storage_)
505   Обновляет x операцией -= с *rit++
506 Возвращает *this
```

<a id="sym-1667690"></a>

## boost::histogram::histogram::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 521 · function

```
histogram & boost::histogram::histogram::operator *=(const histogram<A,S> & rhs)
```

AST · строки 521–527

```
522 Если (!detail::axes_equal(axes_, unsafe_access::axes(rhs)))
523   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes of histograms differ"))
524 Объявляет — auto rit = unsafe_access::storage(rhs).begin();
525 Перебор — for (auto&& x : storage_)
525   Обновляет x операцией *= с *rit++
526 Возвращает *this
```

<a id="sym-1667691"></a>

## boost::histogram::histogram::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 541 · function

```
histogram & boost::histogram::histogram::operator /=(const histogram<A,S> & rhs)
```

AST · строки 541–547

```
542 Если (!detail::axes_equal(axes_, unsafe_access::axes(rhs)))
543   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("axes of histograms differ"))
544 Объявляет — auto rit = unsafe_access::storage(rhs).begin();
545 Перебор — for (auto&& x : storage_)
545   Обновляет x операцией /= с *rit++
546 Возвращает *this
```

<a id="sym-1667692"></a>

## boost::histogram::histogram::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 559 · function

```
histogram & boost::histogram::histogram::operator *=(const double x)
```

AST · строки 559–569

```
562 Вызывает detail::static_if<detail::has_operator_rmul<storage_type, double>>( [x](auto& s) { s *= x; }, [x](auto& s) { for (auto&& si : s) si *= x; }, storage_)
568 Возвращает *this
```

<a id="sym-1667693"></a>

## boost::histogram::histogram::operator *=::__anonbaeb312b0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 563 · function

```
boost::histogram::histogram::operator *=::__anonbaeb312b0302(auto& s)
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [x]
563 Обновляет s операцией *= с x
```

<a id="sym-1667694"></a>

## boost::histogram::histogram::operator *=::__anonbaeb312b0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 564 · function

```
boost::histogram::histogram::operator *=::__anonbaeb312b0402(auto& s)
```

Лямбда AST · строки 564–566

```
564 Захват лямбды — [x]
565 Перебор — for (auto&& si : s)
565   Обновляет si операцией *= с x
```

<a id="sym-1667695"></a>

## boost::histogram::histogram::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 581 · function

```
histogram & boost::histogram::histogram::operator /=(const double x)
```

AST · строки 581–583

```
582 Возвращает operator*=(1.0 / x)
```

<a id="sym-1667696"></a>

## boost::histogram::histogram::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 586 · function

```
iterator boost::histogram::histogram::begin()
```

Возвращает результат storage_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–586

```
586 Возвращает storage_.begin()
```

<a id="sym-1667697"></a>

## boost::histogram::histogram::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 589 · function

```
iterator boost::histogram::histogram::end()
```

Возвращает результат storage_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает storage_.end()
```

<a id="sym-1667698"></a>

## boost::histogram::histogram::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 592 · function

```
const_iterator boost::histogram::histogram::begin() const
```

Возвращает результат storage_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает storage_.begin()
```

<a id="sym-1667699"></a>

## boost::histogram::histogram::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 595 · function

```
const_iterator boost::histogram::histogram::end() const
```

Возвращает результат storage_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–595

```
595 Возвращает storage_.end()
```

<a id="sym-1667700"></a>

## boost::histogram::histogram::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 598 · function

```
const_iterator boost::histogram::histogram::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает begin()
```

<a id="sym-1667701"></a>

## boost::histogram::histogram::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 601 · function

```
const_iterator boost::histogram::histogram::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает end()
```

<a id="sym-1667702"></a>

## boost::histogram::histogram::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 604 · function

```
void boost::histogram::histogram::serialize(Archive & ar,unsigned)
```

AST · строки 604–611

```
605 Вызывает detail::axes_serialize(ar, axes_)
606 Операция — ar& make_nvp("storage", storage_)
607 Если (Archive::is_loading::value)
608   Записывает в offset_ значение detail::offset(axes_)
609   Вызывает detail::throw_if_axes_is_too_large(axes_)
```

<a id="sym-1667703"></a>

## boost::histogram::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 629 · function

```
auto boost::histogram::operator +(const histogram<A1,S1> & a,const histogram<A2,S2> & b)
```

AST · строки 629–632

```
630 Объявляет — auto r = histogram<detail::common_axes<A1, A2>, detail::common_storage<S1, S2>>(a);
631 Возвращает r += b
```

<a id="sym-1667704"></a>

## boost::histogram::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 639 · function

```
auto boost::histogram::operator *(const histogram<A1,S1> & a,const histogram<A2,S2> & b)
```

AST · строки 639–642

```
640 Объявляет — auto r = histogram<detail::common_axes<A1, A2>, detail::common_storage<S1, S2>>(a);
641 Возвращает r *= b
```

<a id="sym-1667705"></a>

## boost::histogram::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 649 · function

```
auto boost::histogram::operator -(const histogram<A1,S1> & a,const histogram<A2,S2> & b)
```

AST · строки 649–652

```
650 Объявляет — auto r = histogram<detail::common_axes<A1, A2>, detail::common_storage<S1, S2>>(a);
651 Возвращает r -= b
```

<a id="sym-1667706"></a>

## boost::histogram::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 659 · function

```
auto boost::histogram::operator /(const histogram<A1,S1> & a,const histogram<A2,S2> & b)
```

AST · строки 659–662

```
660 Объявляет — auto r = histogram<detail::common_axes<A1, A2>, detail::common_storage<S1, S2>>(a);
661 Возвращает r /= b
```

<a id="sym-1667707"></a>

## boost::histogram::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 669 · function

```
auto boost::histogram::operator *(const histogram<A,S> & h,double x)
```

AST · строки 669–672

```
670 Объявляет — auto r = histogram<A, detail::common_storage<S, dense_storage<double>>>(h);
671 Возвращает r *= x
```

<a id="sym-1667708"></a>

## boost::histogram::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 679 · function

```
auto boost::histogram::operator *(double x,const histogram<A,S> & h)
```

AST · строки 679–681

```
680 Возвращает h * x
```

<a id="sym-1667709"></a>

## boost::histogram::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 688 · function

```
auto boost::histogram::operator /(const histogram<A,S> & h,double x)
```

AST · строки 688–690

```
689 Возвращает h * (1.0 / x)
```

<a id="sym-1667710"></a>

## boost::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 695 · prototype

```
boost::histogram::histogram(Axes...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667711"></a>

## boost::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 698 · prototype

```
boost::histogram::histogram(std::tuple<Axes...>,S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667712"></a>

## boost::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 704 · prototype

```
boost::histogram::histogram(Iterable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667713"></a>

## boost::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/histogram.hpp, строка 709 · prototype

```
boost::histogram::histogram(Iterable,S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1667714"></a>

## boost::histogram::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 30 · function

```
decltype(t[0]) boost::histogram::detail::get(T && t)
```

Возвращает результат индексирования t значением I. Проверка допустимости индекса внутри оператора [] зависит от типа t.

AST · строки 30–32

```
31 Возвращает t[I]
```

<a id="sym-1667715"></a>

## boost::histogram::indexed_range::accessor::index_view::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 92 · function

```
const_reference boost::histogram::indexed_range::accessor::index_view::const_iterator::operator *() const
```

AST · строки 92–92

```
92 Возвращает const_iterator::base()->idx
```

<a id="sym-1667716"></a>

## boost::histogram::indexed_range::accessor::index_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 95 · function

```
boost::histogram::indexed_range::accessor::index_view::const_iterator::const_iterator(index_pointer i)
```

AST · строки 95–96

```
96 Инициализирует — : const_iterator::iterator_adaptor_(i)
96 Пустое тело функции.
```

<a id="sym-1667717"></a>

## boost::histogram::indexed_range::accessor::index_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 101 · function

```
const_iterator boost::histogram::indexed_range::accessor::index_view::begin() const
```

AST · строки 101–101

```
101 Возвращает const_iterator{begin_}
```

<a id="sym-1667718"></a>

## boost::histogram::indexed_range::accessor::index_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 102 · function

```
const_iterator boost::histogram::indexed_range::accessor::index_view::end() const
```

AST · строки 102–102

```
102 Возвращает const_iterator{end_}
```

<a id="sym-1667719"></a>

## boost::histogram::indexed_range::accessor::index_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 103 · function

```
std::size_t boost::histogram::indexed_range::accessor::index_view::size() const
```

AST · строки 103–105

```
104 Возвращает static_cast<std::size_t>(end_ - begin_)
```

<a id="sym-1667720"></a>

## boost::histogram::indexed_range::accessor::index_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 106 · function

```
const_reference boost::histogram::indexed_range::accessor::index_view::operator [](unsigned d) const
```

AST · строки 106–106

```
106 Возвращает begin_[d].idx
```

<a id="sym-1667721"></a>

## boost::histogram::indexed_range::accessor::index_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 107 · function

```
const_reference boost::histogram::indexed_range::accessor::index_view::at(unsigned d) const
```

AST · строки 107–107

```
107 Возвращает begin_[d].idx
```

<a id="sym-1667722"></a>

## boost::histogram::indexed_range::accessor::index_view::index_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 111 · function

```
boost::histogram::indexed_range::accessor::index_view::index_view(index_pointer b,index_pointer e)
```

AST · строки 111–111

```
111 Инициализирует — : begin_(b), end_(e)
111 Пустое тело функции.
```

<a id="sym-1667723"></a>

## boost::histogram::indexed_range::accessor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 118 · function

```
accessor & boost::histogram::indexed_range::accessor::operator =(const accessor & o)
```

Границы Ctags · строки 118–121

```
119 Записывает в get() значение o.get()
120 Возвращает *this
```

<a id="sym-1667724"></a>

## boost::histogram::indexed_range::accessor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 125 · function

```
accessor & boost::histogram::indexed_range::accessor::operator =(const T & x)
```

Границы Ctags · строки 125–128

```
126 Записывает в get() значение x
127 Возвращает *this
```

<a id="sym-1667725"></a>

## boost::histogram::indexed_range::accessor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 131 · function

```
value_reference boost::histogram::indexed_range::accessor::get() const
```

AST · строки 131–131

```
131 Возвращает *(iter_.iter_)
```

<a id="sym-1667726"></a>

## boost::histogram::indexed_range::accessor::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 133 · function

```
value_reference boost::histogram::indexed_range::accessor::operator *() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает get()
```

<a id="sym-1667727"></a>

## boost::histogram::indexed_range::accessor::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 135 · function

```
value_iterator boost::histogram::indexed_range::accessor::operator ->() const
```

AST · строки 135–135

```
135 Возвращает iter_.iter_
```

<a id="sym-1667728"></a>

## boost::histogram::indexed_range::accessor::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 139 · function

```
axis::index_type boost::histogram::indexed_range::accessor::index(unsigned d=0) const
```

AST · строки 139–141

```
140 Возвращает iter_.indices_[d].idx
```

<a id="sym-1667729"></a>

## boost::histogram::indexed_range::accessor::indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 144 · function

```
index_view boost::histogram::indexed_range::accessor::indices() const
```

AST · строки 144–147

```
145 Вызывает assert(iter_.indices_.hist_)
146 Возвращает {iter_.indices_.begin(), iter_.indices_.end()}
```

<a id="sym-1667730"></a>

## boost::histogram::indexed_range::accessor::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 152 · function

```
decltype(auto) boost::histogram::indexed_range::accessor::bin(std::integral_constant<unsigned,N>={}) const
```

Границы Ctags · строки 152–156

```
153 Вызывает assert(iter_.indices_.hist_)
154 Возвращает iter_.indices_.hist_->axis(std::integral_constant<unsigned, N>()) .bin(index(N))
```

<a id="sym-1667731"></a>

## boost::histogram::indexed_range::accessor::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 160 · function

```
decltype(auto) boost::histogram::indexed_range::accessor::bin(unsigned d) const
```

AST · строки 160–163

```
161 Вызывает assert(iter_.indices_.hist_)
162 Возвращает iter_.indices_.hist_->axis(d).bin(index(d))
```

<a id="sym-1667732"></a>

## boost::histogram::indexed_range::accessor::density

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 170 · function

```
double boost::histogram::indexed_range::accessor::density() const
```

AST · строки 170–179

```
171 Вызывает assert(iter_.indices_.hist_)
172 Объявляет — double x = 1;
173 Объявляет — unsigned d = 0;
174 Вызывает iter_.indices_.hist_->for_each_axis([&](const auto& a) { const auto w = axis::traits::width_as<double>(a, this->index(d++)); x *= w != 0 ? w : 1; })
178 Возвращает get() / x
```

<a id="sym-1667733"></a>

## boost::histogram::indexed_range::accessor::density::__anond20bfc9e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 174 · function

```
boost::histogram::indexed_range::accessor::density::__anond20bfc9e0102(const auto& a)
```

Лямбда AST · строки 174–177

```
174 Захват лямбды — [&]
175 Объявляет — const auto w = axis::traits::width_as<double>(a, this->index(d++));
176 Обновляет x операцией *= с w != 0 ? w : 1
```

<a id="sym-1667734"></a>

## boost::histogram::indexed_range::accessor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 182 · function

```
bool boost::histogram::indexed_range::accessor::operator <(const accessor & o)
```

AST · строки 182–182

```
182 Возвращает get() < o.get()
```

<a id="sym-1667735"></a>

## boost::histogram::indexed_range::accessor::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 183 · function

```
bool boost::histogram::indexed_range::accessor::operator >(const accessor & o)
```

AST · строки 183–183

```
183 Возвращает get() > o.get()
```

<a id="sym-1667736"></a>

## boost::histogram::indexed_range::accessor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 184 · function

```
bool boost::histogram::indexed_range::accessor::operator ==(const accessor & o)
```

AST · строки 184–184

```
184 Возвращает get() == o.get()
```

<a id="sym-1667737"></a>

## boost::histogram::indexed_range::accessor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 185 · function

```
bool boost::histogram::indexed_range::accessor::operator !=(const accessor & o)
```

AST · строки 185–185

```
185 Возвращает get() != o.get()
```

<a id="sym-1667738"></a>

## boost::histogram::indexed_range::accessor::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 186 · function

```
bool boost::histogram::indexed_range::accessor::operator <=(const accessor & o)
```

AST · строки 186–186

```
186 Возвращает get() <= o.get()
```

<a id="sym-1667739"></a>

## boost::histogram::indexed_range::accessor::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 187 · function

```
bool boost::histogram::indexed_range::accessor::operator >=(const accessor & o)
```

AST · строки 187–187

```
187 Возвращает get() >= o.get()
```

<a id="sym-1667740"></a>

## boost::histogram::indexed_range::accessor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 190 · function

```
bool boost::histogram::indexed_range::accessor::operator <(const U & o) const
```

AST · строки 190–192

```
191 Возвращает get() < o
```

<a id="sym-1667741"></a>

## boost::histogram::indexed_range::accessor::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 195 · function

```
bool boost::histogram::indexed_range::accessor::operator >(const U & o) const
```

AST · строки 195–197

```
196 Возвращает get() > o
```

<a id="sym-1667742"></a>

## boost::histogram::indexed_range::accessor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 200 · function

```
bool boost::histogram::indexed_range::accessor::operator ==(const U & o) const
```

AST · строки 200–202

```
201 Возвращает get() == o
```

<a id="sym-1667743"></a>

## boost::histogram::indexed_range::accessor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 205 · function

```
bool boost::histogram::indexed_range::accessor::operator !=(const U & o) const
```

AST · строки 205–207

```
206 Возвращает get() != o
```

<a id="sym-1667744"></a>

## boost::histogram::indexed_range::accessor::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 210 · function

```
bool boost::histogram::indexed_range::accessor::operator <=(const U & o) const
```

AST · строки 210–212

```
211 Возвращает get() <= o
```

<a id="sym-1667745"></a>

## boost::histogram::indexed_range::accessor::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 215 · function

```
bool boost::histogram::indexed_range::accessor::operator >=(const U & o) const
```

AST · строки 215–217

```
216 Возвращает get() >= o
```

<a id="sym-1667746"></a>

## boost::histogram::indexed_range::accessor::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 219 · function

```
boost::histogram::indexed_range::accessor::operator value_type() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–219

```
219 Возвращает get()
```

<a id="sym-1667747"></a>

## boost::histogram::indexed_range::accessor::accessor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 222 · function

```
boost::histogram::indexed_range::accessor::accessor(iterator & i)
```

AST · строки 222–222

```
222 Инициализирует — : iter_(i)
222 Пустое тело функции.
```

<a id="sym-1667748"></a>

## boost::histogram::indexed_range::accessor::accessor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 224 · prototype

```
boost::histogram::indexed_range::accessor::accessor(const accessor &)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667749"></a>

## boost::histogram::indexed_range::iterator::pointer_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 239 · function

```
reference * boost::histogram::indexed_range::iterator::pointer_proxy::operator ->()
```

Возвращает результат std::addressof с аргументами ref_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает std::addressof(ref_)
```

<a id="sym-1667750"></a>

## boost::histogram::indexed_range::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 248 · function

```
reference boost::histogram::indexed_range::iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 248–248

```
248 Возвращает *this
```

<a id="sym-1667751"></a>

## boost::histogram::indexed_range::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 249 · function

```
pointer boost::histogram::indexed_range::iterator::operator ->()
```

AST с фрагментами · строки 249–249

```
249 Возвращает pointer_proxy{operator*()}
```

<a id="sym-1667752"></a>

## boost::histogram::indexed_range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 251 · function

```
iterator & boost::histogram::indexed_range::iterator::operator ++()
```

Границы Ctags · строки 251–268

```
252 Вызывает assert(iter_ < indices_.hist_->end())
253 Объявляет — const auto cbeg = indices_.begin();
254 Объявляет — auto c = cbeg;
255 Операция — ++iter_
256 Операция — ++c->idx
257 Если (c->idx < c->end)
257   Возвращает *this
258 Цикл с условием — while (c->idx == c->end)
259   Обновляет iter_ операцией += с c->end_skip
260   Если (++c == indices_.end())
260     Возвращает *this
261   Операция — ++c->idx
263 Цикл с условием — while (c-- != cbeg)
264   Записывает в c->idx значение c->begin
265   Обновляет iter_ операцией += с c->begin_skip
267 Возвращает *this
```

<a id="sym-1667753"></a>

## boost::histogram::indexed_range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 270 · function

```
iterator boost::histogram::indexed_range::iterator::operator ++(int)
```

AST с фрагментами · строки 270–274

```
271 Объявляет — auto prev = *this;
272 Фрагмент с неоднозначным синтаксисом — operator++()
272 Операция — ;
273 Возвращает prev
```

<a id="sym-1667754"></a>

## boost::histogram::indexed_range::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 276 · function

```
bool boost::histogram::indexed_range::iterator::operator ==(const iterator & x) const
```

Результат определяет оператор == для левого операнда iter_ и правого операнда x.iter_.

AST · строки 276–276

```
276 Возвращает iter_ == x.iter_
```

<a id="sym-1667755"></a>

## boost::histogram::indexed_range::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 277 · function

```
bool boost::histogram::indexed_range::iterator::operator !=(const iterator & x) const
```

AST · строки 277–277

```
277 Возвращает !operator==(x)
```

<a id="sym-1667756"></a>

## boost::histogram::indexed_range::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 280 · function

```
bool boost::histogram::indexed_range::iterator::operator ==(const value_iterator & x) const
```

Результат определяет оператор == для левого операнда iter_ и правого операнда x.

AST · строки 280–280

```
280 Возвращает iter_ == x
```

<a id="sym-1667757"></a>

## boost::histogram::indexed_range::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 281 · function

```
bool boost::histogram::indexed_range::iterator::operator !=(const value_iterator & x) const
```

AST · строки 281–281

```
281 Возвращает !operator==(x)
```

<a id="sym-1667758"></a>

## boost::histogram::indexed_range::iterator::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 284 · function

```
std::size_t boost::histogram::indexed_range::iterator::offset() const
```

AST · строки 284–284

```
284 Возвращает iter_ - indices_.hist_->begin()
```

<a id="sym-1667759"></a>

## boost::histogram::indexed_range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 287 · function

```
boost::histogram::indexed_range::iterator::iterator(value_iterator i,histogram_type & h)
```

AST · строки 287–287

```
287 Инициализирует — : iter_(i), indices_(&h)
287 Пустое тело функции.
```

<a id="sym-1667760"></a>

## boost::histogram::indexed_range::iterator::indices_t::indices_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 301 · function

```
boost::histogram::indexed_range::iterator::indices_t::indices_t(histogram_type * h)
```

AST · строки 301–301

```
301 Инициализирует — : hist_{h}
301 Пустое тело функции.
```

<a id="sym-1667761"></a>

## boost::histogram::indexed_range::iterator::indices_t::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 304 · function

```
unsigned boost::histogram::indexed_range::iterator::indices_t::size() const
```

Возвращает результат hist_->rank без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает hist_->rank()
```

<a id="sym-1667762"></a>

## boost::histogram::indexed_range::iterator::indices_t::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 305 · function

```
pointer boost::histogram::indexed_range::iterator::indices_t::begin()
```

Возвращает результат base_type::data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает base_type::data()
```

<a id="sym-1667763"></a>

## boost::histogram::indexed_range::iterator::indices_t::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 306 · function

```
const_pointer boost::histogram::indexed_range::iterator::indices_t::begin() const
```

Возвращает результат base_type::data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает base_type::data()
```

<a id="sym-1667764"></a>

## boost::histogram::indexed_range::iterator::indices_t::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 307 · function

```
pointer boost::histogram::indexed_range::iterator::indices_t::end()
```

AST · строки 307–307

```
307 Возвращает begin() + size()
```

<a id="sym-1667765"></a>

## boost::histogram::indexed_range::iterator::indices_t::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 308 · function

```
const_pointer boost::histogram::indexed_range::iterator::indices_t::end() const
```

AST · строки 308–308

```
308 Возвращает begin() + size()
```

<a id="sym-1667766"></a>

## boost::histogram::indexed_range::indexed_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 316 · function

```
boost::histogram::indexed_range::indexed_range(histogram_type & hist,coverage cov)
```

AST · строки 316–317

```
317 Инициализирует — : indexed_range(hist, make_range(hist, cov))
317 Пустое тело функции.
```

<a id="sym-1667767"></a>

## boost::histogram::indexed_range::indexed_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 320 · function

```
boost::histogram::indexed_range::indexed_range(histogram_type & hist,Iterable && range)
```

AST · строки 320–359

```
321 Инициализирует — : begin_(hist.begin(), hist), end_(hist.end(), hist)
323 Если (begin_ == end_)
323   Завершает вызов без значения
325 Объявляет — auto r_begin = std::begin(range);
326 Вызывает assert(std::distance(r_begin, std::end(range)) == static_cast<int>(hist.rank()))
328 Вызывает begin_.indices_.hist_->for_each_axis([ca = begin_.indices_.begin(), r_begin, stride = std::size_t{1}, this](const auto& a) mutable { const auto size = a.size(); using opt = axis::traits::get_options<std::decay_t<decltype(a)>>; constexpr axis::index_type start = opt::test(axis::option::underflow) ? -1 : 0; const auto stop = size + (opt::test(axis::option::overflow) ? 1 : 0); ca->begin = (std::max)(start, detail::get<0>(*r_begin)); ca->end = (std::min)(stop, detail::get<1>(*r_begin)); assert(ca->begin <= ca->end); ca->idx = ca->begin; ca->begin_skip = static_cast<std::size_t>(ca->begin - start) * stride; ca->end_skip = static_cast<std::size_t>(stop - ca->end) * stride; begin_.iter_ += ca->begin_skip; end_.iter_ -= ca->end_skip; stride *= stop - start; ++ca; ++r_begin; })
353 Если (end_.iter_ < begin_.iter_)
354   Записывает в begin_ значение end_
355 Иначе
357   Записывает в end_.iter_ значение hist.end()
```

<a id="sym-1667768"></a>

## boost::histogram::indexed_range::indexed_range::__anond20bfc9e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 330 · function

```
boost::histogram::indexed_range::indexed_range::__anond20bfc9e0202(const auto& a)
```

Лямбда AST · строки 330–351

```
328 Захват лямбды — [ca = begin_.indices_.begin(), r_begin, stride = std::size_t{1}, this]
331 Объявляет — const auto size = a.size();
333 Операция — using opt = axis::traits::get_options<std::decay_t<decltype(a)>>;
334 Объявляет — constexpr axis::index_type start = opt::test(axis::option::underflow) ? -1 : 0;
335 Объявляет — const auto stop = size + (opt::test(axis::option::overflow) ? 1 : 0);
337 Записывает в ca->begin значение (std::max)(start, detail::get<0>(*r_begin))
338 Записывает в ca->end значение (std::min)(stop, detail::get<1>(*r_begin))
339 Вызывает assert(ca->begin <= ca->end)
340 Записывает в ca->idx значение ca->begin
342 Записывает в ca->begin_skip значение static_cast<std::size_t>(ca->begin - start) * stride
343 Записывает в ca->end_skip значение static_cast<std::size_t>(stop - ca->end) * stride
344 Обновляет begin_.iter_ операцией += с ca->begin_skip
345 Обновляет end_.iter_ операцией -= с ca->end_skip
347 Обновляет stride операцией *= с stop - start
349 Операция — ++ca
350 Операция — ++r_begin
```

<a id="sym-1667769"></a>

## boost::histogram::indexed_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 361 · function

```
iterator boost::histogram::indexed_range::begin()
```

AST · строки 361–361

```
361 Возвращает begin_
```

<a id="sym-1667770"></a>

## boost::histogram::indexed_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 362 · function

```
iterator boost::histogram::indexed_range::end()
```

AST · строки 362–362

```
362 Возвращает end_
```

<a id="sym-1667771"></a>

## boost::histogram::indexed_range::make_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 365 · function

```
auto boost::histogram::indexed_range::make_range(histogram_type & hist,coverage cov)
```

AST · строки 365–379

```
366 Операция — using range_item = std::array<axis::index_type, 2>;
367 Объявляет — auto b = detail::make_stack_buffer<range_item>(unsafe_access::axes(hist));
368 Вызывает hist.for_each_axis([cov, it = std::begin(b)](const auto& a) mutable { (*it)[0] = 0; (*it)[1] = a.size(); if (cov == coverage::all) { (*it)[0] -= 1; // making this wider than actual range is safe (*it)[1] += 1; // making this wider than actual range is safe } else assert(cov == coverage::inner); ++it; })
378 Возвращает b
```

<a id="sym-1667772"></a>

## boost::histogram::indexed_range::make_range::__anond20bfc9e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 368 · function

```
boost::histogram::indexed_range::make_range::__anond20bfc9e0302(const auto& a)
```

Лямбда AST · строки 368–377

```
368 Захват лямбды — [cov, it = std::begin(b)]
369 Записывает в (*it)[0] значение 0
370 Записывает в (*it)[1] значение a.size()
371 Если (cov == coverage::all)
372   Обновляет (*it)[0] операцией -= с 1
373   Обновляет (*it)[1] операцией += с 1
374 Иначе
375   Вызывает assert(cov == coverage::inner)
376 Операция — ++it
```

<a id="sym-1667773"></a>

## boost::histogram::indexed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 406 · function

```
auto boost::histogram::indexed(Histogram && hist,coverage cov=coverage::inner)
```

AST · строки 406–409

```
407 Возвращает indexed_range<std::remove_reference_t<Histogram>>{std::forward<Histogram>(hist), cov}
```

<a id="sym-1667774"></a>

## boost::histogram::indexed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/indexed.hpp, строка 434 · function

```
auto boost::histogram::indexed(Histogram && hist,Iterable && range)
```

AST · строки 434–437

```
435 Возвращает indexed_range<std::remove_reference_t<Histogram>>{std::forward<Histogram>(hist), std::forward<Iterable>(range)}
```

<a id="sym-1667775"></a>

## boost::histogram::detail::parse_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/literals.hpp, строка 15 · function

```
unsigned boost::histogram::detail::parse_number(unsigned n)
```

AST · строки 15–15

```
15 Возвращает n
```

<a id="sym-1667776"></a>

## boost::histogram::detail::parse_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/literals.hpp, строка 18 · function

```
unsigned boost::histogram::detail::parse_number(unsigned n,char f,Rest...rest)
```

AST · строки 18–20

```
19 Возвращает parse_number(10u * n + static_cast<unsigned>(f - '0'), rest...)
```

<a id="sym-1667777"></a>

## boost::histogram::literals::operator ""_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/literals.hpp, строка 26 · function

```
auto boost::histogram::literals::operator ""_c()
```

AST · строки 26–28

```
27 Возвращает std::integral_constant<unsigned, detail::parse_number(0, digits...)>()
```

<a id="sym-1667778"></a>

## boost::histogram::make_histogram_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 36 · function

```
auto boost::histogram::make_histogram_with(Storage && storage,Axis && axis,Axes &&...axes)
```

AST · строки 36–41

```
37 Объявляет — auto a = std::make_tuple(std::forward<Axis>(axis), std::forward<Axes>(axes)...);
38 Операция — using U = std::decay_t<Storage>;
39 Операция — using S = mp11::mp_if<detail::is_storage<U>, U, storage_adaptor<U>>;
40 Возвращает histogram<decltype(a), S>(std::move(a), S(std::forward<Storage>(storage)))
```

<a id="sym-1667779"></a>

## boost::histogram::make_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 49 · function

```
auto boost::histogram::make_histogram(Axis && axis,Axes &&...axes)
```

AST · строки 49–52

```
50 Возвращает make_histogram_with(default_storage(), std::forward<Axis>(axis), std::forward<Axes>(axes)...)
```

<a id="sym-1667780"></a>

## boost::histogram::make_weighted_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 60 · function

```
auto boost::histogram::make_weighted_histogram(Axis && axis,Axes &&...axes)
```

AST · строки 60–63

```
61 Возвращает make_histogram_with(weight_storage(), std::forward<Axis>(axis), std::forward<Axes>(axes)...)
```

<a id="sym-1667781"></a>

## boost::histogram::make_histogram_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 73 · function

```
auto boost::histogram::make_histogram_with(Storage && storage,Iterable && iterable)
```

AST · строки 73–81

```
74 Операция — using U = std::decay_t<Storage>;
75 Операция — using S = mp11::mp_if<detail::is_storage<U>, U, storage_adaptor<U>>;
76 Операция — using It = std::decay_t<Iterable>;
77 Операция — using A = mp11::mp_if<detail::is_indexable_container<It>, It, std::vector<mp11::mp_first<It>>>;
79 Возвращает histogram<A, S>(std::forward<Iterable>(iterable), S(std::forward<Storage>(storage)))
```

<a id="sym-1667782"></a>

## boost::histogram::make_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 88 · function

```
auto boost::histogram::make_histogram(Iterable && iterable)
```

AST · строки 88–90

```
89 Возвращает make_histogram_with(default_storage(), std::forward<Iterable>(iterable))
```

<a id="sym-1667783"></a>

## boost::histogram::make_weighted_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 97 · function

```
auto boost::histogram::make_weighted_histogram(Iterable && iterable)
```

AST · строки 97–99

```
98 Возвращает make_histogram_with(weight_storage(), std::forward<Iterable>(iterable))
```

<a id="sym-1667784"></a>

## boost::histogram::make_histogram_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 110 · function

```
auto boost::histogram::make_histogram_with(Storage && storage,Iterator begin,Iterator end)
```

AST · строки 110–113

```
111 Операция — using T = std::decay_t<decltype(*begin)>;
112 Возвращает make_histogram_with(std::forward<Storage>(storage), std::vector<T>(begin, end))
```

<a id="sym-1667785"></a>

## boost::histogram::make_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 121 · function

```
auto boost::histogram::make_histogram(Iterator begin,Iterator end)
```

AST · строки 121–123

```
122 Возвращает make_histogram_with(default_storage(), begin, end)
```

<a id="sym-1667786"></a>

## boost::histogram::make_weighted_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_histogram.hpp, строка 131 · function

```
auto boost::histogram::make_weighted_histogram(Iterator begin,Iterator end)
```

AST · строки 131–133

```
132 Возвращает make_histogram_with(weight_storage(), begin, end)
```

<a id="sym-1667787"></a>

## boost::histogram::make_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 32 · function

```
auto boost::histogram::make_profile(Axis && axis,Axes &&...axes)
```

AST · строки 32–35

```
33 Возвращает make_histogram_with(profile_storage(), std::forward<Axis>(axis), std::forward<Axes>(axes)...)
```

<a id="sym-1667788"></a>

## boost::histogram::make_weighted_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 43 · function

```
auto boost::histogram::make_weighted_profile(Axis && axis,Axes &&...axes)
```

AST · строки 43–46

```
44 Возвращает make_histogram_with(weighted_profile_storage(), std::forward<Axis>(axis), std::forward<Axes>(axes)...)
```

<a id="sym-1667789"></a>

## boost::histogram::make_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 53 · function

```
auto boost::histogram::make_profile(Iterable && iterable)
```

AST · строки 53–55

```
54 Возвращает make_histogram_with(profile_storage(), std::forward<Iterable>(iterable))
```

<a id="sym-1667790"></a>

## boost::histogram::make_weighted_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 62 · function

```
auto boost::histogram::make_weighted_profile(Iterable && iterable)
```

AST · строки 62–65

```
63 Возвращает make_histogram_with(weighted_profile_storage(), std::forward<Iterable>(iterable))
```

<a id="sym-1667791"></a>

## boost::histogram::make_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 73 · function

```
auto boost::histogram::make_profile(Iterator begin,Iterator end)
```

AST · строки 73–75

```
74 Возвращает make_histogram_with(profile_storage(), begin, end)
```

<a id="sym-1667792"></a>

## boost::histogram::make_weighted_profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/make_profile.hpp, строка 83 · function

```
auto boost::histogram::make_weighted_profile(Iterator begin,Iterator end)
```

AST · строки 83–85

```
84 Возвращает make_histogram_with(weighted_profile_storage(), begin, end)
```

<a id="sym-1667793"></a>

## boost::histogram::multi_index::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 34 · function

```
multi_index boost::histogram::multi_index::create(std::size_t s)
```

AST · строки 34–38

```
35 Если (s != size())
36   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("size does not match static size"))
37 Возвращает multi_index(priv_tag{})
```

<a id="sym-1667794"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 41 · function

```
boost::histogram::multi_index::multi_index(axis::index_type i,Is...is)
```

AST · строки 41–43

```
42 Инициализирует — : multi_index(std::initializer_list<axis::index_type>{ i, static_cast<axis::index_type>(is)...})
43 Пустое тело функции.
```

<a id="sym-1667795"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 46 · function

```
boost::histogram::multi_index::multi_index(const std::tuple<axis::index_type,Is...> & is)
```

AST · строки 46–47

```
47 Инициализирует — : multi_index(is, mp11::make_index_sequence<(1 + sizeof...(Is))>{})
47 Пустое тело функции.
```

<a id="sym-1667796"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 50 · function

```
boost::histogram::multi_index::multi_index(const Iterable & is)
```

AST · строки 50–56

```
51 Если (detail::size(is) != size())
52   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("no. of axes != no. of indices"))
53 Объявляет — using std::begin;
54 Объявляет — using std::end;
55 Вызывает std::copy(begin(is), end(is), data_)
```

<a id="sym-1667797"></a>

## boost::histogram::multi_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 58 · function

```
iterator boost::histogram::multi_index::begin()
```

AST · строки 58–58

```
58 Возвращает data_
```

<a id="sym-1667798"></a>

## boost::histogram::multi_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 59 · function

```
iterator boost::histogram::multi_index::end()
```

AST · строки 59–59

```
59 Возвращает data_ + size()
```

<a id="sym-1667799"></a>

## boost::histogram::multi_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 60 · function

```
const_iterator boost::histogram::multi_index::begin() const
```

AST · строки 60–60

```
60 Возвращает data_
```

<a id="sym-1667800"></a>

## boost::histogram::multi_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 61 · function

```
const_iterator boost::histogram::multi_index::end() const
```

AST · строки 61–61

```
61 Возвращает data_ + size()
```

<a id="sym-1667801"></a>

## boost::histogram::multi_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 62 · function

```
std::size_t boost::histogram::multi_index::size()
```

AST · строки 62–62

```
62 Возвращает Size
```

<a id="sym-1667802"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 67 · function

```
boost::histogram::multi_index::multi_index(priv_tag)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1667803"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 70 · function

```
boost::histogram::multi_index::multi_index(const T & is,mp11::index_sequence<Is...>)
```

AST · строки 70–71

```
71 Инициализирует — : multi_index(static_cast<axis::index_type>(std::get<Is>(is))...)
71 Пустое тело функции.
```

<a id="sym-1667804"></a>

## boost::histogram::multi_index::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 82 · function

```
multi_index boost::histogram::multi_index::create(std::size_t s)
```

Возвращает результат multi_index с аргументами priv_tag{}, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает multi_index(priv_tag{}, s)
```

<a id="sym-1667805"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 85 · function

```
boost::histogram::multi_index::multi_index(axis::index_type i,Is...is)
```

AST · строки 85–87

```
86 Инициализирует — : multi_index(std::initializer_list<axis::index_type>{ i, static_cast<axis::index_type>(is)...})
87 Пустое тело функции.
```

<a id="sym-1667806"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 90 · function

```
boost::histogram::multi_index::multi_index(const std::tuple<axis::index_type,Is...> & is)
```

AST · строки 90–91

```
91 Инициализирует — : multi_index(is, mp11::make_index_sequence<(1 + sizeof...(Is))>{})
91 Пустое тело функции.
```

<a id="sym-1667807"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 94 · function

```
boost::histogram::multi_index::multi_index(const Iterable & is)
```

AST · строки 94–98

```
94 Инициализирует — : size_(detail::size(is))
95 Объявляет — using std::begin;
96 Объявляет — using std::end;
97 Вызывает std::copy(begin(is), end(is), data_)
```

<a id="sym-1667808"></a>

## boost::histogram::multi_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 100 · function

```
iterator boost::histogram::multi_index::begin()
```

AST · строки 100–100

```
100 Возвращает data_
```

<a id="sym-1667809"></a>

## boost::histogram::multi_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 101 · function

```
iterator boost::histogram::multi_index::end()
```

AST · строки 101–101

```
101 Возвращает data_ + size_
```

<a id="sym-1667810"></a>

## boost::histogram::multi_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 102 · function

```
const_iterator boost::histogram::multi_index::begin() const
```

AST · строки 102–102

```
102 Возвращает data_
```

<a id="sym-1667811"></a>

## boost::histogram::multi_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 103 · function

```
const_iterator boost::histogram::multi_index::end() const
```

AST · строки 103–103

```
103 Возвращает data_ + size_
```

<a id="sym-1667812"></a>

## boost::histogram::multi_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 104 · function

```
std::size_t boost::histogram::multi_index::size() const
```

AST · строки 104–104

```
104 Возвращает size_
```

<a id="sym-1667813"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 109 · function

```
boost::histogram::multi_index::multi_index(priv_tag,std::size_t s)
```

AST · строки 109–109

```
109 Инициализирует — : size_(s)
109 Пустое тело функции.
```

<a id="sym-1667814"></a>

## boost::histogram::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/multi_index.hpp, строка 112 · function

```
boost::histogram::multi_index::multi_index(const T & is,mp11::index_sequence<Ns...>)
```

AST · строки 112–113

```
113 Инициализирует — : multi_index(static_cast<axis::index_type>(std::get<Ns>(is))...)
113 Пустое тело функции.
```

<a id="sym-1667815"></a>

## boost::histogram::detail::tabular_ostream_wrapper::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 50 · function

```
tabular_ostream_wrapper & boost::histogram::detail::tabular_ostream_wrapper::operator <<(const T & t)
```

Границы Ctags · строки 50–67

```
51 Если (collect_)
52   Если (static_cast<unsigned>(iter_ - base_t::begin()) == size_)
53     Операция — ++size_
54     Вызывает assert(size_ <= N)
55     Вызывает assert(iter_ != end())
56     Записывает в *iter_ значение 0
58   Записывает в count_ значение 0
59   Операция — os_ << t
60   Записывает в *iter_ значение (std::max)(*iter_, static_cast<int>(count_))
61 Иначе
62   Вызывает assert(iter_ != end())
63   Операция — os_ << std::setw(*iter_) << t
65 Операция — ++iter_
66 Возвращает *this
```

<a id="sym-1667816"></a>

## boost::histogram::detail::tabular_ostream_wrapper::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 74 · function

```
tabular_ostream_wrapper & boost::histogram::detail::tabular_ostream_wrapper::operator <<(decltype(std::fixed) t)
```

Границы Ctags · строки 74–77

```
75 Операция — os_ << t
76 Возвращает *this
```

<a id="sym-1667817"></a>

## boost::histogram::detail::tabular_ostream_wrapper::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 79 · function

```
tabular_ostream_wrapper & boost::histogram::detail::tabular_ostream_wrapper::row()
```

Границы Ctags · строки 79–82

```
80 Записывает в iter_ значение base_t::begin()
81 Возвращает *this
```

<a id="sym-1667818"></a>

## boost::histogram::detail::tabular_ostream_wrapper::tabular_ostream_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 84 · function

```
boost::histogram::detail::tabular_ostream_wrapper::tabular_ostream_wrapper(OStream & os)
```

AST · строки 84–85

```
85 Инициализирует — : os_(os), cbuf_(count_), orig_(os_.rdbuf(&cbuf_))
85 Пустое тело функции.
```

<a id="sym-1667819"></a>

## boost::histogram::detail::tabular_ostream_wrapper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 87 · function

```
auto boost::histogram::detail::tabular_ostream_wrapper::end()
```

AST · строки 87–87

```
87 Возвращает base_t::begin() + size_
```

<a id="sym-1667820"></a>

## boost::histogram::detail::tabular_ostream_wrapper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 88 · function

```
auto boost::histogram::detail::tabular_ostream_wrapper::end() const
```

AST · строки 88–88

```
88 Возвращает base_t::begin() + size_
```

<a id="sym-1667821"></a>

## boost::histogram::detail::tabular_ostream_wrapper::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 89 · function

```
auto boost::histogram::detail::tabular_ostream_wrapper::cend() const
```

AST · строки 89–89

```
89 Возвращает base_t::cbegin() + size_
```

<a id="sym-1667822"></a>

## boost::histogram::detail::tabular_ostream_wrapper::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 91 · function

```
void boost::histogram::detail::tabular_ostream_wrapper::complete()
```

AST · строки 91–95

```
92 Вызывает assert(collect_)
93 Записывает в collect_ значение false
94 Вызывает os_.rdbuf(orig_)
```

<a id="sym-1667823"></a>

## boost::histogram::detail::ostream_value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 123 · function

```
void boost::histogram::detail::ostream_value_impl(OStream & os,const T & t,priority<0>)
```

AST · строки 123–125

```
124 Операция — os << t
```

<a id="sym-1667824"></a>

## boost::histogram::detail::ostream_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 128 · function

```
void boost::histogram::detail::ostream_value(OStream & os,const T & t)
```

Передаёт управление ostream_value_impl с аргументами os << std::left, t, priority<1>{}. Сам вызов записан как отдельная инструкция.

AST · строки 128–130

```
129 Вызывает ostream_value_impl(os << std::left, t, priority<1>{})
```

<a id="sym-1667825"></a>

## boost::histogram::detail::ostream_bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 133 · function

```
decltype((void)ax.value (i)) boost::histogram::detail::ostream_bin(OStream & os,const Axis & ax,axis::index_type i,std::true_type,priority<1>)
```

AST · строки 133–142

```
135 Объявляет — auto a = ax.value(i), b = ax.value(i + 1);
136 Операция — os << std::right << std::defaultfloat << std::setprecision(4)
138 Объявляет — const auto eps = 1e-8 * std::abs(b - a);
139 Если (std::abs(a) < 1e-14 && std::abs(a) < eps)
139   Записывает в a значение 0
140 Если (std::abs(b) < 1e-14 && std::abs(b) < eps)
140   Записывает в b значение 0
141 Операция — os << "[" << a << ", " << b << ")"
```

<a id="sym-1667826"></a>

## boost::histogram::detail::ostream_bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 145 · function

```
decltype((void)ax.value (i)) boost::histogram::detail::ostream_bin(OStream & os,const Axis & ax,axis::index_type i,std::false_type,priority<1>)
```

AST · строки 145–149

```
147 Операция — os << std::right
148 Операция — os << ax.value(i)
```

<a id="sym-1667827"></a>

## boost::histogram::detail::ostream_bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 152 · function

```
void boost::histogram::detail::ostream_bin(OStream & os,const axis::category<Ts...> & ax,axis::index_type i,std::false_type,priority<1>)
```

AST · строки 152–159

```
154 Операция — os << std::right
155 Если (i < ax.size())
156   Операция — os << ax.value(i)
157 Иначе
158   Операция — os << "other"
```

<a id="sym-1667828"></a>

## boost::histogram::detail::ostream_bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 162 · function

```
void boost::histogram::detail::ostream_bin(OStream & os,const Axis &,axis::index_type i,B,priority<0>)
```

AST · строки 162–165

```
163 Операция — os << std::right
164 Операция — os << i
```

<a id="sym-1667829"></a>

## boost::histogram::detail::line::line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 170 · function

```
boost::histogram::detail::line::line(const char * a,int b)
```

AST · строки 170–170

```
170 Инициализирует — : ch{a}, size{(std::max)(b, 0)}
170 Пустое тело функции.
```

<a id="sym-1667830"></a>

## boost::histogram::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 174 · function

```
std::basic_ostream<char,T> & boost::histogram::detail::operator <<(std::basic_ostream<char,T> & os,line && l)
```

Границы Ctags · строки 174–177

```
175 Цикл — for (int i = 0; i < l.size; ++i)
175   Операция — os << l.ch
176 Возвращает os
```

<a id="sym-1667831"></a>

## boost::histogram::detail::ostream_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 180 · function

```
void boost::histogram::detail::ostream_head(OStream & os,const Axis & ax,int index,double val)
```

AST · строки 180–189

```
181 Вызывает axis::visit( [&](const auto& ax) { using A = std::decay_t<decltype(ax)>; ostream_bin(os, ax, index, axis::traits::is_continuous<A>{}, priority<1>{}); os << ' '; ostream_value(os, val); }, ax)
```

<a id="sym-1667832"></a>

## boost::histogram::detail::ostream_head::__anon8e47a8f80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 182 · function

```
boost::histogram::detail::ostream_head::__anon8e47a8f80102(const auto& ax)
```

Лямбда AST · строки 182–187

```
182 Захват лямбды — [&]
183 Операция — using A = std::decay_t<decltype(ax)>;
184 Вызывает ostream_bin(os, ax, index, axis::traits::is_continuous<A>{}, priority<1>{})
185 Операция — os << ' '
186 Вызывает ostream_value(os, val)
```

<a id="sym-1667833"></a>

## boost::histogram::detail::ostream_bar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 192 · function

```
void boost::histogram::detail::ostream_bar(OStream & os,int zero_offset,double z,int width,bool utf8)
```

AST · строки 192–222

```
193 Объявляет — int k = static_cast<int>(std::lround(z * width));
194 Если (utf8)
195   Операция — os << " │"
196   Если (z > 0)
197     Объявляет — const char* scale[8] = {" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉"};
198     Объявляет — int j = static_cast<int>(std::lround(8 * (z * width - k)));
199     Если (j < 0)
200       Операция — --k
201       Обновляет j операцией += с 8
203     Операция — os << line(" ", zero_offset) << line("█", k)
204     Операция — os << scale[j]
205     Операция — os << line(" ", width - zero_offset - k)
206   Иначе
206     Если (z < 0)
207       Операция — os << line(" ", zero_offset + k) << line("█", -k) << line(" ", width - zero_offset + 1)
209     Иначе
210       Операция — os << line(" ", width + 1)
212   Операция — os << "│\n"
213 Иначе
214   Операция — os << " |"
215   Если (z >= 0)
216     Операция — os << line(" ", zero_offset) << line("=", k) << line(" ", width - zero_offset - k)
217   Иначе
218     Операция — os << line(" ", zero_offset + k) << line("=", -k) << line(" ", width - zero_offset)
220   Операция — os << " |\n"
```

<a id="sym-1667834"></a>

## boost::histogram::detail::plot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 226 · function

```
void boost::histogram::detail::plot(OStream &,const Histogram &,int,std::false_type)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1667835"></a>

## boost::histogram::detail::plot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 229 · function

```
void boost::histogram::detail::plot(OStream & os,const Histogram & h,int w_total,std::true_type)
```

AST · строки 229–280

```
230 Если (w_total == 0)
231   Записывает в w_total значение term_info::width()
232   Если (w_total == 0 || w_total > 78)
232     Записывает в w_total значение 78
234 Объявляет — bool utf8 = term_info::utf8();
236 Объявляет — const auto& ax = h.axis();
239 Объявляет — double vmin = 0;
240 Объявляет — double vmax = 0;
241 Объявляет — tabular_ostream_wrapper<OStream, 7> tos(os);
243 Перебор — for (auto&& v : indexed(h, coverage::all))
244   Объявляет — auto w = static_cast<double>(*v);
245   Вызывает ostream_head(tos.row(), ax, v.index(), w)
246   Записывает в vmin значение (std::min)(vmin, w)
247   Записывает в vmax значение (std::max)(vmax, w)
249 Вызывает tos.complete()
250 Если (vmax == 0)
250   Записывает в vmax значение 1
255 Объявляет — const int w_head = std::accumulate(tos.begin(), tos.end(), 0);
256 Объявляет — const int w_bar = w_total - 4 - w_head;
257 Если (w_bar < 0)
257   Завершает вызов без значения
260 Операция — os << '\n' << line(" ", w_head + 1)
261 Если (utf8)
262   Операция — os << "┌" << line("─", w_bar + 1) << "┐\n"
263 Иначе
264   Операция — os << '+' << line("-", w_bar + 1) << "+\n"
266 Объявляет — const int zero_offset = static_cast<int>(std::lround((-vmin) / (vmax - vmin) * w_bar));
267 Перебор — for (auto&& v : indexed(h, coverage::all))
268   Объявляет — auto w = static_cast<double>(*v);
269   Вызывает ostream_head(tos.row(), ax, v.index(), w)
271   Вызывает ostream_bar(os, zero_offset, w / (vmax - vmin), w_bar, utf8)
275 Операция — os << line(" ", w_head + 1)
276 Если (utf8)
277   Операция — os << "└" << line("─", w_bar + 1) << "┘\n"
278 Иначе
279   Операция — os << '+' << line("-", w_bar + 1) << "+\n"
```

<a id="sym-1667836"></a>

## boost::histogram::detail::ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 283 · function

```
void boost::histogram::detail::ostream(OStream & os,const Histogram & h,const bool show_values=true)
```

AST · строки 283–321

```
284 Операция — os << "histogram("
286 Объявляет — unsigned iaxis = 0;
287 Объявляет — const auto rank = h.rank();
288 Вызывает h.for_each_axis([&](const auto& ax) { if ((show_values && rank > 0) || rank > 1) os << "\n  "; ostream_any(os, ax); })
293 Если (show_values && rank > 0)
294   Объявляет — tabular_ostream_wrapper<OStream, (BOOST_HISTOGRAM_DETAIL_AXES_LIMIT + 1)> tos(os);
295   Перебор — for (auto&& v : indexed(h, coverage::all))
296     Вызывает tos.row()
297     Перебор — for (auto i : v.indices())
297       Операция — tos << std::right << i
298     Вызывает ostream_value(tos, *v)
300   Вызывает tos.complete()
302   Объявляет — const int w_item = std::accumulate(tos.begin(), tos.end(), 0) + 4 + h.rank();
303   Объявляет — const int nrow = (std::max)(1, 65 / w_item);
304   Объявляет — int irow = 0;
305   Перебор — for (auto&& v : indexed(h, coverage::all))
306     Операция — os << (irow == 0 ? "\n  (" : " (")
307     Вызывает tos.row()
308     Записывает в iaxis значение 0
309     Перебор — for (auto i : v.indices())
310       Операция — tos << std::right << i
311       Операция — os << (++iaxis == h.rank() ? "):" : " ")
313     Операция — os << ' '
314     Вызывает ostream_value(tos, *v)
315     Операция — ++irow
316     Если (nrow > 0 && irow == nrow)
316       Записывает в irow значение 0
318   Операция — os << '\n'
320 Операция — os << ')'
```

<a id="sym-1667837"></a>

## boost::histogram::detail::ostream::__anon8e47a8f80202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 288 · function

```
boost::histogram::detail::ostream::__anon8e47a8f80202(const auto& ax)
```

Лямбда AST · строки 288–291

```
288 Захват лямбды — [&]
289 Если ((show_values && rank > 0) || rank > 1)
289   Операция — os << "\n  "
290 Вызывает ostream_any(os, ax)
```

<a id="sym-1667838"></a>

## boost::histogram::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/ostream.hpp, строка 328 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::operator <<(std::basic_ostream<CharT,Traits> & os,const histogram<A,S> & h)
```

Границы Ctags · строки 328–353

```
331 Объявляет — const auto flags = os.flags();
333 Вызывает os.flags(std::ios::dec | std::ios::left)
335 Объявляет — const auto w = static_cast<int>(os.width());
336 Вызывает os.width(0)
338 Операция — using value_type = typename histogram<A, S>::value_type;
340 Операция — using convertible = detail::is_explicitly_convertible<value_type, double>;
342 Объявляет — bool show_plot = convertible::value && h.rank() == 1;
343 Если (show_plot)
344   Вызывает detail::ostream(os, h, false)
345   Вызывает detail::plot(os, h, w, convertible{})
346 Иначе
347   Вызывает detail::ostream(os, h)
351 Вызывает os.flags(flags)
352 Возвращает os
```

<a id="sym-1667839"></a>

## boost::histogram::sample

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/sample.hpp, строка 32 · function

```
auto boost::histogram::sample(Ts &&...ts)
```

AST · строки 32–34

```
33 Возвращает sample_type<std::tuple<Ts...>>{std::forward_as_tuple(std::forward<Ts>(ts)...)}
```

<a id="sym-1667840"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 34 · function

```
boost::histogram::detail::vector_impl::vector_impl(const allocator_type & a={})
```

AST · строки 34–34

```
34 Инициализирует — : T(a)
34 Пустое тело функции.
```

<a id="sym-1667841"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 35 · prototype

```
boost::histogram::detail::vector_impl::vector_impl(const vector_impl &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667842"></a>

## boost::histogram::detail::vector_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 36 · prototype

```
vector_impl & boost::histogram::detail::vector_impl::operator =(const vector_impl &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667843"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 37 · prototype

```
boost::histogram::detail::vector_impl::vector_impl(vector_impl &&)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667844"></a>

## boost::histogram::detail::vector_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 38 · prototype

```
vector_impl & boost::histogram::detail::vector_impl::operator =(vector_impl &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667845"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 40 · function

```
boost::histogram::detail::vector_impl::vector_impl(T && t)
```

AST · строки 40–40

```
40 Инициализирует — : T(std::move(t))
40 Пустое тело функции.
```

<a id="sym-1667846"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 41 · function

```
boost::histogram::detail::vector_impl::vector_impl(const T & t)
```

AST · строки 41–41

```
41 Инициализирует — : T(t)
41 Пустое тело функции.
```

<a id="sym-1667847"></a>

## boost::histogram::detail::vector_impl::vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 44 · function

```
boost::histogram::detail::vector_impl::vector_impl(const U & u,const allocator_type & a={})
```

AST · строки 44–45

```
45 Инициализирует — : T(std::begin(u), std::end(u), a)
45 Пустое тело функции.
```

<a id="sym-1667848"></a>

## boost::histogram::detail::vector_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 48 · function

```
vector_impl & boost::histogram::detail::vector_impl::operator =(const U & u)
```

Границы Ctags · строки 48–53

```
49 Вызывает T::resize(u.size())
50 Объявляет — auto it = T::begin();
51 Перебор — for (auto&& x : u)
51   Записывает в *it++ значение x
52 Возвращает *this
```

<a id="sym-1667849"></a>

## boost::histogram::detail::vector_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 55 · function

```
void boost::histogram::detail::vector_impl::reset(std::size_t n)
```

AST · строки 55–60

```
56 Операция — using value_type = typename T::value_type;
57 Объявляет — const auto old_size = T::size();
58 Вызывает T::resize(n, value_type())
59 Вызывает std::fill_n(T::begin(), (std::min)(n, old_size), value_type())
```

<a id="sym-1667850"></a>

## boost::histogram::detail::vector_impl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 63 · function

```
void boost::histogram::detail::vector_impl::serialize(Archive & ar,unsigned)
```

AST · строки 63–65

```
64 Операция — ar& make_nvp("vector", static_cast<T&>(*this))
```

<a id="sym-1667851"></a>

## boost::histogram::detail::array_impl::array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 73 · prototype

```
boost::histogram::detail::array_impl::array_impl()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667852"></a>

## boost::histogram::detail::array_impl::array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 74 · function

```
boost::histogram::detail::array_impl::array_impl(const array_impl & t)
```

AST · строки 74–74

```
74 Инициализирует — : T(t), size_(t.size_)
74 Пустое тело функции.
```

<a id="sym-1667853"></a>

## boost::histogram::detail::array_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 75 · function

```
array_impl & boost::histogram::detail::array_impl::operator =(const array_impl & t)
```

Границы Ctags · строки 75–79

```
76 Вызывает T::operator=(t)
77 Записывает в size_ значение t.size_
78 Возвращает *this
```

<a id="sym-1667854"></a>

## boost::histogram::detail::array_impl::array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 81 · function

```
boost::histogram::detail::array_impl::array_impl(T && t)
```

AST · строки 81–81

```
81 Инициализирует — : T(std::move(t))
81 Пустое тело функции.
```

<a id="sym-1667855"></a>

## boost::histogram::detail::array_impl::array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 82 · function

```
boost::histogram::detail::array_impl::array_impl(const T & t)
```

AST · строки 82–82

```
82 Инициализирует — : T(t)
82 Пустое тело функции.
```

<a id="sym-1667856"></a>

## boost::histogram::detail::array_impl::array_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 85 · function

```
boost::histogram::detail::array_impl::array_impl(const U & u)
```

AST · строки 85–89

```
85 Инициализирует — : size_(u.size())
86 Объявляет — using std::begin;
87 Объявляет — using std::end;
88 Вызывает std::copy(begin(u), end(u), this->begin())
```

<a id="sym-1667857"></a>

## boost::histogram::detail::array_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 92 · function

```
array_impl & boost::histogram::detail::array_impl::operator =(const U & u)
```

Границы Ctags · строки 92–100

```
93 Если (u.size() > T::max_size())
94   Вызывает BOOST_THROW_EXCEPTION(std::length_error("argument size exceeds maximum capacity"))
95 Записывает в size_ значение u.size()
96 Объявляет — using std::begin;
97 Объявляет — using std::end;
98 Вызывает std::copy(begin(u), end(u), T::begin())
99 Возвращает *this
```

<a id="sym-1667858"></a>

## boost::histogram::detail::array_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 102 · function

```
void boost::histogram::detail::array_impl::reset(std::size_t n)
```

AST · строки 102–108

```
103 Операция — using value_type = typename T::value_type;
104 Если (n > T::max_size())
105   Вызывает BOOST_THROW_EXCEPTION(std::length_error("argument size exceeds maximum capacity"))
106 Вызывает std::fill_n(T::begin(), n, value_type())
107 Записывает в size_ значение n
```

<a id="sym-1667859"></a>

## boost::histogram::detail::array_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 110 · function

```
T::iterator boost::histogram::detail::array_impl::end()
```

AST · строки 110–110

```
110 Возвращает T::begin() + size_
```

<a id="sym-1667860"></a>

## boost::histogram::detail::array_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 111 · function

```
T::const_iterator boost::histogram::detail::array_impl::end() const
```

AST · строки 111–111

```
111 Возвращает T::begin() + size_
```

<a id="sym-1667861"></a>

## boost::histogram::detail::array_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 113 · function

```
std::size_t boost::histogram::detail::array_impl::size() const
```

AST · строки 113–113

```
113 Возвращает size_
```

<a id="sym-1667862"></a>

## boost::histogram::detail::array_impl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 116 · function

```
void boost::histogram::detail::array_impl::serialize(Archive & ar,unsigned)
```

AST · строки 116–120

```
117 Операция — ar& make_nvp("size", size_)
118 Объявляет — auto w = detail::make_array_wrapper(T::data(), size_);
119 Операция — ar& make_nvp("array", w)
```

<a id="sym-1667863"></a>

## boost::histogram::detail::map_impl::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 141 · function

```
boost::histogram::detail::map_impl::reference::reference(map_impl * m,std::size_t i)
```

AST · строки 141–141

```
141 Инициализирует — : map(m), idx(i)
141 Пустое тело функции.
```

<a id="sym-1667864"></a>

## boost::histogram::detail::map_impl::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 143 · prototype

```
boost::histogram::detail::map_impl::reference::reference(const reference &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667865"></a>

## boost::histogram::detail::map_impl::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 144 · function

```
reference & boost::histogram::detail::map_impl::reference::operator =(const reference & o)
```

Границы Ctags · строки 144–147

```
145 Если (this != &o)
145   Записывает в operator значение (static_cast<const_reference>(o))
146 Возвращает *this
```

<a id="sym-1667866"></a>

## boost::histogram::detail::map_impl::reference::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 149 · function

```
boost::histogram::detail::map_impl::reference::operator const_reference() const
```

Границы Ctags с фрагментами · строки 149–151

```
150 Возвращает static_cast<const map_impl*>(map)->operator[](idx)
```

<a id="sym-1667867"></a>

## boost::histogram::detail::map_impl::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 153 · function

```
reference & boost::histogram::detail::map_impl::reference::operator =(const_reference u)
```

Границы Ctags · строки 153–165

```
154 Объявляет — auto it = map->find(idx);
155 Если (u == value_type{})
156   Если (it != static_cast<T*>(map)->end())
156     Вызывает map->erase(it)
157 Иначе
158   Если (it != static_cast<T*>(map)->end())
159     Записывает в it->second значение u
160   Иначе
161     Вызывает map->emplace(idx, u)
164 Возвращает *this
```

<a id="sym-1667868"></a>

## boost::histogram::detail::map_impl::reference::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 169 · function

```
reference & boost::histogram::detail::map_impl::reference::operator +=(const U & u)
```

Границы Ctags · строки 169–177

```
170 Объявляет — auto it = map->find(idx);
171 Если (it != static_cast<T*>(map)->end())
172   Обновляет it->second операцией += с u
173 Иначе
174   Вызывает map->emplace(idx, u)
176 Возвращает *this
```

<a id="sym-1667869"></a>

## boost::histogram::detail::map_impl::reference::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 181 · function

```
reference & boost::histogram::detail::map_impl::reference::operator -=(const U & u)
```

Границы Ctags · строки 181–189

```
182 Объявляет — auto it = map->find(idx);
183 Если (it != static_cast<T*>(map)->end())
184   Обновляет it->second операцией -= с u
185 Иначе
186   Вызывает map->emplace(idx, -u)
188 Возвращает *this
```

<a id="sym-1667870"></a>

## boost::histogram::detail::map_impl::reference::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 193 · function

```
reference & boost::histogram::detail::map_impl::reference::operator *=(const U & u)
```

Границы Ctags · строки 193–197

```
194 Объявляет — auto it = map->find(idx);
195 Если (it != static_cast<T*>(map)->end())
195   Обновляет it->second операцией *= с u
196 Возвращает *this
```

<a id="sym-1667871"></a>

## boost::histogram::detail::map_impl::reference::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 201 · function

```
reference & boost::histogram::detail::map_impl::reference::operator /=(const U & u)
```

Границы Ctags · строки 201–209

```
202 Объявляет — auto it = map->find(idx);
203 Если (it != static_cast<T*>(map)->end())
204   Обновляет it->second операцией /= с u
205 Иначе
205   Если (!(value_type{} / u == value_type{}))
206     Вызывает map->emplace(idx, value_type{} / u)
208 Возвращает *this
```

<a id="sym-1667872"></a>

## boost::histogram::detail::map_impl::reference::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 213 · function

```
reference boost::histogram::detail::map_impl::reference::operator ++()
```

AST · строки 213–223

```
214 Объявляет — auto it = map->find(idx);
215 Если (it != static_cast<T*>(map)->end())
216   Операция — ++it->second
217 Иначе
218   Объявляет — value_type tmp{};
219   Операция — ++tmp
220   Вызывает map->emplace(idx, tmp)
222 Возвращает *this
```

<a id="sym-1667873"></a>

## boost::histogram::detail::map_impl::reference::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 227 · function

```
value_type boost::histogram::detail::map_impl::reference::operator ++(int)
```

AST с фрагментами · строки 227–231

```
228 Объявляет — const value_type tmp = *this;
229 Фрагмент с неоднозначным синтаксисом — operator++()
229 Операция — ;
230 Возвращает tmp
```

<a id="sym-1667874"></a>

## boost::histogram::detail::map_impl::reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 234 · function

```
bool boost::histogram::detail::map_impl::reference::operator ==(const U & rhs) const
```

AST с фрагментами · строки 234–236

```
235 Возвращает operator const_reference() == rhs
```

<a id="sym-1667875"></a>

## boost::histogram::detail::map_impl::reference::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 239 · function

```
bool boost::histogram::detail::map_impl::reference::operator !=(const U & rhs) const
```

AST · строки 239–241

```
240 Возвращает !operator==(rhs)
```

<a id="sym-1667876"></a>

## boost::histogram::detail::map_impl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 244 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::detail::map_impl::operator <<(std::basic_ostream<CharT,Traits> & os,reference x)
```

AST · строки 244–248

```
246 Операция — os << static_cast<const_reference>(x)
247 Возвращает os
```

<a id="sym-1667877"></a>

## boost::histogram::detail::map_impl::reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 251 · function

```
decltype(std::declval<value_type> ()(args...)) boost::histogram::detail::map_impl::reference::operator ()(const Ts &...args)
```

AST · строки 251–253

```
252 Возвращает (*map)[idx](args...)
```

<a id="sym-1667878"></a>

## boost::histogram::detail::map_impl::iterator_t::iterator_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 262 · prototype

```
boost::histogram::detail::map_impl::iterator_t::iterator_t()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667879"></a>

## boost::histogram::detail::map_impl::iterator_t::iterator_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 265 · function

```
boost::histogram::detail::map_impl::iterator_t::iterator_t(const iterator_t<V,R,M> & it)
```

AST · строки 265–265

```
265 Инициализирует — : iterator_t(it.map_, it.base())
265 Пустое тело функции.
```

<a id="sym-1667880"></a>

## boost::histogram::detail::map_impl::iterator_t::iterator_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 266 · function

```
boost::histogram::detail::map_impl::iterator_t::iterator_t(MapPtr m,std::size_t i)
```

AST · строки 266–267

```
267 Инициализирует — : iterator_t::iterator_adaptor_(i), map_(m)
267 Пустое тело функции.
```

<a id="sym-1667881"></a>

## boost::histogram::detail::map_impl::iterator_t::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 269 · function

```
bool boost::histogram::detail::map_impl::iterator_t::equal(const iterator_t<V,R,M> & rhs) const
```

AST · строки 269–271

```
270 Возвращает map_ == rhs.map_ && iterator_t::base() == rhs.base()
```

<a id="sym-1667882"></a>

## boost::histogram::detail::map_impl::iterator_t::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 272 · function

```
Reference boost::histogram::detail::map_impl::iterator_t::operator *() const
```

AST · строки 272–272

```
272 Возвращает (*map_)[iterator_t::base()]
```

<a id="sym-1667883"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 281 · function

```
boost::histogram::detail::map_impl::map_impl(const allocator_type & a={})
```

AST · строки 281–281

```
281 Инициализирует — : T(a)
281 Пустое тело функции.
```

<a id="sym-1667884"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 283 · prototype

```
boost::histogram::detail::map_impl::map_impl(const map_impl &)
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667885"></a>

## boost::histogram::detail::map_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 284 · prototype

```
map_impl & boost::histogram::detail::map_impl::operator =(const map_impl &)
```

Явное объявление · строки 284–284

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667886"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 285 · prototype

```
boost::histogram::detail::map_impl::map_impl(map_impl &&)
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667887"></a>

## boost::histogram::detail::map_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 286 · prototype

```
map_impl & boost::histogram::detail::map_impl::operator =(map_impl &&)
```

Явное объявление · строки 286–286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667888"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 288 · function

```
boost::histogram::detail::map_impl::map_impl(const T & t)
```

AST · строки 288–288

```
288 Инициализирует — : T(t), size_(t.size())
288 Пустое тело функции.
```

<a id="sym-1667889"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 289 · function

```
boost::histogram::detail::map_impl::map_impl(T && t)
```

AST · строки 289–289

```
289 Инициализирует — : T(std::move(t)), size_(t.size())
289 Пустое тело функции.
```

<a id="sym-1667890"></a>

## boost::histogram::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 292 · function

```
boost::histogram::detail::map_impl::map_impl(const U & u,const allocator_type & a={})
```

AST · строки 292–296

```
292 Инициализирует — : T(a), size_(u.size())
293 Объявляет — using std::begin;
294 Объявляет — using std::end;
295 Вызывает std::copy(begin(u), end(u), this->begin())
```

<a id="sym-1667891"></a>

## boost::histogram::detail::map_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 299 · function

```
map_impl & boost::histogram::detail::map_impl::operator =(const U & u)
```

Границы Ctags · строки 299–308

```
300 Если (u.size() < size_)
301   Вызывает reset(u.size())
302 Иначе
303   Записывает в size_ значение u.size()
304 Объявляет — using std::begin;
305 Объявляет — using std::end;
306 Вызывает std::copy(begin(u), end(u), this->begin())
307 Возвращает *this
```

<a id="sym-1667892"></a>

## boost::histogram::detail::map_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 310 · function

```
void boost::histogram::detail::map_impl::reset(std::size_t n)
```

AST · строки 310–313

```
311 Вызывает T::clear()
312 Записывает в size_ значение n
```

<a id="sym-1667893"></a>

## boost::histogram::detail::map_impl::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 315 · function

```
reference boost::histogram::detail::map_impl::operator [](std::size_t i)
```

AST · строки 315–315

```
315 Возвращает {this, i}
```

<a id="sym-1667894"></a>

## boost::histogram::detail::map_impl::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 316 · function

```
const_reference boost::histogram::detail::map_impl::operator [](std::size_t i) const
```

AST · строки 316–321

```
317 Объявляет — auto it = T::find(i);
318 Объявляет — static const value_type null = value_type{};
319 Если (it == T::end())
319   Возвращает null
320 Возвращает it->second
```

<a id="sym-1667895"></a>

## boost::histogram::detail::map_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 323 · function

```
iterator boost::histogram::detail::map_impl::begin()
```

AST · строки 323–323

```
323 Возвращает {this, 0}
```

<a id="sym-1667896"></a>

## boost::histogram::detail::map_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 324 · function

```
iterator boost::histogram::detail::map_impl::end()
```

AST · строки 324–324

```
324 Возвращает {this, size_}
```

<a id="sym-1667897"></a>

## boost::histogram::detail::map_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 326 · function

```
const_iterator boost::histogram::detail::map_impl::begin() const
```

AST · строки 326–326

```
326 Возвращает {this, 0}
```

<a id="sym-1667898"></a>

## boost::histogram::detail::map_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 327 · function

```
const_iterator boost::histogram::detail::map_impl::end() const
```

AST · строки 327–327

```
327 Возвращает {this, size_}
```

<a id="sym-1667899"></a>

## boost::histogram::detail::map_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 329 · function

```
std::size_t boost::histogram::detail::map_impl::size() const
```

AST · строки 329–329

```
329 Возвращает size_
```

<a id="sym-1667900"></a>

## boost::histogram::detail::map_impl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 332 · function

```
void boost::histogram::detail::map_impl::serialize(Archive & ar,unsigned)
```

AST · строки 332–335

```
333 Операция — ar& make_nvp("size", size_)
334 Операция — ar& make_nvp("map", static_cast<T&>(*this))
```

<a id="sym-1667901"></a>

## boost::histogram::storage_adaptor::storage_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 362 · prototype

```
boost::histogram::storage_adaptor::storage_adaptor(storage_adaptor &&)
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667902"></a>

## boost::histogram::storage_adaptor::storage_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 363 · prototype

```
boost::histogram::storage_adaptor::storage_adaptor(const storage_adaptor &)
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667903"></a>

## boost::histogram::storage_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 364 · prototype

```
storage_adaptor & boost::histogram::storage_adaptor::operator =(storage_adaptor &&)
```

Явное объявление · строки 364–364

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667904"></a>

## boost::histogram::storage_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 365 · prototype

```
storage_adaptor & boost::histogram::storage_adaptor::operator =(const storage_adaptor &)
```

Явное объявление · строки 365–365

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667905"></a>

## boost::histogram::storage_adaptor::storage_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 369 · function

```
boost::histogram::storage_adaptor::storage_adaptor(Ts &&...ts)
```

AST · строки 369–369

```
369 Инициализирует — : impl_type(std::forward<Ts>(ts)...)
369 Пустое тело функции.
```

<a id="sym-1667906"></a>

## boost::histogram::storage_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 373 · function

```
storage_adaptor & boost::histogram::storage_adaptor::operator =(U && u)
```

Границы Ctags · строки 373–376

```
374 Вызывает impl_type::operator=(std::forward<U>(u))
375 Возвращает *this
```

<a id="sym-1667907"></a>

## boost::histogram::storage_adaptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 379 · function

```
bool boost::histogram::storage_adaptor::operator ==(const U & u) const
```

AST · строки 379–383

```
380 Объявляет — using std::begin;
381 Объявляет — using std::end;
382 Возвращает std::equal(this->begin(), this->end(), begin(u), end(u), detail::safe_equal{})
```

<a id="sym-1667908"></a>

## boost::histogram::storage_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/storage_adaptor.hpp, строка 386 · function

```
void boost::histogram::storage_adaptor::serialize(Archive & ar,unsigned)
```

AST · строки 386–388

```
387 Операция — ar& make_nvp("impl", static_cast<impl_type&>(*this))
```

<a id="sym-1667909"></a>

## boost::histogram::detail::construct_guard::construct_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 55 · function

```
boost::histogram::detail::construct_guard::construct_guard(Allocator & a,pointer p,std::size_t n)
```

AST · строки 55–56

```
56 Инициализирует — : a_(a), p_(p), n_(n)
56 Пустое тело функции.
```

<a id="sym-1667910"></a>

## boost::histogram::detail::construct_guard::~construct_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 58 · function

```
boost::histogram::detail::construct_guard::~construct_guard()
```

AST · строки 58–60

```
59 Если (p_)
59   Вызывает a_.deallocate(p_, n_)
```

<a id="sym-1667911"></a>

## boost::histogram::detail::construct_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 62 · function

```
void boost::histogram::detail::construct_guard::release()
```

AST · строки 62–62

```
62 Записывает в p_ значение pointer()
```

<a id="sym-1667912"></a>

## boost::histogram::detail::construct_guard::construct_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 64 · prototype

```
boost::histogram::detail::construct_guard::construct_guard(const construct_guard &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1667913"></a>

## boost::histogram::detail::construct_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 65 · prototype

```
construct_guard & boost::histogram::detail::construct_guard::operator =(const construct_guard &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1667914"></a>

## boost::histogram::detail::buffer_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 74 · function

```
void * boost::histogram::detail::buffer_create(Allocator & a,std::size_t n)
```

AST · строки 74–82

```
75 Объявляет — auto ptr = a.allocate(n);
76 Операция — static_assert(std::is_trivially_copyable<decltype(ptr)>::value, "ptr must be trivially copyable");
78 Объявляет — construct_guard<Allocator> guard(a, ptr, n);
79 Вызывает boost::alloc_construct_n(a, ptr, n)
80 Вызывает guard.release()
81 Возвращает static_cast<void*>(ptr)
```

<a id="sym-1667915"></a>

## boost::histogram::detail::buffer_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 85 · function

```
auto boost::histogram::detail::buffer_create(Allocator & a,std::size_t n,Iterator iter)
```

AST · строки 85–102

```
86 Вызывает assert(n > 0u)
87 Объявляет — auto ptr = a.allocate(n);
88 Операция — static_assert(std::is_trivially_copyable<decltype(ptr)>::value, "ptr must be trivially copyable");
90 Объявляет — construct_guard<Allocator> guard(a, ptr, n);
91 Операция — using T = typename std::allocator_traits<Allocator>::value_type;
92 Операция — struct casting_iterator { void operator++() noexcept { ++iter_; } T operator*() noexcept { return static_cast<T>(*iter_); } // silence conversion warnings Iterator iter_; }
99 Вызывает boost::alloc_construct_n(a, ptr, n, casting_iterator{iter})
100 Вызывает guard.release()
101 Возвращает ptr
```

<a id="sym-1667916"></a>

## boost::histogram::detail::buffer_create::casting_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 93 · function

```
void boost::histogram::detail::buffer_create::casting_iterator::operator ++()
```

AST · строки 93–93

```
93 Операция — ++iter_
```

<a id="sym-1667917"></a>

## boost::histogram::detail::buffer_create::casting_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 94 · function

```
T boost::histogram::detail::buffer_create::casting_iterator::operator *()
```

AST · строки 94–96

```
95 Возвращает static_cast<T>(*iter_)
```

<a id="sym-1667918"></a>

## boost::histogram::detail::buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 105 · function

```
void boost::histogram::detail::buffer_destroy(Allocator & a,typename std::allocator_traits<Allocator>::pointer p,std::size_t n)
```

AST · строки 105–111

```
107 Вызывает assert(p)
108 Вызывает assert(n > 0u)
109 Вызывает boost::alloc_destroy_n(a, p, n)
110 Вызывает a.deallocate(p, n)
```

<a id="sym-1667919"></a>

## boost::histogram::unlimited_storage::buffer_type::type_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 153 · function

```
unsigned boost::histogram::unlimited_storage::buffer_type::type_index()
```

AST · строки 153–155

```
154 Возвращает static_cast<unsigned>(mp11::mp_find<types, T>::value)
```

<a id="sym-1667920"></a>

## boost::histogram::unlimited_storage::buffer_type::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 158 · function

```
decltype(auto) boost::histogram::unlimited_storage::buffer_type::visit(F && f,Ts &&...ts) const
```

AST · строки 158–171

```
160 Если (type == type_index<U8>())
161   Возвращает f(static_cast<U8*>(ptr), std::forward<Ts>(ts)...)
162 Если (type == type_index<U16>())
163   Возвращает f(static_cast<U16*>(ptr), std::forward<Ts>(ts)...)
164 Если (type == type_index<U32>())
165   Возвращает f(static_cast<U32*>(ptr), std::forward<Ts>(ts)...)
166 Если (type == type_index<U64>())
167   Возвращает f(static_cast<U64*>(ptr), std::forward<Ts>(ts)...)
168 Если (type == type_index<large_int>())
169   Возвращает f(static_cast<large_int*>(ptr), std::forward<Ts>(ts)...)
170 Возвращает f(static_cast<double*>(ptr), std::forward<Ts>(ts)...)
```

<a id="sym-1667921"></a>

## boost::histogram::unlimited_storage::buffer_type::buffer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 173 · function

```
boost::histogram::unlimited_storage::buffer_type::buffer_type(const allocator_type & a={})
```

AST · строки 173–173

```
173 Инициализирует — : alloc(a)
173 Пустое тело функции.
```

<a id="sym-1667922"></a>

## boost::histogram::unlimited_storage::buffer_type::buffer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 175 · function

```
boost::histogram::unlimited_storage::buffer_type::buffer_type(buffer_type && o)
```

AST · строки 175–179

```
176 Инициализирует — : alloc(std::move(o.alloc)) , size(boost::exchange(o.size, 0)) , type(boost::exchange(o.type, 0)) , ptr(boost::exchange(o.ptr, nullptr))
179 Пустое тело функции.
```

<a id="sym-1667923"></a>

## boost::histogram::unlimited_storage::buffer_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 181 · function

```
buffer_type & boost::histogram::unlimited_storage::buffer_type::operator =(buffer_type && o)
```

Границы Ctags · строки 181–188

```
182 Объявляет — using std::swap;
183 Вызывает swap(alloc, o.alloc)
184 Вызывает swap(size, o.size)
185 Вызывает swap(type, o.type)
186 Вызывает swap(ptr, o.ptr)
187 Возвращает *this
```

<a id="sym-1667924"></a>

## boost::histogram::unlimited_storage::buffer_type::buffer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 190 · function

```
boost::histogram::unlimited_storage::buffer_type::buffer_type(const buffer_type & x)
```

AST · строки 190–195

```
190 Инициализирует — : alloc(x.alloc)
191 Вызывает x.visit([this, n = x.size](const auto* xp) { using T = std::decay_t<decltype(*xp)>; this->template make<T>(n, xp); })
```

<a id="sym-1667925"></a>

## boost::histogram::unlimited_storage::buffer_type::buffer_type::__anon4ac4d23c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 191 · function

```
boost::histogram::unlimited_storage::buffer_type::buffer_type::__anon4ac4d23c0102(const auto* xp)
```

Лямбда AST · строки 191–194

```
191 Захват лямбды — [this, n = x.size]
192 Операция — using T = std::decay_t<decltype(*xp)>;
193 Вызывает this->template make<T>(n, xp)
```

<a id="sym-1667926"></a>

## boost::histogram::unlimited_storage::buffer_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 197 · function

```
buffer_type & boost::histogram::unlimited_storage::buffer_type::operator =(const buffer_type & o)
```

Границы Ctags · строки 197–200

```
198 Записывает в *this значение buffer_type(o)
199 Возвращает *this
```

<a id="sym-1667927"></a>

## boost::histogram::unlimited_storage::buffer_type::~buffer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 202 · function

```
boost::histogram::unlimited_storage::buffer_type::~buffer_type()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает destroy()
```

<a id="sym-1667928"></a>

## boost::histogram::unlimited_storage::buffer_type::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 204 · function

```
void boost::histogram::unlimited_storage::buffer_type::destroy()
```

AST · строки 204–217

```
205 Вызывает assert((ptr == nullptr) == (size == 0))
206 Если (ptr == nullptr)
206   Завершает вызов без значения
207 Вызывает visit([this](auto* p) { using T = std::decay_t<decltype(*p)>; using alloc_type = typename std::allocator_traits<allocator_type>::template rebind_alloc<T>; alloc_type a(alloc); // rebind allocator detail::buffer_destroy(a, p, this->size); })
214 Записывает в size значение 0
215 Записывает в type значение 0
216 Записывает в ptr значение nullptr
```

<a id="sym-1667929"></a>

## boost::histogram::unlimited_storage::buffer_type::destroy::__anon4ac4d23c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 207 · function

```
boost::histogram::unlimited_storage::buffer_type::destroy::__anon4ac4d23c0202(auto* p)
```

Лямбда AST · строки 207–213

```
207 Захват лямбды — [this]
208 Операция — using T = std::decay_t<decltype(*p)>;
209 Операция — using alloc_type = typename std::allocator_traits<allocator_type>::template rebind_alloc<T>;
211 Объявляет — alloc_type a(alloc);
212 Вызывает detail::buffer_destroy(a, p, this->size)
```

<a id="sym-1667930"></a>

## boost::histogram::unlimited_storage::buffer_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 220 · function

```
void boost::histogram::unlimited_storage::buffer_type::make(std::size_t n)
```

AST · строки 220–232

```
222 Вызывает destroy()
223 Если (n > 0)
225   Операция — using alloc_type = typename std::allocator_traits<allocator_type>::template rebind_alloc<T>;
227   Объявляет — alloc_type a(alloc);
228   Записывает в ptr значение detail::buffer_create(a, n)
230 Записывает в size значение n
231 Записывает в type значение type_index<T>()
```

<a id="sym-1667931"></a>

## boost::histogram::unlimited_storage::buffer_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 235 · function

```
void boost::histogram::unlimited_storage::buffer_type::make(std::size_t n,U iter)
```

AST · строки 235–250

```
237 Объявляет — void* new_ptr = nullptr;
238 Объявляет — const auto new_type = type_index<T>();
239 Если (n > 0)
241   Операция — using alloc_type = typename std::allocator_traits<allocator_type>::template rebind_alloc<T>;
243   Объявляет — alloc_type a(alloc);
244   Записывает в new_ptr значение detail::buffer_create(a, n, iter)
246 Вызывает destroy()
247 Записывает в size значение n
248 Записывает в type значение new_type
249 Записывает в ptr значение new_ptr
```

<a id="sym-1667932"></a>

## boost::histogram::unlimited_storage::const_reference::const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 264 · function

```
boost::histogram::unlimited_storage::const_reference::const_reference(buffer_type & b,std::size_t i)
```

AST · строки 264–266

```
264 Инициализирует — : bref_(b), idx_(i)
265 Вызывает assert(idx_ < bref_.size)
```

<a id="sym-1667933"></a>

## boost::histogram::unlimited_storage::const_reference::const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 268 · prototype

```
boost::histogram::unlimited_storage::const_reference::const_reference(const const_reference &)
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667934"></a>

## boost::histogram::unlimited_storage::const_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 271 · prototype

```
const_reference & boost::histogram::unlimited_storage::const_reference::operator =(const const_reference &)
```

Явное объявление · строки 271–271

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1667935"></a>

## boost::histogram::unlimited_storage::const_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 272 · prototype

```
const_reference & boost::histogram::unlimited_storage::const_reference::operator =(const_reference &&)
```

Явное объявление · строки 272–272

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1667936"></a>

## boost::histogram::unlimited_storage::const_reference::operator double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 274 · function

```
boost::histogram::unlimited_storage::const_reference::operator double() const
```

Границы Ctags · строки 274–277

```
275 Возвращает bref_.visit( [this](const auto* p) { return static_cast<double>(p[this->idx_]); })
```

<a id="sym-1667937"></a>

## boost::histogram::unlimited_storage::const_reference::operator double::__anon4ac4d23c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 276 · function

```
boost::histogram::unlimited_storage::const_reference::operator double::__anon4ac4d23c0302(const auto* p)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this]
276 Возвращает static_cast<double>(p[this->idx_])
```

<a id="sym-1667938"></a>

## boost::histogram::unlimited_storage::const_reference::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 279 · function

```
bool boost::histogram::unlimited_storage::const_reference::operator <(const const_reference & o) const
```

AST · строки 279–281

```
280 Возвращает apply_binary<detail::safe_less>(o)
```

<a id="sym-1667939"></a>

## boost::histogram::unlimited_storage::const_reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 283 · function

```
bool boost::histogram::unlimited_storage::const_reference::operator ==(const const_reference & o) const
```

AST · строки 283–285

```
284 Возвращает apply_binary<detail::safe_equal>(o)
```

<a id="sym-1667940"></a>

## boost::histogram::unlimited_storage::const_reference::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 288 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::const_reference::operator <(const U & o) const
```

AST · строки 288–290

```
289 Возвращает apply_binary<detail::safe_less>(o)
```

<a id="sym-1667941"></a>

## boost::histogram::unlimited_storage::const_reference::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 293 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::const_reference::operator >(const U & o) const
```

AST · строки 293–295

```
294 Возвращает apply_binary<detail::safe_greater>(o)
```

<a id="sym-1667942"></a>

## boost::histogram::unlimited_storage::const_reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 298 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::const_reference::operator ==(const U & o) const
```

AST · строки 298–300

```
299 Возвращает apply_binary<detail::safe_equal>(o)
```

<a id="sym-1667943"></a>

## boost::histogram::unlimited_storage::const_reference::apply_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 304 · function

```
bool boost::histogram::unlimited_storage::const_reference::apply_binary(const const_reference & x) const
```

AST · строки 304–308

```
305 Возвращает x.bref_.visit([this, ix = x.idx_](const auto* xp) { return this->apply_binary<Binary>(xp[ix]); })
```

<a id="sym-1667944"></a>

## boost::histogram::unlimited_storage::const_reference::apply_binary::__anon4ac4d23c0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 305 · function

```
boost::histogram::unlimited_storage::const_reference::apply_binary::__anon4ac4d23c0402(const auto* xp)
```

Лямбда AST · строки 305–307

```
305 Захват лямбды — [this, ix = x.idx_]
306 Возвращает this->apply_binary<Binary>(xp[ix])
```

<a id="sym-1667945"></a>

## boost::histogram::unlimited_storage::const_reference::apply_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 311 · function

```
bool boost::histogram::unlimited_storage::const_reference::apply_binary(const U & x) const
```

AST · строки 311–313

```
312 Возвращает bref_.visit([i = idx_, &x](const auto* p) { return Binary()(p[i], x); })
```

<a id="sym-1667946"></a>

## boost::histogram::unlimited_storage::const_reference::apply_binary::__anon4ac4d23c0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 312 · function

```
boost::histogram::unlimited_storage::const_reference::apply_binary::__anon4ac4d23c0502(const auto* p)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [i = idx_, &x]
312 Возвращает Binary()(p[i], x)
```

<a id="sym-1667947"></a>

## boost::histogram::unlimited_storage::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 325 · function

```
boost::histogram::unlimited_storage::reference::reference(buffer_type & b,std::size_t i)
```

AST · строки 325–325

```
325 Инициализирует — : const_reference(b, i)
325 Пустое тело функции.
```

<a id="sym-1667948"></a>

## boost::histogram::unlimited_storage::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 328 · prototype

```
boost::histogram::unlimited_storage::reference::reference(const reference & x)
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667949"></a>

## boost::histogram::unlimited_storage::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 331 · function

```
reference & boost::histogram::unlimited_storage::reference::operator =(const reference & x)
```

Границы Ctags · строки 331–333

```
332 Возвращает operator=(static_cast<const_reference>(x))
```

<a id="sym-1667950"></a>

## boost::histogram::unlimited_storage::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 336 · function

```
reference & boost::histogram::unlimited_storage::reference::operator =(const const_reference & x)
```

Границы Ctags с фрагментами · строки 336–340

```
338 Вызывает x.bref_.visit([this, ix = x.idx_](const auto* xp) { this->operator=(xp[ix]); })
339 Возвращает *this
```

<a id="sym-1667951"></a>

## boost::histogram::unlimited_storage::reference::operator =::__anon4ac4d23c0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 338 · function

```
boost::histogram::unlimited_storage::reference::operator =::__anon4ac4d23c0602(const auto* xp)
```

Лямбда AST с фрагментами · строки 338–338

```
338 Захват лямбды — [this, ix = x.idx_]
338 Вызывает this->operator=(xp[ix])
```

<a id="sym-1667952"></a>

## boost::histogram::unlimited_storage::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 343 · function

```
detail::if_arithmetic_or_large_int<U,reference &> boost::histogram::unlimited_storage::reference::operator =(const U & x)
```

AST с фрагментами · строки 343–350

```
344 Вызывает this->bref_.visit([this, &x](auto* p) { // gcc-8 optimizes the expression `p[this->idx_] = 0` away even at -O0, // so we merge it into the next line which is properly counted adder()((p[this->idx_] = 0, p), this->bref_, this->idx_, x); })
349 Возвращает *this
```

<a id="sym-1667953"></a>

## boost::histogram::unlimited_storage::reference::operator =::__anon4ac4d23c0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 344 · function

```
boost::histogram::unlimited_storage::reference::operator =::__anon4ac4d23c0702(auto* p)
```

Лямбда AST с фрагментами · строки 344–348

```
344 Захват лямбды — [this, &x]
347 Операция — adder()((p[this->idx_] = 0, p), this->bref_, this->idx_, x
```

<a id="sym-1667954"></a>

## boost::histogram::unlimited_storage::reference::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 352 · function

```
bool boost::histogram::unlimited_storage::reference::operator <(const reference & o) const
```

AST · строки 352–354

```
353 Возвращает const_reference::operator<(o)
```

<a id="sym-1667955"></a>

## boost::histogram::unlimited_storage::reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 356 · function

```
bool boost::histogram::unlimited_storage::reference::operator ==(const reference & o) const
```

AST · строки 356–358

```
357 Возвращает const_reference::operator==(o)
```

<a id="sym-1667956"></a>

## boost::histogram::unlimited_storage::reference::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 361 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::reference::operator <(const U & o) const
```

AST · строки 361–363

```
362 Возвращает const_reference::operator<(o)
```

<a id="sym-1667957"></a>

## boost::histogram::unlimited_storage::reference::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 366 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::reference::operator >(const U & o) const
```

AST · строки 366–368

```
367 Возвращает const_reference::operator>(o)
```

<a id="sym-1667958"></a>

## boost::histogram::unlimited_storage::reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 371 · function

```
detail::if_arithmetic_or_large_int<U,bool> boost::histogram::unlimited_storage::reference::operator ==(const U & o) const
```

AST · строки 371–373

```
372 Возвращает const_reference::operator==(o)
```

<a id="sym-1667959"></a>

## boost::histogram::unlimited_storage::reference::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 375 · function

```
reference & boost::histogram::unlimited_storage::reference::operator +=(const const_reference & x)
```

Границы Ctags с фрагментами · строки 375–378

```
376 Вызывает x.bref_.visit([this, ix = x.idx_](const auto* xp) { this->operator+=(xp[ix]); })
377 Возвращает *this
```

<a id="sym-1667960"></a>

## boost::histogram::unlimited_storage::reference::operator +=::__anon4ac4d23c0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 376 · function

```
boost::histogram::unlimited_storage::reference::operator +=::__anon4ac4d23c0802(const auto* xp)
```

Лямбда AST с фрагментами · строки 376–376

```
376 Захват лямбды — [this, ix = x.idx_]
376 Вызывает this->operator+=(xp[ix])
```

<a id="sym-1667961"></a>

## boost::histogram::unlimited_storage::reference::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 381 · function

```
detail::if_arithmetic_or_large_int<U,reference &> boost::histogram::unlimited_storage::reference::operator +=(const U & x)
```

AST · строки 381–384

```
382 Вызывает this->bref_.visit(adder(), this->bref_, this->idx_, x)
383 Возвращает *this
```

<a id="sym-1667962"></a>

## boost::histogram::unlimited_storage::reference::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 386 · function

```
reference & boost::histogram::unlimited_storage::reference::operator -=(const double x)
```

Границы Ctags · строки 386–386

```
386 Возвращает operator+=(-x)
```

<a id="sym-1667963"></a>

## boost::histogram::unlimited_storage::reference::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 388 · function

```
reference & boost::histogram::unlimited_storage::reference::operator *=(const double x)
```

Границы Ctags · строки 388–391

```
389 Вызывает this->bref_.visit(multiplier(), this->bref_, this->idx_, x)
390 Возвращает *this
```

<a id="sym-1667964"></a>

## boost::histogram::unlimited_storage::reference::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 393 · function

```
reference & boost::histogram::unlimited_storage::reference::operator /=(const double x)
```

Границы Ctags · строки 393–393

```
393 Возвращает operator*=(1.0 / x)
```

<a id="sym-1667965"></a>

## boost::histogram::unlimited_storage::reference::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 395 · function

```
reference & boost::histogram::unlimited_storage::reference::operator ++()
```

Границы Ctags · строки 395–398

```
396 Вызывает this->bref_.visit(incrementor(), this->bref_, this->idx_)
397 Возвращает *this
```

<a id="sym-1667966"></a>

## boost::histogram::unlimited_storage::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 406 · prototype

```
boost::histogram::unlimited_storage::iterator_impl::iterator_impl()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667967"></a>

## boost::histogram::unlimited_storage::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 408 · function

```
boost::histogram::unlimited_storage::iterator_impl::iterator_impl(const iterator_impl<V,R> & it)
```

AST · строки 408–409

```
409 Инициализирует — : iterator_impl::iterator_adaptor_(it.base()), buffer_(it.buffer_)
409 Пустое тело функции.
```

<a id="sym-1667968"></a>

## boost::histogram::unlimited_storage::iterator_impl::iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 410 · function

```
boost::histogram::unlimited_storage::iterator_impl::iterator_impl(buffer_type * b,std::size_t i)
```

AST · строки 410–411

```
411 Инициализирует — : iterator_impl::iterator_adaptor_(i), buffer_(b)
411 Пустое тело функции.
```

<a id="sym-1667969"></a>

## boost::histogram::unlimited_storage::iterator_impl::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 413 · function

```
Reference boost::histogram::unlimited_storage::iterator_impl::operator *() const
```

AST · строки 413–413

```
413 Возвращает {*buffer_, this->base()}
```

<a id="sym-1667970"></a>

## boost::histogram::unlimited_storage::unlimited_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 426 · function

```
boost::histogram::unlimited_storage::unlimited_storage(const allocator_type & a={})
```

AST · строки 426–426

```
426 Инициализирует — : buffer_(a)
426 Пустое тело функции.
```

<a id="sym-1667971"></a>

## boost::histogram::unlimited_storage::unlimited_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 427 · prototype

```
boost::histogram::unlimited_storage::unlimited_storage(const unlimited_storage &)
```

Явное объявление · строки 427–427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667972"></a>

## boost::histogram::unlimited_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 428 · prototype

```
unlimited_storage & boost::histogram::unlimited_storage::operator =(const unlimited_storage &)
```

Явное объявление · строки 428–428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667973"></a>

## boost::histogram::unlimited_storage::unlimited_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 429 · prototype

```
boost::histogram::unlimited_storage::unlimited_storage(unlimited_storage &&)
```

Явное объявление · строки 429–429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1667974"></a>

## boost::histogram::unlimited_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 430 · prototype

```
unlimited_storage & boost::histogram::unlimited_storage::operator =(unlimited_storage &&)
```

Явное объявление · строки 430–430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1667975"></a>

## boost::histogram::unlimited_storage::unlimited_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 437 · function

```
boost::histogram::unlimited_storage::unlimited_storage(const Iterable & s)
```

AST · строки 437–451

```
438 Объявляет — using std::begin;
439 Объявляет — using std::end;
440 Объявляет — auto s_begin = begin(s);
441 Объявляет — auto s_end = end(s);
442 Операция — using V = typename std::iterator_traits<decltype(begin(s))>::value_type;
444 Объявляет — auto ti = buffer_type::template type_index<V>();
445 Объявляет — auto nt = mp11::mp_size<typename buffer_type::types>::value;
446 Объявляет — const std::size_t size = static_cast<std::size_t>(std::distance(s_begin, s_end));
447 Если (ti < nt)
448   Вызывает buffer_.template make<V>(size, s_begin)
449 Иначе
450   Вызывает buffer_.template make<double>(size, s_begin)
```

<a id="sym-1667976"></a>

## boost::histogram::unlimited_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 454 · function

```
unlimited_storage & boost::histogram::unlimited_storage::operator =(const Iterable & s)
```

Границы Ctags · строки 454–457

```
455 Записывает в *this значение unlimited_storage(s)
456 Возвращает *this
```

<a id="sym-1667977"></a>

## boost::histogram::unlimited_storage::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 459 · function

```
allocator_type boost::histogram::unlimited_storage::get_allocator() const
```

AST · строки 459–459

```
459 Возвращает buffer_.alloc
```

<a id="sym-1667978"></a>

## boost::histogram::unlimited_storage::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 461 · function

```
void boost::histogram::unlimited_storage::reset(std::size_t n)
```

AST · строки 461–461

```
461 Вызывает buffer_.template make<U8>(n)
```

<a id="sym-1667979"></a>

## boost::histogram::unlimited_storage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 463 · function

```
std::size_t boost::histogram::unlimited_storage::size() const
```

AST · строки 463–463

```
463 Возвращает buffer_.size
```

<a id="sym-1667980"></a>

## boost::histogram::unlimited_storage::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 465 · function

```
reference boost::histogram::unlimited_storage::operator [](std::size_t i)
```

AST · строки 465–465

```
465 Возвращает {buffer_, i}
```

<a id="sym-1667981"></a>

## boost::histogram::unlimited_storage::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 466 · function

```
const_reference boost::histogram::unlimited_storage::operator [](std::size_t i) const
```

AST · строки 466–466

```
466 Возвращает {buffer_, i}
```

<a id="sym-1667982"></a>

## boost::histogram::unlimited_storage::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 468 · function

```
bool boost::histogram::unlimited_storage::operator ==(const unlimited_storage & x) const
```

AST · строки 468–475

```
469 Если (size() != x.size())
469   Возвращает false
470 Возвращает buffer_.visit([&x](const auto* p) { return x.buffer_.visit([p, n = x.size()](const auto* xp) { return std::equal(p, p + n, xp, detail::safe_equal{}); }); })
```

<a id="sym-1667983"></a>

## boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 470 · function

```
boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0902(const auto* p)
```

Лямбда AST · строки 470–474

```
470 Захват лямбды — [&x]
471 Возвращает x.buffer_.visit([p, n = x.size()](const auto* xp) { return std::equal(p, p + n, xp, detail::safe_equal{}); })
```

<a id="sym-1667984"></a>

## boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0902::__anon4ac4d23c0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 471 · function

```
boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0902::__anon4ac4d23c0a02(const auto* xp)
```

Лямбда AST · строки 471–473

```
471 Захват лямбды — [p, n = x.size()]
472 Возвращает std::equal(p, p + n, xp, detail::safe_equal{})
```

<a id="sym-1667985"></a>

## boost::histogram::unlimited_storage::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 478 · function

```
bool boost::histogram::unlimited_storage::operator ==(const Iterable & iterable) const
```

AST · строки 478–484

```
479 Если (size() != iterable.size())
479   Возвращает false
480 Возвращает buffer_.visit([&iterable](const auto* p) { return std::equal(p, p + iterable.size(), std::begin(iterable), detail::safe_equal{}); })
```

<a id="sym-1667986"></a>

## boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 480 · function

```
boost::histogram::unlimited_storage::operator ==::__anon4ac4d23c0b02(const auto* p)
```

Лямбда AST · строки 480–483

```
480 Захват лямбды — [&iterable]
481 Возвращает std::equal(p, p + iterable.size(), std::begin(iterable), detail::safe_equal{})
```

<a id="sym-1667987"></a>

## boost::histogram::unlimited_storage::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 486 · function

```
unlimited_storage & boost::histogram::unlimited_storage::operator *=(const double x)
```

Границы Ctags · строки 486–489

```
487 Вызывает buffer_.visit(multiplier(), buffer_, x)
488 Возвращает *this
```

<a id="sym-1667988"></a>

## boost::histogram::unlimited_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 491 · function

```
iterator boost::histogram::unlimited_storage::begin()
```

AST · строки 491–491

```
491 Возвращает {&buffer_, 0}
```

<a id="sym-1667989"></a>

## boost::histogram::unlimited_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 492 · function

```
iterator boost::histogram::unlimited_storage::end()
```

AST · строки 492–492

```
492 Возвращает {&buffer_, size()}
```

<a id="sym-1667990"></a>

## boost::histogram::unlimited_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 493 · function

```
const_iterator boost::histogram::unlimited_storage::begin() const
```

AST · строки 493–493

```
493 Возвращает {&buffer_, 0}
```

<a id="sym-1667991"></a>

## boost::histogram::unlimited_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 494 · function

```
const_iterator boost::histogram::unlimited_storage::end() const
```

AST · строки 494–494

```
494 Возвращает {&buffer_, size()}
```

<a id="sym-1667992"></a>

## boost::histogram::unlimited_storage::unlimited_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 498 · function

```
boost::histogram::unlimited_storage::unlimited_storage(std::size_t s,const T * p,const allocator_type & a={})
```

AST · строки 498–501

```
499 Инициализирует — : buffer_(std::move(a))
500 Вызывает buffer_.template make<T>(s, p)
```

<a id="sym-1667993"></a>

## boost::histogram::unlimited_storage::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 504 · function

```
void boost::histogram::unlimited_storage::serialize(Archive & ar,unsigned)
```

AST · строки 504–523

```
505 Если (Archive::is_loading::value)
506   Объявляет — buffer_type tmp(buffer_.alloc);
507   Объявляет — std::size_t size;
508   Операция — ar& make_nvp("type", tmp.type)
509   Операция — ar& make_nvp("size", size)
510   Вызывает tmp.visit([this, size](auto* tp) { assert(tp == nullptr); using T = std::decay_t<decltype(*tp)>; buffer_.template make<T>(size); })
515 Иначе
516   Операция — ar& make_nvp("type", buffer_.type)
517   Операция — ar& make_nvp("size", buffer_.size)
519 Вызывает buffer_.visit([this, &ar](auto* tp) { auto w = detail::make_array_wrapper(tp, this->buffer_.size); ar& make_nvp("buffer", w); })
```

<a id="sym-1667994"></a>

## boost::histogram::unlimited_storage::serialize::__anon4ac4d23c0c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 510 · function

```
boost::histogram::unlimited_storage::serialize::__anon4ac4d23c0c02(auto* tp)
```

Лямбда AST · строки 510–514

```
510 Захват лямбды — [this, size]
511 Вызывает assert(tp == nullptr)
512 Операция — using T = std::decay_t<decltype(*tp)>;
513 Вызывает buffer_.template make<T>(size)
```

<a id="sym-1667995"></a>

## boost::histogram::unlimited_storage::serialize::__anon4ac4d23c0d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 519 · function

```
boost::histogram::unlimited_storage::serialize::__anon4ac4d23c0d02(auto* tp)
```

Лямбда AST · строки 519–522

```
519 Захват лямбды — [this, &ar]
520 Объявляет — auto w = detail::make_array_wrapper(tp, this->buffer_.size);
521 Операция — ar& make_nvp("buffer", w)
```

<a id="sym-1667996"></a>

## boost::histogram::unlimited_storage::incrementor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 528 · function

```
void boost::histogram::unlimited_storage::incrementor::operator ()(T * tp,buffer_type & b,std::size_t i)
```

AST · строки 528–535

```
529 Вызывает assert(tp && i < b.size)
530 Если (!detail::safe_increment(tp[i]))
531   Операция — using U = detail::next_type<typename buffer_type::types, T>;
532   Вызывает b.template make<U>(b.size, tp)
533   Операция — ++static_cast<U*>(b.ptr)[i]
```

<a id="sym-1667997"></a>

## boost::histogram::unlimited_storage::incrementor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 537 · function

```
void boost::histogram::unlimited_storage::incrementor::operator ()(large_int * tp,buffer_type &,std::size_t i)
```

AST · строки 537–537

```
537 Операция — ++tp[i]
```

<a id="sym-1667998"></a>

## boost::histogram::unlimited_storage::incrementor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 539 · function

```
void boost::histogram::unlimited_storage::incrementor::operator ()(double * tp,buffer_type &,std::size_t i)
```

AST · строки 539–539

```
539 Операция — ++tp[i]
```

<a id="sym-1667999"></a>

## boost::histogram::unlimited_storage::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 544 · function

```
void boost::histogram::unlimited_storage::adder::operator ()(double * tp,buffer_type &,std::size_t i,const U & x)
```

AST · строки 544–546

```
545 Обновляет tp[i] операцией += с static_cast<double>(x)
```

<a id="sym-1668000"></a>

## boost::histogram::unlimited_storage::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 548 · function

```
void boost::histogram::unlimited_storage::adder::operator ()(large_int * tp,buffer_type &,std::size_t i,const large_int & x)
```

AST · строки 548–550

```
549 Обновляет tp[i] операцией += с x
```

