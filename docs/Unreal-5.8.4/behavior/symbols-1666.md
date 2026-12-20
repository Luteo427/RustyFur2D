# Записи 1665001–1666000

[По модулям](README.md) · [Предыдущий том](symbols-1665.md) · [Следующий том](symbols-1667.md)

<a id="sym-1665001"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 178 · function

```
decltype(auto) boost::hana::to_impl::apply(Xs && xs)
```

AST с фрагментами · строки 178–182

```
179 Объявляет — auto list_type = hana::unpack(static_cast<Xs&&>(xs), hana::template_<::boost::mpl::list>);
181 Возвращает typename decltype(list_type)::type{}
```

<a id="sym-1665002"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 134 · function

```
auto boost::hana::equal_impl::apply(Xs const &,Ys const &)
```

AST · строки 134–136

```
135 Возвращает typename ::boost::mpl::equal<Xs, Ys>::type{}
```

<a id="sym-1665003"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 145 · function

```
auto boost::hana::length_impl::apply(Xs const &)
```

AST · строки 145–147

```
146 Возвращает hana::size_c< ::boost::mpl::size<Xs>::type::value>
```

<a id="sym-1665004"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 156 · function

```
auto boost::hana::at_impl::apply(Ts const &,N const &)
```

AST · строки 156–160

```
157 Объявляет — constexpr std::size_t n = N::value;
158 Операция — using T = typename ::boost::mpl::at_c<Ts, n>::type;
159 Возвращает hana::type_c<T>
```

<a id="sym-1665005"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 166 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs const &,std::index_sequence<i...>)
```

AST · строки 166–170

```
167 Возвращает boost::mpl::vector< typename boost::mpl::at_c<Xs, n + i>::type... >{}
```

<a id="sym-1665006"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 173 · function

```
auto boost::hana::drop_front_impl::apply(Xs const & xs,N const &)
```

AST · строки 173–178

```
174 Объявляет — constexpr std::size_t n = N::value;
175 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
176 Возвращает drop_front_helper<n>(xs, std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665007"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 184 · function

```
auto boost::hana::is_empty_impl::apply(xs)
```

AST · строки 184–185

```
185 Возвращает typename ::boost::mpl::empty<xs>::type{}
```

<a id="sym-1665008"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/vector.hpp, строка 194 · function

```
auto boost::hana::to_impl::apply(Xs const & xs)
```

AST с фрагментами · строки 194–197

```
195 Объявляет — auto vector_type = hana::unpack(xs, hana::template_<boost::mpl::vector>);
196 Возвращает typename decltype(vector_type)::type{}
```

<a id="sym-1665009"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 74 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 74–77

```
75 Объявляет — constexpr std::size_t n = N::value;
76 Возвращает static_cast<Xs&&>(xs).template get<n>()
```

<a id="sym-1665010"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 83 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 83–87

```
84 Возвращает hana::make<ext::boost::tuple_tag>( hana::at_c<n + i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665011"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 90 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 90–95

```
91 Объявляет — constexpr std::size_t n = N::value;
92 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
93 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665012"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 100 · function

```
auto boost::hana::is_empty_impl::apply(boost::tuples::null_type const &)
```

AST · строки 100–101

```
101 Возвращает hana::true_c
```

<a id="sym-1665013"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 104 · function

```
auto boost::hana::is_empty_impl::apply(boost::tuples::cons<H,T> const &)
```

AST · строки 104–105

```
105 Возвращает hana::false_c
```

<a id="sym-1665014"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 114 · function

```
auto boost::hana::length_impl::apply(Xs const &)
```

AST · строки 114–116

```
115 Возвращает hana::size_c<boost::tuples::length<Xs>::value>
```

<a id="sym-1665015"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/tuple.hpp, строка 130 · function

```
auto boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 130–134

```
131 Возвращает boost::tuples::tuple< typename detail::decay<Xs>::type... >{static_cast<Xs&&>(xs)...}
```

<a id="sym-1665016"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 83 · function

```
auto boost::hana::length_impl::apply(Xs const &)
```

AST · строки 83–85

```
84 Возвращает hana::size_c<std::tuple_size<Xs>::type::value>
```

<a id="sym-1665017"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 94 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 94–97

```
95 Объявляет — constexpr std::size_t n = N::value;
96 Возвращает std::get<n>(static_cast<Xs&&>(xs))
```

<a id="sym-1665018"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 103 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 103–106

```
104 Операция — using T = typename std::remove_reference<Xs>::type::value_type;
105 Возвращает std::array<T, sizeof...(i)>{{static_cast<Xs&&>(xs)[n + i]...}}
```

<a id="sym-1665019"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 109 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 109–118

```
110 Объявляет — constexpr std::size_t n = N::value;
111 Объявляет — constexpr std::size_t len = std::tuple_size< typename std::remove_cv< typename std::remove_reference<Xs>::type >::type >::value;
116 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665020"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 124 · function

```
auto boost::hana::is_empty_impl::apply(std::array<T,N> const &)
```

AST · строки 124–126

```
125 Возвращает hana::bool_c<N == 0>
```

<a id="sym-1665021"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 135 · function

```
bool boost::hana::equal_impl::apply(std::array<T,n> const & xs,std::array<U,n> const & ys)
```

Возвращает результат detail::equal с аргументами &xs[0], &xs[0] + n, &ys[0], &ys[0] + n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–136

```
136 Возвращает detail::equal(&xs[0], &xs[0] + n, &ys[0], &ys[0] + n)
```

<a id="sym-1665022"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 139 · function

```
auto boost::hana::equal_impl::apply(std::array<T,0> const &,std::array<U,0> const &)
```

AST · строки 139–140

```
140 Возвращает hana::true_c
```

<a id="sym-1665023"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 143 · function

```
auto boost::hana::equal_impl::apply(std::array<T,n> const &,std::array<U,m> const &)
```

AST · строки 143–144

```
144 Возвращает hana::false_c
```

<a id="sym-1665024"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/array.hpp, строка 153 · function

```
auto boost::hana::less_impl::apply(std::array<T,n> const & xs,std::array<U,m> const & ys)
```

AST · строки 153–167

```
157 Если (xs.empty())
158   Возвращает !ys.empty()
159 Иначе
160   Если (ys.empty())
161     Возвращает false
162   Иначе
163     Возвращает detail::lexicographical_compare(&xs[0], &xs[0] + n, &ys[0], &ys[0] + m)
```

<a id="sym-1665025"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 80 · function

```
hana::bool_<detail::fast_and<(xs==ys)...>::value> boost::hana::equal_impl::apply(std::integer_sequence<X,xs...> const &,std::integer_sequence<Y,ys...> const &)
```

AST · строки 80–81

```
81 Возвращает {}
```

<a id="sym-1665026"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 84 · function

```
hana::false_ boost::hana::equal_impl::apply(Xs const &,Ys const &,...)
```

AST · строки 84–85

```
85 Возвращает {}
```

<a id="sym-1665027"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 95 · function

```
decltype(auto) boost::hana::unpack_impl::apply(std::integer_sequence<T,v...> const &,F && f)
```

AST · строки 95–97

```
96 Возвращает static_cast<F&&>(f)(std::integral_constant<T, v>{}...)
```

<a id="sym-1665028"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 106 · function

```
auto boost::hana::at_impl::apply(std::integer_sequence<T,v...> const &,N const &)
```

AST · строки 106–110

```
107 Объявляет — constexpr std::size_t n = N::value;
108 Объявляет — constexpr T values_[] = {v...};
109 Возвращает std::integral_constant<T, values_[n]>{}
```

<a id="sym-1665029"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 116 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(std::integer_sequence<T,t...>,std::index_sequence<i...>)
```

AST · строки 116–121

```
119 Объявляет — constexpr T ts[sizeof...(t)+1] = {t...};
120 Возвращает std::integer_sequence<T, ts[n + i]...>{}
```

<a id="sym-1665030"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 124 · function

```
auto boost::hana::drop_front_impl::apply(std::integer_sequence<T,t...> ts,N const &)
```

AST · строки 124–129

```
125 Объявляет — constexpr std::size_t n = N::value;
126 Объявляет — constexpr std::size_t len = sizeof...(t);
127 Возвращает drop_front_helper<n>(ts, std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665031"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integer_sequence.hpp, строка 135 · function

```
auto boost::hana::is_empty_impl::apply(std::integer_sequence<T,xs...> const &)
```

AST · строки 135–136

```
136 Возвращает hana::bool_c<sizeof...(xs) == 0>
```

<a id="sym-1665032"></a>

## boost::hana::detail::is_std_integral_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integral_constant.hpp, строка 51 · function

```
bool boost::hana::detail::is_std_integral_constant(std::integral_constant<T,v> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–52

```
52 Возвращает true
```

<a id="sym-1665033"></a>

## boost::hana::detail::is_std_integral_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integral_constant.hpp, строка 54 · function

```
bool boost::hana::detail::is_std_integral_constant(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–55

```
55 Возвращает false
```

<a id="sym-1665034"></a>

## boost::hana::detail::is_hana_integral_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integral_constant.hpp, строка 60 · function

```
bool boost::hana::detail::is_hana_integral_constant(hana::integral_constant<T,v> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–61

```
61 Возвращает true
```

<a id="sym-1665035"></a>

## boost::hana::detail::is_hana_integral_constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integral_constant.hpp, строка 63 · function

```
bool boost::hana::detail::is_hana_integral_constant(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–64

```
64 Возвращает false
```

<a id="sym-1665036"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/integral_constant.hpp, строка 90 · function

```
auto boost::hana::to_impl::apply(N const &)
```

AST · строки 90–92

```
91 Возвращает std::integral_constant<T, N::value>{}
```

<a id="sym-1665037"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 54 · function

```
decltype(auto) boost::hana::make_impl::apply(X && x,Y && y)
```

AST · строки 54–57

```
55 Возвращает std::make_pair(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665038"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 63 · function

```
T const & boost::hana::first_impl::apply(std::pair<T,U> const & p)
```

Границы Ctags · строки 63–64

```
64 Возвращает p.first
```

<a id="sym-1665039"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 67 · function

```
T & boost::hana::first_impl::apply(std::pair<T,U> & p)
```

Границы Ctags · строки 67–68

```
68 Возвращает p.first
```

<a id="sym-1665040"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 71 · function

```
T && boost::hana::first_impl::apply(std::pair<T,U> && p)
```

Границы Ctags · строки 71–72

```
72 Возвращает static_cast<T&&>(p.first)
```

<a id="sym-1665041"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 78 · function

```
U const & boost::hana::second_impl::apply(std::pair<T,U> const & p)
```

Границы Ctags · строки 78–79

```
79 Возвращает p.second
```

<a id="sym-1665042"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 82 · function

```
U & boost::hana::second_impl::apply(std::pair<T,U> & p)
```

Границы Ctags · строки 82–83

```
83 Возвращает p.second
```

<a id="sym-1665043"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/pair.hpp, строка 86 · function

```
U && boost::hana::second_impl::apply(std::pair<T,U> && p)
```

Границы Ctags · строки 86–87

```
87 Возвращает static_cast<U&&>(p.second)
```

<a id="sym-1665044"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 79 · function

```
auto boost::hana::to_impl::apply(N const &)
```

AST · строки 79–81

```
80 Возвращает std::ratio<N::value>{}
```

<a id="sym-1665045"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 90 · function

```
auto boost::hana::equal_impl::apply(R1 const &,R2 const &)
```

AST · строки 90–91

```
91 Возвращает hana::bool_c<std::ratio_equal<R1, R2>::value>
```

<a id="sym-1665046"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 100 · function

```
auto boost::hana::less_impl::apply(R1 const &,R2 const &)
```

AST · строки 100–101

```
101 Возвращает hana::bool_c<std::ratio_less<R1, R2>::value>
```

<a id="sym-1665047"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 110 · function

```
std::ratio_add<R1,R2> boost::hana::plus_impl::apply(R1 const &,R2 const &)
```

AST · строки 110–111

```
111 Возвращает {}
```

<a id="sym-1665048"></a>

## boost::hana::zero_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 116 · function

```
std::ratio<0> boost::hana::zero_impl::apply()
```

AST · строки 116–117

```
117 Возвращает {}
```

<a id="sym-1665049"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 126 · function

```
std::ratio_subtract<R1,R2> boost::hana::minus_impl::apply(R1 const &,R2 const &)
```

AST · строки 126–127

```
127 Возвращает {}
```

<a id="sym-1665050"></a>

## boost::hana::mult_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 136 · function

```
std::ratio_multiply<R1,R2> boost::hana::mult_impl::apply(R1 const &,R2 const &)
```

AST · строки 136–137

```
137 Возвращает {}
```

<a id="sym-1665051"></a>

## boost::hana::one_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 142 · function

```
std::ratio<1> boost::hana::one_impl::apply()
```

AST · строки 142–143

```
143 Возвращает {}
```

<a id="sym-1665052"></a>

## boost::hana::div_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 152 · function

```
std::ratio_divide<R1,R2> boost::hana::div_impl::apply(R1 const &,R2 const &)
```

AST · строки 152–153

```
153 Возвращает {}
```

<a id="sym-1665053"></a>

## boost::hana::mod_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/ratio.hpp, строка 159 · function

```
std::ratio<0> boost::hana::mod_impl::apply(R1 const &,R2 const &)
```

AST · строки 159–160

```
160 Возвращает {}
```

<a id="sym-1665054"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 68 · function

```
decltype(auto) boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 68–70

```
69 Возвращает std::make_tuple(static_cast<Xs&&>(xs)...)
```

<a id="sym-1665055"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 79 · function

```
auto boost::hana::lift_impl::apply(X && x)
```

AST · строки 79–82

```
80 Возвращает std::tuple<typename detail::decay<X>::type>{ static_cast<X&&>(x)}
```

<a id="sym-1665056"></a>

## boost::hana::flatten_impl::flatten_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 92 · function

```
decltype(auto) boost::hana::flatten_impl::flatten_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 92–94

```
93 Возвращает std::tuple_cat(std::get<i>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665057"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 97 · function

```
decltype(auto) boost::hana::flatten_impl::apply(Xs && xs)
```

AST · строки 97–102

```
98 Операция — using Raw = typename std::remove_reference<Xs>::type;
99 Объявляет — constexpr std::size_t Length = std::tuple_size<Raw>::value;
100 Возвращает flatten_helper(static_cast<Xs&&>(xs), std::make_index_sequence<Length>{})
```

<a id="sym-1665058"></a>

## boost::hana::empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 110 · function

```
auto boost::hana::empty_impl::apply()
```

AST · строки 110–111

```
111 Возвращает std::tuple<>{}
```

<a id="sym-1665059"></a>

## boost::hana::front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 120 · function

```
decltype(auto) boost::hana::front_impl::apply(Xs && xs)
```

AST · строки 120–122

```
121 Возвращает std::get<0>(static_cast<Xs&&>(xs))
```

<a id="sym-1665060"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 128 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 128–132

```
129 Возвращает std::make_tuple( hana::at_c<n + i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665061"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 135 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 135–141

```
136 Операция — using Raw = typename std::remove_reference<Xs>::type;
137 Объявляет — constexpr std::size_t n = N::value;
138 Объявляет — constexpr auto len = std::tuple_size<Raw>::value;
139 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665062"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 147 · function

```
auto boost::hana::is_empty_impl::apply(std::tuple<Xs...> const &)
```

AST · строки 147–148

```
148 Возвращает hana::bool_c<sizeof...(Xs) == 0>
```

<a id="sym-1665063"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 154 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 154–157

```
155 Объявляет — constexpr std::size_t index = N::value;
156 Возвращает std::get<index>(static_cast<Xs&&>(xs))
```

<a id="sym-1665064"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/tuple.hpp, строка 166 · function

```
auto boost::hana::length_impl::apply(std::tuple<Xs...> const &)
```

AST · строки 166–168

```
167 Возвращает hana::size_c<sizeof...(Xs)>
```

<a id="sym-1665065"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/vector.hpp, строка 41 · function

```
bool boost::hana::equal_impl::apply(std::vector<T1,A1> const & v1,std::vector<T2,A2> const & v2)
```

AST · строки 41–47

```
44 Возвращает std::equal(begin(v1), end(v1), begin(v2), end(v2), hana::equal)
```

<a id="sym-1665066"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/std/vector.hpp, строка 56 · function

```
bool boost::hana::less_impl::apply(std::vector<T1,A1> const & v1,std::vector<T2,A2> const & v2)
```

AST · строки 56–62

```
59 Возвращает std::lexicographical_compare(begin(v1), end(v1), begin(v2), end(v2), hana::less)
```

<a id="sym-1665067"></a>

## boost::hana::extend_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/extend.hpp, строка 25 · function

```
decltype(auto) boost::hana::extend_t::operator ()(W_ && w,F && f) const
```

AST · строки 25–37

```
26 Операция — using W = typename hana::tag_of<W_>::type;
27 Операция — using Extend = BOOST_HANA_DISPATCH_IF(extend_impl<W>, hana::Comonad<W>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Comonad<W>::value, "hana::extend(w, f) requires 'w' to be a Comonad");
36 Возвращает Extend::apply(static_cast<W_&&>(w), static_cast<F&&>(f))
```

<a id="sym-1665068"></a>

## boost::hana::extend_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/extend.hpp, строка 43 · function

```
decltype(auto) boost::hana::extend_impl::apply(X && x,F && f)
```

AST · строки 43–46

```
44 Возвращает hana::transform(hana::duplicate(static_cast<X&&>(x)), static_cast<F&&>(f))
```

<a id="sym-1665069"></a>

## boost::hana::extract_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/extract.hpp, строка 23 · function

```
decltype(auto) boost::hana::extract_t::operator ()(W_ && w) const
```

AST · строки 23–35

```
24 Операция — using W = typename hana::tag_of<W_>::type;
25 Операция — using Extract = BOOST_HANA_DISPATCH_IF(extract_impl<W>, hana::Comonad<W>::value );
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Comonad<W>::value, "hana::extract(w) requires 'w' to be a Comonad");
34 Возвращает Extract::apply(static_cast<W_&&>(w))
```

<a id="sym-1665070"></a>

## boost::hana::extract_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/extract.hpp, строка 41 · prototype

```
auto boost::hana::extract_impl::apply(Args &&...args)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665071"></a>

## boost::hana::fill_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fill.hpp, строка 28 · function

```
auto boost::hana::fill_t::operator ()(Xs && xs,Value && value) const
```

AST · строки 28–41

```
29 Операция — using S = typename hana::tag_of<Xs>::type;
30 Операция — using Fill = BOOST_HANA_DISPATCH_IF(fill_impl<S>, hana::Functor<S>::value );
34 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
35   Операция — static_assert(hana::Functor<S>::value, "hana::fill(xs, value) requires 'xs' to be a Functor");
39 Возвращает Fill::apply(static_cast<Xs&&>(xs), static_cast<Value&&>(value))
```

<a id="sym-1665072"></a>

## boost::hana::fill_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fill.hpp, строка 47 · function

```
auto boost::hana::fill_impl::apply(Xs && xs,Value && v)
```

AST · строки 47–51

```
48 Возвращает hana::transform(static_cast<Xs&&>(xs), hana::always(static_cast<Value&&>(v)) )
```

<a id="sym-1665073"></a>

## boost::hana::fill_impl::filler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fill.hpp, строка 61 · function

```
auto boost::hana::fill_impl::filler::operator ()(Xs const &...xs) const
```

AST · строки 61–63

```
62 Возвращает hana::make<S>(((void)xs, v)...)
```

<a id="sym-1665074"></a>

## boost::hana::fill_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fill.hpp, строка 68 · function

```
auto boost::hana::fill_impl::apply(Xs const & xs,V const & v)
```

Возвращает результат hana::unpack с аргументами xs, filler<V>{v}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает hana::unpack(xs, filler<V>{v})
```

<a id="sym-1665075"></a>

## boost::hana::filter_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 37 · function

```
auto boost::hana::filter_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 37–50

```
38 Операция — using M = typename hana::tag_of<Xs>::type;
39 Операция — using Filter = BOOST_HANA_DISPATCH_IF(filter_impl<M>, hana::MonadPlus<M>::value );
43 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
44   Операция — static_assert(hana::MonadPlus<M>::value, "hana::filter(xs, pred) requires 'xs' to be a MonadPlus");
48 Возвращает Filter::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665076"></a>

## boost::hana::detail::lift_or_empty::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 57 · function

```
auto boost::hana::detail::lift_or_empty::helper(X && x,hana::true_)
```

AST · строки 57–58

```
58 Возвращает hana::lift<M>(static_cast<X&&>(x))
```

<a id="sym-1665077"></a>

## boost::hana::detail::lift_or_empty::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 61 · function

```
auto boost::hana::detail::lift_or_empty::helper(X &&,hana::false_)
```

AST · строки 61–62

```
62 Возвращает hana::empty<M>()
```

<a id="sym-1665078"></a>

## boost::hana::detail::lift_or_empty::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 65 · function

```
auto boost::hana::detail::lift_or_empty::operator ()(X && x) const
```

AST · строки 65–68

```
66 Объявляет — constexpr bool cond = decltype(std::declval<Pred>()(x))::value;
67 Возвращает helper(static_cast<X&&>(x), hana::bool_c<cond>)
```

<a id="sym-1665079"></a>

## boost::hana::filter_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 75 · function

```
decltype(auto) boost::hana::filter_impl::apply(Xs && xs,Pred const &)
```

AST · строки 75–79

```
76 Возвращает hana::chain(static_cast<Xs&&>(xs), detail::lift_or_empty<Pred, M>{} )
```

<a id="sym-1665080"></a>

## boost::hana::detail::filter_indices::compute_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 85 · function

```
auto boost::hana::detail::filter_indices::compute_indices()
```

AST · строки 85–94

```
86 Объявляет — constexpr bool bs[] = {b..., false};
87 Объявляет — constexpr std::size_t N = detail::count(bs, bs + sizeof(bs), true);
88 Объявляет — detail::array<std::size_t, N> indices{};
89 Объявляет — std::size_t* keep = &indices[0];
90 Цикл — for (std::size_t i = 0; i < sizeof...(b); ++i)
91   Если (bs[i])
92     Записывает в *keep++ значение i
93 Возвращает indices
```

<a id="sym-1665081"></a>

## boost::hana::detail::make_filter_indices::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 103 · function

```
filter_indices<static_cast<bool> (detail::decay<decltype(pred (static_cast<X &&> (x))) >::type::value)...> boost::hana::detail::make_filter_indices::operator ()(X &&...x) const
```

AST · строки 103–107

```
107 Возвращает {}
```

<a id="sym-1665082"></a>

## boost::hana::filter_impl::filter_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 114 · function

```
auto boost::hana::filter_impl::filter_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 114–118

```
115 Возвращает hana::make<S>( hana::at_c<Indices::cached_indices[i]>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665083"></a>

## boost::hana::filter_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/filter.hpp, строка 121 · function

```
auto boost::hana::filter_impl::apply(Xs && xs,Pred const & pred)
```

AST · строки 121–131

```
122 Операция — using Indices = decltype( hana::unpack(static_cast<Xs&&>(xs), detail::make_filter_indices<Pred>{pred}) );
127 Возвращает filter_impl::filter_helper<Indices>( static_cast<Xs&&>(xs), std::make_index_sequence<Indices::cached_indices.size()>{} )
```

<a id="sym-1665084"></a>

## boost::hana::find_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find.hpp, строка 25 · function

```
auto boost::hana::find_t::operator ()(Xs && xs,Key const & key) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Find = BOOST_HANA_DISPATCH_IF(find_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::find(xs, key) requires 'xs' to be Searchable");
36 Возвращает Find::apply(static_cast<Xs&&>(xs), key)
```

<a id="sym-1665085"></a>

## boost::hana::detail::equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find.hpp, строка 45 · function

```
auto boost::hana::detail::equal_to::operator ()(U const & u) const
```

Возвращает результат hana::equal с аргументами t, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает hana::equal(t, u)
```

<a id="sym-1665086"></a>

## boost::hana::find_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find.hpp, строка 54 · function

```
auto boost::hana::find_impl::apply(Xs && xs,Key const & key)
```

AST · строки 54–57

```
55 Возвращает hana::find_if(static_cast<Xs&&>(xs), detail::equal_to<Key>{key})
```

<a id="sym-1665087"></a>

## boost::hana::find_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 37 · function

```
auto boost::hana::find_if_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 37–49

```
38 Операция — using S = typename hana::tag_of<Xs>::type;
39 Операция — using FindIf = BOOST_HANA_DISPATCH_IF(find_if_impl<S>, hana::Searchable<S>::value );
43 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
44   Операция — static_assert(hana::Searchable<S>::value, "hana::find_if(xs, pred) requires 'xs' to be a Searchable");
48 Возвращает FindIf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665088"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 55 · prototype

```
auto boost::hana::find_if_impl::apply(Args &&...)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665089"></a>

## boost::hana::detail::partial_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 64 · function

```
decltype(auto) boost::hana::detail::partial_at::operator ()(I i) const
```

Возвращает результат hana::at с аргументами xs, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает hana::at(xs, i)
```

<a id="sym-1665090"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 73 · function

```
auto boost::hana::find_if_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 73–79

```
74 Операция — using Result = decltype(hana::index_if( static_cast<Xs&&>(xs), static_cast<Pred&&>(pred)));
77 Возвращает hana::transform(Result{}, detail::partial_at<std::decay_t<Xs>>{static_cast<Xs&&>(xs)})
```

<a id="sym-1665091"></a>

## boost::hana::find_if_impl::find_if_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 85 · function

```
auto boost::hana::find_if_impl::find_if_helper(Xs &&,hana::false_)
```

AST · строки 85–86

```
86 Возвращает hana::nothing
```

<a id="sym-1665092"></a>

## boost::hana::find_if_impl::find_if_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 89 · function

```
auto boost::hana::find_if_impl::find_if_helper(Xs && xs,hana::true_)
```

AST · строки 89–90

```
90 Возвращает hana::just(static_cast<Xs&&>(xs)[0])
```

<a id="sym-1665093"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 93 · function

```
auto boost::hana::find_if_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 93–99

```
94 Возвращает find_if_helper(static_cast<Xs&&>(xs), hana::bool_c<decltype( static_cast<Pred&&>(pred)(static_cast<Xs&&>(xs)[0]) )::value> )
```

<a id="sym-1665094"></a>

## boost::hana::struct_detail::get_member::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 107 · function

```
decltype(auto) boost::hana::struct_detail::get_member::operator ()(Member && member)
```

AST · строки 107–111

```
108 Возвращает hana::second(static_cast<Member&&>(member))( static_cast<X&&>(x) )
```

<a id="sym-1665095"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/find_if.hpp, строка 118 · function

```
decltype(auto) boost::hana::find_if_impl::apply(X && x,Pred && pred)
```

AST · строки 118–125

```
119 Возвращает hana::transform( hana::find_if(hana::accessors<S>(), hana::compose(static_cast<Pred&&>(pred), hana::first) ), struct_detail::get_member<X>{static_cast<X&&>(x)} )
```

<a id="sym-1665096"></a>

## boost::hana::first_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/first.hpp, строка 23 · function

```
decltype(auto) boost::hana::first_t::operator ()(Pair && pair) const
```

AST · строки 23–35

```
24 Операция — using P = typename hana::tag_of<Pair>::type;
25 Операция — using First = BOOST_HANA_DISPATCH_IF(first_impl<P>, hana::Product<P>::value );
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Product<P>::value, "hana::first(pair) requires 'pair' to be a Product");
34 Возвращает First::apply(static_cast<Pair&&>(pair))
```

<a id="sym-1665097"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/first.hpp, строка 41 · prototype

```
auto boost::hana::first_impl::apply(Args &&...)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665098"></a>

## boost::hana::flatten_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/flatten.hpp, строка 31 · function

```
auto boost::hana::flatten_t::operator ()(Xs && xs) const
```

AST · строки 31–43

```
32 Операция — using M = typename hana::tag_of<Xs>::type;
33 Операция — using Flatten = BOOST_HANA_DISPATCH_IF(flatten_impl<M>, hana::Monad<M>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Monad<M>::value, "hana::flatten(xs) requires 'xs' to be a Monad");
42 Возвращает Flatten::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665099"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/flatten.hpp, строка 49 · function

```
auto boost::hana::flatten_impl::apply(Xs && xs)
```

AST · строки 49–50

```
50 Возвращает hana::chain(static_cast<Xs&&>(xs), hana::id)
```

<a id="sym-1665100"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/flatten.hpp, строка 56 · function

```
auto boost::hana::flatten_impl::apply(Xs && xs)
```

AST · строки 56–58

```
57 Возвращает detail::unpack_flatten(static_cast<Xs&&>(xs), hana::make<S>)
```

<a id="sym-1665101"></a>

## boost::hana::fold_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_left.hpp, строка 26 · function

```
decltype(auto) boost::hana::fold_left_t::operator ()(Xs && xs,State && state,F && f) const
```

AST · строки 26–40

```
27 Операция — using S = typename hana::tag_of<Xs>::type;
28 Операция — using FoldLeft = BOOST_HANA_DISPATCH_IF(fold_left_impl<S>, hana::Foldable<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Foldable<S>::value, "hana::fold_left(xs, state, f) requires 'xs' to be Foldable");
37 Возвращает FoldLeft::apply(static_cast<Xs&&>(xs), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665102"></a>

## boost::hana::fold_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_left.hpp, строка 43 · function

```
decltype(auto) boost::hana::fold_left_t::operator ()(Xs && xs,F && f) const
```

AST · строки 43–55

```
44 Операция — using S = typename hana::tag_of<Xs>::type;
45 Операция — using FoldLeft = BOOST_HANA_DISPATCH_IF(fold_left_impl<S>, hana::Foldable<S>::value );
49 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
50   Операция — static_assert(hana::Foldable<S>::value, "hana::fold_left(xs, f) requires 'xs' to be Foldable");
54 Возвращает FoldLeft::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665103"></a>

## boost::hana::detail::variadic_foldl1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_left.hpp, строка 64 · function

```
decltype(auto) boost::hana::detail::variadic_foldl1::operator ()(T &&...t) const
```

AST · строки 64–70

```
65 Возвращает detail::variadic::foldl1( static_cast<F&&>(f), static_cast<State&&>(state), static_cast<T&&>(t)... )
```

<a id="sym-1665104"></a>

## boost::hana::fold_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_left.hpp, строка 78 · function

```
decltype(auto) boost::hana::fold_left_impl::apply(Xs && xs,S && s,F && f)
```

AST · строки 78–82

```
79 Возвращает hana::unpack(static_cast<Xs&&>(xs), detail::variadic_foldl1<F, S>{f, s} )
```

<a id="sym-1665105"></a>

## boost::hana::fold_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_left.hpp, строка 86 · function

```
decltype(auto) boost::hana::fold_left_impl::apply(Xs && xs,F && f)
```

AST · строки 86–93

```
87 Возвращает hana::unpack(static_cast<Xs&&>(xs), hana::partial( detail::variadic::foldl1, static_cast<F&&>(f) ) )
```

<a id="sym-1665106"></a>

## boost::hana::fold_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_right.hpp, строка 26 · function

```
decltype(auto) boost::hana::fold_right_t::operator ()(Xs && xs,State && state,F && f) const
```

AST · строки 26–40

```
27 Операция — using S = typename hana::tag_of<Xs>::type;
28 Операция — using FoldRight = BOOST_HANA_DISPATCH_IF(fold_right_impl<S>, hana::Foldable<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Foldable<S>::value, "hana::fold_right(xs, state, f) requires 'xs' to be Foldable");
37 Возвращает FoldRight::apply(static_cast<Xs&&>(xs), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665107"></a>

## boost::hana::fold_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_right.hpp, строка 43 · function

```
decltype(auto) boost::hana::fold_right_t::operator ()(Xs && xs,F && f) const
```

AST · строки 43–55

```
44 Операция — using S = typename hana::tag_of<Xs>::type;
45 Операция — using FoldRight = BOOST_HANA_DISPATCH_IF(fold_right_impl<S>, hana::Foldable<S>::value );
49 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
50   Операция — static_assert(hana::Foldable<S>::value, "hana::fold_right(xs, f) requires 'xs' to be Foldable");
54 Возвращает FoldRight::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665108"></a>

## boost::hana::detail::variadic_foldr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_right.hpp, строка 64 · function

```
decltype(auto) boost::hana::detail::variadic_foldr::operator ()(T &&...t) const
```

AST · строки 64–70

```
65 Возвращает detail::variadic::foldr( static_cast<F&&>(f), static_cast<State&&>(state), static_cast<T&&>(t)... )
```

<a id="sym-1665109"></a>

## boost::hana::fold_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_right.hpp, строка 78 · function

```
decltype(auto) boost::hana::fold_right_impl::apply(Xs && xs,S && s,F && f)
```

AST · строки 78–82

```
79 Возвращает hana::unpack(static_cast<Xs&&>(xs), detail::variadic_foldr<F, S>{f, s} )
```

<a id="sym-1665110"></a>

## boost::hana::fold_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fold_right.hpp, строка 86 · function

```
decltype(auto) boost::hana::fold_right_impl::apply(Xs && xs,F && f)
```

AST · строки 86–93

```
87 Возвращает hana::unpack(static_cast<Xs&&>(xs), hana::partial( detail::variadic::foldr1, static_cast<F&&>(f) ) )
```

<a id="sym-1665111"></a>

## boost::hana::for_each_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/for_each.hpp, строка 24 · function

```
void boost::hana::for_each_t::operator ()(Xs && xs,F && f) const
```

AST · строки 24–36

```
25 Операция — using S = typename hana::tag_of<Xs>::type;
26 Операция — using ForEach = BOOST_HANA_DISPATCH_IF(for_each_impl<S>, hana::Foldable<S>::value );
30 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
31   Операция — static_assert(hana::Foldable<S>::value, "hana::for_each(xs, f) requires 'xs' to be Foldable");
35 Возвращает ForEach::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665112"></a>

## boost::hana::detail::on_each::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/for_each.hpp, строка 44 · function

```
void boost::hana::detail::on_each::operator ()(Xs &&...xs) const
```

AST · строки 44–47

```
45 Операция — using Swallow = int[];
46 Операция — (void)Swallow{0, ((void)(*f)(static_cast<Xs&&>(xs)), 0)...}
```

<a id="sym-1665113"></a>

## boost::hana::for_each_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/for_each.hpp, строка 54 · function

```
void boost::hana::for_each_impl::apply(Xs && xs,F && f)
```

AST · строки 54–58

```
56 Вызывает hana::unpack(static_cast<Xs&&>(xs), detail::on_each<decltype(&f)>{&f})
```

<a id="sym-1665114"></a>

## boost::hana::front_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/front.hpp, строка 24 · function

```
decltype(auto) boost::hana::front_t::operator ()(Xs && xs) const
```

AST · строки 24–36

```
25 Операция — using It = typename hana::tag_of<Xs>::type;
26 Операция — using Front = BOOST_HANA_DISPATCH_IF(front_impl<It>, hana::Iterable<It>::value );
30 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
31   Операция — static_assert(hana::Iterable<It>::value, "hana::front(xs) requires 'xs' to be an Iterable");
35 Возвращает Front::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665115"></a>

## boost::hana::front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/front.hpp, строка 42 · function

```
decltype(auto) boost::hana::front_impl::apply(Xs && xs)
```

AST · строки 42–43

```
43 Возвращает hana::at_c<0>(static_cast<Xs&&>(xs))
```

<a id="sym-1665116"></a>

## boost::hana::__anon5f3c7e1a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/always.hpp, строка 37 · function

```
boost::hana::__anon5f3c7e1a0102(auto&& x)
```

Лямбда AST с фрагментами · строки 37–41

```
37 Захват лямбды — []
38 Возвращает [perfect-capture](auto const& ...y) -> decltype(auto) { return forwarded(x); }
```

<a id="sym-1665117"></a>

## boost::hana::__anon4c125d9d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/capture.hpp, строка 45 · function

```
boost::hana::__anon4c125d9d0102(auto&& ...variables)
```

Лямбда AST с фрагментами · строки 45–51

```
45 Захват лямбды — []
46 Возвращает [perfect-capture](auto&& f) { return [perfect-capture](auto&& ...args) -> decltype(auto) { return forwarded(f)(forwarded(variables)..., forwarded(args)...); }; }
```

<a id="sym-1665118"></a>

## boost::hana::__anon4c125d9d0102::__anon4c125d9d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/capture.hpp, строка 46 · function

```
boost::hana::__anon4c125d9d0102::__anon4c125d9d0202(auto&& f)
```

Лямбда AST с фрагментами · строки 46–50

```
46 Захват лямбды — [perfect-capture]
47 Возвращает [perfect-capture](auto&& ...args) -> decltype(auto) { return forwarded(f)(forwarded(variables)..., forwarded(args)...); }
```

<a id="sym-1665119"></a>

## boost::hana::__anonaaa162ff0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/compose.hpp, строка 52 · function

```
boost::hana::__anonaaa162ff0102(auto&& f1, auto&& f2, ..., auto&& fn)
```

Лямбда AST с фрагментами · строки 52–62

```
52 Захват лямбды — []
53 Возвращает [perfect-capture](auto&& x, auto&& ...xs) -> decltype(auto) { return forwarded(f1)( forwarded(f2)( ... forwarded(fn)(forwarded(x)) ), forwarded(xs)... ); }
```

<a id="sym-1665120"></a>

## boost::hana::__anon0f5772de0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/curry.hpp, строка 88 · function

```
boost::hana::__anon0f5772de0102(auto&& f)
```

Лямбда AST с фрагментами · строки 88–99

```
88 Захват лямбды — []
89 Возвращает [perfect-capture](auto&& x1) { return [perfect-capture](auto&& x2) { ... return [perfect-capture](auto&& xn) -> decltype(auto) { return forwarded(f)( forwarded(x1), forwarded(x2), ..., forwarded(xn) ); }; }; }
```

<a id="sym-1665121"></a>

## boost::hana::__anon0f5772de0102::__anon0f5772de0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/curry.hpp, строка 89 · function

```
boost::hana::__anon0f5772de0102::__anon0f5772de0202(auto&& x1)
```

Лямбда AST с фрагментами · строки 89–98

```
89 Захват лямбды — [perfect-capture]
90 Возвращает [perfect-capture](auto&& x2) { ... return [perfect-capture](auto&& xn) -> decltype(auto) { return forwarded(f)( forwarded(x1), forwarded(x2), ..., forwarded(xn) ); }; }
```

<a id="sym-1665122"></a>

## boost::hana::__anon0f5772de0102::__anon0f5772de0202::__anon0f5772de0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/curry.hpp, строка 90 · function

```
boost::hana::__anon0f5772de0102::__anon0f5772de0202::__anon0f5772de0302(auto&& x2)
```

Лямбда AST с фрагментами · строки 90–97

```
90 Захват лямбды — [perfect-capture]
91 Фрагмент с неоднозначным синтаксисом — ...
92 Возвращает [perfect-capture](auto&& xn) -> decltype(auto) { return forwarded(f)( forwarded(x1), forwarded(x2), ..., forwarded(xn) ); }
```

<a id="sym-1665123"></a>

## boost::hana::__anon45c0c76c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/demux.hpp, строка 160 · function

```
boost::hana::__anon45c0c76c0102(auto&& f)
```

Лямбда AST с фрагментами · строки 160–168

```
160 Захват лямбды — []
161 Возвращает [perfect-capture](auto&& ...g) { return [perfect-capture](auto&& ...x) -> decltype(auto) { // x... can't be forwarded unless there is a single g // function, or that could cause double-moves. return forwarded(f)(forwarded(g)(x...)...); }; }
```

<a id="sym-1665124"></a>

## boost::hana::__anon45c0c76c0102::__anon45c0c76c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/demux.hpp, строка 161 · function

```
boost::hana::__anon45c0c76c0102::__anon45c0c76c0202(auto&& ...g)
```

Лямбда AST с фрагментами · строки 161–167

```
161 Захват лямбды — [perfect-capture]
162 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { // x... can't be forwarded unless there is a single g // function, or that could cause double-moves. return forwarded(f)(forwarded(g)(x...)...); }
```

<a id="sym-1665125"></a>

## boost::hana::__anon2cca24b00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/fix.hpp, строка 53 · function

```
boost::hana::__anon2cca24b00102(auto&& f)
```

Лямбда AST с фрагментами · строки 53–57

```
53 Захват лямбды — []
54 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { return forwarded(f)(fix(f), forwarded(x)...); }
```

<a id="sym-1665126"></a>

## boost::hana::__anon8e8a71340102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/flip.hpp, строка 31 · function

```
boost::hana::__anon8e8a71340102(auto&& f)
```

Лямбда AST с фрагментами · строки 31–35

```
31 Захват лямбды — []
32 Возвращает [perfect-capture](auto&& x, auto&& y, auto&& ...z) -> decltype(auto) { return forwarded(f)(forwarded(y), forwarded(x), forwarded(z)...); }
```

<a id="sym-1665127"></a>

## boost::hana::__anona3a9e7870102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/infix.hpp, строка 79 · function

```
boost::hana::__anona3a9e7870102(auto f)
```

Лямбда AST · строки 79–81

```
79 Захват лямбды — []
80 Возвращает unspecified
```

<a id="sym-1665128"></a>

## boost::hana::__anone0486ff70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/iterate.hpp, строка 73 · function

```
boost::hana::__anone0486ff70102(auto&& f)
```

Лямбда AST с фрагментами · строки 73–77

```
73 Захват лямбды — []
74 Возвращает [perfect-capture](auto&& x) -> decltype(auto) { return f(f( ... f(forwarded(x)))); }
```

<a id="sym-1665129"></a>

## boost::hana::__anon4b101cee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/lockstep.hpp, строка 39 · function

```
boost::hana::__anon4b101cee0102(auto&& f, auto&& ...g)
```

Лямбда AST с фрагментами · строки 39–43

```
39 Захват лямбды — []
40 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { return forwarded(f)(forwarded(g)(forwarded(x))...); }
```

<a id="sym-1665130"></a>

## boost::hana::__anon8327e8260102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/on.hpp, строка 54 · function

```
boost::hana::__anon8327e8260102(auto&& f, auto&& g)
```

Лямбда AST с фрагментами · строки 54–58

```
54 Захват лямбды — []
55 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { return forwarded(f)(g(forwarded(x))...); }
```

<a id="sym-1665131"></a>

## boost::hana::__anonba1198a50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/overload.hpp, строка 35 · function

```
boost::hana::__anonba1198a50102(auto&& f1, auto&& f2, ..., auto&& fn)
```

Лямбда AST с фрагментами · строки 35–39

```
35 Захват лямбды — []
36 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { return forwarded(fk)(forwarded(x)...); }
```

<a id="sym-1665132"></a>

## boost::hana::__anon8b9b5aa40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/overload_linearly.hpp, строка 38 · function

```
boost::hana::__anon8b9b5aa40102(auto&& f1, auto&& f2, ..., auto&& fn)
```

Лямбда AST с фрагментами · строки 38–42

```
38 Захват лямбды — []
39 Возвращает [perfect-capture](auto&& ...x) -> decltype(auto) { return forwarded(fk)(forwarded(x)...); }
```

<a id="sym-1665133"></a>

## boost::hana::__anon37dc93b60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/partial.hpp, строка 43 · function

```
boost::hana::__anon37dc93b60102(auto&& f, auto&& ...x)
```

Лямбда AST с фрагментами · строки 43–47

```
43 Захват лямбды — []
44 Возвращает [perfect-capture](auto&& ...y) -> decltype(auto) { return forwarded(f)(forwarded(x)..., forwarded(y)...); }
```

<a id="sym-1665134"></a>

## boost::hana::__anonc44b3f110102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/functional/reverse_partial.hpp, строка 42 · function

```
boost::hana::__anonc44b3f110102(auto&& f, auto&& ...x)
```

Лямбда AST с фрагментами · строки 42–46

```
42 Захват лямбды — []
43 Возвращает [perfect-capture](auto&& ...y) -> decltype(auto) { return forwarded(f)(forwarded(y)..., forwarded(x)...); }
```

<a id="sym-1665135"></a>

## boost::hana::detail::fused::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fuse.hpp, строка 26 · function

```
decltype(auto) boost::hana::detail::fused::operator ()(Xs && xs) const
```

AST · строки 26–27

```
27 Возвращает hana::unpack(static_cast<Xs&&>(xs), f)
```

<a id="sym-1665136"></a>

## boost::hana::detail::fused::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fuse.hpp, строка 30 · function

```
decltype(auto) boost::hana::detail::fused::operator ()(Xs && xs)
```

AST · строки 30–31

```
31 Возвращает hana::unpack(static_cast<Xs&&>(xs), f)
```

<a id="sym-1665137"></a>

## boost::hana::detail::fused::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fuse.hpp, строка 34 · function

```
decltype(auto) boost::hana::detail::fused::operator ()(Xs && xs)
```

AST · строки 34–35

```
35 Возвращает hana::unpack(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665138"></a>

## boost::hana::fuse_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fuse.hpp, строка 41 · function

```
auto boost::hana::fuse_t::operator ()(F && f) const
```

AST · строки 41–43

```
42 Возвращает detail::fused<typename detail::decay<F>::type>{static_cast<F&&>(f)}
```

<a id="sym-1665139"></a>

## boost::hana::__anonafb8a07d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/accessors.hpp, строка 35 · function

```
boost::hana::__anonafb8a07d0102()
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — []
36 Возвращает tag-dispatched
```

<a id="sym-1665140"></a>

## boost::hana::BOOST_HANA_ADAPT_ADT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/adapt_adt.hpp, строка 41 · prototype

```
auto boost::hana::BOOST_HANA_ADAPT_ADT(...)
```

[Одноимённые определения макроса](macros.md#macro-77)

<a id="sym-1665141"></a>

## boost::hana::BOOST_HANA_ADAPT_STRUCT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/adapt_struct.hpp, строка 41 · prototype

```
auto boost::hana::BOOST_HANA_ADAPT_STRUCT(...)
```

[Одноимённые определения макроса](macros.md#macro-78)

<a id="sym-1665142"></a>

## boost::hana::__anon84d573c20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/adjust.hpp, строка 48 · function

```
boost::hana::__anon84d573c20102(auto&& xs, auto&& value, auto&& f)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — []
49 Возвращает tag-dispatched
```

<a id="sym-1665143"></a>

## boost::hana::__anoncd9261500102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/adjust_if.hpp, строка 53 · function

```
boost::hana::__anoncd9261500102(auto&& xs, auto const& pred, auto const& f)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает tag-dispatched
```

<a id="sym-1665144"></a>

## boost::hana::__anon1a1384d00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/all.hpp, строка 30 · function

```
boost::hana::__anon1a1384d00102(auto&& xs)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — []
31 Возвращает tag-dispatched
```

<a id="sym-1665145"></a>

## boost::hana::__anon596973640102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/all_of.hpp, строка 38 · function

```
boost::hana::__anon596973640102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — []
39 Возвращает tag-dispatched
```

<a id="sym-1665146"></a>

## boost::hana::__anon1fa9149f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/any.hpp, строка 30 · function

```
boost::hana::__anon1fa9149f0102(auto&& xs)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — []
31 Возвращает tag-dispatched
```

<a id="sym-1665147"></a>

## boost::hana::__anon41ba24d30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/any_of.hpp, строка 37 · function

```
boost::hana::__anon41ba24d30102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 37–39

```
37 Захват лямбды — []
38 Возвращает tag-dispatched
```

<a id="sym-1665148"></a>

## boost::hana::__anona7c69dcf0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/append.hpp, строка 52 · function

```
boost::hana::__anona7c69dcf0102(auto&& xs, auto&& x)
```

Лямбда AST · строки 52–54

```
52 Захват лямбды — []
53 Возвращает tag-dispatched
```

<a id="sym-1665149"></a>

## boost::hana::__anone9f434ac0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/at.hpp, строка 80 · function

```
boost::hana::__anone9f434ac0102(auto&& xs)
```

Лямбда AST · строки 80–82

```
80 Захват лямбды — []
81 Возвращает hana::at(forwarded(xs), hana::size_c<n>)
```

<a id="sym-1665150"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/at.hpp, строка 85 · prototype

```
decltype(auto) boost::hana::at_c(Xs && xs)
```

[Разбор связанной реализации](symbols-1665.md#sym-1664593)

<a id="sym-1665151"></a>

## boost::hana::__anon74d357e20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/basic_tuple.hpp, строка 55 · function

```
boost::hana::__anon74d357e20102(auto&& ...xs)
```

Лямбда AST · строки 55–57

```
55 Захват лямбды — []
56 Возвращает basic_tuple<std::decay_t<decltype(xs)>...>{forwarded(xs)...}
```

<a id="sym-1665152"></a>

## boost::hana::__anon15ae6c110102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/cartesian_product.hpp, строка 46 · function

```
boost::hana::__anon15ae6c110102(auto&& xs)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — []
47 Возвращает tag-dispatched
```

<a id="sym-1665153"></a>

## boost::hana::__anon06e568f70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/comparing.hpp, строка 50 · function

```
boost::hana::__anon06e568f70102(auto&& f)
```

Лямбда AST с фрагментами · строки 50–54

```
50 Захват лямбды — []
51 Возвращает [perfect-capture](auto&& x, auto&& y) { return equal(f(forwarded(x)), f(forwarded(y))); }
```

<a id="sym-1665154"></a>

## boost::hana::__anon06e568f70102::__anon06e568f70202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/comparing.hpp, строка 51 · function

```
boost::hana::__anon06e568f70102::__anon06e568f70202(auto&& x, auto&& y)
```

Лямбда AST · строки 51–53

```
51 Захват лямбды — [perfect-capture]
52 Возвращает equal(f(forwarded(x)), f(forwarded(y)))
```

<a id="sym-1665155"></a>

## boost::hana::__anonabb5a3af0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/concat.hpp, строка 47 · function

```
boost::hana::__anonabb5a3af0102(auto&& xs, auto&& ys)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает tag-dispatched
```

<a id="sym-1665156"></a>

## boost::hana::__anon731d21d60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/contains.hpp, строка 42 · function

```
boost::hana::__anon731d21d60102(auto&& xs, auto&& key)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — []
43 Возвращает tag-dispatched
```

<a id="sym-1665157"></a>

## boost::hana::__anone59186600102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/count.hpp, строка 41 · function

```
boost::hana::__anone59186600102(auto&& xs, auto&& value)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665158"></a>

## boost::hana::__anon4f03d72e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/count_if.hpp, строка 40 · function

```
boost::hana::__anon4f03d72e0102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — []
41 Возвращает tag-dispatched
```

<a id="sym-1665159"></a>

## boost::hana::__anonb0d1d0c70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/cycle.hpp, строка 60 · function

```
boost::hana::__anonb0d1d0c70102(auto&& xs, auto const& n)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — []
61 Возвращает tag-dispatched
```

<a id="sym-1665160"></a>

## boost::hana::BOOST_HANA_DEFINE_STRUCT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/define_struct.hpp, строка 41 · prototype

```
auto boost::hana::BOOST_HANA_DEFINE_STRUCT(...)
```

[Одноимённые определения макроса](macros.md#macro-81)

<a id="sym-1665161"></a>

## boost::hana::difference_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/difference.hpp, строка 26 · prototype

```
auto boost::hana::difference_t::operator ()(Xs &&,Ys &&) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664852)

<a id="sym-1665162"></a>

## boost::hana::__anonc58f821c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/drop_back.hpp, строка 44 · function

```
boost::hana::__anonc58f821c0102(auto&& xs[, auto const& n])
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает tag-dispatched
```

<a id="sym-1665163"></a>

## boost::hana::__anona15dc3340102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/drop_front.hpp, строка 47 · function

```
boost::hana::__anona15dc3340102(auto&& xs[, auto const& n])
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает tag-dispatched
```

<a id="sym-1665164"></a>

## boost::hana::__anon80aef70d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/drop_front_exactly.hpp, строка 48 · function

```
boost::hana::__anon80aef70d0102(auto&& xs[, auto const& n])
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — []
49 Возвращает tag-dispatched
```

<a id="sym-1665165"></a>

## boost::hana::__anon4f77c6240102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/drop_while.hpp, строка 44 · function

```
boost::hana::__anon4f77c6240102(auto&& iterable, auto&& predicate)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает tag-dispatched
```

<a id="sym-1665166"></a>

## boost::hana::__anon837cfd260102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/empty.hpp, строка 36 · function

```
boost::hana::__anon837cfd260102()
```

Лямбда AST · строки 36–38

```
36 Захват лямбды — []
37 Возвращает tag-dispatched
```

<a id="sym-1665167"></a>

## boost::hana::__anon882a3def0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/equal.hpp, строка 64 · function

```
boost::hana::__anon882a3def0102(auto&& x, auto&& y)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Возвращает tag-dispatched
```

<a id="sym-1665168"></a>

## boost::hana::erase_key_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/erase_key.hpp, строка 26 · prototype

```
decltype(auto) boost::hana::erase_key_t::operator ()(Set && set,Args &&...args) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664894)

<a id="sym-1665169"></a>

## boost::hana::__anon1720909e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/fill.hpp, строка 41 · function

```
boost::hana::__anon1720909e0102(auto&& xs, auto&& value)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665170"></a>

## boost::hana::__anon4a35819d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/filter.hpp, строка 65 · function

```
boost::hana::__anon4a35819d0102(auto&& xs, auto&& pred)
```

Лямбда AST · строки 65–67

```
65 Захват лямбды — []
66 Возвращает tag-dispatched
```

<a id="sym-1665171"></a>

## boost::hana::__anon1b3a1dd80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/find.hpp, строка 44 · function

```
boost::hana::__anon1b3a1dd80102(auto&& xs, auto const& key)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает tag-dispatched
```

<a id="sym-1665172"></a>

## boost::hana::__anond6badba60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/find_if.hpp, строка 41 · function

```
boost::hana::__anond6badba60102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665173"></a>

## boost::hana::__anon04693d650102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/flatten.hpp, строка 47 · function

```
boost::hana::__anon04693d650102(auto&& xs)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает tag-dispatched
```

<a id="sym-1665174"></a>

## boost::hana::__anonb6b1da6e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/for_each.hpp, строка 39 · function

```
void boost::hana::__anonb6b1da6e0102(auto&& xs, auto&& f)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — []
40 Операция — tag-dispatched
```

<a id="sym-1665175"></a>

## boost::hana::__anonc2b0da8a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/fuse.hpp, строка 40 · function

```
boost::hana::__anonc2b0da8a0102(auto&& f)
```

Лямбда AST с фрагментами · строки 40–44

```
40 Захват лямбды — []
41 Возвращает [perfect-capture](auto&& xs) -> decltype(auto) { return unpack(forwarded(xs), forwarded(f)); }
```

<a id="sym-1665176"></a>

## boost::hana::__anonbe7716e40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/group.hpp, строка 84 · function

```
boost::hana::__anonbe7716e40102(auto&& xs[, auto&& predicate])
```

Лямбда AST · строки 84–86

```
84 Захват лямбды — []
85 Возвращает tag-dispatched
```

<a id="sym-1665177"></a>

## boost::hana::__anon97de0ebb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/hash.hpp, строка 52 · function

```
boost::hana::__anon97de0ebb0102(auto const& x)
```

Лямбда AST · строки 52–54

```
52 Захват лямбды — []
53 Возвращает tag-dispatched
```

<a id="sym-1665178"></a>

## boost::hana::__anon434f097d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/index_if.hpp, строка 43 · function

```
boost::hana::__anon434f097d0102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 43–45

```
43 Захват лямбды — []
44 Возвращает tag-dispatched
```

<a id="sym-1665179"></a>

## boost::hana::insert_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/insert.hpp, строка 26 · prototype

```
decltype(auto) boost::hana::insert_t::operator ()(Set && set,Args &&...args) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665375)

<a id="sym-1665180"></a>

## boost::hana::__anonae5dee0c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/insert.hpp, строка 54 · function

```
boost::hana::__anonae5dee0c0102(auto&& xs, auto&& n, auto&& element)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает tag-dispatched
```

<a id="sym-1665181"></a>

## boost::hana::__anon58e78c180102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/insert_range.hpp, строка 41 · function

```
boost::hana::__anon58e78c180102(auto&& xs, auto&& n, auto&& elements)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665182"></a>

## boost::hana::literals::operator ""_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/integral_constant.hpp, строка 171 · prototype

```
auto boost::hana::literals::operator ""_c()
```

[Разбор связанной реализации](symbols-1665.md#sym-1664628)

Комментарий исходника

```
! Creates a `hana::integral_constant` from a literal.
! @relatesalso boost::hana::integral_constant
!
! The literal is parsed at compile-time and the result is returned
! as a `llong<...>`.
!
! @note
! We use `llong<...>` instead of `ullong<...>` because using an
! unsigned type leads to unexpected behavior when doing stuff like
! `-1_c`. If we used an unsigned type, `-1_c` would be something
! like `ullong<-1>` which is actually `ullong<something huge>`.
!
!
! Example
! -------
! @snippet example/integral_constant.cpp literals
```

<a id="sym-1665183"></a>

## boost::hana::intersection_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/intersection.hpp, строка 26 · prototype

```
auto boost::hana::intersection_t::operator ()(Xs &&,Ys &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665380)

<a id="sym-1665184"></a>

## boost::hana::__anonaf17528b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/intersperse.hpp, строка 41 · function

```
boost::hana::__anonaf17528b0102(auto&& xs, auto&& z)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665185"></a>

## boost::hana::__anon33981ad60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/is_disjoint.hpp, строка 34 · function

```
boost::hana::__anon33981ad60102(auto const& xs, auto const& ys)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — []
35 Возвращает tag-dispatched
```

<a id="sym-1665186"></a>

## boost::hana::__anondab431c10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/is_empty.hpp, строка 33 · function

```
boost::hana::__anondab431c10102(auto const& xs)
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — []
34 Возвращает tag-dispatched
```

<a id="sym-1665187"></a>

## boost::hana::__anonab4997c80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/is_subset.hpp, строка 63 · function

```
boost::hana::__anonab4997c80102(auto&& xs, auto&& ys)
```

Лямбда AST · строки 63–65

```
63 Захват лямбды — []
64 Возвращает tag-dispatched
```

<a id="sym-1665188"></a>

## boost::hana::keys_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/keys.hpp, строка 26 · prototype

```
auto boost::hana::keys_t::operator ()(Map && map) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665396)

<a id="sym-1665189"></a>

## boost::hana::__anon9f5281b30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/keys.hpp, строка 44 · function

```
boost::hana::__anon9f5281b30102(auto&& object)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает implementation_defined
```

<a id="sym-1665190"></a>

## boost::hana::__anon5a6d1f370102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/lazy.hpp, строка 110 · function

```
boost::hana::__anon5a6d1f370102(auto&& x)
```

Лямбда AST · строки 110–112

```
110 Захват лямбды — []
111 Возвращает lazy<implementation_defined>{forwarded(x)}
```

<a id="sym-1665191"></a>

## boost::hana::__anona29a24b90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/length.hpp, строка 34 · function

```
boost::hana::__anona29a24b90102(auto const& xs)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — []
35 Возвращает tag-dispatched
```

<a id="sym-1665192"></a>

## boost::hana::__anon7d9562ce0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/less.hpp, строка 37 · function

```
boost::hana::__anon7d9562ce0102(auto&& x, auto&& y)
```

Лямбда AST · строки 37–39

```
37 Захват лямбды — []
38 Возвращает tag-dispatched
```

<a id="sym-1665193"></a>

## boost::hana::__anon15aafc650102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/less_equal.hpp, строка 38 · function

```
boost::hana::__anon15aafc650102(auto&& x, auto&& y)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — []
39 Возвращает tag-dispatched
```

<a id="sym-1665194"></a>

## boost::hana::__anond912ec6c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/lexicographical_compare.hpp, строка 74 · function

```
boost::hana::__anond912ec6c0102(auto const& xs, auto const& ys, auto const& pred = hana::less)
```

Лямбда AST · строки 74–76

```
74 Захват лямбды — []
75 Возвращает tag-dispatched
```

<a id="sym-1665195"></a>

## boost::hana::__anon933d5e260102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/lift.hpp, строка 44 · function

```
boost::hana::__anon933d5e260102(auto&& x)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает tag-dispatched
```

<a id="sym-1665196"></a>

## boost::hana::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 96 · prototype

```
boost::hana::map::map()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665197"></a>

## boost::hana::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 100 · prototype

```
boost::hana::map::map(map const & other)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665198"></a>

## boost::hana::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 104 · prototype

```
boost::hana::map::map(map && other)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665199"></a>

## boost::hana::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 112 · prototype

```
boost::hana::map::map(P &&...pairs)
```

Комментарий исходника

```
! Construct the map from the provided pairs. `P...` must be pairs of
! the same type (modulo ref and cv-qualifiers), and in the same order,
! as those appearing in `Pairs...`. The pairs provided to this
! constructor are emplaced into the map's storage using perfect
! forwarding.
```

<a id="sym-1665200"></a>

## boost::hana::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 116 · prototype

```
map & boost::hana::map::operator =(map const & other)
```

Комментарий исходника

```
! Assign a map to another map __with the exact same type__. Only
! exists when all the elements of the map are copy-assignable.
```

<a id="sym-1665201"></a>

## boost::hana::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 120 · prototype

```
map & boost::hana::map::operator =(map && other)
```

Комментарий исходника

```
! Move-assign a map to another map __with the exact same type__.
! Only exists when all the elements of the map are move-assignable.
```

<a id="sym-1665202"></a>

## boost::hana::map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 132 · prototype

```
decltype(auto) boost::hana::map::operator [](Key && key)
```

Комментарий исходника

```
! Equivalent to `hana::at_key`
```

<a id="sym-1665203"></a>

## boost::hana::__anon9c6e00f50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 160 · function

```
boost::hana::__anon9c6e00f50102(auto&& ...pairs)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — []
161 Возвращает map<implementation_defined>{forwarded(pairs)...}
```

<a id="sym-1665204"></a>

## boost::hana::__anon9c6e00f50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 186 · function

```
boost::hana::__anon9c6e00f50202(auto&& map)
```

Лямбда AST · строки 186–188

```
186 Захват лямбды — []
187 Возвращает implementation_defined
```

<a id="sym-1665205"></a>

## boost::hana::values_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 205 · prototype

```
decltype(auto) boost::hana::values_t::operator ()(Map && map) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665454)

<a id="sym-1665206"></a>

## boost::hana::__anon9c6e00f50302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 231 · function

```
boost::hana::__anon9c6e00f50302(auto&& map, auto&& pair)
```

Лямбда AST · строки 231–233

```
231 Захват лямбды — []
232 Возвращает tag-dispatched
```

<a id="sym-1665207"></a>

## boost::hana::__anon9c6e00f50402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 256 · function

```
boost::hana::__anon9c6e00f50402(auto&& map, auto&& key)
```

Лямбда AST · строки 256–258

```
256 Захват лямбды — []
257 Возвращает tag-dispatched
```

<a id="sym-1665208"></a>

## boost::hana::__anon9c6e00f50502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 281 · function

```
boost::hana::__anon9c6e00f50502(auto&& xs, auto&& ys)
```

Лямбда AST · строки 281–283

```
281 Захват лямбды — []
282 Возвращает tag-dispatched
```

<a id="sym-1665209"></a>

## boost::hana::__anon9c6e00f50602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 315 · function

```
boost::hana::__anon9c6e00f50602(auto&& xs, auto&& ys)
```

Лямбда AST · строки 315–317

```
315 Захват лямбды — []
316 Возвращает tag-dispatched
```

<a id="sym-1665210"></a>

## boost::hana::__anon9c6e00f50702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 349 · function

```
boost::hana::__anon9c6e00f50702(auto&& xs, auto&& ys)
```

Лямбда AST · строки 349–351

```
349 Захват лямбды — []
350 Возвращает tag-dispatched
```

<a id="sym-1665211"></a>

## boost::hana::__anon9c6e00f50802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/map.hpp, строка 374 · function

```
boost::hana::__anon9c6e00f50802(auto&& xs, auto&& ys)
```

Лямбда AST · строки 374–376

```
374 Захват лямбды — []
375 Возвращает tag-dispatched
```

<a id="sym-1665212"></a>

## boost::hana::__anon02e089e20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/members.hpp, строка 30 · function

```
boost::hana::__anon02e089e20102(auto&& object)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — []
31 Возвращает tag-dispatched
```

<a id="sym-1665213"></a>

## boost::hana::__anona9502a070102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/monadic_compose.hpp, строка 60 · function

```
boost::hana::__anona9502a070102(auto&& f, auto&& g)
```

Лямбда AST с фрагментами · строки 60–64

```
60 Захват лямбды — []
61 Возвращает [perfect-capture](auto&& x) -> decltype(auto) { return hana::chain(forwarded(g)(forwarded(x)), forwarded(f)); }
```

<a id="sym-1665214"></a>

## boost::hana::__anon1420b51b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/none_of.hpp, строка 39 · function

```
boost::hana::__anon1420b51b0102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — []
40 Возвращает tag-dispatched
```

<a id="sym-1665215"></a>

## boost::hana::__anon3442559f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/not_equal.hpp, строка 54 · function

```
boost::hana::__anon3442559f0102(auto&& x, auto&& y)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает tag-dispatched
```

<a id="sym-1665216"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 141 · prototype

```
boost::hana::optional::optional()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665217"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 149 · prototype

```
boost::hana::optional::optional(optional const &)
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665218"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 157 · prototype

```
boost::hana::optional::optional(optional &&)
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665219"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 161 · function

```
boost::hana::optional::optional(T const & t)
```

AST · строки 161–163

```
162 Инициализирует — : value_(t)
163 Пустое тело функции.
```

<a id="sym-1665220"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 167 · function

```
boost::hana::optional::optional(T && t)
```

AST · строки 167–169

```
168 Инициализирует — : value_(static_cast<T&&>(t))
169 Пустое тело функции.
```

<a id="sym-1665221"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 179 · prototype

```
optional & boost::hana::optional::operator =(optional const &)
```

Явное объявление · строки 179–179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665222"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 187 · prototype

```
optional & boost::hana::optional::operator =(optional &&)
```

Явное объявление · строки 187–187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665223"></a>

## boost::hana::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 202 · prototype

```
T * boost::hana::optional::operator ->()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665558)

Комментарий исходника

```
! Returns a pointer to the contained value, or a `nullptr` if the
! `optional` is empty.
!
!
! @note Overloads of this method are provided for both the `const`
! and the non-`const` cases.
!
!
! Example
! -------
! @include example/optional/value.cpp
```

<a id="sym-1665224"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 217 · prototype

```
T & boost::hana::optional::value()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665559)

Комментарий исходника

```
! Extract the content of an `optional`, or fail at compile-time.
!
! If `*this` contains a value, that value is returned. Otherwise,
! a static assertion is triggered.
!
! @note
! Overloads of this method are provided for the cases where `*this`
! is a reference, a rvalue-reference and their `const` counterparts.
!
!
! Example
! -------
! @include example/optional/value.cpp
```

<a id="sym-1665225"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 229 · prototype

```
T & boost::hana::optional::operator *()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665563)

Комментарий исходника

```
! Equivalent to `value()`, provided for convenience.
!
! @note
! Overloads of this method are provided for the cases where `*this`
! is a reference, a rvalue-reference and their `const` counterparts.
!
!
! Example
! -------
! @include example/optional/value.cpp
```

<a id="sym-1665226"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 249 · prototype

```
decltype(auto) boost::hana::optional::value_or(U && default_)
```

Комментарий исходника

```
! Return the contents of an `optional`, with a fallback result.
!
! If `*this` contains a value, that value is returned. Otherwise,
! the default value provided is returned.
!
! @note
! Overloads of this method are provided for the cases where `*this`
! is a reference, a rvalue-reference and their `const` counterparts.
!
!
! @param default_
! The default value to return if `*this` does not contain a value.
!
!
! Example
! -------
! @include example/optional/value_or.cpp
```

<a id="sym-1665227"></a>

## boost::hana::__anona873dbbd0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 301 · function

```
boost::hana::__anona873dbbd0102([auto&& x])
```

Лямбда AST · строки 301–303

```
301 Захват лямбды — []
302 Возвращает optional<std::decay<decltype(x)>::type>{forwarded(x)}
```

<a id="sym-1665228"></a>

## boost::hana::__anona873dbbd0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 323 · function

```
boost::hana::__anona873dbbd0202(auto&& x)
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — []
324 Возвращает optional<std::decay<decltype(x)>::type>{forwarded(x)}
```

<a id="sym-1665229"></a>

## boost::hana::make_just_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 329 · prototype

```
auto boost::hana::make_just_t::operator ()(T &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665574)

<a id="sym-1665230"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 348 · prototype

```
boost::hana::optional::optional()
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665231"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 349 · prototype

```
boost::hana::optional::optional(optional const &)
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665232"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 350 · prototype

```
boost::hana::optional::optional(optional &&)
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665233"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 353 · prototype

```
optional & boost::hana::optional::operator =(optional const &)
```

Явное объявление · строки 353–353

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665234"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 354 · prototype

```
optional & boost::hana::optional::operator =(optional &&)
```

Явное объявление · строки 354–354

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665235"></a>

## boost::hana::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 357 · function

```
decltype(nullptr) boost::hana::optional::operator ->() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 357–357

```
357 Возвращает nullptr
```

<a id="sym-1665236"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 360 · prototype

```
auto boost::hana::optional::value() const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665571)

<a id="sym-1665237"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 363 · prototype

```
auto boost::hana::optional::operator *() const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665572)

<a id="sym-1665238"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 366 · prototype

```
U && boost::hana::optional::value_or(U && u) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665573)

<a id="sym-1665239"></a>

## boost::hana::maybe_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 408 · function

```
decltype(auto) boost::hana::maybe_t::operator ()(Def &&,F && f,optional<T> const & m) const
```

AST · строки 408–409

```
409 Возвращает static_cast<F&&>(f)(m.value_)
```

<a id="sym-1665240"></a>

## boost::hana::maybe_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 412 · function

```
decltype(auto) boost::hana::maybe_t::operator ()(Def &&,F && f,optional<T> & m) const
```

AST · строки 412–413

```
413 Возвращает static_cast<F&&>(f)(m.value_)
```

<a id="sym-1665241"></a>

## boost::hana::maybe_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 416 · function

```
decltype(auto) boost::hana::maybe_t::operator ()(Def &&,F && f,optional<T> && m) const
```

AST · строки 416–417

```
417 Возвращает static_cast<F&&>(f)(static_cast<optional<T>&&>(m).value_)
```

<a id="sym-1665242"></a>

## boost::hana::maybe_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 420 · function

```
Def boost::hana::maybe_t::operator ()(Def && def,F &&,optional<> const &) const
```

AST · строки 420–421

```
421 Возвращает static_cast<Def&&>(def)
```

<a id="sym-1665243"></a>

## boost::hana::__anona873dbbd0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 451 · function

```
boost::hana::__anona873dbbd0302(auto&& f)
```

Лямбда AST с фрагментами · строки 451–458

```
451 Захват лямбды — []
452 Возвращает [perfect-capture](auto&& ...x) { if (decltype(forwarded(f)(forwarded(x)...)) is well-formed) return just(forwarded(f)(forwarded(x)...)); else return nothing; }
```

<a id="sym-1665244"></a>

## boost::hana::__anona873dbbd0302::__anona873dbbd0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 452 · function

```
boost::hana::__anona873dbbd0302::__anona873dbbd0402(auto&& ...x)
```

Лямбда AST с фрагментами · строки 452–457

```
452 Захват лямбды — [perfect-capture]
453 Если (decltype(forwarded(f)(forwarded(x)...)) is well-formed)
454   Возвращает just(forwarded(f)(forwarded(x)...))
455 Иначе
456   Возвращает nothing
```

<a id="sym-1665245"></a>

## boost::hana::sfinae_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 462 · prototype

```
decltype(auto) boost::hana::sfinae_t::operator ()(F && f) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665581)

<a id="sym-1665246"></a>

## boost::hana::__anona873dbbd0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 479 · function

```
boost::hana::__anona873dbbd0502(auto const& m)
```

Лямбда AST с фрагментами · строки 479–481

```
479 Захват лямбды — []
480 Возвращает m is a just(x)
```

<a id="sym-1665247"></a>

## boost::hana::is_just_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 485 · prototype

```
auto boost::hana::is_just_t::operator ()(optional<T...> const &) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665577)

<a id="sym-1665248"></a>

## boost::hana::__anona873dbbd0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 502 · function

```
boost::hana::__anona873dbbd0602(auto const& m)
```

Лямбда AST с фрагментами · строки 502–504

```
502 Захват лямбды — []
503 Возвращает m is a nothing
```

<a id="sym-1665249"></a>

## boost::hana::is_nothing_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/optional.hpp, строка 508 · prototype

```
auto boost::hana::is_nothing_t::operator ()(optional<T...> const &) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665578)

<a id="sym-1665250"></a>

## boost::hana::__anon026d54b10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/ordering.hpp, строка 50 · function

```
boost::hana::__anon026d54b10102(auto&& f)
```

Лямбда AST с фрагментами · строки 50–54

```
50 Захват лямбды — []
51 Возвращает [perfect-capture](auto&& x, auto&& y) -> decltype(auto) { return less(f(forwarded(x)), f(forwarded(y))); }
```

<a id="sym-1665251"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 64 · prototype

```
boost::hana::pair::pair()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665624)

Комментарий исходника

```
! Default constructs the `pair`. Only exists when both elements
! of the pair are default constructible.
```

<a id="sym-1665252"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 68 · prototype

```
boost::hana::pair::pair(First const & first,Second const & second)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665625)

Комментарий исходника

```
! Initialize each element of the pair with the corresponding element.
! Only exists when both elements of the pair are copy-constructible.
```

<a id="sym-1665253"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 74 · prototype

```
boost::hana::pair::pair(T && t,U && u)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665626)

Комментарий исходника

```
! Initialize both elements of the pair by perfect-forwarding the
! corresponding argument. Only exists when both arguments are
! implicitly-convertible to the corresponding element of the pair.
```

<a id="sym-1665254"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 80 · prototype

```
boost::hana::pair::pair(pair<T,U> const & other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665627)

Комментарий исходника

```
! Copy-initialize a pair from another pair. Only exists when both
! elements of the source pair are implicitly convertible to the
! corresponding element of the constructed pair.
```

<a id="sym-1665255"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 86 · prototype

```
boost::hana::pair::pair(pair<T,U> && other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665628)

Комментарий исходника

```
! Move-initialize a pair from another pair. Only exists when both
! elements of the source pair are implicitly convertible to the
! corresponding element of the constructed pair.
```

<a id="sym-1665256"></a>

## boost::hana::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 92 · prototype

```
pair & boost::hana::pair::operator =(pair<T,U> const & other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665629)

Комментарий исходника

```
! Assign a pair to another pair. Only exists when both elements
! of the destination pair are assignable from the corresponding
! element in the source pair.
```

<a id="sym-1665257"></a>

## boost::hana::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 98 · prototype

```
pair & boost::hana::pair::operator =(pair<T,U> && other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665630)

Комментарий исходника

```
! Move-assign a pair to another pair. Only exists when both elements
! of the destination pair are move-assignable from the corresponding
! element in the source pair.
```

<a id="sym-1665258"></a>

## boost::hana::__anone34e14830102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/pair.hpp, строка 144 · function

```
hana::pair<std::decay_t<decltype(first) >,std::decay_t<decltype(second) >> boost::hana::__anone34e14830102(auto&& first, auto&& second)
```

Лямбда AST · строки 144–146

```
142 Захват лямбды — []
145 Возвращает {forwarded(first), forwarded(second)}
```

<a id="sym-1665259"></a>

## boost::hana::__anon8b9e9df10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/partition.hpp, строка 65 · function

```
boost::hana::__anon8b9e9df10102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 65–67

```
65 Захват лямбды — []
66 Возвращает tag-dispatched
```

<a id="sym-1665260"></a>

## boost::hana::__anon74d33f820102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/permutations.hpp, строка 34 · function

```
boost::hana::__anon74d33f820102(auto&& xs)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — []
35 Возвращает tag-dispatched
```

<a id="sym-1665261"></a>

## boost::hana::__anone94436c50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/prefix.hpp, строка 56 · function

```
boost::hana::__anone94436c50102(auto&& xs, auto&& pref)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — []
57 Возвращает tag-dispatched
```

<a id="sym-1665262"></a>

## boost::hana::__anon04d212850102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/prepend.hpp, строка 57 · function

```
boost::hana::__anon04d212850102(auto&& xs, auto&& x)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — []
58 Возвращает tag-dispatched
```

<a id="sym-1665263"></a>

## boost::hana::range::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/range.hpp, строка 78 · prototype

```
decltype(auto) boost::hana::range::operator [](N && n)
```

Комментарий исходника

```
! Equivalent to `hana::at`
```

<a id="sym-1665264"></a>

## boost::hana::__anona1074be40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/range.hpp, строка 108 · function

```
boost::hana::__anona1074be40102(auto const& from, auto const& to)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — []
109 Возвращает range<implementation_defined>{implementation_defined}
```

<a id="sym-1665265"></a>

## boost::hana::__anon3adda4650102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove.hpp, строка 54 · function

```
boost::hana::__anon3adda4650102(auto&& xs, auto&& value)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает tag-dispatched
```

<a id="sym-1665266"></a>

## boost::hana::__anon2f9a05190102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove_at.hpp, строка 46 · function

```
boost::hana::__anon2f9a05190102(auto&& xs, auto const& n)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — []
47 Возвращает tag-dispatched
```

<a id="sym-1665267"></a>

## boost::hana::__anon2f9a05190202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove_at.hpp, строка 70 · function

```
boost::hana::__anon2f9a05190202(auto&& xs)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — []
71 Возвращает hana::remove_at(forwarded(xs), hana::size_c<n>)
```

<a id="sym-1665268"></a>

## boost::hana::__anon4145f3130102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove_if.hpp, строка 53 · function

```
boost::hana::__anon4145f3130102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает tag-dispatched
```

<a id="sym-1665269"></a>

## boost::hana::__anonb2d6e1310102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove_range.hpp, строка 49 · function

```
boost::hana::__anonb2d6e1310102(auto&& xs, auto const& from, auto const& to)
```

Лямбда AST · строки 49–51

```
49 Захват лямбды — []
50 Возвращает tag-dispatched
```

<a id="sym-1665270"></a>

## boost::hana::__anonb2d6e1310202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/remove_range.hpp, строка 73 · function

```
boost::hana::__anonb2d6e1310202(auto&& xs)
```

Лямбда AST · строки 73–75

```
73 Захват лямбды — []
74 Возвращает hana::remove_range(forwarded(xs), hana::size_c<from>, hana::size_c<to>)
```

<a id="sym-1665271"></a>

## boost::hana::__anoncdefddd80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/repeat.hpp, строка 42 · function

```
void boost::hana::__anoncdefddd80102(auto const& n, auto&& f)
```

Лямбда AST с фрагментами · строки 42–44

```
42 Захват лямбды — []
43 Вызывает f()
43 Вызывает f()
43 Фрагмент с неоднозначным синтаксисом — ...
43 Вызывает f()
```

<a id="sym-1665272"></a>

## boost::hana::__anonddd40c730102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/replace.hpp, строка 48 · function

```
boost::hana::__anonddd40c730102(auto&& xs, auto&& oldval, auto&& newval)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — []
49 Возвращает tag-dispatched
```

<a id="sym-1665273"></a>

## boost::hana::__anonc18b08610102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/replace_if.hpp, строка 47 · function

```
boost::hana::__anonc18b08610102(auto&& xs, auto&& predicate, auto&& value)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает tag-dispatched
```

<a id="sym-1665274"></a>

## boost::hana::__anonb5f218900102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/replicate.hpp, строка 60 · function

```
boost::hana::__anonb5f218900102(auto&& x, auto const& n)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — []
61 Возвращает tag-dispatched
```

<a id="sym-1665275"></a>

## boost::hana::__anon64e273330102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/reverse.hpp, строка 33 · function

```
boost::hana::__anon64e273330102(auto&& xs)
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — []
34 Возвращает tag-dispatched
```

<a id="sym-1665276"></a>

## boost::hana::__anonb0d526660102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/scan_left.hpp, строка 86 · function

```
boost::hana::__anonb0d526660102(auto&& xs[, auto&& state], auto const& f)
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — []
87 Возвращает tag-dispatched
```

<a id="sym-1665277"></a>

## boost::hana::__anon6d3b05990102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/scan_right.hpp, строка 86 · function

```
boost::hana::__anon6d3b05990102(auto&& xs[, auto&& state], auto const& f)
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — []
87 Возвращает tag-dispatched
```

<a id="sym-1665278"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 78 · prototype

```
boost::hana::set::set()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665279"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 82 · prototype

```
boost::hana::set::set(set const & other)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665280"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 86 · prototype

```
boost::hana::set::set(set && other)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665281"></a>

## boost::hana::set::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 98 · prototype

```
decltype(auto) boost::hana::set::operator [](Key && key)
```

Комментарий исходника

```
! Equivalent to `hana::at_key`
```

<a id="sym-1665282"></a>

## boost::hana::__anon73e872030102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 124 · function

```
boost::hana::__anon73e872030102(auto&& ...xs)
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — []
125 Возвращает set<implementation_defined>{forwarded(xs)...}
```

<a id="sym-1665283"></a>

## boost::hana::__anon73e872030202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 156 · function

```
boost::hana::__anon73e872030202(auto&& set, auto&& element)
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — []
157 Возвращает tag-dispatched
```

<a id="sym-1665284"></a>

## boost::hana::__anon73e872030302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 181 · function

```
boost::hana::__anon73e872030302(auto&& set, auto&& element)
```

Лямбда AST · строки 181–183

```
181 Захват лямбды — []
182 Возвращает tag-dispatched
```

<a id="sym-1665285"></a>

## boost::hana::__anon73e872030402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 203 · function

```
boost::hana::__anon73e872030402(auto&& xs, auto&& ys)
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — []
204 Возвращает tag-dispatched
```

<a id="sym-1665286"></a>

## boost::hana::__anon73e872030502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 228 · function

```
boost::hana::__anon73e872030502(auto&& xs, auto&& ys)
```

Лямбда AST · строки 228–230

```
228 Захват лямбды — []
229 Возвращает tag-dispatched
```

<a id="sym-1665287"></a>

## boost::hana::__anon73e872030602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 265 · function

```
boost::hana::__anon73e872030602(auto&& xs, auto&& ys)
```

Лямбда AST · строки 265–267

```
265 Захват лямбды — []
266 Возвращает tag-dispatched
```

<a id="sym-1665288"></a>

## boost::hana::__anon73e872030702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/set.hpp, строка 290 · function

```
boost::hana::__anon73e872030702(auto&& xs, auto&& ys)
```

Лямбда AST · строки 290–292

```
290 Захват лямбды — []
291 Возвращает tag-dispatched
```

<a id="sym-1665289"></a>

## boost::hana::__anonb22010470102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/slice.hpp, строка 53 · function

```
boost::hana::__anonb22010470102(auto&& xs, auto&& indices)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает tag-dispatched
```

<a id="sym-1665290"></a>

## boost::hana::__anonb22010470202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/slice.hpp, строка 93 · function

```
boost::hana::__anonb22010470202(auto&& xs)
```

Лямбда AST · строки 93–95

```
93 Захват лямбды — []
94 Возвращает hana::slice(forwarded(xs), hana::range_c<std::size_t, from, to>)
```

<a id="sym-1665291"></a>

## boost::hana::__anonf2e5845f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/sort.hpp, строка 84 · function

```
boost::hana::__anonf2e5845f0102(auto&& xs[, auto&& predicate])
```

Лямбда AST · строки 84–86

```
84 Захват лямбды — []
85 Возвращает tag-dispatched
```

<a id="sym-1665292"></a>

## boost::hana::__anon17cb7b690102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/span.hpp, строка 69 · function

```
boost::hana::__anon17cb7b690102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — []
70 Возвращает tag-dispatched
```

<a id="sym-1665293"></a>

## boost::hana::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 119 · prototype

```
boost::hana::string::string()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665294"></a>

## boost::hana::string::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 122 · prototype

```
boost::hana::string::string(string const &)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665295"></a>

## boost::hana::string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 154 · prototype

```
decltype(auto) boost::hana::string::operator [](N && n)
```

Комментарий исходника

```
! Equivalent to `hana::at`
```

<a id="sym-1665296"></a>

## boost::hana::string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 157 · prototype

```
char const * boost::hana::string::c_str()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665776)

Комментарий исходника

```
! Returns a null-delimited C-style string.
```

<a id="sym-1665297"></a>

## boost::hana::__anoncf197c6e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 183 · function

```
boost::hana::__anoncf197c6e0102(auto&& ...chars)
```

Лямбда AST · строки 183–185

```
183 Захват лямбды — []
184 Возвращает string<implementation_defined>{}
```

<a id="sym-1665298"></a>

## boost::hana::BOOST_HANA_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 224 · prototype

```
auto boost::hana::BOOST_HANA_STRING(s)
```

[Одноимённые определения макроса](macros.md#macro-82)

<a id="sym-1665299"></a>

## boost::hana::literals::operator ""_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/string.hpp, строка 268 · prototype

```
auto boost::hana::literals::operator ""_s()
```

[Разбор связанной реализации](symbols-1666.md#sym-1665780)

Комментарий исходника

```
! Creates a compile-time string from a string literal.
! @relatesalso boost::hana::string
!
! The string literal is parsed at compile-time and the result is
! returned as a `hana::string`. This feature is an extension that
! is disabled by default; see below for details.
!
! @note
! Only narrow string literals are supported right now; support for
! fancier types of string literals like wide or UTF-XX might be
! added in the future if there is a demand for it. See [this issue]
! [Hana.issue80] if you need this.
!
! @warning
! This user-defined literal is an extension which requires a special
! string literal operator that is not part of the standard yet.
! That operator is supported by both Clang and GCC, and several
! proposals were made for it to enter C++17. However, since it is
! not standard, it is disabled by default and defining the
! `BOOST_HANA_CONFIG_ENABLE_STRING_UDL` config macro is required
! to get this operator. Hence, if you want to stay safe, just use
! the `BOOST_HANA_STRING` macro instead. If you want to be fast and
! furious (I do), define `BOOST_HANA_CONFIG_ENABLE_STRING_UDL`.
!
!
! Example
! -------
! @include example/string/literal.cpp
!
! [Hana.issue80]: https://github.com/boostorg/hana/issues/80
```

<a id="sym-1665300"></a>

## boost::hana::__anon3f1b120c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/suffix.hpp, строка 56 · function

```
boost::hana::__anon3f1b120c0102(auto&& xs, auto&& sfx)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — []
57 Возвращает tag-dispatched
```

<a id="sym-1665301"></a>

## boost::hana::symmetric_difference_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/symmetric_difference.hpp, строка 26 · prototype

```
auto boost::hana::symmetric_difference_t::operator ()(Xs &&,Ys &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665808)

<a id="sym-1665302"></a>

## boost::hana::__anon396fd54c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/take_back.hpp, строка 42 · function

```
boost::hana::__anon396fd54c0102(auto&& xs, auto const& n)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — []
43 Возвращает tag-dispatched
```

<a id="sym-1665303"></a>

## boost::hana::__anon396fd54c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/take_back.hpp, строка 66 · function

```
boost::hana::__anon396fd54c0202(auto&& xs)
```

Лямбда AST · строки 66–68

```
66 Захват лямбды — []
67 Возвращает hana::take_back(forwarded(xs), hana::size_c<n>)
```

<a id="sym-1665304"></a>

## boost::hana::__anon91487c640102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/take_front.hpp, строка 42 · function

```
boost::hana::__anon91487c640102(auto&& xs, auto const& n)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — []
43 Возвращает tag-dispatched
```

<a id="sym-1665305"></a>

## boost::hana::__anon91487c640202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/take_front.hpp, строка 66 · function

```
boost::hana::__anon91487c640202(auto&& xs)
```

Лямбда AST · строки 66–68

```
66 Захват лямбды — []
67 Возвращает hana::take_front(forwarded(xs), hana::size_c<n>)
```

<a id="sym-1665306"></a>

## boost::hana::__anon3f627f540102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/take_while.hpp, строка 40 · function

```
boost::hana::__anon3f627f540102(auto&& xs, auto&& predicate)
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — []
41 Возвращает tag-dispatched
```

<a id="sym-1665307"></a>

## boost::hana::__anonb745aa3c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tap.hpp, строка 50 · function

```
boost::hana::__anonb745aa3c0102(auto&& f)
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — []
51 Возвращает tag-dispatched
```

<a id="sym-1665308"></a>

## boost::hana::__anon8bea1af30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/transform.hpp, строка 41 · function

```
boost::hana::__anon8bea1af30102(auto&& xs, auto&& f)
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает tag-dispatched
```

<a id="sym-1665309"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 72 · prototype

```
boost::hana::tuple::tuple()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1666.md#sym-1665837) · [вариант 2](symbols-1666.md#sym-1665839)

Комментарий исходника

```
! Default constructs the `tuple`. Only exists when all the elements
! of the tuple are default constructible.
```

<a id="sym-1665310"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 82 · prototype

```
boost::hana::tuple::tuple(Xn const &...xn)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665840)

Комментарий исходника

```
! Initialize each element of the tuple with the corresponding element
! from `xn...`. Only exists when all the elements of the tuple are
! copy-constructible.
!
! @note
! Unlike the corresponding constructor for `std::tuple`, this
! constructor is not explicit. This allows returning a tuple
! from a function with the brace-initialization syntax.
```

<a id="sym-1665311"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 94 · prototype

```
boost::hana::tuple::tuple(Yn &&...yn)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665841)

Комментарий исходника

```
! Initialize each element of the tuple by perfect-forwarding the
! corresponding element in `yn...`. Only exists when all the
! elements of the created tuple are constructible from the
! corresponding perfect-forwarded value.
!
! @note
! Unlike the corresponding constructor for `std::tuple`, this
! constructor is not explicit. This allows returning a tuple
! from a function with the brace-initialization syntax.
```

<a id="sym-1665312"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 100 · prototype

```
boost::hana::tuple::tuple(tuple<Yn...> const & other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665842)

Комментарий исходника

```
! Copy-initialize a tuple from another tuple. Only exists when all
! the elements of the constructed tuple are copy-constructible from
! the corresponding element in the source tuple.
```

<a id="sym-1665313"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 106 · prototype

```
boost::hana::tuple::tuple(tuple<Yn...> && other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665843)

Комментарий исходника

```
! Move-initialize a tuple from another tuple. Only exists when all
! the elements of the constructed tuple are move-constructible from
! the corresponding element in the source tuple.
```

<a id="sym-1665314"></a>

## boost::hana::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 112 · prototype

```
tuple & boost::hana::tuple::operator =(tuple<Yn...> const & other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665847)

Комментарий исходника

```
! Assign a tuple to another tuple. Only exists when all the elements
! of the destination tuple are assignable from the corresponding
! element in the source tuple.
```

<a id="sym-1665315"></a>

## boost::hana::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 118 · prototype

```
tuple & boost::hana::tuple::operator =(tuple<Yn...> && other)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665848)

Комментарий исходника

```
! Move-assign a tuple to another tuple. Only exists when all the
! elements of the destination tuple are move-assignable from the
! corresponding element in the source tuple.
```

<a id="sym-1665316"></a>

## boost::hana::tuple::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 150 · prototype

```
decltype(auto) boost::hana::tuple::operator [](N && n)
```

Комментарий исходника

```
! Equivalent to `hana::at`
```

<a id="sym-1665317"></a>

## boost::hana::__anona4c314210102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/tuple.hpp, строка 175 · function

```
boost::hana::__anona4c314210102(auto&& ...xs)
```

Лямбда AST · строки 175–177

```
175 Захват лямбды — []
176 Возвращает tuple<std::decay_t<decltype(xs)>...>{forwarded(xs)...}
```

<a id="sym-1665318"></a>

## boost::hana::type::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 103 · prototype

```
auto boost::hana::type::operator +() const
```

Комментарий исходника

```
! Returns rvalue of self.
! See @ref type_lvalues_and_rvalues "description".
```

<a id="sym-1665319"></a>

## boost::hana::decltype_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 194 · prototype

```
auto boost::hana::decltype_t::operator ()(T &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665864)

<a id="sym-1665320"></a>

## boost::hana::typeid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 237 · prototype

```
auto boost::hana::typeid_t::operator ()(T &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665865)

<a id="sym-1665321"></a>

## boost::hana::__anondb33f7f90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 290 · function

```
boost::hana::__anondb33f7f90102(auto&& x)
```

Лямбда AST · строки 290–293

```
290 Захват лямбды — []
291 Операция — using T = typename decltype(hana::decltype_(x))::type;
292 Возвращает hana::size_c<sizeof(T)>
```

<a id="sym-1665322"></a>

## boost::hana::sizeof_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 297 · prototype

```
auto boost::hana::sizeof_t::operator ()(T &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665867)

<a id="sym-1665323"></a>

## boost::hana::__anondb33f7f90202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 326 · function

```
boost::hana::__anondb33f7f90202(auto&& x)
```

Лямбда AST · строки 326–329

```
326 Захват лямбды — []
327 Операция — using T = typename decltype(hana::decltype_(x))::type;
328 Возвращает hana::size_c<alignof(T)>
```

<a id="sym-1665324"></a>

## boost::hana::alignof_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 333 · prototype

```
auto boost::hana::alignof_t::operator ()(T &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665868)

<a id="sym-1665325"></a>

## boost::hana::__anondb33f7f90302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 369 · function

```
boost::hana::__anondb33f7f90302(auto&& f)
```

Лямбда AST с фрагментами · строки 369–373

```
369 Захват лямбды — []
370 Возвращает [](auto&& ...args) { return whether f(args...) is a valid expression; }
```

<a id="sym-1665326"></a>

## boost::hana::__anondb33f7f90302::__anondb33f7f90402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 370 · function

```
boost::hana::__anondb33f7f90302::__anondb33f7f90402(auto&& ...args)
```

Лямбда AST с фрагментами · строки 370–372

```
370 Захват лямбды — []
371 Возвращает whether f(args...) is a valid expression
```

<a id="sym-1665327"></a>

## boost::hana::is_valid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 377 · prototype

```
auto boost::hana::is_valid_t::operator ()(F &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665872)

<a id="sym-1665328"></a>

## boost::hana::is_valid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 380 · prototype

```
auto boost::hana::is_valid_t::operator ()(F &&,Args &&...) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665873)

<a id="sym-1665329"></a>

## boost::hana::__anondb33f7f90502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 406 · function

```
boost::hana::__anondb33f7f90502(basic_type<T>...)
```

Лямбда AST · строки 406–408

```
406 Захват лямбды — []
407 Возвращает hana::type_c<F<T...>>
```

<a id="sym-1665330"></a>

## boost::hana::__anondb33f7f90602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 437 · function

```
boost::hana::__anondb33f7f90602(basic_type<T>...)
```

Лямбда AST · строки 437–439

```
437 Захват лямбды — []
438 Возвращает hana::type_c<typename F<T...>::type>
```

<a id="sym-1665331"></a>

## boost::hana::__anondb33f7f90702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 468 · function

```
boost::hana::__anondb33f7f90702(basic_type<T>...)
```

Лямбда AST · строки 468–470

```
468 Захват лямбды — []
469 Возвращает hana::type_c<typename F::template apply<T...>::type>
```

<a id="sym-1665332"></a>

## boost::hana::__anondb33f7f90802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 513 · function

```
boost::hana::__anondb33f7f90802(auto f)
```

Лямбда AST · строки 513–517

```
513 Захват лямбды — []
514 Возвращает [](basic_type<T>...) { return decltype(f)::apply<T...>::type{}; }
```

<a id="sym-1665333"></a>

## boost::hana::__anondb33f7f90802::__anondb33f7f90902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 514 · function

```
boost::hana::__anondb33f7f90802::__anondb33f7f90902(basic_type<T>...)
```

Лямбда AST · строки 514–516

```
514 Захват лямбды — []
515 Возвращает decltype(f)::apply<T...>::type{}
```

<a id="sym-1665334"></a>

## boost::hana::make_integral_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/type.hpp, строка 524 · function

```
integral_t<F> boost::hana::make_integral_t::operator ()(F const &) const
```

AST · строки 524–525

```
525 Возвращает {}
```

<a id="sym-1665335"></a>

## boost::hana::__anon3f8572890102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/unfold_left.hpp, строка 70 · function

```
boost::hana::__anon3f8572890102(auto&& state, auto&& f)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — []
71 Возвращает tag-dispatched
```

<a id="sym-1665336"></a>

## boost::hana::__anond1f4d61c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/unfold_right.hpp, строка 70 · function

```
boost::hana::__anond1f4d61c0102(auto&& state, auto&& f)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — []
71 Возвращает tag-dispatched
```

<a id="sym-1665337"></a>

## boost::hana::union_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/union.hpp, строка 26 · prototype

```
auto boost::hana::union_t::operator ()(Xs &&,Ys &&) const
```

[Разбор связанной реализации](symbols-1666.md#sym-1665887)

<a id="sym-1665338"></a>

## boost::hana::__anon45f54e2e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/unique.hpp, строка 72 · function

```
boost::hana::__anon45f54e2e0102(auto&& xs[, auto&& predicate])
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — []
73 Возвращает tag-dispatched
```

<a id="sym-1665339"></a>

## boost::hana::value_of_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/value.hpp, строка 92 · function

```
decltype(auto) boost::hana::value_of_t::operator ()(T const &) const
```

AST · строки 92–93

```
93 Возвращает hana::value<T>()
```

<a id="sym-1665340"></a>

## boost::hana::__anon97cc5bca0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/zip.hpp, строка 45 · function

```
boost::hana::__anon97cc5bca0102(auto&& x1, ..., auto&& xn)
```

Лямбда AST · строки 45–47

```
45 Захват лямбды — []
46 Возвращает tag-dispatched
```

<a id="sym-1665341"></a>

## boost::hana::__anon8c76f6c50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/zip_shortest.hpp, строка 45 · function

```
boost::hana::__anon8c76f6c50102(auto&& x1, ..., auto&& xn)
```

Лямбда AST · строки 45–47

```
45 Захват лямбды — []
46 Возвращает tag-dispatched
```

<a id="sym-1665342"></a>

## boost::hana::__anon806804a00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/zip_shortest_with.hpp, строка 46 · function

```
boost::hana::__anon806804a00102(auto&& f, auto&& x1, ..., auto&& xn)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — []
47 Возвращает tag-dispatched
```

<a id="sym-1665343"></a>

## boost::hana::__anon8d8e54c50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/fwd/zip_with.hpp, строка 46 · function

```
boost::hana::__anon8d8e54c50102(auto&& f, auto&& x1, ..., auto&& xn)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — []
47 Возвращает tag-dispatched
```

<a id="sym-1665344"></a>

## boost::hana::greater_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater.hpp, строка 29 · function

```
decltype(auto) boost::hana::greater_t::operator ()(X && x,Y && y) const
```

AST · строки 29–46

```
30 Операция — using T = typename hana::tag_of<X>::type;
31 Операция — using U = typename hana::tag_of<Y>::type;
32 Операция — using Greater = BOOST_HANA_DISPATCH_IF(decltype(greater_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Orderable<T>::value, "hana::greater(x, y) requires 'x' to be Orderable");
41   Операция — static_assert(hana::Orderable<U>::value, "hana::greater(x, y) requires 'y' to be Orderable");
45 Возвращает Greater::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665345"></a>

## boost::hana::greater_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater.hpp, строка 51 · function

```
decltype(auto) boost::hana::greater_impl::apply(X && x,Y && y)
```

AST · строки 51–54

```
52 Возвращает hana::less(static_cast<Y&&>(y), static_cast<X&&>(x))
```

<a id="sym-1665346"></a>

## boost::hana::greater_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater.hpp, строка 64 · function

```
decltype(auto) boost::hana::greater_impl::apply(X && x,Y && y)
```

AST · строки 64–67

```
65 Возвращает hana::greater(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665347"></a>

## boost::hana::greater_equal_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater_equal.hpp, строка 30 · function

```
decltype(auto) boost::hana::greater_equal_t::operator ()(X && x,Y && y) const
```

AST · строки 30–48

```
31 Операция — using T = typename hana::tag_of<X>::type;
32 Операция — using U = typename hana::tag_of<Y>::type;
33 Операция — using GreaterEqual = BOOST_HANA_DISPATCH_IF( decltype(greater_equal_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Orderable<T>::value, "hana::greater_equal(x, y) requires 'x' to be Orderable");
43   Операция — static_assert(hana::Orderable<U>::value, "hana::greater_equal(x, y) requires 'y' to be Orderable");
47 Возвращает GreaterEqual::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665348"></a>

## boost::hana::greater_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater_equal.hpp, строка 54 · function

```
decltype(auto) boost::hana::greater_equal_impl::apply(X x,Y y)
```

AST · строки 54–57

```
55 Возвращает hana::not_(hana::less(static_cast<X&&>(x), static_cast<Y&&>(y)))
```

<a id="sym-1665349"></a>

## boost::hana::greater_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/greater_equal.hpp, строка 67 · function

```
decltype(auto) boost::hana::greater_equal_impl::apply(X && x,Y && y)
```

AST · строки 67–70

```
68 Возвращает hana::greater_equal(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665350"></a>

## boost::hana::group_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 33 · function

```
auto boost::hana::group_t::operator ()(Xs && xs) const
```

AST · строки 33–45

```
34 Операция — using S = typename hana::tag_of<Xs>::type;
35 Операция — using Group = BOOST_HANA_DISPATCH_IF(group_impl<S>, hana::Sequence<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Sequence<S>::value, "hana::group(xs) requires 'xs' to be a Sequence");
44 Возвращает Group::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665351"></a>

## boost::hana::group_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 48 · function

```
auto boost::hana::group_t::operator ()(Xs && xs,Predicate && pred) const
```

AST · строки 48–61

```
49 Операция — using S = typename hana::tag_of<Xs>::type;
50 Операция — using Group = BOOST_HANA_DISPATCH_IF(group_impl<S>, hana::Sequence<S>::value );
54 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
55   Операция — static_assert(hana::Sequence<S>::value, "hana::group(xs, predicate) requires 'xs' to be a Sequence");
59 Возвращает Group::apply(static_cast<Xs&&>(xs), static_cast<Predicate&&>(pred))
```

<a id="sym-1665352"></a>

## boost::hana::detail::get_subsequence_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 66 · function

```
auto boost::hana::detail::get_subsequence_(Xs && xs,std::index_sequence<i...>)
```

AST · строки 66–69

```
67 Операция — using S = typename hana::tag_of<Xs>::type;
68 Возвращает hana::make<S>(hana::at_c<i>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665353"></a>

## boost::hana::detail::group_indices::compute_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 85 · function

```
auto boost::hana::detail::group_indices::compute_info()
```

AST · строки 85–97

```
86 Объявляет — detail::array<std::size_t, n_groups> sizes{}, offsets{};
87 Цикл — for (std::size_t g = 0, i = 0, offset = 0; g < n_groups; ++g)
88   Записывает в offsets[g] значение offset
90   Записывает в sizes[g] значение 1
91   Цикл с условием — while (i < sizeof...(b) && bs[i++])
92     Операция — ++sizes[g]
94   Обновляет offset операцией += с sizes[g]
96 Возвращает std::make_pair(offsets, sizes)
```

<a id="sym-1665354"></a>

## boost::hana::detail::group_indices::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 104 · function

```
auto boost::hana::detail::group_indices::finish(Xs && xs,std::index_sequence<i...>)
```

AST с фрагментами · строки 104–114

```
105 Возвращает hana::make<S>( detail::get_subsequence_( static_cast<Xs&&>(xs), typename offset_by< group_offsets[i], std::make_index_sequence<group_sizes[i]> >::type{} )... )
```

<a id="sym-1665355"></a>

## boost::hana::group_impl::group_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 122 · function

```
auto boost::hana::group_impl::group_helper(Xs && xs,Pred && pred,std::index_sequence<0,i...>)
```

AST · строки 122–130

```
123 Операция — using info = detail::group_indices<static_cast<bool>(decltype( pred(hana::at_c<i - 1>(static_cast<Xs&&>(xs)), hana::at_c<i>(static_cast<Xs&&>(xs))) )::value)...>;
127 Возвращает info::template finish<S>(static_cast<Xs&&>(xs), std::make_index_sequence<info::n_groups>{} )
```

<a id="sym-1665356"></a>

## boost::hana::group_impl::group_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 134 · function

```
auto boost::hana::group_impl::group_helper(Xs && xs,Pred &&,std::index_sequence<0>)
```

AST · строки 134–136

```
135 Возвращает hana::make<S>(static_cast<Xs&&>(xs))
```

<a id="sym-1665357"></a>

## boost::hana::group_impl::group_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 140 · function

```
auto boost::hana::group_impl::group_helper(Xs &&,Pred &&,std::index_sequence<>)
```

AST · строки 140–142

```
141 Возвращает hana::make<S>()
```

<a id="sym-1665358"></a>

## boost::hana::group_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 145 · function

```
auto boost::hana::group_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 145–150

```
146 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
147 Возвращает group_helper(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred), std::make_index_sequence<len>{})
```

<a id="sym-1665359"></a>

## boost::hana::group_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/group.hpp, строка 153 · function

```
auto boost::hana::group_impl::apply(Xs && xs)
```

AST · строки 153–154

```
154 Возвращает group_impl::apply(static_cast<Xs&&>(xs), hana::equal)
```

<a id="sym-1665360"></a>

## boost::hana::hash_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 28 · function

```
auto boost::hana::hash_t::operator ()(X const & x) const
```

AST · строки 28–40

```
29 Операция — using Tag = typename hana::tag_of<X>::type;
30 Операция — using Hash = BOOST_HANA_DISPATCH_IF(hash_impl<Tag>, hana::Hashable<Tag>::value );
34 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
35   Операция — static_assert(hana::Hashable<Tag>::value, "hana::hash(x) requires 'x' to be Hashable");
39 Возвращает Hash::apply(x)
```

<a id="sym-1665361"></a>

## boost::hana::hash_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 46 · prototype

```
auto boost::hana::hash_impl::apply(X const &)
```

[Разбор связанной реализации](symbols-1666.md#sym-1665367)

<a id="sym-1665362"></a>

## boost::hana::detail::hash_integral_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 56 · function

```
auto boost::hana::detail::hash_integral_helper::apply(X const &)
```

AST с фрагментами · строки 56–58

```
57 Возвращает hana::type_c<hana::integral_constant<Member T::*, X::value>>
```

<a id="sym-1665363"></a>

## boost::hana::detail::hash_integral_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 66 · function

```
auto boost::hana::detail::hash_integral_helper::apply(X const &)
```

AST · строки 66–69

```
67 Объявляет — constexpr signed long long x = X::value;
68 Возвращает hana::type_c<hana::integral_constant<signed long long, x>>
```

<a id="sym-1665364"></a>

## boost::hana::detail::hash_integral_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 77 · function

```
auto boost::hana::detail::hash_integral_helper::apply(X const &)
```

AST · строки 77–80

```
78 Объявляет — constexpr unsigned long long x = X::value;
79 Возвращает hana::type_c<hana::integral_constant<unsigned long long, x>>
```

<a id="sym-1665365"></a>

## boost::hana::detail::hash_integral_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 86 · function

```
auto boost::hana::detail::hash_integral_helper::apply(X const &)
```

AST · строки 86–88

```
87 Возвращает hana::type_c<hana::integral_constant<bool, X::value>>
```

<a id="sym-1665366"></a>

## boost::hana::detail::hash_integral_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 94 · function

```
auto boost::hana::detail::hash_integral_helper::apply(X const &)
```

AST · строки 94–100

```
95 Операция — using T = std::conditional<std::is_signed<char>::value, signed long long, unsigned long long >::type;
98 Объявляет — constexpr T x = X::value;
99 Возвращает hana::type_c<hana::integral_constant<T, x>>
```

<a id="sym-1665367"></a>

## boost::hana::hash_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/hash.hpp, строка 107 · function

```
auto boost::hana::hash_impl::apply(X const & x)
```

AST · строки 107–110

```
108 Операция — using T = typename std::remove_cv<decltype(X::value)>::type;
109 Возвращает detail::hash_integral_helper<T>::apply(x)
```

<a id="sym-1665368"></a>

## boost::hana::if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/if.hpp, строка 24 · function

```
decltype(auto) boost::hana::if_t::operator ()(Cond && cond,Then && then_,Else && else_) const
```

AST · строки 24–38

```
25 Операция — using Bool = typename hana::tag_of<Cond>::type;
26 Операция — using If = BOOST_HANA_DISPATCH_IF(if_impl<Bool>, hana::Logical<Bool>::value );
30 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
31   Операция — static_assert(hana::Logical<Bool>::value, "hana::if_(cond, then, else) requires 'cond' to be a Logical");
35 Возвращает If::apply(static_cast<Cond&&>(cond), static_cast<Then&&>(then_), static_cast<Else&&>(else_))
```

<a id="sym-1665369"></a>

## boost::hana::detail::hold::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/if.hpp, строка 45 · function

```
T && boost::hana::detail::hold::operator ()()
```

Границы Ctags · строки 45–45

```
45 Возвращает static_cast<T&&>(value)
```

<a id="sym-1665370"></a>

## boost::hana::if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/if.hpp, строка 52 · function

```
auto boost::hana::if_impl::apply(C && c,T && t,E && e)
```

AST · строки 52–57

```
53 Возвращает hana::eval_if(static_cast<C&&>(c), detail::hold<T&&>{static_cast<T&&>(t)}, detail::hold<E&&>{static_cast<E&&>(e)} )
```

<a id="sym-1665371"></a>

## boost::hana::index_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/index_if.hpp, строка 33 · function

```
auto boost::hana::index_if_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 33–45

```
34 Операция — using S = typename hana::tag_of<Xs>::type;
35 Операция — using IndexIf = BOOST_HANA_DISPATCH_IF(index_if_impl<S>, hana::Iterable<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Iterable<S>::value, "hana::index_if(xs, pred) requires 'xs' to be a Iterable");
44 Возвращает IndexIf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665372"></a>

## boost::hana::index_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/index_if.hpp, строка 78 · function

```
detail::iterate_while<0,decltype(hana::length (xs)) ::value,false>::f boost::hana::index_if_impl::apply(Xs const & xs,Pred const &)
```

AST · строки 78–82

```
82 Возвращает {}
```

<a id="sym-1665373"></a>

## boost::hana::index_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/index_if.hpp, строка 88 · function

```
detail::iterate_while<0,static_cast<std::size_t> (-1),false>::f boost::hana::index_if_impl::apply(Xs const &,Pred const &)
```

AST · строки 88–92

```
92 Возвращает {}
```

<a id="sym-1665374"></a>

## boost::hana::index_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/index_if.hpp, строка 99 · function

```
detail::index_if<Pred,Xs...>::type boost::hana::index_if_impl::apply(basic_tuple<Xs...> const &,Pred const &)
```

AST · строки 99–101

```
101 Возвращает {}
```

<a id="sym-1665375"></a>

## boost::hana::insert_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/insert.hpp, строка 27 · function

```
decltype(auto) boost::hana::insert_t::operator ()(Set && set,Args &&...args) const
```

AST · строки 27–32

```
28 Возвращает insert_impl<typename hana::tag_of<Set>::type>::apply( static_cast<Set&&>(set), static_cast<Args&&>(args)... )
```

<a id="sym-1665376"></a>

## boost::hana::insert_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/insert.hpp, строка 38 · prototype

```
auto boost::hana::insert_impl::apply(Args &&...)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665377"></a>

## boost::hana::insert_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/insert.hpp, строка 44 · function

```
auto boost::hana::insert_impl::apply(Xs && xs,N const & n,Element && e)
```

AST · строки 44–48

```
45 Возвращает hana::concat(hana::append(hana::take_front(xs, n), static_cast<Element&&>(e)), hana::drop_front(xs, n))
```

<a id="sym-1665378"></a>

## boost::hana::insert_range_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/insert_range.hpp, строка 28 · function

```
auto boost::hana::insert_range_t::operator ()(Xs && xs,N && n,Elements && elements) const
```

AST · строки 28–46

```
29 Операция — using S = typename hana::tag_of<Xs>::type;
30 Операция — using InsertRange = BOOST_HANA_DISPATCH_IF(insert_range_impl<S>, hana::Sequence<Xs>::value && hana::Foldable<Elements>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Sequence<Xs>::value, "hana::insert_range(xs, n, elements) requires 'xs' to be a Sequence");
39   Операция — static_assert(hana::Foldable<Elements>::value, "hana::insert_range(xs, n, elements) requires 'elements' to be a Foldable");
43 Возвращает InsertRange::apply(static_cast<Xs&&>(xs), static_cast<N&&>(n), static_cast<Elements&&>(elements))
```

<a id="sym-1665379"></a>

## boost::hana::insert_range_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/insert_range.hpp, строка 52 · function

```
auto boost::hana::insert_range_impl::apply(Xs && xs,N const & n,Elements && e)
```

AST · строки 52–60

```
53 Возвращает hana::concat( hana::concat( hana::take_front(xs, n), hana::to<S>(static_cast<Elements&&>(e)) ), hana::drop_front(xs, n) )
```

<a id="sym-1665380"></a>

## boost::hana::intersection_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersection.hpp, строка 22 · function

```
auto boost::hana::intersection_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 22–29

```
23 Операция — using S = typename hana::tag_of<Xs>::type;
24 Операция — using Intersection = BOOST_HANA_DISPATCH_IF(intersection_impl<S>, true );
28 Возвращает Intersection::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1665381"></a>

## boost::hana::intersection_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersection.hpp, строка 35 · prototype

```
auto boost::hana::intersection_impl::apply(Args &&...)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665382"></a>

## boost::hana::intersperse_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersperse.hpp, строка 30 · function

```
auto boost::hana::intersperse_t::operator ()(Xs && xs,Z && z) const
```

AST · строки 30–42

```
31 Операция — using S = typename hana::tag_of<Xs>::type;
32 Операция — using Intersperse = BOOST_HANA_DISPATCH_IF(intersperse_impl<S>, hana::Sequence<S>::value );
36 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
37   Операция — static_assert(hana::Sequence<S>::value, "hana::intersperse(xs, z) requires 'xs' to be a Sequence");
41 Возвращает Intersperse::apply(static_cast<Xs&&>(xs), static_cast<Z&&>(z))
```

<a id="sym-1665383"></a>

## boost::hana::intersperse_impl::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersperse.hpp, строка 49 · function

```
decltype(auto) boost::hana::intersperse_impl::pick(Xs &&,Z && z,hana::false_)
```

AST · строки 49–50

```
50 Возвращает static_cast<Z&&>(z)
```

<a id="sym-1665384"></a>

## boost::hana::intersperse_impl::pick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersperse.hpp, строка 54 · function

```
decltype(auto) boost::hana::intersperse_impl::pick(Xs && xs,Z &&,hana::true_)
```

AST · строки 54–55

```
55 Возвращает hana::at_c<(i + 1) / 2>(static_cast<Xs&&>(xs))
```

<a id="sym-1665385"></a>

## boost::hana::intersperse_impl::intersperse_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersperse.hpp, строка 59 · function

```
auto boost::hana::intersperse_impl::intersperse_helper(Xs && xs,Z && z,std::index_sequence<i...>)
```

AST · строки 59–64

```
60 Возвращает hana::make<S>( pick<i>(static_cast<Xs&&>(xs), static_cast<Z&&>(z), hana::bool_c<(i % 2 == 0)>)... )
```

<a id="sym-1665386"></a>

## boost::hana::intersperse_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/intersperse.hpp, строка 67 · function

```
auto boost::hana::intersperse_impl::apply(Xs && xs,Z && z)
```

AST · строки 67–72

```
68 Объявляет — constexpr std::size_t size = decltype(hana::length(xs))::value;
69 Объявляет — constexpr std::size_t new_size = size == 0 ? 0 : (size * 2) - 1;
70 Возвращает intersperse_helper(static_cast<Xs&&>(xs), static_cast<Z&&>(z), std::make_index_sequence<new_size>{})
```

<a id="sym-1665387"></a>

## boost::hana::is_disjoint_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_disjoint.hpp, строка 25 · function

```
auto boost::hana::is_disjoint_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 25–43

```
26 Операция — using S1 = typename hana::tag_of<Xs>::type;
27 Операция — using S2 = typename hana::tag_of<Ys>::type;
28 Операция — using IsDisjoint = BOOST_HANA_DISPATCH_IF( decltype(is_disjoint_impl<S1, S2>{}), hana::Searchable<S1>::value && hana::Searchable<S2>::value );
34 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
35   Операция — static_assert(hana::Searchable<S1>::value, "hana::is_disjoint(xs, ys) requires 'xs' to be Searchable");
38   Операция — static_assert(hana::Searchable<S2>::value, "hana::is_disjoint(xs, ys) requires 'ys' to be Searchable");
42 Возвращает IsDisjoint::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1665388"></a>

## boost::hana::detail::in_by_reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_disjoint.hpp, строка 51 · function

```
auto boost::hana::detail::in_by_reference::operator ()(X const & x) const
```

Возвращает результат hana::contains с аргументами ys, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–52

```
52 Возвращает hana::contains(ys, x)
```

<a id="sym-1665389"></a>

## boost::hana::is_disjoint_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_disjoint.hpp, строка 59 · function

```
auto boost::hana::is_disjoint_impl::apply(Xs const & xs,Ys const & ys)
```

Возвращает результат hana::none_of с аргументами xs, detail::in_by_reference<Ys>{ys}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает hana::none_of(xs, detail::in_by_reference<Ys>{ys})
```

<a id="sym-1665390"></a>

## boost::hana::is_empty_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_empty.hpp, строка 23 · function

```
auto boost::hana::is_empty_t::operator ()(Xs const & xs) const
```

AST · строки 23–35

```
24 Операция — using It = typename hana::tag_of<Xs>::type;
25 Операция — using IsEmpty = BOOST_HANA_DISPATCH_IF(is_empty_impl<It>, hana::Iterable<It>::value );
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Iterable<It>::value, "hana::is_empty(xs) requires 'xs' to be an Iterable");
34 Возвращает IsEmpty::apply(xs)
```

<a id="sym-1665391"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_empty.hpp, строка 41 · prototype

```
auto boost::hana::is_empty_impl::apply(Args &&...)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665392"></a>

## boost::hana::is_subset_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_subset.hpp, строка 29 · function

```
auto boost::hana::is_subset_t::operator ()(Xs && xs,Ys && ys) const
```

AST с фрагментами · строки 29–52

```
30 Операция — using S1 = typename hana::tag_of<Xs>::type;
31 Операция — using S2 = typename hana::tag_of<Ys>::type;
32 Операция — using IsSubset = BOOST_HANA_DISPATCH_IF( decltype(is_subset_impl<S1, S2>{}), hana::Searchable<S1>::value && hana::Searchable<S2>::value && !is_default<is_subset_impl<S1, S2>>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Searchable<S1>::value, "hana::is_subset(xs, ys) requires 'xs' to be Searchable");
43   Операция — static_assert(hana::Searchable<S2>::value, "hana::is_subset(xs, ys) requires 'ys' to be Searchable");
46   Операция — static_assert(!is_default<is_subset_impl<S1, S2>>::value, "hana::is_subset(xs, ys) requires 'xs' and 'ys' to be embeddable " "in a common Searchable");
51 Возвращает IsSubset::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1665393"></a>

## boost::hana::is_subset_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_subset.hpp, строка 58 · prototype

```
auto boost::hana::is_subset_impl::apply(Args &&...)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665394"></a>

## boost::hana::is_subset_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_subset.hpp, строка 64 · function

```
decltype(auto) boost::hana::is_subset_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 64–67

```
65 Возвращает hana::all_of(static_cast<Xs&&>(xs), hana::partial(hana::contains, static_cast<Ys&&>(ys)))
```

<a id="sym-1665395"></a>

## boost::hana::is_subset_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/is_subset.hpp, строка 77 · function

```
decltype(auto) boost::hana::is_subset_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 77–80

```
78 Возвращает hana::is_subset(hana::to<C>(static_cast<Xs&&>(xs)), hana::to<C>(static_cast<Ys&&>(ys)))
```

<a id="sym-1665396"></a>

## boost::hana::keys_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/keys.hpp, строка 26 · function

```
auto boost::hana::keys_t::operator ()(Map && map) const
```

AST · строки 26–30

```
27 Возвращает keys_impl<typename hana::tag_of<Map>::type>::apply( static_cast<Map&&>(map) )
```

<a id="sym-1665397"></a>

## boost::hana::keys_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/keys.hpp, строка 36 · prototype

```
auto boost::hana::keys_impl::apply(Args &&...)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665398"></a>

## boost::hana::keys_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/keys.hpp, строка 42 · function

```
auto boost::hana::keys_impl::apply(Object const &)
```

AST · строки 42–44

```
43 Возвращает hana::transform(hana::accessors<S>(), hana::first)
```

<a id="sym-1665399"></a>

## boost::hana::lazy_apply_t::lazy_apply_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 52 · function

```
boost::hana::lazy_apply_t::lazy_apply_t(detail::lazy_secret,T &&...t)
```

AST · строки 52–54

```
53 Инициализирует — : storage_{static_cast<T&&>(t)...}
54 Пустое тело функции.
```

<a id="sym-1665400"></a>

## boost::hana::lazy_value_t::lazy_value_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 63 · function

```
boost::hana::lazy_value_t::lazy_value_t(detail::lazy_secret,Y && y)
```

AST · строки 63–65

```
64 Инициализирует — : storage_{static_cast<Y&&>(y)}
65 Пустое тело функции.
```

<a id="sym-1665401"></a>

## boost::hana::lazy_value_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 75 · function

```
lazy_apply_t<std::make_index_sequence<sizeof...(Args)>,X,typename detail::decay<Args>::type...> boost::hana::lazy_value_t::operator ()(Args &&...args) const
```

AST · строки 75–78

```
76 Возвращает {detail::lazy_secret{}, hana::at_c<0>(storage_), static_cast<Args&&>(args)...}
```

<a id="sym-1665402"></a>

## boost::hana::lazy_value_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 84 · function

```
lazy_apply_t<std::make_index_sequence<sizeof...(Args)>,X,typename detail::decay<Args>::type...> boost::hana::lazy_value_t::operator ()(Args &&...args)
```

AST · строки 84–89

```
85 Возвращает {detail::lazy_secret{}, static_cast<X&&>(hana::at_c<0>(storage_)), static_cast<Args&&>(args)... }
```

<a id="sym-1665403"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 98 · function

```
lazy_value_t<typename detail::decay<X>::type> boost::hana::make_impl::apply(X && x)
```

AST · строки 98–100

```
99 Возвращает {detail::lazy_secret{}, static_cast<X&&>(x)}
```

<a id="sym-1665404"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 119 · function

```
decltype(auto) boost::hana::eval_impl::apply(lazy_apply_t<std::index_sequence<n...>,F,Args...> const & expr)
```

AST · строки 119–123

```
120 Возвращает hana::at_c<0>(expr.storage_)( hana::at_c<n+1>(expr.storage_)... )
```

<a id="sym-1665405"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 127 · function

```
decltype(auto) boost::hana::eval_impl::apply(lazy_apply_t<std::index_sequence<n...>,F,Args...> & expr)
```

AST · строки 127–131

```
128 Возвращает hana::at_c<0>(expr.storage_)( hana::at_c<n+1>(expr.storage_)... )
```

<a id="sym-1665406"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 135 · function

```
decltype(auto) boost::hana::eval_impl::apply(lazy_apply_t<std::index_sequence<n...>,F,Args...> && expr)
```

AST · строки 135–139

```
136 Возвращает static_cast<F&&>(hana::at_c<0>(expr.storage_))( static_cast<Args&&>(hana::at_c<n+1>(expr.storage_))... )
```

<a id="sym-1665407"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 143 · function

```
X const & boost::hana::eval_impl::apply(lazy_value_t<X> const & expr)
```

Границы Ctags · строки 143–144

```
144 Возвращает hana::at_c<0>(expr.storage_)
```

<a id="sym-1665408"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 147 · function

```
X & boost::hana::eval_impl::apply(lazy_value_t<X> & expr)
```

Границы Ctags · строки 147–148

```
148 Возвращает hana::at_c<0>(expr.storage_)
```

<a id="sym-1665409"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 151 · function

```
X boost::hana::eval_impl::apply(lazy_value_t<X> && expr)
```

AST · строки 151–152

```
152 Возвращает static_cast<X&&>(hana::at_c<0>(expr.storage_))
```

<a id="sym-1665410"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 161 · function

```
auto boost::hana::transform_impl::apply(Expr && expr,F && f)
```

AST · строки 161–165

```
162 Возвращает hana::make_lazy(hana::compose(static_cast<F&&>(f), hana::eval))( static_cast<Expr&&>(expr) )
```

<a id="sym-1665411"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 175 · function

```
lazy_value_t<typename detail::decay<X>::type> boost::hana::lift_impl::apply(X && x)
```

AST · строки 175–177

```
176 Возвращает {detail::lazy_secret{}, static_cast<X&&>(x)}
```

<a id="sym-1665412"></a>

## boost::hana::ap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 183 · function

```
decltype(auto) boost::hana::ap_impl::apply(F && f,X && x)
```

AST · строки 183–187

```
184 Возвращает hana::make_lazy(hana::on(hana::apply, hana::eval))( static_cast<F&&>(f), static_cast<X&&>(x) )
```

<a id="sym-1665413"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 196 · function

```
decltype(auto) boost::hana::flatten_impl::apply(Expr && expr)
```

AST · строки 196–200

```
197 Возвращает hana::make_lazy(hana::compose(hana::eval, hana::eval))( static_cast<Expr&&>(expr) )
```

<a id="sym-1665414"></a>

## boost::hana::extract_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 209 · function

```
decltype(auto) boost::hana::extract_impl::apply(Expr && expr)
```

AST · строки 209–210

```
210 Возвращает hana::eval(static_cast<Expr&&>(expr))
```

<a id="sym-1665415"></a>

## boost::hana::duplicate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 216 · function

```
decltype(auto) boost::hana::duplicate_impl::apply(Expr && expr)
```

AST · строки 216–217

```
217 Возвращает hana::make_lazy(static_cast<Expr&&>(expr))
```

<a id="sym-1665416"></a>

## boost::hana::extend_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lazy.hpp, строка 223 · function

```
decltype(auto) boost::hana::extend_impl::apply(Expr && expr,F && f)
```

AST · строки 223–225

```
224 Возвращает hana::make_lazy(static_cast<F&&>(f))(static_cast<Expr&&>(expr))
```

<a id="sym-1665417"></a>

## boost::hana::length_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/length.hpp, строка 25 · function

```
auto boost::hana::length_t::operator ()(Xs const & xs) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Length = BOOST_HANA_DISPATCH_IF(length_impl<S>, hana::Foldable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Foldable<S>::value, "hana::length(xs) requires 'xs' to be Foldable");
36 Возвращает Length::apply(xs)
```

<a id="sym-1665418"></a>

## boost::hana::detail::argn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/length.hpp, строка 43 · function

```
hana::size_t<sizeof...(Xs)> boost::hana::detail::argn::operator ()(Xs const &...) const
```

AST · строки 43–44

```
44 Возвращает {}
```

<a id="sym-1665419"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/length.hpp, строка 51 · function

```
auto boost::hana::length_impl::apply(Xs const & xs)
```

Возвращает результат hana::unpack с аргументами xs, detail::argn{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает hana::unpack(xs, detail::argn{})
```

<a id="sym-1665420"></a>

## boost::hana::less_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 41 · function

```
auto boost::hana::less_t::operator ()(X && x,Y && y) const
```

AST с фрагментами · строки 41–63

```
42 Операция — using T = typename hana::tag_of<X>::type;
43 Операция — using U = typename hana::tag_of<Y>::type;
44 Операция — using Less = BOOST_HANA_DISPATCH_IF(decltype(less_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value && !is_default<less_impl<T, U>>::value );
50 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
51   Операция — static_assert(hana::Orderable<T>::value, "hana::less(x, y) requires 'x' to be Orderable");
54   Операция — static_assert(hana::Orderable<U>::value, "hana::less(x, y) requires 'y' to be Orderable");
57   Операция — static_assert(!is_default<less_impl<T, U>>::value, "hana::less(x, y) requires 'x' and 'y' to be embeddable " "in a common Orderable");
62 Возвращает Less::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665421"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 69 · prototype

```
auto boost::hana::less_impl::apply(Args &&...)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665422"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 80 · function

```
decltype(auto) boost::hana::less_impl::apply(X && x,Y && y)
```

AST · строки 80–83

```
81 Возвращает hana::less(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665423"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 92 · function

```
decltype(auto) boost::hana::less_impl::apply(X && x,Y && y)
```

AST · строки 92–93

```
93 Возвращает static_cast<X&&>(x) < static_cast<Y&&>(y)
```

<a id="sym-1665424"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 105 · function

```
auto boost::hana::less_impl::apply(X const &,Y const &)
```

AST · строки 105–109

```
106 Объявляет — constexpr auto is_less = hana::less(hana::value<X>(), hana::value<Y>());
107 Объявляет — constexpr bool truth_value = hana::if_(is_less, true, false);
108 Возвращает hana::bool_c<truth_value>
```

<a id="sym-1665425"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 118 · function

```
decltype(auto) boost::hana::less_impl::apply(X const & x,Y const & y)
```

AST · строки 118–126

```
119 Возвращает hana::or_( hana::less(hana::first(x), hana::first(y)), hana::and_( hana::less_equal(hana::first(x), hana::first(y)), hana::less(hana::second(x), hana::second(y)) ) )
```

<a id="sym-1665426"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less.hpp, строка 137 · function

```
auto boost::hana::less_impl::apply(Xs const & xs,Ys const & ys)
```

Возвращает результат hana::lexicographical_compare с аргументами xs, ys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–138

```
138 Возвращает hana::lexicographical_compare(xs, ys)
```

<a id="sym-1665427"></a>

## boost::hana::less_equal_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less_equal.hpp, строка 31 · function

```
auto boost::hana::less_equal_t::operator ()(X && x,Y && y) const
```

AST · строки 31–49

```
32 Операция — using T = typename hana::tag_of<X>::type;
33 Операция — using U = typename hana::tag_of<Y>::type;
34 Операция — using LessEqual = BOOST_HANA_DISPATCH_IF( decltype(less_equal_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value );
40 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
41   Операция — static_assert(hana::Orderable<T>::value, "hana::less_equal(x, y) requires 'x' to be Orderable");
44   Операция — static_assert(hana::Orderable<U>::value, "hana::less_equal(x, y) requires 'y' to be Orderable");
48 Возвращает LessEqual::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665428"></a>

## boost::hana::less_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less_equal.hpp, строка 55 · function

```
decltype(auto) boost::hana::less_equal_impl::apply(X && x,Y && y)
```

AST · строки 55–58

```
56 Возвращает hana::not_(hana::less(static_cast<Y&&>(y), static_cast<X&&>(x)))
```

<a id="sym-1665429"></a>

## boost::hana::less_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/less_equal.hpp, строка 68 · function

```
decltype(auto) boost::hana::less_equal_impl::apply(X && x,Y && y)
```

AST · строки 68–71

```
69 Возвращает hana::less_equal(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665430"></a>

## boost::hana::lexicographical_compare_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 29 · function

```
auto boost::hana::lexicographical_compare_t::operator ()(Xs const & xs,Ys const & ys) const
```

Возвращает результат hana::lexicographical_compare с аргументами xs, ys, hana::less. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает hana::lexicographical_compare(xs, ys, hana::less)
```

<a id="sym-1665431"></a>

## boost::hana::lexicographical_compare_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 34 · function

```
auto boost::hana::lexicographical_compare_t::operator ()(Xs const & xs,Ys const & ys,Pred const & pred) const
```

AST · строки 34–52

```
35 Операция — using It1 = typename hana::tag_of<Xs>::type;
36 Операция — using It2 = typename hana::tag_of<Ys>::type;
37 Операция — using LexicographicalCompare = BOOST_HANA_DISPATCH_IF( lexicographical_compare_impl<It1>, hana::Iterable<It1>::value && hana::Iterable<It2>::value );
43 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
44   Операция — static_assert(hana::Iterable<It1>::value, "hana::lexicographical_compare(xs, ys, pred) requires 'xs' to be Iterable");
47   Операция — static_assert(hana::Iterable<It2>::value, "hana::lexicographical_compare(xs, ys, pred) requires 'ys' to be Iterable");
51 Возвращает LexicographicalCompare::apply(xs, ys, pred)
```

<a id="sym-1665432"></a>

## boost::hana::lexicographical_compare_impl::helper2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 59 · function

```
auto boost::hana::lexicographical_compare_impl::helper2(Xs const &,Ys const &,Pred const &,hana::true_)
```

AST · строки 59–60

```
60 Возвращает hana::false_c
```

<a id="sym-1665433"></a>

## boost::hana::lexicographical_compare_impl::helper2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 64 · function

```
auto boost::hana::lexicographical_compare_impl::helper2(Xs const & xs,Ys const & ys,Pred const & pred,hana::false_)
```

AST · строки 64–65

```
65 Возвращает apply(hana::drop_front(xs), hana::drop_front(ys), pred)
```

<a id="sym-1665434"></a>

## boost::hana::lexicographical_compare_impl::helper2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 69 · function

```
auto boost::hana::lexicographical_compare_impl::helper2(Xs const & xs,Ys const & ys,Pred const & pred,bool is_greater)
```

AST · строки 69–70

```
70 Возвращает is_greater ? false : apply(hana::drop_front(xs), hana::drop_front(ys), pred)
```

<a id="sym-1665435"></a>

## boost::hana::lexicographical_compare_impl::helper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 75 · function

```
auto boost::hana::lexicographical_compare_impl::helper1(Xs const &,Ys const &,Pred const &,hana::true_)
```

AST · строки 75–76

```
76 Возвращает hana::true_c
```

<a id="sym-1665436"></a>

## boost::hana::lexicographical_compare_impl::helper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 80 · function

```
auto boost::hana::lexicographical_compare_impl::helper1(Xs const & xs,Ys const & ys,Pred const & pred,hana::false_)
```

AST · строки 80–81

```
81 Возвращает helper2(xs, ys, pred, hana::if_(pred(hana::front(ys), hana::front(xs)), hana::true_c, hana::false_c))
```

<a id="sym-1665437"></a>

## boost::hana::lexicographical_compare_impl::helper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 85 · function

```
auto boost::hana::lexicographical_compare_impl::helper1(Xs const & xs,Ys const & ys,Pred const & pred,bool is_less)
```

AST · строки 85–86

```
86 Возвращает is_less ? true : helper2(xs, ys, pred, hana::if_(pred(hana::front(ys), hana::front(xs)), hana::true_c, hana::false_c))
```

<a id="sym-1665438"></a>

## boost::hana::lexicographical_compare_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 91 · function

```
auto boost::hana::lexicographical_compare_impl::helper(Xs const &,Ys const & ys,Pred const &,hana::true_)
```

AST · строки 91–92

```
92 Возвращает hana::not_(hana::is_empty(ys))
```

<a id="sym-1665439"></a>

## boost::hana::lexicographical_compare_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 96 · function

```
auto boost::hana::lexicographical_compare_impl::helper(Xs const & xs,Ys const & ys,Pred const & pred,hana::false_)
```

AST · строки 96–97

```
97 Возвращает helper1(xs, ys, pred, hana::if_(pred(hana::front(xs), hana::front(ys)), hana::true_c, hana::false_c))
```

<a id="sym-1665440"></a>

## boost::hana::lexicographical_compare_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lexicographical_compare.hpp, строка 101 · function

```
auto boost::hana::lexicographical_compare_impl::apply(Xs const & xs,Ys const & ys,Pred const & pred)
```

AST · строки 101–106

```
102 Возвращает helper(xs, ys, pred, hana::bool_c< decltype(hana::is_empty(xs))::value || decltype(hana::is_empty(ys))::value >)
```

<a id="sym-1665441"></a>

## boost::hana::lift_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lift.hpp, строка 26 · function

```
auto boost::hana::lift_t::operator ()(X && x) const
```

AST · строки 26–37

```
27 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
28   Операция — static_assert(hana::Applicative<A>::value, "hana::lift<A> requires 'A' to be an Applicative");
32 Операция — using Lift = BOOST_HANA_DISPATCH_IF(lift_impl<A>, hana::Applicative<A>::value );
36 Возвращает Lift::apply(static_cast<X&&>(x))
```

<a id="sym-1665442"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lift.hpp, строка 43 · prototype

```
auto boost::hana::lift_impl::apply(Args &&...args)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665443"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/lift.hpp, строка 49 · function

```
decltype(auto) boost::hana::lift_impl::apply(X && x)
```

AST · строки 49–50

```
50 Возвращает hana::make<S>(static_cast<X&&>(x))
```

<a id="sym-1665444"></a>

## boost::hana::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 144 · function

```
boost::hana::detail::map_impl::map_impl(P &&...pairs)
```

AST · строки 144–146

```
145 Инициализирует — : storage{static_cast<P&&>(pairs)...}
146 Пустое тело функции.
```

<a id="sym-1665445"></a>

## boost::hana::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 148 · function

```
boost::hana::detail::map_impl::map_impl(Storage && xs)
```

AST · строки 148–150

```
149 Инициализирует — : storage(static_cast<Storage&&>(xs))
150 Пустое тело функции.
```

<a id="sym-1665446"></a>

## boost::hana::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 155 · function

```
boost::hana::detail::map_impl::map_impl()
```

AST · строки 155–157

```
156 Инициализирует — : storage()
157 Пустое тело функции.
```

<a id="sym-1665447"></a>

## boost::hana::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 162 · function

```
boost::hana::detail::map_impl::map_impl(map_impl const & other)
```

AST · строки 162–164

```
163 Инициализирует — : storage(other.storage)
164 Пустое тело функции.
```

<a id="sym-1665448"></a>

## boost::hana::detail::map_impl::map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 169 · function

```
boost::hana::detail::map_impl::map_impl(map_impl && other)
```

AST · строки 169–171

```
170 Инициализирует — : storage(static_cast<Storage&&>(other.storage))
171 Пустое тело функции.
```

<a id="sym-1665449"></a>

## boost::hana::detail::map_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 176 · function

```
map_impl & boost::hana::detail::map_impl::operator =(map_impl && other)
```

Границы Ctags · строки 176–179

```
177 Записывает в storage значение static_cast<Storage&&>(other.storage)
178 Возвращает *this
```

<a id="sym-1665450"></a>

## boost::hana::detail::map_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 184 · function

```
map_impl & boost::hana::detail::map_impl::operator =(map_impl const & other)
```

Границы Ctags · строки 184–187

```
185 Записывает в storage значение other.storage
186 Возвращает *this
```

<a id="sym-1665451"></a>

## boost::hana::detail::map_impl::~map_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 191 · prototype

```
boost::hana::detail::map_impl::~map_impl()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665452"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 217 · function

```
auto boost::hana::make_impl::apply(Pairs &&...pairs)
```

AST · строки 217–247

```
218 Ветка препроцессора — #if defined(BOOST_HANA_CONFIG_ENABLE_DEBUG_MODE)
219   Операция — static_assert(detail::fast_and<hana::Product<Pairs>::value...>::value, "hana::make_map(pairs...) requires all the 'pairs' to be Products");
222   Операция — static_assert(detail::fast_and< hana::Comparable<decltype(hana::first(pairs))>::value... >::value, "hana::make_map(pairs...) requires all the keys to be Comparable");
227   Операция — static_assert(detail::fast_and< hana::Constant< decltype(hana::equal(hana::first(pairs), hana::first(pairs))) >::value... >::value, "hana::make_map(pairs...) requires all the keys to be " "Comparable at compile-time");
238   Операция — static_assert(!detail::has_duplicates<decltype(hana::first(pairs))...>::value, "hana::make_map({keys, values}...) requires all the keys to be unique");
241   Операция — static_assert(!detail::has_duplicates<decltype(hana::hash(hana::first(pairs)))...>::value, "hana::make_map({keys, values}...) requires all the keys to have different hashes");
245 Операция — using Map = typename detail::make_map_type<typename detail::decay<Pairs>::type...>::type;
246 Возвращает Map{hana::make_basic_tuple(static_cast<Pairs&&>(pairs)...)}
```

<a id="sym-1665453"></a>

## boost::hana::keys_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 256 · function

```
decltype(auto) boost::hana::keys_impl::apply(Map && map)
```

AST · строки 256–258

```
257 Возвращает hana::transform(static_cast<Map&&>(map).storage, hana::first)
```

<a id="sym-1665454"></a>

## boost::hana::values_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 266 · function

```
decltype(auto) boost::hana::values_t::operator ()(Map && map) const
```

AST · строки 266–268

```
267 Возвращает hana::transform(static_cast<Map&&>(map).storage, hana::second)
```

<a id="sym-1665455"></a>

## boost::hana::insert_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 277 · function

```
auto boost::hana::insert_impl::helper(Map && map,Pair && pair,...)
```

AST · строки 277–292

```
278 Операция — using RawMap = typename std::remove_reference<Map>::type;
279 Операция — using HashTable = typename RawMap::hash_table_type;
280 Операция — using NewHashTable = typename detail::bucket_insert< HashTable, decltype(hana::first(pair)), decltype(hana::length(map.storage))::value >::type;
286 Операция — using NewStorage = decltype( hana::append(static_cast<Map&&>(map).storage, static_cast<Pair&&>(pair)) );
289 Возвращает detail::map_impl<NewHashTable, NewStorage>( hana::append(static_cast<Map&&>(map).storage, static_cast<Pair&&>(pair)) )
```

<a id="sym-1665456"></a>

## boost::hana::insert_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 296 · function

```
auto boost::hana::insert_impl::helper(Map && map,Pair &&,hana::optional<std::integral_constant<std::size_t,i>>)
```

AST · строки 296–300

```
299 Возвращает static_cast<Map&&>(map)
```

<a id="sym-1665457"></a>

## boost::hana::insert_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 307 · function

```
auto boost::hana::insert_impl::apply(Map && map,Pair && pair)
```

AST · строки 307–316

```
308 Операция — using RawMap = typename std::remove_reference<Map>::type;
309 Операция — using Storage = typename RawMap::storage_type;
310 Операция — using HashTable = typename RawMap::hash_table_type;
311 Операция — using Key = decltype(hana::first(pair));
312 Операция — using MaybeIndex = typename detail::find_index< HashTable, Key, detail::KeyAtIndex<Storage>::template apply >::type;
315 Возвращает helper(static_cast<Map&&>(map), static_cast<Pair&&>(pair), MaybeIndex{})
```

<a id="sym-1665458"></a>

## boost::hana::erase_key_impl::erase_key_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 329 · function

```
auto boost::hana::erase_key_impl::erase_key_helper(Map && map,Key const &,hana::false_)
```

AST · строки 329–331

```
330 Возвращает static_cast<Map&&>(map)
```

<a id="sym-1665459"></a>

## boost::hana::erase_key_impl::erase_key_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 335 · function

```
auto boost::hana::erase_key_impl::erase_key_helper(Map && map,Key const & key,hana::true_)
```

AST · строки 335–341

```
336 Возвращает hana::unpack( hana::remove_if(static_cast<Map&&>(map).storage, hana::on(hana::equal.to(key), hana::first)), hana::make_map )
```

<a id="sym-1665460"></a>

## boost::hana::erase_key_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 344 · function

```
auto boost::hana::erase_key_impl::apply_impl(Map && map,Key const & key,hana::false_)
```

AST · строки 344–347

```
345 Возвращает erase_key_helper(static_cast<Map&&>(map), key, hana::contains(map, key))
```

<a id="sym-1665461"></a>

## boost::hana::erase_key_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 350 · function

```
auto boost::hana::erase_key_impl::apply_impl(Map && map,Key const &,hana::true_)
```

AST · строки 350–352

```
351 Возвращает static_cast<Map&&>(map)
```

<a id="sym-1665462"></a>

## boost::hana::erase_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 355 · function

```
auto boost::hana::erase_key_impl::apply(Map && map,Key const & key)
```

AST · строки 355–358

```
356 Объявляет — constexpr bool is_empty = decltype(hana::length(map))::value == 0;
357 Возвращает apply_impl(static_cast<Map&&>(map), key, hana::bool_<is_empty>{})
```

<a id="sym-1665463"></a>

## boost::hana::equal_impl::equal_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 367 · function

```
auto boost::hana::equal_impl::equal_helper(M1 const &,M2 const &,hana::false_)
```

AST · строки 367–369

```
368 Возвращает hana::false_c
```

<a id="sym-1665464"></a>

## boost::hana::equal_impl::equal_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 372 · function

```
auto boost::hana::equal_impl::equal_helper(M1 const & m1,M2 const & m2,hana::true_)
```

AST · строки 372–377

```
373 Возвращает hana::all_of(hana::keys(m1), hana::demux(equal)( hana::partial(hana::find, m1), hana::partial(hana::find, m2) ))
```

<a id="sym-1665465"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 380 · function

```
auto boost::hana::equal_impl::apply(M1 const & m1,M2 const & m2)
```

AST · строки 380–385

```
381 Возвращает equal_impl::equal_helper(m1, m2, hana::bool_c< decltype(hana::length(m1.storage))::value == decltype(hana::length(m2.storage))::value >)
```

<a id="sym-1665466"></a>

## boost::hana::find_impl::find_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 394 · function

```
auto boost::hana::find_impl::find_helper(Map &&,...)
```

AST · строки 394–396

```
395 Возвращает hana::nothing
```

<a id="sym-1665467"></a>

## boost::hana::find_impl::find_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 400 · function

```
auto boost::hana::find_impl::find_helper(Map && map,hana::optional<std::integral_constant<std::size_t,i>>)
```

AST · строки 400–402

```
401 Возвращает hana::just(hana::second(hana::at_c<i>(static_cast<Map&&>(map).storage)))
```

<a id="sym-1665468"></a>

## boost::hana::find_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 405 · function

```
auto boost::hana::find_impl::apply(Map && map,Key const &)
```

AST · строки 405–413

```
406 Операция — using RawMap = typename std::remove_reference<Map>::type;
407 Операция — using Storage = typename RawMap::storage_type;
408 Операция — using HashTable = typename RawMap::hash_table_type;
409 Операция — using MaybeIndex = typename detail::find_index< HashTable, Key, detail::KeyAtIndex<Storage>::template apply >::type;
412 Возвращает find_helper(static_cast<Map&&>(map), MaybeIndex{})
```

<a id="sym-1665469"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 419 · function

```
auto boost::hana::find_if_impl::apply(M && map,Pred && pred)
```

AST · строки 419–425

```
420 Возвращает hana::transform( hana::find_if(static_cast<M&&>(map).storage, hana::compose(static_cast<Pred&&>(pred), hana::first)), hana::second )
```

<a id="sym-1665470"></a>

## boost::hana::contains_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 431 · function

```
auto boost::hana::contains_impl::apply(Map const &,Key const &)
```

AST · строки 431–439

```
432 Операция — using RawMap = typename std::remove_reference<Map>::type;
433 Операция — using HashTable = typename RawMap::hash_table_type;
434 Операция — using Storage = typename RawMap::storage_type;
435 Операция — using MaybeIndex = typename detail::find_index< HashTable, Key, detail::KeyAtIndex<Storage>::template apply >::type;
438 Возвращает hana::bool_<!decltype(hana::is_nothing(MaybeIndex{}))::value>{}
```

<a id="sym-1665471"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 445 · function

```
auto boost::hana::any_of_impl::apply(M const & map,Pred const & pred)
```

AST · строки 445–446

```
446 Возвращает hana::any_of(hana::keys(map), pred)
```

<a id="sym-1665472"></a>

## boost::hana::is_subset_impl::all_contained::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 455 · function

```
auto boost::hana::is_subset_impl::all_contained::operator ()(X const &...x) const
```

AST · строки 455–459

```
456 Возвращает hana::bool_c<detail::fast_and< hana::value<decltype(hana::contains(ys, x))>()... >::value>
```

<a id="sym-1665473"></a>

## boost::hana::is_subset_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 463 · function

```
auto boost::hana::is_subset_impl::apply(Xs const & xs,Ys const & ys)
```

AST · строки 463–466

```
464 Объявляет — auto ys_keys = hana::keys(ys);
465 Возвращает hana::unpack(hana::keys(xs), all_contained<decltype(ys_keys)>{ys_keys})
```

<a id="sym-1665474"></a>

## boost::hana::at_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 472 · function

```
decltype(auto) boost::hana::at_key_impl::apply(Map && map,Key const &)
```

AST с фрагментами · строки 472–483

```
473 Операция — using RawMap = typename std::remove_reference<Map>::type;
474 Операция — using HashTable = typename RawMap::hash_table_type;
475 Операция — using Storage = typename RawMap::storage_type;
476 Операция — using MaybeIndex = typename detail::find_index< HashTable, Key, detail::KeyAtIndex<Storage>::template apply >::type;
479 Операция — static_assert(!decltype(hana::is_nothing(MaybeIndex{}))::value, "hana::at_key(map, key) requires the 'key' to be present in the 'map'");
481 Объявляет — constexpr std::size_t index = decltype(*MaybeIndex{}){}();
482 Возвращает hana::second(hana::at_c<index>(static_cast<Map&&>(map).storage))
```

<a id="sym-1665475"></a>

## boost::hana::union_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 492 · function

```
auto boost::hana::union_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 492–495

```
493 Возвращает hana::fold_left(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys), hana::insert)
```

<a id="sym-1665476"></a>

## boost::hana::detail::map_insert_if_contains::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 509 · function

```
auto boost::hana::detail::map_insert_if_contains::helper(Result && result,Pair && pair,hana::true_)
```

AST · строки 509–511

```
510 Возвращает hana::insert(static_cast<Result&&>(result), static_cast<Pair&&>(pair))
```

<a id="sym-1665477"></a>

## boost::hana::detail::map_insert_if_contains::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 514 · function

```
auto boost::hana::detail::map_insert_if_contains::helper(Result && result,Pair &&,hana::false_)
```

AST · строки 514–516

```
515 Возвращает static_cast<Result&&>(result)
```

<a id="sym-1665478"></a>

## boost::hana::detail::map_insert_if_contains::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 519 · function

```
auto boost::hana::detail::map_insert_if_contains::operator ()(Result && result,Pair && pair) const
```

AST · строки 519–524

```
520 Объявляет — constexpr bool keep = hana::value<decltype(hana::contains(ys, hana::first(pair)))>();
521 Возвращает map_insert_if_contains::helper(static_cast<Result&&>(result), static_cast<Pair&&>(pair), hana::bool_c<keep>)
```

<a id="sym-1665479"></a>

## boost::hana::intersection_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 531 · function

```
auto boost::hana::intersection_impl::apply(Xs && xs,Ys const & ys)
```

AST · строки 531–534

```
532 Возвращает hana::fold_left(static_cast<Xs&&>(xs), hana::make_map(), detail::map_insert_if_contains<Ys>{ys})
```

<a id="sym-1665480"></a>

## boost::hana::difference_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 543 · function

```
auto boost::hana::difference_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 543–548

```
544 Возвращает hana::fold_left( hana::keys(static_cast<Ys&&>(ys)), static_cast<Xs&&>(xs), hana::erase_key)
```

<a id="sym-1665481"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 557 · function

```
decltype(auto) boost::hana::unpack_impl::apply(M && map,F && f)
```

AST · строки 557–560

```
558 Возвращает hana::unpack(static_cast<M&&>(map).storage, static_cast<F&&>(f))
```

<a id="sym-1665482"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/map.hpp, строка 569 · function

```
decltype(auto) boost::hana::to_impl::apply(Xs && xs)
```

AST · строки 569–573

```
570 Возвращает hana::fold_left( static_cast<Xs&&>(xs), hana::make_map(), hana::insert )
```

<a id="sym-1665483"></a>

## boost::hana::max_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/max.hpp, строка 25 · function

```
decltype(auto) boost::hana::max_t::operator ()(X && x,Y && y) const
```

AST · строки 25–42

```
26 Операция — using T = typename hana::tag_of<X>::type;
27 Операция — using U = typename hana::tag_of<Y>::type;
28 Операция — using Max = BOOST_HANA_DISPATCH_IF(decltype(max_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Orderable<T>::value, "hana::max(x, y) requires 'x' to be Orderable");
37   Операция — static_assert(hana::Orderable<U>::value, "hana::max(x, y) requires 'y' to be Orderable");
41 Возвращает Max::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665484"></a>

## boost::hana::max_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/max.hpp, строка 48 · function

```
decltype(auto) boost::hana::max_impl::apply(X && x,Y && y)
```

AST · строки 48–54

```
49 Объявляет — decltype(auto) cond = hana::less(x, y);
50 Возвращает hana::if_(static_cast<decltype(cond)&&>(cond), static_cast<Y&&>(y), static_cast<X&&>(x) )
```

<a id="sym-1665485"></a>

## boost::hana::maximum_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/maximum.hpp, строка 27 · function

```
decltype(auto) boost::hana::maximum_t::operator ()(Xs && xs) const
```

AST · строки 27–39

```
28 Операция — using S = typename hana::tag_of<Xs>::type;
29 Операция — using Maximum = BOOST_HANA_DISPATCH_IF(maximum_impl<S>, hana::Foldable<S>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Foldable<S>::value, "hana::maximum(xs) requires 'xs' to be Foldable");
38 Возвращает Maximum::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665486"></a>

## boost::hana::maximum_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/maximum.hpp, строка 42 · function

```
decltype(auto) boost::hana::maximum_t::operator ()(Xs && xs,Predicate && pred) const
```

AST · строки 42–55

```
43 Операция — using S = typename hana::tag_of<Xs>::type;
44 Операция — using Maximum = BOOST_HANA_DISPATCH_IF(maximum_pred_impl<S>, hana::Foldable<S>::value );
48 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
49   Операция — static_assert(hana::Foldable<S>::value, "hana::maximum(xs, predicate) requires 'xs' to be Foldable");
53 Возвращает Maximum::apply(static_cast<Xs&&>(xs), static_cast<Predicate&&>(pred))
```

<a id="sym-1665487"></a>

## boost::hana::detail::max_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/maximum.hpp, строка 67 · function

```
decltype(auto) boost::hana::detail::max_by::operator ()(X && x,Y && y) const
```

AST · строки 67–71

```
68 Объявляет — auto result = (*pred)(x, y);
69 Возвращает hana::if_(result, static_cast<Y&&>(y), static_cast<X&&>(x))
```

<a id="sym-1665488"></a>

## boost::hana::maximum_pred_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/maximum.hpp, строка 78 · function

```
decltype(auto) boost::hana::maximum_pred_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 78–83

```
80 Возвращает hana::fold_left(static_cast<Xs&&>(xs), detail::max_by<decltype(&pred)>{&pred} )
```

<a id="sym-1665489"></a>

## boost::hana::maximum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/maximum.hpp, строка 92 · function

```
decltype(auto) boost::hana::maximum_impl::apply(Xs && xs)
```

AST · строки 92–93

```
93 Возвращает hana::maximum(static_cast<Xs&&>(xs), hana::less)
```

<a id="sym-1665490"></a>

## boost::hana::members_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/members.hpp, строка 26 · function

```
auto boost::hana::members_t::operator ()(Object && object) const
```

AST · строки 26–38

```
27 Операция — using S = typename hana::tag_of<Object>::type;
28 Операция — using Members = BOOST_HANA_DISPATCH_IF(members_impl<S>, hana::Struct<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Struct<S>::value, "hana::members(object) requires 'object' to be a Struct");
37 Возвращает Members::apply(static_cast<Object&&>(object))
```

<a id="sym-1665491"></a>

## boost::hana::struct_detail::members_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/members.hpp, строка 46 · function

```
decltype(auto) boost::hana::struct_detail::members_helper::operator ()(Accessor && accessor) const
```

AST · строки 46–50

```
47 Возвращает hana::second(static_cast<Accessor&&>(accessor))( static_cast<Forward>(object) )
```

<a id="sym-1665492"></a>

## boost::hana::members_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/members.hpp, строка 57 · function

```
auto boost::hana::members_impl::apply(Object && object)
```

AST · строки 57–61

```
58 Возвращает hana::transform(hana::accessors<S>(), struct_detail::members_helper<Object&, Object&&>{object} )
```

<a id="sym-1665493"></a>

## boost::hana::min_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/min.hpp, строка 25 · function

```
decltype(auto) boost::hana::min_t::operator ()(X && x,Y && y) const
```

AST · строки 25–42

```
26 Операция — using T = typename hana::tag_of<X>::type;
27 Операция — using U = typename hana::tag_of<Y>::type;
28 Операция — using Min = BOOST_HANA_DISPATCH_IF(decltype(min_impl<T, U>{}), hana::Orderable<T>::value && hana::Orderable<U>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Orderable<T>::value, "hana::min(x, y) requires 'x' to be Orderable");
37   Операция — static_assert(hana::Orderable<U>::value, "hana::min(x, y) requires 'y' to be Orderable");
41 Возвращает Min::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665494"></a>

## boost::hana::min_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/min.hpp, строка 48 · function

```
decltype(auto) boost::hana::min_impl::apply(X && x,Y && y)
```

AST · строки 48–54

```
49 Объявляет — decltype(auto) cond = hana::less(x, y);
50 Возвращает hana::if_(static_cast<decltype(cond)&&>(cond), static_cast<X&&>(x), static_cast<Y&&>(y) )
```

<a id="sym-1665495"></a>

## boost::hana::minimum_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minimum.hpp, строка 27 · function

```
decltype(auto) boost::hana::minimum_t::operator ()(Xs && xs) const
```

AST · строки 27–39

```
28 Операция — using S = typename hana::tag_of<Xs>::type;
29 Операция — using Minimum = BOOST_HANA_DISPATCH_IF(minimum_impl<S>, hana::Foldable<S>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Foldable<S>::value, "hana::minimum(xs) requires 'xs' to be Foldable");
38 Возвращает Minimum::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665496"></a>

## boost::hana::minimum_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minimum.hpp, строка 42 · function

```
decltype(auto) boost::hana::minimum_t::operator ()(Xs && xs,Predicate && pred) const
```

AST · строки 42–55

```
43 Операция — using S = typename hana::tag_of<Xs>::type;
44 Операция — using Minimum = BOOST_HANA_DISPATCH_IF(minimum_pred_impl<S>, hana::Foldable<S>::value );
48 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
49   Операция — static_assert(hana::Foldable<S>::value, "hana::minimum(xs, predicate) requires 'xs' to be Foldable");
53 Возвращает Minimum::apply(static_cast<Xs&&>(xs), static_cast<Predicate&&>(pred))
```

<a id="sym-1665497"></a>

## boost::hana::detail::min_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minimum.hpp, строка 67 · function

```
decltype(auto) boost::hana::detail::min_by::operator ()(X && x,Y && y) const
```

AST · строки 67–71

```
68 Объявляет — auto result = (*pred)(x, y);
69 Возвращает hana::if_(result, static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665498"></a>

## boost::hana::minimum_pred_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minimum.hpp, строка 78 · function

```
decltype(auto) boost::hana::minimum_pred_impl::apply(Xs && xs,Pred const & pred)
```

AST · строки 78–83

```
80 Возвращает hana::fold_left(static_cast<Xs&&>(xs), detail::min_by<decltype(&pred)>{&pred} )
```

<a id="sym-1665499"></a>

## boost::hana::minimum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minimum.hpp, строка 92 · function

```
decltype(auto) boost::hana::minimum_impl::apply(Xs && xs)
```

AST · строки 92–93

```
93 Возвращает hana::minimum(static_cast<Xs&&>(xs), hana::less)
```

<a id="sym-1665500"></a>

## boost::hana::minus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 33 · function

```
decltype(auto) boost::hana::minus_t::operator ()(X && x,Y && y) const
```

AST · строки 33–50

```
34 Операция — using T = typename hana::tag_of<X>::type;
35 Операция — using U = typename hana::tag_of<Y>::type;
36 Операция — using Minus = BOOST_HANA_DISPATCH_IF(decltype(minus_impl<T, U>{}), hana::Group<T>::value && hana::Group<U>::value );
41 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
42   Операция — static_assert(hana::Group<T>::value, "hana::minus(x, y) requires 'x' to be in a Group");
45   Операция — static_assert(hana::Group<U>::value, "hana::minus(x, y) requires 'y' to be in a Group");
49 Возвращает Minus::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665501"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 56 · prototype

```
auto boost::hana::minus_impl::apply(Args &&...)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665502"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 62 · function

```
decltype(auto) boost::hana::minus_impl::apply(X && x,Y && y)
```

AST · строки 62–65

```
63 Возвращает hana::plus(static_cast<X&&>(x), hana::negate(static_cast<Y&&>(y)))
```

<a id="sym-1665503"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 75 · function

```
decltype(auto) boost::hana::minus_impl::apply(X && x,Y && y)
```

AST · строки 75–78

```
76 Возвращает hana::minus(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665504"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 88 · function

```
decltype(auto) boost::hana::minus_impl::apply(X && x,Y && y)
```

AST · строки 88–89

```
89 Возвращает static_cast<X&&>(x) - static_cast<Y&&>(y)
```

<a id="sym-1665505"></a>

## boost::hana::minus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/minus.hpp, строка 109 · function

```
decltype(auto) boost::hana::minus_impl::apply(X const &,Y const &)
```

AST · строки 109–110

```
110 Возвращает hana::to<C>(detail::constant_from_minus<C, X, Y>{})
```

<a id="sym-1665506"></a>

## boost::hana::mod_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mod.hpp, строка 30 · function

```
decltype(auto) boost::hana::mod_t::operator ()(X && x,Y && y) const
```

AST с фрагментами · строки 30–52

```
31 Операция — using T = typename hana::tag_of<X>::type;
32 Операция — using U = typename hana::tag_of<Y>::type;
33 Операция — using Mod = BOOST_HANA_DISPATCH_IF(decltype(mod_impl<T, U>{}), hana::EuclideanRing<T>::value && hana::EuclideanRing<U>::value && !is_default<mod_impl<T, U>>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::EuclideanRing<T>::value, "hana::mod(x, y) requires 'x' to be an EuclideanRing");
43   Операция — static_assert(hana::EuclideanRing<U>::value, "hana::mod(x, y) requires 'y' to be an EuclideanRing");
46   Операция — static_assert(!is_default<mod_impl<T, U>>::value, "hana::mod(x, y) requires 'x' and 'y' to be embeddable " "in a common EuclideanRing");
51 Возвращает Mod::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665507"></a>

## boost::hana::mod_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mod.hpp, строка 58 · prototype

```
auto boost::hana::mod_impl::apply(Args &&...)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665508"></a>

## boost::hana::mod_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mod.hpp, строка 68 · function

```
decltype(auto) boost::hana::mod_impl::apply(X && x,Y && y)
```

AST · строки 68–71

```
69 Возвращает hana::mod(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665509"></a>

## boost::hana::mod_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mod.hpp, строка 81 · function

```
decltype(auto) boost::hana::mod_impl::apply(X && x,Y && y)
```

AST · строки 81–82

```
82 Возвращает static_cast<X&&>(x) % static_cast<Y&&>(y)
```

<a id="sym-1665510"></a>

## boost::hana::mod_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mod.hpp, строка 102 · function

```
decltype(auto) boost::hana::mod_impl::apply(X const &,Y const &)
```

AST · строки 102–103

```
103 Возвращает hana::to<C>(detail::constant_from_mod<C, X, Y>{})
```

<a id="sym-1665511"></a>

## boost::hana::detail::monadic_compose_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_compose.hpp, строка 26 · function

```
decltype(auto) boost::hana::detail::monadic_compose_helper::operator ()(F && f,G && g,X && x) const
```

AST · строки 26–36

```
27 Операция — using M = typename hana::tag_of<decltype(g(x))>::type;
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Monad<M>::value, "hana::monadic_compose(f, g) requires 'g' to return a monadic value");
34 Возвращает hana::chain(static_cast<G&&>(g)(static_cast<X&&>(x)), static_cast<F&&>(f))
```

<a id="sym-1665512"></a>

## boost::hana::monadic_compose_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_compose.hpp, строка 42 · function

```
auto boost::hana::monadic_compose_t::operator ()(F && f,G && g) const
```

AST · строки 42–47

```
43 Возвращает hana::partial(detail::monadic_compose_helper{}, static_cast<F&&>(f), static_cast<G&&>(g) )
```

<a id="sym-1665513"></a>

## boost::hana::monadic_fold_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 33 · function

```
decltype(auto) boost::hana::monadic_fold_left_t::operator ()(Xs && xs,State && state,F && f) const
```

AST · строки 33–50

```
34 Операция — using S = typename hana::tag_of<Xs>::type;
35 Операция — using MonadicFoldLeft = BOOST_HANA_DISPATCH_IF(monadic_fold_left_impl<S>, hana::Foldable<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Monad<M>::value, "hana::monadic_fold_left<M> requires 'M' to be a Monad");
43   Операция — static_assert(hana::Foldable<S>::value, "hana::monadic_fold_left<M>(xs, state, f) requires 'xs' to be Foldable");
47 Возвращает MonadicFoldLeft::template apply<M>(static_cast<Xs&&>(xs), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665514"></a>

## boost::hana::monadic_fold_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 56 · function

```
decltype(auto) boost::hana::monadic_fold_left_t::operator ()(Xs && xs,F && f) const
```

AST · строки 56–72

```
57 Операция — using S = typename hana::tag_of<Xs>::type;
58 Операция — using MonadicFoldLeft = BOOST_HANA_DISPATCH_IF(monadic_fold_left_impl<S>, hana::Foldable<S>::value );
62 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
63   Операция — static_assert(hana::Monad<M>::value, "hana::monadic_fold_left<M> requires 'M' to be a Monad");
66   Операция — static_assert(hana::Foldable<S>::value, "hana::monadic_fold_left<M>(xs, f) requires 'xs' to be Foldable");
70 Возвращает MonadicFoldLeft::template apply<M>(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665515"></a>

## boost::hana::detail::foldlM_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 78 · function

```
decltype(auto) boost::hana::detail::foldlM_helper::operator ()(F && f,X && x,K && k,Z && z) const
```

AST · строки 78–86

```
79 Возвращает hana::chain( static_cast<F&&>(f)( static_cast<Z&&>(z), static_cast<X&&>(x) ), static_cast<K&&>(k) )
```

<a id="sym-1665516"></a>

## boost::hana::detail::monadic_foldl1_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 93 · function

```
decltype(auto) boost::hana::detail::monadic_foldl1_helper::operator ()(X && x,Y && y) const
```

AST · строки 93–94

```
94 Возвращает f(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665517"></a>

## boost::hana::detail::monadic_foldl1_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 96 · function

```
decltype(auto) boost::hana::detail::monadic_foldl1_helper::operator ()(End,Y && y) const
```

AST · строки 96–97

```
97 Возвращает hana::lift<M>(static_cast<Y&&>(y))
```

<a id="sym-1665518"></a>

## boost::hana::monadic_fold_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 105 · function

```
decltype(auto) boost::hana::monadic_fold_left_impl::apply(Xs && xs,S && s,F && f)
```

AST · строки 105–113

```
106 Возвращает hana::fold_right( static_cast<Xs&&>(xs), hana::lift<M>, hana::curry<3>(hana::partial( detail::foldlM_helper{}, static_cast<F&&>(f) )) )(static_cast<S&&>(s))
```

<a id="sym-1665519"></a>

## boost::hana::monadic_fold_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_left.hpp, строка 117 · function

```
decltype(auto) boost::hana::monadic_fold_left_impl::apply(Xs && xs,F && f)
```

AST · строки 117–132

```
118 Операция — struct end { }
119 Операция — using G = detail::monadic_foldl1_helper<end, M, typename detail::decay<F>::type>;
120 Объявляет — decltype(auto) result = hana::monadic_fold_left<M>( static_cast<Xs&&>(xs), end{}, G{static_cast<F&&>(f)} );
126 Операция — static_assert(!std::is_same< std::remove_reference_t<decltype(result)>, decltype(hana::lift<M>(end{})) >{}, "hana::monadic_fold_left<M>(xs, f) requires 'xs' to be non-empty");
131 Возвращает result
```

<a id="sym-1665520"></a>

## boost::hana::monadic_fold_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 33 · function

```
decltype(auto) boost::hana::monadic_fold_right_t::operator ()(Xs && xs,State && state,F && f) const
```

AST · строки 33–50

```
34 Операция — using S = typename hana::tag_of<Xs>::type;
35 Операция — using MonadicFoldRight = BOOST_HANA_DISPATCH_IF(monadic_fold_right_impl<S>, hana::Foldable<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Monad<M>::value, "hana::monadic_fold_right<M> requires 'M' to be a Monad");
43   Операция — static_assert(hana::Foldable<S>::value, "hana::monadic_fold_right<M>(xs, state, f) requires 'xs' to be Foldable");
47 Возвращает MonadicFoldRight::template apply<M>(static_cast<Xs&&>(xs), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665521"></a>

## boost::hana::monadic_fold_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 56 · function

```
decltype(auto) boost::hana::monadic_fold_right_t::operator ()(Xs && xs,F && f) const
```

AST · строки 56–71

```
57 Операция — using S = typename hana::tag_of<Xs>::type;
58 Операция — using MonadicFoldRight = BOOST_HANA_DISPATCH_IF(monadic_fold_right_impl<S>, hana::Foldable<S>::value );
62 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
63   Операция — static_assert(hana::Monad<M>::value, "hana::monadic_fold_right<M> requires 'M' to be a Monad");
66   Операция — static_assert(hana::Foldable<S>::value, "hana::monadic_fold_right<M>(xs, f) requires 'xs' to be Foldable");
69 Возвращает MonadicFoldRight::template apply<M>(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665522"></a>

## boost::hana::detail::foldrM_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 77 · function

```
decltype(auto) boost::hana::detail::foldrM_helper::operator ()(F && f,K && k,X && x,Z && z) const
```

AST · строки 77–85

```
78 Возвращает hana::chain( static_cast<F&&>(f)( static_cast<X&&>(x), static_cast<Z&&>(z) ), static_cast<K&&>(k) )
```

<a id="sym-1665523"></a>

## boost::hana::detail::monadic_foldr1_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 92 · function

```
decltype(auto) boost::hana::detail::monadic_foldr1_helper::operator ()(X && x,Y && y) const
```

AST · строки 92–93

```
93 Возвращает f(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665524"></a>

## boost::hana::detail::monadic_foldr1_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 95 · function

```
decltype(auto) boost::hana::detail::monadic_foldr1_helper::operator ()(X && x,End) const
```

AST · строки 95–96

```
96 Возвращает hana::lift<M>(static_cast<X&&>(x))
```

<a id="sym-1665525"></a>

## boost::hana::monadic_fold_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 104 · function

```
decltype(auto) boost::hana::monadic_fold_right_impl::apply(Xs && xs,S && s,F && f)
```

AST · строки 104–112

```
105 Возвращает hana::fold_left( static_cast<Xs&&>(xs), hana::lift<M>, hana::curry<3>(hana::partial( detail::foldrM_helper{}, static_cast<F&&>(f) )) )(static_cast<S&&>(s))
```

<a id="sym-1665526"></a>

## boost::hana::monadic_fold_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/monadic_fold_right.hpp, строка 116 · function

```
decltype(auto) boost::hana::monadic_fold_right_impl::apply(Xs && xs,F && f)
```

AST · строки 116–131

```
117 Операция — struct end { }
118 Операция — using G = detail::monadic_foldr1_helper<end, M, typename detail::decay<F>::type>;
119 Объявляет — decltype(auto) result = hana::monadic_fold_right<M>( static_cast<Xs&&>(xs), end{}, G{static_cast<F&&>(f)} );
125 Операция — static_assert(!std::is_same< std::remove_reference_t<decltype(result)>, decltype(hana::lift<M>(end{})) >{}, "hana::monadic_fold_right<M>(xs, f) requires 'xs' to be non-empty");
130 Возвращает result
```

<a id="sym-1665527"></a>

## boost::hana::mult_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mult.hpp, строка 30 · function

```
decltype(auto) boost::hana::mult_t::operator ()(X && x,Y && y) const
```

AST с фрагментами · строки 30–52

```
31 Операция — using T = typename hana::tag_of<X>::type;
32 Операция — using U = typename hana::tag_of<Y>::type;
33 Операция — using Mult = BOOST_HANA_DISPATCH_IF(decltype(mult_impl<T, U>{}), hana::Ring<T>::value && hana::Ring<U>::value && !is_default<mult_impl<T, U>>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Ring<T>::value, "hana::mult(x, y) requires 'x' to be in a Ring");
43   Операция — static_assert(hana::Ring<U>::value, "hana::mult(x, y) requires 'y' to be in a Ring");
46   Операция — static_assert(!is_default<mult_impl<T, U>>::value, "hana::mult(x, y) requires 'x' and 'y' to be embeddable " "in a common Ring");
51 Возвращает Mult::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665528"></a>

## boost::hana::mult_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mult.hpp, строка 58 · prototype

```
auto boost::hana::mult_impl::apply(Args &&...)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665529"></a>

## boost::hana::mult_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mult.hpp, строка 68 · function

```
decltype(auto) boost::hana::mult_impl::apply(X && x,Y && y)
```

AST · строки 68–71

```
69 Возвращает hana::mult(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665530"></a>

## boost::hana::mult_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mult.hpp, строка 81 · function

```
decltype(auto) boost::hana::mult_impl::apply(X && x,Y && y)
```

AST · строки 81–82

```
82 Возвращает static_cast<X&&>(x) * static_cast<Y&&>(y)
```

<a id="sym-1665531"></a>

## boost::hana::mult_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/mult.hpp, строка 102 · function

```
decltype(auto) boost::hana::mult_impl::apply(X const &,Y const &)
```

AST · строки 102–103

```
103 Возвращает hana::to<C>(detail::constant_from_mult<C, X, Y>{})
```

<a id="sym-1665532"></a>

## boost::hana::negate_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/negate.hpp, строка 27 · function

```
decltype(auto) boost::hana::negate_t::operator ()(X && x) const
```

AST · строки 27–39

```
28 Операция — using G = typename hana::tag_of<X>::type;
29 Операция — using Negate = BOOST_HANA_DISPATCH_IF(negate_impl<G>, hana::Group<G>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Group<G>::value, "hana::negate(x) requires 'x' to be in a Group");
38 Возвращает Negate::apply(static_cast<X&&>(x))
```

<a id="sym-1665533"></a>

## boost::hana::negate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/negate.hpp, строка 45 · function

```
decltype(auto) boost::hana::negate_impl::apply(X && x)
```

AST · строки 45–46

```
46 Возвращает hana::minus(hana::zero<T>(), static_cast<X&&>(x))
```

<a id="sym-1665534"></a>

## boost::hana::negate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/negate.hpp, строка 56 · function

```
decltype(auto) boost::hana::negate_impl::apply(X && x)
```

AST · строки 56–57

```
57 Возвращает -static_cast<X&&>(x)
```

<a id="sym-1665535"></a>

## boost::hana::none_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/none.hpp, строка 25 · function

```
auto boost::hana::none_t::operator ()(Xs && xs) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using None = BOOST_HANA_DISPATCH_IF(none_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::none(xs) requires 'xs' to be a Searchable");
36 Возвращает None::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665536"></a>

## boost::hana::none_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/none.hpp, строка 43 · function

```
auto boost::hana::none_impl::apply(Xs && xs)
```

AST · строки 43–44

```
44 Возвращает hana::none_of(static_cast<Xs&&>(xs), hana::id)
```

<a id="sym-1665537"></a>

## boost::hana::none_of_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/none_of.hpp, строка 25 · function

```
auto boost::hana::none_of_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using NoneOf = BOOST_HANA_DISPATCH_IF(none_of_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::none_of(xs, pred) requires 'xs' to be a Searchable");
36 Возвращает NoneOf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665538"></a>

## boost::hana::none_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/none_of.hpp, строка 43 · function

```
auto boost::hana::none_of_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 43–46

```
44 Возвращает hana::not_(hana::any_of(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred)))
```

<a id="sym-1665539"></a>

## boost::hana::not_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not.hpp, строка 28 · function

```
decltype(auto) boost::hana::not_t::operator ()(X && x) const
```

AST · строки 28–40

```
29 Операция — using Bool = typename hana::tag_of<X>::type;
30 Операция — using Not = BOOST_HANA_DISPATCH_IF(hana::not_impl<Bool>, hana::Logical<Bool>::value );
34 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
35   Операция — static_assert(hana::Logical<Bool>::value, "hana::not_(cond) requires 'cond' to be a Logical");
39 Возвращает Not::apply(static_cast<X&&>(x))
```

<a id="sym-1665540"></a>

## boost::hana::not_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not.hpp, строка 46 · prototype

```
auto boost::hana::not_impl::apply(Args &&...)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665541"></a>

## boost::hana::not_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not.hpp, строка 52 · function

```
Cond boost::hana::not_impl::apply(Cond const & cond)
```

AST · строки 52–53

```
53 Возвращает static_cast<Cond>(cond ? false : true)
```

<a id="sym-1665542"></a>

## boost::hana::not_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not.hpp, строка 70 · function

```
auto boost::hana::not_impl::apply(Cond const &)
```

AST · строки 70–71

```
71 Возвращает hana::to<C>(detail::constant_from_not<C, Cond>{})
```

<a id="sym-1665543"></a>

## boost::hana::not_equal_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not_equal.hpp, строка 28 · function

```
auto boost::hana::not_equal_t::operator ()(X && x,Y && y) const
```

AST · строки 28–33

```
29 Операция — using T = typename hana::tag_of<X>::type;
30 Операция — using U = typename hana::tag_of<Y>::type;
31 Операция — using NotEqual = not_equal_impl<T, U>;
32 Возвращает NotEqual::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665544"></a>

## boost::hana::not_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not_equal.hpp, строка 39 · function

```
decltype(auto) boost::hana::not_equal_impl::apply(X && x,Y && y)
```

AST · строки 39–42

```
40 Возвращает hana::not_(hana::equal(static_cast<X&&>(x), static_cast<Y&&>(y)))
```

<a id="sym-1665545"></a>

## boost::hana::not_equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/not_equal.hpp, строка 52 · function

```
decltype(auto) boost::hana::not_equal_impl::apply(X && x,Y && y)
```

AST · строки 52–55

```
53 Возвращает hana::not_equal(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665546"></a>

## boost::hana::one_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/one.hpp, строка 28 · function

```
decltype(auto) boost::hana::one_t::operator ()() const
```

AST · строки 28–39

```
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Ring<R>::value, "hana::one<R>() requires 'R' to be a Ring");
34 Операция — using One = BOOST_HANA_DISPATCH_IF(one_impl<R>, hana::Ring<R>::value );
38 Возвращает One::apply()
```

<a id="sym-1665547"></a>

## boost::hana::one_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/one.hpp, строка 45 · prototype

```
auto boost::hana::one_impl::apply(Args &&...)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665548"></a>

## boost::hana::one_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/one.hpp, строка 54 · function

```
T boost::hana::one_impl::apply()
```

AST · строки 54–55

```
55 Возвращает static_cast<T>(1)
```

<a id="sym-1665549"></a>

## boost::hana::one_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/one.hpp, строка 74 · function

```
decltype(auto) boost::hana::one_impl::apply()
```

AST · строки 74–75

```
75 Возвращает hana::to<C>(detail::constant_from_one<C>{})
```

<a id="sym-1665550"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 59 · prototype

```
boost::hana::optional::optional()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665551"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 60 · prototype

```
boost::hana::optional::optional(optional const &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665552"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 61 · prototype

```
boost::hana::optional::optional(optional &&)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665553"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 63 · function

```
boost::hana::optional::optional(T const & t)
```

AST · строки 63–65

```
64 Инициализирует — : value_(t)
65 Пустое тело функции.
```

<a id="sym-1665554"></a>

## boost::hana::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 67 · function

```
boost::hana::optional::optional(T && t)
```

AST · строки 67–69

```
68 Инициализирует — : value_(static_cast<T&&>(t))
69 Пустое тело функции.
```

<a id="sym-1665555"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 72 · prototype

```
optional & boost::hana::optional::operator =(optional const &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665556"></a>

## boost::hana::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 73 · prototype

```
optional & boost::hana::optional::operator =(optional &&)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1665557"></a>

## boost::hana::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 76 · function

```
T const * boost::hana::optional::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 76–76

```
76 Возвращает &value_
```

<a id="sym-1665558"></a>

## boost::hana::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 77 · function

```
T * boost::hana::optional::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 77–77

```
77 Возвращает &value_
```

<a id="sym-1665559"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 79 · function

```
T & boost::hana::optional::value()
```

Границы Ctags · строки 79–79

```
79 Возвращает value_
```

<a id="sym-1665560"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 80 · function

```
T const & boost::hana::optional::value() const
```

Границы Ctags · строки 80–80

```
80 Возвращает value_
```

<a id="sym-1665561"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 81 · function

```
T && boost::hana::optional::value()
```

Границы Ctags · строки 81–81

```
81 Возвращает static_cast<T&&>(value_)
```

<a id="sym-1665562"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 82 · function

```
T const && boost::hana::optional::value() const
```

Границы Ctags · строки 82–82

```
82 Возвращает static_cast<T const&&>(value_)
```

<a id="sym-1665563"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 84 · function

```
T & boost::hana::optional::operator *()
```

Границы Ctags · строки 84–84

```
84 Возвращает value_
```

<a id="sym-1665564"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 85 · function

```
T const & boost::hana::optional::operator *() const
```

Границы Ctags · строки 85–85

```
85 Возвращает value_
```

<a id="sym-1665565"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 86 · function

```
T && boost::hana::optional::operator *()
```

Границы Ctags · строки 86–86

```
86 Возвращает static_cast<T&&>(value_)
```

<a id="sym-1665566"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 87 · function

```
T const && boost::hana::optional::operator *() const
```

Границы Ctags · строки 87–87

```
87 Возвращает static_cast<T const&&>(value_)
```

<a id="sym-1665567"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 89 · function

```
T & boost::hana::optional::value_or(U &&)
```

Границы Ctags · строки 89–89

```
89 Возвращает value_
```

<a id="sym-1665568"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 90 · function

```
T const & boost::hana::optional::value_or(U &&) const
```

Границы Ctags · строки 90–90

```
90 Возвращает value_
```

<a id="sym-1665569"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 91 · function

```
T && boost::hana::optional::value_or(U &&)
```

Границы Ctags · строки 91–91

```
91 Возвращает static_cast<T&&>(value_)
```

<a id="sym-1665570"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 92 · function

```
T const && boost::hana::optional::value_or(U &&) const
```

Границы Ctags · строки 92–92

```
92 Возвращает static_cast<T const&&>(value_)
```

<a id="sym-1665571"></a>

## boost::hana::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 101 · function

```
auto boost::hana::optional::value() const
```

AST · строки 101–104

```
102 Операция — static_assert(detail::wrong<dummy...>{}, "hana::optional::value() requires a non-empty optional");
```

<a id="sym-1665572"></a>

## boost::hana::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 107 · function

```
auto boost::hana::optional::operator *() const
```

AST · строки 107–110

```
108 Операция — static_assert(detail::wrong<dummy...>{}, "hana::optional::operator* requires a non-empty optional");
```

<a id="sym-1665573"></a>

## boost::hana::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 113 · function

```
U && boost::hana::optional::value_or(U && u) const
```

Границы Ctags · строки 113–115

```
114 Возвращает static_cast<U&&>(u)
```

<a id="sym-1665574"></a>

## boost::hana::make_just_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 118 · function

```
auto boost::hana::make_just_t::operator ()(T && t) const
```

AST · строки 118–120

```
119 Возвращает hana::optional<typename detail::decay<T>::type>(static_cast<T&&>(t))
```

<a id="sym-1665575"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 134 · function

```
auto boost::hana::make_impl::apply(X && x)
```

AST · строки 134–135

```
135 Возвращает hana::just(static_cast<X&&>(x))
```

<a id="sym-1665576"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 137 · function

```
auto boost::hana::make_impl::apply()
```

AST · строки 137–138

```
138 Возвращает hana::nothing
```

<a id="sym-1665577"></a>

## boost::hana::is_just_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 164 · function

```
auto boost::hana::is_just_t::operator ()(optional<T...> const &) const
```

AST · строки 164–165

```
165 Возвращает hana::bool_c<sizeof...(T) != 0>
```

<a id="sym-1665578"></a>

## boost::hana::is_nothing_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 168 · function

```
auto boost::hana::is_nothing_t::operator ()(optional<T...> const &) const
```

AST · строки 168–169

```
169 Возвращает hana::bool_c<sizeof...(T) == 0>
```

<a id="sym-1665579"></a>

## boost::hana::detail::sfinae_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 180 · function

```
decltype(auto) boost::hana::detail::sfinae_impl::operator ()(int,F && f,X &&...x) const
```

AST · строки 180–186

```
181 Операция — using Return = decltype(static_cast<F&&>(f)(static_cast<X&&>(x)...));
182 Операция — static_assert(!std::is_same<Return, void>::value, "hana::sfinae(f)(args...) requires f(args...) to be non-void");
185 Возвращает hana::just(static_cast<F&&>(f)(static_cast<X&&>(x)...))
```

<a id="sym-1665580"></a>

## boost::hana::detail::sfinae_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 189 · function

```
auto boost::hana::detail::sfinae_impl::operator ()(long,F &&,X &&...) const
```

AST · строки 189–190

```
190 Возвращает hana::nothing
```

<a id="sym-1665581"></a>

## boost::hana::sfinae_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 196 · function

```
decltype(auto) boost::hana::sfinae_t::operator ()(F && f) const
```

AST · строки 196–199

```
197 Возвращает hana::partial(detail::sfinae_impl{}, int{}, static_cast<F&&>(f))
```

<a id="sym-1665582"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 208 · function

```
auto boost::hana::equal_impl::apply(hana::optional<T> const & t,hana::optional<U> const & u)
```

Возвращает результат hana::equal с аргументами t.value_, u.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает hana::equal(t.value_, u.value_)
```

<a id="sym-1665583"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 211 · function

```
hana::true_ boost::hana::equal_impl::apply(hana::optional<> const &,hana::optional<> const &)
```

AST · строки 211–212

```
212 Возвращает {}
```

<a id="sym-1665584"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 215 · function

```
hana::false_ boost::hana::equal_impl::apply(T const &,U const &)
```

AST · строки 215–216

```
216 Возвращает {}
```

<a id="sym-1665585"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 225 · function

```
hana::true_ boost::hana::less_impl::apply(hana::optional<> const &,hana::optional<T> const &)
```

AST · строки 225–226

```
226 Возвращает {}
```

<a id="sym-1665586"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 228 · function

```
hana::false_ boost::hana::less_impl::apply(hana::optional<> const &,hana::optional<> const &)
```

AST · строки 228–229

```
229 Возвращает {}
```

<a id="sym-1665587"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 232 · function

```
hana::false_ boost::hana::less_impl::apply(hana::optional<T> const &,hana::optional<> const &)
```

AST · строки 232–233

```
233 Возвращает {}
```

<a id="sym-1665588"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 236 · function

```
auto boost::hana::less_impl::apply(hana::optional<T> const & x,hana::optional<U> const & y)
```

Возвращает результат hana::less с аргументами x.value_, y.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–237

```
237 Возвращает hana::less(x.value_, y.value_)
```

<a id="sym-1665589"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 246 · function

```
auto boost::hana::transform_impl::apply(optional<> const &,F &&)
```

AST · строки 246–247

```
247 Возвращает hana::nothing
```

<a id="sym-1665590"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 250 · function

```
auto boost::hana::transform_impl::apply(optional<T> const & opt,F && f)
```

AST · строки 250–251

```
251 Возвращает hana::just(static_cast<F&&>(f)(opt.value_))
```

<a id="sym-1665591"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 254 · function

```
auto boost::hana::transform_impl::apply(optional<T> & opt,F && f)
```

AST · строки 254–255

```
255 Возвращает hana::just(static_cast<F&&>(f)(opt.value_))
```

<a id="sym-1665592"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 258 · function

```
auto boost::hana::transform_impl::apply(optional<T> && opt,F && f)
```

AST · строки 258–259

```
259 Возвращает hana::just(static_cast<F&&>(f)(static_cast<T&&>(opt.value_)))
```

<a id="sym-1665593"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 268 · function

```
auto boost::hana::lift_impl::apply(X && x)
```

AST · строки 268–269

```
269 Возвращает hana::just(static_cast<X&&>(x))
```

<a id="sym-1665594"></a>

## boost::hana::ap_impl::ap_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 275 · function

```
auto boost::hana::ap_impl::ap_helper(F &&,X &&,...)
```

AST · строки 275–276

```
276 Возвращает hana::nothing
```

<a id="sym-1665595"></a>

## boost::hana::ap_impl::ap_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 279 · function

```
auto boost::hana::ap_impl::ap_helper(F && f,X && x,hana::true_,hana::true_)
```

AST · строки 279–280

```
280 Возвращает hana::just(static_cast<F&&>(f).value_(static_cast<X&&>(x).value_))
```

<a id="sym-1665596"></a>

## boost::hana::ap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 283 · function

```
auto boost::hana::ap_impl::apply(F && f,X && x)
```

AST · строки 283–286

```
284 Возвращает ap_impl::ap_helper(static_cast<F&&>(f), static_cast<X&&>(x), hana::is_just(f), hana::is_just(x))
```

<a id="sym-1665597"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 294 · function

```
auto boost::hana::flatten_impl::apply(optional<> const &)
```

AST · строки 294–295

```
295 Возвращает hana::nothing
```

<a id="sym-1665598"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 297 · function

```
auto boost::hana::flatten_impl::apply(optional<optional<>> const &)
```

AST · строки 297–298

```
298 Возвращает hana::nothing
```

<a id="sym-1665599"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 301 · function

```
auto boost::hana::flatten_impl::apply(optional<optional<T>> const & opt)
```

Возвращает результат hana::just с аргументами opt.value_.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–302

```
302 Возвращает hana::just(opt.value_.value_)
```

<a id="sym-1665600"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 305 · function

```
auto boost::hana::flatten_impl::apply(optional<optional<T>> && opt)
```

AST · строки 305–306

```
306 Возвращает hana::just(static_cast<T&&>(opt.value_.value_))
```

<a id="sym-1665601"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 315 · function

```
auto boost::hana::concat_impl::apply(hana::optional<> &,Y && y)
```

AST · строки 315–316

```
316 Возвращает static_cast<Y&&>(y)
```

<a id="sym-1665602"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 319 · function

```
auto boost::hana::concat_impl::apply(hana::optional<> &&,Y && y)
```

AST · строки 319–320

```
320 Возвращает static_cast<Y&&>(y)
```

<a id="sym-1665603"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 323 · function

```
auto boost::hana::concat_impl::apply(hana::optional<> const &,Y && y)
```

AST · строки 323–324

```
324 Возвращает static_cast<Y&&>(y)
```

<a id="sym-1665604"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 327 · function

```
auto boost::hana::concat_impl::apply(X && x,Y &&)
```

AST · строки 327–328

```
328 Возвращает static_cast<X&&>(x)
```

<a id="sym-1665605"></a>

## boost::hana::empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 333 · function

```
auto boost::hana::empty_impl::apply()
```

AST · строки 333–334

```
334 Возвращает hana::nothing
```

<a id="sym-1665606"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 343 · function

```
decltype(auto) boost::hana::unpack_impl::apply(optional<T> && opt,F && f)
```

AST · строки 343–344

```
344 Возвращает static_cast<F&&>(f)(static_cast<T&&>(opt.value_))
```

<a id="sym-1665607"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 347 · function

```
decltype(auto) boost::hana::unpack_impl::apply(optional<T> const & opt,F && f)
```

AST · строки 347–348

```
348 Возвращает static_cast<F&&>(f)(opt.value_)
```

<a id="sym-1665608"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 351 · function

```
decltype(auto) boost::hana::unpack_impl::apply(optional<T> & opt,F && f)
```

AST · строки 351–352

```
352 Возвращает static_cast<F&&>(f)(opt.value_)
```

<a id="sym-1665609"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 355 · function

```
decltype(auto) boost::hana::unpack_impl::apply(optional<> const &,F && f)
```

AST · строки 355–356

```
356 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1665610"></a>

## boost::hana::detail::optional_find_if::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 366 · function

```
auto boost::hana::detail::optional_find_if::apply(T const &)
```

AST · строки 366–367

```
367 Возвращает hana::nothing
```

<a id="sym-1665611"></a>

## boost::hana::detail::optional_find_if::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 373 · function

```
auto boost::hana::detail::optional_find_if::apply(T && t)
```

AST · строки 373–374

```
374 Возвращает hana::just(static_cast<T&&>(t))
```

<a id="sym-1665612"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 381 · function

```
auto boost::hana::find_if_impl::apply(hana::optional<T> const & opt,Pred && pred)
```

AST · строки 381–384

```
382 Объявляет — constexpr bool found = decltype(static_cast<Pred&&>(pred)(opt.value_))::value;
383 Возвращает detail::optional_find_if<found>::apply(opt.value_)
```

<a id="sym-1665613"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 387 · function

```
auto boost::hana::find_if_impl::apply(hana::optional<T> & opt,Pred && pred)
```

AST · строки 387–390

```
388 Объявляет — constexpr bool found = decltype(static_cast<Pred&&>(pred)(opt.value_))::value;
389 Возвращает detail::optional_find_if<found>::apply(opt.value_)
```

<a id="sym-1665614"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 393 · function

```
auto boost::hana::find_if_impl::apply(hana::optional<T> && opt,Pred && pred)
```

AST · строки 393–398

```
394 Объявляет — constexpr bool found = decltype( static_cast<Pred&&>(pred)(static_cast<T&&>(opt.value_)) )::value;
397 Возвращает detail::optional_find_if<found>::apply(static_cast<T&&>(opt.value_))
```

<a id="sym-1665615"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 401 · function

```
auto boost::hana::find_if_impl::apply(hana::optional<> const &,Pred &&)
```

AST · строки 401–402

```
402 Возвращает hana::nothing
```

<a id="sym-1665616"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 408 · function

```
auto boost::hana::any_of_impl::apply(hana::optional<T> const & opt,Pred && pred)
```

AST · строки 408–409

```
409 Возвращает static_cast<Pred&&>(pred)(opt.value_)
```

<a id="sym-1665617"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/optional.hpp, строка 412 · function

```
hana::false_ boost::hana::any_of_impl::apply(hana::optional<> const &,Pred &&)
```

AST · строки 412–413

```
413 Возвращает {}
```

<a id="sym-1665618"></a>

## boost::hana::or_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/or.hpp, строка 25 · function

```
decltype(auto) boost::hana::or_t::operator ()(X && x,Y && y) const
```

AST · строки 25–37

```
26 Операция — using Bool = typename hana::tag_of<X>::type;
27 Операция — using Or = BOOST_HANA_DISPATCH_IF(or_impl<Bool>, hana::Logical<Bool>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Logical<Bool>::value, "hana::or_(x, y) requires 'x' to be a Logical");
36 Возвращает Or::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665619"></a>

## boost::hana::or_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/or.hpp, строка 40 · function

```
decltype(auto) boost::hana::or_t::operator ()(X && x,Y &&...y) const
```

AST · строки 40–46

```
41 Возвращает detail::variadic::foldl1( *this, static_cast<X&&>(x), static_cast<Y&&>(y)... )
```

<a id="sym-1665620"></a>

## boost::hana::or_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/or.hpp, строка 52 · function

```
decltype(auto) boost::hana::or_impl::apply(X && x,Y && y)
```

AST · строки 52–57

```
56 Возвращает hana::if_(x, x, static_cast<Y&&>(y))
```

<a id="sym-1665621"></a>

## boost::hana::detail::less_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ordering.hpp, строка 27 · function

```
decltype(auto) boost::hana::detail::less_by::operator ()(X && x,Y && y) const
```

AST · строки 27–28

```
28 Возвращает hana::less(f(static_cast<X&&>(x)), f(static_cast<Y&&>(y)))
```

<a id="sym-1665622"></a>

## boost::hana::detail::less_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ordering.hpp, строка 31 · function

```
decltype(auto) boost::hana::detail::less_by::operator ()(X && x,Y && y)
```

AST · строки 31–32

```
32 Возвращает hana::less(f(static_cast<X&&>(x)), f(static_cast<Y&&>(y)))
```

<a id="sym-1665623"></a>

## boost::hana::ordering_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ordering.hpp, строка 38 · function

```
auto boost::hana::ordering_t::operator ()(F && f) const
```

AST · строки 38–40

```
39 Возвращает detail::less_by<typename detail::decay<F>::type>{static_cast<F&&>(f)}
```

<a id="sym-1665624"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 53 · function

```
boost::hana::pair::pair()
```

AST · строки 53–56

```
54 Инициализирует — : detail::ebo<detail::pix<0>, First>() , detail::ebo<detail::pix<1>, Second>()
56 Пустое тело функции.
```

<a id="sym-1665625"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 63 · function

```
boost::hana::pair::pair(First const & fst,Second const & snd)
```

AST · строки 63–66

```
64 Инициализирует — : detail::ebo<detail::pix<0>, First>(fst) , detail::ebo<detail::pix<1>, Second>(snd)
66 Пустое тело функции.
```

<a id="sym-1665626"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 72 · function

```
boost::hana::pair::pair(T && t,U && u)
```

AST · строки 72–75

```
73 Инициализирует — : detail::ebo<detail::pix<0>, First>(static_cast<T&&>(t)) , detail::ebo<detail::pix<1>, Second>(static_cast<U&&>(u))
75 Пустое тело функции.
```

<a id="sym-1665627"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 85 · function

```
boost::hana::pair::pair(pair<T,U> const & other)
```

AST · строки 85–88

```
86 Инициализирует — : detail::ebo<detail::pix<0>, First>(hana::first(other)) , detail::ebo<detail::pix<1>, Second>(hana::second(other))
88 Пустое тело функции.
```

<a id="sym-1665628"></a>

## boost::hana::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 96 · function

```
boost::hana::pair::pair(pair<T,U> && other)
```

AST · строки 96–99

```
97 Инициализирует — : detail::ebo<detail::pix<0>, First>(hana::first(static_cast<pair<T, U>&&>(other))) , detail::ebo<detail::pix<1>, Second>(hana::second(static_cast<pair<T, U>&&>(other)))
99 Пустое тело функции.
```

<a id="sym-1665629"></a>

## boost::hana::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 107 · function

```
pair & boost::hana::pair::operator =(pair<T,U> const & other)
```

Границы Ctags · строки 107–111

```
108 Записывает в hana::first(*this) значение hana::first(other)
109 Записывает в hana::second(*this) значение hana::second(other)
110 Возвращает *this
```

<a id="sym-1665630"></a>

## boost::hana::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 117 · function

```
pair & boost::hana::pair::operator =(pair<T,U> && other)
```

Границы Ctags · строки 117–121

```
118 Записывает в hana::first(*this) значение hana::first(static_cast<pair<T, U>&&>(other))
119 Записывает в hana::second(*this) значение hana::second(static_cast<pair<T, U>&&>(other))
120 Возвращает *this
```

<a id="sym-1665631"></a>

## boost::hana::pair::~pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 125 · prototype

```
boost::hana::pair::~pair()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665632"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 161 · function

```
pair<typename detail::decay<F>::type,typename detail::decay<S>::type> boost::hana::make_impl::apply(F && f,S && s)
```

AST · строки 161–163

```
162 Возвращает {static_cast<F&&>(f), static_cast<S&&>(s)}
```

<a id="sym-1665633"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 169 · function

```
decltype(auto) boost::hana::first_impl::apply(hana::pair<First,Second> & p)
```

AST · строки 169–173

```
170 Возвращает detail::ebo_get<detail::pix<0>>( static_cast<detail::ebo<detail::pix<0>, First>&>(p) )
```

<a id="sym-1665634"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 175 · function

```
decltype(auto) boost::hana::first_impl::apply(hana::pair<First,Second> const & p)
```

AST · строки 175–179

```
176 Возвращает detail::ebo_get<detail::pix<0>>( static_cast<detail::ebo<detail::pix<0>, First> const&>(p) )
```

<a id="sym-1665635"></a>

## boost::hana::first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 181 · function

```
decltype(auto) boost::hana::first_impl::apply(hana::pair<First,Second> && p)
```

AST · строки 181–185

```
182 Возвращает detail::ebo_get<detail::pix<0>>( static_cast<detail::ebo<detail::pix<0>, First>&&>(p) )
```

<a id="sym-1665636"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 191 · function

```
decltype(auto) boost::hana::second_impl::apply(hana::pair<First,Second> & p)
```

AST · строки 191–195

```
192 Возвращает detail::ebo_get<detail::pix<1>>( static_cast<detail::ebo<detail::pix<1>, Second>&>(p) )
```

<a id="sym-1665637"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 197 · function

```
decltype(auto) boost::hana::second_impl::apply(hana::pair<First,Second> const & p)
```

AST · строки 197–201

```
198 Возвращает detail::ebo_get<detail::pix<1>>( static_cast<detail::ebo<detail::pix<1>, Second> const&>(p) )
```

<a id="sym-1665638"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/pair.hpp, строка 203 · function

```
decltype(auto) boost::hana::second_impl::apply(hana::pair<First,Second> && p)
```

AST · строки 203–207

```
204 Возвращает detail::ebo_get<detail::pix<1>>( static_cast<detail::ebo<detail::pix<1>, Second>&&>(p) )
```

<a id="sym-1665639"></a>

## boost::hana::partition_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 34 · function

```
auto boost::hana::partition_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 34–46

```
35 Операция — using S = typename hana::tag_of<Xs>::type;
36 Операция — using Partition = BOOST_HANA_DISPATCH_IF(partition_impl<S>, hana::Sequence<S>::value );
40 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
41   Операция — static_assert(hana::Sequence<S>::value, "hana::partition(xs, pred) requires 'xs' to be a Sequence");
45 Возвращает Partition::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665640"></a>

## boost::hana::detail::partition_indices::compute_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 57 · function

```
auto boost::hana::detail::partition_indices::compute_left()
```

AST · строки 57–64

```
58 Объявляет — detail::array<std::size_t, left_size> indices{};
59 Объявляет — std::size_t* left = &indices[0];
60 Цикл — for (std::size_t i = 0; i < sizeof...(B); ++i)
61   Если (results[i])
62     Записывает в *left++ значение i
63 Возвращает indices
```

<a id="sym-1665641"></a>

## boost::hana::detail::partition_indices::compute_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 66 · function

```
auto boost::hana::detail::partition_indices::compute_right()
```

AST · строки 66–73

```
67 Объявляет — detail::array<std::size_t, right_size> indices{};
68 Объявляет — std::size_t* right = &indices[0];
69 Цикл — for (std::size_t i = 0; i < sizeof...(B); ++i)
70   Если (!results[i])
71     Записывает в *right++ значение i
72 Возвращает indices
```

<a id="sym-1665642"></a>

## boost::hana::detail::partition_indices::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 79 · function

```
auto boost::hana::detail::partition_indices::apply(Xs && xs,std::index_sequence<l...>,std::index_sequence<r...>)
```

AST · строки 79–86

```
82 Возвращает hana::make<hana::pair_tag>( hana::make<S>(hana::at_c<left_indices[l]>(static_cast<Xs&&>(xs))...), hana::make<S>(hana::at_c<right_indices[r]>(static_cast<Xs&&>(xs))...) )
```

<a id="sym-1665643"></a>

## boost::hana::detail::deduce_partition_indices::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 92 · function

```
detail::partition_indices<static_cast<bool> (detail::decay<decltype(std::declval<Pred> ()(static_cast<Xs &&> (xs))) >::type::value)...> boost::hana::detail::deduce_partition_indices::operator ()(Xs &&...xs) const
```

AST · строки 92–96

```
96 Возвращает {}
```

<a id="sym-1665644"></a>

## boost::hana::partition_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/partition.hpp, строка 103 · function

```
auto boost::hana::partition_impl::apply(Xs && xs,Pred &&)
```

AST · строки 103–112

```
104 Операция — using Indices = decltype(hana::unpack( static_cast<Xs&&>(xs), detail::deduce_partition_indices<Pred&&>{} ));
107 Возвращает Indices::template apply<S>( static_cast<Xs&&>(xs), std::make_index_sequence<Indices::left_size>{}, std::make_index_sequence<Indices::right_size>{} )
```

<a id="sym-1665645"></a>

## boost::hana::permutations_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/permutations.hpp, строка 30 · function

```
auto boost::hana::permutations_t::operator ()(Xs && xs) const
```

AST · строки 30–42

```
31 Операция — using S = typename hana::tag_of<Xs>::type;
32 Операция — using Permutations = BOOST_HANA_DISPATCH_IF(permutations_impl<S>, hana::Sequence<S>::value );
36 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
37   Операция — static_assert(hana::Sequence<S>::value, "hana::permutations(xs) requires 'xs' to be a Sequence");
41 Возвращает Permutations::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665646"></a>

## boost::hana::permutations_impl::nth_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/permutations.hpp, строка 57 · function

```
auto boost::hana::permutations_impl::nth_permutation(Xs const & xs,std::index_sequence<i...>)
```

AST · строки 57–61

```
58 Объявляет — constexpr auto indices = detail::permutation_indices<sizeof...(i)>::value;
59 Операция — (void)indices
60 Возвращает hana::make<S>(hana::at_c<indices[n][i]>(xs)...)
```

<a id="sym-1665647"></a>

## boost::hana::permutations_impl::permutations_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/permutations.hpp, строка 65 · function

```
auto boost::hana::permutations_impl::permutations_helper(Xs const & xs,std::index_sequence<n...>)
```

AST · строки 65–67

```
66 Возвращает hana::make<S>(nth_permutation<n>(xs, std::make_index_sequence<N>{})...)
```

<a id="sym-1665648"></a>

## boost::hana::permutations_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/permutations.hpp, строка 70 · function

```
auto boost::hana::permutations_impl::apply(Xs const & xs)
```

AST · строки 70–74

```
71 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
72 Объявляет — constexpr std::size_t total_perms = detail::factorial(N);
73 Возвращает permutations_helper<N>(xs, std::make_index_sequence<total_perms>{})
```

<a id="sym-1665649"></a>

## boost::hana::plus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/plus.hpp, строка 30 · function

```
decltype(auto) boost::hana::plus_t::operator ()(X && x,Y && y) const
```

AST с фрагментами · строки 30–52

```
31 Операция — using T = typename hana::tag_of<X>::type;
32 Операция — using U = typename hana::tag_of<Y>::type;
33 Операция — using Plus = BOOST_HANA_DISPATCH_IF(decltype(plus_impl<T, U>{}), hana::Monoid<T>::value && hana::Monoid<U>::value && !is_default<plus_impl<T, U>>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Monoid<T>::value, "hana::plus(x, y) requires 'x' to be a Monoid");
43   Операция — static_assert(hana::Monoid<U>::value, "hana::plus(x, y) requires 'y' to be a Monoid");
46   Операция — static_assert(!is_default<plus_impl<T, U>>::value, "hana::plus(x, y) requires 'x' and 'y' to be embeddable " "in a common Monoid");
51 Возвращает Plus::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1665650"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/plus.hpp, строка 58 · prototype

```
auto boost::hana::plus_impl::apply(Args &&...)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665651"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/plus.hpp, строка 68 · function

```
decltype(auto) boost::hana::plus_impl::apply(X && x,Y && y)
```

AST · строки 68–71

```
69 Возвращает hana::plus(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1665652"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/plus.hpp, строка 83 · function

```
decltype(auto) boost::hana::plus_impl::apply(X && x,Y && y)
```

AST · строки 83–84

```
84 Возвращает static_cast<X&&>(x) + static_cast<Y&&>(y)
```

<a id="sym-1665653"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/plus.hpp, строка 104 · function

```
decltype(auto) boost::hana::plus_impl::apply(X const &,Y const &)
```

AST · строки 104–105

```
105 Возвращает hana::to<C>(detail::constant_from_plus<C, X, Y>{})
```

<a id="sym-1665654"></a>

## boost::hana::power_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/power.hpp, строка 30 · function

```
decltype(auto) boost::hana::power_t::operator ()(X && x,N const & n) const
```

AST · строки 30–49

```
31 Операция — using R = typename hana::tag_of<X>::type;
32 Операция — using Power = BOOST_HANA_DISPATCH_IF(power_impl<R>, hana::Ring<R>::value && hana::IntegralConstant<N>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Ring<R>::value, "hana::power(x, n) requires 'x' to be in a Ring");
41   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::power(x, n) requires 'n' to be an IntegralConstant");
45 Операция — static_assert(N::value >= 0, "hana::power(x, n) requires 'n' to be non-negative");
48 Возвращает Power::apply(static_cast<X&&>(x), n)
```

<a id="sym-1665655"></a>

## boost::hana::power_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/power.hpp, строка 55 · function

```
decltype(auto) boost::hana::power_impl::apply(X && x,N const &)
```

AST · строки 55–61

```
56 Объявляет — constexpr std::size_t n = N::value;
57 Возвращает hana::iterate<n>( hana::partial(hana::mult, static_cast<X&&>(x)), hana::one<R>() )
```

<a id="sym-1665656"></a>

## boost::hana::prefix_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prefix.hpp, строка 27 · function

```
auto boost::hana::prefix_t::operator ()(Xs && xs,Pref && pref) const
```

AST · строки 27–39

```
28 Операция — using M = typename hana::tag_of<Xs>::type;
29 Операция — using Prefix = BOOST_HANA_DISPATCH_IF(prefix_impl<M>, hana::MonadPlus<M>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::MonadPlus<M>::value, "hana::prefix(xs, pref) requires 'xs' to be a MonadPlus");
38 Возвращает Prefix::apply(static_cast<Xs&&>(xs), static_cast<Pref&&>(pref))
```

<a id="sym-1665657"></a>

## boost::hana::prefix_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prefix.hpp, строка 45 · function

```
decltype(auto) boost::hana::prefix_impl::apply(Xs && xs,Z && z)
```

AST · строки 45–48

```
46 Возвращает hana::chain(static_cast<Xs&&>(xs), hana::partial(hana::append, hana::lift<M>(static_cast<Z&&>(z))))
```

<a id="sym-1665658"></a>

## boost::hana::prepend_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prepend.hpp, строка 32 · function

```
auto boost::hana::prepend_t::operator ()(Xs && xs,X && x) const
```

AST · строки 32–44

```
33 Операция — using M = typename hana::tag_of<Xs>::type;
34 Операция — using Prepend = BOOST_HANA_DISPATCH_IF(prepend_impl<M>, hana::MonadPlus<M>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::MonadPlus<M>::value, "hana::prepend(xs, x) requires 'xs' to be a MonadPlus");
43 Возвращает Prepend::apply(static_cast<Xs&&>(xs), static_cast<X&&>(x))
```

<a id="sym-1665659"></a>

## boost::hana::prepend_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prepend.hpp, строка 50 · function

```
auto boost::hana::prepend_impl::apply(Xs && xs,X && x)
```

AST · строки 50–53

```
51 Возвращает hana::concat(hana::lift<M>(static_cast<X&&>(x)), static_cast<Xs&&>(xs))
```

<a id="sym-1665660"></a>

## boost::hana::prepend_impl::prepend_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prepend.hpp, строка 59 · function

```
auto boost::hana::prepend_impl::prepend_helper(Xs && xs,X && x,std::index_sequence<i...>)
```

AST · строки 59–63

```
60 Возвращает hana::make<S>( static_cast<X&&>(x), hana::at_c<i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665661"></a>

## boost::hana::prepend_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/prepend.hpp, строка 66 · function

```
auto boost::hana::prepend_impl::apply(Xs && xs,X && x)
```

AST · строки 66–70

```
67 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
68 Возвращает prepend_helper(static_cast<Xs&&>(xs), static_cast<X&&>(x), std::make_index_sequence<N>{})
```

<a id="sym-1665662"></a>

## boost::hana::product_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/product.hpp, строка 29 · function

```
decltype(auto) boost::hana::product_t::operator ()(Xs && xs) const
```

AST · строки 29–44

```
30 Операция — using S = typename hana::tag_of<Xs>::type;
31 Операция — using Product = BOOST_HANA_DISPATCH_IF(product_impl<S>, hana::Foldable<S>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Ring<R>::value, "hana::product<R> requires 'R' to be a Ring");
39   Операция — static_assert(hana::Foldable<S>::value, "hana::product<R>(xs) requires 'xs' to be Foldable");
43 Возвращает Product::template apply<R>(static_cast<Xs&&>(xs))
```

<a id="sym-1665663"></a>

## boost::hana::product_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/product.hpp, строка 50 · function

```
decltype(auto) boost::hana::product_impl::apply(Xs && xs)
```

AST · строки 50–52

```
51 Возвращает hana::fold_left(static_cast<Xs&&>(xs), hana::one<R>(), hana::mult)
```

<a id="sym-1665664"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 77 · function

```
auto boost::hana::make_impl::apply(From const &,To const &)
```

AST · строки 77–94

```
79 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
80   Операция — static_assert(hana::IntegralConstant<From>::value, "hana::make_range(from, to) requires 'from' to be an IntegralConstant");
83   Операция — static_assert(hana::IntegralConstant<To>::value, "hana::make_range(from, to) requires 'to' to be an IntegralConstant");
87 Операция — using T = typename common< typename hana::tag_of<From>::type::value_type, typename hana::tag_of<To>::type::value_type >::type;
91 Объявляет — constexpr T from = hana::to<T>(From::value);
92 Объявляет — constexpr T to = hana::to<T>(To::value);
93 Возвращает range<T, from, to>{}
```

<a id="sym-1665665"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 113 · function

```
auto boost::hana::equal_impl::apply(R1 const &,R2 const &)
```

AST · строки 113–118

```
114 Возвращает hana::bool_c< (R1::from == R1::to && R2::from == R2::to) || (R1::from == R2::from && R1::to == R2::to) >
```

<a id="sym-1665666"></a>

## boost::hana::unpack_impl::unpack_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 128 · function

```
decltype(auto) boost::hana::unpack_impl::unpack_helper(F && f,std::integer_sequence<T,v...>)
```

AST · строки 128–130

```
129 Возвращает static_cast<F&&>(f)(integral_constant<T, from + v>{}...)
```

<a id="sym-1665667"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 133 · function

```
decltype(auto) boost::hana::unpack_impl::apply(range<T,from,to> const &,F && f)
```

AST · строки 133–136

```
134 Возвращает unpack_helper<T, from>(static_cast<F&&>(f), std::make_integer_sequence<T, to - from>{})
```

<a id="sym-1665668"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 142 · function

```
auto boost::hana::length_impl::apply(range<T,from,to> const &)
```

AST · строки 142–143

```
143 Возвращает hana::size_c<static_cast<std::size_t>(to - from)>
```

<a id="sym-1665669"></a>

## boost::hana::minimum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 149 · function

```
auto boost::hana::minimum_impl::apply(range<T,from,to> const &)
```

AST · строки 149–150

```
150 Возвращает integral_c<T, from>
```

<a id="sym-1665670"></a>

## boost::hana::maximum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 156 · function

```
auto boost::hana::maximum_impl::apply(range<T,from,to> const &)
```

AST · строки 156–157

```
157 Возвращает integral_c<T, to-1>
```

<a id="sym-1665671"></a>

## boost::hana::sum_impl::sum_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 164 · function

```
I boost::hana::sum_impl::sum_helper(I m,I n)
```

AST · строки 164–183

```
165 Если (m == n)
166   Возвращает m
169 Иначе
169   Если (0 == m)
170     Возвращает n * (n+1) / 2
173   Иначе
173     Если (0 < m)
174       Возвращает sum_helper(0, n) - sum_helper(0, m-1)
177     Иначе
177       Если (0 <= n)
178         Возвращает sum_helper(0, n) - sum_helper(0, -m)
181       Иначе
182         Возвращает -sum_helper(-n, -m)
```

<a id="sym-1665672"></a>

## boost::hana::sum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 186 · function

```
auto boost::hana::sum_impl::apply(range<T,from,to> const &)
```

AST · строки 186–188

```
187 Возвращает integral_c<T, from == to ? 0 : sum_helper(from, to-1)>
```

<a id="sym-1665673"></a>

## boost::hana::product_impl::product_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 195 · function

```
I boost::hana::product_impl::product_helper(I m,I n)
```

AST · строки 195–204

```
196 Если (m <= 0 && 0 < n)
197   Возвращает 0
198 Иначе
199   Объявляет — I p = 1;
200   Цикл — for (; m != n; ++m)
201     Обновляет p операцией *= с m
202   Возвращает p
```

<a id="sym-1665674"></a>

## boost::hana::product_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 207 · function

```
auto boost::hana::product_impl::apply(range<T,from,to> const &)
```

AST · строки 207–208

```
208 Возвращает integral_c<T, product_helper(from, to)>
```

<a id="sym-1665675"></a>

## boost::hana::find_impl::find_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 217 · function

```
auto boost::hana::find_impl::find_helper(hana::true_)
```

AST · строки 217–220

```
218 Объявляет — constexpr T n = N::value;
219 Возвращает hana::just(hana::integral_c<T, n>)
```

<a id="sym-1665676"></a>

## boost::hana::find_impl::find_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 223 · function

```
auto boost::hana::find_impl::find_helper(hana::false_)
```

AST · строки 223–224

```
224 Возвращает hana::nothing
```

<a id="sym-1665677"></a>

## boost::hana::find_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 227 · function

```
auto boost::hana::find_impl::apply(range<T,from,to> const &,N const &)
```

AST · строки 227–230

```
228 Объявляет — constexpr auto n = N::value;
229 Возвращает find_helper<T, from, N>(hana::bool_c<(n >= from && n < to)>)
```

<a id="sym-1665678"></a>

## boost::hana::contains_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 236 · function

```
auto boost::hana::contains_impl::apply(range<T,from,to> const &,N const &)
```

AST · строки 236–239

```
237 Объявляет — constexpr auto n = N::value;
238 Возвращает bool_c<(n >= from && n < to)>
```

<a id="sym-1665679"></a>

## boost::hana::front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 248 · function

```
auto boost::hana::front_impl::apply(range<T,from,to> const &)
```

AST · строки 248–249

```
249 Возвращает integral_c<T, from>
```

<a id="sym-1665680"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 255 · function

```
auto boost::hana::is_empty_impl::apply(range<T,from,to> const &)
```

AST · строки 255–256

```
256 Возвращает bool_c<from == to>
```

<a id="sym-1665681"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 262 · function

```
auto boost::hana::at_impl::apply(range<T,from,to> const &,N const &)
```

AST · строки 262–265

```
263 Объявляет — constexpr auto n = N::value;
264 Возвращает integral_c<T, from + n>
```

<a id="sym-1665682"></a>

## boost::hana::back_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 271 · function

```
auto boost::hana::back_impl::apply(range<T,from,to> const &)
```

AST · строки 271–272

```
272 Возвращает integral_c<T, to - 1>
```

<a id="sym-1665683"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 278 · function

```
auto boost::hana::drop_front_impl::apply(range<T,from,to> const &,N const &)
```

AST · строки 278–281

```
279 Объявляет — constexpr auto n = N::value;
280 Возвращает range<T, (to < from + n ? to : from + n), to>{}
```

<a id="sym-1665684"></a>

## boost::hana::drop_front_exactly_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/range.hpp, строка 287 · function

```
auto boost::hana::drop_front_exactly_impl::apply(range<T,from,to> const &,N const &)
```

AST · строки 287–290

```
288 Объявляет — constexpr auto n = N::value;
289 Возвращает range<T, from + n, to>{}
```

<a id="sym-1665685"></a>

## boost::hana::remove_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove.hpp, строка 27 · function

```
auto boost::hana::remove_t::operator ()(Xs && xs,Value && value) const
```

AST · строки 27–40

```
28 Операция — using M = typename hana::tag_of<Xs>::type;
29 Операция — using Remove = BOOST_HANA_DISPATCH_IF(remove_impl<M>, hana::MonadPlus<M>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::MonadPlus<M>::value, "hana::remove(xs, value) requires 'xs' to be a MonadPlus");
38 Возвращает Remove::apply(static_cast<Xs&&>(xs), static_cast<Value&&>(value))
```

<a id="sym-1665686"></a>

## boost::hana::remove_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove.hpp, строка 46 · function

```
auto boost::hana::remove_impl::apply(Xs && xs,Value && value)
```

AST · строки 46–50

```
47 Возвращает hana::filter(static_cast<Xs&&>(xs), hana::compose(hana::not_, hana::equal.to(static_cast<Value&&>(value))))
```

<a id="sym-1665687"></a>

## boost::hana::remove_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_at.hpp, строка 31 · function

```
auto boost::hana::remove_at_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 31–50

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using RemoveAt = BOOST_HANA_DISPATCH_IF(remove_at_impl<S>, hana::Sequence<S>::value && hana::IntegralConstant<N>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::remove_at(xs, n) requires 'xs' to be a Sequence");
42   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::remove_at(xs, n) requires 'n' to be an IntegralConstant");
46 Операция — static_assert(N::value >= 0, "hana::remove_at(xs, n) requires 'n' to be non-negative");
49 Возвращает RemoveAt::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1665688"></a>

## boost::hana::remove_at_impl::remove_at_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_at.hpp, строка 57 · function

```
auto boost::hana::remove_at_impl::remove_at_helper(Xs && xs,std::index_sequence<before...>,std::index_sequence<after...>)
```

AST · строки 57–64

```
60 Возвращает hana::make<S>( hana::at_c<before>(static_cast<Xs&&>(xs))..., hana::at_c<after + sizeof...(before) + 1>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665689"></a>

## boost::hana::remove_at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_at.hpp, строка 67 · function

```
auto boost::hana::remove_at_impl::apply(Xs && xs,N const &)
```

AST · строки 67–75

```
68 Объявляет — constexpr std::size_t n = N::value;
69 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
70 Операция — static_assert(n < len, "hana::remove_at(xs, n) requires 'n' to be in the bounds of the sequence");
72 Возвращает remove_at_helper(static_cast<Xs&&>(xs), std::make_index_sequence<n>{}, std::make_index_sequence<len - n - 1>{})
```

<a id="sym-1665690"></a>

## boost::hana::remove_at_c_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_at.hpp, строка 81 · function

```
decltype(auto) boost::hana::remove_at_c_t::operator ()(Xs && xs) const
```

AST · строки 81–82

```
82 Возвращает hana::remove_at(static_cast<Xs&&>(xs), hana::size_c<n>)
```

<a id="sym-1665691"></a>

## boost::hana::remove_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_if.hpp, строка 26 · function

```
auto boost::hana::remove_if_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 26–39

```
27 Операция — using M = typename hana::tag_of<Xs>::type;
28 Операция — using RemoveIf = BOOST_HANA_DISPATCH_IF(remove_if_impl<M>, hana::MonadPlus<M>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::MonadPlus<M>::value, "hana::remove_if(xs, predicate) requires 'xs' to be a MonadPlus");
37 Возвращает RemoveIf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665692"></a>

## boost::hana::remove_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_if.hpp, строка 45 · function

```
auto boost::hana::remove_if_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 45–48

```
46 Возвращает hana::filter(static_cast<Xs&&>(xs), hana::compose(hana::not_, static_cast<Pred&&>(pred)))
```

<a id="sym-1665693"></a>

## boost::hana::remove_range_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_range.hpp, строка 31 · function

```
auto boost::hana::remove_range_t::operator ()(Xs && xs,From const & from,To const & to) const
```

AST с фрагментами · строки 31–51

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using RemoveRange = BOOST_HANA_DISPATCH_IF(remove_range_impl<S>, hana::Sequence<S>::value && hana::IntegralConstant<From>::value && hana::IntegralConstant<To>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Sequence<S>::value, "hana::remove_range(xs, from, to) requires 'xs' to be a Sequence");
43   Операция — static_assert(hana::IntegralConstant<From>::value, "hana::remove_range(xs, from, to) requires 'from' to be an IntegralConstant");
46   Операция — static_assert(hana::IntegralConstant<To>::value, "hana::remove_range(xs, from, to) requires 'to' to be an IntegralConstant");
50 Возвращает RemoveRange::apply(static_cast<Xs&&>(xs), from, to)
```

<a id="sym-1665694"></a>

## boost::hana::remove_range_impl::remove_range_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_range.hpp, строка 58 · function

```
auto boost::hana::remove_range_impl::remove_range_helper(Xs && xs,std::index_sequence<before...>,std::index_sequence<after...>)
```

AST · строки 58–65

```
61 Возвращает hana::make<S>( hana::at_c<before>(static_cast<Xs&&>(xs))..., hana::at_c<offset + after>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665695"></a>

## boost::hana::remove_range_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_range.hpp, строка 68 · function

```
auto boost::hana::remove_range_impl::apply(Xs && xs,From const &,To const &)
```

AST · строки 68–86

```
69 Объявляет — constexpr std::size_t from = From::value;
70 Объявляет — constexpr std::size_t to = To::value;
71 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
72 Объявляет — constexpr std::size_t before = from == to ? len : from;
73 Объявляет — constexpr std::size_t after = from == to ? 0 : len - to;
75 Операция — static_assert(from <= to, "hana::remove_range(xs, from, to) requires '[from, to)' to be a " "valid interval, meaning that 'from <= to'");
78 Операция — static_assert(from == to || from >= 0, "hana::remove_range(xs, from, to) requires 'from' to be non-negative");
80 Операция — static_assert(from == to || to <= len, "hana::remove_range(xs, from, to) requires 'to <= length(xs)'");
83 Возвращает remove_range_helper<to>(static_cast<Xs&&>(xs), std::make_index_sequence<before>{}, std::make_index_sequence<after>{})
```

<a id="sym-1665696"></a>

## boost::hana::remove_range_c_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/remove_range.hpp, строка 92 · function

```
decltype(auto) boost::hana::remove_range_c_t::operator ()(Xs && xs) const
```

AST · строки 92–96

```
93 Возвращает hana::remove_range(static_cast<Xs&&>(xs), hana::size_c<from>, hana::size_c<to>)
```

<a id="sym-1665697"></a>

## boost::hana::repeat_impl::repeat_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/repeat.hpp, строка 27 · function

```
void boost::hana::repeat_impl::repeat_helper(F && f,std::index_sequence<i...>)
```

AST · строки 27–30

```
28 Операция — using Swallow = std::size_t[];
29 Операция — (void)Swallow{0, ((void)f(), i)...}
```

<a id="sym-1665698"></a>

## boost::hana::repeat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/repeat.hpp, строка 33 · function

```
auto boost::hana::repeat_impl::apply(N const &,F && f)
```

AST · строки 33–37

```
34 Операция — static_assert(N::value >= 0, "hana::repeat(n, f) requires 'n' to be non-negative");
35 Объявляет — constexpr std::size_t n = N::value;
36 Вызывает repeat_helper(static_cast<F&&>(f), std::make_index_sequence<n>{})
```

<a id="sym-1665699"></a>

## boost::hana::repeat_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/repeat.hpp, строка 42 · function

```
void boost::hana::repeat_t::operator ()(N const & n,F && f) const
```

AST · строки 42–54

```
43 Операция — using I = typename hana::tag_of<N>::type;
44 Операция — using Repeat = BOOST_HANA_DISPATCH_IF(repeat_impl<I>, hana::IntegralConstant<I>::value );
48 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
49   Операция — static_assert(hana::IntegralConstant<I>::value, "hana::repeat(n, f) requires 'n' to be an IntegralConstant");
53 Возвращает Repeat::apply(n, static_cast<F&&>(f))
```

<a id="sym-1665700"></a>

## boost::hana::replace_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replace.hpp, строка 25 · function

```
auto boost::hana::replace_t::operator ()(Xs && xs,OldVal && oldval,NewVal && newval) const
```

AST · строки 25–39

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Replace = BOOST_HANA_DISPATCH_IF(replace_impl<S>, hana::Functor<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Functor<S>::value, "hana::replace(xs, oldval, newval) requires 'xs' to be a Functor");
36 Возвращает Replace::apply(static_cast<Xs&&>(xs), static_cast<OldVal&&>(oldval), static_cast<NewVal&&>(newval))
```

<a id="sym-1665701"></a>

## boost::hana::replace_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replace.hpp, строка 46 · function

```
decltype(auto) boost::hana::replace_impl::apply(Xs && xs,OldVal && oldval,NewVal && newval)
```

AST · строки 46–52

```
47 Возвращает hana::replace_if( static_cast<Xs&&>(xs), hana::equal.to(static_cast<OldVal&&>(oldval)), static_cast<NewVal&&>(newval) )
```

<a id="sym-1665702"></a>

## boost::hana::replace_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replace_if.hpp, строка 25 · function

```
auto boost::hana::replace_if_t::operator ()(Xs && xs,Pred && pred,Value && value) const
```

AST · строки 25–39

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using ReplaceIf = BOOST_HANA_DISPATCH_IF(replace_if_impl<S>, hana::Functor<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Functor<S>::value, "hana::replace_if(xs, pred, value) requires 'xs' to be a Functor");
36 Возвращает ReplaceIf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred), static_cast<Value&&>(value))
```

<a id="sym-1665703"></a>

## boost::hana::replace_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replace_if.hpp, строка 45 · function

```
auto boost::hana::replace_if_impl::apply(Xs && xs,Pred && pred,Value && v)
```

AST · строки 45–50

```
46 Возвращает hana::adjust_if(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred), hana::always(static_cast<Value&&>(v)) )
```

<a id="sym-1665704"></a>

## boost::hana::replicate_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replicate.hpp, строка 31 · function

```
auto boost::hana::replicate_t::operator ()(X && x,N const & n) const
```

AST · строки 31–46

```
32 Операция — using Replicate = BOOST_HANA_DISPATCH_IF(replicate_impl<M>, hana::MonadPlus<M>::value && hana::IntegralConstant<N>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::MonadPlus<M>::value, "hana::replicate<M>(x, n) requires 'M' to be a MonadPlus");
41   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::replicate<M>(x, n) requires 'n' to be an IntegralConstant");
45 Возвращает Replicate::apply(static_cast<X&&>(x), n)
```

<a id="sym-1665705"></a>

## boost::hana::replicate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replicate.hpp, строка 52 · function

```
auto boost::hana::replicate_impl::apply(X && x,N const & n)
```

AST · строки 52–54

```
53 Возвращает hana::cycle(hana::lift<M>(static_cast<X&&>(x)), n)
```

<a id="sym-1665706"></a>

## boost::hana::replicate_impl::replicate_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replicate.hpp, строка 60 · function

```
auto boost::hana::replicate_impl::replicate_helper(X && x,std::index_sequence<i...>)
```

AST · строки 60–61

```
61 Возвращает hana::make<S>(((void)i, x)...)
```

<a id="sym-1665707"></a>

## boost::hana::replicate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/replicate.hpp, строка 64 · function

```
auto boost::hana::replicate_impl::apply(X && x,N const &)
```

AST · строки 64–68

```
65 Объявляет — constexpr std::size_t n = N::value;
66 Возвращает replicate_helper(static_cast<X&&>(x), std::make_index_sequence<n>{})
```

<a id="sym-1665708"></a>

## boost::hana::reverse_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/reverse.hpp, строка 29 · function

```
auto boost::hana::reverse_t::operator ()(Xs && xs) const
```

AST · строки 29–41

```
30 Операция — using S = typename hana::tag_of<Xs>::type;
31 Операция — using Reverse = BOOST_HANA_DISPATCH_IF(reverse_impl<S>, hana::Sequence<S>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Sequence<S>::value, "hana::reverse(xs) requires 'xs' to be a Sequence");
40 Возвращает Reverse::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665709"></a>

## boost::hana::reverse_impl::reverse_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/reverse.hpp, строка 47 · function

```
auto boost::hana::reverse_impl::reverse_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 47–51

```
48 Возвращает hana::make<S>( hana::at_c<sizeof...(i) - i - 1>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1665710"></a>

## boost::hana::reverse_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/reverse.hpp, строка 54 · function

```
auto boost::hana::reverse_impl::apply(Xs && xs)
```

AST · строки 54–57

```
55 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
56 Возвращает reverse_helper(static_cast<Xs&&>(xs), std::make_index_sequence<N>{})
```

<a id="sym-1665711"></a>

## boost::hana::reverse_fold_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/reverse_fold.hpp, строка 23 · function

```
decltype(auto) boost::hana::reverse_fold_t::operator ()(Xs && xs,S && s,F && f) const
```

AST · строки 23–27

```
24 Возвращает hana::fold_right(static_cast<Xs&&>(xs), static_cast<S&&>(s), hana::flip(static_cast<F&&>(f)))
```

<a id="sym-1665712"></a>

## boost::hana::reverse_fold_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/reverse_fold.hpp, строка 30 · function

```
decltype(auto) boost::hana::reverse_fold_t::operator ()(Xs && xs,F && f) const
```

AST · строки 30–33

```
31 Возвращает hana::fold_right(static_cast<Xs&&>(xs), hana::flip(static_cast<F&&>(f)))
```

<a id="sym-1665713"></a>

## boost::hana::scan_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 31 · function

```
auto boost::hana::scan_left_t::operator ()(Xs && xs,F const & f) const
```

AST · строки 31–43

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using ScanLeft = BOOST_HANA_DISPATCH_IF(scan_left_impl<S>, hana::Sequence<S>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Sequence<S>::value, "hana::scan_left(xs, f) requires 'xs' to be a Sequence");
42 Возвращает ScanLeft::apply(static_cast<Xs&&>(xs), f)
```

<a id="sym-1665714"></a>

## boost::hana::scan_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 46 · function

```
auto boost::hana::scan_left_t::operator ()(Xs && xs,State && state,F const & f) const
```

AST · строки 46–59

```
47 Операция — using S = typename hana::tag_of<Xs>::type;
48 Операция — using ScanLeft = BOOST_HANA_DISPATCH_IF(scan_left_impl<S>, hana::Sequence<S>::value );
52 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
53   Операция — static_assert(hana::Sequence<S>::value, "hana::scan_left(xs, state, f) requires 'xs' to be a Sequence");
57 Возвращает ScanLeft::apply(static_cast<Xs&&>(xs), static_cast<State&&>(state), f)
```

<a id="sym-1665715"></a>

## boost::hana::scan_left_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 67 · function

```
auto boost::hana::scan_left_impl::apply1_impl(Xs && xs,F const & f,std::index_sequence<n1,n2,ns...>)
```

AST · строки 67–76

```
68 Операция — static_assert(n1 == 0, "logic error in Boost.Hana: file a bug report");
71 Возвращает scan_left_impl::apply_impl( static_cast<Xs&&>(xs), hana::at_c<0>(static_cast<Xs&&>(xs)), f, std::index_sequence<n2, ns...>{} )
```

<a id="sym-1665716"></a>

## boost::hana::scan_left_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 79 · function

```
auto boost::hana::scan_left_impl::apply1_impl(Xs && xs,F const &,std::index_sequence<n>)
```

AST · строки 79–81

```
80 Возвращает hana::make<S>(hana::at_c<n>(static_cast<Xs&&>(xs)))
```

<a id="sym-1665717"></a>

## boost::hana::scan_left_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 84 · function

```
auto boost::hana::scan_left_impl::apply1_impl(Xs &&,F const &,std::index_sequence<>)
```

AST · строки 84–86

```
85 Возвращает hana::empty<S>()
```

<a id="sym-1665718"></a>

## boost::hana::scan_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 89 · function

```
auto boost::hana::scan_left_impl::apply(Xs && xs,F const & f)
```

AST · строки 89–93

```
90 Объявляет — constexpr std::size_t Len = decltype(hana::length(xs))::value;
91 Возвращает scan_left_impl::apply1_impl(static_cast<Xs&&>(xs), f, std::make_index_sequence<Len>{})
```

<a id="sym-1665719"></a>

## boost::hana::scan_left_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 100 · function

```
auto boost::hana::scan_left_impl::apply_impl(Xs && xs,State && state,F const & f,std::index_sequence<n1,n2,ns...>)
```

AST · строки 100–108

```
103 Объявляет — auto rest = scan_left_impl::apply_impl( static_cast<Xs&&>(xs), f(state, hana::at_c<n1>(static_cast<Xs&&>(xs))), f, std::index_sequence<n2, ns...>{});
107 Возвращает hana::prepend(std::move(rest), static_cast<State&&>(state))
```

<a id="sym-1665720"></a>

## boost::hana::scan_left_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 112 · function

```
auto boost::hana::scan_left_impl::apply_impl(Xs && xs,State && state,F const & f,std::index_sequence<n>)
```

AST · строки 112–115

```
113 Объявляет — auto new_state = f(state, hana::at_c<n>(static_cast<Xs&&>(xs)));
114 Возвращает hana::make<S>(static_cast<State&&>(state), std::move(new_state))
```

<a id="sym-1665721"></a>

## boost::hana::scan_left_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 119 · function

```
auto boost::hana::scan_left_impl::apply_impl(Xs &&,State && state,F const &,std::index_sequence<>)
```

AST · строки 119–121

```
120 Возвращает hana::make<S>(static_cast<State&&>(state))
```

<a id="sym-1665722"></a>

## boost::hana::scan_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_left.hpp, строка 124 · function

```
auto boost::hana::scan_left_impl::apply(Xs && xs,State && state,F const & f)
```

AST · строки 124–129

```
125 Объявляет — constexpr std::size_t Len = decltype(hana::length(xs))::value;
126 Возвращает scan_left_impl::apply_impl(static_cast<Xs&&>(xs), static_cast<State&&>(state), f, std::make_index_sequence<Len>{})
```

<a id="sym-1665723"></a>

## boost::hana::scan_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 32 · function

```
auto boost::hana::scan_right_t::operator ()(Xs && xs,F const & f) const
```

AST · строки 32–44

```
33 Операция — using S = typename hana::tag_of<Xs>::type;
34 Операция — using ScanRight = BOOST_HANA_DISPATCH_IF(scan_right_impl<S>, hana::Sequence<S>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::scan_right(xs, f) requires 'xs' to be a Sequence");
43 Возвращает ScanRight::apply(static_cast<Xs&&>(xs), f)
```

<a id="sym-1665724"></a>

## boost::hana::scan_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 47 · function

```
auto boost::hana::scan_right_t::operator ()(Xs && xs,State && state,F const & f) const
```

AST · строки 47–60

```
48 Операция — using S = typename hana::tag_of<Xs>::type;
49 Операция — using ScanRight = BOOST_HANA_DISPATCH_IF(scan_right_impl<S>, hana::Sequence<S>::value );
53 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
54   Операция — static_assert(hana::Sequence<S>::value, "hana::scan_right(xs, state, f) requires 'xs' to be a Sequence");
58 Возвращает ScanRight::apply(static_cast<Xs&&>(xs), static_cast<State&&>(state), f)
```

<a id="sym-1665725"></a>

## boost::hana::scan_right_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 68 · function

```
auto boost::hana::scan_right_impl::apply1_impl(Xs && xs,F const & f,std::index_sequence<n1,n2,ns...>)
```

AST · строки 68–73

```
69 Объявляет — auto rest = scan_right_impl::apply1_impl(static_cast<Xs&&>(xs), f, std::index_sequence<n2, ns...>{});
71 Объявляет — auto element = f(hana::at_c<n1>(static_cast<Xs&&>(xs)), hana::front(rest));
72 Возвращает hana::prepend(std::move(rest), std::move(element))
```

<a id="sym-1665726"></a>

## boost::hana::scan_right_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 76 · function

```
auto boost::hana::scan_right_impl::apply1_impl(Xs && xs,F const &,std::index_sequence<n>)
```

AST · строки 76–78

```
77 Возвращает hana::make<S>(hana::at_c<n>(static_cast<Xs&&>(xs)))
```

<a id="sym-1665727"></a>

## boost::hana::scan_right_impl::apply1_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 81 · function

```
auto boost::hana::scan_right_impl::apply1_impl(Xs &&,F const &,std::index_sequence<>)
```

AST · строки 81–83

```
82 Возвращает hana::empty<S>()
```

<a id="sym-1665728"></a>

## boost::hana::scan_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 86 · function

```
auto boost::hana::scan_right_impl::apply(Xs && xs,F const & f)
```

AST · строки 86–90

```
87 Объявляет — constexpr std::size_t Len = decltype(hana::length(xs))::value;
88 Возвращает scan_right_impl::apply1_impl(static_cast<Xs&&>(xs), f, std::make_index_sequence<Len>{})
```

<a id="sym-1665729"></a>

## boost::hana::scan_right_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 97 · function

```
auto boost::hana::scan_right_impl::apply_impl(Xs && xs,State && state,F const & f,std::index_sequence<n1,n2,ns...>)
```

AST · строки 97–105

```
100 Объявляет — auto rest = scan_right_impl::apply_impl(static_cast<Xs&&>(xs), static_cast<State&&>(state), f, std::index_sequence<n2, ns...>{});
103 Объявляет — auto element = f(hana::at_c<n1>(static_cast<Xs&&>(xs)), hana::front(rest));
104 Возвращает hana::prepend(std::move(rest), std::move(element))
```

<a id="sym-1665730"></a>

## boost::hana::scan_right_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 109 · function

```
auto boost::hana::scan_right_impl::apply_impl(Xs && xs,State && state,F const & f,std::index_sequence<n>)
```

AST · строки 109–112

```
110 Объявляет — auto element = f(hana::at_c<n>(static_cast<Xs&&>(xs)), state);
111 Возвращает hana::make<S>(std::move(element), static_cast<State&&>(state))
```

<a id="sym-1665731"></a>

## boost::hana::scan_right_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 116 · function

```
auto boost::hana::scan_right_impl::apply_impl(Xs &&,State && state,F const &,std::index_sequence<>)
```

AST · строки 116–118

```
117 Возвращает hana::make<S>(static_cast<State&&>(state))
```

<a id="sym-1665732"></a>

## boost::hana::scan_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/scan_right.hpp, строка 121 · function

```
auto boost::hana::scan_right_impl::apply(Xs && xs,State && state,F const & f)
```

AST · строки 121–126

```
122 Объявляет — constexpr std::size_t Len = decltype(hana::length(xs))::value;
123 Возвращает scan_right_impl::apply_impl(static_cast<Xs&&>(xs), static_cast<State&&>(state), f, std::make_index_sequence<Len>{})
```

<a id="sym-1665733"></a>

## boost::hana::second_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/second.hpp, строка 23 · function

```
decltype(auto) boost::hana::second_t::operator ()(Pair && pair) const
```

AST · строки 23–35

```
24 Операция — using P = typename hana::tag_of<Pair>::type;
25 Операция — using Second = BOOST_HANA_DISPATCH_IF(second_impl<P>, hana::Product<P>::value );
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Product<P>::value, "hana::second(pair) requires 'pair' to be a Product");
34 Возвращает Second::apply(static_cast<Pair&&>(pair))
```

<a id="sym-1665734"></a>

## boost::hana::second_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/second.hpp, строка 41 · prototype

```
auto boost::hana::second_impl::apply(Args &&...)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665735"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 67 · function

```
boost::hana::set::set(tuple<Xs...> const & xs)
```

AST · строки 67–69

```
68 Инициализирует — : storage(xs)
69 Пустое тело функции.
```

<a id="sym-1665736"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 71 · function

```
boost::hana::set::set(tuple<Xs...> && xs)
```

AST · строки 71–73

```
72 Инициализирует — : storage(static_cast<tuple<Xs...>&&>(xs))
73 Пустое тело функции.
```

<a id="sym-1665737"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 75 · prototype

```
boost::hana::set::set()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665738"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 76 · prototype

```
boost::hana::set::set(set const & other)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665739"></a>

## boost::hana::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 77 · prototype

```
boost::hana::set::set(set && other)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665740"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 97 · function

```
auto boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 97–118

```
98 Ветка препроцессора — #if defined(BOOST_HANA_CONFIG_ENABLE_DEBUG_MODE)
99   Операция — static_assert(detail::fast_and<hana::Comparable<Xs>::value...>::value, "hana::make_set(xs...) requires all the 'xs' to be Comparable");
102   Операция — static_assert(detail::fast_and<hana::Hashable<Xs>::value...>::value, "hana::make_set(xs...) requires all the 'xs' to be Hashable");
105   Операция — static_assert(detail::fast_and< Constant<decltype(hana::equal(xs, xs))>::value... >::value, "hana::make_set(xs...) requires all the 'xs' to be " "Comparable at compile-time");
111   Операция — static_assert(!detail::has_duplicates<Xs&&...>::value, "hana::make_set(xs...) requires all the 'xs' to be unique");
115 Возвращает set<typename detail::decay<Xs>::type...>{ hana::make_tuple(static_cast<Xs&&>(xs)...) }
```

<a id="sym-1665741"></a>

## boost::hana::equal_impl::equal_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 127 · function

```
auto boost::hana::equal_impl::equal_helper(S1 const & s1,S2 const & s2,hana::true_)
```

Возвращает результат hana::is_subset с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–128

```
128 Возвращает hana::is_subset(s1, s2)
```

<a id="sym-1665742"></a>

## boost::hana::equal_impl::equal_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 131 · function

```
auto boost::hana::equal_impl::equal_helper(S1 const &,S2 const &,hana::false_)
```

AST · строки 131–132

```
132 Возвращает hana::false_c
```

<a id="sym-1665743"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 135 · function

```
decltype(auto) boost::hana::equal_impl::apply(S1 && s1,S2 && s2)
```

AST · строки 135–140

```
136 Возвращает equal_impl::equal_helper(s1, s2, hana::bool_c< decltype(hana::length(s1.storage))::value == decltype(hana::length(s2.storage))::value >)
```

<a id="sym-1665744"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 149 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Set && set,F && f)
```

AST · строки 149–152

```
150 Возвращает hana::unpack(static_cast<Set&&>(set).storage, static_cast<F&&>(f))
```

<a id="sym-1665745"></a>

## boost::hana::find_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 161 · function

```
auto boost::hana::find_if_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 161–163

```
162 Возвращает hana::find_if(static_cast<Xs&&>(xs).storage, static_cast<Pred&&>(pred))
```

<a id="sym-1665746"></a>

## boost::hana::any_of_impl::any_of_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 172 · function

```
auto boost::hana::any_of_impl::any_of_helper::operator ()(X const &...x) const
```

AST · строки 172–174

```
173 Возвращает hana::or_(pred(x)...)
```

<a id="sym-1665747"></a>

## boost::hana::any_of_impl::any_of_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 175 · function

```
auto boost::hana::any_of_impl::any_of_helper::operator ()() const
```

AST · строки 175–177

```
176 Возвращает hana::false_c
```

<a id="sym-1665748"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 181 · function

```
auto boost::hana::any_of_impl::apply(Xs const & xs,Pred const & pred)
```

Возвращает результат hana::unpack с аргументами xs.storage, any_of_helper<Pred>{pred}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает hana::unpack(xs.storage, any_of_helper<Pred>{pred})
```

<a id="sym-1665749"></a>

## boost::hana::is_subset_impl::all_contained::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 192 · function

```
auto boost::hana::is_subset_impl::all_contained::operator ()(X const &...x) const
```

AST · строки 192–196

```
193 Возвращает hana::bool_c<detail::fast_and< hana::value<decltype(hana::contains(ys, x))>()... >::value>
```

<a id="sym-1665750"></a>

## boost::hana::is_subset_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 200 · function

```
auto boost::hana::is_subset_impl::apply(Xs const & xs,Ys const & ys)
```

Возвращает результат hana::unpack с аргументами xs, all_contained<Ys>{ys}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает hana::unpack(xs, all_contained<Ys>{ys})
```

<a id="sym-1665751"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 211 · function

```
decltype(auto) boost::hana::to_impl::apply(Xs && xs)
```

AST · строки 211–215

```
212 Возвращает hana::fold_left(static_cast<Xs&&>(xs), hana::make_set(), hana::insert)
```

<a id="sym-1665752"></a>

## boost::hana::insert_impl::insert_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 225 · function

```
auto boost::hana::insert_impl::insert_helper(Xs && xs,X &&,hana::true_,Indices)
```

AST · строки 225–227

```
226 Возвращает static_cast<Xs&&>(xs)
```

<a id="sym-1665753"></a>

## boost::hana::insert_impl::insert_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 231 · function

```
auto boost::hana::insert_impl::insert_helper(Xs && xs,X && x,hana::false_,std::index_sequence<n...>)
```

AST · строки 231–235

```
232 Возвращает hana::make_set( hana::at_c<n>(static_cast<Xs&&>(xs).storage)..., static_cast<X&&>(x) )
```

<a id="sym-1665754"></a>

## boost::hana::insert_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 238 · function

```
auto boost::hana::insert_impl::apply(Xs && xs,X && x)
```

AST · строки 238–243

```
239 Объявляет — constexpr bool c = hana::value<decltype(hana::contains(xs, x))>();
240 Объявляет — constexpr std::size_t size = std::remove_reference<Xs>::type::size;
241 Возвращает insert_helper(static_cast<Xs&&>(xs), static_cast<X&&>(x), hana::bool_c<c>, std::make_index_sequence<size>{})
```

<a id="sym-1665755"></a>

## boost::hana::erase_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 252 · function

```
decltype(auto) boost::hana::erase_key_impl::apply(Xs && xs,X && x)
```

AST · строки 252–258

```
253 Возвращает hana::unpack( hana::remove(static_cast<Xs&&>(xs).storage, static_cast<X&&>(x)), hana::make_set )
```

<a id="sym-1665756"></a>

## boost::hana::detail::set_insert_if_contains::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 270 · function

```
auto boost::hana::detail::set_insert_if_contains::helper(Result && result,Key && key,hana::true_)
```

AST · строки 270–272

```
271 Возвращает hana::insert(static_cast<Result&&>(result), static_cast<Key&&>(key))
```

<a id="sym-1665757"></a>

## boost::hana::detail::set_insert_if_contains::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 275 · function

```
auto boost::hana::detail::set_insert_if_contains::helper(Result && result,Key &&,hana::false_)
```

AST · строки 275–277

```
276 Возвращает static_cast<Result&&>(result)
```

<a id="sym-1665758"></a>

## boost::hana::detail::set_insert_if_contains::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 280 · function

```
auto boost::hana::detail::set_insert_if_contains::operator ()(Result && result,Key && key) const
```

AST · строки 280–285

```
281 Объявляет — constexpr bool keep = hana::value<decltype(hana::contains(ys, key))>();
282 Возвращает set_insert_if_contains::helper(static_cast<Result&&>(result), static_cast<Key&&>(key), hana::bool_c<keep>)
```

<a id="sym-1665759"></a>

## boost::hana::intersection_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 292 · function

```
auto boost::hana::intersection_impl::apply(Xs && xs,Ys const & ys)
```

AST · строки 292–295

```
293 Возвращает hana::fold_left(static_cast<Xs&&>(xs), hana::make_set(), detail::set_insert_if_contains<Ys>{ys})
```

<a id="sym-1665760"></a>

## boost::hana::union_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 304 · function

```
auto boost::hana::union_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 304–307

```
305 Возвращает hana::fold_left(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys), hana::insert)
```

<a id="sym-1665761"></a>

## boost::hana::difference_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/set.hpp, строка 316 · function

```
auto boost::hana::difference_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 316–319

```
317 Возвращает hana::fold_left(static_cast<Ys&&>(ys), static_cast<Xs&&>(xs), hana::erase_key)
```

<a id="sym-1665762"></a>

## boost::hana::slice_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 31 · function

```
auto boost::hana::slice_t::operator ()(Xs && xs,Indices && indices) const
```

AST · строки 31–47

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using Slice = BOOST_HANA_DISPATCH_IF(slice_impl<S>, hana::Sequence<S>::value && hana::Foldable<Indices>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::slice(xs, indices) requires 'xs' to be a Sequence");
42   Операция — static_assert(hana::Foldable<Indices>::value, "hana::slice(xs, indices) requires 'indices' to be Foldable");
46 Возвращает Slice::apply(static_cast<Xs&&>(xs), static_cast<Indices&&>(indices))
```

<a id="sym-1665763"></a>

## boost::hana::detail::take_arbitrary::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 57 · function

```
auto boost::hana::detail::take_arbitrary::operator ()(N const &...) const
```

AST · строки 57–59

```
58 Возвращает hana::make<S>(hana::at_c<N::value>(xs)...)
```

<a id="sym-1665764"></a>

## boost::hana::slice_impl::from_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 66 · function

```
auto boost::hana::slice_impl::from_offset(Xs && xs,std::index_sequence<i...>)
```

AST · строки 66–68

```
67 Возвращает hana::make<S>(hana::at_c<from + i>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665765"></a>

## boost::hana::slice_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 71 · function

```
auto boost::hana::slice_impl::apply(Xs && xs,hana::range<T,from,to> const &)
```

AST · строки 71–75

```
72 Возвращает slice_impl::from_offset<from>( static_cast<Xs&&>(xs), std::make_index_sequence<to - from>{} )
```

<a id="sym-1665766"></a>

## boost::hana::slice_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 84 · function

```
auto boost::hana::slice_impl::apply(Xs const & xs,Indices const & indices)
```

Возвращает результат hana::unpack с аргументами indices, detail::take_arbitrary<Xs const>{xs}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает hana::unpack(indices, detail::take_arbitrary<Xs const>{xs})
```

<a id="sym-1665767"></a>

## boost::hana::slice_c_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/slice.hpp, строка 92 · function

```
auto boost::hana::slice_c_t::operator ()(Xs && xs) const
```

AST · строки 92–95

```
93 Возвращает hana::slice(static_cast<Xs&&>(xs), hana::range_c<std::size_t, from, to>)
```

<a id="sym-1665768"></a>

## boost::hana::sort_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sort.hpp, строка 30 · function

```
auto boost::hana::sort_t::operator ()(Xs && xs,Predicate && pred) const
```

AST · строки 30–43

```
31 Операция — using S = typename hana::tag_of<Xs>::type;
32 Операция — using Sort = BOOST_HANA_DISPATCH_IF(sort_impl<S>, hana::Sequence<S>::value );
36 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
37   Операция — static_assert(hana::Sequence<S>::value, "hana::sort(xs, predicate) requires 'xs' to be a Sequence");
41 Возвращает Sort::apply(static_cast<Xs&&>(xs), static_cast<Predicate&&>(pred))
```

<a id="sym-1665769"></a>

## boost::hana::sort_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sort.hpp, строка 46 · function

```
auto boost::hana::sort_t::operator ()(Xs && xs) const
```

AST · строки 46–58

```
47 Операция — using S = typename hana::tag_of<Xs>::type;
48 Операция — using Sort = BOOST_HANA_DISPATCH_IF(sort_impl<S>, hana::Sequence<S>::value );
52 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
53   Операция — static_assert(hana::Sequence<S>::value, "hana::sort(xs) requires 'xs' to be a Sequence");
57 Возвращает Sort::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665770"></a>

## boost::hana::sort_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sort.hpp, строка 252 · function

```
auto boost::hana::sort_impl::apply_impl(Xs && xs,std::index_sequence<i...>)
```

AST · строки 252–254

```
253 Возвращает hana::make<S>(hana::at_c<i>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665771"></a>

## boost::hana::sort_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sort.hpp, строка 257 · function

```
auto boost::hana::sort_impl::apply(Xs && xs,Pred const &)
```

AST · строки 257–265

```
258 Объявляет — constexpr std::size_t Len = decltype(hana::length(xs))::value;
259 Операция — using Indices = typename detail::merge_sort_impl< detail::sort_predicate<Xs&&, Pred>, std::make_index_sequence<Len> >::type;
264 Возвращает apply_impl(static_cast<Xs&&>(xs), Indices{})
```

<a id="sym-1665772"></a>

## boost::hana::sort_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sort.hpp, строка 268 · function

```
auto boost::hana::sort_impl::apply(Xs && xs)
```

AST · строки 268–269

```
269 Возвращает sort_impl::apply(static_cast<Xs&&>(xs), hana::less)
```

<a id="sym-1665773"></a>

## boost::hana::span_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/span.hpp, строка 33 · function

```
auto boost::hana::span_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 33–45

```
34 Операция — using S = typename hana::tag_of<Xs>::type;
35 Операция — using Span = BOOST_HANA_DISPATCH_IF(span_impl<S>, hana::Sequence<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Sequence<S>::value, "hana::span(xs, pred) requires 'xs' to be a Sequence");
44 Возвращает Span::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665774"></a>

## boost::hana::span_impl::span_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/span.hpp, строка 51 · function

```
auto boost::hana::span_impl::span_helper(Xs && xs,std::index_sequence<before...>,std::index_sequence<after...>)
```

AST · строки 51–58

```
54 Возвращает hana::make_pair( hana::make<S>(hana::at_c<before>(static_cast<Xs&&>(xs))...), hana::make<S>(hana::at_c<sizeof...(before) + after>(static_cast<Xs&&>(xs))...) )
```

<a id="sym-1665775"></a>

## boost::hana::span_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/span.hpp, строка 61 · function

```
auto boost::hana::span_impl::apply(Xs && xs,Pred &&)
```

AST · строки 61–71

```
62 Операция — using FirstUnsatisfied = decltype( hana::unpack(static_cast<Xs&&>(xs), detail::first_unsatisfied_index<Pred&&>{}) );
66 Объявляет — constexpr std::size_t breakpoint = FirstUnsatisfied::value;
67 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
68 Возвращает span_helper(static_cast<Xs&&>(xs), std::make_index_sequence<breakpoint>{}, std::make_index_sequence<N - breakpoint>{})
```

<a id="sym-1665776"></a>

## boost::hana::string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 64 · function

```
char const * boost::hana::string::c_str()
```

AST · строки 64–66

```
65 Возвращает &detail::string_storage<s...>[0]
```

<a id="sym-1665777"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 81 · function

```
auto boost::hana::make_impl::apply(Chars const &...)
```

AST · строки 81–83

```
82 Возвращает hana::string<hana::value<Chars>()...>{}
```

<a id="sym-1665778"></a>

## boost::hana::string_detail::prepare_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 92 · function

```
string<S::get ()[N]...> boost::hana::string_detail::prepare_impl(S,std::index_sequence<N...>)
```

AST · строки 92–93

```
93 Возвращает {}
```

<a id="sym-1665779"></a>

## boost::hana::string_detail::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 96 · function

```
decltype(auto) boost::hana::string_detail::prepare(S s)
```

AST · строки 96–99

```
97 Возвращает prepare_impl(s, std::make_index_sequence<sizeof(S::get()) - 1>{})
```

<a id="sym-1665780"></a>

## boost::hana::literals::operator ""_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 117 · function

```
auto boost::hana::literals::operator ""_s()
```

AST · строки 117–123

```
118 Операция — static_assert(std::is_same<CharT, char>::value, "hana::string: Only narrow string literals are supported with " "the _s string literal right now. See https://github.com/boostorg/hana/issues/80 " "if you need support for fancier types of compile-time strings.");
122 Возвращает hana::string_c<s...>
```

<a id="sym-1665781"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 147 · function

```
char const * boost::hana::to_impl::apply(string<c...> const &)
```

AST · строки 147–148

```
148 Возвращает string<c...>::c_str()
```

<a id="sym-1665782"></a>

## boost::hana::detail::cx_strlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 155 · function

```
std::size_t boost::hana::detail::cx_strlen(char const * s)
```

AST · строки 155–160

```
156 Объявляет — std::size_t n = 0u;
157 Цикл с условием — while (*s != '\0')
158   Операция — ++s, ++n
159 Возвращает n
```

<a id="sym-1665783"></a>

## boost::hana::detail::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 163 · function

```
hana::string<hana::value<S> ()[I]...> boost::hana::detail::expand(std::index_sequence<I...>)
```

AST · строки 163–164

```
164 Возвращает {}
```

<a id="sym-1665784"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 173 · function

```
auto boost::hana::to_impl::apply(S const &)
```

AST · строки 173–177

```
174 Объявляет — constexpr char const* s = hana::value<S>();
175 Объявляет — constexpr std::size_t len = detail::cx_strlen(s);
176 Возвращает detail::expand<S>(std::make_index_sequence<len>{})
```

<a id="sym-1665785"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 186 · function

```
auto boost::hana::equal_impl::apply(S const &,S const &)
```

AST · строки 186–187

```
187 Возвращает hana::true_c
```

<a id="sym-1665786"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 190 · function

```
auto boost::hana::equal_impl::apply(S1 const &,S2 const &)
```

AST · строки 190–191

```
191 Возвращает hana::false_c
```

<a id="sym-1665787"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 201 · function

```
auto boost::hana::less_impl::apply(string<s1...> const &,string<s2...> const &)
```

AST · строки 201–209

```
203 Объявляет — constexpr char const c_str1[] = {s1..., '\0'};
204 Объявляет — constexpr char const c_str2[] = {s2..., '\0'};
205 Возвращает hana::bool_c<detail::lexicographical_compare( c_str1, c_str1 + sizeof...(s1), c_str2, c_str2 + sizeof...(s2) )>
```

<a id="sym-1665788"></a>

## boost::hana::plus_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 219 · function

```
auto boost::hana::plus_impl::apply(string<s1...> const &,string<s2...> const &)
```

AST · строки 219–221

```
220 Возвращает string<s1..., s2...>{}
```

<a id="sym-1665789"></a>

## boost::hana::zero_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 226 · function

```
auto boost::hana::zero_impl::apply()
```

AST · строки 226–228

```
227 Возвращает string<>{}
```

<a id="sym-1665790"></a>

## boost::hana::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 232 · function

```
auto boost::hana::operator +(string<s1...> const &,string<s2...> const &)
```

AST · строки 232–234

```
233 Возвращает hana::string<s1..., s2...>{}
```

<a id="sym-1665791"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 242 · function

```
decltype(auto) boost::hana::unpack_impl::apply(string<s...> const &,F && f)
```

AST · строки 242–243

```
243 Возвращает static_cast<F&&>(f)(char_<s>{}...)
```

<a id="sym-1665792"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 249 · function

```
auto boost::hana::length_impl::apply(string<s...> const &)
```

AST · строки 249–250

```
250 Возвращает hana::size_c<sizeof...(s)>
```

<a id="sym-1665793"></a>

## boost::hana::front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 259 · function

```
auto boost::hana::front_impl::apply(string<x,xs...> const &)
```

AST · строки 259–260

```
260 Возвращает hana::char_c<x>
```

<a id="sym-1665794"></a>

## boost::hana::drop_front_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 266 · function

```
auto boost::hana::drop_front_impl::helper(string<xs...> const &,std::index_sequence<i...>)
```

AST · строки 266–269

```
267 Объявляет — constexpr char s[] = {xs...};
268 Возвращает hana::string_c<s[i + N]...>
```

<a id="sym-1665795"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 272 · function

```
auto boost::hana::drop_front_impl::apply(string<xs...> const & s,N const &)
```

AST · строки 272–276

```
273 Возвращает helper<N::value>(s, std::make_index_sequence< (N::value < sizeof...(xs)) ? sizeof...(xs) - N::value : 0 >{})
```

<a id="sym-1665796"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 279 · function

```
auto boost::hana::drop_front_impl::apply(string<> const & s,N const &)
```

AST · строки 279–280

```
280 Возвращает s
```

<a id="sym-1665797"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 286 · function

```
auto boost::hana::is_empty_impl::apply(string<s...> const &)
```

AST · строки 286–287

```
287 Возвращает hana::bool_c<sizeof...(s) == 0>
```

<a id="sym-1665798"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 293 · function

```
auto boost::hana::at_impl::apply(string<s...> const &,N const &)
```

AST · строки 293–298

```
295 Объявляет — constexpr char characters[] = {s..., '\0'};
296 Объявляет — constexpr auto n = N::value;
297 Возвращает hana::char_c<characters[n]>
```

<a id="sym-1665799"></a>

## boost::hana::contains_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 308 · function

```
auto boost::hana::contains_impl::helper(string<s...> const &,C const &,hana::true_)
```

AST · строки 308–315

```
309 Объявляет — constexpr char const characters[] = {s..., '\0'};
310 Объявляет — constexpr char c = hana::value<C>();
311 Возвращает hana::bool_c< detail::find(characters, characters + sizeof...(s), c) != characters + sizeof...(s) >
```

<a id="sym-1665800"></a>

## boost::hana::contains_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 318 · function

```
auto boost::hana::contains_impl::helper(S const &,C const &,hana::false_)
```

AST · строки 318–319

```
319 Возвращает hana::false_c
```

<a id="sym-1665801"></a>

## boost::hana::contains_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 322 · function

```
auto boost::hana::contains_impl::apply(S const & s,C const & c)
```

Возвращает результат helper с аргументами s, c, hana::bool_c<hana::Constant<C>::value>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–323

```
323 Возвращает helper(s, c, hana::bool_c<hana::Constant<C>::value>)
```

<a id="sym-1665802"></a>

## boost::hana::find_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 329 · function

```
auto boost::hana::find_impl::apply(string<s...> const & str,Char const & c)
```

AST · строки 329–334

```
330 Возвращает hana::if_(contains_impl<string_tag>::apply(str, c), hana::just(c), hana::nothing )
```

<a id="sym-1665803"></a>

## boost::hana::hash_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/string.hpp, строка 343 · function

```
auto boost::hana::hash_impl::apply(String const &)
```

AST · строки 343–345

```
344 Возвращает hana::type_c<String>
```

<a id="sym-1665804"></a>

## boost::hana::suffix_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/suffix.hpp, строка 27 · function

```
auto boost::hana::suffix_t::operator ()(Xs && xs,Sfx && sfx) const
```

AST · строки 27–39

```
28 Операция — using M = typename hana::tag_of<Xs>::type;
29 Операция — using Suffix = BOOST_HANA_DISPATCH_IF(suffix_impl<M>, hana::MonadPlus<M>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::MonadPlus<M>::value, "hana::suffix(xs, sfx) requires 'xs' to be a MonadPlus");
38 Возвращает Suffix::apply(static_cast<Xs&&>(xs), static_cast<Sfx&&>(sfx))
```

<a id="sym-1665805"></a>

## boost::hana::suffix_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/suffix.hpp, строка 45 · function

```
auto boost::hana::suffix_impl::apply(Xs && xs,Z && z)
```

AST · строки 45–48

```
46 Возвращает hana::chain(static_cast<Xs&&>(xs), hana::partial(hana::prepend, hana::lift<M>(static_cast<Z&&>(z))))
```

<a id="sym-1665806"></a>

## boost::hana::sum_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sum.hpp, строка 29 · function

```
decltype(auto) boost::hana::sum_t::operator ()(Xs && xs) const
```

AST · строки 29–44

```
30 Операция — using S = typename hana::tag_of<Xs>::type;
31 Операция — using Sum = BOOST_HANA_DISPATCH_IF(sum_impl<S>, hana::Foldable<S>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Monoid<M>::value, "hana::sum<M> requires 'M' to be a Monoid");
39   Операция — static_assert(hana::Foldable<S>::value, "hana::sum<M>(xs) requires 'xs' to be Foldable");
43 Возвращает Sum::template apply<M>(static_cast<Xs&&>(xs))
```

<a id="sym-1665807"></a>

## boost::hana::sum_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/sum.hpp, строка 50 · function

```
decltype(auto) boost::hana::sum_impl::apply(Xs && xs)
```

AST · строки 50–52

```
51 Возвращает hana::fold_left(static_cast<Xs&&>(xs), hana::zero<M>(), hana::plus)
```

<a id="sym-1665808"></a>

## boost::hana::symmetric_difference_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/symmetric_difference.hpp, строка 24 · function

```
auto boost::hana::symmetric_difference_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 24–31

```
25 Операция — using S = typename hana::tag_of<Xs>::type;
26 Операция — using SymmetricDifference = BOOST_HANA_DISPATCH_IF(symmetric_difference_impl<S>, true );
30 Возвращает SymmetricDifference::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1665809"></a>

## boost::hana::symmetric_difference_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/symmetric_difference.hpp, строка 37 · function

```
auto boost::hana::symmetric_difference_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 37–42

```
38 Возвращает hana::union_( hana::difference(xs, ys), hana::difference(ys, xs) )
```

<a id="sym-1665810"></a>

## boost::hana::take_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_back.hpp, строка 31 · function

```
auto boost::hana::take_back_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 31–47

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using TakeBack = BOOST_HANA_DISPATCH_IF(take_back_impl<S>, hana::Sequence<S>::value && hana::IntegralConstant<N>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::take_back(xs, n) requires 'xs' to be a Sequence");
42   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::take_back(xs, n) requires 'n' to be an IntegralConstant");
46 Возвращает TakeBack::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1665811"></a>

## boost::hana::take_back_impl::take_back_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_back.hpp, строка 53 · function

```
auto boost::hana::take_back_impl::take_back_helper(Xs && xs,std::index_sequence<n...>)
```

AST · строки 53–55

```
54 Возвращает hana::make<S>(hana::at_c<start + n>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665812"></a>

## boost::hana::take_back_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_back.hpp, строка 58 · function

```
auto boost::hana::take_back_impl::apply(Xs && xs,N const &)
```

AST · строки 58–64

```
59 Объявляет — constexpr std::size_t n = N::value;
60 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
61 Объявляет — constexpr std::size_t start = n < len ? len - n : 0;
62 Возвращает take_back_helper<start>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? n : len)>{})
```

<a id="sym-1665813"></a>

## boost::hana::take_back_c_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_back.hpp, строка 70 · function

```
auto boost::hana::take_back_c_t::operator ()(Xs && xs) const
```

AST · строки 70–72

```
71 Возвращает hana::take_back(static_cast<Xs&&>(xs), hana::size_c<n>)
```

<a id="sym-1665814"></a>

## boost::hana::take_front_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_front.hpp, строка 31 · function

```
auto boost::hana::take_front_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 31–47

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using TakeFront = BOOST_HANA_DISPATCH_IF(take_front_impl<S>, hana::Sequence<S>::value && hana::IntegralConstant<N>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::take_front(xs, n) requires 'xs' to be a Sequence");
42   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::take_front(xs, n) requires 'n' to be an IntegralConstant");
46 Возвращает TakeFront::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1665815"></a>

## boost::hana::take_front_impl::take_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_front.hpp, строка 53 · function

```
auto boost::hana::take_front_impl::take_front_helper(Xs && xs,std::index_sequence<n...>)
```

AST · строки 53–55

```
54 Возвращает hana::make<S>(hana::at_c<n>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665816"></a>

## boost::hana::take_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_front.hpp, строка 58 · function

```
auto boost::hana::take_front_impl::apply(Xs && xs,N const &)
```

AST · строки 58–63

```
59 Объявляет — constexpr std::size_t n = N::value;
60 Объявляет — constexpr std::size_t size = decltype(hana::length(xs))::value;
61 Возвращает take_front_helper(static_cast<Xs&&>(xs), std::make_index_sequence<(n < size ? n : size)>{})
```

<a id="sym-1665817"></a>

## boost::hana::take_front_c_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_front.hpp, строка 69 · function

```
auto boost::hana::take_front_c_t::operator ()(Xs && xs) const
```

AST · строки 69–71

```
70 Возвращает hana::take_front(static_cast<Xs&&>(xs), hana::size_c<n>)
```

<a id="sym-1665818"></a>

## boost::hana::take_while_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_while.hpp, строка 26 · function

```
auto boost::hana::take_while_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 26–39

```
27 Операция — using S = typename hana::tag_of<Xs>::type;
28 Операция — using TakeWhile = BOOST_HANA_DISPATCH_IF(take_while_impl<S>, hana::Sequence<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Sequence<S>::value, "hana::take_while(xs, pred) requires 'xs' to be a Sequence");
37 Возвращает TakeWhile::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1665819"></a>

## boost::hana::take_while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/take_while.hpp, строка 45 · function

```
auto boost::hana::take_while_impl::apply(Xs && xs,Pred &&)
```

AST · строки 45–51

```
46 Операция — using FirstUnsatisfied = decltype( hana::unpack(static_cast<Xs&&>(xs), detail::first_unsatisfied_index<Pred&&>{}) );
50 Возвращает hana::take_front(static_cast<Xs&&>(xs), FirstUnsatisfied{})
```

<a id="sym-1665820"></a>

## boost::hana::tap_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tap.hpp, строка 26 · function

```
auto boost::hana::tap_t::operator ()(F && f) const
```

AST · строки 26–37

```
27 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
28   Операция — static_assert(hana::Monad<M>::value, "hana::tap<M> requires 'M' to be a Monad");
32 Операция — using Tap = BOOST_HANA_DISPATCH_IF(tap_impl<M>, hana::Monad<M>::value );
36 Возвращает Tap::apply(static_cast<F&&>(f))
```

<a id="sym-1665821"></a>

## boost::hana::detail::tap_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tap.hpp, строка 44 · function

```
auto boost::hana::detail::tap_helper::operator ()(F && f,X && x) const
```

AST · строки 44–47

```
45 Операция — (void)static_cast<F&&>(f)(x)
46 Возвращает hana::lift<M>(static_cast<X&&>(x))
```

<a id="sym-1665822"></a>

## boost::hana::tap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tap.hpp, строка 54 · function

```
auto boost::hana::tap_impl::apply(F && f)
```

AST · строки 54–55

```
55 Возвращает hana::partial(detail::tap_helper<M>{}, static_cast<F&&>(f))
```

<a id="sym-1665823"></a>

## boost::hana::then_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/then.hpp, строка 25 · function

```
decltype(auto) boost::hana::then_t::operator ()(Before && before,Xs && xs) const
```

AST · строки 25–42

```
26 Операция — using M = typename hana::tag_of<Before>::type;
27 Операция — using Then = BOOST_HANA_DISPATCH_IF(then_impl<M>, hana::Monad<M>::value && hana::Monad<Xs>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Monad<M>::value, "hana::then(before, xs) requires 'before' to be a Monad");
36   Операция — static_assert(hana::Monad<Xs>::value, "hana::then(before, xs) requires 'xs' to be a Monad");
40 Возвращает Then::apply(static_cast<Before&&>(before), static_cast<Xs&&>(xs))
```

<a id="sym-1665824"></a>

## boost::hana::then_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/then.hpp, строка 48 · function

```
decltype(auto) boost::hana::then_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 48–51

```
49 Возвращает hana::chain(static_cast<Xs&&>(xs), hana::always(static_cast<Ys&&>(ys)))
```

<a id="sym-1665825"></a>

## boost::hana::traits::detail::hana_trait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 29 · function

```
auto boost::hana::traits::detail::hana_trait::operator ()(T const &...) const
```

AST · строки 29–32

```
30 Операция — using Result = typename F<typename T::type...>::type;
31 Возвращает hana::integral_c<typename Result::value_type, Result::value>
```

<a id="sym-1665826"></a>

## boost::hana::traits::extent_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 122 · function

```
auto boost::hana::traits::extent_t::operator ()(T const &,N const &) const
```

AST · строки 122–126

```
123 Объявляет — constexpr unsigned n = N::value;
124 Операция — using Result = typename std::extent<typename T::type, n>::type;
125 Возвращает hana::integral_c<typename Result::value_type, Result::value>
```

<a id="sym-1665827"></a>

## boost::hana::traits::extent_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 129 · function

```
auto boost::hana::traits::extent_t::operator ()(T const & t) const
```

AST · строки 129–130

```
130 Возвращает (*this)(t, hana::uint_c<0>)
```

<a id="sym-1665828"></a>

## boost::hana::traits::aligned_storage_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 170 · function

```
auto boost::hana::traits::aligned_storage_t::operator ()(Len const &,Align const &) const
```

AST · строки 170–175

```
171 Объявляет — constexpr std::size_t len = Len::value;
172 Объявляет — constexpr std::size_t align = Align::value;
173 Операция — using Result = typename std::aligned_storage<len, align>::type;
174 Возвращает hana::type_c<Result>
```

<a id="sym-1665829"></a>

## boost::hana::traits::aligned_storage_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 178 · function

```
auto boost::hana::traits::aligned_storage_t::operator ()(Len const &) const
```

AST · строки 178–182

```
179 Объявляет — constexpr std::size_t len = Len::value;
180 Операция — using Result = typename std::aligned_storage<len>::type;
181 Возвращает hana::type_c<Result>
```

<a id="sym-1665830"></a>

## boost::hana::traits::aligned_union_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 187 · function

```
auto boost::hana::traits::aligned_union_t::operator ()(Len const &,T const &...) const
```

AST · строки 187–191

```
188 Объявляет — constexpr std::size_t len = Len::value;
189 Операция — using Result = typename std::aligned_union<len, typename T::type...>::type;
190 Возвращает hana::type_c<Result>
```

<a id="sym-1665831"></a>

## boost::hana::traits::declval_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/traits.hpp, строка 210 · prototype

```
std::add_rvalue_reference<typename T::type>::type boost::hana::traits::declval_t::operator ()(T const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1665832"></a>

## boost::hana::transform_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/transform.hpp, строка 29 · function

```
auto boost::hana::transform_t::operator ()(Xs && xs,F && f) const
```

AST · строки 29–41

```
30 Операция — using S = typename hana::tag_of<Xs>::type;
31 Операция — using Transform = BOOST_HANA_DISPATCH_IF(transform_impl<S>, hana::Functor<S>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Functor<S>::value, "hana::transform(xs, f) requires 'xs' to be a Functor");
40 Возвращает Transform::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665833"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/transform.hpp, строка 47 · function

```
auto boost::hana::transform_impl::apply(Xs && xs,F && f)
```

AST · строки 47–51

```
48 Возвращает hana::adjust_if(static_cast<Xs&&>(xs), hana::always(hana::true_c), static_cast<F&&>(f))
```

<a id="sym-1665834"></a>

## boost::hana::transform_impl::transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/transform.hpp, строка 61 · function

```
auto boost::hana::transform_impl::transformer::operator ()(Xs &&...xs) const
```

AST · строки 61–63

```
62 Возвращает hana::make<S>((*f)(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665835"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/transform.hpp, строка 68 · function

```
auto boost::hana::transform_impl::apply(Xs && xs,F && f)
```

AST · строки 68–72

```
70 Возвращает hana::unpack(static_cast<Xs&&>(xs), transformer<decltype(&f)>{&f})
```

<a id="sym-1665836"></a>

## boost::hana::detail::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 46 · function

```
void boost::hana::detail::assign(Xs & xs,Ys && ys,std::index_sequence<n...>)
```

AST · строки 46–51

```
47 Объявляет — int sequence[] = {int{}, ((void)( hana::at_c<n>(xs) = hana::at_c<n>(static_cast<Ys&&>(ys)) ), int{})...};
50 Операция — (void)sequence
```

<a id="sym-1665837"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 86 · function

```
boost::hana::tuple::tuple()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_HANA_TUPLE_HPP
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1665838"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 104 · function

```
boost::hana::tuple::tuple(detail::from_index_sequence_t,std::index_sequence<n...>,Other && other)
```

AST · строки 104–106

```
105 Инициализирует — : storage_(hana::at_c<n>(static_cast<Other&&>(other))...)
106 Пустое тело функции.
```

<a id="sym-1665839"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 112 · function

```
boost::hana::tuple::tuple()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_HANA_TUPLE_HPP
```

AST · строки 112–114

```
113 Инициализирует — : storage_()
114 Пустое тело функции.
```

<a id="sym-1665840"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 119 · function

```
boost::hana::tuple::tuple(Xn const &...xn)
```

AST · строки 119–121

```
120 Инициализирует — : storage_(xn...)
121 Пустое тело функции.
```

<a id="sym-1665841"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 127 · function

```
boost::hana::tuple::tuple(Yn &&...yn)
```

AST · строки 127–129

```
128 Инициализирует — : storage_(static_cast<Yn&&>(yn)...)
129 Пустое тело функции.
```

<a id="sym-1665842"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 134 · function

```
boost::hana::tuple::tuple(tuple<Yn...> const & other)
```

AST · строки 134–138

```
135 Инициализирует — : tuple(detail::from_index_sequence_t{}, std::make_index_sequence<sizeof...(Xn)>{}, other.storage_)
138 Пустое тело функции.
```

<a id="sym-1665843"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 143 · function

```
boost::hana::tuple::tuple(tuple<Yn...> && other)
```

AST · строки 143–147

```
144 Инициализирует — : tuple(detail::from_index_sequence_t{}, std::make_index_sequence<sizeof...(Xn)>{}, static_cast<tuple<Yn...>&&>(other).storage_)
147 Пустое тело функции.
```

<a id="sym-1665844"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 156 · function

```
boost::hana::tuple::tuple(tuple const & other)
```

AST · строки 156–160

```
157 Инициализирует — : tuple(detail::from_index_sequence_t{}, std::make_index_sequence<sizeof...(Xn)>{}, other.storage_)
160 Пустое тело функции.
```

<a id="sym-1665845"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 165 · function

```
boost::hana::tuple::tuple(tuple & other)
```

AST · строки 165–167

```
166 Инициализирует — : tuple(const_cast<tuple const&>(other))
167 Пустое тело функции.
```

<a id="sym-1665846"></a>

## boost::hana::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 172 · function

```
boost::hana::tuple::tuple(tuple && other)
```

AST · строки 172–176

```
173 Инициализирует — : tuple(detail::from_index_sequence_t{}, std::make_index_sequence<sizeof...(Xn)>{}, static_cast<tuple&&>(other).storage_)
176 Пустое тело функции.
```

<a id="sym-1665847"></a>

## boost::hana::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 182 · function

```
tuple & boost::hana::tuple::operator =(tuple<Yn...> const & other)
```

Границы Ctags · строки 182–186

```
183 Вызывает detail::assign(this->storage_, other.storage_, std::make_index_sequence<sizeof...(Xn)>{})
185 Возвращает *this
```

<a id="sym-1665848"></a>

## boost::hana::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 191 · function

```
tuple & boost::hana::tuple::operator =(tuple<Yn...> && other)
```

Границы Ctags · строки 191–195

```
192 Вызывает detail::assign(this->storage_, static_cast<tuple<Yn...>&&>(other).storage_, std::make_index_sequence<sizeof...(Xn)>{})
194 Возвращает *this
```

<a id="sym-1665849"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 222 · function

```
decltype(auto) boost::hana::unpack_impl::apply(tuple<> &&,F && f)
```

AST · строки 222–223

```
223 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1665850"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 225 · function

```
decltype(auto) boost::hana::unpack_impl::apply(tuple<> &,F && f)
```

AST · строки 225–226

```
226 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1665851"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 228 · function

```
decltype(auto) boost::hana::unpack_impl::apply(tuple<> const &,F && f)
```

AST · строки 228–229

```
229 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1665852"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 232 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Xs && xs,F && f)
```

AST · строки 232–234

```
233 Возвращает hana::unpack(static_cast<Xs&&>(xs).storage_, static_cast<F&&>(f))
```

<a id="sym-1665853"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 240 · function

```
auto boost::hana::length_impl::apply(tuple<Xs...> const &)
```

AST · строки 240–241

```
241 Возвращает hana::size_c<sizeof...(Xs)>
```

<a id="sym-1665854"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 250 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 250–253

```
251 Объявляет — constexpr std::size_t index = N::value;
252 Возвращает hana::at_c<index>(static_cast<Xs&&>(xs).storage_)
```

<a id="sym-1665855"></a>

## boost::hana::drop_front_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 259 · function

```
auto boost::hana::drop_front_impl::helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 259–261

```
260 Возвращает hana::make<tuple_tag>(hana::at_c<i+N>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665856"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 264 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 264–269

```
265 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
266 Возвращает helper<N::value>(static_cast<Xs&&>(xs), std::make_index_sequence< (N::value < len) ? len - N::value : 0 >{})
```

<a id="sym-1665857"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 275 · function

```
auto boost::hana::is_empty_impl::apply(tuple<Xs...> const &)
```

AST · строки 275–276

```
276 Возвращает hana::bool_c<sizeof...(Xs) == 0>
```

<a id="sym-1665858"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 281 · function

```
decltype(auto) boost::hana::at_c(tuple<Xs...> const & xs)
```

AST · строки 281–283

```
282 Возвращает hana::at_c<n>(xs.storage_)
```

<a id="sym-1665859"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 286 · function

```
decltype(auto) boost::hana::at_c(tuple<Xs...> & xs)
```

AST · строки 286–288

```
287 Возвращает hana::at_c<n>(xs.storage_)
```

<a id="sym-1665860"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 291 · function

```
decltype(auto) boost::hana::at_c(tuple<Xs...> && xs)
```

AST · строки 291–293

```
292 Возвращает hana::at_c<n>(static_cast<tuple<Xs...>&&>(xs).storage_)
```

<a id="sym-1665861"></a>

## boost::hana::index_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 298 · function

```
detail::index_if<Pred,Xs...>::type boost::hana::index_if_impl::apply(tuple<Xs...> const &,Pred const &)
```

AST · строки 298–300

```
300 Возвращает {}
```

<a id="sym-1665862"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/tuple.hpp, строка 315 · function

```
tuple<typename detail::decay<Xs>::type...> boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 315–316

```
316 Возвращает {static_cast<Xs&&>(xs)...}
```

<a id="sym-1665863"></a>

## boost::hana::basic_type::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 40 · function

```
auto boost::hana::basic_type::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 40–40

```
40 Возвращает *this
```

<a id="sym-1665864"></a>

## boost::hana::decltype_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 69 · function

```
auto boost::hana::decltype_t::operator ()(T &&) const
```

AST · строки 69–70

```
70 Возвращает hana::type_c<typename detail::decltype_t<T>::type>
```

<a id="sym-1665865"></a>

## boost::hana::typeid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 91 · function

```
auto boost::hana::typeid_t::operator ()(T &&) const
```

AST · строки 91–92

```
92 Возвращает hana::type_c<typename detail::typeid_t<T>::type>
```

<a id="sym-1665866"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 101 · function

```
auto boost::hana::make_impl::apply(T && t)
```

AST · строки 101–102

```
102 Возвращает hana::typeid_(static_cast<T&&>(t))
```

<a id="sym-1665867"></a>

## boost::hana::sizeof_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 110 · function

```
auto boost::hana::sizeof_t::operator ()(T &&) const
```

AST · строки 110–111

```
111 Возвращает hana::size_c<sizeof(typename detail::decltype_t<T>::type)>
```

<a id="sym-1665868"></a>

## boost::hana::alignof_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 119 · function

```
auto boost::hana::alignof_t::operator ()(T &&) const
```

AST · строки 119–120

```
120 Возвращает hana::size_c<alignof(typename detail::decltype_t<T>::type)>
```

<a id="sym-1665869"></a>

## boost::hana::type_detail::is_valid_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 130 · function

```
auto boost::hana::type_detail::is_valid_impl(int)
```

AST · строки 130–130

```
130 Возвращает hana::true_c
```

<a id="sym-1665870"></a>

## boost::hana::type_detail::is_valid_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 133 · function

```
auto boost::hana::type_detail::is_valid_impl(...)
```

AST · строки 133–133

```
133 Возвращает hana::false_c
```

<a id="sym-1665871"></a>

## boost::hana::type_detail::is_valid_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 138 · function

```
auto boost::hana::type_detail::is_valid_fun::operator ()(Args &&...) const
```

AST · строки 138–139

```
139 Возвращает is_valid_impl<F, Args&&...>(int{})
```

<a id="sym-1665872"></a>

## boost::hana::is_valid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 145 · function

```
auto boost::hana::is_valid_t::operator ()(F &&) const
```

AST · строки 145–146

```
146 Возвращает type_detail::is_valid_fun<F&&>{}
```

<a id="sym-1665873"></a>

## boost::hana::is_valid_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 149 · function

```
auto boost::hana::is_valid_t::operator ()(F &&,Args &&...) const
```

AST · строки 149–150

```
150 Возвращает type_detail::is_valid_impl<F&&, Args&&...>(int{})
```

<a id="sym-1665874"></a>

## boost::hana::template_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 184 · function

```
auto boost::hana::template_t::operator ()(T const &...) const
```

AST · строки 184–185

```
185 Возвращает hana::type<F<typename T::type...>>{}
```

<a id="sym-1665875"></a>

## boost::hana::metafunction_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 198 · function

```
hana::type<typename F<typename T::type...>::type> boost::hana::metafunction_t::operator ()(T const &...) const
```

AST · строки 198–198

```
198 Возвращает {}
```

<a id="sym-1665876"></a>

## boost::hana::metafunction_class_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 215 · function

```
hana::type<typename detail::always_first<F,T...>::type::apply::type> boost::hana::metafunction_class_t::operator ()(T const &...) const
```

AST · строки 215–215

```
215 Возвращает {}
```

<a id="sym-1665877"></a>

## boost::hana::integral_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 244 · function

```
Result boost::hana::integral_t::operator ()(T const &...) const
```

AST · строки 244–246

```
245 Возвращает Result{}
```

<a id="sym-1665878"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 265 · function

```
auto boost::hana::equal_impl::apply(basic_type<T> const &,basic_type<U> const &)
```

AST · строки 265–266

```
266 Возвращает hana::false_c
```

<a id="sym-1665879"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 269 · function

```
auto boost::hana::equal_impl::apply(basic_type<T> const &,basic_type<T> const &)
```

AST · строки 269–270

```
270 Возвращает hana::true_c
```

<a id="sym-1665880"></a>

## boost::hana::hash_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/type.hpp, строка 279 · function

```
T boost::hana::hash_impl::apply(T const & t)
```

AST · строки 279–280

```
280 Возвращает t
```

<a id="sym-1665881"></a>

## boost::hana::unfold_left_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_left.hpp, строка 36 · function

```
auto boost::hana::unfold_left_t::operator ()(State && state,F && f) const
```

AST · строки 36–41

```
37 Возвращает unfold_left_impl<S>::apply( static_cast<State&&>(state), static_cast<F&&>(f) )
```

<a id="sym-1665882"></a>

## boost::hana::unfold_left_impl::unfold_left_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_left.hpp, строка 49 · function

```
auto boost::hana::unfold_left_impl::unfold_left_helper::operator ()(F && f,P && p) const
```

AST · строки 49–57

```
50 Возвращает hana::append( unfold_left_impl::apply( hana::first(static_cast<P&&>(p)), static_cast<F&&>(f) ), hana::second(static_cast<P&&>(p)) )
```

<a id="sym-1665883"></a>

## boost::hana::unfold_left_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_left.hpp, строка 61 · function

```
auto boost::hana::unfold_left_impl::apply(Init && init,F && f)
```

AST · строки 61–67

```
62 Объявляет — decltype(auto) elt = f(static_cast<Init&&>(init));
63 Возвращает hana::maybe(empty<S>(), hana::partial(unfold_left_helper{}, static_cast<F&&>(f)), static_cast<decltype(elt)&&>(elt) )
```

<a id="sym-1665884"></a>

## boost::hana::unfold_right_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_right.hpp, строка 36 · function

```
auto boost::hana::unfold_right_t::operator ()(State && state,F && f) const
```

AST · строки 36–41

```
37 Возвращает unfold_right_impl<S>::apply( static_cast<State&&>(state), static_cast<F&&>(f) )
```

<a id="sym-1665885"></a>

## boost::hana::unfold_right_impl::unfold_right_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_right.hpp, строка 49 · function

```
auto boost::hana::unfold_right_impl::unfold_right_helper::operator ()(F && f,P && p) const
```

AST · строки 49–57

```
50 Возвращает hana::prepend( unfold_right_impl::apply( hana::second(static_cast<P&&>(p)), static_cast<F&&>(f) ), hana::first(static_cast<P&&>(p)) )
```

<a id="sym-1665886"></a>

## boost::hana::unfold_right_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unfold_right.hpp, строка 61 · function

```
auto boost::hana::unfold_right_impl::apply(Init && init,F && f)
```

AST · строки 61–67

```
62 Объявляет — decltype(auto) elt = f(static_cast<Init&&>(init));
63 Возвращает hana::maybe(hana::empty<S>(), hana::partial(unfold_right_helper{}, static_cast<F&&>(f)), static_cast<decltype(elt)&&>(elt) )
```

<a id="sym-1665887"></a>

## boost::hana::union_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/union.hpp, строка 22 · function

```
auto boost::hana::union_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 22–29

```
23 Операция — using S = typename hana::tag_of<Xs>::type;
24 Операция — using Union = BOOST_HANA_DISPATCH_IF(union_impl<S>, true );
28 Возвращает Union::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1665888"></a>

## boost::hana::union_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/union.hpp, строка 35 · prototype

```
auto boost::hana::union_impl::apply(Args &&...)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665889"></a>

## boost::hana::unique_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unique.hpp, строка 28 · function

```
auto boost::hana::unique_t::operator ()(Xs && xs) const
```

AST · строки 28–40

```
29 Операция — using S = typename hana::tag_of<Xs>::type;
30 Операция — using Unique = BOOST_HANA_DISPATCH_IF(unique_impl<S>, hana::Sequence<S>::value );
34 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
35   Операция — static_assert(hana::Sequence<S>::value, "hana::unique(xs) requires 'xs' to be a Sequence");
39 Возвращает Unique::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1665890"></a>

## boost::hana::unique_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unique.hpp, строка 43 · function

```
auto boost::hana::unique_t::operator ()(Xs && xs,Predicate && predicate) const
```

AST · строки 43–56

```
44 Операция — using S = typename hana::tag_of<Xs>::type;
45 Операция — using Unique = BOOST_HANA_DISPATCH_IF(unique_impl<S>, hana::Sequence<S>::value );
49 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
50   Операция — static_assert(hana::Sequence<S>::value, "hana::unique(xs, predicate) requires 'xs' to be a Sequence");
54 Возвращает Unique::apply(static_cast<Xs&&>(xs), static_cast<Predicate&&>(predicate))
```

<a id="sym-1665891"></a>

## boost::hana::unique_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unique.hpp, строка 62 · function

```
auto boost::hana::unique_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 62–67

```
63 Возвращает hana::transform( hana::group(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred)), hana::front )
```

<a id="sym-1665892"></a>

## boost::hana::unique_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unique.hpp, строка 70 · function

```
auto boost::hana::unique_impl::apply(Xs && xs)
```

AST · строки 70–71

```
71 Возвращает unique_impl::apply(static_cast<Xs&&>(xs), hana::equal)
```

<a id="sym-1665893"></a>

## boost::hana::unpack_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 36 · function

```
decltype(auto) boost::hana::unpack_t::operator ()(Xs && xs,F && f) const
```

AST · строки 36–48

```
37 Операция — using S = typename hana::tag_of<Xs>::type;
38 Операция — using Unpack = BOOST_HANA_DISPATCH_IF(unpack_impl<S>, hana::Foldable<S>::value );
42 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
43   Операция — static_assert(hana::Foldable<S>::value, "hana::unpack(xs, f) requires 'xs' to be Foldable");
47 Возвращает Unpack::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1665894"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 54 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Xs && xs,F && f)
```

AST · строки 54–58

```
55 Возвращает hana::fold_left(static_cast<Xs&&>(xs), static_cast<F&&>(f), hana::partial)()
```

<a id="sym-1665895"></a>

## boost::hana::unpack_impl::unpack_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 67 · function

```
decltype(auto) boost::hana::unpack_impl::unpack_helper(Xs && xs,F && f,std::index_sequence<i...>)
```

AST · строки 67–69

```
68 Возвращает static_cast<F&&>(f)(hana::at_c<i>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665896"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 72 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Xs && xs,F && f)
```

AST · строки 72–76

```
73 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
74 Возвращает unpack_helper(static_cast<Xs&&>(xs), static_cast<F&&>(f), std::make_index_sequence<N>{})
```

<a id="sym-1665897"></a>

## boost::hana::unpack_impl::unpack_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 83 · function

```
decltype(auto) boost::hana::unpack_impl::unpack_helper(Xs && xs,F && f,std::index_sequence<i...>)
```

AST · строки 83–85

```
84 Возвращает static_cast<F&&>(f)(static_cast<Xs&&>(xs)[i]...)
```

<a id="sym-1665898"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 88 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Xs && xs,F && f)
```

AST · строки 88–92

```
89 Возвращает unpack_impl::unpack_helper(static_cast<Xs&&>(xs), static_cast<F&&>(f), std::make_index_sequence<N>{})
```

<a id="sym-1665899"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 101 · function

```
decltype(auto) boost::hana::unpack_impl::apply(P && p,F && f)
```

AST · строки 101–106

```
102 Возвращает static_cast<F&&>(f)( hana::first(static_cast<P&&>(p)), hana::second(static_cast<P&&>(p)) )
```

<a id="sym-1665900"></a>

## boost::hana::struct_detail::almost_demux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 119 · function

```
decltype(auto) boost::hana::struct_detail::almost_demux::operator ()(F && f,Udt && udt,Members &&...g) const
```

AST · строки 119–125

```
120 Возвращает static_cast<F&&>(f)(hana::make_pair( hana::first(static_cast<Members&&>(g)), hana::second(static_cast<Members&&>(g)) (static_cast<Udt&&>(udt)) )...)
```

<a id="sym-1665901"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/unpack.hpp, строка 132 · function

```
decltype(auto) boost::hana::unpack_impl::apply(Udt && udt,F && f)
```

AST · строки 132–137

```
133 Возвращает hana::unpack(hana::accessors<S>(), hana::partial(struct_detail::almost_demux{}, static_cast<F&&>(f), static_cast<Udt&&>(udt)))
```

<a id="sym-1665902"></a>

## boost::hana::value_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/value.hpp, строка 27 · prototype

```
auto boost::hana::value_impl::apply(Args &&...args)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665903"></a>

## boost::hana::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/value.hpp, строка 31 · function

```
decltype(auto) boost::hana::value()
```

AST · строки 31–46

```
32 Операция — using RawT = typename std::remove_cv< typename std::remove_reference<T>::type >::type;
35 Операция — using C = typename hana::tag_of<RawT>::type;
36 Операция — using Value = BOOST_HANA_DISPATCH_IF( value_impl<C>, hana::Constant<C>::value );
40 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
41   Операция — static_assert(hana::Constant<C>::value, "hana::value<T>() requires 'T' to be a Constant");
45 Возвращает Value::template apply<RawT>()
```

<a id="sym-1665904"></a>

## boost::hana::value_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/value.hpp, строка 51 · function

```
auto boost::hana::value_impl::apply()
```

AST · строки 51–52

```
52 Возвращает C::value
```

<a id="sym-1665905"></a>

## boost::hana::while_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 30 · function

```
decltype(auto) boost::hana::while_t::operator ()(Pred && pred,State && state,F && f) const
```

AST · строки 30–45

```
31 Операция — using Cond = decltype(pred(state));
32 Операция — using Bool = typename hana::tag_of<Cond>::type;
33 Операция — using While = BOOST_HANA_DISPATCH_IF(while_impl<Bool>, hana::Logical<Bool>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Logical<Bool>::value, "hana::while_(pred, state, f) requires 'pred(state)' to be a Logical");
42 Возвращает While::apply(static_cast<Pred&&>(pred), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665906"></a>

## boost::hana::while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 51 · prototype

```
auto boost::hana::while_impl::apply(Args &&...)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665907"></a>

## boost::hana::while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 57 · function

```
decltype(true?f (static_cast<State &&> (state)):static_cast<State &&> (state)) boost::hana::while_impl::apply(Pred && pred,State && state,F && f)
```

AST · строки 57–72

```
63 Если (pred(state))
64   Объявляет — decltype(auto) r = f(static_cast<State&&>(state));
65   Возвращает hana::while_(static_cast<Pred&&>(pred), static_cast<decltype(r)&&>(r), static_cast<F&&>(f))
69 Иначе
70   Возвращает static_cast<State&&>(state)
```

<a id="sym-1665908"></a>

## boost::hana::while_impl::while_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 82 · function

```
State boost::hana::while_impl::while_helper(hana::false_,Pred &&,State && state,F &&)
```

AST · строки 82–84

```
83 Возвращает static_cast<State&&>(state)
```

<a id="sym-1665909"></a>

## boost::hana::while_impl::while_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 88 · function

```
decltype(auto) boost::hana::while_impl::while_helper(hana::true_,Pred && pred,State && state,F && f)
```

AST · строки 88–93

```
89 Объявляет — decltype(auto) r = f(static_cast<State&&>(state));
90 Возвращает hana::while_(static_cast<Pred&&>(pred), static_cast<decltype(r)&&>(r), static_cast<F&&>(f))
```

<a id="sym-1665910"></a>

## boost::hana::while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/while.hpp, строка 97 · function

```
decltype(auto) boost::hana::while_impl::apply(Pred && pred,State && state,F && f)
```

AST · строки 97–113

```
106 Объявляет — auto cond_ = pred(state);
107 Объявляет — constexpr auto cond = hana::value(cond_);
108 Объявляет — constexpr bool truth_value = hana::if_(cond, true, false);
109 Возвращает while_helper(hana::bool_c<truth_value>, static_cast<Pred&&>(pred), static_cast<State&&>(state), static_cast<F&&>(f))
```

<a id="sym-1665911"></a>

## boost::hana::zero_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zero.hpp, строка 28 · function

```
decltype(auto) boost::hana::zero_t::operator ()() const
```

AST · строки 28–39

```
29 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
30   Операция — static_assert(hana::Monoid<M>::value, "hana::zero<M>() requires 'M' to be a Monoid");
34 Операция — using Zero = BOOST_HANA_DISPATCH_IF(zero_impl<M>, hana::Monoid<M>::value );
38 Возвращает Zero::apply()
```

<a id="sym-1665912"></a>

## boost::hana::zero_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zero.hpp, строка 45 · prototype

```
auto boost::hana::zero_impl::apply(Args &&...)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1665913"></a>

## boost::hana::zero_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zero.hpp, строка 56 · function

```
T boost::hana::zero_impl::apply()
```

AST · строки 56–57

```
57 Возвращает static_cast<T>(0)
```

<a id="sym-1665914"></a>

## boost::hana::zero_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zero.hpp, строка 76 · function

```
decltype(auto) boost::hana::zero_impl::apply()
```

AST · строки 76–77

```
77 Возвращает hana::to<C>(detail::constant_from_zero<C>{})
```

<a id="sym-1665915"></a>

## boost::hana::zip_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip.hpp, строка 26 · function

```
auto boost::hana::zip_t::operator ()(Xs && xs,Ys &&...ys) const
```

AST · строки 26–38

```
27 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
28   Операция — static_assert(detail::fast_and< hana::Sequence<Xs>::value, hana::Sequence<Ys>::value... >::value, "hana::zip(xs, ys...) requires 'xs' and 'ys...' to be Sequences");
34 Возвращает zip_impl<typename hana::tag_of<Xs>::type>::apply( static_cast<Xs&&>(xs), static_cast<Ys&&>(ys)... )
```

<a id="sym-1665916"></a>

## boost::hana::zip_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip.hpp, строка 44 · function

```
decltype(auto) boost::hana::zip_impl::apply(Xs &&...xs)
```

AST · строки 44–46

```
45 Возвращает hana::zip_with(hana::make_tuple, static_cast<Xs&&>(xs)...)
```

<a id="sym-1665917"></a>

## boost::hana::zip_shortest_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_shortest.hpp, строка 26 · function

```
auto boost::hana::zip_shortest_t::operator ()(Xs && xs,Ys &&...ys) const
```

AST · строки 26–38

```
27 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
28   Операция — static_assert(detail::fast_and< hana::Sequence<Xs>::value, hana::Sequence<Ys>::value... >::value, "hana::zip_shortest(xs, ys...) requires 'xs' and 'ys...' to be Sequences");
34 Возвращает zip_shortest_impl<typename hana::tag_of<Xs>::type>::apply( static_cast<Xs&&>(xs), static_cast<Ys&&>(ys)... )
```

<a id="sym-1665918"></a>

## boost::hana::zip_shortest_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_shortest.hpp, строка 44 · function

```
decltype(auto) boost::hana::zip_shortest_impl::apply(Xs &&...xs)
```

AST · строки 44–47

```
45 Возвращает hana::zip_shortest_with(hana::make_tuple, static_cast<Xs&&>(xs)...)
```

<a id="sym-1665919"></a>

## boost::hana::zip_shortest_with_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_shortest_with.hpp, строка 32 · function

```
auto boost::hana::zip_shortest_with_t::operator ()(F && f,Xs && xs,Ys &&...ys) const
```

AST · строки 32–45

```
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(detail::fast_and< hana::Sequence<Xs>::value, hana::Sequence<Ys>::value... >::value, "hana::zip_shortest_with(f, xs, ys...) requires 'xs' and 'ys...' to be Sequences");
40 Возвращает zip_shortest_with_impl<typename hana::tag_of<Xs>::type>::apply( static_cast<F&&>(f), static_cast<Xs&&>(xs), static_cast<Ys&&>(ys)... )
```

<a id="sym-1665920"></a>

## boost::hana::zip_shortest_with_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_shortest_with.hpp, строка 51 · function

```
decltype(auto) boost::hana::zip_shortest_with_impl::apply(F && f,Xs &&...xs)
```

AST · строки 51–60

```
52 Объявляет — constexpr std::size_t lengths[] = { decltype(hana::length(xs))::value... };
55 Объявляет — constexpr std::size_t min_len = *detail::min_element(lengths, lengths + sizeof...(xs));
57 Возвращает hana::zip_with(static_cast<F&&>(f), hana::take_front(static_cast<Xs&&>(xs), hana::size_c<min_len>)... )
```

<a id="sym-1665921"></a>

## boost::hana::zip_with_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_with.hpp, строка 30 · function

```
auto boost::hana::zip_with_t::operator ()(F && f,Xs && xs,Ys &&...ys) const
```

AST · строки 30–43

```
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(detail::fast_and< hana::Sequence<Xs>::value, hana::Sequence<Ys>::value... >::value, "hana::zip_with(f, xs, ys...) requires 'xs' and 'ys...' to be Sequences");
38 Возвращает zip_with_impl<typename hana::tag_of<Xs>::type>::apply( static_cast<F&&>(f), static_cast<Xs&&>(xs), static_cast<Ys&&>(ys)... )
```

<a id="sym-1665922"></a>

## boost::hana::zip_with_impl::transverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_with.hpp, строка 49 · function

```
decltype(auto) boost::hana::zip_with_impl::transverse(F && f,Xs &&...xs)
```

AST · строки 49–51

```
50 Возвращает static_cast<F&&>(f)(hana::at_c<N>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1665923"></a>

## boost::hana::zip_with_impl::zip_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_with.hpp, строка 55 · function

```
auto boost::hana::zip_with_impl::zip_helper(std::index_sequence<N...>,F && f,Xs &&...xs)
```

AST · строки 55–57

```
56 Возвращает hana::make<S>(transverse<N>(f, xs...)...)
```

<a id="sym-1665924"></a>

## boost::hana::zip_with_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/zip_with.hpp, строка 61 · function

```
auto boost::hana::zip_with_impl::apply(F && f,X && x,Xs &&...xs)
```

AST · строки 61–66

```
62 Объявляет — constexpr std::size_t N = decltype(hana::length(x))::value;
63 Возвращает zip_helper(std::make_index_sequence<N>{}, static_cast<F&&>(f), static_cast<X&&>(x), static_cast<Xs&&>(xs)...)
```

<a id="sym-1665925"></a>

## boost::hash2::detail::bit_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/bit_cast.hpp, строка 20 · function

```
BOOST_CXX14_CONSTEXPR To boost::hash2::detail::bit_cast(From const & from)
```

AST · строки 20–46

```
22 Операция — static_assert( sizeof(From) == sizeof(To), "Types must be the same size" );
24 Ветка препроцессора — #if defined(BOOST_LIBSTDCXX_VERSION) && BOOST_LIBSTDCXX_VERSION < 50000
28   Ветка препроцессора — #else
30     Операция — static_assert( std::is_trivially_copyable<From>::value, "Types must be trivially copyable" );
31     Операция — static_assert( std::is_trivially_copyable<To>::value, "Types must be trivially copyable" );
35 Ветка препроцессора — #if defined(BOOST_HASH2_HAS_BUILTIN_BIT_CAST)
37   Возвращает __builtin_bit_cast( To, from )
39   Ветка препроцессора — #else
41     Объявляет — To to{};
42     Вызывает std::memcpy( &to, &from, sizeof(From) )
43     Возвращает to
```

<a id="sym-1665926"></a>

## boost::hash2::detail::provider_archetype::hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 25 · prototype

```
void boost::hash2::detail::provider_archetype::hash_append(Hash & h,Flavor const & f,T const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665927"></a>

## boost::hash2::detail::provider_archetype::hash_append_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 26 · prototype

```
void boost::hash2::detail::provider_archetype::hash_append_range(Hash & h,Flavor const & f,It first,It last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665928"></a>

## boost::hash2::detail::provider_archetype::hash_append_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 27 · prototype

```
void boost::hash2::detail::provider_archetype::hash_append_size(Hash & h,Flavor const & f,T const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665929"></a>

## boost::hash2::detail::provider_archetype::hash_append_range_and_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 28 · prototype

```
void boost::hash2::detail::provider_archetype::hash_append_range_and_size(Hash & h,Flavor const & f,It first,It last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665930"></a>

## boost::hash2::detail::provider_archetype::hash_append_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 29 · prototype

```
void boost::hash2::detail::provider_archetype::hash_append_unordered_range(Hash & h,Flavor const & f,It first,It last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665931"></a>

## boost::hash2::detail::hash_archetype::hash_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 36 · prototype

```
boost::hash2::detail::hash_archetype::hash_archetype()
```

Реализация для этой записи пока не установлена.

<a id="sym-1665932"></a>

## boost::hash2::detail::hash_archetype::hash_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 37 · prototype

```
boost::hash2::detail::hash_archetype::hash_archetype(std::uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665933"></a>

## boost::hash2::detail::hash_archetype::hash_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 38 · prototype

```
boost::hash2::detail::hash_archetype::hash_archetype(void const *,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665934"></a>

## boost::hash2::detail::hash_archetype::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 40 · prototype

```
void boost::hash2::detail::hash_archetype::update(void const *,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1665935"></a>

## boost::hash2::detail::hash_archetype::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/has_tag_invoke.hpp, строка 41 · prototype

```
result_type boost::hash2::detail::hash_archetype::result()
```

Реализация для этой записи пока не установлена.

<a id="sym-1665936"></a>

## boost::hash2::detail::is_constant_evaluated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/is_constant_evaluated.hpp, строка 17 · function

```
bool boost::hash2::detail::is_constant_evaluated()
```

AST · строки 17–28

```
19 Ветка препроцессора — #if defined(BOOST_HASH2_HAS_BUILTIN_IS_CONSTANT_EVALUATED)
21   Возвращает __builtin_is_constant_evaluated()
23   Ветка препроцессора — #else
25     Возвращает true
```

<a id="sym-1665937"></a>

## boost::hash2::detail::read_lane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 30 · function

```
BOOST_FORCEINLINE BOOST_HASH2_SHA3_CONSTEXPR std::uint64_t boost::hash2::detail::read_lane(unsigned char const (& state)[200],int x,int y)
```

Границы Ctags · строки 30–33

```
32 Возвращает detail::read64le( state + ( x + 5 * y ) * 8 )
```

<a id="sym-1665938"></a>

## boost::hash2::detail::write_lane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 35 · function

```
BOOST_FORCEINLINE BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::write_lane(unsigned char (& state)[200],int x,int y,std::uint64_t v)
```

AST · строки 35–38

```
37 Вызывает detail::write64le( state + ( x + 5 * y ) * 8, v )
```

<a id="sym-1665939"></a>

## boost::hash2::detail::xor_lane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 40 · function

```
BOOST_FORCEINLINE BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::xor_lane(unsigned char (& state)[200],int x,int y,std::uint64_t v)
```

AST · строки 40–43

```
42 Вызывает write_lane( state, x, y, read_lane( state, x, y ) ^ v )
```

<a id="sym-1665940"></a>

## boost::hash2::detail::rho_and_pi_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 45 · function

```
BOOST_FORCEINLINE BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::rho_and_pi_round(unsigned char (& state)[200],std::uint64_t & lane,int rot,int x,int y)
```

AST · строки 45–50

```
47 Объявляет — std::uint64_t temp = read_lane( state, x, y );
48 Вызывает write_lane( state, x, y, detail::rotl( lane, rot ) )
49 Записывает в lane значение temp
```

<a id="sym-1665941"></a>

## boost::hash2::detail::keccak_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 52 · function

```
BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::keccak_round(unsigned char (& state)[200])
```

AST · строки 52–148

```
57 Объявляет — std::uint64_t const C1[ 5 ] = { // state[ x ] ^ state[ x + 5 ] ^ state[ x + 10 ] ^ state[ x + 15 ] ^ state[ x + 20 ] read_lane( state, 0, 0 ) ^ read_lane( state, 0, 1 ) ^ read_lane( state, 0, 2 ) ^ read_lane( state, 0, 3 ) ^ read_lane( state, 0, 4 ), read_lane( state, 1, 0 ) ^ read_lane( state, 1, 1 ) ^ read_lane( state, 1, 2 ) ^ read_lane( state, 1, 3 ) ^ read_lane( state, 1, 4 ), read_lane( state, 2, 0 ) ^ read_lane( state, 2, 1 ) ^ read_lane( state, 2, 2 ) ^ read_lane( state, 2, 3 ) ^ read_lane( state, 2, 4 ), read_lane( state, 3, 0 ) ^ read_lane( state, 3, 1 ) ^ read_lane( state, 3, 2 ) ^ read_lane( state, 3, 3 ) ^ read_lane( state, 3, 4 ), read_lane( state, 4, 0 ) ^ read_lane( state, 4, 1 ) ^ read_lane( state, 4, 2 ) ^ read_lane( state, 4, 3 ) ^ read_lane( state, 4, 4 ), };
68 Объявляет — std::uint64_t const C2[ 5 ] = { // detail::rotl( C1[ x ], 1 ) detail::rotl( C1[ 0 ], 1 ), detail::rotl( C1[ 1 ], 1 ), detail::rotl( C1[ 2 ], 1 ), detail::rotl( C1[ 3 ], 1 ), detail::rotl( C1[ 4 ], 1 ), };
79 Цикл — for( int y = 0; y < 5; ++y )
86   Вызывает xor_lane( state, 0, y, C1[ 4 ] ^ C2[ 1 ] )
87   Вызывает xor_lane( state, 1, y, C1[ 0 ] ^ C2[ 2 ] )
88   Вызывает xor_lane( state, 2, y, C1[ 1 ] ^ C2[ 3 ] )
89   Вызывает xor_lane( state, 3, y, C1[ 2 ] ^ C2[ 4 ] )
90   Вызывает xor_lane( state, 4, y, C1[ 3 ] ^ C2[ 0 ] )
97 Объявляет — std::uint64_t lane = read_lane( state, 1, 0 );
99 Вызывает rho_and_pi_round( state, lane, 1, 0, 2 )
100 Вызывает rho_and_pi_round( state, lane, 3, 2, 1 )
101 Вызывает rho_and_pi_round( state, lane, 6, 1, 2 )
102 Вызывает rho_and_pi_round( state, lane, 10, 2, 3 )
103 Вызывает rho_and_pi_round( state, lane, 15, 3, 3 )
104 Вызывает rho_and_pi_round( state, lane, 21, 3, 0 )
105 Вызывает rho_and_pi_round( state, lane, 28, 0, 1 )
106 Вызывает rho_and_pi_round( state, lane, 36, 1, 3 )
107 Вызывает rho_and_pi_round( state, lane, 45, 3, 1 )
108 Вызывает rho_and_pi_round( state, lane, 55, 1, 4 )
109 Вызывает rho_and_pi_round( state, lane, 2, 4, 4 )
110 Вызывает rho_and_pi_round( state, lane, 14, 4, 0 )
111 Вызывает rho_and_pi_round( state, lane, 27, 0, 3 )
112 Вызывает rho_and_pi_round( state, lane, 41, 3, 4 )
113 Вызывает rho_and_pi_round( state, lane, 56, 4, 3 )
114 Вызывает rho_and_pi_round( state, lane, 8, 3, 2 )
115 Вызывает rho_and_pi_round( state, lane, 25, 2, 2 )
116 Вызывает rho_and_pi_round( state, lane, 43, 2, 0 )
117 Вызывает rho_and_pi_round( state, lane, 62, 0, 4 )
118 Вызывает rho_and_pi_round( state, lane, 18, 4, 2 )
119 Вызывает rho_and_pi_round( state, lane, 39, 2, 4 )
120 Вызывает rho_and_pi_round( state, lane, 61, 4, 1 )
121 Вызывает rho_and_pi_round( state, lane, 20, 1, 1 )
122 Вызывает rho_and_pi_round( state, lane, 44, 1, 0 )
128 Цикл — for( int y = 0; y < 5; ++y )
130   Объявляет — std::uint64_t const plane[ 5 ] = { read_lane( state, 0, y ), read_lane( state, 1, y ), read_lane( state, 2, y ), read_lane( state, 3, y ), read_lane( state, 4, y ), };
141   Вызывает write_lane( state, 0, y, plane[ 0 ] ^ ( ~plane[ 1 ] & plane[ 2 ] ) )
142   Вызывает write_lane( state, 1, y, plane[ 1 ] ^ ( ~plane[ 2 ] & plane[ 3 ] ) )
143   Вызывает write_lane( state, 2, y, plane[ 2 ] ^ ( ~plane[ 3 ] & plane[ 4 ] ) )
144   Вызывает write_lane( state, 3, y, plane[ 3 ] ^ ( ~plane[ 4 ] & plane[ 0 ] ) )
145   Вызывает write_lane( state, 4, y, plane[ 4 ] ^ ( ~plane[ 0 ] & plane[ 1 ] ) )
```

<a id="sym-1665942"></a>

## boost::hash2::detail::keccak_permute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/keccak.hpp, строка 171 · function

```
BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::keccak_permute(unsigned char (& state)[200])
```

AST · строки 171–178

```
173 Цикл — for( int i = 0; i < 24; ++i )
175   Вызывает keccak_round( state )
176   Вызывает xor_lane( state, 0, 0, iota_rc_holder<>::data[ i ] )
```

<a id="sym-1665943"></a>

## boost::hash2::detail::memcmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/memcmp.hpp, строка 21 · function

```
BOOST_FORCEINLINE int boost::hash2::detail::memcmp(unsigned char const * p,unsigned char const * q,std::size_t n)
```

Возвращает результат std::memcmp с аргументами  p, q, n . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает std::memcmp( p, q, n )
```

<a id="sym-1665944"></a>

## boost::hash2::detail::memcpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/memcpy.hpp, строка 21 · function

```
BOOST_FORCEINLINE void boost::hash2::detail::memcpy(unsigned char * d,unsigned char const * s,std::size_t n)
```

Передаёт управление std::memcpy с аргументами  d, s, n . Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает std::memcpy( d, s, n )
```

<a id="sym-1665945"></a>

## boost::hash2::detail::memset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/memset.hpp, строка 21 · function

```
BOOST_FORCEINLINE void boost::hash2::detail::memset(unsigned char * p,unsigned char v,std::size_t n)
```

Передаёт управление std::memset с аргументами  p, v, n . Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает std::memset( p, v, n )
```

<a id="sym-1665946"></a>

## boost::hash2::detail::read32le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/read.hpp, строка 21 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::read32le(unsigned char const * p)
```

Границы Ctags · строки 21–37

```
23 Если ( !detail::is_constant_evaluated() && endian::native == endian::little )
25   Объявляет — std::uint32_t v = 0;
26   Вызывает std::memcpy( &v, p, sizeof(v) )
27   Возвращает v
29 Иначе
31   Возвращает static_cast<std::uint32_t>( p[0] ) | ( static_cast<std::uint32_t>( p[1] ) << 8 ) | ( static_cast<std::uint32_t>( p[2] ) << 16 ) | ( static_cast<std::uint32_t>( p[3] ) << 24 )
```

<a id="sym-1665947"></a>

## boost::hash2::detail::read64le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/read.hpp, строка 39 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::read64le(unsigned char const * p)
```

Границы Ctags · строки 39–59

```
41 Если ( !detail::is_constant_evaluated() && endian::native == endian::little )
43   Объявляет — std::uint64_t v = 0;
44   Вызывает std::memcpy( &v, p, sizeof(v) )
45   Возвращает v
47 Иначе
49   Возвращает static_cast<std::uint64_t>( p[0] ) | ( static_cast<std::uint64_t>( p[1] ) << 8 ) | ( static_cast<std::uint64_t>( p[2] ) << 16 ) | ( static_cast<std::uint64_t>( p[3] ) << 24 ) | ( static_cast<std::uint64_t>( p[4] ) << 32 ) | ( static_cast<std::uint64_t>( p[5] ) << 40 ) | ( static_cast<std::uint64_t>( p[6] ) << 48 ) | ( static_cast<std::uint64_t>( p[7] ) << 56 )
```

<a id="sym-1665948"></a>

## boost::hash2::detail::read32be

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/read.hpp, строка 61 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::read32be(unsigned char const * p)
```

Границы Ctags · строки 61–68

```
63 Возвращает static_cast<std::uint32_t>( p[3] ) | ( static_cast<std::uint32_t>( p[2] ) << 8 ) | ( static_cast<std::uint32_t>( p[1] ) << 16 ) | ( static_cast<std::uint32_t>( p[0] ) << 24 )
```

<a id="sym-1665949"></a>

## boost::hash2::detail::read64be

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/read.hpp, строка 70 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::read64be(unsigned char const * p)
```

Границы Ctags · строки 70–81

```
72 Возвращает static_cast<std::uint64_t>( p[7] ) | ( static_cast<std::uint64_t>( p[6] ) << 8 ) | ( static_cast<std::uint64_t>( p[5] ) << 16 ) | ( static_cast<std::uint64_t>( p[4] ) << 24 ) | ( static_cast<std::uint64_t>( p[3] ) << 32 ) | ( static_cast<std::uint64_t>( p[2] ) << 40 ) | ( static_cast<std::uint64_t>( p[1] ) << 48 ) | ( static_cast<std::uint64_t>( p[0] ) << 56 )
```

<a id="sym-1665950"></a>

## boost::hash2::detail::rotl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/rot.hpp, строка 19 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::detail::rotl(std::uint32_t v,int k)
```

Границы Ctags · строки 19–22

```
21 Возвращает ( v << k ) | ( v >> ( 32 - k ) )
```

<a id="sym-1665951"></a>

## boost::hash2::detail::rotl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/rot.hpp, строка 25 · function

```
BOOST_FORCEINLINE std::uint64_t boost::hash2::detail::rotl(std::uint64_t v,int k)
```

Границы Ctags · строки 25–28

```
27 Возвращает ( v << k ) | ( v >> ( 64 - k ) )
```

<a id="sym-1665952"></a>

## boost::hash2::detail::rotr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/rot.hpp, строка 31 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::detail::rotr(std::uint32_t v,int k)
```

Границы Ctags · строки 31–34

```
33 Возвращает ( v >> k ) | ( v << ( 32 - k ) )
```

<a id="sym-1665953"></a>

## boost::hash2::detail::rotr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/rot.hpp, строка 37 · function

```
BOOST_FORCEINLINE std::uint64_t boost::hash2::detail::rotr(std::uint64_t v,int k)
```

Границы Ctags · строки 37–40

```
39 Возвращает ( v >> k ) | ( v << ( 64 - k ) )
```

<a id="sym-1665954"></a>

## boost::hash2::detail::write16le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 24 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write16le(unsigned char * p,std::uint16_t v)
```

AST · строки 24–35

```
26 Если ( !detail::is_constant_evaluated() && endian::native == endian::little )
28   Вызывает std::memcpy( p, &v, sizeof(v) )
30 Иначе
32   Записывает в p[0] значение static_cast<unsigned char>( v & 0xFF )
33   Записывает в p[1] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
```

<a id="sym-1665955"></a>

## boost::hash2::detail::write32le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 37 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write32le(unsigned char * p,std::uint32_t v)
```

AST · строки 37–50

```
39 Если ( !detail::is_constant_evaluated() && endian::native == endian::little )
41   Вызывает std::memcpy( p, &v, sizeof(v) )
43 Иначе
45   Записывает в p[0] значение static_cast<unsigned char>( v & 0xFF )
46   Записывает в p[1] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
47   Записывает в p[2] значение static_cast<unsigned char>( ( v >> 16 ) & 0xFF )
48   Записывает в p[3] значение static_cast<unsigned char>( ( v >> 24 ) & 0xFF )
```

<a id="sym-1665956"></a>

## boost::hash2::detail::write64le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 52 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write64le(unsigned char * p,std::uint64_t v)
```

AST · строки 52–69

```
54 Если ( !detail::is_constant_evaluated() && endian::native == endian::little )
56   Вызывает std::memcpy( p, &v, sizeof(v) )
58 Иначе
60   Записывает в p[0] значение static_cast<unsigned char>( v & 0xFF )
61   Записывает в p[1] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
62   Записывает в p[2] значение static_cast<unsigned char>( ( v >> 16 ) & 0xFF )
63   Записывает в p[3] значение static_cast<unsigned char>( ( v >> 24 ) & 0xFF )
64   Записывает в p[4] значение static_cast<unsigned char>( ( v >> 32 ) & 0xFF )
65   Записывает в p[5] значение static_cast<unsigned char>( ( v >> 40 ) & 0xFF )
66   Записывает в p[6] значение static_cast<unsigned char>( ( v >> 48 ) & 0xFF )
67   Записывает в p[7] значение static_cast<unsigned char>( ( v >> 56 ) & 0xFF )
```

<a id="sym-1665957"></a>

## boost::hash2::detail::write16be

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 73 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write16be(unsigned char * p,std::uint16_t v)
```

AST · строки 73–77

```
75 Записывает в p[0] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
76 Записывает в p[1] значение static_cast<unsigned char>( v & 0xFF )
```

<a id="sym-1665958"></a>

## boost::hash2::detail::write32be

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 79 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write32be(unsigned char * p,std::uint32_t v)
```

AST · строки 79–85

```
81 Записывает в p[0] значение static_cast<unsigned char>( ( v >> 24 ) & 0xFF )
82 Записывает в p[1] значение static_cast<unsigned char>( ( v >> 16 ) & 0xFF )
83 Записывает в p[2] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
84 Записывает в p[3] значение static_cast<unsigned char>( v & 0xFF )
```

<a id="sym-1665959"></a>

## boost::hash2::detail::write64be

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 87 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::write64be(unsigned char * p,std::uint64_t v)
```

AST · строки 87–97

```
89 Записывает в p[0] значение static_cast<unsigned char>( ( v >> 56 ) & 0xFF )
90 Записывает в p[1] значение static_cast<unsigned char>( ( v >> 48 ) & 0xFF )
91 Записывает в p[2] значение static_cast<unsigned char>( ( v >> 40 ) & 0xFF )
92 Записывает в p[3] значение static_cast<unsigned char>( ( v >> 32 ) & 0xFF )
93 Записывает в p[4] значение static_cast<unsigned char>( ( v >> 24 ) & 0xFF )
94 Записывает в p[5] значение static_cast<unsigned char>( ( v >> 16 ) & 0xFF )
95 Записывает в p[6] значение static_cast<unsigned char>( ( v >> 8 ) & 0xFF )
96 Записывает в p[7] значение static_cast<unsigned char>( v & 0xFF )
```

<a id="sym-1665960"></a>

## boost::hash2::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 106 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_integral<T>::value && sizeof (T)==1,void>::type boost::hash2::detail::write(T v,endian,unsigned char (& w)[sizeof (T)])
```

AST · строки 106–109

```
108 Записывает в w[ 0 ] значение static_cast<unsigned char>( v )
```

<a id="sym-1665961"></a>

## boost::hash2::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 114 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_integral<T>::value && sizeof (T)==2,void>::type boost::hash2::detail::write(T v,endian e,unsigned char (& w)[sizeof (T)])
```

AST · строки 114–124

```
116 Если ( e == endian::little )
118   Вызывает write16le( w, static_cast<std::uint16_t>( v ) )
120 Иначе
122   Вызывает write16be( w, static_cast<std::uint16_t>( v ) )
```

<a id="sym-1665962"></a>

## boost::hash2::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 129 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_integral<T>::value && sizeof (T)==4,void>::type boost::hash2::detail::write(T v,endian e,unsigned char (& w)[sizeof (T)])
```

AST · строки 129–139

```
131 Если ( e == endian::little )
133   Вызывает write32le( w, static_cast<std::uint32_t>( v ) )
135 Иначе
137   Вызывает write32be( w, static_cast<std::uint32_t>( v ) )
```

<a id="sym-1665963"></a>

## boost::hash2::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/detail/write.hpp, строка 144 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_integral<T>::value && sizeof (T)==8,void>::type boost::hash2::detail::write(T v,endian e,unsigned char (& w)[sizeof (T)])
```

AST · строки 144–154

```
146 Если ( e == endian::little )
148   Вызывает write64le( w, static_cast<std::uint64_t>( v ) )
150 Иначе
152   Вызывает write64be( w, static_cast<std::uint64_t>( v ) )
```

<a id="sym-1665964"></a>

## boost::hash2::digest::digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 31 · prototype

```
boost::hash2::digest::digest()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665965"></a>

## boost::hash2::digest::digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::digest::digest(unsigned char const (& v)[N])
```

Передаёт управление detail::memcpy с аргументами  data_, v, N . Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает detail::memcpy( data_, v, N )
```

<a id="sym-1665966"></a>

## boost::hash2::digest::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 48 · function

```
BOOST_CXX14_CONSTEXPR iterator boost::hash2::digest::begin()
```

AST · строки 48–48

```
48 Возвращает data_
```

<a id="sym-1665967"></a>

## boost::hash2::digest::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 49 · function

```
const_iterator boost::hash2::digest::begin() const
```

AST · строки 49–49

```
49 Возвращает data_
```

<a id="sym-1665968"></a>

## boost::hash2::digest::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 51 · function

```
BOOST_CXX14_CONSTEXPR iterator boost::hash2::digest::end()
```

AST · строки 51–51

```
51 Возвращает data_ + N
```

<a id="sym-1665969"></a>

## boost::hash2::digest::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 52 · function

```
const_iterator boost::hash2::digest::end() const
```

AST · строки 52–52

```
52 Возвращает data_ + N
```

<a id="sym-1665970"></a>

## boost::hash2::digest::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 56 · function

```
BOOST_CXX14_CONSTEXPR unsigned char * boost::hash2::digest::data()
```

AST · строки 56–56

```
56 Возвращает data_
```

<a id="sym-1665971"></a>

## boost::hash2::digest::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 57 · function

```
unsigned char const * boost::hash2::digest::data() const
```

AST · строки 57–57

```
57 Возвращает data_
```

<a id="sym-1665972"></a>

## boost::hash2::digest::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 59 · function

```
size_type boost::hash2::digest::size() const
```

AST · строки 59–59

```
59 Возвращает N
```

<a id="sym-1665973"></a>

## boost::hash2::digest::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 60 · function

```
size_type boost::hash2::digest::max_size() const
```

AST · строки 60–60

```
60 Возвращает N
```

<a id="sym-1665974"></a>

## boost::hash2::digest::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 64 · function

```
BOOST_CXX14_CONSTEXPR reference boost::hash2::digest::operator [](std::size_t i)
```

AST · строки 64–64

```
64 Вызывает BOOST_ASSERT( i < N )
64 Возвращает data_[ i ]
```

<a id="sym-1665975"></a>

## boost::hash2::digest::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 65 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::hash2::digest::operator [](std::size_t i) const
```

AST · строки 65–65

```
65 Вызывает BOOST_ASSERT( i < N )
65 Возвращает data_[ i ]
```

<a id="sym-1665976"></a>

## boost::hash2::digest::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 67 · function

```
BOOST_CXX14_CONSTEXPR reference boost::hash2::digest::front()
```

AST · строки 67–67

```
67 Возвращает data_[ 0 ]
```

<a id="sym-1665977"></a>

## boost::hash2::digest::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 68 · function

```
const_reference boost::hash2::digest::front() const
```

AST · строки 68–68

```
68 Возвращает data_[ 0 ]
```

<a id="sym-1665978"></a>

## boost::hash2::digest::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 70 · function

```
BOOST_CXX14_CONSTEXPR reference boost::hash2::digest::back()
```

AST · строки 70–70

```
70 Возвращает data_[ N-1 ]
```

<a id="sym-1665979"></a>

## boost::hash2::digest::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 71 · function

```
const_reference boost::hash2::digest::back() const
```

AST · строки 71–71

```
71 Возвращает data_[ N-1 ]
```

<a id="sym-1665980"></a>

## boost::hash2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 76 · function

```
BOOST_CXX14_CONSTEXPR bool boost::hash2::operator ==(digest<N> const & a,digest<N> const & b)
```

AST · строки 76–79

```
78 Возвращает detail::memcmp( a.data(), b.data(), N ) == 0
```

<a id="sym-1665981"></a>

## boost::hash2::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 81 · function

```
BOOST_CXX14_CONSTEXPR bool boost::hash2::operator !=(digest<N> const & a,digest<N> const & b)
```

AST · строки 81–84

```
83 Возвращает !( a == b )
```

<a id="sym-1665982"></a>

## boost::hash2::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 88 · function

```
BOOST_CXX14_CONSTEXPR char * boost::hash2::to_chars(digest<N> const & v,char * first,char * last)
```

AST · строки 88–104

```
90 Если ( last - first < static_cast<std::ptrdiff_t>( 2 * N ) )
92   Возвращает nullptr
95 Объявляет — constexpr char digits[] = "0123456789abcdef";
97 Цикл — for( std::size_t i = 0; i < N; ++i )
99   Записывает в first[ i*2 + 0 ] значение digits[ v[i] >> 4 ]
100   Записывает в first[ i*2 + 1 ] значение digits[ v[i] & 0x0F ]
103 Возвращает first + N * 2
```

<a id="sym-1665983"></a>

## boost::hash2::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 106 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::to_chars(digest<N> const & v,char (& w)[M])
```

AST · строки 106–110

```
108 Операция — static_assert( M >= 2 * N + 1, "Output buffer not large enough" );
109 Записывает в *to_chars( v, w, w + M ) значение 0
```

<a id="sym-1665984"></a>

## boost::hash2::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 114 · function

```
std::ostream & boost::hash2::operator <<(std::ostream & os,digest<N> const & v)
```

Границы Ctags · строки 114–121

```
116 Объявляет — char tmp[ 2*N+1 ];
117 Вызывает to_chars( v, tmp )
119 Операция — os << tmp
120 Возвращает os
```

<a id="sym-1665985"></a>

## boost::hash2::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/digest.hpp, строка 125 · function

```
std::string boost::hash2::to_string(digest<N> const & v)
```

AST · строки 125–131

```
127 Объявляет — char tmp[ 2*N+1 ];
128 Вызывает to_chars( v, tmp )
130 Возвращает std::string( tmp, 2*N )
```

<a id="sym-1665986"></a>

## boost::hash2::detail::fnv1a::fnv1a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 50 · prototype

```
boost::hash2::detail::fnv1a::fnv1a()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665987"></a>

## boost::hash2::detail::fnv1a::fnv1a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 52 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::detail::fnv1a::fnv1a(std::uint64_t seed)
```

AST · строки 52–60

```
54 Если ( seed )
56   Объявляет — unsigned char tmp[ 8 ] = {};
57   Вызывает detail::write64le( tmp, seed )
58   Вызывает update( tmp, 8 )
```

<a id="sym-1665988"></a>

## boost::hash2::detail::fnv1a::fnv1a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 62 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::detail::fnv1a::fnv1a(unsigned char const * p,std::size_t n)
```

AST · строки 62–72

```
64 Если ( n != 0 )
66   Вызывает update( p, n )
68   Объявляет — unsigned char tmp[ 4 ] = {};
69   Вызывает detail::write32le( tmp, static_cast<std::uint32_t>( n ) )
70   Вызывает update( tmp, 4 )
```

<a id="sym-1665989"></a>

## boost::hash2::detail::fnv1a::fnv1a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 74 · function

```
boost::hash2::detail::fnv1a::fnv1a(void const * p,std::size_t n)
```

AST · строки 74–76

```
74 Инициализирует — : fnv1a( static_cast<unsigned char const*>( p ), n )
75 Пустое тело функции.
```

<a id="sym-1665990"></a>

## boost::hash2::detail::fnv1a::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 78 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::fnv1a::update(unsigned char const * p,std::size_t n)
```

AST · строки 78–89

```
80 Объявляет — T h = st_;
82 Цикл — for( std::size_t i = 0; i < n; ++i )
84   Обновляет h операцией ^= с static_cast<T>( p[i] )
85   Обновляет h операцией *= с fnv1a_const<T>::prime
88 Записывает в st_ значение h
```

<a id="sym-1665991"></a>

## boost::hash2::detail::fnv1a::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 91 · function

```
void boost::hash2::detail::fnv1a::update(void const * pv,std::size_t n)
```

AST · строки 91–95

```
93 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
94 Вызывает update( p, n )
```

<a id="sym-1665992"></a>

## boost::hash2::detail::fnv1a::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 97 · function

```
BOOST_CXX14_CONSTEXPR T boost::hash2::detail::fnv1a::result()
```

AST · строки 97–108

```
99 Объявляет — T r = st_;
105 Записывает в st_ значение ( st_ ^ 0xFF ) * fnv1a_const<T>::prime
107 Возвращает r
```

<a id="sym-1665993"></a>

## boost::hash2::fnv1a_32::fnv1a_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 117 · prototype

```
boost::hash2::fnv1a_32::fnv1a_32()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665994"></a>

## boost::hash2::fnv1a_32::fnv1a_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 119 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::fnv1a_32::fnv1a_32(std::uint64_t seed)
```

Границы Ctags · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1665995"></a>

## boost::hash2::fnv1a_32::fnv1a_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 123 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::fnv1a_32::fnv1a_32(unsigned char const * p,std::size_t n)
```

Границы Ctags · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1665996"></a>

## boost::hash2::fnv1a_32::fnv1a_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 127 · function

```
boost::hash2::fnv1a_32::fnv1a_32(void const * p,std::size_t n)
```

AST · строки 127–129

```
127 Инициализирует — : detail::fnv1a<std::uint32_t>( p, n )
128 Пустое тело функции.
```

<a id="sym-1665997"></a>

## boost::hash2::fnv1a_64::fnv1a_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 136 · prototype

```
boost::hash2::fnv1a_64::fnv1a_64()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1665998"></a>

## boost::hash2::fnv1a_64::fnv1a_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 138 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::fnv1a_64::fnv1a_64(std::uint64_t seed)
```

Границы Ctags · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-1665999"></a>

## boost::hash2::fnv1a_64::fnv1a_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 142 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::fnv1a_64::fnv1a_64(unsigned char const * p,std::size_t n)
```

Границы Ctags · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-1666000"></a>

## boost::hash2::fnv1a_64::fnv1a_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/fnv1a.hpp, строка 146 · function

```
boost::hash2::fnv1a_64::fnv1a_64(void const * p,std::size_t n)
```

AST · строки 146–148

```
146 Инициализирует — : detail::fnv1a<std::uint64_t>( p, n )
147 Пустое тело функции.
```

