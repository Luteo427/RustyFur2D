# Записи 1625001–1626000

[По модулям](README.md) · [Предыдущий том](symbols-1625.md) · [Следующий том](symbols-1627.md)

<a id="sym-1625001"></a>

## boost::charconv::detail::impl::compute_left_closed_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1840 · function

```
BOOST_CHARCONV_SAFEBUFFERS ReturnType boost::charconv::detail::impl::compute_left_closed_directed(carrier_uint const two_fc,int exponent)
```

AST · строки 1840–1940

```
1846 Объявляет — ReturnType ret_value;
1849 Объявляет — const int minus_k = log::floor_log10_pow2(exponent) - kappa;
1850 Объявляет — const auto cache = CachePolicy::template get_cache<format>(-minus_k);
1851 Объявляет — const int beta = exponent + log::floor_log2_pow10(-minus_k);
1855 Объявляет — const auto deltai = compute_delta(cache, beta);
1857 Объявляет — const auto x_res = compute_mul(two_fc << beta, cache);
1858 Объявляет — auto xi = x_res.result;
1859 Объявляет — auto is_x_integer = x_res.is_integer;
1867 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<format, ieee754_binary32>::value)
1875 Если (!is_x_integer)
1877   Операция — ++xi
1884 Объявляет — BOOST_CXX14_CONSTEXPR auto big_divisor = compute_power(std::uint32_t(10), kappa + 1);
1889 Ветка препроцессора — #ifdef BOOST_NO_CXX14_CONSTEXPR
1890   Записывает в ret_value.significand значение div::divide_by_pow10<carrier_uint>(kappa + 1, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1, xi)
1891   Ветка препроцессора — #else
1892     Записывает в ret_value.significand значение div::divide_by_pow10<kappa + 1, carrier_uint, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1>(xi)
1895 Объявляет — auto r = std::uint32_t(xi - big_divisor * ret_value.significand);
1897 Если (r != 0)
1899   Операция — ++ret_value.significand
1900   Записывает в r значение big_divisor - r
1903 Если (r > deltai)
1905   Переходит к метке — goto small_divisor_case_label;
1907 Иначе
1907   Если (r == deltai)
1917     Объявляет — const auto z_res = compute_mul_parity(two_fc + 2, cache, beta);
1918     Если (z_res.parity || z_res.is_integer)
1920       Переходит к метке — goto small_divisor_case_label;
1925 Записывает в ret_value.exponent значение minus_k + kappa + 1
1926 Вызывает TrailingZeroPolicy::template on_trailing_zeros<impl>(ret_value)
1927 Возвращает ret_value
1934 Операция — small_divisor_case_label: ret_value.significand *= 10;
1936 Обновляет ret_value.significand операцией -= с div::small_division_by_pow10<kappa>(r)
1937 Записывает в ret_value.exponent значение minus_k + kappa
1938 Вызывает TrailingZeroPolicy::template no_trailing_zeros<impl>(ret_value)
1939 Возвращает ret_value
```

<a id="sym-1625002"></a>

## boost::charconv::detail::impl::compute_right_closed_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1943 · function

```
BOOST_CHARCONV_SAFEBUFFERS ReturnType boost::charconv::detail::impl::compute_right_closed_directed(carrier_uint const two_fc,const int exponent,bool shorter_interval)
```

AST · строки 1943–2008

```
1949 Объявляет — ReturnType ret_value;
1952 Объявляет — const int minus_k = log::floor_log10_pow2(exponent - (shorter_interval ? 1 : 0)) - kappa;
1953 Объявляет — const auto cache = CachePolicy::template get_cache<format>(-minus_k);
1954 Объявляет — const int beta = exponent + log::floor_log2_pow10(-minus_k);
1958 Объявляет — const auto deltai = shorter_interval ? compute_delta(cache, beta - 1) : compute_delta(cache, beta);
1959 Объявляет — carrier_uint const zi = compute_mul(two_fc << beta, cache).result;
1966 Объявляет — BOOST_CXX14_CONSTEXPR auto big_divisor = compute_power(std::uint32_t(10), kappa + 1);
1970 Ветка препроцессора — #ifdef BOOST_NO_CXX14_CONSTEXPR
1971   Записывает в ret_value.significand значение div::divide_by_pow10<carrier_uint>(kappa + 1, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1, zi)
1972   Ветка препроцессора — #else
1973     Записывает в ret_value.significand значение div::divide_by_pow10<kappa + 1, carrier_uint, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1>(zi)
1976 Объявляет — const auto r = std::uint32_t(zi - big_divisor * ret_value.significand);
1978 Если (r > deltai)
1980   Переходит к метке — goto small_divisor_case_label;
1982 Иначе
1982   Если (r == deltai)
1985     Если (!compute_mul_parity(two_fc - (shorter_interval ? 1 : 2), cache, beta).parity)
1987       Переходит к метке — goto small_divisor_case_label;
1992 Записывает в ret_value.exponent значение minus_k + kappa + 1
1993 Вызывает TrailingZeroPolicy::template on_trailing_zeros<impl>(ret_value)
1994 Возвращает ret_value
2001 Операция — small_divisor_case_label: ret_value.significand *= 10;
2003 Обновляет ret_value.significand операцией += с div::small_division_by_pow10<kappa>(r)
2004 Записывает в ret_value.exponent значение minus_k + kappa
2005 Вызывает TrailingZeroPolicy::template no_trailing_zeros<impl>(ret_value)
2007 Возвращает ret_value
```

<a id="sym-1625003"></a>

## boost::charconv::detail::impl::remove_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2011 · function

```
BOOST_FORCEINLINE int boost::charconv::detail::impl::remove_trailing_zeros(carrier_uint & n)
```

AST с фрагментами · строки 2011–2122

```
2013 Если (n == 0)
2015   Возвращает 0
2018 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<format, ieee754_binary32>::value)
2046 Операция — else { // Static assertion does not work unless if constexpr is supported // static_assert(std::is_same<format, ieee754_binary64>::value, "Must be a double type"); // Divide by 10^8 and reduce to 32-bits if divisible. // Since ret_value.significand <= (2^53 * 1000 - 1) / 1000 < 10^16, // n is at most of 16 digits. // This magic number is ceil(2^90 / 10^8). constexpr auto magic_number = UINT64_C(12379400392853802749)
2057 Объявляет — auto nm = umul128(n, magic_number);
2060 Если ((nm.high & ((std::uint64_t(1) << (90 - 64)) - 1)) == 0 && nm.low < magic_number)
2063   Объявляет — auto n32 = static_cast<std::uint32_t>(nm.high >> (90 - 64));
2065   Объявляет — constexpr auto mod_inv_5 = UINT32_C(0xcccccccd);
2066   Объявляет — constexpr auto mod_inv_25 = mod_inv_5 * mod_inv_5;
2068   Объявляет — int s = 8;
2069   Цикл с условием — while (true)
2071     Объявляет — auto q = boost::core::rotr(n32 * mod_inv_25, 2);
2072     Если (q <= (std::numeric_limits<std::uint32_t>::max)() / 100)
2074       Записывает в n32 значение q
2075       Обновляет s операцией += с 2
2077     Иначе
2079       Выходит из ближайшего цикла или switch — break;
2083   Объявляет — auto q = boost::core::rotr(n32 * mod_inv_5, 1);
2084   Если (q <= (std::numeric_limits<std::uint32_t>::max)() / 10)
2086     Записывает в n32 значение q
2087     Обновляет s операцией |= с 1
2090   Записывает в n значение n32
2091   Возвращает s
2095 Объявляет — constexpr auto mod_inv_5 = UINT64_C(0xcccccccccccccccd);
2096 Объявляет — constexpr auto mod_inv_25 = mod_inv_5 * mod_inv_5;
2098 Объявляет — int s = 0;
2099 Цикл с условием — while (true)
2101   Объявляет — auto q = static_cast<carrier_uint>(boost::core::rotr(n * mod_inv_25, 2));
2102   Если (q <= (std::numeric_limits<std::uint64_t>::max)() / 100)
2104     Записывает в n значение q
2105     Обновляет s операцией += с 2
2107   Иначе
2109     Выходит из ближайшего цикла или switch — break;
2113 Объявляет — auto q = static_cast<carrier_uint>(boost::core::rotr(n * mod_inv_5, 1));
2114 Если (q <= (std::numeric_limits<std::uint64_t>::max)() / 10)
2116   Записывает в n значение q
2117   Обновляет s операцией |= с 1
2120 Возвращает s
```

<a id="sym-1625004"></a>

## boost::charconv::detail::impl::compute_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2125 · function

```
compute_mul_result boost::charconv::detail::impl::compute_mul(carrier_uint u,cache_entry_type const & cache)
```

AST · строки 2125–2129

```
2127 Объявляет — auto r = umul96_upper64(u, cache);
2128 Возвращает {carrier_uint(r >> 32), carrier_uint(r) == 0}
```

<a id="sym-1625005"></a>

## boost::charconv::detail::impl::compute_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2132 · function

```
compute_mul_result boost::charconv::detail::impl::compute_mul(carrier_uint u,cache_entry_type const & cache)
```

AST · строки 2132–2136

```
2134 Объявляет — auto r = umul192_upper128(u, cache);
2135 Возвращает {r.high, r.low == 0}
```

<a id="sym-1625006"></a>

## boost::charconv::detail::impl::compute_delta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2139 · function

```
std::uint32_t boost::charconv::detail::impl::compute_delta(cache_entry_type const & cache,int beta)
```

AST · строки 2139–2143

```
2142 Возвращает std::uint32_t(cache >> (cache_bits - 1 - beta))
```

<a id="sym-1625007"></a>

## boost::charconv::detail::impl::compute_delta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2146 · function

```
std::uint32_t boost::charconv::detail::impl::compute_delta(cache_entry_type const & cache,int beta)
```

AST · строки 2146–2150

```
2149 Возвращает std::uint32_t(cache.high >> (carrier_bits - 1 - beta))
```

<a id="sym-1625008"></a>

## boost::charconv::detail::impl::compute_mul_parity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2153 · function

```
compute_mul_parity_result boost::charconv::detail::impl::compute_mul_parity(carrier_uint two_f,cache_entry_type const & cache,int beta)
```

AST · строки 2153–2159

```
2157 Объявляет — auto r = umul96_lower64(two_f, cache);
2158 Возвращает {((r >> (64 - beta)) & 1) != 0, std::uint32_t(r >> (32 - beta)) == 0}
```

<a id="sym-1625009"></a>

## boost::charconv::detail::impl::compute_mul_parity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2162 · function

```
compute_mul_parity_result boost::charconv::detail::impl::compute_mul_parity(carrier_uint two_f,cache_entry_type const & cache,int beta)
```

AST · строки 2162–2168

```
2166 Объявляет — auto r = umul192_lower128(two_f, cache);
2167 Возвращает {((r.high >> (64 - beta)) & 1) != 0, ((r.high << beta) | (r.low >> (64 - beta))) == 0}
```

<a id="sym-1625010"></a>

## boost::charconv::detail::impl::compute_left_endpoint_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2171 · function

```
carrier_uint boost::charconv::detail::impl::compute_left_endpoint_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2171–2174

```
2173 Возвращает carrier_uint((cache - (cache >> (significand_bits + 2))) >> (cache_bits - significand_bits - 1 - beta))
```

<a id="sym-1625011"></a>

## boost::charconv::detail::impl::compute_left_endpoint_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2177 · function

```
carrier_uint boost::charconv::detail::impl::compute_left_endpoint_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2177–2180

```
2179 Возвращает (cache.high - (cache.high >> (significand_bits + 2))) >> (carrier_bits - significand_bits - 1 - beta)
```

<a id="sym-1625012"></a>

## boost::charconv::detail::impl::compute_right_endpoint_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2183 · function

```
carrier_uint boost::charconv::detail::impl::compute_right_endpoint_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2183–2186

```
2185 Возвращает carrier_uint((cache + (cache >> (significand_bits + 1))) >> (cache_bits - significand_bits - 1 - beta))
```

<a id="sym-1625013"></a>

## boost::charconv::detail::impl::compute_right_endpoint_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2189 · function

```
carrier_uint boost::charconv::detail::impl::compute_right_endpoint_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2189–2192

```
2191 Возвращает (cache.high + (cache.high >> (significand_bits + 1))) >> (carrier_bits - significand_bits - 1 - beta)
```

<a id="sym-1625014"></a>

## boost::charconv::detail::impl::compute_round_up_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2195 · function

```
carrier_uint boost::charconv::detail::impl::compute_round_up_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2195–2198

```
2197 Возвращает (carrier_uint(cache >> (cache_bits - significand_bits - 2 - beta)) + 1) / 2
```

<a id="sym-1625015"></a>

## boost::charconv::detail::impl::compute_round_up_for_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2201 · function

```
carrier_uint boost::charconv::detail::impl::compute_round_up_for_shorter_interval_case(cache_entry_type const & cache,int beta)
```

AST · строки 2201–2204

```
2203 Возвращает ((cache.high >> (carrier_bits - significand_bits - 2 - beta)) + 1) / 2
```

<a id="sym-1625016"></a>

## boost::charconv::detail::impl::is_right_endpoint_integer_shorter_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2206 · function

```
bool boost::charconv::detail::impl::is_right_endpoint_integer_shorter_interval(int exponent)
```

AST · строки 2206–2210

```
2208 Возвращает exponent >= case_shorter_interval_right_endpoint_lower_threshold && exponent <= case_shorter_interval_right_endpoint_upper_threshold
```

<a id="sym-1625017"></a>

## boost::charconv::detail::impl::is_left_endpoint_integer_shorter_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2212 · function

```
bool boost::charconv::detail::impl::is_left_endpoint_integer_shorter_interval(int exponent)
```

AST · строки 2212–2216

```
2214 Возвращает exponent >= case_shorter_interval_left_endpoint_lower_threshold && exponent <= case_shorter_interval_left_endpoint_upper_threshold
```

<a id="sym-1625018"></a>

## boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2259 · function

```
FoundPolicyInfo boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl(FoundPolicyInfo)
```

AST · строки 2259–2262

```
2261 Возвращает {}
```

<a id="sym-1625019"></a>

## boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2266 · function

```
auto boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl(FoundPolicyInfo,FirstPolicy,RemainingPolicies...remainings)
```

Возвращает результат get_policy_impl с аргументами found_policy_pair<FirstPolicy, policy_found_info::unique>{}, remainings.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2266–2269

```
2268 Возвращает get_policy_impl(found_policy_pair<FirstPolicy, policy_found_info::unique>{}, remainings...)
```

<a id="sym-1625020"></a>

## boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2273 · function

```
auto boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl(FoundPolicyInfo,FirstPolicy,RemainingPolicies...remainings)
```

Возвращает результат get_policy_impl с аргументами found_policy_pair<FirstPolicy, policy_found_info::repeated>{}, remainings.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2273–2276

```
2275 Возвращает get_policy_impl(found_policy_pair<FirstPolicy, policy_found_info::repeated>{}, remainings...)
```

<a id="sym-1625021"></a>

## boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2280 · function

```
auto boost::charconv::detail::policy_impl::base_default_pair::get_policy_impl(FoundPolicyInfo,FirstPolicy,RemainingPolicies...remainings)
```

Возвращает результат get_policy_impl с аргументами FoundPolicyInfo{}, remainings.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2283

```
2282 Возвращает get_policy_impl(FoundPolicyInfo{}, remainings...)
```

<a id="sym-1625022"></a>

## boost::charconv::detail::policy_impl::base_default_pair::get_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2286 · function

```
found_policy_pair<DefaultPolicy,policy_found_info::not_found> boost::charconv::detail::policy_impl::base_default_pair::get_policy(Policies...policies)
```

Возвращает результат get_policy_impl с аргументами found_policy_pair<DefaultPolicy, policy_found_info::not_found>{}, policies.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2289

```
2288 Возвращает get_policy_impl(found_policy_pair<DefaultPolicy, policy_found_info::not_found>{}, policies...)
```

<a id="sym-1625023"></a>

## boost::charconv::detail::policy_impl::check_policy_validity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2297 · function

```
bool boost::charconv::detail::policy_impl::check_policy_validity(Policy,base_default_pair_list<>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2297–2300

```
2299 Возвращает false
```

<a id="sym-1625024"></a>

## boost::charconv::detail::policy_impl::check_policy_validity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2303 · function

```
bool boost::charconv::detail::policy_impl::check_policy_validity(Policy,base_default_pair_list<FirstBaseDefaultPair,RemainingBaseDefaultPairs...>)
```

AST · строки 2303–2307

```
2305 Возвращает std::is_base_of<typename FirstBaseDefaultPair::base, Policy>::value || check_policy_validity(Policy{}, base_default_pair_list<RemainingBaseDefaultPairs...>{})
```

<a id="sym-1625025"></a>

## boost::charconv::detail::policy_impl::check_policy_list_validity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2310 · function

```
bool boost::charconv::detail::policy_impl::check_policy_list_validity(BaseDefaultPairList)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2310–2313

```
2312 Возвращает true
```

<a id="sym-1625026"></a>

## boost::charconv::detail::policy_impl::check_policy_list_validity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2316 · function

```
bool boost::charconv::detail::policy_impl::check_policy_list_validity(BaseDefaultPairList,FirstPolicy,RemainingPolicies...remaining_policies)
```

AST · строки 2316–2320

```
2318 Возвращает check_policy_validity(FirstPolicy{}, BaseDefaultPairList{}) && check_policy_list_validity(BaseDefaultPairList{}, remaining_policies...)
```

<a id="sym-1625027"></a>

## boost::charconv::detail::policy_impl::make_policy_holder_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2335 · function

```
found_policy_pair_list<repeated,FoundPolicyPairs...> boost::charconv::detail::policy_impl::make_policy_holder_impl(base_default_pair_list<>,found_policy_pair_list<repeated,FoundPolicyPairs...>,Policies...)
```

AST · строки 2335–2339

```
2338 Возвращает found_policy_pair_list<repeated, FoundPolicyPairs...>{}
```

<a id="sym-1625028"></a>

## boost::charconv::detail::policy_impl::make_policy_holder_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2343 · function

```
auto boost::charconv::detail::policy_impl::make_policy_holder_impl(base_default_pair_list<FirstBaseDefaultPair,RemainingBaseDefaultPairs...>,found_policy_pair_list<repeated,FoundPolicyPairs...>,Policies...policies)
```

AST · строки 2343–2351

```
2346 Операция — using new_found_policy_pair = decltype(FirstBaseDefaultPair::get_policy(policies...));
2348 Возвращает make_policy_holder_impl(base_default_pair_list<RemainingBaseDefaultPairs...>{}, found_policy_pair_list < repeated || new_found_policy_pair::found_info == policy_found_info::repeated, new_found_policy_pair, FoundPolicyPairs... > {}, policies...)
```

<a id="sym-1625029"></a>

## boost::charconv::detail::policy_impl::convert_to_policy_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2354 · function

```
policy_holder<RawPolicies...> boost::charconv::detail::policy_impl::convert_to_policy_holder(found_policy_pair_list<repeated>,RawPolicies...)
```

AST · строки 2354–2357

```
2356 Возвращает policy_holder<RawPolicies...>{}
```

<a id="sym-1625030"></a>

## boost::charconv::detail::policy_impl::convert_to_policy_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2360 · function

```
auto boost::charconv::detail::policy_impl::convert_to_policy_holder(found_policy_pair_list<repeated,FirstFoundPolicyPair,RemainingFoundPolicyPairs...>,RawPolicies...policies)
```

Возвращает результат convert_to_policy_holder с аргументами found_policy_pair_list<repeated, RemainingFoundPolicyPairs...>{}, typename FirstFoundPolicyPair::policy{}, policies.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 2360–2364

```
2363 Возвращает convert_to_policy_holder(found_policy_pair_list<repeated, RemainingFoundPolicyPairs...>{}, typename FirstFoundPolicyPair::policy{}, policies...)
```

<a id="sym-1625031"></a>

## boost::charconv::detail::policy_impl::make_policy_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2367 · function

```
auto boost::charconv::detail::policy_impl::make_policy_holder(BaseDefaultPairList,Policies...policies)
```

AST · строки 2367–2379

```
2369 Операция — static_assert(check_policy_list_validity(BaseDefaultPairList{}, Policies{}...), "jkj::dragonbox: an invalid policy is specified");
2372 Операция — using policy_pair_list = decltype(make_policy_holder_impl( BaseDefaultPairList{}, found_policy_pair_list<false>{}, policies...));
2375 Операция — static_assert(!policy_pair_list::repeated, "jkj::dragonbox: each policy should be specified at most once");
2378 Возвращает convert_to_policy_holder(policy_pair_list{})
```

<a id="sym-1625032"></a>

## boost::charconv::detail::to_decimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2394 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_SAFEBUFFERS auto boost::charconv::detail::to_decimal(dragonbox_signed_significand_bits<Float,FloatTraits> dragonbox_signed_significand_bits,unsigned int exponent_bits,BOOST_ATTRIBUTE_UNUSED Policies...policies)
```

AST с фрагментами · строки 2394–2543

```
2401 Объявляет — using namespace policy_impl;
2403 Ветка препроцессора — #ifdef BOOST_CHARCONV_NO_CXX14_RETURN_TYPE_DEDUCTION
2405   Операция — using policy_holder = policy_holder<decimal_to_binary_rounding::nearest_to_even, binary_to_decimal_rounding::to_even, cache::full, sign::return_sign, trailing_zero::remove>;
2407   Ветка препроцессора — #else
2409     Операция — using policy_holder = decltype(make_policy_holder( base_default_pair_list<base_default_pair<sign::base, sign::return_sign>, base_default_pair<trailing_zero::base, trailing_zero::remove>, base_default_pair<decimal_to_binary_rounding::base, decimal_to_binary_rounding::nearest_to_even>, base_default_pair<binary_to_decimal_rounding::base, binary_to_decimal_rounding::to_even>, base_default_pair<cache::base, cache::full>>{}, policies...));
2421 Операция — using return_type = decimal_fp<typename FloatTraits::carrier_uint, policy_holder::return_has_sign, policy_holder::report_trailing_zeros>;
2423 Объявляет — return_type ret = policy_holder::template delegate<return_type>(dragonbox_signed_significand_bits, [exponent_bits, dragonbox_signed_significand_bits](policy_impl::decimal_to_binary_rounding::nearest_to_even interval_type_provider) { using format = typename FloatTraits::format; constexpr auto tag = decltype(interval_type_provider)::tag; auto two_fc = dragonbox_signed_significand_bits.remove_sign_bit_and_shift(); auto exponent = int(exponent_bits); BOOST_IF_CONSTEXPR (tag == decimal_to_binary_rounding::tag_t::to_nearest) { // NOLINT: if constexpr not always false // Is the input a normal number? if (exponent != 0) { exponent += format::exponent_bias - format::significand_bits; // Shorter interval case; proceed like Schubfach. // One might think this condition is wrong, since when exponent_bits == 1 // and two_fc == 0, the interval is actually regular. However, it turns out // that this seemingly wrong condition is actually fine, because the end // result is anyway the same. // // [binary32] // (fc-1/2) * 2^e = 1.175'494'28... * 10^-38 // (fc-1/4) * 2^e = 1.175'494'31... * 10^-38 // fc * 2^e = 1.175'494'35... * 10^-38 // (fc+1/2) * 2^e = 1.175'494'42... * 10^-38 // // Hence, shorter_interval_case will return 1.175'494'4 * 10^-38. // 1.175'494'3 * 10^-38 is also a correct shortest representation that will // be rejected if we assume shorter interval, but 1.175'494'4 * 10^-38 is // closer to the true value so it doesn't matter.
                    //
                    // [binary64]
                    // (fc-1/2) * 2^e = 2.225'073'858'507'201'13... * 10^-308 // (fc-1/4) * 2^e = 2.225'073'858'507'201'25... * 10^-308
                    //    fc    * 2^e = 2.225'073'858'507'201'38... * 10^-308 // (fc+1/2) * 2^e = 2.225'073'858'507'201'63... * 10^-308
                    //
                    // Hence, shorter_interval_case will return 2.225'073'858'507'201'4 * // 10^-308. This is indeed of the shortest length, and it is the unique one // closest to the true value among valid representations of the same length. static_assert(std::is_same<format, ieee754_binary32>::value || std::is_same<format, ieee754_binary64>::value, "Format must be IEEE754 binary 32 or 64"); if (two_fc == 0) { return decltype(interval_type_provider)::template invoke_shorter_interval_case<return_type>( dragonbox_signed_significand_bits, [exponent]() { return detail::impl<Float, FloatTraits>:: template compute_nearest_shorter< return_type, typename decltype(interval_type_provider):: shorter_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder:: binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>( exponent); }); } two_fc |= (decltype(two_fc)(1) << (format::significand_bits + 1)); } // Is the input a subnormal number? else { exponent = format::min_exponent - format::significand_bits; } return decltype(interval_type_provider)::template invoke_normal_interval_case<return_type>( dragonbox_signed_significand_bits, [two_fc, exponent](bool additional_args) { return detail::impl<Float, FloatTraits>:: template compute_nearest_normal< return_type, typename decltype(interval_type_provider)::normal_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder::binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>(two_fc, exponent, additional_args); }); } else BOOST_IF_CONSTEXPR (tag == decimal_to_binary_rounding::tag_t::left_closed_directed) // NOLINT: if constexpr not always false { // Is the input a normal number? if (exponent != 0) { exponent += format::exponent_bias - format::significand_bits; two_fc |= (decltype(two_fc)(1) << (format::significand_bits + 1)); } // Is the input a subnormal number? else { exponent = format::min_exponent - format::significand_bits; } return detail::impl<Float>::template compute_left_closed_directed< return_type, typename policy_holder::trailing_zero_policy, typename policy_holder::cache_policy>(two_fc, exponent); } else { // Assertion does not work unless if constexpr is defined // static_assert(tag == decimal_to_binary_rounding::tag_t::right_closed_directed, "Tag should be right_closed_direction"); bool shorter_interval = false; // Is the input a normal number? if (exponent != 0) { if (two_fc == 0 && exponent != 1) { shorter_interval = true; } exponent += format::exponent_bias - format::significand_bits; two_fc |= (decltype(two_fc)(1) << (format::significand_bits + 1)); } // Is the input a subnormal number? else { exponent = format::min_exponent - format::significand_bits; } return detail::impl<Float>::template compute_right_closed_directed< return_type, typename policy_holder::trailing_zero_policy, typename policy_holder::cache_policy>(two_fc, exponent, shorter_interval); } });
2541 Вызывает policy_holder::handle_sign(dragonbox_signed_significand_bits, ret)
2542 Возвращает ret
```

<a id="sym-1625033"></a>

## boost::charconv::detail::to_decimal::__anonc196e69c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2424 · function

```
boost::charconv::detail::to_decimal::__anonc196e69c0102(policy_impl::decimal_to_binary_rounding::nearest_to_even interval_type_provider)
```

AST файла с фрагментами · строки 2424–2538

```
2424 Захват лямбды — [exponent_bits, dragonbox_signed_significand_bits]
2425 Операция — using format = typename FloatTraits::format;
2426 Объявляет — constexpr auto tag = decltype(interval_type_provider)::tag;
2428 Объявляет — auto two_fc = dragonbox_signed_significand_bits.remove_sign_bit_and_shift();
2429 Объявляет — auto exponent = int(exponent_bits);
2431 Вызывает BOOST_IF_CONSTEXPR (tag == decimal_to_binary_rounding::tag_t::to_nearest)
2433 Если (exponent != 0)
2434   Обновляет exponent операцией += с format::exponent_bias - format::significand_bits
2462   Операция — static_assert(std::is_same<format, ieee754_binary32>::value || std::is_same<format, ieee754_binary64>::value, "Format must be IEEE754 binary 32 or 64");
2465   Если (two_fc == 0)
2466     Возвращает decltype(interval_type_provider)::template invoke_shorter_interval_case<return_type>( dragonbox_signed_significand_bits, [exponent]() { return detail::impl<Float, FloatTraits>:: template compute_nearest_shorter< return_type, typename decltype(interval_type_provider):: shorter_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder:: binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>( exponent); })
2481   Обновляет two_fc операцией |= с (decltype(two_fc)(1) << (format::significand_bits + 1)
2484 Иначе
2485   Записывает в exponent значение format::min_exponent - format::significand_bits
2488 Возвращает decltype(interval_type_provider)::template invoke_normal_interval_case<return_type>( dragonbox_signed_significand_bits, [two_fc, exponent](bool additional_args) { return detail::impl<Float, FloatTraits>:: template compute_nearest_normal< return_type, typename decltype(interval_type_provider)::normal_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder::binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>(two_fc, exponent, additional_args); })
2499 Объявляет — else BOOST_IF_CONSTEXPR (tag == decimal_to_binary_rounding::tag_t::left_closed_directed) // NOLINT: if constexpr not always false
2502 Если (exponent != 0)
2503   Обновляет exponent операцией += с format::exponent_bias - format::significand_bits
2504   Обновляет two_fc операцией |= с (decltype(two_fc)(1) << (format::significand_bits + 1)
2507 Иначе
2508   Записывает в exponent значение format::min_exponent - format::significand_bits
2511 Возвращает detail::impl<Float>::template compute_left_closed_directed< return_type, typename policy_holder::trailing_zero_policy, typename policy_holder::cache_policy>(two_fc, exponent)
2515 Операция — else { // Assertion does not work unless if constexpr is defined // static_assert(tag == decimal_to_binary_rounding::tag_t::right_closed_directed, "Tag should be right_closed_direction"); bool shorter_interval = false
2523 Если (exponent != 0)
2524   Если (two_fc == 0 && exponent != 1)
2525     Записывает в shorter_interval значение true
2527   Обновляет exponent операцией += с format::exponent_bias - format::significand_bits
2528   Обновляет two_fc операцией |= с (decltype(two_fc)(1) << (format::significand_bits + 1)
2531 Иначе
2532   Записывает в exponent значение format::min_exponent - format::significand_bits
2535 Возвращает detail::impl<Float>::template compute_right_closed_directed< return_type, typename policy_holder::trailing_zero_policy, typename policy_holder::cache_policy>(two_fc, exponent, shorter_interval)
```

<a id="sym-1625034"></a>

## boost::charconv::detail::to_decimal::__anonc196e69c0102::__anonc196e69c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2467 · function

```
boost::charconv::detail::to_decimal::__anonc196e69c0102::__anonc196e69c0202()
```

Лямбда AST · строки 2467–2478

```
2467 Захват лямбды — [exponent]
2468 Возвращает detail::impl<Float, FloatTraits>:: template compute_nearest_shorter< return_type, typename decltype(interval_type_provider):: shorter_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder:: binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>( exponent)
```

<a id="sym-1625035"></a>

## boost::charconv::detail::to_decimal::__anonc196e69c0102::__anonc196e69c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2489 · function

```
boost::charconv::detail::to_decimal::__anonc196e69c0102::__anonc196e69c0302(bool additional_args)
```

Лямбда AST · строки 2489–2497

```
2489 Захват лямбды — [two_fc, exponent]
2490 Возвращает detail::impl<Float, FloatTraits>:: template compute_nearest_normal< return_type, typename decltype(interval_type_provider)::normal_interval_type, typename policy_holder::trailing_zero_policy, typename policy_holder::binary_to_decimal_rounding_policy, typename policy_holder::cache_policy>(two_fc, exponent, additional_args)
```

<a id="sym-1625036"></a>

## boost::charconv::detail::to_decimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2550 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_SAFEBUFFERS auto boost::charconv::detail::to_decimal(Float x,Policies...policies)
```

Границы Ctags · строки 2550–2560

```
2555 Объявляет — const auto br = dragonbox_float_bits<Float, FloatTraits>(x);
2556 Объявляет — const auto exponent_bits = br.extract_exponent_bits();
2557 Объявляет — const auto s = br.remove_exponent_bits(exponent_bits);
2559 Возвращает to_decimal<Float, FloatTraits>(s, exponent_bits, policies...)
```

<a id="sym-1625037"></a>

## boost::charconv::detail::to_chars_detail::dragon_box_print_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2564 · prototype

```
to_chars_result boost::charconv::detail::to_chars_detail::dragon_box_print_chars(typename FloatTraits::carrier_uint significand,int exponent,char * first,char * last,chars_format fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625038"></a>

## boost::charconv::detail::to_chars_detail::to_chars_n_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2568 · function

```
to_chars_result boost::charconv::detail::to_chars_detail::to_chars_n_impl(dragonbox_float_bits<Float,FloatTraits> br,char * first,char * last,chars_format fmt)
```

AST с фрагментами · строки 2568–2709

```
2570 Объявляет — const auto exponent_bits = br.extract_exponent_bits();
2571 Объявляет — const auto s = br.remove_exponent_bits(exponent_bits);
2573 Объявляет — auto buffer = first;
2574 Объявляет — const auto buffer_size = last - first;
2576 Если (br.is_finite(exponent_bits))
2578   Если (s.is_negative())
2580     Записывает в *buffer значение '-'
2581     Операция — ++buffer
2583   Если (br.is_nonzero())
2585     Объявляет — auto result = to_decimal<Float, FloatTraits>( s, exponent_bits, policy::sign::ignore, policy::trailing_zero::ignore, typename PolicyHolder::decimal_to_binary_rounding_policy{}, typename PolicyHolder::binary_to_decimal_rounding_policy{}, typename PolicyHolder::cache_policy{});
2590     Возвращает to_chars_detail::dragon_box_print_chars<Float, FloatTraits>(result.significand, result.exponent, buffer, last, fmt)
2592   Иначе
2594     Если (fmt != chars_format::scientific)
2596       Вызывает std::memcpy(buffer, "0", 1)
2597       Возвращает {buffer + 1, std::errc()}
2600     Если (buffer_size >= 5)
2602       Вызывает std::memcpy(buffer, "0e+00", 5)
2603       Возвращает {buffer + 5, std::errc()}
2605     Иначе
2607       Возвращает {last, std::errc::value_too_large}
2611 Иначе
2613   Объявляет — bool is_negative = false;
2614   Если (s.is_negative())
2616     Записывает в *buffer значение '-'
2617     Операция — ++buffer
2618     Записывает в is_negative значение true
2621   Если (s.has_all_zero_significand_bits())
2623     Если (buffer_size >= 3 + static_cast<std::ptrdiff_t>(is_negative))
2625       Вызывает std::memcpy(buffer, "inf", 3)
2626       Возвращает {buffer + 3, std::errc()}
2628     Иначе
2630       Возвращает {last, std::errc::value_too_large}
2633   Иначе
2644     Объявляет — int nan_type;
2645     Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<typename FloatTraits::format, ieee754_binary32>::value)
2656     Операция — else { if (br.extract_significand_bits() == UINT64_C(2251799813685248)) { nan_type = 1; } else { nan_type = 0; } }
2668     Если (nan_type == 1)
2670       Если (!s.is_negative())
2672         Если (buffer_size >= 3 + static_cast<std::ptrdiff_t>(is_negative))
2674           Вызывает std::memcpy(buffer, "nan", 3)
2675           Возвращает {buffer + 3, std::errc()}
2677         Иначе
2679           Возвращает {last, std::errc::value_too_large}
2682       Иначе
2684         Если (buffer_size >= 8 + static_cast<std::ptrdiff_t>(is_negative))
2686           Вызывает std::memcpy(buffer, "nan(ind)", 8)
2687           Возвращает {buffer + 8, std::errc()}
2689         Иначе
2691           Возвращает {last, std::errc::value_too_large}
2695     Иначе
2697       Если (buffer_size >= 9 + static_cast<std::ptrdiff_t>(is_negative))
2699         Вызывает std::memcpy(buffer, "nan(snan)", 9)
2700         Возвращает {buffer + 9, std::errc()}
2702       Иначе
2704         Возвращает {last, std::errc::value_too_large}
```

<a id="sym-1625039"></a>

## boost::charconv::detail::to_chars_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2714 · function

```
to_chars_result boost::charconv::detail::to_chars_n(Float x,char * first,char * last,chars_format fmt,BOOST_ATTRIBUTE_UNUSED Policies...policies)
```

AST · строки 2714–2737

```
2716 Объявляет — using namespace policy_impl;
2718 Ветка препроцессора — #ifdef BOOST_CHARCONV_NO_CXX14_RETURN_TYPE_DEDUCTION
2720   Операция — using policy_holder = policy_holder<decimal_to_binary_rounding::nearest_to_even, binary_to_decimal_rounding::to_even, cache::full, sign::return_sign, trailing_zero::remove>;
2722   Ветка препроцессора — #else
2724     Операция — using policy_holder = decltype(make_policy_holder( base_default_pair_list<base_default_pair<sign::base, sign::return_sign>, base_default_pair<trailing_zero::base, trailing_zero::remove>, base_default_pair<decimal_to_binary_rounding::base, decimal_to_binary_rounding::nearest_to_even>, base_default_pair<binary_to_decimal_rounding::base, binary_to_decimal_rounding::to_even>, base_default_pair<cache::base, cache::full>>{}, policies...));
2736 Возвращает to_chars_detail::to_chars_n_impl<policy_holder>(dragonbox_float_bits<Float, FloatTraits>(x), first, last, fmt)
```

<a id="sym-1625040"></a>

## boost::charconv::detail::dragonbox_to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 2741 · function

```
to_chars_result boost::charconv::detail::dragonbox_to_chars(Float x,char * first,char * last,chars_format fmt,Policies...policies)
```

AST · строки 2741–2744

```
2743 Возвращает to_chars_n<Float, FloatTraits>(x, first, last, fmt, policies...)
```

<a id="sym-1625041"></a>

## boost::charconv::detail::default_float_traits::carrier_to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 95 · function

```
T boost::charconv::detail::default_float_traits::carrier_to_float(carrier_uint u)
```

AST · строки 95–100

```
97 Объявляет — T x;
98 Вызывает std::memcpy(&x, &u, sizeof(carrier_uint))
99 Возвращает x
```

<a id="sym-1625042"></a>

## boost::charconv::detail::default_float_traits::float_to_carrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 103 · function

```
carrier_uint boost::charconv::detail::default_float_traits::float_to_carrier(T x)
```

AST · строки 103–108

```
105 Объявляет — carrier_uint u;
106 Вызывает std::memcpy(&u, &x, sizeof(carrier_uint))
107 Возвращает u
```

<a id="sym-1625043"></a>

## boost::charconv::detail::default_float_traits::extract_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 113 · function

```
unsigned boost::charconv::detail::default_float_traits::extract_exponent_bits(carrier_uint u)
```

AST · строки 113–116

```
115 Возвращает static_cast<unsigned>(u >> format::exponent_bits) & static_cast<unsigned>((1U << format::exponent_bits) - 1)
```

<a id="sym-1625044"></a>

## boost::charconv::detail::default_float_traits::extract_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 121 · function

```
carrier_uint boost::charconv::detail::default_float_traits::extract_significand_bits(carrier_uint u)
```

AST · строки 121–124

```
123 Возвращает static_cast<carrier_uint>(u & static_cast<carrier_uint>((static_cast<carrier_uint>(1) << format::significand_bits) - 1))
```

<a id="sym-1625045"></a>

## boost::charconv::detail::default_float_traits::remove_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 127 · function

```
carrier_uint boost::charconv::detail::default_float_traits::remove_exponent_bits(carrier_uint u,unsigned exponent_bits)
```

AST · строки 127–130

```
129 Возвращает u ^ (static_cast<carrier_uint>(exponent_bits) << format::significand_bits)
```

<a id="sym-1625046"></a>

## boost::charconv::detail::default_float_traits::remove_sign_bit_and_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 133 · function

```
carrier_uint boost::charconv::detail::default_float_traits::remove_sign_bit_and_shift(carrier_uint u)
```

AST · строки 133–136

```
135 Возвращает static_cast<carrier_uint>(static_cast<carrier_uint>(u) << 1)
```

<a id="sym-1625047"></a>

## boost::charconv::detail::default_float_traits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 142 · function

```
int boost::charconv::detail::default_float_traits::binary_exponent(unsigned exponent_bits)
```

AST · строки 142–145

```
144 Возвращает exponent_bits == 0 ? format::min_exponent : static_cast<int>(exponent_bits) + format::exponent_bias
```

<a id="sym-1625048"></a>

## boost::charconv::detail::default_float_traits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 149 · function

```
carrier_uint boost::charconv::detail::default_float_traits::binary_significand(carrier_uint significand_bits,unsigned exponent_bits)
```

AST · строки 149–152

```
151 Возвращает exponent_bits == 0 ? significand_bits : (significand_bits | (static_cast<carrier_uint>(1) << format::significand_bits))
```

<a id="sym-1625049"></a>

## boost::charconv::detail::default_float_traits::is_nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 157 · function

```
bool boost::charconv::detail::default_float_traits::is_nonzero(carrier_uint u)
```

AST · строки 157–157

```
157 Возвращает (u << 1) != 0
```

<a id="sym-1625050"></a>

## boost::charconv::detail::default_float_traits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 159 · function

```
bool boost::charconv::detail::default_float_traits::is_positive(carrier_uint u)
```

AST · строки 159–162

```
161 Возвращает u < static_cast<carrier_uint>(1) << (format::significand_bits + format::exponent_bits)
```

<a id="sym-1625051"></a>

## boost::charconv::detail::default_float_traits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 164 · function

```
bool boost::charconv::detail::default_float_traits::is_negative(carrier_uint u)
```

AST · строки 164–164

```
164 Возвращает !is_positive(u)
```

<a id="sym-1625052"></a>

## boost::charconv::detail::default_float_traits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 166 · function

```
bool boost::charconv::detail::default_float_traits::is_finite(unsigned exponent_bits)
```

AST · строки 166–170

```
169 Возвращает exponent_bits != (1u << format::exponent_bits) - 1
```

<a id="sym-1625053"></a>

## boost::charconv::detail::default_float_traits::has_all_zero_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 172 · function

```
bool boost::charconv::detail::default_float_traits::has_all_zero_significand_bits(carrier_uint u)
```

AST · строки 172–175

```
174 Возвращает (u << 1) == 0
```

<a id="sym-1625054"></a>

## boost::charconv::detail::default_float_traits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 177 · function

```
bool boost::charconv::detail::default_float_traits::has_even_significand_bits(carrier_uint u)
```

AST · строки 177–180

```
179 Возвращает u % 2 == 0
```

<a id="sym-1625055"></a>

## boost::charconv::detail::float_bits::float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 203 · prototype

```
boost::charconv::detail::float_bits::float_bits()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625056"></a>

## boost::charconv::detail::float_bits::float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 204 · function

```
boost::charconv::detail::float_bits::float_bits(carrier_uint bit_pattern)
```

AST · строки 204–204

```
204 Инициализирует — : u{bit_pattern}
204 Пустое тело функции.
```

<a id="sym-1625057"></a>

## boost::charconv::detail::float_bits::float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 205 · function

```
boost::charconv::detail::float_bits::float_bits(T float_value)
```

AST · строки 205–205

```
205 Инициализирует — : u{traits_type::float_to_carrier(float_value)}
205 Пустое тело функции.
```

<a id="sym-1625058"></a>

## boost::charconv::detail::float_bits::to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 207 · function

```
T boost::charconv::detail::float_bits::to_float() const
```

Возвращает результат traits_type::carrier_to_float с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает traits_type::carrier_to_float(u)
```

<a id="sym-1625059"></a>

## boost::charconv::detail::float_bits::extract_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 212 · function

```
unsigned boost::charconv::detail::float_bits::extract_exponent_bits() const
```

Возвращает результат traits_type::extract_exponent_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает traits_type::extract_exponent_bits(u)
```

<a id="sym-1625060"></a>

## boost::charconv::detail::float_bits::extract_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 220 · function

```
carrier_uint boost::charconv::detail::float_bits::extract_significand_bits() const
```

Возвращает результат traits_type::extract_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает traits_type::extract_significand_bits(u)
```

<a id="sym-1625061"></a>

## boost::charconv::detail::float_bits::remove_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 226 · function

```
signed_significand_bits<type,traits_type> boost::charconv::detail::float_bits::remove_exponent_bits(unsigned exponent_bits) const
```

AST · строки 226–229

```
228 Возвращает signed_significand_bits<type, traits_type>(traits_type::remove_exponent_bits(u, exponent_bits))
```

<a id="sym-1625062"></a>

## boost::charconv::detail::float_bits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 232 · function

```
int boost::charconv::detail::float_bits::binary_exponent(unsigned exponent_bits)
```

Возвращает результат traits_type::binary_exponent с аргументами exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает traits_type::binary_exponent(exponent_bits)
```

<a id="sym-1625063"></a>

## boost::charconv::detail::float_bits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 237 · function

```
int boost::charconv::detail::float_bits::binary_exponent() const
```

AST · строки 237–240

```
239 Возвращает binary_exponent(extract_exponent_bits())
```

<a id="sym-1625064"></a>

## boost::charconv::detail::float_bits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 244 · function

```
carrier_uint boost::charconv::detail::float_bits::binary_significand(carrier_uint significand_bits,unsigned exponent_bits)
```

Возвращает результат traits_type::binary_significand с аргументами significand_bits, exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает traits_type::binary_significand(significand_bits, exponent_bits)
```

<a id="sym-1625065"></a>

## boost::charconv::detail::float_bits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 249 · function

```
carrier_uint boost::charconv::detail::float_bits::binary_significand() const
```

AST · строки 249–252

```
251 Возвращает binary_significand(extract_significand_bits(), extract_exponent_bits())
```

<a id="sym-1625066"></a>

## boost::charconv::detail::float_bits::is_nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 254 · function

```
bool boost::charconv::detail::float_bits::is_nonzero() const
```

Возвращает результат traits_type::is_nonzero с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает traits_type::is_nonzero(u)
```

<a id="sym-1625067"></a>

## boost::charconv::detail::float_bits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 256 · function

```
bool boost::charconv::detail::float_bits::is_positive() const
```

Возвращает результат traits_type::is_positive с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает traits_type::is_positive(u)
```

<a id="sym-1625068"></a>

## boost::charconv::detail::float_bits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 258 · function

```
bool boost::charconv::detail::float_bits::is_negative() const
```

Возвращает результат traits_type::is_negative с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает traits_type::is_negative(u)
```

<a id="sym-1625069"></a>

## boost::charconv::detail::float_bits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 260 · function

```
bool boost::charconv::detail::float_bits::is_finite(unsigned exponent_bits) const
```

Возвращает результат traits_type::is_finite с аргументами exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает traits_type::is_finite(exponent_bits)
```

<a id="sym-1625070"></a>

## boost::charconv::detail::float_bits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 262 · function

```
bool boost::charconv::detail::float_bits::is_finite() const
```

AST · строки 262–262

```
262 Возвращает traits_type::is_finite(extract_exponent_bits())
```

<a id="sym-1625071"></a>

## boost::charconv::detail::float_bits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 264 · function

```
bool boost::charconv::detail::float_bits::has_even_significand_bits() const
```

Возвращает результат traits_type::has_even_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает traits_type::has_even_significand_bits(u)
```

<a id="sym-1625072"></a>

## boost::charconv::detail::signed_significand_bits::signed_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 276 · prototype

```
boost::charconv::detail::signed_significand_bits::signed_significand_bits()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625073"></a>

## boost::charconv::detail::signed_significand_bits::signed_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 277 · function

```
boost::charconv::detail::signed_significand_bits::signed_significand_bits(carrier_uint bit_pattern)
```

AST · строки 277–278

```
278 Инициализирует — : u{bit_pattern}
278 Пустое тело функции.
```

<a id="sym-1625074"></a>

## boost::charconv::detail::signed_significand_bits::remove_sign_bit_and_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 281 · function

```
carrier_uint boost::charconv::detail::signed_significand_bits::remove_sign_bit_and_shift() const
```

Возвращает результат traits_type::remove_sign_bit_and_shift с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает traits_type::remove_sign_bit_and_shift(u)
```

<a id="sym-1625075"></a>

## boost::charconv::detail::signed_significand_bits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 286 · function

```
bool boost::charconv::detail::signed_significand_bits::is_positive() const
```

Возвращает результат traits_type::is_positive с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает traits_type::is_positive(u)
```

<a id="sym-1625076"></a>

## boost::charconv::detail::signed_significand_bits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 288 · function

```
bool boost::charconv::detail::signed_significand_bits::is_negative() const
```

Возвращает результат traits_type::is_negative с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает traits_type::is_negative(u)
```

<a id="sym-1625077"></a>

## boost::charconv::detail::signed_significand_bits::has_all_zero_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 290 · function

```
bool boost::charconv::detail::signed_significand_bits::has_all_zero_significand_bits() const
```

Возвращает результат traits_type::has_all_zero_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает traits_type::has_all_zero_significand_bits(u)
```

<a id="sym-1625078"></a>

## boost::charconv::detail::signed_significand_bits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 295 · function

```
bool boost::charconv::detail::signed_significand_bits::has_even_significand_bits() const
```

Возвращает результат traits_type::has_even_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает traits_type::has_even_significand_bits(u)
```

<a id="sym-1625079"></a>

## boost::charconv::detail::compute_power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 306 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR Int boost::charconv::detail::compute_power(Int a,Int2 exp)
```

AST · строки 306–322

```
308 Вызывает BOOST_CHARCONV_ASSERT(exp >= 0)
310 Объявляет — Int res = 1;
311 Цикл с условием — while (exp > 0)
313   Если (exp % 2 != 0)
315     Обновляет res операцией *= с a
318   Обновляет a операцией *= с a
319   Обновляет exp операцией >>= с 1
321 Возвращает res
```

<a id="sym-1625080"></a>

## boost::charconv::detail::count_factors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 337 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::count_factors(UInt n)
```

AST · строки 337–347

```
339 Объявляет — int c = 0;
341 Цикл с условием — while (n % a == 0)
343   Обновляет n операцией /= с a
344   Операция — ++c
346 Возвращает c
```

<a id="sym-1625081"></a>

## boost::charconv::detail::log::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 364 · function

```
int boost::charconv::detail::log::compute(int e)
```

AST · строки 364–367

```
366 Возвращает static_cast<int>((std::int32_t(e) * std::int32_t(m) - std::int32_t(f)) >> std::size_t(k))
```

<a id="sym-1625082"></a>

## boost::charconv::detail::log::floor_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 372 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::log::floor_log2(UInt n)
```

AST · строки 372–382

```
374 Объявляет — int count = -1;
375 Цикл с условием — while (n != 0)
377   Операция — ++count
378   Обновляет n операцией >>= с 1
381 Возвращает count
```

<a id="sym-1625083"></a>

## boost::charconv::detail::log::floor_log10_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 388 · function

```
int boost::charconv::detail::log::floor_log10_pow2(int e)
```

AST · строки 388–394

```
390 Объявляет — using namespace log;
391 Возвращает compute<multiply(315653), subtract(0), shift(20), min_exponent(floor_log10_pow2_min_exponent), max_exponent(floor_log10_pow2_max_exponent)>(e)
```

<a id="sym-1625084"></a>

## boost::charconv::detail::log::floor_log2_pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 400 · function

```
int boost::charconv::detail::log::floor_log2_pow10(int e)
```

AST · строки 400–406

```
402 Объявляет — using namespace log;
403 Возвращает compute<multiply(1741647), subtract(0), shift(19), min_exponent(floor_log2_pow10_min_exponent), max_exponent(floor_log2_pow10_max_exponent)>(e)
```

<a id="sym-1625085"></a>

## boost::charconv::detail::log::floor_log10_pow2_minus_log10_4_over_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 412 · function

```
int boost::charconv::detail::log::floor_log10_pow2_minus_log10_4_over_3(int e)
```

AST · строки 412–418

```
414 Объявляет — using namespace log;
415 Возвращает compute<multiply(631305), subtract(261663), shift(21), min_exponent(floor_log10_pow2_minus_log10_4_over_3_min_exponent), max_exponent(floor_log10_pow2_minus_log10_4_over_3_max_exponent)>(e)
```

<a id="sym-1625086"></a>

## boost::charconv::detail::log::floor_log5_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 424 · function

```
int boost::charconv::detail::log::floor_log5_pow2(int e)
```

AST · строки 424–430

```
426 Объявляет — using namespace log;
427 Возвращает compute<multiply(225799), subtract(0), shift(19), min_exponent(floor_log5_pow2_min_exponent), max_exponent(floor_log5_pow2_max_exponent)>(e)
```

<a id="sym-1625087"></a>

## boost::charconv::detail::log::floor_log5_pow2_minus_log5_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox_common.hpp, строка 436 · function

```
int boost::charconv::detail::log::floor_log5_pow2_minus_log5_3(int e)
```

AST · строки 436–442

```
438 Объявляет — using namespace log;
439 Возвращает compute<multiply(451597), subtract(715764), shift(20), min_exponent(floor_log5_pow2_minus_log5_3_min_exponent), max_exponent(floor_log5_pow2_minus_log5_3_max_exponent)>(e)
```

<a id="sym-1625088"></a>

## boost::charconv::detail::fixed_point_calculator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 64 · function

```
BOOST_FORCEINLINE MultiplierType boost::charconv::detail::fixed_point_calculator::generate(MultiplierType multiplier,std::uint64_t * blocks_ptr,std::size_t number_of_blocks)
```

AST с фрагментами · строки 64–113

```
68 Вызывает BOOST_CHARCONV_ASSERT(0 < number_of_blocks && number_of_blocks <= max_blocks)
70 Вызывает BOOST_IF_CONSTEXPR (max_blocks == 3)
72 Объявляет — uint128 mul_result;
73 Объявляет — std::uint64_t carry = 0;
75 Выбор ветви — switch (number_of_blocks)
77   Ветка 3
78     Записывает в mul_result значение umul128(blocks_ptr[2], multiplier)
79     Записывает в blocks_ptr[2] значение mul_result.low
80     Записывает в carry значение mul_result.high
81     Операция — BOOST_FALLTHROUGH
83   Ветка 2
84     Записывает в mul_result значение umul128(blocks_ptr[1], multiplier)
85     Обновляет mul_result операцией += с carry
86     Записывает в blocks_ptr[1] значение mul_result.low
87     Записывает в carry значение mul_result.high
88     Операция — BOOST_FALLTHROUGH
90   Ветка 1
91     Записывает в mul_result значение umul128(blocks_ptr[0], multiplier)
92     Обновляет mul_result операцией += с carry
93     Записывает в blocks_ptr[0] значение mul_result.low
94     Возвращает mul_result.high
96   Ветка default
97     Вызывает BOOST_UNREACHABLE_RETURN(carry)
101 Объявляет — auto mul_result = umul128(blocks_ptr[number_of_blocks - 1], multiplier);
102 Записывает в blocks_ptr[number_of_blocks - 1] значение mul_result.low
103 Объявляет — auto carry = mul_result.high;
104 Цикл — for (std::size_t i = 1; i < number_of_blocks; ++i)
106   Записывает в mul_result значение umul128(blocks_ptr[number_of_blocks - i - 1], multiplier)
107   Обновляет mul_result операцией += с carry
108   Записывает в blocks_ptr[number_of_blocks - i - 1] значение mul_result.low
109   Записывает в carry значение mul_result.high
112 Возвращает MultiplierType(carry)
```

<a id="sym-1625089"></a>

## boost::charconv::detail::fixed_point_calculator::discard_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 118 · function

```
BOOST_FORCEINLINE void boost::charconv::detail::fixed_point_calculator::discard_upper(MultiplierType multiplier,std::uint64_t * blocks_ptr,std::size_t number_of_blocks)
```

AST с фрагментами · строки 118–161

```
122 Вызывает BOOST_CHARCONV_ASSERT(0 < number_of_blocks && number_of_blocks <= max_blocks)
124 Обновляет blocks_ptr[0] операцией *= с multiplier
125 Если (number_of_blocks > 1)
127   Вызывает BOOST_IF_CONSTEXPR (max_blocks == 3)
129   Объявляет — uint128 mul_result;
130   Объявляет — std::uint64_t carry = 0;
132   Если (number_of_blocks > 2)
134     Записывает в mul_result значение umul128(multiplier, blocks_ptr[2])
135     Записывает в blocks_ptr[2] значение mul_result.low
136     Записывает в carry значение mul_result.high
139   Записывает в mul_result значение umul128(multiplier, blocks_ptr[1])
140   Обновляет mul_result операцией += с carry
141   Записывает в blocks_ptr[1] значение mul_result.low
142   Обновляет blocks_ptr[0] операцией += с mul_result.high
144   Операция — else { auto mul_result = umul128(multiplier, blocks_ptr[number_of_blocks - 1]); blocks_ptr[number_of_blocks - 1] = mul_result.low
148   Объявляет — auto carry = mul_result.high;
150   Цикл — for (std::size_t i = 2; i < number_of_blocks; ++i)
152     Записывает в mul_result значение umul128(multiplier, blocks_ptr[number_of_blocks - i])
153     Обновляет mul_result операцией += с carry
154     Записывает в blocks_ptr[number_of_blocks - i] значение mul_result.low
155     Записывает в carry значение mul_result.high
158   Обновляет blocks_ptr[0] операцией += с carry
```

<a id="sym-1625090"></a>

## boost::charconv::detail::fixed_point_calculator::generate_and_discard_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 167 · function

```
BOOST_FORCEINLINE MultiplierType boost::charconv::detail::fixed_point_calculator::generate_and_discard_lower(MultiplierType multiplier,std::uint64_t * blocks_ptr,std::size_t number_of_blocks)
```

AST с фрагментами · строки 167–210

```
170 Вызывает BOOST_CHARCONV_ASSERT(0 < number_of_blocks && number_of_blocks <= max_blocks)
172 Вызывает BOOST_IF_CONSTEXPR (max_blocks == 3)
174 Объявляет — uint128 mul_result;
175 Объявляет — std::uint64_t carry = 0;
177 Выбор ветви — switch (number_of_blocks)
179   Ветка 3
180     Записывает в mul_result значение umul128(blocks_ptr[2], static_cast<std::uint64_t>(multiplier))
181     Записывает в carry значение mul_result.high
182     Операция — BOOST_FALLTHROUGH
184   Ветка 2
185     Записывает в mul_result значение umul128(blocks_ptr[1], static_cast<std::uint64_t>(multiplier))
186     Обновляет mul_result операцией += с carry
187     Записывает в carry значение mul_result.high
188     Операция — BOOST_FALLTHROUGH
190   Ветка 1
191     Записывает в mul_result значение umul128(blocks_ptr[0], static_cast<std::uint64_t>(multiplier))
192     Обновляет mul_result операцией += с carry
193     Возвращает static_cast<MultiplierType>(mul_result.high)
195   Ветка default
196     Вызывает BOOST_UNREACHABLE_RETURN(carry)
200 Объявляет — auto mul_result = umul128(blocks_ptr[number_of_blocks - 1], static_cast<std::uint64_t>(multiplier));
201 Объявляет — auto carry = mul_result.high;
202 Цикл — for (std::size_t i = 1; i < number_of_blocks; ++i)
204   Записывает в mul_result значение umul128(blocks_ptr[number_of_blocks - i - 1], static_cast<std::uint64_t>(multiplier))
205   Обновляет mul_result операцией += с carry
206   Записывает в carry значение mul_result.high
209 Возвращает static_cast<MultiplierType>(carry)
```

<a id="sym-1625091"></a>

## boost::charconv::detail::cache_block_count_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 279 · function

```
std::uint8_t boost::charconv::detail::cache_block_count_helper(CacheBlockType *,int,int,std::uint32_t)
```

AST · строки 279–282

```
281 Возвращает static_cast<std::uint8_t>(ExtendedCache::max_cache_blocks)
```

<a id="sym-1625092"></a>

## boost::charconv::detail::cache_block_count_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 287 · function

```
std::uint8_t boost::charconv::detail::cache_block_count_helper(CacheBlockType *,int e,int,std::uint32_t multiplier_index)
```

AST с фрагментами · строки 287–322

```
289 Объявляет — const auto mul_info = ExtendedCache::multiplier_index_info_table[multiplier_index];
291 Объявляет — const auto cache_block_count_index = mul_info.cache_block_count_index_offset + static_cast<std::uint32_t>(e - ExtendedCache::e_min) / ExtendedCache::collapse_factor - ExtendedCache::cache_block_count_offset_base;
296 Вызывает BOOST_IF_CONSTEXPR (ExtendedCache::max_cache_blocks < 3)
299 Возвращает static_cast<std::uint8_t>( (ExtendedCache::cache_block_counts[cache_block_count_index / 8] >> (cache_block_count_index % 8)) & 0x1) + 1
306 Объявляет — else BOOST_IF_CONSTEXPR (ExtendedCache::max_cache_blocks < 4)
309 Возвращает static_cast<std::uint8_t>( (ExtendedCache::cache_block_counts[cache_block_count_index / 4] >> (2 * (cache_block_count_index % 4))) & 0x3)
314 Операция — else { // 4-bit packing. return std::uint8_t( (ExtendedCache::cache_block_counts[cache_block_count_index / 2] >> (4 * (cache_block_count_index % 2))) & 0xf); }
```

<a id="sym-1625093"></a>

## boost::charconv::detail::load_extended_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 326 · function

```
BOOST_FORCEINLINE std::uint8_t boost::charconv::detail::load_extended_cache(CacheBlockType * blocks_ptr,int e,int k,std::uint32_t multiplier_index)
```

Границы Ctags с фрагментами · строки 326–505

```
329 Вложенное определение — BOOST_IF_CONSTEXPR (zero_out)
334 Объявляет — const auto mul_info = ExtendedCache::multiplier_index_info_table[multiplier_index];
336 Объявляет — std::uint32_t number_of_leading_zero_blocks;
337 Объявляет — std::uint32_t first_cache_block_index;
338 Объявляет — std::uint32_t bit_offset;
339 Объявляет — std::uint32_t excessive_bits_to_left;
340 Объявляет — std::uint32_t excessive_bits_to_right;
341 Объявляет — std::uint8_t cache_block_count = cache_block_count_helper<ExtendedCache, zero_out, CacheBlockType>(blocks_ptr, e, k, multiplier_index);
344 Объявляет — auto start_bit_index = static_cast<int>(mul_info.cache_bit_index_offset) + e - ExtendedCache::cache_bit_index_offset_base;
345 Объявляет — auto end_bit_index = start_bit_index + cache_block_count * static_cast<int>(ExtendedCache::cache_bits_unit);
348 Объявляет — const auto src_start_bit_index = static_cast<int>(mul_info.first_cache_bit_index);
349 Объявляет — const auto src_end_bit_index = static_cast<int>(ExtendedCache::multiplier_index_info_table[multiplier_index + 1].first_cache_bit_index);
352 Если (start_bit_index < src_start_bit_index)
354   Записывает в number_of_leading_zero_blocks значение static_cast<std::uint32_t>(src_start_bit_index - start_bit_index) / static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit)
357   Записывает в excessive_bits_to_left значение static_cast<std::uint32_t>(src_start_bit_index - start_bit_index) % static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit)
360   Вызывает BOOST_IF_CONSTEXPR (!zero_out)
362   Вызывает std::memset(blocks_ptr, 0, number_of_leading_zero_blocks * sizeof(CacheBlockType))
365   Обновляет start_bit_index операцией += с static_cast<int>(number_of_leading_zero_blocks * ExtendedCache::cache_bits_unit)
367   Объявляет — const auto src_start_block_index = static_cast<int>(static_cast<std::uint32_t>(src_start_bit_index) / static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit));
371   Объявляет — const auto src_start_block_bit_index = src_start_block_index * static_cast<int>(ExtendedCache::cache_bits_unit);
374   Записывает в first_cache_block_index значение static_cast<std::uint32_t>(src_start_block_index)
376   Если (start_bit_index < src_start_block_bit_index)
378     Объявляет — auto shift_amount = src_start_block_bit_index - start_bit_index;
379     Вызывает BOOST_CHARCONV_ASSERT(shift_amount >= 0 && shift_amount < static_cast<int>(ExtendedCache::cache_bits_unit))
381     Записывает в blocks_ptr[number_of_leading_zero_blocks] значение ((ExtendedCache::cache[src_start_block_index] >> shift_amount) & (CacheBlockType(CacheBlockType(0) - CacheBlockType(1)) >> excessive_bits_to_left))
386     Операция — ++number_of_leading_zero_blocks
387     Записывает в bit_offset значение static_cast<std::uint32_t>(static_cast<int>(ExtendedCache::cache_bits_unit) - shift_amount)
388     Записывает в excessive_bits_to_left значение 0
390   Иначе
392     Записывает в bit_offset значение static_cast<std::uint32_t>(start_bit_index - src_start_block_bit_index)
395 Иначе
397   Записывает в number_of_leading_zero_blocks значение 0
398   Записывает в first_cache_block_index значение static_cast<std::uint32_t>(start_bit_index) / static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit)
400   Записывает в bit_offset значение static_cast<std::uint32_t>(start_bit_index) % static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit)
402   Записывает в excessive_bits_to_left значение 0
406 Если (end_bit_index > src_end_bit_index)
408   Объявляет — const std::uint8_t number_of_trailing_zero_blocks = static_cast<std::uint8_t>(end_bit_index - src_end_bit_index) / ExtendedCache::cache_bits_unit;
410   Записывает в excessive_bits_to_right значение static_cast<std::uint32_t>(end_bit_index - src_end_bit_index) % static_cast<std::uint32_t>(ExtendedCache::cache_bits_unit)
413   Обновляет cache_block_count операцией -= с number_of_trailing_zero_blocks
415 Иначе
417   Записывает в excessive_bits_to_right значение 0
421 Объявляет — const auto number_of_blocks_to_load = cache_block_count - number_of_leading_zero_blocks;
422 Объявляет — auto* const dst_ptr = blocks_ptr + number_of_leading_zero_blocks;
423 Если (bit_offset == 0)
425   Вызывает BOOST_IF_CONSTEXPR (ExtendedCache::max_cache_blocks == 3)
427   Выбор ветви — switch (number_of_blocks_to_load)
429     Ветка 3
430       Вызывает std::memcpy(dst_ptr, ExtendedCache::cache + first_cache_block_index, 3 * sizeof(CacheBlockType))
431       Выходит из ближайшего цикла или switch — break;
432     Ветка 2
433       Вызывает std::memcpy(dst_ptr, ExtendedCache::cache + first_cache_block_index, 2 * sizeof(CacheBlockType))
434       Выходит из ближайшего цикла или switch — break;
435     Ветка 1
436       Вызывает std::memcpy(dst_ptr, ExtendedCache::cache + first_cache_block_index, 1 * sizeof(CacheBlockType))
437       Выходит из ближайшего цикла или switch — break;
438     Ветка 0
439       Выходит из ближайшего цикла или switch — break;
440     Ветка default
441       Вызывает BOOST_UNREACHABLE_RETURN(dst_ptr)
444   Операция — else { std::memcpy(dst_ptr, ExtendedCache::cache + first_cache_block_index, number_of_blocks_to_load * sizeof(CacheBlockType))
```

<a id="sym-1625094"></a>

## boost::charconv::detail::cache_block_count_t::operator std::uint8_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 515 · function

```
boost::charconv::detail::cache_block_count_t::operator std::uint8_t() const
```

Границы Ctags · строки 515–515

```
515 Возвращает value
```

<a id="sym-1625095"></a>

## boost::charconv::detail::cache_block_count_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 516 · function

```
cache_block_count_t & boost::charconv::detail::cache_block_count_t::operator =(std::uint8_t new_value)
```

Границы Ctags · строки 516–520

```
518 Записывает в value значение new_value
519 Возвращает *this
```

<a id="sym-1625096"></a>

## boost::charconv::detail::cache_block_count_t::operator std::uint8_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 527 · function

```
boost::charconv::detail::cache_block_count_t::operator std::uint8_t() const
```

Границы Ctags · строки 527–527

```
527 Возвращает value
```

<a id="sym-1625097"></a>

## boost::charconv::detail::cache_block_count_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 528 · function

```
cache_block_count_t & boost::charconv::detail::cache_block_count_t::operator =(std::uint8_t)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 528–532

```
531 Возвращает *this
```

<a id="sym-1625098"></a>

## boost::charconv::detail::uconst::uconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 538 · function

```
boost::charconv::detail::uconst::uconst()
```

AST · строки 538–538

```
538 Пустое тело функции.
```

<a id="sym-1625099"></a>

## boost::charconv::detail::check_rounding_condition_inside_subsegment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 578 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_inside_subsegment(std::uint32_t current_digits,std::uint32_t fractional_part,int remaining_digits_in_the_current_subsegment,HasFurtherDigits has_further_digits,Args...)
```

AST · строки 578–589

```
583 Если (fractional_part >= additional_static_data_holder::fractional_part_rounding_thresholds32[remaining_digits_in_the_current_subsegment - 1])
585   Возвращает true
588 Возвращает ((fractional_part >> 31) & ((current_digits & 1) | has_further_digits)) != 0
```

<a id="sym-1625100"></a>

## boost::charconv::detail::check_rounding_condition_inside_subsegment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 593 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_inside_subsegment(std::uint32_t current_digits,std::uint32_t fractional_part,int remaining_digits_in_the_current_subsegment,HasFurtherDigits has_further_digits,Args...args)
```

AST · строки 593–604

```
598 Если (fractional_part >= additional_static_data_holder::fractional_part_rounding_thresholds32[remaining_digits_in_the_current_subsegment - 1])
600   Возвращает true
603 Возвращает fractional_part >= 0x80000000 && ((current_digits & 1) != 0 || has_further_digits(args...))
```

<a id="sym-1625101"></a>

## boost::charconv::detail::check_rounding_condition_with_next_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 608 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_with_next_bit(std::uint32_t current_digits,bool next_bit,HasFurtherDigits has_further_digits,Args...)
```

AST · строки 608–617

```
611 Если (!next_bit)
613   Возвращает false
616 Возвращает ((current_digits & 1) | has_further_digits) != 0
```

<a id="sym-1625102"></a>

## boost::charconv::detail::check_rounding_condition_with_next_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 621 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_with_next_bit(std::uint32_t current_digits,bool next_bit,HasFurtherDigits has_further_digits,Args...args)
```

AST · строки 621–630

```
624 Если (!next_bit)
626   Возвращает false
629 Возвращает (current_digits & 1) != 0 || has_further_digits(args...)
```

<a id="sym-1625103"></a>

## boost::charconv::detail::check_rounding_condition_subsegment_boundary_with_next_subsegment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 634 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_subsegment_boundary_with_next_subsegment(std::uint32_t current_digits,UintWithKnownDigits next_subsegment,HasFurtherDigits has_further_digits,Args...)
```

AST · строки 634–645

```
638 Если (next_subsegment.value > power_of_10[decltype(next_subsegment)::digits] / 2)
640   Возвращает true
643 Возвращает next_subsegment.value == power_of_10[decltype(next_subsegment)::digits] / 2 && ((current_digits & 1) | has_further_digits) != 0
```

<a id="sym-1625104"></a>

## boost::charconv::detail::check_rounding_condition_subsegment_boundary_with_next_subsegment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 649 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::check_rounding_condition_subsegment_boundary_with_next_subsegment(std::uint32_t current_digits,UintWithKnownDigits next_subsegment,HasFurtherDigits has_further_digits,Args...args)
```

AST · строки 649–660

```
653 Если (next_subsegment.value > power_of_10[decltype(next_subsegment)::digits] / 2)
655   Возвращает true
658 Возвращает next_subsegment.value == power_of_10[decltype(next_subsegment)::digits] / 2 && ((current_digits & 1) != 0 || has_further_digits(args...))
```

<a id="sym-1625105"></a>

## boost::charconv::detail::has_further_digits_impl::no_neg_k_can_be_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 677 · function

```
bool boost::charconv::detail::has_further_digits_impl::no_neg_k_can_be_integer(int k,int exp2_base)
```

AST · строки 677–680

```
679 Возвращает k < k_right_threshold || exp2_base + k < additional_neg_exp_of_2
```

<a id="sym-1625106"></a>

## boost::charconv::detail::has_further_digits_impl::only_one_neg_k_can_be_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 683 · function

```
bool boost::charconv::detail::has_further_digits_impl::only_one_neg_k_can_be_integer(int k,int exp2_base,SignificandType significand)
```

AST с фрагментами · строки 683–700

```
686 Если (k < k_left_threshold || exp2_base + k < additional_neg_exp_of_2)
688   Возвращает true
691 Если (k >= k_right_threshold)
693   Возвращает false
696 Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t mod_inv = compute_power(UINT64_C(0xcccccccccccccccd), static_cast<unsigned>(min_neg_exp_of_5));
697 Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t max_quot = UINT64_C(0xffffffffffffffff) / compute_power(UINT64_C(5), static_cast<unsigned>(min_neg_exp_of_5));
699 Возвращает (significand * mod_inv) > max_quot
```

<a id="sym-1625107"></a>

## boost::charconv::detail::has_further_digits_impl::only_two_neg_k_can_be_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 705 · function

```
bool boost::charconv::detail::has_further_digits_impl::only_two_neg_k_can_be_integer(int k,int exp2_base,SignificandType significand)
```

AST с фрагментами · строки 705–736

```
709 Если (k < k_left_threshold || exp2_base + k < additional_neg_exp_of_2)
710   Возвращает true
713 Если (k >= k_right_threshold)
714   Возвращает false
717 Если (k >= k_middle_threshold)
718   Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t mod_inv = compute_power(UINT64_C(0xcccccccccccccccd), static_cast<unsigned>(min_neg_exp_of_5));
720   Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t max_quot = UINT64_C(0xffffffffffffffff) / compute_power(UINT64_C(5), static_cast<unsigned>(min_neg_exp_of_5));
724   Возвращает (significand * mod_inv) > max_quot
726 Иначе
727   Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t mod_inv = compute_power( UINT64_C(0xcccccccccccccccd), static_cast<unsigned>(min_neg_exp_of_5 + segment_length));
729   Объявляет — BOOST_CXX14_CONSTEXPR std::uint64_t max_quot = UINT64_C(0xffffffffffffffff) / compute_power(UINT64_C(5), static_cast<unsigned>(min_neg_exp_of_5 + segment_length));
734   Возвращает (significand * mod_inv) > max_quot
```

<a id="sym-1625108"></a>

## boost::charconv::detail::print_1_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 743 · function

```
void boost::charconv::detail::print_1_digit(std::uint32_t n,char * buffer)
```

AST · строки 743–746

```
745 Записывает в *buffer значение char('0' + n)
```

<a id="sym-1625109"></a>

## boost::charconv::detail::print_2_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 748 · function

```
void boost::charconv::detail::print_2_digits(std::uint32_t n,char * buffer)
```

Передаёт управление std::memcpy с аргументами buffer, additional_static_data_holder::radix_100_table + n * 2, 2. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает std::memcpy(buffer, additional_static_data_holder::radix_100_table + n * 2, 2)
```

<a id="sym-1625110"></a>

## boost::charconv::detail::print_6_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 753 · function

```
void boost::charconv::detail::print_6_digits(std::uint32_t n,char * buffer)
```

AST · строки 753–764

```
756 Объявляет — auto prod = (n * UINT64_C(429497)) + 1;
757 Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
759 Цикл — for (int i = 0; i < 2; ++i)
761   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
762   Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer + 2 + i * 2)
```

<a id="sym-1625111"></a>

## boost::charconv::detail::print_7_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 766 · function

```
void boost::charconv::detail::print_7_digits(std::uint32_t n,char * buffer)
```

AST · строки 766–777

```
769 Объявляет — auto prod = ((n * UINT64_C(17592187)) >> 12) + 1;
770 Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
772 Цикл — for (int i = 0; i < 3; ++i)
774   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
775   Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer + 1 + i * 2)
```

<a id="sym-1625112"></a>

## boost::charconv::detail::print_8_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 779 · function

```
void boost::charconv::detail::print_8_digits(std::uint32_t n,char * buffer)
```

AST · строки 779–790

```
782 Объявляет — auto prod = ((n * UINT64_C(140737489)) >> 15) + 1;
783 Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
785 Цикл — for (int i = 0; i < 3; ++i)
787   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
788   Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer + 2 + i * 2)
```

<a id="sym-1625113"></a>

## boost::charconv::detail::print_9_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 792 · function

```
void boost::charconv::detail::print_9_digits(std::uint32_t n,char * buffer)
```

AST · строки 792–803

```
795 Объявляет — auto prod = ((n * UINT64_C(1441151881)) >> 25) + 1;
796 Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
798 Цикл — for (int i = 0; i < 4; ++i)
800   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
801   Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer + 1 + i * 2)
```

<a id="sym-1625114"></a>

## boost::charconv::detail::main_cache_full::get_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 808 · function

```
main_cache_holder::cache_entry_type boost::charconv::detail::main_cache_full::get_cache(int k)
```

AST · строки 808–811

```
810 Возвращает main_cache_holder::cache[std::size_t(k - main_cache_holder::min_k)]
```

<a id="sym-1625115"></a>

## boost::charconv::detail::main_cache_compressed::get_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 817 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR typename main_cache_holder::cache_entry_type boost::charconv::detail::main_cache_compressed::get_cache(int k)
```

AST с фрагментами · строки 817–870

```
819 Вызывает BOOST_CHARCONV_ASSERT(k >= main_cache_holder::min_k && k <= main_cache_holder::max_k)
821 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<FloatFormat, ieee754_binary64>::value)
865 Операция — else { // Just use the full cache for anything other than binary64 return main_cache_holder::cache[std::size_t(k - main_cache_holder::min_k)]; }
```

<a id="sym-1625116"></a>

## boost::charconv::detail::has_further_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1185 · function

```
bool boost::charconv::detail::has_further_digits(std::uint64_t significand,int exp2_base,int & k,boost::charconv::detail::uconst<v1> additional_neg_exp_of_2_c,boost::charconv::detail::uconst<v2> additional_neg_exp_of_10_c)
```

AST с фрагментами · строки 1185–1258

```
1187 Объявляет — constexpr auto additional_neg_exp_of_2_v = static_cast<int>(decltype(additional_neg_exp_of_2_c)::value + decltype(additional_neg_exp_of_10_c)::value);
1190 Объявляет — constexpr auto additional_neg_exp_of_5_v = static_cast<int>(decltype(additional_neg_exp_of_10_c)::value);
1192 Объявляет — constexpr auto min_neg_exp_of_5 = (-ExtendedCache::k_min + additional_neg_exp_of_5_v) % ExtendedCache::segment_length;
1195 Операция — static_assert(additional_neg_exp_of_5_v + ExtendedCache::segment_length >= 1 + ExtendedCache::k_min, "additional_neg_exp_of_5_v + ExtendedCache::segment_length >= 1 + ExtendedCache::k_min");
1198 Объявляет — constexpr auto k_right_threshold = ExtendedCache::k_min + ((additional_neg_exp_of_5_v + ExtendedCache::segment_length - 1 - ExtendedCache::k_min) / ExtendedCache::segment_length) * ExtendedCache::segment_length;
1207 Вызывает BOOST_IF_CONSTEXPR (min_neg_exp_of_5 > 23)
1209 Возвращает boost::charconv::detail::has_further_digits_impl::no_neg_k_can_be_integer< k_right_threshold, additional_neg_exp_of_2_v>(k, exp2_base)
1215 Объявляет — else BOOST_IF_CONSTEXPR (min_neg_exp_of_5 + ExtendedCache::segment_length > 23)
1218 Операция — static_assert(additional_neg_exp_of_5_v + ExtendedCache::segment_length >= min_neg_exp_of_5 + 1 + ExtendedCache::k_min, "additional_neg_exp_of_5_v + ExtendedCache::segment_length >= min_neg_exp_of_5 + 1 + ExtendedCache::k_min");
1221 Объявляет — constexpr auto k_left_threshold = ExtendedCache::k_min + ((additional_neg_exp_of_5_v - min_neg_exp_of_5 + ExtendedCache::segment_length - 1 - ExtendedCache::k_min) / ExtendedCache::segment_length) * ExtendedCache::segment_length;
1228 Возвращает boost::charconv::detail::has_further_digits_impl::only_one_neg_k_can_be_integer< k_left_threshold, k_right_threshold, additional_neg_exp_of_2_v, min_neg_exp_of_5>(k, exp2_base, significand)
1235 Операция — else { static_assert(min_neg_exp_of_5 + 2 * ExtendedCache::segment_length > 23, "min_neg_exp_of_5 + 2 * ExtendedCache::segment_length > 23")
1240 Объявляет — constexpr auto k_left_threshold = ExtendedCache::k_min + ((additional_neg_exp_of_5_v - min_neg_exp_of_5 - 1 - ExtendedCache::k_min) / ExtendedCache::segment_length) * ExtendedCache::segment_length;
1246 Объявляет — constexpr auto k_middle_threshold = ExtendedCache::k_min + ((additional_neg_exp_of_5_v - min_neg_exp_of_5 + ExtendedCache::segment_length - 1 - ExtendedCache::k_min) / ExtendedCache::segment_length) * ExtendedCache::segment_length;
1253 Возвращает boost::charconv::detail::has_further_digits_impl::only_two_neg_k_can_be_integer< k_left_threshold, k_middle_threshold, k_right_threshold, additional_neg_exp_of_2_v, min_neg_exp_of_5, ExtendedCache::segment_length>( k, exp2_base, significand)
```

<a id="sym-1625117"></a>

## boost::charconv::detail::has_further_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1261 · function

```
bool boost::charconv::detail::has_further_digits(std::uint64_t significand,int exp2_base,int & k)
```

AST · строки 1261–1267

```
1263 Объявляет — boost::charconv::detail::uconst<v1> additional_neg_exp_of_2_c;
1264 Объявляет — boost::charconv::detail::uconst<v2> additional_neg_exp_of_10_c;
1266 Возвращает has_further_digits<v1, v2, ExtendedCache>(significand, exp2_base, k, additional_neg_exp_of_2_c, additional_neg_exp_of_10_c)
```

<a id="sym-1625118"></a>

## boost::charconv::detail::compute_has_further_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1270 · function

```
bool boost::charconv::detail::compute_has_further_digits(unsigned remaining_subsegment_pairs,std::uint64_t significand,int exp2_base,int & k)
```

AST · строки 1270–1297

```
1272 Операция — #define BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(n) \ case n: \ return has_further_digits<additional_neg_exp_of_2, additional_neg_exp_of_10 + (n - 1) * 18, ExtendedCache>(significand, exp2_base, k)
1275 Выбор ветви — switch (remaining_subsegment_pairs)
1276   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(1)
1277   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(2)
1278   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(3)
1279   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(4)
1280   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(5)
1281   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(6)
1282   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(7)
1283   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(8)
1284   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(9)
1285   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(10)
1286   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(11)
1287   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(12)
1288   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(13)
1289   Вызывает BOOST_CHARCONV_252_HAS_FURTHER_DIGITS(14)
1291   Ветка default
1292     Вызывает BOOST_UNREACHABLE_RETURN(remaining_subsegment_pairs)
1294 Операция — #undef BOOST_CHARCONV_252_HAS_FURTHER_DIGITS
1296 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1625119"></a>

## boost::charconv::detail::print_zero_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1304 · function

```
to_chars_result boost::charconv::detail::print_zero_fixed(char * buffer,std::size_t buffer_size,const int precision)
```

AST · строки 1304–1321

```
1307 Если (precision == 0)
1309   Записывает в *buffer значение '0'
1310   Возвращает {buffer + 1, std::errc()}
1313 Если (buffer_size < static_cast<std::size_t>(precision) + 2U)
1315   Возвращает {buffer + buffer_size, std::errc::value_too_large}
1318 Вызывает std::memcpy(buffer, "0.", 2)
1319 Вызывает std::memset(buffer + 2, '0', static_cast<std::size_t>(precision))
1320 Возвращает {buffer + 2 + precision, std::errc()}
```

<a id="sym-1625120"></a>

## boost::charconv::detail::floff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1326 · function

```
BOOST_CHARCONV_SAFEBUFFERS to_chars_result boost::charconv::detail::floff(const double x,int precision,char * first,char * last,boost::charconv::chars_format fmt)
```

AST с фрагментами · строки 1326–4036

```
1329 Если (first >= last)
1331   Возвращает {last, std::errc::value_too_large}
1334 Объявляет — auto buffer_size = static_cast<std::size_t>(last - first);
1335 Объявляет — auto buffer = first;
1337 Вызывает BOOST_CHARCONV_ASSERT(precision >= 0)
1338 Объявляет — using namespace detail;
1340 Объявляет — std::uint64_t br = default_float_traits<double>::float_to_carrier(x);
1341 Объявляет — bool is_negative = ((br >> 63) != 0);
1342 Обновляет br операцией <<= с 1
1343 Объявляет — int e = static_cast<int>(br >> (ieee754_binary64::significand_bits + 1));
1344 Объявляет — auto significand = (br & ((UINT64_C(1) << (ieee754_binary64::significand_bits + 1)) - 1));
1346 Если (is_negative)
1348   Записывает в *buffer значение '-'
1349   Операция — ++buffer
1350   Операция — --buffer_size
1352   Если (buffer_size == 0)
1354     Возвращает {buffer, std::errc::value_too_large}
1359 Если (e == ((UINT32_C(1) << ieee754_binary64::exponent_bits) - 1))
1361   Если (significand == 0)
1363     Объявляет — constexpr std::size_t inf_chars = 3;
1365     Если (buffer_size < inf_chars)
1367       Возвращает {last, std::errc::value_too_large}
1370     Вызывает std::memcpy(buffer, "inf", inf_chars)
1371     Возвращает {buffer + inf_chars, std::errc()}
1373   Иначе
1379     Если (significand == UINT64_C(4503599627370496))
1381       Если (!is_negative)
1383         Объявляет — constexpr std::size_t nan_chars = 3;
1385         Если (buffer_size < nan_chars)
1387           Возвращает {last, std::errc::value_too_large}
1390         Вызывает std::memcpy(buffer, "nan", nan_chars)
1391         Возвращает {buffer + nan_chars, std::errc()}
1393       Иначе
1395         Объявляет — constexpr std::size_t neg_nan_chars = 8;
1397         Если (buffer_size < neg_nan_chars)
1399           Возвращает {last, std::errc::value_too_large}
1402         Вызывает std::memcpy(buffer, "nan(ind)", neg_nan_chars)
1403         Возвращает {buffer + neg_nan_chars, std::errc()}
1406     Иначе
1408       Объявляет — constexpr std::size_t snan_chars = 9;
1410       Если (buffer_size < snan_chars)
1412         Возвращает {last, std::errc::value_too_large}
1415       Вызывает std::memcpy(buffer, "nan(snan)", snan_chars)
1416       Возвращает {buffer + snan_chars, std::errc()}
1420 Иначе
1423   Если (e != 0)
1425     Обновляет significand операцией |= с (decltype(significand)(1) << (ieee754_binary64::significand_bits + 1)
1426     Обновляет e операцией += с (ieee754_binary64::exponent_bias - ieee754_binary64::significand_bits)
1429   Иначе
1432     Если (significand == 0)
1434       Если (fmt == boost::charconv::chars_format::general)
1437         Записывает в *buffer значение '0'
1438         Возвращает {buffer + 1, std::errc()}
1440       Иначе
1440         Если (fmt == boost::charconv::chars_format::fixed)
1442           Возвращает print_zero_fixed(buffer, buffer_size, precision)
1445       Если (precision == 0)
1447         Объявляет — constexpr std::size_t zero_chars = 5;
1449         Если (buffer_size < zero_chars)
1451           Возвращает {last, std::errc::value_too_large}
1454         Вызывает std::memcpy(buffer, "0e+00", zero_chars)
1455         Возвращает {buffer + zero_chars, std::errc()}
1457       Иначе
1459         Если (buffer_size < static_cast<std::size_t>(precision) + 6U)
1461           Возвращает {last, std::errc::value_too_large}
1464         Вызывает std::memcpy(buffer, "0.", 2)
1465         Вызывает std::memset(buffer + 2, '0', static_cast<std::size_t>(precision))
1466         Вызывает std::memcpy(buffer + 2 + precision, "e+00", 4)
1467         Возвращает {buffer + precision + 6, std::errc()}
1471     Записывает в e значение ieee754_binary64::min_exponent - ieee754_binary64::significand_bits
1475 Объявляет — constexpr int kappa = 2;
1476 Объявляет — int k = kappa - log::floor_log10_pow2(e);
1477 Объявляет — std::uint32_t current_digits {};
1478 Объявляет — char* const buffer_starting_pos = buffer;
1479 Объявляет — char* decimal_dot_pos = buffer;
1480 Объявляет — int decimal_exponent_normalized {};
1483 Объявляет — int remaining_digits {};
1491 Объявляет — const auto main_cache = MainCache::template get_cache<ieee754_binary64>(k);
1492 Объявляет — const int beta = e + log::floor_log2_pow10(k);
1496 Объявляет — compute_mul_result segments = [&] { const auto r = umul192_upper128(significand << beta, main_cache); return compute_mul_result{r.high, r.low == 0}; }();
1501 Объявляет — auto first_segment = segments.result;
1502 Объявляет — auto has_more_segments = !segments.is_integer;
1509 Объявляет — int first_segment_length = 19;
1510 Объявляет — auto first_segment_aligned = first_segment;
1511 Цикл с условием — while (first_segment_aligned < UINT64_C(10000000000000000))
1513   Обновляет first_segment_aligned операцией *= с 100
1514   Обновляет first_segment_length операцией -= с 2
1516 Если (first_segment_aligned < UINT64_C(1000000000000000000))
1518   Обновляет first_segment_aligned операцией *= с 10
1519   Обновляет first_segment_length операцией -= с 1
1522 Записывает в decimal_exponent_normalized значение first_segment_length - k - 1
1525 Если (fmt == boost::charconv::chars_format::scientific)
1527   Записывает в remaining_digits значение precision + 1
1528   Объявляет — int exponent_print_length = decimal_exponent_normalized >= 100 ? 5 : decimal_exponent_normalized <= -100 ? 6 : decimal_exponent_normalized >= 0 ? 4 : 5;
1534   Объявляет — auto minimum_required_buffer_size = static_cast<std::size_t>(remaining_digits + exponent_print_length + (precision != 0 ? 1 : 0));
1536   Если (buffer_size < minimum_required_buffer_size)
1538     Возвращает {last, std::errc::value_too_large}
1541   Если (precision != 0)
1544     Записывает в *buffer значение '0'
1545     Операция — ++buffer
1546     Операция — ++decimal_dot_pos
1549 Иначе
1549   Если (fmt == boost::charconv::chars_format::fixed)
1551     Если (decimal_exponent_normalized >= 0)
1553       Записывает в remaining_digits значение precision + decimal_exponent_normalized + 1
1556       Объявляет — auto minimum_required_buffer_size = static_cast<std::size_t>(remaining_digits + (precision != 0 ? 1 : 0));
1562       Если (buffer_size < minimum_required_buffer_size)
1564         Возвращает {last, std::errc::value_too_large}
1567       Если (precision != 0)
1570         Записывает в *buffer значение '0'
1571         Операция — ++buffer
1572         Обновляет decimal_dot_pos операцией += с decimal_exponent_normalized + 1
1575     Иначе
1577       Объявляет — int number_of_leading_zeros = -decimal_exponent_normalized - 1;
1581       Если (number_of_leading_zeros > precision)
1583         Возвращает print_zero_fixed(buffer, buffer_size, precision)
1587       Если (number_of_leading_zeros == precision)
1592         Объявляет — bool round_up = (first_segment_aligned + (has_more_segments ? 1 : 0)) > UINT64_C(5000000000000000000);
1593         Если (!round_up)
1595           Возвращает print_zero_fixed(buffer, buffer_size, precision)
1599         Если (precision == 0)
1601           Записывает в *buffer значение '1'
1602           Возвращает {buffer + 1, std::errc()}
1605         Если (buffer_size < static_cast<std::size_t>(precision) + 2U)
1607           Возвращает {buffer + buffer_size, std::errc::value_too_large}
1610         Вызывает std::memcpy(buffer, "0.", 2)
1611         Вызывает std::memset(buffer + 2, '0', static_cast<std::size_t>(precision - 1))
1612         Записывает в buffer[1 + precision] значение '1'
1613         Возвращает {buffer + 2 + precision, std::errc()}
1616       Записывает в remaining_digits значение precision - number_of_leading_zeros
1619       Вызывает BOOST_CHARCONV_ASSERT(precision > 0)
1620       Объявляет — auto minimum_required_buffer_size = static_cast<std::size_t>(precision + 2);
1621       Если (buffer_size < minimum_required_buffer_size)
1623         Возвращает {last, std::errc::value_too_large}
1627       Вызывает std::memset(buffer, '0', static_cast<std::size_t>(number_of_leading_zeros + 2))
1628       Обновляет buffer операцией += с number_of_leading_zeros + 2
1629       Операция — ++decimal_dot_pos
1632   Иначе
1635     Если (precision == 0)
1638       Записывает в precision значение 1
1640     Записывает в remaining_digits значение precision
1649     Записывает в *buffer значение '0'
1650     Операция — ++buffer
1651     Обновляет decimal_dot_pos операцией += с (0 < decimal_exponent_normalized && decimal_exponent_normalized < precision) ? decimal_exponent_normalized + 1 : 1
1655 Если (remaining_digits <= 2)
1657   Объявляет — uint128 prod;
1658   Объявляет — std::uint64_t fractional_part64;
1659   Объявляет — std::uint64_t fractional_part_rounding_threshold64;
1663   Если (remaining_digits == 1)
1665     Записывает в prod значение umul128(first_segment_aligned, UINT64_C(1329227995784915873))
1667     Записывает в fractional_part_rounding_threshold64 значение additional_static_data_holder::fractional_part_rounding_thresholds64[17]
1669   Иначе
1671     Записывает в prod значение umul128(first_segment_aligned, UINT64_C(13292279957849158730))
1673     Записывает в fractional_part_rounding_threshold64 значение additional_static_data_holder:: fractional_part_rounding_thresholds64[16]
1676   Записывает в fractional_part64 значение (prod.low >> 56) | (prod.high << 8)
1677   Записывает в current_digits значение static_cast<std::uint32_t>(prod.high >> 56)
1680   Если (remaining_digits == 1)
1682     Если (fractional_part64 >= fractional_part_rounding_threshold64 || ((fractional_part64 >> 63) & (has_more_segments | (current_digits & 1))) != 0)
1685       Переходит к метке — goto round_up_one_digit;
1688     Вызывает print_1_digit(current_digits, buffer)
1689     Операция — ++buffer
1691   Иначе
1693     Если (fractional_part64 >= fractional_part_rounding_threshold64 || ((fractional_part64 >> 63) & (has_more_segments | (current_digits & 1))) != 0)
1696       Переходит к метке — goto round_up_two_digits;
1699     Вызывает print_2_digits(current_digits, buffer)
1700     Обновляет buffer операцией += с 2
1703   Переходит к метке — goto insert_decimal_dot;
1712 Объявляет — const auto first_subsegment = static_cast<std::uint32_t>(umul128_upper64(first_segment, UINT64_C(7922816251426433760)) >> 32);
1715 Объявляет — const auto second_third_subsegments = first_segment - first_subsegment * UINT64_C(10000000000);
1718 Вызывает BOOST_CHARCONV_ASSERT(first_subsegment < UINT64_C(1000000000))
1719 Вызывает BOOST_CHARCONV_ASSERT(second_third_subsegments < UINT64_C(10000000000))
1721 Объявляет — int remaining_digits_in_the_current_subsegment;
1722 Объявляет — std::uint64_t prod;
1725 Если (first_subsegment != 0)
1728   Если (first_subsegment >= 100000000)
1731     Записывает в prod значение first_subsegment * UINT64_C(1441151882)
1732     Обновляет prod операцией >>= с 25
1733     Записывает в remaining_digits_in_the_current_subsegment значение 8
1736   Иначе
1736     Если (first_subsegment >= 1000000)
1739       Записывает в prod значение first_subsegment * UINT64_C(281474978)
1740       Обновляет prod операцией >>= с 16
1741       Записывает в remaining_digits_in_the_current_subsegment значение 6
1744     Иначе
1744       Если (first_subsegment >= 10000)
1747         Записывает в prod значение first_subsegment * UINT64_C(429497)
1748         Записывает в remaining_digits_in_the_current_subsegment значение 4
1751       Иначе
1751         Если (first_subsegment >= 100)
1754           Записывает в prod значение first_subsegment * UINT64_C(42949673)
1755           Записывает в remaining_digits_in_the_current_subsegment значение 2
1758         Иначе
1760           Записывает в prod значение std::uint64_t(first_subsegment) << 32
1761           Записывает в remaining_digits_in_the_current_subsegment значение 0
1764   Объявляет — const auto initial_digits = static_cast<std::uint32_t>(prod >> 32);
1766   Обновляет buffer операцией -= с (initial_digits < 10 && buffer != first ? 1 : 0)
1767   Обновляет remaining_digits операцией -= с (2 - (initial_digits < 10 ? 1 : 0))
1772   Если (precision == 0 && initial_digits < 10)
1774     Вызывает print_1_digit(initial_digits, buffer)
1775     Операция — ++buffer
1777   Иначе
1779     Вызывает print_2_digits(initial_digits, buffer)
1780     Обновляет buffer операцией += с 2
1783   Если (remaining_digits > remaining_digits_in_the_current_subsegment)
1785     Обновляет remaining_digits операцией -= с remaining_digits_in_the_current_subsegment
1787     Цикл — for (; remaining_digits_in_the_current_subsegment > 0; remaining_digits_in_the_current_subsegment -= 2)
1790       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1791       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
1792       Обновляет buffer операцией += с 2
1795   Иначе
1797     Цикл — for (int i = 0; i < (remaining_digits - 1) / 2; ++i)
1800       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1801       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
1802       Обновляет buffer операцией += с 2
1806     Если (remaining_digits_in_the_current_subsegment > remaining_digits)
1808       Если ((remaining_digits & 1) != 0)
1810         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
1812       Иначе
1814         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1817       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
1819       Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), remaining_digits_in_the_current_subsegment - remaining_digits, second_third_subsegments != 0 || has_more_segments))
1824         Переходит к метке — goto round_up;
1827       Переходит к метке — goto print_last_digits;
1829     Иначе
1831       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1832       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
1834       Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<10>{second_third_subsegments}, has_more_segments))
1839         Переходит к метке — goto round_up_two_digits;
1842       Переходит к метке — goto print_last_two_digits;
1850 Если (remaining_digits <= 2)
1854   Если (remaining_digits == 1)
1856     Объявляет — const auto prod128 = umul128(second_third_subsegments, UINT64_C(18446744074));
1858     Записывает в current_digits значение static_cast<std::uint32_t>(prod128.high)
1859     Объявляет — const auto fractional_part64 = prod128.low + 1;
1861     Вызывает BOOST_CHARCONV_ASSERT(fractional_part64 != 0)
1863     Если (fractional_part64 >= additional_static_data_holder::fractional_part_rounding_thresholds64[8] || ((fractional_part64 >> 63) & (has_more_segments | (current_digits & 1))) != 0)
1866       Переходит к метке — goto round_up_one_digit;
1869     Переходит к метке — goto print_last_one_digit;
1871   Иначе
1873     Объявляет — const auto prod128 = umul128(second_third_subsegments, UINT64_C(184467440738));
1875     Записывает в current_digits значение static_cast<std::uint32_t>(prod128.high)
1876     Объявляет — const auto fractional_part64 = prod128.low + 1;
1878     Вызывает BOOST_CHARCONV_ASSERT(fractional_part64 != 0)
1880     Если (fractional_part64 >= additional_static_data_holder::fractional_part_rounding_thresholds64[7] || ((fractional_part64 >> 63) & (has_more_segments | (current_digits & 1))) != 0)
1883       Переходит к метке — goto round_up_two_digits;
1886     Переходит к метке — goto print_last_two_digits;
1894 Объявляет — const auto second_subsegment = static_cast<std::uint32_t>( umul128_upper64(second_third_subsegments, UINT64_C(184467440737095517)));
1898 Объявляет — const auto third_subsegment = static_cast<std::uint32_t>(second_third_subsegments) - second_subsegment * 100;
1901 Вызывает BOOST_CHARCONV_ASSERT(second_subsegment < 100000000)
1902 Вызывает BOOST_CHARCONV_ASSERT(third_subsegment < 100)
1905 Объявляет — std::uint32_t initial_digits;
1906 Если (first_subsegment != 0)
1908   Записывает в prod значение ((second_subsegment * UINT64_C(281474977)) >> 16) + 1
1909   Записывает в remaining_digits_in_the_current_subsegment значение 6
1911   Записывает в initial_digits значение static_cast<std::uint32_t>(prod >> 32)
1912   Обновляет remaining_digits операцией -= с 2
1914 Иначе
1917   Если (second_subsegment >= 1000000)
1919     Записывает в prod значение (second_subsegment * UINT64_C(281474978)) >> 16
1920     Записывает в remaining_digits_in_the_current_subsegment значение 6
1923   Иначе
1923     Если (second_subsegment >= 10000)
1925       Записывает в prod значение second_subsegment * UINT64_C(429497)
1926       Записывает в remaining_digits_in_the_current_subsegment значение 4
1929     Иначе
1929       Если (second_subsegment >= 100)
1931         Записывает в prod значение second_subsegment * UINT64_C(42949673)
1932         Записывает в remaining_digits_in_the_current_subsegment значение 2
1935       Иначе
1937         Записывает в prod значение std::uint64_t(second_subsegment) << 32
1938         Записывает в remaining_digits_in_the_current_subsegment значение 0
1941   Записывает в initial_digits значение static_cast<std::uint32_t>(prod >> 32)
1942   Обновляет buffer операцией -= с (initial_digits < 10 ? 1 : 0)
1943   Обновляет remaining_digits операцией -= с (2 - (initial_digits < 10 ? 1 : 0))
1946 Вызывает print_2_digits(initial_digits, buffer)
1947 Обновляет buffer операцией += с 2
1949 Если (remaining_digits > remaining_digits_in_the_current_subsegment)
1951   Обновляет remaining_digits операцией -= с remaining_digits_in_the_current_subsegment
1952   Цикл — for (; remaining_digits_in_the_current_subsegment > 0; remaining_digits_in_the_current_subsegment -= 2)
1955     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1956     Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
1957     Обновляет buffer операцией += с 2
1960 Иначе
1962   Цикл — for (int i = 0; i < (remaining_digits - 1) / 2; ++i)
1965     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1966     Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
1967     Обновляет buffer операцией += с 2
1971   Если (remaining_digits_in_the_current_subsegment > remaining_digits)
1973     Если ((remaining_digits & 1) != 0)
1975       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
1977     Иначе
1979       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1981     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
1983     Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), remaining_digits_in_the_current_subsegment - remaining_digits, third_subsegment != 0 || has_more_segments))
1988       Переходит к метке — goto round_up;
1991     Переходит к метке — goto print_last_digits;
1993   Иначе
1995     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
1996     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
1998     Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<2>{third_subsegment}, has_more_segments))
2003       Переходит к метке — goto round_up_two_digits;
2006     Переходит к метке — goto print_last_two_digits;
2013 Если (remaining_digits > 2)
2015   Вызывает print_2_digits(third_subsegment, buffer)
2016   Обновляет buffer операцией += с 2
2017   Обновляет remaining_digits операцией -= с 2
2020   Если (!has_more_segments)
2022     Переходит к метке — goto fill_remaining_digits_with_0s;
2025 Иначе
2025   Если (remaining_digits == 1)
2027     Записывает в prod значение third_subsegment * UINT64_C(429496730)
2028     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2030     Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 1, has_more_segments))
2033       Переходит к метке — goto round_up_one_digit;
2036     Переходит к метке — goto print_last_one_digit;
2038   Иначе
2042     Если (!has_more_segments)
2044       Вызывает print_2_digits(third_subsegment, buffer)
2045       Обновляет buffer операцией += с 2
2046       Переходит к метке — goto insert_decimal_dot;
2052     Записывает в remaining_digits значение 0
2053     Записывает в current_digits значение third_subsegment
2063 Объявляет — auto multiplier_index = static_cast<std::uint32_t>(k + ExtendedCache::segment_length - ExtendedCache::k_min) / static_cast<std::uint32_t>(ExtendedCache::segment_length);
2067 Объявляет — int digits_in_the_second_segment;
2069 Объявляет — const auto new_k = ExtendedCache::k_min + static_cast<int>(multiplier_index) * ExtendedCache::segment_length;
2071 Записывает в digits_in_the_second_segment значение new_k - k
2072 Записывает в k значение new_k
2075 Объявляет — const auto exp2_base = e + boost::core::countr_zero(significand);
2077 Операция — using cache_block_type = typename std::decay<decltype(ExtendedCache::cache[0])>::type;
2079 Объявляет — cache_block_type blocks[ExtendedCache::max_cache_blocks];
2080 Объявляет — cache_block_count_t<ExtendedCache::constant_block_count, ExtendedCache::max_cache_blocks> cache_block_count;
2087 Записывает в cache_block_count значение load_extended_cache<ExtendedCache, ExtendedCache::constant_block_count>( blocks, e, k, multiplier_index)
2092 Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper(significand, blocks, cache_block_count)
2094 Вызывает BOOST_CHARCONV_IF_CONSTEXPR (ExtendedCache::segment_length == 22)
2097 Если (remaining_digits > digits_in_the_second_segment)
2099   Обновляет remaining_digits операцией -= с digits_in_the_second_segment
2101   Если (digits_in_the_second_segment <= 2)
2103     Вызывает BOOST_CHARCONV_ASSERT(digits_in_the_second_segment != 0)
2105     Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper( power_of_10[19], blocks, cache_block_count)
2108     Объявляет — auto subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[3], blocks, cache_block_count);
2113     Если (digits_in_the_second_segment == 1)
2115       Объявляет — auto prod = subsegment * UINT64_C(429496730);
2116       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2117       Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2118       Операция — ++buffer
2120     Иначе
2122       Объявляет — auto prod = subsegment * UINT64_C(42949673);
2123       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2124       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2125       Обновляет buffer операцией += с 2
2128   Иначе
2128     Если (digits_in_the_second_segment <= 16)
2130       Вызывает BOOST_CHARCONV_ASSERT(22 - digits_in_the_second_segment <= 19)
2132       Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper( compute_power(UINT64_C(10), 22 - digits_in_the_second_segment), blocks, cache_block_count)
2137       Если (digits_in_the_second_segment <= 9)
2140         Объявляет — const auto subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[9], blocks, cache_block_count);
2145         Объявляет — std::uint64_t prod;
2146         Если ((digits_in_the_second_segment & 1) != 0)
2148           Записывает в prod значение ((subsegment * UINT64_C(720575941)) >> 24) + 1
2149           Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2150           Операция — ++buffer
2152         Иначе
2154           Записывает в prod значение ((subsegment * UINT64_C(450359963)) >> 20) + 1
2155           Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2156           Обновляет buffer операцией += с 2
2159         Цикл — for (; digits_in_the_second_segment > 2; digits_in_the_second_segment -= 2)
2161           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2162           Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2163           Обновляет buffer операцией += с 2
2166       Иначе
2169         Объявляет — const auto first_second_subsegments = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[16], blocks, cache_block_count);
2178         Объявляет — const auto first_subsegment = static_cast<std::uint32_t>(umul128_upper64(first_second_subsegments, UINT64_C(3022314549036573)) >> 14);
2182         Объявляет — const auto second_subsegment = static_cast<std::uint32_t>(first_second_subsegments) - UINT32_C(100000000) * first_subsegment;
2187         Вызывает print_8_digits(first_subsegment, buffer)
2188         Обновляет buffer операцией += с 8
2192         Объявляет — auto prod = ((second_subsegment * UINT64_C(140737489)) >> 15) + 1;
2193         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2194         Обновляет buffer операцией += с 2
2195         Обновляет digits_in_the_second_segment операцией -= с 10
2197         Цикл — for (; digits_in_the_second_segment > 1; digits_in_the_second_segment -= 2)
2199           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2200           Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2201           Обновляет buffer операцией += с 2
2204         Если (digits_in_the_second_segment != 0)
2206           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2207           Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2208           Операция — ++buffer
2212     Иначе
2215       Объявляет — const auto first_subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate( power_of_10[6], blocks, cache_block_count);
2219       Объявляет — const auto second_third_subsegments = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[16], blocks, cache_block_count);
2226       Объявляет — const auto second_subsegment = static_cast<std::uint32_t>(umul128_upper64(second_third_subsegments, UINT64_C(3022314549036573)) >> 14);
2230       Объявляет — const auto third_subsegment = static_cast<std::uint32_t>(second_third_subsegments) - UINT32_C(100000000) * second_subsegment;
2234       Объявляет — std::uint64_t prod {};
2235       Объявляет — auto remaining_digits_in_the_current_subsegment = digits_in_the_second_segment - 16;
2238       Выбор ветви — switch (remaining_digits_in_the_current_subsegment)
2240         Ветка 1
2241           Записывает в prod значение first_subsegment * UINT64_C(429496730)
2242           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_odd_remaining;
2244         Ветка 2
2245           Записывает в prod значение first_subsegment * UINT64_C(42949673)
2246           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_even_remaining;
2248         Ветка 3
2249           Записывает в prod значение first_subsegment * UINT64_C(4294968)
2250           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_odd_remaining;
2252         Ветка 4
2253           Записывает в prod значение first_subsegment * UINT64_C(429497)
2254           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_even_remaining;
2256         Ветка 5
2257           Записывает в prod значение ((first_subsegment * UINT64_C(687195)) >> 4) + 1
2258           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_odd_remaining;
2260         Ветка 6
2261           Записывает в prod значение first_subsegment * UINT64_C(429497)
2262           Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2263           Обновляет buffer операцией += с 2
2264           Записывает в remaining_digits_in_the_current_subsegment значение 4
2265           Переходит к метке — goto second_segment22_more_than_16_digits_first_subsegment_no_rounding_even_remaining;
2267         Ветка default
2268           Вызывает BOOST_UNREACHABLE_RETURN(prod)
2271       Операция — second_segment22_more_than_16_digits_first_subsegment_no_rounding_odd_remaining : prod = static_cast<std::uint32_t>(prod) * UINT64_C(10);
2274       Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2275       Операция — ++buffer
2277       Операция — second_segment22_more_than_16_digits_first_subsegment_no_rounding_even_remaining : for (; remaining_digits_in_the_current_subsegment > 1; remaining_digits_in_the_current_subsegment -= 2) { prod = static_cast<std::uint32_t>(prod) * UINT64_C(100); print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer); buffer += 2; }
2288       Вызывает print_8_digits(second_subsegment, buffer)
2289       Вызывает print_8_digits(third_subsegment, buffer + 8)
2290       Обновляет buffer операцией += с 16
2295 Иначе
2297   Если (digits_in_the_second_segment <= 2)
2299     Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper( power_of_10[19], blocks, cache_block_count)
2303     Объявляет — auto subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(2000, blocks, cache_block_count);
2307     Объявляет — bool segment_boundary_rounding_bit = ((subsegment & 1) != 0);
2308     Обновляет subsegment операцией >>= с 1
2310     Если (digits_in_the_second_segment == 2)
2315       Объявляет — auto prod = static_cast<std::uint64_t>(subsegment) * UINT64_C(42949673);
2317       Если (remaining_digits == 1)
2319         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2320         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2321         Объявляет — const bool has_further_digits_v = has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0);
2322         Если (check_rounding_condition_inside_subsegment(current_digits, static_cast<std::uint32_t>(prod), 1, has_further_digits_v))
2324           Переходит к метке — goto round_up_one_digit;
2326         Переходит к метке — goto print_last_one_digit;
2329       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2330       Объявляет — const auto next_digits = static_cast<std::uint32_t>(prod >> 32);
2332       Если (remaining_digits == 0)
2334         Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<2>{next_digits}, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0)))
2339           Переходит к метке — goto round_up_two_digits;
2341         Переходит к метке — goto print_last_two_digits;
2344       Записывает в current_digits значение next_digits
2345       Вызывает BOOST_CHARCONV_ASSERT(remaining_digits == 2)
2347     Иначе
2349       Вызывает BOOST_CHARCONV_ASSERT(digits_in_the_second_segment == 1)
2353       Объявляет — auto prod = static_cast<std::uint64_t>(subsegment) * UINT64_C(429496730);
2354       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2355       Объявляет — const auto next_digits = static_cast<std::uint32_t>(prod >> 32);
2357       Если (remaining_digits == 0)
2359         Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<1>{next_digits}, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0)))
2364           Переходит к метке — goto round_up_two_digits;
2366         Переходит к метке — goto print_last_two_digits;
2369       Записывает в current_digits значение next_digits
2370       Вызывает BOOST_CHARCONV_ASSERT(remaining_digits == 1)
2373     Если (check_rounding_condition_with_next_bit( current_digits, segment_boundary_rounding_bit, has_further_digits<0, 0, ExtendedCache>(significand, exp2_base, k, uconst0, uconst0)))
2377       Переходит к метке — goto round_up;
2380     Переходит к метке — goto print_last_digits;
2384   Если (digits_in_the_second_segment <= 9)
2387     Вызывает BOOST_CHARCONV_ASSERT(22 - digits_in_the_second_segment <= 19)
2389     Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper( compute_power(UINT64_C(10), 22 - digits_in_the_second_segment), blocks, cache_block_count)
2394     Объявляет — auto segment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[9] << 1, blocks, cache_block_count);
2398     Объявляет — std::uint64_t prod;
2399     Обновляет digits_in_the_second_segment операцией -= с remaining_digits
2401     Если ((remaining_digits & 1) != 0)
2403       Записывает в prod значение ((segment * UINT64_C(1441151881)) >> 26) + 1
2404       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2406       Если (remaining_digits == 1)
2408         Переходит к метке — goto second_segment22_at_most_9_digits_rounding;
2411       Вызывает print_1_digit(current_digits, buffer)
2412       Операция — ++buffer
2414     Иначе
2416       Записывает в prod значение ((segment * UINT64_C(1801439851)) >> 23) + 1
2417       Объявляет — const auto next_digits = static_cast<std::uint32_t>(prod >> 32);
2419       Если (remaining_digits == 0)
2421         Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<2>{next_digits}, [&] { return static_cast<std::uint32_t>(prod) >= (additional_static_data_holder:: fractional_part_rounding_thresholds32[digits_in_the_second_segment - 3] & UINT32_C(0x7fffffff)) || has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0); }))
2430           Переходит к метке — goto round_up_two_digits;
2432         Переходит к метке — goto print_last_two_digits;
2434       Иначе
2434         Если (remaining_digits == 2)
2436           Записывает в current_digits значение next_digits
2437           Переходит к метке — goto second_segment22_at_most_9_digits_rounding;
2440       Вызывает print_2_digits(next_digits, buffer)
2441       Обновляет buffer операцией += с 2
2444     Вызывает BOOST_CHARCONV_ASSERT(remaining_digits >= 3)
2446     Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
2448       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2449       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2450       Обновляет buffer операцией += с 2
2453     Если (digits_in_the_second_segment != 0)
2455       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2456       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2457       Записывает в remaining_digits значение 0
2459       Операция — second_segment22_at_most_9_digits_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), digits_in_the_second_segment, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0))) { goto round_up; }
2468       Переходит к метке — goto print_last_digits;
2470     Иначе
2472       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(200)
2473       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2474       Объявляет — const auto segment_boundary_rounding_bit = (current_digits & 1) != 0;
2475       Обновляет current_digits операцией >>= с 1
2477       Если (check_rounding_condition_with_next_bit( current_digits, segment_boundary_rounding_bit, has_further_digits<0, 1, ExtendedCache>(significand, exp2_base, k, uconst0, uconst1)))
2481         Переходит к метке — goto round_up_two_digits;
2483       Переходит к метке — goto print_last_two_digits;
2490   Объявляет — auto first_second_subsegments = fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate( power_of_10[13] << 1, blocks, cache_block_count);
2494   Объявляет — bool first_bit_of_third_subsegment = ((first_second_subsegments & 1) != 0);
2495   Обновляет first_second_subsegments операцией >>= с 1
2501   Объявляет — const auto first_subsegment = static_cast<std::uint32_t>(boost::charconv::detail::umul128_upper64( first_second_subsegments, 1844674407371));
2505   Объявляет — const auto second_subsegment = static_cast<std::uint32_t>(first_second_subsegments) - 10000000 * first_subsegment;
2508   Объявляет — int digits_in_the_second_subsegment;
2511   Если (digits_in_the_second_segment > 16)
2513     Объявляет — std::uint64_t prod;
2514     Объявляет — int remaining_digits_in_the_current_subsegment = digits_in_the_second_segment - 16;
2517     Если (remaining_digits > remaining_digits_in_the_current_subsegment)
2519       Обновляет remaining_digits операцией -= с remaining_digits_in_the_current_subsegment
2522       Записывает в digits_in_the_second_subsegment значение 7
2525       Если (remaining_digits_in_the_current_subsegment == 6)
2527         Записывает в prod значение (first_subsegment * UINT64_C(429497)) + 1
2528         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2529         Обновляет buffer операцией += с 2
2530         Обновляет remaining_digits_in_the_current_subsegment операцией -= с 2
2534       Иначе
2536         Записывает в prod значение ((first_subsegment * UINT64_C(687195)) >> 4) + 1
2537         Обновляет prod операцией *= с compute_power(UINT64_C(10), 5 - remaining_digits_in_the_current_subsegment)
2539         Если ((remaining_digits_in_the_current_subsegment & 1) != 0)
2541           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2542           Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2543           Операция — ++buffer
2547       Цикл — for (; remaining_digits_in_the_current_subsegment > 1; remaining_digits_in_the_current_subsegment -= 2)
2549         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2550         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2551         Обновляет buffer операцией += с 2
2555     Иначе
2557       Если ((remaining_digits & 1) != 0)
2559         Записывает в prod значение ((first_subsegment * UINT64_C(687195)) >> 4) + 1
2563         Если (remaining_digits_in_the_current_subsegment < 6)
2565           Обновляет prod операцией *= с compute_power(UINT64_C(10), 5 - remaining_digits_in_the_current_subsegment)
2566           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2568         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2569         Обновляет remaining_digits_in_the_current_subsegment операцией -= с remaining_digits
2571         Если (remaining_digits == 1)
2573           Переходит к метке — goto second_segment22_more_than_9_digits_first_subsegment_rounding;
2576         Вызывает print_1_digit(current_digits, buffer)
2577         Операция — ++buffer
2579       Иначе
2582         Если (remaining_digits_in_the_current_subsegment == 6)
2584           Если (remaining_digits == 0)
2586             Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<6>{ first_subsegment}, has_further_digits<1, 16, ExtendedCache>(significand, exp2_base, k, uconst1, uconst16)))
2592               Переходит к метке — goto round_up_two_digits;
2594             Переходит к метке — goto print_last_two_digits;
2597           Записывает в prod значение (first_subsegment * UINT64_C(429497)) + 1
2602         Иначе
2604           Записывает в prod значение ((first_subsegment * UINT64_C(687195)) >> 4) + 1
2605           Обновляет prod операцией *= с compute_power(UINT64_C(10), 5 - remaining_digits_in_the_current_subsegment)
2607           Если (remaining_digits == 0)
2609             Переходит к метке — goto second_segment22_more_than_9_digits_first_subsegment_rounding_inside_subsegment;
2612           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2614         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2615         Обновляет remaining_digits_in_the_current_subsegment операцией -= с remaining_digits
2617         Если (remaining_digits == 2)
2619           Переходит к метке — goto second_segment22_more_than_9_digits_first_subsegment_rounding;
2622         Вызывает print_2_digits(current_digits, buffer)
2623         Обновляет buffer операцией += с 2
2626       Вызывает BOOST_CHARCONV_ASSERT(remaining_digits >= 3)
2628       Если (remaining_digits > 4)
2630         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2631         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2632         Обновляет buffer операцией += с 2
2635       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2636       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2637       Записывает в remaining_digits значение 0
2639       Операция — second_segment22_more_than_9_digits_first_subsegment_rounding: if (remaining_digits_in_the_current_subsegment == 0) { if (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<7>{second_subsegment}, has_further_digits<1, 9, ExtendedCache>(significand, exp2_base, k, uconst1, uconst9))) { goto round_up; } } else { second_segment22_more_than_9_digits_first_subsegment_rounding_inside_subsegment : if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), remaining_digits_in_the_current_subsegment, has_further_digits<1, 16, ExtendedCache>(significand, exp2_base, k, uconst1, uconst16))) { goto round_up; } }
2662       Переходит к метке — goto print_last_digits;
2665   Иначе
2667     Записывает в digits_in_the_second_subsegment значение digits_in_the_second_segment - 9
2673   Если (remaining_digits > digits_in_the_second_subsegment)
2675     Объявляет — auto prod = ((second_subsegment * UINT64_C(17592187)) >> 12) + 1;
2676     Обновляет remaining_digits операцией -= с digits_in_the_second_subsegment
2679     Если (digits_in_the_second_subsegment == 7)
2681       Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2682       Операция — ++buffer
2686     Иначе
2688       Обновляет prod операцией *= с compute_power(UINT64_C(10), 6 - digits_in_the_second_subsegment)
2691       Если ((digits_in_the_second_subsegment & 1) != 0)
2693         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2694         Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2695         Операция — ++buffer
2699     Цикл — for (; digits_in_the_second_subsegment > 1; digits_in_the_second_subsegment -= 2)
2701       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2702       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2703       Обновляет buffer операцией += с 2
2707   Иначе
2709     Объявляет — std::uint64_t prod;
2711     Если ((remaining_digits & 1) != 0)
2713       Записывает в prod значение ((second_subsegment * UINT64_C(17592187)) >> 12) + 1
2717       Если (digits_in_the_second_subsegment < 7)
2719         Обновляет prod операцией *= с compute_power(UINT64_C(10), 6 - digits_in_the_second_subsegment)
2720         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2722       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2723       Обновляет digits_in_the_second_subsegment операцией -= с remaining_digits
2725       Если (remaining_digits == 1)
2727         Переходит к метке — goto second_segment22_more_than_9_digits_second_subsegment_rounding;
2730       Вызывает print_1_digit(current_digits, buffer)
2731       Операция — ++buffer
2733     Иначе
2736       Если (digits_in_the_second_subsegment == 7)
2738         Если (remaining_digits == 0)
2740           Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<7>{ second_subsegment}, has_further_digits<1, 9, ExtendedCache>(significand, exp2_base, k, uconst1, uconst9)))
2746             Переходит к метке — goto round_up_two_digits;
2748           Переходит к метке — goto print_last_two_digits;
2751         Записывает в prod значение ((second_subsegment * UINT64_C(10995117)) >> 8) + 1
2756       Иначе
2758         Записывает в prod значение ((second_subsegment * UINT64_C(17592187)) >> 12) + 1
2759         Обновляет prod операцией *= с compute_power(UINT64_C(10), 6 - digits_in_the_second_subsegment)
2761         Если (remaining_digits == 0)
2763           Переходит к метке — goto second_segment22_more_than_9_digits_second_subsegment_rounding_inside_subsegment;
2766         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2768       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2769       Обновляет digits_in_the_second_subsegment операцией -= с remaining_digits
2771       Если (remaining_digits == 2)
2773         Переходит к метке — goto second_segment22_more_than_9_digits_second_subsegment_rounding;
2776       Вызывает print_2_digits(current_digits, buffer)
2777       Обновляет buffer операцией += с 2
2780     Вызывает BOOST_CHARCONV_ASSERT(remaining_digits >= 3)
2782     Если (remaining_digits > 4)
2784       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2785       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2786       Обновляет buffer операцией += с 2
2789     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2790     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2791     Записывает в remaining_digits значение 0
2793     Операция — second_segment22_more_than_9_digits_second_subsegment_rounding: if (digits_in_the_second_subsegment == 0) { if (check_rounding_condition_with_next_bit( current_digits, first_bit_of_third_subsegment, has_further_digits<0, 9, ExtendedCache>(significand, exp2_base, k, uconst0, uconst9))) { goto round_up; } } else { second_segment22_more_than_9_digits_second_subsegment_rounding_inside_subsegment : if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), digits_in_the_second_subsegment, has_further_digits<1, 9, ExtendedCache>(significand, exp2_base, k, uconst1, uconst9))) { goto round_up; } }
2815     Переходит к метке — goto print_last_digits;
2825   Объявляет — auto third_subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[9], blocks, cache_block_count);
2830   Объявляет — bool segment_boundary_rounding_bit = ((third_subsegment & 1) != 0);
2831   Обновляет third_subsegment операцией >>= с 1
2832   Обновляет third_subsegment операцией += с (first_bit_of_third_subsegment ? 500000000 : 0)
2834   Объявляет — std::uint64_t prod;
2835   Если ((remaining_digits & 1) != 0)
2837     Записывает в prod значение ((third_subsegment * UINT64_C(720575941)) >> 24) + 1
2838     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2840     Если (remaining_digits == 1)
2842       Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 8, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0)))
2846         Переходит к метке — goto round_up_one_digit;
2848       Переходит к метке — goto print_last_one_digit;
2851     Вызывает print_1_digit(current_digits, buffer)
2852     Операция — ++buffer
2854   Иначе
2856     Записывает в prod значение ((third_subsegment * UINT64_C(450359963)) >> 20) + 1
2857     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2859     Если (remaining_digits == 2)
2861       Переходит к метке — goto second_segment22_more_than_9_digits_third_subsegment_rounding;
2864     Вызывает print_2_digits(current_digits, buffer)
2865     Обновляет buffer операцией += с 2
2868   Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
2870     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2871     Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2872     Обновляет buffer операцией += с 2
2875   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2876   Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
2878   Если (remaining_digits < 9)
2880     Операция — second_segment22_more_than_9_digits_third_subsegment_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 9 - remaining_digits, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0))) { goto round_up_two_digits; }
2888   Иначе
2890     Если (check_rounding_condition_with_next_bit( current_digits, segment_boundary_rounding_bit, has_further_digits<0, 0, ExtendedCache>(significand, exp2_base, k, uconst0, uconst0)))
2894       Переходит к метке — goto round_up_two_digits;
2897   Переходит к метке — goto print_last_two_digits;
2902 Объявляет — else BOOST_CHARCONV_IF_CONSTEXPR (ExtendedCache::segment_length == 252)
2904 Объявляет — int overlapping_digits = 252 - digits_in_the_second_segment;
2905 Объявляет — int remaining_subsegment_pairs = 14;
2907 Цикл с условием — while (overlapping_digits >= 18)
2909   Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper( power_of_10[18], blocks, cache_block_count)
2911   Операция — --remaining_subsegment_pairs
2912   Обновляет overlapping_digits операцией -= с 18
2915 Объявляет — auto subsegment_pair = fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate(power_of_10[18] << 1, blocks, cache_block_count);
2916 Объявляет — auto subsegment_boundary_rounding_bit = (subsegment_pair & 1) != 0;
2917 Обновляет subsegment_pair операцией >>= с 1
2922 Объявляет — const auto first_part = static_cast<std::uint32_t>(subsegment_pair / power_of_10[9]);
2923 Объявляет — const auto second_part = static_cast<std::uint32_t>(subsegment_pair - power_of_10[9] * first_part);
2925 Объявляет — auto print_subsegment = [&](std::uint32_t subsegment, int digits_in_the_subsegment) { remaining_digits -= digits_in_the_subsegment; // Move all overlapping digits into the integer part. auto prod = ((subsegment * UINT64_C(720575941)) >> 24) + 1; if (digits_in_the_subsegment < 9) { prod *= compute_power(UINT32_C(10), 8 - digits_in_the_subsegment); if ((digits_in_the_subsegment & 1) != 0) { prod = static_cast<std::uint32_t>(prod) * UINT64_C(10); print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer); ++buffer; } } else { print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer); ++buffer; } for (; digits_in_the_subsegment > 1; digits_in_the_subsegment -= 2) { prod = static_cast<std::uint32_t>(prod) * UINT64_C(100); print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer); buffer += 2; } };
2957 Объявляет — int digits_in_the_second_part;
2958 Если (overlapping_digits < 9)
2960   Объявляет — int digits_in_the_first_part = 9 - overlapping_digits;
2963   Если (remaining_digits > digits_in_the_first_part)
2965     Записывает в digits_in_the_second_part значение 9
2966     Вызывает print_subsegment(first_part, digits_in_the_first_part)
2969   Иначе
2972     Объявляет — std::uint64_t prod;
2973     Если (digits_in_the_first_part == 9)
2975       Если ((remaining_digits & 1) != 0)
2977         Записывает в prod значение ((first_part * UINT64_C(720575941)) >> 24) + 1
2979       Иначе
2981         Если (remaining_digits == 0)
2983           Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<9>{first_part}, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
2988             Переходит к метке — goto round_up_two_digits;
2990           Переходит к метке — goto print_last_two_digits;
2993         Записывает в prod значение ((first_part * UINT64_C(450359963)) >> 20) + 1
2996     Иначе
2998       Записывает в prod значение ((first_part * UINT64_C(720575941)) >> 24) + 1
2999       Обновляет prod операцией *= с compute_power(UINT32_C(10), 8 - digits_in_the_first_part)
3001       Если ((remaining_digits & 1) != 0)
3003         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
3005       Иначе
3007         Если (remaining_digits == 0)
3009           Переходит к метке — goto second_segment252_first_subsegment_rounding_inside_subsegment;
3012         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3015     Обновляет digits_in_the_first_part операцией -= с remaining_digits
3016     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3018     Если (remaining_digits > 2)
3020       Если ((remaining_digits & 1) != 0)
3022         Вызывает print_1_digit(current_digits, buffer)
3023         Операция — ++buffer
3025       Иначе
3027         Вызывает print_2_digits(current_digits, buffer)
3028         Обновляет buffer операцией += с 2
3031       Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3033         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3034         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3035         Обновляет buffer операцией += с 2
3038       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3039       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3040       Записывает в remaining_digits значение 0
3043     Если (digits_in_the_first_part != 0)
3045       Операция — second_segment252_first_subsegment_rounding_inside_subsegment: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), digits_in_the_first_part, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up; }
3053     Иначе
3055       Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<9>{static_cast<std::uint32_t>(second_part)}, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3060         Переходит к метке — goto round_up;
3063     Переходит к метке — goto print_last_digits;
3066 Иначе
3068   Записывает в digits_in_the_second_part значение 18 - overlapping_digits
3073 Если (remaining_digits > digits_in_the_second_part)
3075   Вызывает print_subsegment(second_part, digits_in_the_second_part)
3078 Иначе
3081   Объявляет — std::uint64_t prod;
3082   Если (digits_in_the_second_part == 9)
3084     Если ((remaining_digits & 1) != 0)
3086       Записывает в prod значение ((second_part * UINT64_C(720575941)) >> 24) + 1
3088     Иначе
3090       Если (remaining_digits == 0)
3092         Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<9>{static_cast<std::uint32_t>(second_part)}, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3097           Переходит к метке — goto round_up_two_digits;
3099         Переходит к метке — goto print_last_two_digits;
3102       Записывает в prod значение ((second_part * UINT64_C(450359963)) >> 20) + 1
3105   Иначе
3107     Записывает в prod значение ((second_part * UINT64_C(720575941)) >> 24) + 1
3108     Обновляет prod операцией *= с compute_power(UINT32_C(10), 8 - digits_in_the_second_part)
3110     Если ((remaining_digits & 1) != 0)
3112       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
3114     Иначе
3116       Если (remaining_digits == 0)
3118         Переходит к метке — goto second_segment252_second_subsegment_rounding_inside_subsegment;
3121       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3124   Обновляет digits_in_the_second_part операцией -= с remaining_digits
3125   Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3127   Если (remaining_digits > 2)
3129     Если ((remaining_digits & 1) != 0)
3131       Вызывает print_1_digit(current_digits, buffer)
3132       Операция — ++buffer
3134     Иначе
3136       Вызывает print_2_digits(current_digits, buffer)
3137       Обновляет buffer операцией += с 2
3140     Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3142       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3143       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3144       Обновляет buffer операцией += с 2
3147     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3148     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3149     Записывает в remaining_digits значение 0
3152   Если (digits_in_the_second_part != 0)
3154     Операция — second_segment252_second_subsegment_rounding_inside_subsegment: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), digits_in_the_second_part, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up; }
3162   Иначе
3164     Если (check_rounding_condition_with_next_bit( current_digits, subsegment_boundary_rounding_bit, compute_has_further_digits<0, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3168       Переходит к метке — goto round_up;
3171   Переходит к метке — goto print_last_digits;
3176 Операция — --remaining_subsegment_pairs
3177 Цикл — for (; remaining_subsegment_pairs > 0; --remaining_subsegment_pairs)
3179   Записывает в subsegment_pair значение fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate(power_of_10[18], blocks, cache_block_count)
3181   Обновляет subsegment_pair операцией += с (subsegment_boundary_rounding_bit ? power_of_10[18] : 0)
3182   Записывает в subsegment_boundary_rounding_bit значение (subsegment_pair & 1) != 0
3183   Обновляет subsegment_pair операцией >>= с 1
3185   Объявляет — const auto first_part = static_cast<std::uint32_t>(subsegment_pair / power_of_10[9]);
3186   Объявляет — const auto second_part = static_cast<std::uint32_t>(subsegment_pair - power_of_10[9] * first_part);
3189   Если (remaining_digits > 9)
3191     Вызывает print_9_digits(first_part, buffer)
3194     Если (remaining_digits > 18)
3196       Вызывает print_9_digits(second_part, buffer + 9)
3199     Иначе
3201       Обновляет buffer операцией += с 9
3202       Обновляет remaining_digits операцией -= с 9
3204       Объявляет — std::uint64_t prod;
3205       Объявляет — int remaining_digits_in_the_current_subsegment = 9 - remaining_digits;
3207       Если ((remaining_digits & 1) != 0)
3209         Записывает в prod значение ((second_part * UINT64_C(720575941)) >> 24) + 1
3210         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3212         Если (remaining_digits == 1)
3214           Переходит к метке — goto second_segment252_loop_second_subsegment_rounding;
3217         Вызывает print_1_digit(current_digits, buffer)
3218         Операция — ++buffer
3220       Иначе
3222         Записывает в prod значение ((second_part * UINT64_C(450359963)) >> 20) + 1
3223         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3225         Если (remaining_digits == 2)
3227           Переходит к метке — goto second_segment252_loop_second_subsegment_rounding;
3230         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3231         Обновляет buffer операцией += с 2
3234       Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3236         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3237         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3238         Обновляет buffer операцией += с 2
3241       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3242       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3243       Записывает в remaining_digits значение 0
3245       Если (remaining_digits_in_the_current_subsegment != 0)
3247         Операция — second_segment252_loop_second_subsegment_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), remaining_digits_in_the_current_subsegment, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up; }
3255         Переходит к метке — goto print_last_digits;
3257       Иначе
3259         Если (check_rounding_condition_with_next_bit( current_digits, subsegment_boundary_rounding_bit, compute_has_further_digits<0, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3263           Переходит к метке — goto round_up_two_digits;
3265         Переходит к метке — goto print_last_two_digits;
3270   Иначе
3272     Объявляет — std::uint64_t prod;
3273     Объявляет — int remaining_digits_in_the_current_subsegment = 9 - remaining_digits;
3274     Если ((remaining_digits & 1) != 0)
3276       Записывает в prod значение ((first_part * UINT64_C(720575941)) >> 24) + 1
3277       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3279       Если (remaining_digits == 1)
3281         Переходит к метке — goto second_segment252_loop_first_subsegment_rounding;
3284       Вызывает print_1_digit(current_digits, buffer)
3285       Операция — ++buffer
3287     Иначе
3289       Записывает в prod значение ((first_part * UINT64_C(450359963)) >> 20) + 1
3290       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3292       Если (remaining_digits == 2)
3294         Переходит к метке — goto second_segment252_loop_first_subsegment_rounding;
3297       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3298       Обновляет buffer операцией += с 2
3301     Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3303       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3304       Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3305       Обновляет buffer операцией += с 2
3308     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3309     Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3310     Записывает в remaining_digits значение 0
3312     Если (remaining_digits_in_the_current_subsegment != 0)
3314       Операция — second_segment252_loop_first_subsegment_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), remaining_digits_in_the_current_subsegment, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up; }
3322       Переходит к метке — goto print_last_digits;
3324     Иначе
3326       Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<9>{static_cast<std::uint32_t>(second_part)}, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3331         Переходит к метке — goto round_up_two_digits;
3333       Переходит к метке — goto print_last_two_digits;
3337   Обновляет buffer операцией += с 18
3338   Обновляет remaining_digits операцией -= с 18
3344 Цикл с условием — while (has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0))
3347   Операция — ++multiplier_index
3348   Обновляет k операцией += с ExtendedCache::segment_length
3350   Записывает в cache_block_count значение load_extended_cache<ExtendedCache, ExtendedCache::constant_block_count>(blocks, e, k, multiplier_index)
3353   Вызывает fixed_point_calculator<ExtendedCache::max_cache_blocks>::discard_upper(significand, blocks, cache_block_count)
3355   Вызывает BOOST_CHARCONV_IF_CONSTEXPR (ExtendedCache::segment_length == 22)
3358   Если (remaining_digits > 16)
3360     Объявляет — std::uint64_t first_second_subsegments = fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate(power_of_10[16], blocks, cache_block_count);
3362     Объявляет — const auto first_subsegment = static_cast<std::uint32_t>(boost::charconv::detail::umul128_upper64(first_second_subsegments, UINT64_C(3022314549036573)) >> 14);
3365     Объявляет — const std::uint32_t second_subsegment = static_cast<std::uint32_t>(first_second_subsegments) - UINT32_C(100000000) * first_subsegment;
3367     Вызывает print_8_digits(first_subsegment, buffer)
3368     Вызывает print_8_digits(second_subsegment, buffer + 8)
3371     Если (remaining_digits > 22)
3373       Объявляет — const auto third_subsegment = static_cast<std::uint32_t>( fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate_and_discard_lower(power_of_10[6], blocks,cache_block_count));
3376       Вызывает print_6_digits(third_subsegment, buffer + 16)
3377       Обновляет buffer операцией += с 22
3378       Обновляет remaining_digits операцией -= с 22
3381     Иначе
3383       Обновляет buffer операцией += с 16
3384       Обновляет remaining_digits операцией -= с 16
3386       Объявляет — auto third_subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[6] << 1, blocks, cache_block_count);
3389       Объявляет — bool segment_boundary_rounding_bit = ((third_subsegment & 1) != 0);
3390       Обновляет third_subsegment операцией >>= с 1
3392       Объявляет — std::uint64_t prod;
3393       Если ((remaining_digits & 1) != 0)
3395         Записывает в prod значение ((third_subsegment * UINT64_C(687195)) >> 4) + 1
3396         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3398         Если (remaining_digits == 1)
3400           Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 5, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0)))
3404             Переходит к метке — goto round_up_one_digit;
3406           Переходит к метке — goto print_last_one_digit;
3409         Вызывает print_1_digit(current_digits, buffer)
3410         Операция — ++buffer
3412       Иначе
3414         Записывает в prod значение (third_subsegment * UINT64_C(429497)) + 1
3415         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3417         Если (remaining_digits == 2)
3419           Переходит к метке — goto segment_loop22_more_than_16_digits_rounding;
3422         Вызывает print_2_digits(current_digits, buffer)
3423         Обновляет buffer операцией += с 2
3426       Если (remaining_digits > 4)
3428         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3429         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3430         Обновляет buffer операцией += с 2
3432         Если (remaining_digits == 6)
3434           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3435           Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3437           Если (check_rounding_condition_with_next_bit( current_digits, segment_boundary_rounding_bit, has_further_digits<0, 0, ExtendedCache>(significand, exp2_base, k, uconst0, uconst0)))
3441             Переходит к метке — goto round_up_two_digits;
3443           Переходит к метке — goto print_last_two_digits;
3447       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3448       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3450       Операция — segment_loop22_more_than_16_digits_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 6 - remaining_digits, has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0))) { goto round_up_two_digits; }
3457       Переходит к метке — goto print_last_two_digits;
3461   Иначе
3461     Если (remaining_digits > 8)
3464       Объявляет — auto first_second_subsegments = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[16] << 1, blocks, cache_block_count);
3468       Объявляет — bool first_bit_of_third_subsegment = ((first_second_subsegments & 1) != 0);
3469       Обновляет first_second_subsegments операцией >>= с 1
3473       Объявляет — const auto first_subsegment = static_cast<std::uint32_t>(boost::charconv::detail::umul128_upper64(first_second_subsegments, UINT64_C(3022314549036573)) >> 14);
3476       Объявляет — const auto second_subsegment = static_cast<std::uint32_t>(first_second_subsegments) - UINT32_C(100000000) * first_subsegment;
3478       Вызывает print_8_digits(first_subsegment, buffer)
3479       Обновляет buffer операцией += с 8
3480       Обновляет remaining_digits операцией -= с 8
3483       Объявляет — std::uint64_t prod;
3484       Если ((remaining_digits & 1) != 0)
3486         Записывает в prod значение ((second_subsegment * UINT64_C(112589991)) >> 18) + 1
3487         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3489         Если (remaining_digits == 1)
3491           Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 7, has_further_digits<1, 6, ExtendedCache>(significand, exp2_base, k, uconst1, uconst6)))
3495             Переходит к метке — goto round_up_one_digit;
3497           Переходит к метке — goto print_last_one_digit;
3500         Вызывает print_1_digit(current_digits, buffer)
3501         Операция — ++buffer
3503       Иначе
3505         Записывает в prod значение ((second_subsegment * UINT64_C(140737489)) >> 15) + 1
3506         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3508         Если (remaining_digits == 2)
3510           Переходит к метке — goto segment_loop22_more_than_8_digits_rounding;
3513         Вызывает print_2_digits(current_digits, buffer)
3514         Обновляет buffer операцией += с 2
3517       Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3519         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3520         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3521         Обновляет buffer операцией += с 2
3524       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3525       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3527       Если (remaining_digits < 8)
3529         Операция — segment_loop22_more_than_8_digits_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 8 - remaining_digits, has_further_digits<1, 6, ExtendedCache>(significand, exp2_base, k, uconst1, uconst6))) { goto round_up_two_digits; }
3537       Иначе
3538         Если (check_rounding_condition_with_next_bit( current_digits, first_bit_of_third_subsegment, has_further_digits<0, 6, ExtendedCache>(significand, exp2_base, k, uconst0, uconst6)))
3542           Переходит к метке — goto round_up_two_digits;
3545       Переходит к метке — goto print_last_two_digits;
3548     Иначе
3551       Объявляет — auto first_subsegment = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[8] << 1, blocks, cache_block_count);
3555       Объявляет — bool first_bit_of_second_subsegment = ((first_subsegment & 1) != 0);
3556       Обновляет first_subsegment операцией >>= с 1
3558       Объявляет — std::uint64_t prod;
3559       Если ((remaining_digits & 1) != 0)
3561         Записывает в prod значение ((first_subsegment * UINT64_C(112589991)) >> 18) + 1
3562         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3564         Если (remaining_digits == 1)
3566           Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 7, has_further_digits<1, 14, ExtendedCache>(significand, exp2_base, k, uconst1, uconst14)))
3570             Переходит к метке — goto round_up_one_digit;
3572           Переходит к метке — goto print_last_one_digit;
3575         Вызывает print_1_digit(current_digits, buffer)
3576         Операция — ++buffer
3578       Иначе
3580         Записывает в prod значение ((first_subsegment * UINT64_C(140737489)) >> 15) + 1
3581         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3583         Если (remaining_digits == 2)
3585           Переходит к метке — goto segment_loop22_at_most_8_digits_rounding;
3588         Вызывает print_2_digits(current_digits, buffer)
3589         Обновляет buffer операцией += с 2
3592       Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3594         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3595         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3596         Обновляет buffer операцией += с 2
3599       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3600       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3602       Если (remaining_digits < 8)
3604         Операция — segment_loop22_at_most_8_digits_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 8 - remaining_digits, has_further_digits<1, 14, ExtendedCache>(significand, exp2_base, k, uconst1, uconst14))) { goto round_up_two_digits; }
3612       Иначе
3614         Если (check_rounding_condition_with_next_bit( current_digits, first_bit_of_second_subsegment, has_further_digits<0, 14, ExtendedCache>(significand, exp2_base, k, uconst0, uconst14)))
3618           Переходит к метке — goto round_up_two_digits;
3621       Переходит к метке — goto print_last_two_digits;
3624   Объявляет — else if (ExtendedCache::segment_length == 252)
3627   Цикл — for (int remaining_subsegment_pairs = 14; remaining_subsegment_pairs > 0; --remaining_subsegment_pairs)
3631     Если (remaining_digits > 18)
3633       Объявляет — const auto subsegment_pair = fixed_point_calculator<ExtendedCache::max_cache_blocks>::generate(power_of_10[18], blocks, cache_block_count);
3636       Объявляет — const auto first_part = static_cast<std::uint32_t>(subsegment_pair / power_of_10[9]);
3637       Объявляет — const auto second_part = static_cast<std::uint32_t>(subsegment_pair - power_of_10[9] * first_part);
3639       Вызывает print_9_digits(first_part, buffer)
3640       Вызывает print_9_digits(second_part, buffer + 9)
3641       Обновляет buffer операцией += с 18
3642       Обновляет remaining_digits операцией -= с 18
3645     Иначе
3647       Объявляет — auto last_subsegment_pair = fixed_point_calculator<ExtendedCache::max_cache_blocks>:: generate_and_discard_lower(power_of_10[18] << 1, blocks, cache_block_count);
3651       Объявляет — const bool subsegment_boundary_rounding_bit = ((last_subsegment_pair & 1) != 0);
3652       Обновляет last_subsegment_pair операцией >>= с 1
3654       Объявляет — const auto first_part = static_cast<std::uint32_t>(last_subsegment_pair / power_of_10[9]);
3655       Объявляет — const auto second_part = static_cast<std::uint32_t>(last_subsegment_pair) - power_of_10[9] * first_part;
3657       Если (remaining_digits <= 9)
3659         Объявляет — std::uint64_t prod;
3661         Если ((remaining_digits & 1) != 0)
3663           Записывает в prod значение ((first_part * UINT64_C(1441151881)) >> 25) + 1
3664           Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3666           Если (remaining_digits == 1)
3668             Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 8, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3672               Переходит к метке — goto round_up_one_digit;
3674             Переходит к метке — goto print_last_one_digit;
3677           Вызывает print_1_digit(current_digits, buffer)
3678           Операция — ++buffer
3680         Иначе
3682           Записывает в prod значение ((first_part * UINT64_C(450359963)) >> 20) + 1
3683           Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3685           Если (remaining_digits == 2)
3687             Переходит к метке — goto segment_loop252_final18_first_part_rounding;
3690           Вызывает print_2_digits(current_digits, buffer)
3691           Обновляет buffer операцией += с 2
3694         Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3696           Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3697           Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3698           Обновляет buffer операцией += с 2
3701         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3702         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3704         Если (remaining_digits < 9)
3706           Операция — segment_loop252_final18_first_part_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 9 - remaining_digits, compute_has_further_digits<1, 9, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up_two_digits; }
3714         Иначе
3716           Если (check_rounding_condition_subsegment_boundary_with_next_subsegment( current_digits, uint_with_known_number_of_digits<9>{static_cast<std::uint32_t>(second_part)}, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3721             Переходит к метке — goto round_up_two_digits;
3724         Переходит к метке — goto print_last_two_digits;
3727       Вызывает print_9_digits(first_part, buffer)
3728       Обновляет buffer операцией += с 9
3729       Обновляет remaining_digits операцией -= с 9
3731       Объявляет — std::uint64_t prod;
3733       Если ((remaining_digits & 1) != 0)
3735         Записывает в prod значение ((second_part * UINT64_C(1441151881)) >> 25) + 1
3736         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3738         Если (remaining_digits == 1)
3740           Если (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 8, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3744             Переходит к метке — goto round_up_one_digit;
3746           Переходит к метке — goto print_last_one_digit;
3749         Вызывает print_1_digit(current_digits, buffer)
3750         Операция — ++buffer
3752       Иначе
3754         Записывает в prod значение ((second_part * UINT64_C(450359963)) >> 20) + 1
3755         Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3757         Если (remaining_digits == 2)
3759           Переходит к метке — goto segment_loop252_final18_second_part_rounding;
3762         Вызывает print_2_digits(current_digits, buffer)
3763         Обновляет buffer операцией += с 2
3766       Цикл — for (int i = 0; i < (remaining_digits - 3) / 2; ++i)
3768         Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3769         Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
3770         Обновляет buffer операцией += с 2
3773       Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
3774       Записывает в current_digits значение static_cast<std::uint32_t>(prod >> 32)
3776       Если (remaining_digits < 9)
3778         Операция — segment_loop252_final18_second_part_rounding: if (check_rounding_condition_inside_subsegment( current_digits, static_cast<std::uint32_t>(prod), 9 - remaining_digits, compute_has_further_digits<1, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k)) { goto round_up_two_digits; }
3786       Иначе
3788         Если (check_rounding_condition_with_next_bit( current_digits, subsegment_boundary_rounding_bit, compute_has_further_digits<0, 0, ExtendedCache>, remaining_subsegment_pairs, significand, exp2_base, k))
3792           Переходит к метке — goto round_up_two_digits;
3795       Переходит к метке — goto print_last_two_digits;
3808 Операция — fill_remaining_digits_with_0s: // This is probably not needed for the general format, but currently I am not 100% sure. // (When fixed format is eventually chosen, we do not remove trailing zeros in the integer part. // I am not sure if those trailing zeros are guaranteed to be already printed or not.) std::memset(buffer, '0', static_cast<std::size_t>(remaining_digits));
3813 Обновляет buffer операцией += с remaining_digits
3815 Операция — insert_decimal_dot: if (fmt == chars_format::general) { // Decide between fixed vs scientific. if (-4 <= decimal_exponent_normalized && decimal_exponent_normalized < precision) { // Fixed. if (decimal_exponent_normalized >= 0) { // Insert decimal dot. decimal_dot_pos = buffer_starting_pos + decimal_exponent_normalized + 1; std::memmove(buffer_starting_pos, buffer_starting_pos + 1, static_cast<std::size_t>(decimal_dot_pos - buffer_starting_pos)); *decimal_dot_pos = '.'; } else { // Print leading zeros and insert decimal dot. int number_of_leading_zeros = -decimal_exponent_normalized - 1; std::memmove(buffer_starting_pos + number_of_leading_zeros + 2, buffer_starting_pos + 1, static_cast<std::size_t>(buffer - buffer_starting_pos - 1)); std::memcpy(buffer_starting_pos, "0.", 2); std::memset(buffer_starting_pos + 2, '0', static_cast<std::size_t>(number_of_leading_zeros)); buffer += number_of_leading_zeros + 1; } // Don't print exponent.
            fmt = chars_format::fixed;
        }
        else
        {
            // Scientific.
            // Insert decimal dot.
            *buffer_starting_pos = *(buffer_starting_pos + 1);
            *(buffer_starting_pos + 1) = '.';
        }

        // Remove trailing zeros.
        while (true)
        {
            auto prev = buffer - 1;

            // Remove decimal dot as well if there is no fractional digits.
            if (*prev == '.')
            {
                buffer = prev;
                break;
            }
            else if (*prev != '0')
            {
                break;
            }
            buffer = prev;
        }
    }
    else if (decimal_dot_pos != buffer_starting_pos)
    {
        std::memmove(buffer_starting_pos, buffer_starting_pos + 1,
                     static_cast<std::size_t>(decimal_dot_pos - buffer_starting_pos));
        *decimal_dot_pos = '.'; }
3876 Если (fmt != chars_format::fixed)
3878   Если (decimal_exponent_normalized >= 0)
3880     Вызывает std::memcpy(buffer, "e+", 2)
3882   Иначе
3884     Вызывает std::memcpy(buffer, "e-", 2)
3885     Записывает в decimal_exponent_normalized значение -decimal_exponent_normalized
3888   Обновляет buffer операцией += с 2
3889   Если (decimal_exponent_normalized >= 100)
3893     Объявляет — auto prod = static_cast<std::uint32_t>(decimal_exponent_normalized) * UINT32_C(6554);
3894     Объявляет — auto d1 = prod >> 16;
3895     Записывает в prod значение static_cast<std::uint16_t>(prod) * UINT16_C(5)
3896     Объявляет — auto d2 = prod >> 15;
3897     Вызывает print_2_digits(d1, buffer)
3898     Вызывает print_1_digit(d2, buffer + 2)
3899     Обновляет buffer операцией += с 3
3901   Иначе
3903     Вызывает print_2_digits(static_cast<std::uint32_t>(decimal_exponent_normalized), buffer)
3904     Обновляет buffer операцией += с 2
3908 Возвращает {buffer, std::errc()}
3910 Операция — round_up: if ((remaining_digits & 1) != 0) { round_up_one_digit: if (++current_digits == 10) { goto round_up_all_9s; } goto print_last_one_digit; } else { round_up_two_digits: if (++current_digits == 100) { goto round_up_all_9s; } goto print_last_two_digits; }
3932 Операция — print_last_digits: if ((remaining_digits & 1) != 0) { print_last_one_digit: print_1_digit(current_digits, buffer); ++buffer; } else { print_last_two_digits: print_2_digits(current_digits, buffer); buffer += 2; }
3946 Переходит к метке — goto insert_decimal_dot;
3948 Операция — round_up_all_9s: char* first_9_pos = buffer;
3950 Обновляет buffer операцией += с (2 - (remaining_digits & 1))
3953 Объявляет — char* digit_starting_pos = [&] { // For negative exponent & fixed format, we already printed leading zeros. if (fmt == chars_format::fixed && decimal_exponent_normalized < 0) { return buffer_starting_pos - decimal_exponent_normalized + 1; } // We reserved one slot for decimal dot, so the starting position of printed digits // is buffer_starting_pos + 1 if we need to print decimal dot. return buffer_starting_pos == decimal_dot_pos ? buffer_starting_pos : buffer_starting_pos + 1; }();
3965 Если ((first_9_pos - digit_starting_pos) % 2 != 0)
3967   Если (*(first_9_pos - 1) != '9')
3969     Операция — ++*(first_9_pos - 1)
3970     Если ((remaining_digits & 1) != 0)
3972       Записывает в *first_9_pos значение '0'
3974     Иначе
3976       Вызывает std::memcpy(first_9_pos, "00", 2)
3978     Переходит к метке — goto insert_decimal_dot;
3980   Операция — --first_9_pos
3982 Цикл с условием — while (first_9_pos != digit_starting_pos)
3984   Если (std::memcmp(first_9_pos - 2, "99", 2) != 0)
3986     Если (*(first_9_pos - 1) != '9')
3988       Операция — ++*(first_9_pos - 1)
3990     Иначе
3992       Операция — ++*(first_9_pos - 2)
3993       Записывает в *(first_9_pos - 1) значение '0'
3995     Вызывает std::memset(first_9_pos, '0', static_cast<std::size_t>(buffer - first_9_pos))
3996     Переходит к метке — goto insert_decimal_dot;
3998   Обновляет first_9_pos операцией -= с 2
4002 Операция — ++decimal_exponent_normalized
4004 Если (fmt == chars_format::fixed)
4006   Если (decimal_exponent_normalized > 0)
4009     Если (buffer == last)
4011       Возвращает {last, std::errc::value_too_large}
4013     Операция — ++buffer
4016     Если (buffer_starting_pos != decimal_dot_pos)
4018       Операция — ++decimal_dot_pos
4021   Иначе
4021     Если (decimal_exponent_normalized == 0)
4027       Операция — --digit_starting_pos
4032 Записывает в *digit_starting_pos значение '1'
4033 Вызывает std::memset(digit_starting_pos + 1, '0', static_cast<std::size_t>(buffer - digit_starting_pos - 1))
4035 Переходит к метке — goto insert_decimal_dot;
```

<a id="sym-1625121"></a>

## boost::charconv::detail::floff::__anonf14c14650102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 1496 · function

```
boost::charconv::detail::floff::__anonf14c14650102
```

Лямбда AST · строки 1496–1499

```
1496 Захват лямбды — [&]
1497 Объявляет — const auto r = umul192_upper128(significand << beta, main_cache);
1498 Возвращает compute_mul_result{r.high, r.low == 0}
```

<a id="sym-1625122"></a>

## boost::charconv::detail::floff::__anonf14c14650202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 2423 · function

```
boost::charconv::detail::floff::__anonf14c14650202
```

Лямбда AST · строки 2423–2428

```
2423 Захват лямбды — [&]
2424 Возвращает static_cast<std::uint32_t>(prod) >= (additional_static_data_holder:: fractional_part_rounding_thresholds32[digits_in_the_second_segment - 3] & UINT32_C(0x7fffffff)) || has_further_digits<1, 0, ExtendedCache>(significand, exp2_base, k, uconst1, uconst0)
```

<a id="sym-1625123"></a>

## boost::charconv::detail::floff::__anonf14c14650302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 2926 · function

```
boost::charconv::detail::floff::__anonf14c14650302(std::uint32_t subsegment, int digits_in_the_subsegment)
```

Лямбда AST · строки 2926–2954

```
2925 Захват лямбды — [&]
2927 Обновляет remaining_digits операцией -= с digits_in_the_subsegment
2930 Объявляет — auto prod = ((subsegment * UINT64_C(720575941)) >> 24) + 1;
2931 Если (digits_in_the_subsegment < 9)
2933   Обновляет prod операцией *= с compute_power(UINT32_C(10), 8 - digits_in_the_subsegment)
2935   Если ((digits_in_the_subsegment & 1) != 0)
2937     Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(10)
2938     Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2939     Операция — ++buffer
2942 Иначе
2944   Вызывает print_1_digit(static_cast<std::uint32_t>(prod >> 32), buffer)
2945   Операция — ++buffer
2948 Цикл — for (; digits_in_the_subsegment > 1; digits_in_the_subsegment -= 2)
2950   Записывает в prod значение static_cast<std::uint32_t>(prod) * UINT64_C(100)
2951   Вызывает print_2_digits(static_cast<std::uint32_t>(prod >> 32), buffer)
2952   Обновляет buffer операцией += с 2
```

<a id="sym-1625124"></a>

## boost::charconv::detail::floff::__anonf14c14650402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/floff.hpp, строка 3953 · function

```
boost::charconv::detail::floff::__anonf14c14650402
```

Лямбда AST · строки 3953–3963

```
3953 Захват лямбды — [&]
3955 Если (fmt == chars_format::fixed && decimal_exponent_normalized < 0)
3957   Возвращает buffer_starting_pos - decimal_exponent_normalized + 1
3961 Возвращает buffer_starting_pos == decimal_dot_pos ? buffer_starting_pos : buffer_starting_pos + 1
```

<a id="sym-1625125"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 46 · function

```
boost::charconv::detail::uint128::uint128()
```

AST · строки 46–46

```
46 Инициализирует — : high {}, low {}
46 Пустое тело функции.
```

<a id="sym-1625126"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 48 · prototype

```
boost::charconv::detail::uint128::uint128(const uint128 & v)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625127"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 50 · prototype

```
boost::charconv::detail::uint128::uint128(uint128 && v)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625128"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 52 · function

```
boost::charconv::detail::uint128::uint128(std::uint64_t high_,std::uint64_t low_)
```

AST · строки 52–52

```
52 Инициализирует — : high {high_}, low {low_}
52 Пустое тело функции.
```

<a id="sym-1625129"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 54 · function

```
boost::charconv::detail::uint128::uint128(const trivial_uint128 & v)
```

AST · строки 54–54

```
54 Инициализирует — : high {v.high}, low {v.low}
54 Пустое тело функции.
```

<a id="sym-1625130"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 56 · function

```
boost::charconv::detail::uint128::uint128(trivial_uint128 && v)
```

AST · строки 56–56

```
56 Инициализирует — : high {v.high}, low {v.low}
56 Пустое тело функции.
```

<a id="sym-1625131"></a>

## boost::charconv::detail::uint128::SIGNED_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 62 · function

```
char boost::charconv::detail::uint128::SIGNED_CONSTRUCTOR(signed char)
```

Границы Ctags · строки 62–77

```
77 Пустое тело функции.
```

<a id="sym-1625132"></a>

## boost::charconv::detail::uint128::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 79 · function

```
boost::charconv::detail::uint128::uint128(boost::uint128_type v)
```

AST · строки 79–81

```
79 Инициализирует — : // NOLINT : Allow implicit conversions high {static_cast<std::uint64_t>(v >> 64)}, low {static_cast<std::uint64_t>(v & ~UINT64_C(0))}
81 Пустое тело функции.
```

<a id="sym-1625133"></a>

## boost::charconv::detail::uint128::SIGNED_ASSIGNMENT_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 92 · function

```
char boost::charconv::detail::uint128::SIGNED_ASSIGNMENT_OPERATOR(signed char)
```

Границы Ctags · строки 92–105

```
105 Записывает в *this значение uint128(v)
105 Возвращает *this
```

<a id="sym-1625134"></a>

## boost::charconv::detail::uint128::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 106 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator =(const boost::uint128_type & v)
```

Границы Ctags · строки 106–106

```
106 Записывает в *this значение uint128(v)
106 Возвращает *this
```

<a id="sym-1625135"></a>

## boost::charconv::detail::uint128::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 109 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator =(const trivial_uint128 & v)
```

Границы Ctags · строки 109–109

```
109 Записывает в this->low значение v.low
109 Записывает в this->high значение v.high
109 Возвращает *this
```

<a id="sym-1625136"></a>

## boost::charconv::detail::uint128::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 111 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator =(const uint128 &)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625166)

<a id="sym-1625137"></a>

## boost::charconv::detail::uint128::INTEGER_CONVERSION_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 121 · function

```
char boost::charconv::detail::uint128::INTEGER_CONVERSION_OPERATOR(signed char)
```

Границы Ctags · строки 121–132

```
132 Возвращает high || low
```

<a id="sym-1625138"></a>

## boost::charconv::detail::uint128::operator boost::int128_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 135 · function

```
boost::charconv::detail::uint128::operator boost::int128_type() const
```

Границы Ctags · строки 135–135

```
135 Возвращает (static_cast<boost::int128_type>(high) << 64) + low
```

<a id="sym-1625139"></a>

## boost::charconv::detail::uint128::operator boost::uint128_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 136 · function

```
boost::charconv::detail::uint128::operator boost::uint128_type() const
```

Границы Ctags · строки 136–136

```
136 Возвращает (static_cast<boost::uint128_type>(high) << 64) + low
```

<a id="sym-1625140"></a>

## boost::charconv::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 170 · function

```
bool boost::charconv::detail::operator ==(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 170–170

```
170 Возвращает lhs == uint128(rhs)
```

<a id="sym-1625141"></a>

## boost::charconv::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 195 · function

```
bool boost::charconv::detail::operator !=(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 195–195

```
195 Возвращает !(lhs == rhs)
```

<a id="sym-1625142"></a>

## boost::charconv::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 220 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator <(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 220–220

```
220 Возвращает lhs < uint128(rhs)
```

<a id="sym-1625143"></a>

## boost::charconv::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 246 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator <=(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 246–246

```
246 Возвращает lhs <= uint128(rhs)
```

<a id="sym-1625144"></a>

## boost::charconv::detail::INTEGER_OPERATOR_GREATER_THAN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 259 · function

```
char boost::charconv::detail::INTEGER_OPERATOR_GREATER_THAN(signed char)
```

Границы Ctags · строки 259–271

```
271 Возвращает lhs > uint128(rhs)
```

<a id="sym-1625145"></a>

## boost::charconv::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 272 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator >(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 272–272

```
272 Возвращает lhs > uint128(rhs)
```

<a id="sym-1625146"></a>

## boost::charconv::detail::INTEGER_OPERATOR_GREATER_THAN_OR_EQUAL_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 285 · function

```
char boost::charconv::detail::INTEGER_OPERATOR_GREATER_THAN_OR_EQUAL_TO(signed char)
```

Границы Ctags · строки 285–297

```
297 Возвращает lhs >= uint128(rhs)
```

<a id="sym-1625147"></a>

## boost::charconv::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 298 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator >=(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 298–298

```
298 Возвращает lhs >= uint128(rhs)
```

<a id="sym-1625148"></a>

## boost::charconv::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 328 · function

```
uint128 boost::charconv::detail::operator |(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 328–328

```
328 Возвращает lhs | uint128(rhs)
```

<a id="sym-1625149"></a>

## boost::charconv::detail::uint128::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 333 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator |=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625175)

<a id="sym-1625150"></a>

## boost::charconv::detail::INTEGER_BINARY_OPERATOR_AND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 341 · function

```
char boost::charconv::detail::INTEGER_BINARY_OPERATOR_AND(signed char)
```

Границы Ctags · строки 341–353

```
353 Возвращает lhs & uint128(rhs)
```

<a id="sym-1625151"></a>

## boost::charconv::detail::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 354 · function

```
uint128 boost::charconv::detail::operator &(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 354–354

```
354 Возвращает lhs & uint128(rhs)
```

<a id="sym-1625152"></a>

## boost::charconv::detail::uint128::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 359 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator &=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625177)

<a id="sym-1625153"></a>

## boost::charconv::detail::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 380 · function

```
uint128 boost::charconv::detail::operator ^(uint128 lhs,boost::uint128_type rhs)
```

AST · строки 380–380

```
380 Возвращает lhs ^ uint128(rhs)
```

<a id="sym-1625154"></a>

## boost::charconv::detail::uint128::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 385 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator ^=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625179)

<a id="sym-1625155"></a>

## boost::charconv::detail::uint128::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 494 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator +=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625182)

<a id="sym-1625156"></a>

## boost::charconv::detail::uint128::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 496 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator ++()
```

[Разбор связанной реализации](symbols-1626.md#sym-1625183)

<a id="sym-1625157"></a>

## boost::charconv::detail::uint128::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 498 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR const uint128 boost::charconv::detail::uint128::operator ++(int)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625184)

<a id="sym-1625158"></a>

## boost::charconv::detail::uint128::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 502 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator -=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625186)

<a id="sym-1625159"></a>

## boost::charconv::detail::uint128::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 504 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator --()
```

[Разбор связанной реализации](symbols-1626.md#sym-1625187)

<a id="sym-1625160"></a>

## boost::charconv::detail::uint128::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 506 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR const uint128 boost::charconv::detail::uint128::operator --(int)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625188)

<a id="sym-1625161"></a>

## boost::charconv::detail::uint128::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 510 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator *=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625190)

<a id="sym-1625162"></a>

## boost::charconv::detail::uint128::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 514 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator /=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625194)

<a id="sym-1625163"></a>

## boost::charconv::detail::uint128::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 518 · prototype

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator %=(uint128 v)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625196)

<a id="sym-1625164"></a>

## boost::charconv::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 527 · function

```
uint128 boost::charconv::detail::operator -(uint128 val)
```

AST · строки 527–530

```
529 Возвращает {~val.high + static_cast<std::uint64_t>(val.low == 0), ~val.low + 1}
```

<a id="sym-1625165"></a>

## boost::charconv::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 532 · function

```
uint128 boost::charconv::detail::operator +(uint128 val)
```

AST · строки 532–535

```
534 Возвращает val
```

<a id="sym-1625166"></a>

## boost::charconv::detail::uint128::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 537 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator =(const uint128 & v)
```

Границы Ctags · строки 537–542

```
539 Записывает в low значение v.low
540 Записывает в high значение v.high
541 Возвращает *this
```

<a id="sym-1625167"></a>

## boost::charconv::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 544 · function

```
bool boost::charconv::detail::operator ==(uint128 lhs,uint128 rhs)
```

AST · строки 544–547

```
546 Возвращает lhs.high == rhs.high && lhs.low == rhs.low
```

<a id="sym-1625168"></a>

## boost::charconv::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 549 · function

```
bool boost::charconv::detail::operator !=(uint128 lhs,uint128 rhs)
```

AST · строки 549–552

```
551 Возвращает !(lhs == rhs)
```

<a id="sym-1625169"></a>

## boost::charconv::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 554 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator <(uint128 lhs,uint128 rhs)
```

AST · строки 554–562

```
556 Если (lhs.high == rhs.high)
558   Возвращает lhs.low < rhs.low
561 Возвращает lhs.high < rhs.high
```

<a id="sym-1625170"></a>

## boost::charconv::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 564 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator <=(uint128 lhs,uint128 rhs)
```

AST · строки 564–567

```
566 Возвращает !(rhs < lhs)
```

<a id="sym-1625171"></a>

## boost::charconv::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 569 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator >(uint128 lhs,uint128 rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 569–572

```
571 Возвращает rhs < lhs
```

<a id="sym-1625172"></a>

## boost::charconv::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 574 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::operator >=(uint128 lhs,uint128 rhs)
```

AST · строки 574–577

```
576 Возвращает !(lhs < rhs)
```

<a id="sym-1625173"></a>

## boost::charconv::detail::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 579 · function

```
uint128 boost::charconv::detail::operator ~(uint128 v)
```

AST · строки 579–582

```
581 Возвращает {~v.high, ~v.low}
```

<a id="sym-1625174"></a>

## boost::charconv::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 584 · function

```
uint128 boost::charconv::detail::operator |(uint128 lhs,uint128 rhs)
```

AST · строки 584–587

```
586 Возвращает {lhs.high | rhs.high, lhs.low | rhs.low}
```

<a id="sym-1625175"></a>

## boost::charconv::detail::uint128::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 589 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator |=(uint128 v)
```

Границы Ctags · строки 589–593

```
591 Записывает в *this значение *this | v
592 Возвращает *this
```

<a id="sym-1625176"></a>

## boost::charconv::detail::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 595 · function

```
uint128 boost::charconv::detail::operator &(uint128 lhs,uint128 rhs)
```

AST · строки 595–598

```
597 Возвращает {lhs.high & rhs.high, lhs.low & rhs.low}
```

<a id="sym-1625177"></a>

## boost::charconv::detail::uint128::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 600 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator &=(uint128 v)
```

Границы Ctags · строки 600–604

```
602 Записывает в *this значение *this & v
603 Возвращает *this
```

<a id="sym-1625178"></a>

## boost::charconv::detail::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 606 · function

```
uint128 boost::charconv::detail::operator ^(uint128 lhs,uint128 rhs)
```

AST · строки 606–609

```
608 Возвращает {lhs.high ^ rhs.high, lhs.low ^ rhs.low}
```

<a id="sym-1625179"></a>

## boost::charconv::detail::uint128::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 611 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator ^=(uint128 v)
```

Границы Ctags · строки 611–615

```
613 Записывает в *this значение *this ^ v
614 Возвращает *this
```

<a id="sym-1625180"></a>

## boost::charconv::detail::uint128::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 617 · function

```
uint128 & boost::charconv::detail::uint128::operator +=(std::uint64_t n)
```

Границы Ctags · строки 617–646

```
619 Ветка препроцессора — #if BOOST_CHARCONV_HAS_BUILTIN(__builtin_addcll)
621   Объявляет — unsigned long long carry {};
622   Записывает в low значение __builtin_addcll(low, n, 0, &carry)
623   Записывает в high значение __builtin_addcll(high, 0, carry, &carry)
625   Ветка препроцессора — #elif BOOST_CHARCONV_HAS_BUILTIN(__builtin_ia32_addcarryx_u64)
627     Объявляет — unsigned long long result {};
628     Объявляет — auto carry = __builtin_ia32_addcarryx_u64(0, low, n, &result);
629     Записывает в low значение result
630     Вызывает __builtin_ia32_addcarryx_u64(carry, high, 0, &result)
631     Записывает в high значение result
633     Ветка препроцессора — #elif defined(BOOST_MSVC) && defined(_M_X64)
635       Объявляет — auto carry = _addcarry_u64(0, low, n, &low);
636       Вызывает _addcarry_u64(carry, high, 0, &high)
638       Ветка препроцессора — #else
640         Объявляет — auto sum = low + n;
641         Обновляет high операцией += с (sum < low ? 1 : 0)
642         Записывает в low значение sum
645 Возвращает *this
```

<a id="sym-1625181"></a>

## boost::charconv::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 648 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 boost::charconv::detail::operator +(uint128 lhs,uint128 rhs)
```

AST · строки 648–659

```
650 Объявляет — const uint128 temp = {lhs.high + rhs.high, lhs.low + rhs.low};
653 Если (temp.low < lhs.low)
655   Возвращает {temp.high + 1, temp.low}
658 Возвращает temp
```

<a id="sym-1625182"></a>

## boost::charconv::detail::uint128::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 661 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator +=(uint128 v)
```

Границы Ctags · строки 661–665

```
663 Записывает в *this значение *this + v
664 Возвращает *this
```

<a id="sym-1625183"></a>

## boost::charconv::detail::uint128::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 667 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator ++()
```

Границы Ctags · строки 667–680

```
669 Если (this->low == UINT64_MAX)
671   Записывает в this->low значение 0
672   Операция — ++this->high
674 Иначе
676   Операция — ++this->low
679 Возвращает *this
```

<a id="sym-1625184"></a>

## boost::charconv::detail::uint128::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 682 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR const uint128 boost::charconv::detail::uint128::operator ++(int)
```

AST · строки 682–685

```
684 Возвращает ++(*this)
```

<a id="sym-1625185"></a>

## boost::charconv::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 687 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 boost::charconv::detail::operator -(uint128 lhs,uint128 rhs)
```

AST · строки 687–698

```
689 Объявляет — const uint128 temp {lhs.high - rhs.high, lhs.low - rhs.low};
692 Если (lhs.low < rhs.low)
694   Возвращает {temp.high - 1, temp.low}
697 Возвращает temp
```

<a id="sym-1625186"></a>

## boost::charconv::detail::uint128::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 700 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator -=(uint128 v)
```

Границы Ctags · строки 700–704

```
702 Записывает в *this значение *this - v
703 Возвращает *this
```

<a id="sym-1625187"></a>

## boost::charconv::detail::uint128::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 706 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator --()
```

Границы Ctags · строки 706–719

```
708 Если (this->low == 0)
710   Записывает в this->low значение UINT64_MAX
711   Операция — --this->high
713 Иначе
715   Операция — --this->low
718 Возвращает *this
```

<a id="sym-1625188"></a>

## boost::charconv::detail::uint128::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 721 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR const uint128 boost::charconv::detail::uint128::operator --(int)
```

AST · строки 721–724

```
723 Возвращает --(*this)
```

<a id="sym-1625189"></a>

## boost::charconv::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 725 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 boost::charconv::detail::operator *(uint128 lhs,uint128 rhs)
```

AST · строки 725–736

```
727 Объявляет — const auto a = static_cast<std::uint64_t>(lhs.low >> 32);
728 Объявляет — const auto b = static_cast<std::uint64_t>(lhs.low & UINT32_MAX);
729 Объявляет — const auto c = static_cast<std::uint64_t>(rhs.low >> 32);
730 Объявляет — const auto d = static_cast<std::uint64_t>(rhs.low & UINT32_MAX);
732 Объявляет — uint128 result { lhs.high * rhs.low + lhs.low * rhs.high + a * c, b * d };
733 Обновляет result операцией += с uint128(a * d) << 32
734 Обновляет result операцией += с uint128(b * c) << 32
735 Возвращает result
```

<a id="sym-1625190"></a>

## boost::charconv::detail::uint128::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 738 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator *=(uint128 v)
```

Границы Ctags · строки 738–742

```
740 Записывает в *this значение *this * v
741 Возвращает *this
```

<a id="sym-1625191"></a>

## boost::charconv::detail::high_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 744 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::high_bit(uint128 v)
```

AST · строки 744–756

```
746 Если (v.high != 0)
748   Возвращает 127 - boost::core::countl_zero(v.high)
750 Иначе
750   Если (v.low != 0)
752     Возвращает 63 - boost::core::countl_zero(v.low)
755 Возвращает 0
```

<a id="sym-1625192"></a>

## boost::charconv::detail::div_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 759 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR void boost::charconv::detail::div_impl(uint128 lhs,uint128 rhs,uint128 & quotient,uint128 & remainder)
```

AST · строки 759–796

```
761 Объявляет — constexpr uint128 one {0, 1};
763 Если (rhs > lhs)
765   Записывает в quotient значение 0U
766   Записывает в remainder значение 0U
768 Иначе
768   Если (lhs == rhs)
770     Записывает в quotient значение 1U
771     Записывает в remainder значение 0U
774 Объявляет — uint128 denom = rhs;
775 Записывает в quotient значение 0U
777 Объявляет — std::int32_t shift = high_bit(lhs) - high_bit(rhs);
778 Если (shift < 0)
780   Записывает в shift значение 32 - shift
782 Обновляет denom операцией <<= с shift
784 Цикл — for (int i = 0; i <= shift; ++i)
786   Обновляет quotient операцией <<= с 1
787   Если (lhs >= denom)
789     Обновляет lhs операцией -= с denom
790     Обновляет quotient операцией |= с one
792   Обновляет denom операцией >>= с 1
795 Записывает в remainder значение lhs
```

<a id="sym-1625193"></a>

## boost::charconv::detail::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 798 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 boost::charconv::detail::operator /(uint128 lhs,uint128 rhs)
```

AST · строки 798–805

```
800 Объявляет — uint128 quotient {0, 0};
801 Объявляет — uint128 remainder {0, 0};
802 Вызывает div_impl(lhs, rhs, quotient, remainder)
804 Возвращает quotient
```

<a id="sym-1625194"></a>

## boost::charconv::detail::uint128::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 807 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator /=(uint128 v)
```

Границы Ctags · строки 807–811

```
809 Записывает в *this значение *this / v
810 Возвращает *this
```

<a id="sym-1625195"></a>

## boost::charconv::detail::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 813 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 boost::charconv::detail::operator %(uint128 lhs,uint128 rhs)
```

AST · строки 813–820

```
815 Объявляет — uint128 quotient {0, 0};
816 Объявляет — uint128 remainder {0, 0};
817 Вызывает div_impl(lhs, rhs, quotient, remainder)
819 Возвращает remainder
```

<a id="sym-1625196"></a>

## boost::charconv::detail::uint128::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 822 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint128 & boost::charconv::detail::uint128::operator %=(uint128 v)
```

Границы Ctags · строки 822–826

```
824 Записывает в *this значение *this % v
825 Возвращает *this
```

<a id="sym-1625197"></a>

## boost::charconv::detail::umul64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 828 · function

```
std::uint64_t boost::charconv::detail::umul64(std::uint32_t x,std::uint32_t y)
```

AST · строки 828–840

```
831 Ветка препроцессора — #if defined(BOOST_CHARCONV_HAS_MSVC_32BIT_INTRINSICS) && !defined(_M_ARM)
833   Возвращает __emulu(x, y)
835   Ветка препроцессора — #else
837     Возвращает x * static_cast<std::uint64_t>(y)
```

<a id="sym-1625198"></a>

## boost::charconv::detail::umul128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 843 · function

```
BOOST_CHARCONV_SAFEBUFFERS uint128 boost::charconv::detail::umul128(std::uint64_t x,std::uint64_t y)
```

AST · строки 843–882

```
845 Ветка препроцессора — #if defined(BOOST_CHARCONV_HAS_INT128)
847   Объявляет — auto result = static_cast<boost::uint128_type>(x) * static_cast<boost::uint128_type>(y);
848   Возвращает {static_cast<std::uint64_t>(result >> 64), static_cast<std::uint64_t>(result)}
851   Ветка препроцессора — #elif defined(BOOST_CHARCONV_HAS_MSVC_64BIT_INTRINSICS) && !defined(_M_ARM64)
853     Объявляет — unsigned long long high;
854     Объявляет — std::uint64_t low = _umul128(x, y, &high);
855     Возвращает {static_cast<std::uint64_t>(high), low}
858     Ветка препроцессора — #elif defined(_M_ARM64) && !defined(__MINGW32__)
860       Объявляет — std::uint64_t high = __umulh(x, y);
861       Объявляет — std::uint64_t low = x * y;
862       Возвращает {high, low}
864       Ветка препроцессора — #else
866         Объявляет — auto a = static_cast<std::uint32_t>(x >> 32);
867         Объявляет — auto b = static_cast<std::uint32_t>(x);
868         Объявляет — auto c = static_cast<std::uint32_t>(y >> 32);
869         Объявляет — auto d = static_cast<std::uint32_t>(y);
871         Объявляет — auto ac = umul64(a, c);
872         Объявляет — auto bc = umul64(b, c);
873         Объявляет — auto ad = umul64(a, d);
874         Объявляет — auto bd = umul64(b, d);
876         Объявляет — auto intermediate = (bd >> 32) + static_cast<std::uint32_t>(ad) + static_cast<std::uint32_t>(bc);
878         Возвращает {ac + (intermediate >> 32) + (ad >> 32) + (bc >> 32), (intermediate << 32) + static_cast<std::uint32_t>(bd)}
```

<a id="sym-1625199"></a>

## boost::charconv::detail::umul128_upper64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 884 · function

```
BOOST_CHARCONV_SAFEBUFFERS std::uint64_t boost::charconv::detail::umul128_upper64(std::uint64_t x,std::uint64_t y)
```

Границы Ctags · строки 884–912

```
886 Ветка препроцессора — #if defined(BOOST_CHARCONV_HAS_INT128)
888   Объявляет — auto result = static_cast<boost::uint128_type>(x) * static_cast<boost::uint128_type>(y);
889   Возвращает static_cast<std::uint64_t>(result >> 64)
891   Ветка препроцессора — #elif defined(BOOST_CHARCONV_HAS_MSVC_64BIT_INTRINSICS)
893     Возвращает __umulh(x, y)
895     Ветка препроцессора — #else
897       Объявляет — auto a = static_cast<std::uint32_t>(x >> 32);
898       Объявляет — auto b = static_cast<std::uint32_t>(x);
899       Объявляет — auto c = static_cast<std::uint32_t>(y >> 32);
900       Объявляет — auto d = static_cast<std::uint32_t>(y);
902       Объявляет — auto ac = umul64(a, c);
903       Объявляет — auto bc = umul64(b, c);
904       Объявляет — auto ad = umul64(a, d);
905       Объявляет — auto bd = umul64(b, d);
907       Объявляет — auto intermediate = (bd >> 32) + static_cast<std::uint32_t>(ad) + static_cast<std::uint32_t>(bc);
909       Возвращает ac + (intermediate >> 32) + (ad >> 32) + (bc >> 32)
```

<a id="sym-1625200"></a>

## boost::charconv::detail::umul192_upper128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 916 · function

```
BOOST_CHARCONV_SAFEBUFFERS uint128 boost::charconv::detail::umul192_upper128(std::uint64_t x,uint128 y)
```

AST · строки 916–921

```
918 Объявляет — auto r = umul128(x, y.high);
919 Обновляет r операцией += с umul128_upper64(x, y.low)
920 Возвращает r
```

<a id="sym-1625201"></a>

## boost::charconv::detail::umul96_upper64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 925 · function

```
std::uint64_t boost::charconv::detail::umul96_upper64(std::uint32_t x,std::uint64_t y)
```

AST · строки 925–942

```
927 Ветка препроцессора — #if defined(BOOST_CHARCONV_HAS_INT128) || defined(BOOST_CHARCONV_HAS_MSVC_64BIT_INTRINSICS)
929   Возвращает umul128_upper64(static_cast<std::uint64_t>(x) << 32, y)
931   Ветка препроцессора — #else
933     Объявляет — auto yh = static_cast<std::uint32_t>(y >> 32);
934     Объявляет — auto yl = static_cast<std::uint32_t>(y);
936     Объявляет — auto xyh = umul64(x, yh);
937     Объявляет — auto xyl = umul64(x, yl);
939     Возвращает xyh + (xyl >> 32)
```

<a id="sym-1625202"></a>

## boost::charconv::detail::umul192_lower128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 946 · function

```
BOOST_CHARCONV_SAFEBUFFERS uint128 boost::charconv::detail::umul192_lower128(std::uint64_t x,uint128 y)
```

AST · строки 946–951

```
948 Объявляет — auto high = x * y.high;
949 Объявляет — auto highlow = umul128(x, y.low);
950 Возвращает {high + highlow.high, highlow.low}
```

<a id="sym-1625203"></a>

## boost::charconv::detail::umul96_lower64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 955 · function

```
std::uint64_t boost::charconv::detail::umul96_lower64(std::uint32_t x,std::uint64_t y)
```

AST · строки 955–958

```
957 Возвращает x * y
```

<a id="sym-1625204"></a>

## std::numeric_limits::boost::charconv::detail::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 992 · function

```
BOOST_ATTRIBUTE_UNUSED  std::numeric_limits::boost::charconv::detail::uint128(min)
```

Границы Ctags · строки 992–992

```
992 Возвращает 0
```

<a id="sym-1625205"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 993 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::lowest()
```

Границы Ctags · строки 993–993

```
993 Возвращает 0
```

<a id="sym-1625206"></a>

## std::numeric_limits::boost::charconv::detail::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 994 · function

```
BOOST_ATTRIBUTE_UNUSED  std::numeric_limits::boost::charconv::detail::uint128(max)
```

Границы Ctags · строки 994–994

```
994 Возвращает {UINT64_MAX, UINT64_MAX}
```

<a id="sym-1625207"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 995 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::epsilon()
```

Границы Ctags · строки 995–995

```
995 Возвращает 0
```

<a id="sym-1625208"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 996 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::round_error()
```

Границы Ctags · строки 996–996

```
996 Возвращает 0
```

<a id="sym-1625209"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 997 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::infinity()
```

Границы Ctags · строки 997–997

```
997 Возвращает 0
```

<a id="sym-1625210"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 998 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::quiet_NaN()
```

Границы Ctags · строки 998–998

```
998 Возвращает 0
```

<a id="sym-1625211"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 999 · function

```
BOOST_ATTRIBUTE_UNUSED boost::charconv::detail::uint128 std::numeric_limits::signaling_NaN()
```

Границы Ctags · строки 999–999

```
999 Возвращает 0
```

<a id="sym-1625212"></a>

## std::numeric_limits::boost::charconv::detail::uint128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/emulated128.hpp, строка 1000 · function

```
BOOST_ATTRIBUTE_UNUSED  std::numeric_limits::boost::charconv::detail::uint128(denorm_min)
```

Границы Ctags · строки 1000–1000

```
1000 Возвращает 0
```

<a id="sym-1625213"></a>

## boost::charconv::detail::print_val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fallback_routines.hpp, строка 25 · function

```
int boost::charconv::detail::print_val(char * first,std::size_t size,char * format,T value)
```

Возвращает результат std::snprintf с аргументами first, size, format, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает std::snprintf(first, size, format, value)
```

<a id="sym-1625214"></a>

## boost::charconv::detail::to_chars_printf_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fallback_routines.hpp, строка 31 · function

```
to_chars_result boost::charconv::detail::to_chars_printf_impl(char * first,char * last,T value,chars_format fmt,int precision)
```

AST · строки 31–103

```
35 Объявляет — char format[14] {};
36 Вызывает std::memcpy(format, "%", 1)
37 Объявляет — std::size_t pos = 1;
40 Если (precision != -1 && fmt != chars_format::fixed)
42   Записывает в format[pos] значение '.'
43   Операция — ++pos
44   Объявляет — const auto unsigned_precision = static_cast<std::uint32_t>(precision);
45   Если (unsigned_precision < 10)
47     Вызывает boost::charconv::detail::print_1_digit(unsigned_precision, format + pos)
48     Операция — ++pos
50   Иначе
50     Если (unsigned_precision < 100)
52       Вызывает boost::charconv::detail::print_2_digits(unsigned_precision, format + pos)
53       Обновляет pos операцией += с 2
55     Иначе
57       Вызывает boost::charconv::detail::to_chars_int(format + pos, format + sizeof(format), precision)
58       Записывает в pos значение std::strlen(format)
61 Иначе
61   Если (fmt == chars_format::fixed)
64     Вызывает std::memcpy(format + pos, ".0", 2)
65     Обновляет pos операцией += с 2
69 Вложенное определение — BOOST_CHARCONV_IF_CONSTEXPR (std::is_same<T, long double>::value)
76 Выбор ветви — switch (fmt)
78   Ветка boost::charconv::chars_format::general
79     Записывает в format[pos] значение 'g'
80     Выходит из ближайшего цикла или switch — break;
82   Ветка boost::charconv::chars_format::scientific
83     Записывает в format[pos] значение 'e'
84     Выходит из ближайшего цикла или switch — break;
86   Ветка boost::charconv::chars_format::fixed
87     Записывает в format[pos] значение 'f'
88     Выходит из ближайшего цикла или switch — break;
90   Ветка boost::charconv::chars_format::hex
91     Записывает в format[pos] значение 'a'
92     Выходит из ближайшего цикла или switch — break;
95 Объявляет — const auto rv = print_val(first, static_cast<std::size_t>(last - first), format, value);
97 Если (rv <= 0)
99   Возвращает {last, static_cast<std::errc>(errno)}
102 Возвращает {first + rv, std::errc()}
```

<a id="sym-1625215"></a>

## boost::charconv::detail::convert_string_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fallback_routines.hpp, строка 125 · function

```
void boost::charconv::detail::convert_string_locale(char * buffer)
```

AST · строки 125–136

```
127 Объявляет — const auto locale_decimal_point = *std::localeconv()->decimal_point;
128 Если (locale_decimal_point != '.')
130   Объявляет — auto p = std::strchr(buffer, '.');
131   Если (p != nullptr)
133     Записывает в *p значение locale_decimal_point
```

<a id="sym-1625216"></a>

## boost::charconv::detail::from_chars_strtod_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fallback_routines.hpp, строка 139 · function

```
from_chars_result boost::charconv::detail::from_chars_strtod_impl(const char * first,const char * last,T & value,char * buffer)
```

AST с фрагментами · строки 139–207

```
146 Вызывает std::memcpy(buffer, first, static_cast<std::size_t>(last - first))
147 Записывает в buffer[last - first] значение '\0'
148 Вызывает convert_string_locale(buffer)
150 Объявляет — char* str_end;
151 Объявляет — T return_value {};
152 Объявляет — from_chars_result r {nullptr, std::errc()};
154 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<T, float>::value)
167 Вложенное определение — else BOOST_IF_CONSTEXPR (std::is_same<T, double>::value)
180 Вложенное определение — else BOOST_IF_CONSTEXPR (std::is_same<T, long double>::value)
195 Если (return_value == 0 && str_end == last)
197   Записывает в r значение {first, std::errc::result_out_of_range}
200 Если (r)
202   Записывает в value значение return_value
203   Записывает в r значение {first + (str_end - buffer), std::errc()}
206 Возвращает r
```

<a id="sym-1625217"></a>

## boost::charconv::detail::from_chars_strtod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fallback_routines.hpp, строка 210 · function

```
from_chars_result boost::charconv::detail::from_chars_strtod(const char * first,const char * last,T & value)
```

AST · строки 210–231

```
212 Если (last - first < 1024)
214   Объявляет — char buffer[1024];
215   Возвращает from_chars_strtod_impl(first, last, value, buffer)
221 Объявляет — char* buffer = static_cast<char*>(std::malloc(static_cast<std::size_t>(last - first + 1)));
222 Если (buffer == nullptr)
224   Возвращает {first, std::errc::not_enough_memory}
227 Объявляет — auto r = from_chars_strtod_impl(first, last, value, buffer);
228 Вызывает std::free(buffer)
230 Возвращает r
```

<a id="sym-1625218"></a>

## boost::charconv::detail::fast_float::is_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 22 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::is_integer(UC c)
```

AST · строки 22–24

```
23 Возвращает !(c > UC('9') || c < UC('0'))
```

<a id="sym-1625219"></a>

## boost::charconv::detail::fast_float::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 26 · function

```
BOOST_FORCEINLINE uint64_t boost::charconv::detail::fast_float::byteswap(uint64_t val)
```

AST · строки 26–35

```
27 Возвращает (val & 0xFF00000000000000) >> 56 | (val & 0x00FF000000000000) >> 40 | (val & 0x0000FF0000000000) >> 24 | (val & 0x000000FF00000000) >> 8 | (val & 0x00000000FF000000) << 8 | (val & 0x0000000000FF0000) << 24 | (val & 0x000000000000FF00) << 40 | (val & 0x00000000000000FF) << 56
```

<a id="sym-1625220"></a>

## boost::charconv::detail::fast_float::read_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 38 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::read_u64(const char * chars)
```

AST · строки 38–54

```
39 Если (cpp20_and_in_constexpr())
40   Объявляет — uint64_t val = 0;
41   Цикл — for(int i = 0; i < 8; ++i)
42     Обновляет val операцией |= с uint64_t(*chars) << (i*8)
43     Операция — ++chars
45   Возвращает val
47 Объявляет — uint64_t val;
48 Вызывает ::memcpy(&val, chars, sizeof(uint64_t))
49 Ветка препроцессора — #if BOOST_CHARCONV_FASTFLOAT_IS_BIG_ENDIAN == 1
51   Записывает в val значение byteswap(val)
53 Возвращает val
```

<a id="sym-1625221"></a>

## boost::charconv::detail::fast_float::write_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 57 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::write_u64(uint8_t * chars,uint64_t val)
```

AST · строки 57–71

```
58 Если (cpp20_and_in_constexpr())
59   Цикл — for(int i = 0; i < 8; ++i)
60     Записывает в *chars значение uint8_t(val)
61     Обновляет val операцией >>= с 8
62     Операция — ++chars
64   Завершает вызов без значения
66 Ветка препроцессора — #if BOOST_CHARCONV_FASTFLOAT_IS_BIG_ENDIAN == 1
68   Записывает в val значение byteswap(val)
70 Вызывает ::memcpy(chars, &val, sizeof(uint64_t))
```

<a id="sym-1625222"></a>

## boost::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 75 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 uint32_t boost::charconv::detail::fast_float::parse_eight_digits_unrolled(uint64_t val)
```

AST · строки 75–83

```
76 Объявляет — constexpr uint64_t mask = 0x000000FF000000FF;
77 Объявляет — constexpr uint64_t mul1 = 0x000F424000000064;
78 Объявляет — constexpr uint64_t mul2 = 0x0000271000000001;
79 Обновляет val операцией -= с 0x3030303030303030
80 Записывает в val значение (val * 10) + (val >> 8)
81 Записывает в val значение (((val & mask) * mul1) + (((val >> 16) & mask) * mul2)) >> 32
82 Возвращает uint32_t(val)
```

<a id="sym-1625223"></a>

## boost::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 86 · function

```
BOOST_FORCEINLINE uint32_t boost::charconv::detail::fast_float::parse_eight_digits_unrolled(const char16_t *)
```

AST · строки 86–88

```
87 Возвращает 0
```

<a id="sym-1625224"></a>

## boost::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 91 · function

```
BOOST_FORCEINLINE uint32_t boost::charconv::detail::fast_float::parse_eight_digits_unrolled(const char32_t *)
```

AST · строки 91–93

```
92 Возвращает 0
```

<a id="sym-1625225"></a>

## boost::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 96 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint32_t boost::charconv::detail::fast_float::parse_eight_digits_unrolled(const char * chars)
```

AST · строки 96–98

```
97 Возвращает parse_eight_digits_unrolled(read_u64(chars))
```

<a id="sym-1625226"></a>

## boost::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 101 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::is_made_of_eight_digits_fast(uint64_t val)
```

AST · строки 101–103

```
102 Возвращает !((((val + 0x4646464646464646) | (val - 0x3030303030303030)) & 0x8080808080808080))
```

<a id="sym-1625227"></a>

## boost::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 106 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char16_t *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–108

```
107 Возвращает false
```

<a id="sym-1625228"></a>

## boost::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 111 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char32_t *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–113

```
112 Возвращает false
```

<a id="sym-1625229"></a>

## boost::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 116 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char * chars)
```

AST · строки 116–118

```
117 Возвращает is_made_of_eight_digits_fast(read_u64(chars))
```

<a id="sym-1625230"></a>

## boost::charconv::detail::fast_float::parse_number_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/ascii_number.hpp, строка 138 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 parsed_number_string_t<UC> boost::charconv::detail::fast_float::parse_number_string(UC const * p,UC const * pend,parse_options_t<UC> options)
```

AST с фрагментами · строки 138–284

```
139 Объявляет — chars_format const fmt = options.format;
140 Объявляет — UC const decimal_point = options.decimal_point;
142 Объявляет — parsed_number_string_t<UC> answer;
143 Записывает в answer.valid значение false
144 Записывает в answer.too_many_digits значение false
145 Записывает в answer.negative значение (*p == UC('-'))
146 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_ALLOWS_LEADING_PLUS // disabled by default
147   Если ((*p == UC('-')) || (*p == UC('+')))
149     Если (*p == UC('-'))
152       Операция — ++p
153       Если (p == pend)
154         Возвращает answer
156       Если (!is_integer(*p) && (*p != decimal_point))
157         Возвращает answer
160   Объявляет — UC const * const start_digits = p;
162   Объявляет — uint64_t i = 0;
164   Цикл с условием — while ((p != pend) && is_integer(*p))
167     Записывает в i значение 10 * i + uint64_t(*p - UC('0'))
169     Операция — ++p
171   Объявляет — UC const * const end_of_integer_part = p;
172   Объявляет — int64_t digit_count = int64_t(end_of_integer_part - start_digits);
173   Записывает в answer.integer значение span<const UC>(start_digits, size_t(digit_count))
174   Объявляет — int64_t exponent = 0;
175   Если ((p != pend) && (*p == decimal_point))
176     Операция — ++p
177     Объявляет — UC const * before = p;
180     Если (std::is_same<UC,char>::value)
181       Цикл с условием — while ((std::distance(p, pend) >= 8) && is_made_of_eight_digits_fast(p))
182         Записывает в i значение i * 100000000 + parse_eight_digits_unrolled(p)
183         Обновляет p операцией += с 8
186     Цикл с условием — while ((p != pend) && is_integer(*p))
187       Объявляет — uint8_t digit = uint8_t(*p - UC('0'));
188       Операция — ++p
189       Записывает в i значение i * 10 + digit
191     Записывает в exponent значение before - p
192     Записывает в answer.fraction значение span<const UC>(before, size_t(p - before))
193     Обновляет digit_count операцией -= с exponent
196   Если (digit_count == 0)
197     Возвращает answer
199   Объявляет — int64_t exp_number = 0;
200   Если ((static_cast<unsigned>(fmt) & static_cast<unsigned>(chars_format::scientific)) && (p != pend) && ((UC('e') == *p) || (UC('E') == *p)))
201     Объявляет — UC const * location_of_e = p;
202     Операция — ++p
203     Объявляет — bool neg_exp = false;
204     Если ((p != pend) && (UC('-') == *p))
205       Записывает в neg_exp значение true
206       Операция — ++p
207     Иначе
207       Если ((p != pend) && (UC('+') == *p))
208         Операция — ++p
210     Если ((p == pend) || !is_integer(*p))
211       Если (!(static_cast<unsigned>(fmt) & static_cast<unsigned>(chars_format::fixed)))
213         Возвращает answer
216       Записывает в p значение location_of_e
217     Иначе
218       Цикл с условием — while ((p != pend) && is_integer(*p))
219         Объявляет — uint8_t digit = uint8_t(*p - UC('0'));
220         Если (exp_number < 0x10000000)
221           Записывает в exp_number значение 10 * exp_number + digit
223         Операция — ++p
225       Если (neg_exp)
225         Записывает в exp_number значение - exp_number
226       Обновляет exponent операцией += с exp_number
228   Иначе
230     Если ((static_cast<unsigned>(fmt) & static_cast<unsigned>(chars_format::scientific)) && !(static_cast<unsigned>(fmt) & static_cast<unsigned>(chars_format::fixed)))
233       Возвращает answer
236   Записывает в answer.lastmatch значение p
237   Записывает в answer.valid значение true
244   Если (digit_count > 19)
249     Объявляет — UC const * start = start_digits;
250     Цикл с условием — while ((start != pend) && (*start == UC('0') || *start == decimal_point))
251       Если (*start == UC('0'))
251         Операция — digit_count --
252       Операция — start++
254     Если (digit_count > 19)
255       Записывает в answer.too_many_digits значение true
259       Записывает в i значение 0
260       Записывает в p значение answer.integer.ptr
261       Объявляет — UC const * int_end = p + answer.integer.len();
262       Объявляет — constexpr uint64_t minimal_nineteen_digit_integer{1000000000000000000};
263       Цикл с условием — while((i < minimal_nineteen_digit_integer) && (p != int_end))
264         Записывает в i значение i * 10 + uint64_t(*p - UC('0'))
265         Операция — ++p
267       Если (i >= minimal_nineteen_digit_integer)
268         Записывает в exponent значение end_of_integer_part - p + exp_number
269       Иначе
270         Записывает в p значение answer.fraction.ptr
271         Объявляет — UC const * frac_end = p + answer.fraction.len();
272         Цикл с условием — while((i < minimal_nineteen_digit_integer) && (p != frac_end))
273           Записывает в i значение i * 10 + uint64_t(*p - UC('0'))
274           Операция — ++p
276         Записывает в exponent значение answer.fraction.ptr - p + exp_number
281   Записывает в answer.exponent значение exponent
282   Записывает в answer.mantissa значение i
283   Возвращает answer
```

<a id="sym-1625231"></a>

## boost::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 52 · prototype

```
boost::charconv::detail::fast_float::stackvec::stackvec()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625232"></a>

## boost::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 53 · prototype

```
boost::charconv::detail::fast_float::stackvec::stackvec(const stackvec &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625233"></a>

## boost::charconv::detail::fast_float::stackvec::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 54 · prototype

```
stackvec & boost::charconv::detail::fast_float::stackvec::operator =(const stackvec &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1625234"></a>

## boost::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 55 · prototype

```
boost::charconv::detail::fast_float::stackvec::stackvec(stackvec &&)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625235"></a>

## boost::charconv::detail::fast_float::stackvec::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 56 · prototype

```
stackvec & boost::charconv::detail::fast_float::stackvec::operator =(stackvec && other)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1625236"></a>

## boost::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 59 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 boost::charconv::detail::fast_float::stackvec::stackvec(limb_span s)
```

AST · строки 59–61

```
60 Вызывает BOOST_CHARCONV_FASTFLOAT_ASSERT(try_extend(s))
```

<a id="sym-1625237"></a>

## boost::charconv::detail::fast_float::stackvec::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 63 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 limb & boost::charconv::detail::fast_float::stackvec::operator [](size_t index)
```

Границы Ctags · строки 63–66

```
64 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(index < length)
65 Возвращает data[index]
```

<a id="sym-1625238"></a>

## boost::charconv::detail::fast_float::stackvec::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 67 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 const limb & boost::charconv::detail::fast_float::stackvec::operator [](size_t index) const
```

Границы Ctags · строки 67–70

```
68 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(index < length)
69 Возвращает data[index]
```

<a id="sym-1625239"></a>

## boost::charconv::detail::fast_float::stackvec::rindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 72 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 const limb & boost::charconv::detail::fast_float::stackvec::rindex(size_t index) const
```

Границы Ctags · строки 72–76

```
73 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(index < length)
74 Объявляет — size_t rindex = length - index - 1;
75 Возвращает data[rindex]
```

<a id="sym-1625240"></a>

## boost::charconv::detail::fast_float::stackvec::set_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 79 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::stackvec::set_len(size_t len)
```

AST · строки 79–81

```
80 Записывает в length значение uint16_t(len)
```

<a id="sym-1625241"></a>

## boost::charconv::detail::fast_float::stackvec::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 82 · function

```
size_t boost::charconv::detail::fast_float::stackvec::len() const
```

AST · строки 82–84

```
83 Возвращает length
```

<a id="sym-1625242"></a>

## boost::charconv::detail::fast_float::stackvec::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 85 · function

```
bool boost::charconv::detail::fast_float::stackvec::is_empty() const
```

Результат определяет оператор == для левого операнда length и правого операнда 0.

AST · строки 85–87

```
86 Возвращает length == 0
```

<a id="sym-1625243"></a>

## boost::charconv::detail::fast_float::stackvec::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 88 · function

```
size_t boost::charconv::detail::fast_float::stackvec::capacity() const
```

AST · строки 88–90

```
89 Возвращает size
```

<a id="sym-1625244"></a>

## boost::charconv::detail::fast_float::stackvec::push_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 92 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::stackvec::push_unchecked(limb value)
```

AST · строки 92–95

```
93 Записывает в data[length] значение value
94 Операция — length++
```

<a id="sym-1625245"></a>

## boost::charconv::detail::fast_float::stackvec::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 97 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 bool boost::charconv::detail::fast_float::stackvec::try_push(limb value)
```

AST · строки 97–104

```
98 Если (len() < capacity())
99   Вызывает push_unchecked(value)
100   Возвращает true
101 Иначе
102   Возвращает false
```

<a id="sym-1625246"></a>

## boost::charconv::detail::fast_float::stackvec::extend_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 106 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::stackvec::extend_unchecked(limb_span s)
```

AST · строки 106–110

```
107 Объявляет — limb* ptr = data + length;
108 Вызывает std::copy_n(s.ptr, s.len(), ptr)
109 Вызывает set_len(len() + s.len())
```

<a id="sym-1625247"></a>

## boost::charconv::detail::fast_float::stackvec::try_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 112 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::stackvec::try_extend(limb_span s)
```

AST · строки 112–119

```
113 Если (len() + s.len() <= capacity())
114   Вызывает extend_unchecked(s)
115   Возвращает true
116 Иначе
117   Возвращает false
```

<a id="sym-1625248"></a>

## boost::charconv::detail::fast_float::stackvec::resize_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 124 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::stackvec::resize_unchecked(size_t new_len,limb value)
```

AST · строки 124–134

```
125 Если (new_len > len())
126   Объявляет — size_t count = new_len - len();
127   Объявляет — limb* first = data + len();
128   Объявляет — limb* last = first + count;
129   Вызывает ::std::fill(first, last, value)
130   Вызывает set_len(new_len)
131 Иначе
132   Вызывает set_len(new_len)
```

<a id="sym-1625249"></a>

## boost::charconv::detail::fast_float::stackvec::try_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 136 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::stackvec::try_resize(size_t new_len,limb value)
```

AST · строки 136–143

```
137 Если (new_len > capacity())
138   Возвращает false
139 Иначе
140   Вызывает resize_unchecked(new_len, value)
141   Возвращает true
```

<a id="sym-1625250"></a>

## boost::charconv::detail::fast_float::stackvec::nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 147 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 bool boost::charconv::detail::fast_float::stackvec::nonzero(size_t index) const
```

AST · строки 147–155

```
148 Цикл с условием — while (index < len())
149   Если (rindex(index) != 0)
150     Возвращает true
152   Операция — index++
154 Возвращает false
```

<a id="sym-1625251"></a>

## boost::charconv::detail::fast_float::stackvec::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 157 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::stackvec::normalize()
```

AST · строки 157–161

```
158 Цикл с условием — while (len() > 0 && rindex(0) == 0)
159   Операция — length--
```

<a id="sym-1625252"></a>

## boost::charconv::detail::fast_float::empty_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 165 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 uint64_t boost::charconv::detail::fast_float::empty_hi64(bool & truncated)
```

AST · строки 165–168

```
166 Записывает в truncated значение false
167 Возвращает 0
```

<a id="sym-1625253"></a>

## boost::charconv::detail::fast_float::uint64_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 171 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::uint64_hi64(uint64_t r0,bool & truncated)
```

AST · строки 171–175

```
172 Записывает в truncated значение false
173 Объявляет — int shl = leading_zeroes(r0);
174 Возвращает r0 << shl
```

<a id="sym-1625254"></a>

## boost::charconv::detail::fast_float::uint64_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 178 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::uint64_hi64(uint64_t r0,uint64_t r1,bool & truncated)
```

AST · строки 178–188

```
179 Объявляет — int shl = leading_zeroes(r0);
180 Если (shl == 0)
181   Записывает в truncated значение r1 != 0
182   Возвращает r0
183 Иначе
184   Объявляет — int shr = 64 - shl;
185   Записывает в truncated значение (r1 << shl) != 0
186   Возвращает (r0 << shl) | (r1 >> shr)
```

<a id="sym-1625255"></a>

## boost::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 191 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::uint32_hi64(uint32_t r0,bool & truncated)
```

Возвращает результат uint64_hi64 с аргументами r0, truncated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает uint64_hi64(r0, truncated)
```

<a id="sym-1625256"></a>

## boost::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 196 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::uint32_hi64(uint32_t r0,uint32_t r1,bool & truncated)
```

AST · строки 196–200

```
197 Объявляет — uint64_t x0 = r0;
198 Объявляет — uint64_t x1 = r1;
199 Возвращает uint64_hi64((x0 << 32) | x1, truncated)
```

<a id="sym-1625257"></a>

## boost::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 203 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::uint32_hi64(uint32_t r0,uint32_t r1,uint32_t r2,bool & truncated)
```

AST · строки 203–208

```
204 Объявляет — uint64_t x0 = r0;
205 Объявляет — uint64_t x1 = r1;
206 Объявляет — uint64_t x2 = r2;
207 Возвращает uint64_hi64(x0, (x1 << 32) | x2, truncated)
```

<a id="sym-1625258"></a>

## boost::charconv::detail::fast_float::scalar_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 215 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 limb boost::charconv::detail::fast_float::scalar_add(limb x,limb y,bool & overflow)
```

AST · строки 215–231

```
216 Объявляет — limb z;
218 Ветка препроцессора — #if defined(__has_builtin)
219   Ветка препроцессора — #if __has_builtin(__builtin_add_overflow)
220     Если (!cpp20_and_in_constexpr())
221       Записывает в overflow значение __builtin_add_overflow(x, y, &z)
222       Возвращает z
228 Записывает в z значение x + y
229 Записывает в overflow значение z < x
230 Возвращает z
```

<a id="sym-1625259"></a>

## boost::charconv::detail::fast_float::scalar_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 235 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 limb boost::charconv::detail::fast_float::scalar_mul(limb x,limb y,limb & carry)
```

AST · строки 235–257

```
236 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
237   Ветка препроцессора — #if defined(__SIZEOF_INT128__)
239     Объявляет — __uint128_t z = __uint128_t(x) * __uint128_t(y) + __uint128_t(carry);
240     Записывает в carry значение limb(z >> limb_bits)
241     Возвращает limb(z)
242     Ветка препроцессора — #else
245       Объявляет — value128 z = full_multiplication(x, y);
246       Объявляет — bool overflow;
247       Записывает в z.low значение scalar_add(z.low, carry, overflow)
248       Обновляет z.high операцией += с uint64_t(overflow)
249       Записывает в carry значение z.high
250       Возвращает z.low
252   Ветка препроцессора — #else
253     Объявляет — uint64_t z = uint64_t(x) * uint64_t(y) + uint64_t(carry);
254     Записывает в carry значение limb(z >> limb_bits)
255     Возвращает limb(z)
```

<a id="sym-1625260"></a>

## boost::charconv::detail::fast_float::small_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 263 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::small_add_from(stackvec<size> & vec,limb y,size_t start)
```

AST · строки 263–276

```
264 Объявляет — size_t index = start;
265 Объявляет — limb carry = y;
266 Объявляет — bool overflow;
267 Цикл с условием — while (carry != 0 && index < vec.len())
268   Записывает в vec[index] значение scalar_add(vec[index], carry, overflow)
269   Записывает в carry значение limb(overflow)
270   Обновляет index операцией += с 1
272 Если (carry != 0)
273   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(vec.try_push(carry))
275 Возвращает true
```

<a id="sym-1625261"></a>

## boost::charconv::detail::fast_float::small_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 281 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::small_add(stackvec<size> & vec,limb y)
```

Возвращает результат small_add_from с аргументами vec, y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает small_add_from(vec, y, 0)
```

<a id="sym-1625262"></a>

## boost::charconv::detail::fast_float::small_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 288 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::small_mul(stackvec<size> & vec,limb y)
```

AST · строки 288–297

```
289 Объявляет — limb carry = 0;
290 Цикл — for (size_t index = 0; index < vec.len(); index++)
291   Записывает в vec[index] значение scalar_mul(vec[index], y, carry)
293 Если (carry != 0)
294   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(vec.try_push(carry))
296 Возвращает true
```

<a id="sym-1625263"></a>

## boost::charconv::detail::fast_float::large_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 303 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::large_add_from(stackvec<size> & x,limb_span y,size_t start)
```

AST · строки 303–329

```
306 Если (x.len() < start || y.len() > x.len() - start)
307   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(x.try_resize(y.len() + start, 0))
310 Объявляет — bool carry = false;
311 Цикл — for (size_t index = 0; index < y.len(); index++)
312   Объявляет — limb xi = x[index + start];
313   Объявляет — limb yi = y[index];
314   Объявляет — bool c1 = false;
315   Объявляет — bool c2 = false;
316   Записывает в xi значение scalar_add(xi, yi, c1)
317   Если (carry)
318     Записывает в xi значение scalar_add(xi, 1, c2)
320   Записывает в x[index + start] значение xi
321   Записывает в carry значение c1 | c2
325 Если (carry)
326   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(small_add_from(x, 1, y.len() + start))
328 Возвращает true
```

<a id="sym-1625264"></a>

## boost::charconv::detail::fast_float::large_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 334 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::large_add_from(stackvec<size> & x,limb_span y)
```

Возвращает результат large_add_from с аргументами x, y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–336

```
335 Возвращает large_add_from(x, y, 0)
```

<a id="sym-1625265"></a>

## boost::charconv::detail::fast_float::long_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 341 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::long_mul(stackvec<size> & x,limb_span y)
```

AST · строки 341–365

```
342 Объявляет — limb_span xs = limb_span(x.data, x.len());
343 Объявляет — stackvec<size> z(xs);
344 Объявляет — limb_span zs = limb_span(z.data, z.len());
346 Если (y.len() != 0)
347   Объявляет — limb y0 = y[0];
348   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(small_mul(x, y0))
349   Цикл — for (size_t index = 1; index < y.len(); index++)
350     Объявляет — limb yi = y[index];
351     Объявляет — stackvec<size> zi;
352     Если (yi != 0)
354       Вызывает zi.set_len(0)
355       Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(zi.try_extend(zs))
356       Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(small_mul(zi, yi))
357       Объявляет — limb_span zis = limb_span(zi.data, zi.len());
358       Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(large_add_from(x, zis, index))
363 Вызывает x.normalize()
364 Возвращает true
```

<a id="sym-1625266"></a>

## boost::charconv::detail::fast_float::large_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 370 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::large_mul(stackvec<size> & x,limb_span y)
```

AST · строки 370–377

```
371 Если (y.len() == 1)
372   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(small_mul(x, y[0]))
373 Иначе
374   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(long_mul(x, y))
376 Возвращает true
```

<a id="sym-1625267"></a>

## boost::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 418 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 boost::charconv::detail::fast_float::bigint::bigint()
```

Границы Ctags · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1625268"></a>

## boost::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 419 · prototype

```
boost::charconv::detail::fast_float::bigint::bigint(const bigint &)
```

Явное объявление · строки 419–419

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625269"></a>

## boost::charconv::detail::fast_float::bigint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 420 · prototype

```
bigint & boost::charconv::detail::fast_float::bigint::operator =(const bigint &)
```

Явное объявление · строки 420–420

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1625270"></a>

## boost::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 421 · prototype

```
boost::charconv::detail::fast_float::bigint::bigint(bigint &&)
```

Явное объявление · строки 421–421

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625271"></a>

## boost::charconv::detail::fast_float::bigint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 422 · prototype

```
bigint & boost::charconv::detail::fast_float::bigint::operator =(bigint && other)
```

Явное объявление · строки 422–422

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1625272"></a>

## boost::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 424 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 boost::charconv::detail::fast_float::bigint::bigint(uint64_t value)
```

Границы Ctags · строки 424–432

```
425 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
426   Вызывает vec.push_unchecked(value)
427   Ветка препроцессора — #else
428     Вызывает vec.push_unchecked(uint32_t(value))
429     Вызывает vec.push_unchecked(uint32_t(value >> 32))
431 Вызывает vec.normalize()
```

<a id="sym-1625273"></a>

## boost::charconv::detail::fast_float::bigint::hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 436 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 uint64_t boost::charconv::detail::fast_float::bigint::hi64(bool & truncated) const
```

AST · строки 436–460

```
437 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
438   Если (vec.len() == 0)
439     Возвращает empty_hi64(truncated)
440   Иначе
440     Если (vec.len() == 1)
441       Возвращает uint64_hi64(vec.rindex(0), truncated)
442     Иначе
443       Объявляет — uint64_t result = uint64_hi64(vec.rindex(0), vec.rindex(1), truncated);
444       Обновляет truncated операцией |= с vec.nonzero(2)
445       Возвращает result
447   Ветка препроцессора — #else
448     Если (vec.len() == 0)
449       Возвращает empty_hi64(truncated)
450     Иначе
450       Если (vec.len() == 1)
451         Возвращает uint32_hi64(vec.rindex(0), truncated)
452       Иначе
452         Если (vec.len() == 2)
453           Возвращает uint32_hi64(vec.rindex(0), vec.rindex(1), truncated)
454         Иначе
455           Объявляет — uint64_t result = uint32_hi64(vec.rindex(0), vec.rindex(1), vec.rindex(2), truncated);
456           Обновляет truncated операцией |= с vec.nonzero(3)
457           Возвращает result
```

<a id="sym-1625274"></a>

## boost::charconv::detail::fast_float::bigint::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 468 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 int boost::charconv::detail::fast_float::bigint::compare(const bigint & other) const
```

AST · строки 468–485

```
469 Если (vec.len() > other.vec.len())
470   Возвращает 1
471 Иначе
471   Если (vec.len() < other.vec.len())
472     Возвращает -1
473   Иначе
474     Цикл — for (size_t index = vec.len(); index > 0; index--)
475       Объявляет — limb xi = vec[index - 1];
476       Объявляет — limb yi = other.vec[index - 1];
477       Если (xi > yi)
478         Возвращает 1
479       Иначе
479         Если (xi < yi)
480           Возвращает -1
483     Возвращает 0
```

<a id="sym-1625275"></a>

## boost::charconv::detail::fast_float::bigint::shl_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 489 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::shl_bits(size_t n)
```

AST · строки 489–512

```
495 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(n != 0)
496 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(n < sizeof(limb) * 8)
498 Объявляет — size_t shl = n;
499 Объявляет — size_t shr = limb_bits - shl;
500 Объявляет — limb prev = 0;
501 Цикл — for (size_t index = 0; index < vec.len(); index++)
502   Объявляет — limb xi = vec[index];
503   Записывает в vec[index] значение (xi << shl) | (prev >> shr)
504   Записывает в prev значение xi
507 Объявляет — limb carry = prev >> shr;
508 Если (carry != 0)
509   Возвращает vec.try_push(carry)
511 Возвращает true
```

<a id="sym-1625276"></a>

## boost::charconv::detail::fast_float::bigint::shl_limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 515 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::shl_limbs(size_t n)
```

AST · строки 515–533

```
516 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(n != 0)
517 Если (n + vec.len() > vec.capacity())
518   Возвращает false
519 Иначе
519   Если (!vec.is_empty())
521     Объявляет — limb* dst = vec.data + n;
522     Объявляет — const limb* src = vec.data;
523     Вызывает std::copy_backward(src, src + vec.len(), dst + vec.len())
525     Объявляет — limb* first = vec.data;
526     Объявляет — limb* last = first + n;
527     Вызывает ::std::fill(first, last, 0)
528     Вызывает vec.set_len(n + vec.len())
529     Возвращает true
530   Иначе
531     Возвращает true
```

<a id="sym-1625277"></a>

## boost::charconv::detail::fast_float::bigint::shl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 536 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::shl(size_t n)
```

AST · строки 536–546

```
537 Объявляет — size_t rem = n % limb_bits;
538 Объявляет — size_t div = n / limb_bits;
539 Если (rem != 0)
540   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(shl_bits(rem))
542 Если (div != 0)
543   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(shl_limbs(div))
545 Возвращает true
```

<a id="sym-1625278"></a>

## boost::charconv::detail::fast_float::bigint::ctlz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 549 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 int boost::charconv::detail::fast_float::bigint::ctlz() const
```

AST · строки 549–561

```
550 Если (vec.is_empty())
551   Возвращает 0
552 Иначе
553   Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
554     Возвращает leading_zeroes(vec.rindex(0))
555     Ветка препроцессора — #else
557       Объявляет — uint64_t r0 = vec.rindex(0);
558       Возвращает leading_zeroes(r0 << 32)
```

<a id="sym-1625279"></a>

## boost::charconv::detail::fast_float::bigint::bit_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 564 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 int boost::charconv::detail::fast_float::bigint::bit_length() const
```

AST · строки 564–567

```
565 Объявляет — int lz = ctlz();
566 Возвращает int(limb_bits * vec.len()) - lz
```

<a id="sym-1625280"></a>

## boost::charconv::detail::fast_float::bigint::mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 569 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::mul(limb y)
```

Возвращает результат small_mul с аргументами vec, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–571

```
570 Возвращает small_mul(vec, y)
```

<a id="sym-1625281"></a>

## boost::charconv::detail::fast_float::bigint::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 573 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::add(limb y)
```

Возвращает результат small_add с аргументами vec, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–575

```
574 Возвращает small_add(vec, y)
```

<a id="sym-1625282"></a>

## boost::charconv::detail::fast_float::bigint::pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 578 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::pow2(uint32_t exp)
```

Возвращает результат shl с аргументами exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–580

```
579 Возвращает shl(exp)
```

<a id="sym-1625283"></a>

## boost::charconv::detail::fast_float::bigint::pow5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 583 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::pow5(uint32_t exp)
```

AST · строки 583–612

```
585 Объявляет — constexpr size_t large_length = sizeof(large_power_of_5) / sizeof(limb);
586 Объявляет — limb_span large = limb_span(large_power_of_5, large_length);
587 Цикл с условием — while (exp >= large_step)
588   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(large_mul(vec, large))
589   Обновляет exp операцией -= с large_step
591 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
592   Объявляет — constexpr uint32_t small_step = 27;
593   Объявляет — constexpr limb max_native = 7450580596923828125UL;
594   Ветка препроцессора — #else
595     Объявляет — constexpr uint32_t small_step = 13;
596     Объявляет — constexpr limb max_native = 1220703125U;
598 Цикл с условием — while (exp >= small_step)
599   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(small_mul(vec, max_native))
600   Обновляет exp операцией -= с small_step
602 Если (exp != 0)
606   Вызывает BOOST_CHARCONV_FASTFLOAT_TRY( small_mul(vec, limb(((void)small_power_of_5[0], small_power_of_5[exp]))) )
611 Возвращает true
```

<a id="sym-1625284"></a>

## boost::charconv::detail::fast_float::bigint::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/bigint.hpp, строка 615 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::bigint::pow10(uint32_t exp)
```

AST · строки 615–618

```
616 Вызывает BOOST_CHARCONV_FASTFLOAT_TRY(pow5(exp))
617 Возвращает pow2(exp)
```

<a id="sym-1625285"></a>

## boost::charconv::detail::fast_float::compute_product_approximation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/decimal_to_binary.hpp, строка 28 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 value128 boost::charconv::detail::fast_float::compute_product_approximation(int64_t q,uint64_t w)
```

AST · строки 28–47

```
29 Объявляет — const int index = 2 * int(q - powers::smallest_power_of_five);
33 Объявляет — value128 firstproduct = full_multiplication(w, powers::power_of_five_128[index]);
34 Операция — static_assert((bit_precision >= 0) && (bit_precision <= 64), " precision should  be in (0,64]");
35 Объявляет — constexpr uint64_t precision_mask = (bit_precision < 64) ? (uint64_t(0xFFFFFFFFFFFFFFFF) >> bit_precision) : uint64_t(0xFFFFFFFFFFFFFFFF);
38 Если ((firstproduct.high & precision_mask) == precision_mask)
40   Объявляет — value128 secondproduct = full_multiplication(w, powers::power_of_five_128[index + 1]);
41   Обновляет firstproduct.low операцией += с secondproduct.high
42   Если (secondproduct.high > firstproduct.low)
43     Операция — firstproduct.high++
46 Возвращает firstproduct
```

<a id="sym-1625286"></a>

## boost::charconv::detail::fast_float::detail::power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/decimal_to_binary.hpp, строка 65 · function

```
BOOST_FORCEINLINE int32_t boost::charconv::detail::fast_float::detail::power(int32_t q)
```

AST · строки 65–67

```
66 Возвращает (((152170 + 65536) * q) >> 16) + 63
```

<a id="sym-1625287"></a>

## boost::charconv::detail::fast_float::compute_error_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/decimal_to_binary.hpp, строка 74 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 adjusted_mantissa boost::charconv::detail::fast_float::compute_error_scaled(int64_t q,uint64_t w,int lz)
```

AST · строки 74–81

```
75 Объявляет — int hilz = int(w >> 63) ^ 1;
76 Объявляет — adjusted_mantissa answer;
77 Записывает в answer.mantissa значение w << hilz
78 Объявляет — int bias = binary::mantissa_explicit_bits() - binary::minimum_exponent();
79 Записывает в answer.power2 значение int32_t(detail::power(int32_t(q)) + bias - hilz - lz - 62 + invalid_am_bias)
80 Возвращает answer
```

<a id="sym-1625288"></a>

## boost::charconv::detail::fast_float::compute_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/decimal_to_binary.hpp, строка 87 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::compute_error(int64_t q,uint64_t w)
```

AST · строки 87–92

```
88 Объявляет — int lz = leading_zeroes(w);
89 Обновляет w операцией <<= с lz
90 Объявляет — value128 product = compute_product_approximation<binary::mantissa_explicit_bits() + 3>(q, w);
91 Возвращает compute_error_scaled<binary>(q, product.high, lz)
```

<a id="sym-1625289"></a>

## boost::charconv::detail::fast_float::compute_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/decimal_to_binary.hpp, строка 101 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::compute_float(int64_t q,uint64_t w)
```

AST · строки 101–192

```
102 Объявляет — adjusted_mantissa answer;
103 Если ((w == 0) || (q < binary::smallest_power_of_ten()))
104   Записывает в answer.power2 значение 0
105   Записывает в answer.mantissa значение 0
107   Возвращает answer
109 Если (q > binary::largest_power_of_ten())
111   Записывает в answer.power2 значение binary::infinite_power()
112   Записывает в answer.mantissa значение 0
113   Возвращает answer
118 Объявляет — int lz = leading_zeroes(w);
119 Обновляет w операцией <<= с lz
126 Объявляет — value128 product = compute_product_approximation<binary::mantissa_explicit_bits() + 3>(q, w);
136 Объявляет — int upperbit = int(product.high >> 63);
138 Записывает в answer.mantissa значение product.high >> (upperbit + 64 - binary::mantissa_explicit_bits() - 3)
140 Записывает в answer.power2 значение int32_t(detail::power(int32_t(q)) + upperbit - lz - binary::minimum_exponent())
141 Если (answer.power2 <= 0)
143   Если (-answer.power2 + 1 >= 64)
144     Записывает в answer.power2 значение 0
145     Записывает в answer.mantissa значение 0
147     Возвращает answer
150   Обновляет answer.mantissa операцией >>= с -answer.power2 + 1
153   Обновляет answer.mantissa операцией += с (answer.mantissa & 1)
154   Обновляет answer.mantissa операцией >>= с 1
162   Записывает в answer.power2 значение (answer.mantissa < (uint64_t(1) << binary::mantissa_explicit_bits())) ? 0 : 1
163   Возвращает answer
169 Если ((product.low <= 1) && (q >= binary::min_exponent_round_to_even()) && (q <= binary::max_exponent_round_to_even()) && ((answer.mantissa & 3) == 1) )
174   Если ((answer.mantissa << (upperbit + 64 - binary::mantissa_explicit_bits() - 3)) == product.high)
175     Обновляет answer.mantissa операцией &= с ~uint64_t(1)
179 Обновляет answer.mantissa операцией += с (answer.mantissa & 1)
180 Обновляет answer.mantissa операцией >>= с 1
181 Если (answer.mantissa >= (uint64_t(2) << binary::mantissa_explicit_bits()))
182   Записывает в answer.mantissa значение (uint64_t(1) << binary::mantissa_explicit_bits())
183   Операция — answer.power2++
186 Обновляет answer.mantissa операцией &= с ~(uint64_t(1) << binary::mantissa_explicit_bits())
187 Если (answer.power2 >= binary::infinite_power())
188   Записывает в answer.power2 значение binary::infinite_power()
189   Записывает в answer.mantissa значение 0
191 Возвращает answer
```

<a id="sym-1625290"></a>

## boost::charconv::detail::fast_float::scientific_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 34 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 int32_t boost::charconv::detail::fast_float::scientific_exponent(parsed_number_string_t<UC> & num)
```

AST · строки 34–50

```
35 Объявляет — uint64_t mantissa = num.mantissa;
36 Объявляет — int32_t exponent = int32_t(num.exponent);
37 Цикл с условием — while (mantissa >= 10000)
38   Обновляет mantissa операцией /= с 10000
39   Обновляет exponent операцией += с 4
41 Цикл с условием — while (mantissa >= 100)
42   Обновляет mantissa операцией /= с 100
43   Обновляет exponent операцией += с 2
45 Цикл с условием — while (mantissa >= 10)
46   Обновляет mantissa операцией /= с 10
47   Обновляет exponent операцией += с 1
49 Возвращает exponent
```

<a id="sym-1625291"></a>

## boost::charconv::detail::fast_float::to_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 55 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::to_extended(T value)
```

AST · строки 55–81

```
56 Операция — using equiv_uint = typename binary_format<T>::equiv_uint;
57 Объявляет — constexpr equiv_uint exponent_mask = binary_format<T>::exponent_mask();
58 Объявляет — constexpr equiv_uint mantissa_mask = binary_format<T>::mantissa_mask();
59 Объявляет — constexpr equiv_uint hidden_bit_mask = binary_format<T>::hidden_bit_mask();
61 Объявляет — adjusted_mantissa am;
62 Объявляет — int32_t bias = binary_format<T>::mantissa_explicit_bits() - binary_format<T>::minimum_exponent();
63 Объявляет — equiv_uint bits;
64 Ветка препроцессора — #if BOOST_CHARCONV_FASTFLOAT_HAS_BIT_CAST
65   Записывает в bits значение std::bit_cast<equiv_uint>(value)
66   Ветка препроцессора — #else
67     Вызывает ::memcpy(&bits, &value, sizeof(T))
69 Если ((bits & exponent_mask) == 0)
71   Записывает в am.power2 значение 1 - bias
72   Записывает в am.mantissa значение bits & mantissa_mask
73 Иначе
75   Записывает в am.power2 значение int32_t((bits & exponent_mask) >> binary_format<T>::mantissa_explicit_bits())
76   Обновляет am.power2 операцией -= с bias
77   Записывает в am.mantissa значение (bits & mantissa_mask) | hidden_bit_mask
80 Возвращает am
```

<a id="sym-1625292"></a>

## boost::charconv::detail::fast_float::to_extended_halfway

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 88 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::to_extended_halfway(T value)
```

AST · строки 88–94

```
89 Объявляет — adjusted_mantissa am = to_extended(value);
90 Обновляет am.mantissa операцией <<= с 1
91 Обновляет am.mantissa операцией += с 1
92 Обновляет am.power2 операцией -= с 1
93 Возвращает am
```

<a id="sym-1625293"></a>

## boost::charconv::detail::fast_float::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 99 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::round(adjusted_mantissa & am,callback cb)
```

AST · строки 99–125

```
100 Объявляет — int32_t mantissa_shift = 64 - binary_format<T>::mantissa_explicit_bits() - 1;
101 Если (-am.power2 >= mantissa_shift)
103   Объявляет — int32_t shift = -am.power2 + 1;
104   Вызывает cb(am, std::min<int32_t>(shift, 64))
106   Записывает в am.power2 значение (am.mantissa < (uint64_t(1) << binary_format<T>::mantissa_explicit_bits())) ? 0 : 1
107   Завершает вызов без значения
111 Вызывает cb(am, mantissa_shift)
114 Если (am.mantissa >= (uint64_t(2) << binary_format<T>::mantissa_explicit_bits()))
115   Записывает в am.mantissa значение (uint64_t(1) << binary_format<T>::mantissa_explicit_bits())
116   Операция — am.power2++
120 Обновляет am.mantissa операцией &= с ~(uint64_t(1) << binary_format<T>::mantissa_explicit_bits())
121 Если (am.power2 >= binary_format<T>::infinite_power())
122   Записывает в am.power2 значение binary_format<T>::infinite_power()
123   Записывает в am.mantissa значение 0
```

<a id="sym-1625294"></a>

## boost::charconv::detail::fast_float::round_nearest_tie_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 129 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::round_nearest_tie_even(adjusted_mantissa & am,int32_t shift,callback cb)
```

AST · строки 129–152

```
130 Объявляет — const uint64_t mask = (shift == 64) ? UINT64_MAX : (uint64_t(1) << shift) - 1;
134 Объявляет — const uint64_t halfway = (shift == 0) ? 0 : uint64_t(1) << (shift - 1);
138 Объявляет — uint64_t truncated_bits = am.mantissa & mask;
139 Объявляет — bool is_above = truncated_bits > halfway;
140 Объявляет — bool is_halfway = truncated_bits == halfway;
143 Если (shift == 64)
144   Записывает в am.mantissa значение 0
145 Иначе
146   Обновляет am.mantissa операцией >>= с shift
148 Обновляет am.power2 операцией += с shift
150 Объявляет — bool is_odd = (am.mantissa & 1) == 1;
151 Обновляет am.mantissa операцией += с uint64_t(cb(is_odd, is_halfway, is_above))
```

<a id="sym-1625295"></a>

## boost::charconv::detail::fast_float::round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 155 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::round_down(adjusted_mantissa & am,int32_t shift)
```

AST · строки 155–162

```
156 Если (shift == 64)
157   Записывает в am.mantissa значение 0
158 Иначе
159   Обновляет am.mantissa операцией >>= с shift
161 Обновляет am.power2 операцией += с shift
```

<a id="sym-1625296"></a>

## boost::charconv::detail::fast_float::skip_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 165 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::skip_zeros(UC const * & first,UC const * last)
```

AST · строки 165–180

```
166 Объявляет — uint64_t val;
167 Цикл с условием — while (!cpp20_and_in_constexpr() && std::distance(first, last) >= int_cmp_len<UC>())
168   Вызывает ::memcpy(&val, first, sizeof(uint64_t))
169   Если (val != int_cmp_zeros<UC>())
170     Выходит из ближайшего цикла или switch — break;
172   Обновляет first операцией += с int_cmp_len<UC>()
174 Цикл с условием — while (first != last)
175   Если (*first != UC('0'))
176     Выходит из ближайшего цикла или switch — break;
178   Операция — first++
```

<a id="sym-1625297"></a>

## boost::charconv::detail::fast_float::is_truncated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 186 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::is_truncated(UC const * first,UC const * last)
```

AST · строки 186–203

```
188 Объявляет — uint64_t val;
189 Цикл с условием — while (!cpp20_and_in_constexpr() && std::distance(first, last) >= int_cmp_len<UC>())
190   Вызывает ::memcpy(&val, first, sizeof(uint64_t))
191   Если (val != int_cmp_zeros<UC>())
192     Возвращает true
194   Обновляет first операцией += с int_cmp_len<UC>()
196 Цикл с условием — while (first != last)
197   Если (*first != UC('0'))
198     Возвращает true
200   Операция — ++first
202 Возвращает false
```

<a id="sym-1625298"></a>

## boost::charconv::detail::fast_float::is_truncated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 206 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 bool boost::charconv::detail::fast_float::is_truncated(span<const UC> s)
```

AST · строки 206–208

```
207 Возвращает is_truncated(s.ptr, s.ptr + s.len())
```

<a id="sym-1625299"></a>

## boost::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 211 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::parse_eight_digits(const char16_t * &,limb &,size_t &,size_t &)
```

AST · строки 211–213

```
211 Пустое тело функции.
```

<a id="sym-1625300"></a>

## boost::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 216 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::parse_eight_digits(const char32_t * &,limb &,size_t &,size_t &)
```

AST · строки 216–218

```
216 Пустое тело функции.
```

<a id="sym-1625301"></a>

## boost::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 221 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::parse_eight_digits(const char * & p,limb & value,size_t & counter,size_t & count)
```

AST · строки 221–226

```
222 Записывает в value значение value * 100000000 + parse_eight_digits_unrolled(p)
223 Обновляет p операцией += с 8
224 Обновляет counter операцией += с 8
225 Обновляет count операцией += с 8
```

<a id="sym-1625302"></a>

## boost::charconv::detail::fast_float::parse_one_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 230 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 void boost::charconv::detail::fast_float::parse_one_digit(UC const * & p,limb & value,size_t & counter,size_t & count)
```

AST · строки 230–235

```
231 Записывает в value значение value * 10 + limb(*p - UC('0'))
232 Операция — p++
233 Операция — counter++
234 Операция — count++
```

<a id="sym-1625303"></a>

## boost::charconv::detail::fast_float::add_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 238 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::add_native(bigint & big,limb power,limb value)
```

AST · строки 238–241

```
239 Вызывает big.mul(power)
240 Вызывает big.add(value)
```

<a id="sym-1625304"></a>

## boost::charconv::detail::fast_float::round_up_bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 244 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::round_up_bigint(bigint & big,size_t & count)
```

AST · строки 244–249

```
247 Вызывает add_native(big, 10, 1)
248 Операция — count++
```

<a id="sym-1625305"></a>

## boost::charconv::detail::fast_float::parse_mantissa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 254 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::parse_mantissa(bigint & result,parsed_number_string_t<UC> & num,size_t max_digits,size_t & digits)
```

AST · строки 254–335

```
258 Объявляет — size_t counter = 0;
259 Записывает в digits значение 0
260 Объявляет — limb value = 0;
261 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_64BIT_LIMB
262   Объявляет — constexpr size_t step = 19;
263   Ветка препроцессора — #else
264     Объявляет — constexpr size_t step = 9;
268 Объявляет — UC const * p = num.integer.ptr;
269 Объявляет — UC const * pend = p + num.integer.len();
270 Вызывает skip_zeros(p, pend)
272 Цикл с условием — while (p != pend)
273   Если (std::is_same<UC,char>::value)
274     Цикл с условием — while ((std::distance(p, pend) >= 8) && (step - counter >= 8) && (max_digits - digits >= 8))
275       Вызывает parse_eight_digits(p, value, counter, digits)
278   Цикл с условием — while (counter < step && p != pend && digits < max_digits)
279     Вызывает parse_one_digit(p, value, counter, digits)
281   Если (digits == max_digits)
283     Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
284     Объявляет — bool truncated = is_truncated(p, pend);
285     Если (num.fraction.ptr != nullptr)
286       Обновляет truncated операцией |= с is_truncated(num.fraction)
288     Если (truncated)
289       Вызывает round_up_bigint(result, digits)
291     Завершает вызов без значения
292   Иначе
293     Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
294     Записывает в counter значение 0
295     Записывает в value значение 0
300 Если (num.fraction.ptr != nullptr)
301   Записывает в p значение num.fraction.ptr
302   Записывает в pend значение p + num.fraction.len()
303   Если (digits == 0)
304     Вызывает skip_zeros(p, pend)
307   Цикл с условием — while (p != pend)
308     Если (std::is_same<UC,char>::value)
309       Цикл с условием — while ((std::distance(p, pend) >= 8) && (step - counter >= 8) && (max_digits - digits >= 8))
310         Вызывает parse_eight_digits(p, value, counter, digits)
313     Цикл с условием — while (counter < step && p != pend && digits < max_digits)
314       Вызывает parse_one_digit(p, value, counter, digits)
316     Если (digits == max_digits)
318       Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
319       Объявляет — bool truncated = is_truncated(p, pend);
320       Если (truncated)
321         Вызывает round_up_bigint(result, digits)
323       Завершает вызов без значения
324     Иначе
325       Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
326       Записывает в counter значение 0
327       Записывает в value значение 0
332 Если (counter != 0)
333   Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
```

<a id="sym-1625306"></a>

## boost::charconv::detail::fast_float::positive_digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 339 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::positive_digit_comp(bigint & bigmant,int32_t exponent)
```

AST · строки 339–354

```
340 Вызывает BOOST_CHARCONV_FASTFLOAT_ASSERT(bigmant.pow10(uint32_t(exponent)))
341 Объявляет — adjusted_mantissa answer;
342 Объявляет — bool truncated;
343 Записывает в answer.mantissa значение bigmant.hi64(truncated)
344 Объявляет — int bias = binary_format<T>::mantissa_explicit_bits() - binary_format<T>::minimum_exponent();
345 Записывает в answer.power2 значение bigmant.bit_length() - 64 + bias
347 Вызывает round<T>(answer, [truncated](adjusted_mantissa& a, int32_t shift) { round_nearest_tie_even(a, shift, [truncated](bool is_odd, bool is_halfway, bool is_above) -> bool { return is_above || (is_halfway && truncated) || (is_odd && is_halfway); }); })
353 Возвращает answer
```

<a id="sym-1625307"></a>

## boost::charconv::detail::fast_float::positive_digit_comp::__anon2667b8420102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 347 · function

```
boost::charconv::detail::fast_float::positive_digit_comp::__anon2667b8420102(adjusted_mantissa& a, int32_t shift)
```

Лямбда AST · строки 347–351

```
347 Захват лямбды — [truncated]
348 Вызывает round_nearest_tie_even(a, shift, [truncated](bool is_odd, bool is_halfway, bool is_above) -> bool { return is_above || (is_halfway && truncated) || (is_odd && is_halfway); })
```

<a id="sym-1625308"></a>

## boost::charconv::detail::fast_float::positive_digit_comp::__anon2667b8420102::__anon2667b8420202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 348 · function

```
bool boost::charconv::detail::fast_float::positive_digit_comp::__anon2667b8420102::__anon2667b8420202(bool is_odd, bool is_halfway, bool is_above)
```

Лямбда AST · строки 348–350

```
348 Захват лямбды — [truncated]
349 Возвращает is_above || (is_halfway && truncated) || (is_odd && is_halfway)
```

<a id="sym-1625309"></a>

## boost::charconv::detail::fast_float::negative_digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 363 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::negative_digit_comp(bigint & bigmant,adjusted_mantissa am,int32_t exponent)
```

AST · строки 363–405

```
364 Объявляет — bigint& real_digits = bigmant;
365 Объявляет — int32_t real_exp = exponent;
368 Объявляет — adjusted_mantissa am_b = am;
370 Вызывает round<T>(am_b, [](adjusted_mantissa&a, int32_t shift) { round_down(a, shift); })
371 Объявляет — T b;
372 Вызывает to_float(false, am_b, b)
373 Объявляет — adjusted_mantissa theor = to_extended_halfway(b);
374 Объявляет — bigint theor_digits(theor.mantissa);
375 Объявляет — int32_t theor_exp = theor.power2;
378 Объявляет — int32_t pow2_exp = theor_exp - real_exp;
379 Объявляет — uint32_t pow5_exp = uint32_t(-real_exp);
380 Если (pow5_exp != 0)
381   Вызывает BOOST_CHARCONV_FASTFLOAT_ASSERT(theor_digits.pow5(pow5_exp))
383 Если (pow2_exp > 0)
384   Вызывает BOOST_CHARCONV_FASTFLOAT_ASSERT(theor_digits.pow2(uint32_t(pow2_exp)))
385 Иначе
385   Если (pow2_exp < 0)
386     Вызывает BOOST_CHARCONV_FASTFLOAT_ASSERT(real_digits.pow2(uint32_t(-pow2_exp)))
390 Объявляет — int ord = real_digits.compare(theor_digits);
391 Объявляет — adjusted_mantissa answer = am;
392 Вызывает round<T>(answer, [ord](adjusted_mantissa& a, int32_t shift) { round_nearest_tie_even(a, shift, [ord](bool is_odd, bool, bool) -> bool { if (ord > 0) { return true; } else if (ord < 0) { return false; } else { return is_odd; } }); })
404 Возвращает answer
```

<a id="sym-1625310"></a>

## boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 370 · function

```
boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420302(adjusted_mantissa&a, int32_t shift)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Вызывает round_down(a, shift)
```

<a id="sym-1625311"></a>

## boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 392 · function

```
boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420402(adjusted_mantissa& a, int32_t shift)
```

Лямбда AST · строки 392–402

```
392 Захват лямбды — [ord]
393 Вызывает round_nearest_tie_even(a, shift, [ord](bool is_odd, bool, bool) -> bool { if (ord > 0) { return true; } else if (ord < 0) { return false; } else { return is_odd; } })
```

<a id="sym-1625312"></a>

## boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420402::__anon2667b8420502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 393 · function

```
bool boost::charconv::detail::fast_float::negative_digit_comp::__anon2667b8420402::__anon2667b8420502(bool is_odd, bool, bool)
```

Лямбда AST · строки 393–401

```
393 Захват лямбды — [ord]
394 Если (ord > 0)
395   Возвращает true
396 Иначе
396   Если (ord < 0)
397     Возвращает false
398   Иначе
399     Возвращает is_odd
```

<a id="sym-1625313"></a>

## boost::charconv::detail::fast_float::digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/digit_comparison.hpp, строка 422 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::charconv::detail::fast_float::digit_comp(parsed_number_string_t<UC> & num,adjusted_mantissa am)
```

AST · строки 422–438

```
424 Обновляет am.power2 операцией -= с invalid_am_bias
426 Объявляет — int32_t sci_exp = scientific_exponent(num);
427 Объявляет — size_t max_digits = binary_format<T>::max_digits();
428 Объявляет — size_t digits = 0;
429 Объявляет — bigint bigmant;
430 Вызывает parse_mantissa(bigmant, num, max_digits, digits)
432 Объявляет — int32_t exponent = sci_exp + 1 - int32_t(digits);
433 Если (exponent >= 0)
434   Возвращает positive_digit_comp<T>(bigmant, exponent)
435 Иначе
436   Возвращает negative_digit_comp<T>(bigmant, am, exponent)
```

<a id="sym-1625314"></a>

## boost::charconv::detail::fast_float::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/fast_float.hpp, строка 35 · prototype

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::charconv::detail::fast_float::from_chars(UC const * first,UC const * last,T & value,chars_format fmt=chars_format::general)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625401)

<a id="sym-1625315"></a>

## boost::charconv::detail::fast_float::from_chars_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/fast_float.hpp, строка 43 · prototype

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::charconv::detail::fast_float::from_chars_advanced(UC const * first,UC const * last,T & value,parse_options_t<UC> options)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625402)

<a id="sym-1625316"></a>

## boost::charconv::detail::fast_float::parse_options_t::parse_options_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 27 · function

```
boost::charconv::detail::fast_float::parse_options_t::parse_options_t(chars_format fmt=chars_format::general,UC dot=UC ('.'))
```

AST · строки 27–29

```
29 Инициализирует — : format(fmt), decimal_point(dot)
29 Пустое тело функции.
```

<a id="sym-1625317"></a>

## boost::charconv::detail::fast_float::cpp20_and_in_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 124 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::cpp20_and_in_constexpr()
```

AST · строки 124–130

```
125 Ветка препроцессора — #if BOOST_CHARCONV_FASTFLOAT_HAS_IS_CONSTANT_EVALUATED
126   Возвращает std::is_constant_evaluated()
127   Ветка препроцессора — #else
128     Возвращает false
```

<a id="sym-1625318"></a>

## boost::charconv::detail::fast_float::fastfloat_strncasecmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 135 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 bool boost::charconv::detail::fast_float::fastfloat_strncasecmp(UC const * input1,UC const * input2,size_t length)
```

AST · строки 135–141

```
136 Объявляет — char running_diff{0};
137 Цикл — for (size_t i = 0; i < length; ++i)
138   Обновляет running_diff операцией |= с (char(input1[i]) ^ char(input2[i]))
140 Возвращает (running_diff == 0) || (running_diff == 32)
```

<a id="sym-1625319"></a>

## boost::charconv::detail::fast_float::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 152 · function

```
boost::charconv::detail::fast_float::span::span(const T * _ptr,size_t _length)
```

AST · строки 152–152

```
152 Инициализирует — : ptr(_ptr), length(_length)
152 Пустое тело функции.
```

<a id="sym-1625320"></a>

## boost::charconv::detail::fast_float::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 153 · function

```
boost::charconv::detail::fast_float::span::span()
```

AST · строки 153–153

```
153 Инициализирует — : ptr(nullptr), length(0)
153 Пустое тело функции.
```

<a id="sym-1625321"></a>

## boost::charconv::detail::fast_float::span::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 155 · function

```
size_t boost::charconv::detail::fast_float::span::len() const
```

AST · строки 155–157

```
156 Возвращает length
```

<a id="sym-1625322"></a>

## boost::charconv::detail::fast_float::span::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 159 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 const T & boost::charconv::detail::fast_float::span::operator [](size_t index) const
```

Границы Ctags · строки 159–162

```
160 Вызывает BOOST_CHARCONV_FASTFLOAT_DEBUG_ASSERT(index < length)
161 Возвращает ptr[index]
```

<a id="sym-1625323"></a>

## boost::charconv::detail::fast_float::value128::value128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 168 · function

```
boost::charconv::detail::fast_float::value128::value128(uint64_t _low,uint64_t _high)
```

AST · строки 168–168

```
168 Инициализирует — : low(_low), high(_high)
168 Пустое тело функции.
```

<a id="sym-1625324"></a>

## boost::charconv::detail::fast_float::value128::value128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 169 · function

```
boost::charconv::detail::fast_float::value128::value128()
```

AST · строки 169–169

```
169 Инициализирует — : low(0), high(0)
169 Пустое тело функции.
```

<a id="sym-1625325"></a>

## boost::charconv::detail::fast_float::leading_zeroes_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 174 · function

```
BOOST_FORCEINLINE int boost::charconv::detail::fast_float::leading_zeroes_generic(uint64_t input_num,int last_bit=0)
```

AST с фрагментами · строки 174–184

```
175 Возвращает ( ((input_num & uint64_t(0xffffffff00000000)) && (input_num >>= 32, last_bit |= 32)), ((input_num & uint64_t( 0xffff0000)) && (input_num >>= 16, last_bit |= 16)), ((input_num & uint64_t( 0xff00)) && (input_num >>= 8, last_bit |= 8)), ((input_num & uint64_t( 0xf0)) && (input_num >>= 4, last_bit |= 4)), ((input_num & uint64_t( 0xc)) && (input_num >>= 2, last_bit |= 2)), ((input_num & uint64_t( 0x2)) && (input_num >>= 1, last_bit |= 1)), 63 - last_bit )
```

<a id="sym-1625326"></a>

## boost::charconv::detail::fast_float::leading_zeroes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 188 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 int boost::charconv::detail::fast_float::leading_zeroes(uint64_t input_num)
```

AST · строки 188–206

```
189 Вызывает assert(input_num > 0)
190 Если (cpp20_and_in_constexpr())
191   Возвращает leading_zeroes_generic(input_num)
193 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_VISUAL_STUDIO
194   Ветка препроцессора — #if defined(_M_X64) || defined(_M_ARM64)
195     Объявляет — unsigned long leading_zero = 0;
198     Вызывает _BitScanReverse64(&leading_zero, input_num)
199     Возвращает (int)(63 - leading_zero)
200     Ветка препроцессора — #else
201       Возвращает leading_zeroes_generic(input_num)
203   Ветка препроцессора — #else
204     Возвращает __builtin_clzll(input_num)
```

<a id="sym-1625327"></a>

## boost::charconv::detail::fast_float::emulu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 209 · function

```
BOOST_FORCEINLINE uint64_t boost::charconv::detail::fast_float::emulu(uint32_t x,uint32_t y)
```

AST · строки 209–211

```
210 Возвращает x * static_cast<uint64_t>(y)
```

<a id="sym-1625328"></a>

## boost::charconv::detail::fast_float::umul128_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 214 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 uint64_t boost::charconv::detail::fast_float::umul128_generic(uint64_t ab,uint64_t cd,uint64_t * hi)
```

AST · строки 214–223

```
215 Объявляет — uint64_t ad = emulu(static_cast<uint32_t>(ab >> 32), static_cast<uint32_t>(cd));
216 Объявляет — uint64_t bd = emulu(static_cast<uint32_t>(ab), static_cast<uint32_t>(cd));
217 Объявляет — uint64_t adbc = ad + emulu(static_cast<uint32_t>(ab), static_cast<uint32_t>(cd >> 32));
218 Объявляет — uint64_t adbc_carry = !!(adbc < ad);
219 Объявляет — uint64_t lo = bd + (adbc << 32);
220 Записывает в *hi значение emulu(static_cast<uint32_t>(ab >> 32), static_cast<uint32_t>(cd >> 32)) + (adbc >> 32) + (adbc_carry << 32) + !!(lo < bd)
222 Возвращает lo
```

<a id="sym-1625329"></a>

## boost::charconv::detail::fast_float::_umul128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 230 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 uint64_t boost::charconv::detail::fast_float::_umul128(uint64_t ab,uint64_t cd,uint64_t * hi)
```

Возвращает результат umul128_generic с аргументами ab, cd, hi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает umul128_generic(ab, cd, hi)
```

<a id="sym-1625330"></a>

## boost::charconv::detail::fast_float::full_multiplication

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 240 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 value128 boost::charconv::detail::fast_float::full_multiplication(uint64_t a,uint64_t b)
```

AST · строки 240–265

```
241 Если (cpp20_and_in_constexpr())
242   Объявляет — value128 answer;
243   Записывает в answer.low значение umul128_generic(a, b, &answer.high)
244   Возвращает answer
246 Объявляет — value128 answer;
247 Ветка препроцессора — #if defined(_M_ARM64) && !defined(__MINGW32__)
250   Записывает в answer.high значение __umulh(a, b)
251   Записывает в answer.low значение a * b
252   Ветка препроцессора — #elif defined(BOOST_CHARCONV_FASTFLOAT_32BIT) || \
254     Объявляет — unsigned long long high;
255     Записывает в answer.low значение _umul128(a, b, &high)
256     Записывает в answer.high значение static_cast<uint64_t>(high)
257     Ветка препроцессора — #elif defined(BOOST_CHARCONV_FASTFLOAT_64BIT)
258       Объявляет — __uint128_t r = (static_cast<__uint128_t>(a)) * b;
259       Записывает в answer.low значение uint64_t(r)
260       Записывает в answer.high значение uint64_t(r >> 64)
261       Ветка препроцессора — #else
262         Записывает в answer.low значение umul128_generic(a, b, &answer.high)
264 Возвращает answer
```

<a id="sym-1625331"></a>

## boost::charconv::detail::fast_float::adjusted_mantissa::adjusted_mantissa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 270 · prototype

```
boost::charconv::detail::fast_float::adjusted_mantissa::adjusted_mantissa()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1625332"></a>

## boost::charconv::detail::fast_float::adjusted_mantissa::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 271 · function

```
bool boost::charconv::detail::fast_float::adjusted_mantissa::operator ==(const adjusted_mantissa & o) const
```

AST · строки 271–273

```
272 Возвращает mantissa == o.mantissa && power2 == o.power2
```

<a id="sym-1625333"></a>

## boost::charconv::detail::fast_float::adjusted_mantissa::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 274 · function

```
bool boost::charconv::detail::fast_float::adjusted_mantissa::operator !=(const adjusted_mantissa & o) const
```

AST · строки 274–276

```
275 Возвращает mantissa != o.mantissa || power2 != o.power2
```

<a id="sym-1625334"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 291 · prototype

```
int boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625353) · [вариант 2](symbols-1626.md#sym-1625354)

<a id="sym-1625335"></a>

## boost::charconv::detail::fast_float::binary_format::minimum_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 292 · prototype

```
int boost::charconv::detail::fast_float::binary_format::minimum_exponent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625359) · [вариант 2](symbols-1626.md#sym-1625360)

<a id="sym-1625336"></a>

## boost::charconv::detail::fast_float::binary_format::infinite_power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 293 · prototype

```
int boost::charconv::detail::fast_float::binary_format::infinite_power()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625361) · [вариант 2](symbols-1626.md#sym-1625362)

<a id="sym-1625337"></a>

## boost::charconv::detail::fast_float::binary_format::sign_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 294 · prototype

```
int boost::charconv::detail::fast_float::binary_format::sign_index()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625363) · [вариант 2](symbols-1626.md#sym-1625364)

<a id="sym-1625338"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 295 · prototype

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625351) · [вариант 2](symbols-1626.md#sym-1625352)

<a id="sym-1625339"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 296 · prototype

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625365) · [вариант 2](symbols-1626.md#sym-1625366)

<a id="sym-1625340"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 297 · prototype

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625355) · [вариант 2](symbols-1626.md#sym-1625356)

<a id="sym-1625341"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 298 · prototype

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625357) · [вариант 2](symbols-1626.md#sym-1625358)

<a id="sym-1625342"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 299 · prototype

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path(int64_t power)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625368) · [вариант 2](symbols-1626.md#sym-1625370)

<a id="sym-1625343"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 300 · prototype

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625367) · [вариант 2](symbols-1626.md#sym-1625369)

<a id="sym-1625344"></a>

## boost::charconv::detail::fast_float::binary_format::largest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 301 · prototype

```
int boost::charconv::detail::fast_float::binary_format::largest_power_of_ten()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625373) · [вариант 2](symbols-1626.md#sym-1625374)

<a id="sym-1625345"></a>

## boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 302 · prototype

```
int boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625375) · [вариант 2](symbols-1626.md#sym-1625376)

<a id="sym-1625346"></a>

## boost::charconv::detail::fast_float::binary_format::exact_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 303 · prototype

```
T boost::charconv::detail::fast_float::binary_format::exact_power_of_ten(int64_t power)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625347"></a>

## boost::charconv::detail::fast_float::binary_format::max_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 304 · prototype

```
size_t boost::charconv::detail::fast_float::binary_format::max_digits()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625377) · [вариант 2](symbols-1626.md#sym-1625378)

<a id="sym-1625348"></a>

## boost::charconv::detail::fast_float::binary_format::exponent_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 305 · prototype

```
equiv_uint boost::charconv::detail::fast_float::binary_format::exponent_mask()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625379) · [вариант 2](symbols-1626.md#sym-1625380)

<a id="sym-1625349"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 306 · prototype

```
equiv_uint boost::charconv::detail::fast_float::binary_format::mantissa_mask()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625381) · [вариант 2](symbols-1626.md#sym-1625382)

<a id="sym-1625350"></a>

## boost::charconv::detail::fast_float::binary_format::hidden_bit_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 307 · prototype

```
equiv_uint boost::charconv::detail::fast_float::binary_format::hidden_bit_mask()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1626.md#sym-1625383) · [вариант 2](symbols-1626.md#sym-1625384)

<a id="sym-1625351"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 379 · function

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 379–385

```
380 Ветка препроцессора — #if (FLT_EVAL_METHOD != 1) && (FLT_EVAL_METHOD != 0)
381   Возвращает 0
382   Ветка препроцессора — #else
383     Возвращает -22
```

<a id="sym-1625352"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 387 · function

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 387–393

```
388 Ветка препроцессора — #if (FLT_EVAL_METHOD != 1) && (FLT_EVAL_METHOD != 0)
389   Возвращает 0
390   Ветка препроцессора — #else
391     Возвращает -10
```

<a id="sym-1625353"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 395 · function

```
int boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 395–397

```
396 Возвращает 52
```

<a id="sym-1625354"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 398 · function

```
int boost::charconv::detail::fast_float::binary_format::mantissa_explicit_bits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 398–400

```
399 Возвращает 23
```

<a id="sym-1625355"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 402 · function

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 402–404

```
403 Возвращает 23
```

<a id="sym-1625356"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 406 · function

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_round_to_even()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 406–408

```
407 Возвращает 10
```

<a id="sym-1625357"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 410 · function

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 410–412

```
411 Возвращает -4
```

<a id="sym-1625358"></a>

## boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 414 · function

```
int boost::charconv::detail::fast_float::binary_format::min_exponent_round_to_even()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 414–416

```
415 Возвращает -17
```

<a id="sym-1625359"></a>

## boost::charconv::detail::fast_float::binary_format::minimum_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 418 · function

```
int boost::charconv::detail::fast_float::binary_format::minimum_exponent()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 418–420

```
419 Возвращает -1023
```

<a id="sym-1625360"></a>

## boost::charconv::detail::fast_float::binary_format::minimum_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 421 · function

```
int boost::charconv::detail::fast_float::binary_format::minimum_exponent()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 421–423

```
422 Возвращает -127
```

<a id="sym-1625361"></a>

## boost::charconv::detail::fast_float::binary_format::infinite_power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 425 · function

```
int boost::charconv::detail::fast_float::binary_format::infinite_power()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 425–427

```
426 Возвращает 0x7FF
```

<a id="sym-1625362"></a>

## boost::charconv::detail::fast_float::binary_format::infinite_power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 428 · function

```
int boost::charconv::detail::fast_float::binary_format::infinite_power()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 428–430

```
429 Возвращает 0xFF
```

<a id="sym-1625363"></a>

## boost::charconv::detail::fast_float::binary_format::sign_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 432 · function

```
int boost::charconv::detail::fast_float::binary_format::sign_index()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 432–432

```
432 Возвращает 63
```

<a id="sym-1625364"></a>

## boost::charconv::detail::fast_float::binary_format::sign_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 433 · function

```
int boost::charconv::detail::fast_float::binary_format::sign_index()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 433–433

```
433 Возвращает 31
```

<a id="sym-1625365"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 435 · function

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 435–437

```
436 Возвращает 22
```

<a id="sym-1625366"></a>

## boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 438 · function

```
int boost::charconv::detail::fast_float::binary_format::max_exponent_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 438–440

```
439 Возвращает 10
```

<a id="sym-1625367"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 442 · function

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 442–444

```
443 Возвращает uint64_t(2) << mantissa_explicit_bits()
```

<a id="sym-1625368"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 445 · function

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path(int64_t power)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 445–451

```
450 Возвращает (void)max_mantissa[0], max_mantissa[power]
```

<a id="sym-1625369"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 452 · function

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 452–454

```
453 Возвращает uint64_t(2) << mantissa_explicit_bits()
```

<a id="sym-1625370"></a>

## boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 455 · function

```
uint64_t boost::charconv::detail::fast_float::binary_format::max_mantissa_fast_path(int64_t power)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 455–461

```
460 Возвращает (void)max_mantissa[0], max_mantissa[power]
```

<a id="sym-1625371"></a>

## boost::charconv::detail::fast_float::binary_format::exact_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 464 · function

```
double boost::charconv::detail::fast_float::binary_format::exact_power_of_ten(int64_t power)
```

AST · строки 464–467

```
466 Возвращает (void)powers_of_ten[0], powers_of_ten[power]
```

<a id="sym-1625372"></a>

## boost::charconv::detail::fast_float::binary_format::exact_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 469 · function

```
float boost::charconv::detail::fast_float::binary_format::exact_power_of_ten(int64_t power)
```

AST · строки 469–472

```
471 Возвращает (void)powers_of_ten[0], powers_of_ten[power]
```

<a id="sym-1625373"></a>

## boost::charconv::detail::fast_float::binary_format::largest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 476 · function

```
int boost::charconv::detail::fast_float::binary_format::largest_power_of_ten()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 476–478

```
477 Возвращает 308
```

<a id="sym-1625374"></a>

## boost::charconv::detail::fast_float::binary_format::largest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 480 · function

```
int boost::charconv::detail::fast_float::binary_format::largest_power_of_ten()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 480–482

```
481 Возвращает 38
```

<a id="sym-1625375"></a>

## boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 485 · function

```
int boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 485–487

```
486 Возвращает -342
```

<a id="sym-1625376"></a>

## boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 489 · function

```
int boost::charconv::detail::fast_float::binary_format::smallest_power_of_ten()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 489–491

```
490 Возвращает -65
```

<a id="sym-1625377"></a>

## boost::charconv::detail::fast_float::binary_format::max_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 493 · function

```
size_t boost::charconv::detail::fast_float::binary_format::max_digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 493–495

```
494 Возвращает 769
```

<a id="sym-1625378"></a>

## boost::charconv::detail::fast_float::binary_format::max_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 496 · function

```
size_t boost::charconv::detail::fast_float::binary_format::max_digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 496–498

```
497 Возвращает 114
```

<a id="sym-1625379"></a>

## boost::charconv::detail::fast_float::binary_format::exponent_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 501 · function

```
binary_format<float>::equiv_uint boost::charconv::detail::fast_float::binary_format::exponent_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 501–503

```
502 Возвращает 0x7F800000
```

<a id="sym-1625380"></a>

## boost::charconv::detail::fast_float::binary_format::exponent_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 505 · function

```
binary_format<double>::equiv_uint boost::charconv::detail::fast_float::binary_format::exponent_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 505–507

```
506 Возвращает 0x7FF0000000000000
```

<a id="sym-1625381"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 510 · function

```
binary_format<float>::equiv_uint boost::charconv::detail::fast_float::binary_format::mantissa_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 510–512

```
511 Возвращает 0x007FFFFF
```

<a id="sym-1625382"></a>

## boost::charconv::detail::fast_float::binary_format::mantissa_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 514 · function

```
binary_format<double>::equiv_uint boost::charconv::detail::fast_float::binary_format::mantissa_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 514–516

```
515 Возвращает 0x000FFFFFFFFFFFFF
```

<a id="sym-1625383"></a>

## boost::charconv::detail::fast_float::binary_format::hidden_bit_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 519 · function

```
binary_format<float>::equiv_uint boost::charconv::detail::fast_float::binary_format::hidden_bit_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 519–521

```
520 Возвращает 0x00800000
```

<a id="sym-1625384"></a>

## boost::charconv::detail::fast_float::binary_format::hidden_bit_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 523 · function

```
binary_format<double>::equiv_uint boost::charconv::detail::fast_float::binary_format::hidden_bit_mask()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CHARCONV_DETAIL_FASTFLOAT_FLOAT_COMMON_HPP
```

AST · строки 523–525

```
524 Возвращает 0x0010000000000000
```

<a id="sym-1625385"></a>

## boost::charconv::detail::fast_float::to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 529 · function

```
BOOST_FORCEINLINE BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 void boost::charconv::detail::fast_float::to_float(bool negative,adjusted_mantissa am,T & value)
```

AST · строки 529–539

```
530 Операция — using uint = typename binary_format<T>::equiv_uint;
531 Объявляет — uint word = static_cast<uint>(am.mantissa);
532 Обновляет word операцией |= с uint(am.power2) << binary_format<T>::mantissa_explicit_bits()
533 Обновляет word операцией |= с uint(negative) << binary_format<T>::sign_index()
534 Ветка препроцессора — #if BOOST_CHARCONV_FASTFLOAT_HAS_BIT_CAST
535   Записывает в value значение std::bit_cast<T>(word)
536   Ветка препроцессора — #else
537     Вызывает ::memcpy(&value, &word, sizeof(T))
```

<a id="sym-1625386"></a>

## boost::charconv::detail::fast_float::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 561 · function

```
bool boost::charconv::detail::fast_float::is_space(uint8_t c)
```

AST · строки 561–561

```
561 Возвращает space_lut<>::value[c]
```

<a id="sym-1625387"></a>

## boost::charconv::detail::fast_float::int_cmp_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 565 · function

```
uint64_t boost::charconv::detail::fast_float::int_cmp_zeros()
```

AST · строки 565–569

```
567 Операция — static_assert((sizeof(UC) == 1) || (sizeof(UC) == 2) || (sizeof(UC) == 4), "Unsupported character size");
568 Возвращает (sizeof(UC) == 1) ? 0x3030303030303030 : (sizeof(UC) == 2) ? (uint64_t(UC('0')) << 48 | uint64_t(UC('0')) << 32 | uint64_t(UC('0')) << 16 | UC('0')) : (uint64_t(UC('0')) << 32 | UC('0'))
```

<a id="sym-1625388"></a>

## boost::charconv::detail::fast_float::int_cmp_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 571 · function

```
int boost::charconv::detail::fast_float::int_cmp_len()
```

AST · строки 571–574

```
573 Возвращает sizeof(uint64_t) / sizeof(UC)
```

<a id="sym-1625389"></a>

## boost::charconv::detail::fast_float::str_const_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 576 · function

```
UC const * boost::charconv::detail::fast_float::str_const_nan()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 576–579

```
578 Возвращает nullptr
```

<a id="sym-1625390"></a>

## boost::charconv::detail::fast_float::str_const_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 581 · function

```
char const * boost::charconv::detail::fast_float::str_const_nan()
```

AST · строки 581–584

```
583 Возвращает "nan"
```

<a id="sym-1625391"></a>

## boost::charconv::detail::fast_float::str_const_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 586 · function

```
wchar_t const * boost::charconv::detail::fast_float::str_const_nan()
```

AST · строки 586–589

```
588 Возвращает L"nan"
```

<a id="sym-1625392"></a>

## boost::charconv::detail::fast_float::str_const_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 591 · function

```
char16_t const * boost::charconv::detail::fast_float::str_const_nan()
```

AST · строки 591–594

```
593 Возвращает u"nan"
```

<a id="sym-1625393"></a>

## boost::charconv::detail::fast_float::str_const_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 596 · function

```
char32_t const * boost::charconv::detail::fast_float::str_const_nan()
```

AST · строки 596–599

```
598 Возвращает U"nan"
```

<a id="sym-1625394"></a>

## boost::charconv::detail::fast_float::str_const_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 601 · function

```
UC const * boost::charconv::detail::fast_float::str_const_inf()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 601–604

```
603 Возвращает nullptr
```

<a id="sym-1625395"></a>

## boost::charconv::detail::fast_float::str_const_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 606 · function

```
char const * boost::charconv::detail::fast_float::str_const_inf()
```

AST · строки 606–609

```
608 Возвращает "infinity"
```

<a id="sym-1625396"></a>

## boost::charconv::detail::fast_float::str_const_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 611 · function

```
wchar_t const * boost::charconv::detail::fast_float::str_const_inf()
```

AST · строки 611–614

```
613 Возвращает L"infinity"
```

<a id="sym-1625397"></a>

## boost::charconv::detail::fast_float::str_const_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 616 · function

```
char16_t const * boost::charconv::detail::fast_float::str_const_inf()
```

AST · строки 616–619

```
618 Возвращает u"infinity"
```

<a id="sym-1625398"></a>

## boost::charconv::detail::fast_float::str_const_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/float_common.hpp, строка 621 · function

```
char32_t const * boost::charconv::detail::fast_float::str_const_inf()
```

AST · строки 621–624

```
623 Возвращает U"infinity"
```

<a id="sym-1625399"></a>

## boost::charconv::detail::fast_float::detail::parse_infnan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/parse_number.hpp, строка 38 · function

```
from_chars_result_t<UC> BOOST_CHARCONV_FASTFLOAT_CONSTEXPR14 boost::charconv::detail::fast_float::detail::parse_infnan(UC const * first,UC const * last,T & value)
```

AST · строки 38–81

```
39 Объявляет — from_chars_result_t<UC> answer{};
40 Записывает в answer.ptr значение first
41 Записывает в answer.ec значение std::errc()
42 Объявляет — bool minusSign = false;
43 Если (*first == UC('-'))
44   Записывает в minusSign значение true
45   Операция — ++first
47 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_ALLOWS_LEADING_PLUS // disabled by default
48   Если (*first == UC('+'))
49     Операция — ++first
52 Если (last - first >= 3)
53   Если (fastfloat_strncasecmp(first, str_const_nan<UC>(), 3))
54     Записывает в answer.ptr значение (first += 3)
55     Записывает в value значение minusSign ? -std::numeric_limits<T>::quiet_NaN() : std::numeric_limits<T>::quiet_NaN()
57     Если (first != last && *first == UC('('))
58       Цикл — for(UC const * ptr = first + 1; ptr != last; ++ptr)
59         Если (*ptr == UC(')'))
60           Записывает в answer.ptr значение ptr + 1
61           Выходит из ближайшего цикла или switch — break;
63         Иначе
63           Если (!((UC('a') <= *ptr && *ptr <= UC('z')) || (UC('A') <= *ptr && *ptr <= UC('Z')) || (UC('0') <= *ptr && *ptr <= UC('9')) || *ptr == UC('_')))
64             Выходит из ближайшего цикла или switch — break;
67     Возвращает answer
69   Если (fastfloat_strncasecmp(first, str_const_inf<UC>(), 3))
70     Если ((last - first >= 8) && fastfloat_strncasecmp(first + 3, str_const_inf<UC>() + 3, 5))
71       Записывает в answer.ptr значение first + 8
72     Иначе
73       Записывает в answer.ptr значение first + 3
75     Записывает в value значение minusSign ? -std::numeric_limits<T>::infinity() : std::numeric_limits<T>::infinity()
76     Возвращает answer
79 Записывает в answer.ec значение std::errc::invalid_argument
80 Возвращает answer
```

<a id="sym-1625400"></a>

## boost::charconv::detail::fast_float::detail::rounds_to_nearest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/parse_number.hpp, строка 92 · function

```
BOOST_FORCEINLINE bool boost::charconv::detail::fast_float::detail::rounds_to_nearest()
```

AST · строки 92–149

```
94 Ветка препроцессора — #if (FLT_EVAL_METHOD != 1) && (FLT_EVAL_METHOD != 0)
95   Возвращает false
113 Объявляет — static volatile float fmin = (std::numeric_limits<float>::min)();
114 Объявляет — float fmini = fmin;
130 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_VISUAL_STUDIO
131   Операция — # pragma warning(push)
134   Ветка препроцессора — #elif defined(__clang__)
135     Операция — # pragma clang diagnostic push
136     Операция — # pragma clang diagnostic ignored "-Wfloat-equal"
137     Ветка препроцессора — #elif defined(__GNUC__)
138       Операция — # pragma GCC diagnostic push
139       Операция — # pragma GCC diagnostic ignored "-Wfloat-equal"
141 Возвращает (fmini + 1.0f == 1.0f - fmini)
142 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_VISUAL_STUDIO
143   Операция — # pragma warning(pop)
144   Ветка препроцессора — #elif defined(__clang__)
145     Операция — # pragma clang diagnostic pop
146     Ветка препроцессора — #elif defined(__GNUC__)
147       Операция — # pragma GCC diagnostic pop
```

<a id="sym-1625401"></a>

## boost::charconv::detail::fast_float::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/parse_number.hpp, строка 155 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::charconv::detail::fast_float::from_chars(UC const * first,UC const * last,T & value,chars_format fmt)
```

Возвращает результат from_chars_advanced с аргументами first, last, value, parse_options_t<UC>{fmt}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает from_chars_advanced(first, last, value, parse_options_t<UC>{fmt})
```

<a id="sym-1625402"></a>

## boost::charconv::detail::fast_float::from_chars_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/fast_float/parse_number.hpp, строка 162 · function

```
BOOST_CHARCONV_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::charconv::detail::fast_float::from_chars_advanced(UC const * first,UC const * last,T & value,parse_options_t<UC> options)
```

AST · строки 162–243

```
165 Операция — static_assert (std::is_same<T, double>::value || std::is_same<T, float>::value, "only float and double are supported");
166 Операция — static_assert (std::is_same<UC, char>::value || std::is_same<UC, wchar_t>::value || std::is_same<UC, char16_t>::value || std::is_same<UC, char32_t>::value , "only char, wchar_t, char16_t and char32_t are supported");
171 Объявляет — from_chars_result_t<UC> answer;
172 Ветка препроцессора — #ifdef BOOST_CHARCONV_FASTFLOAT_SKIP_WHITE_SPACE // disabled by default
173   Цикл с условием — while ((first != last) && fast_float::is_space(uint8_t(*first)))
174     Операция — first++
177 Если (first == last)
178   Записывает в answer.ec значение std::errc::invalid_argument
179   Записывает в answer.ptr значение first
180   Возвращает answer
182 Объявляет — parsed_number_string_t<UC> pns = parse_number_string<UC>(first, last, options);
183 Если (!pns.valid)
184   Возвращает detail::parse_infnan(first, last, value)
186 Записывает в answer.ec значение std::errc()
187 Записывает в answer.ptr значение pns.lastmatch
193 Если (binary_format<T>::min_exponent_fast_path() <= pns.exponent && pns.exponent <= binary_format<T>::max_exponent_fast_path() && !pns.too_many_digits)
201   Если (!cpp20_and_in_constexpr() && detail::rounds_to_nearest())
204     Если (pns.mantissa <=binary_format<T>::max_mantissa_fast_path())
205       Записывает в value значение T(pns.mantissa)
206       Если (pns.exponent < 0)
206         Записывает в value значение value / binary_format<T>::exact_power_of_ten(-pns.exponent)
207       Иначе
207         Записывает в value значение value * binary_format<T>::exact_power_of_ten(pns.exponent)
208       Если (pns.negative)
208         Записывает в value значение -value
209       Возвращает answer
211   Иначе
214     Если (pns.exponent >= 0 && pns.mantissa <=binary_format<T>::max_mantissa_fast_path(pns.exponent))
215       Ветка препроцессора — #if defined(__clang__)
217         Если (pns.mantissa == 0)
218           Записывает в value значение pns.negative ? -0. : 0.
219           Возвращает answer
222       Записывает в value значение T(pns.mantissa) * binary_format<T>::exact_power_of_ten(pns.exponent)
223       Если (pns.negative)
223         Записывает в value значение -value
224       Возвращает answer
228 Объявляет — adjusted_mantissa am = compute_float<binary_format<T>>(pns.exponent, pns.mantissa);
229 Если (pns.too_many_digits && am.power2 >= 0)
230   Если (am != compute_float<binary_format<T>>(pns.exponent, pns.mantissa + 1))
231     Записывает в am значение compute_error<binary_format<T>>(pns.exponent, pns.mantissa)
236 Если (am.power2 < 0)
236   Записывает в am значение digit_comp<T>(pns, am)
237 Вызывает to_float(pns.negative, am, value)
239 Если ((pns.mantissa != 0 && am.mantissa == 0 && am.power2 == 0) || am.power2 == binary_format<T>::infinite_power())
240   Записывает в answer.ec значение std::errc::result_out_of_range
242 Возвращает answer
```

<a id="sym-1625403"></a>

## boost::charconv::detail::digit_from_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_integer_impl.hpp, строка 87 · function

```
unsigned char boost::charconv::detail::digit_from_char(char val)
```

AST · строки 87–90

```
89 Возвращает uchar_values[static_cast<unsigned char>(val)]
```

<a id="sym-1625404"></a>

## boost::charconv::detail::from_chars_integer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_integer_impl.hpp, строка 115 · function

```
BOOST_CXX14_CONSTEXPR from_chars_result boost::charconv::detail::from_chars_integer_impl(const char * first,const char * last,Integer & value,int base)
```

AST с фрагментами · строки 115–299

```
117 Объявляет — Unsigned_Integer result = 0;
118 Объявляет — Unsigned_Integer overflow_value = 0;
119 Объявляет — Unsigned_Integer max_digit = 0;
122 Если (!((first <= last) && (base >= 2 && base <= 36)))
124   Возвращает {first, std::errc::invalid_argument}
127 Объявляет — const auto unsigned_base = static_cast<Unsigned_Integer>(base);
131 Объявляет — BOOST_ATTRIBUTE_UNUSED bool is_negative = false;
132 Объявляет — auto next = first;
134 Вложенное определение — BOOST_CHARCONV_IF_CONSTEXPR (is_signed<Integer>::value)
168 Операция — else { if (next != last && (*next == '-' || *next == '+' || *next == ' ')) { return {first, std::errc::invalid_argument}; } #ifdef BOOST_CHARCONV_HAS_INT128 BOOST_IF_CONSTEXPR (std::is_same<Integer, boost::uint128_type>::value) { overflow_value = BOOST_CHARCONV_UINT128_MAX; max_digit = BOOST_CHARCONV_UINT128_MAX; } else #endif { overflow_value = (std::numeric_limits<Unsigned_Integer>::max)(); max_digit = (std::numeric_limits<Unsigned_Integer>::max)(); } }
189 Ветка препроцессора — #ifdef BOOST_CHARCONV_HAS_INT128
190   Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<Integer, boost::int128_type>::value)
202   Операция — else
205 Обновляет overflow_value операцией /= с unsigned_base
206 Обновляет max_digit операцией %= с unsigned_base
210 Если (next == last)
212   Возвращает {first, std::errc::invalid_argument}
215 Объявляет — bool overflowed = false;
217 Объявляет — const std::ptrdiff_t nc = last - next;
220 Ветка препроцессора — #if defined(BOOST_CHARCONV_HAS_INT128) && !defined(__GLIBCXX_TYPE_INT_N_0)
221   Объявляет — constexpr std::ptrdiff_t nd_2 = std::is_same<Integer, boost::int128_type>::value ? 127 : std::is_same<Integer, boost::uint128_type>::value ? 128 : std::numeric_limits<Integer>::digits10;
224   Ветка препроцессора — #else
225     Объявляет — constexpr std::ptrdiff_t nd_2 = std::numeric_limits<Integer>::digits;
228 Объявляет — const auto nd = static_cast<std::ptrdiff_t>(nd_2 * log_2_table[static_cast<std::size_t>(unsigned_base)]);
232 Объявляет — const unsigned char first_digit = digit_from_char(*next);
234 Если (first_digit >= unsigned_base)
236   Возвращает {first, std::errc::invalid_argument}
239 Записывает в result значение static_cast<Unsigned_Integer>(result * unsigned_base + first_digit)
240 Операция — ++next
241 Объявляет — std::ptrdiff_t i = 1;
243 Цикл — for( ; i < nd && i < nc; ++i )
247   Объявляет — const unsigned char current_digit = digit_from_char(*next);
249   Если (current_digit >= unsigned_base)
251     Выходит из ближайшего цикла или switch — break;
254   Записывает в result значение static_cast<Unsigned_Integer>(result * unsigned_base + current_digit)
255   Операция — ++next
258 Цикл — for( ; i < nc; ++i )
260   Объявляет — const unsigned char current_digit = digit_from_char(*next);
262   Если (current_digit >= unsigned_base)
264     Выходит из ближайшего цикла или switch — break;
267   Если (result < overflow_value || (result == overflow_value && current_digit <= max_digit))
269     Записывает в result значение static_cast<Unsigned_Integer>(result * unsigned_base + current_digit)
271   Иначе
274     Записывает в overflowed значение true
277   Операция — ++next
283 Если (overflowed)
285   Возвращает {next, std::errc::result_out_of_range}
288 Записывает в value значение static_cast<Integer>(result)
290 Вложенное определение — BOOST_IF_CONSTEXPR (is_signed<Integer>::value)
298 Возвращает {next, std::errc()}
```

<a id="sym-1625405"></a>

## boost::charconv::detail::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_integer_impl.hpp, строка 311 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::detail::from_chars(const char * first,const char * last,Integer & value,int base=10)
```

AST · строки 311–315

```
313 Операция — using Unsigned_Integer = typename std::make_unsigned<Integer>::type;
314 Возвращает detail::from_chars_integer_impl<Integer, Unsigned_Integer>(first, last, value, base)
```

<a id="sym-1625406"></a>

## boost::charconv::detail::from_chars128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_integer_impl.hpp, строка 319 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::detail::from_chars128(const char * first,const char * last,Integer & value,int base=10)
```

AST · строки 319–323

```
321 Операция — using Unsigned_Integer = boost::uint128_type;
322 Возвращает detail::from_chars_integer_impl<Integer, Unsigned_Integer>(first, last, value, base)
```

<a id="sym-1625407"></a>

## boost::charconv::detail::from_chars128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_integer_impl.hpp, строка 326 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::detail::from_chars128(const char * first,const char * last,uint128 & value,int base=10)
```

AST · строки 326–329

```
328 Возвращает from_chars_integer_impl<uint128, uint128>(first, last, value, base)
```

<a id="sym-1625408"></a>

## boost::charconv::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_result.hpp, строка 25 · function

```
bool boost::charconv::operator ==(const from_chars_result_t<UC> & lhs,const from_chars_result_t<UC> & rhs)
```

AST · строки 25–28

```
27 Возвращает lhs.ptr == rhs.ptr && lhs.ec == rhs.ec
```

<a id="sym-1625409"></a>

## boost::charconv::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_result.hpp, строка 30 · function

```
bool boost::charconv::operator !=(const from_chars_result_t<UC> & lhs,const from_chars_result_t<UC> & rhs)
```

AST · строки 30–33

```
32 Возвращает !(lhs == rhs)
```

<a id="sym-1625410"></a>

## boost::charconv::from_chars_result_t::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/from_chars_result.hpp, строка 35 · function

```
boost::charconv::from_chars_result_t::operator bool() const
```

Границы Ctags · строки 35–35

```
35 Возвращает ec == std::errc{}
```

<a id="sym-1625411"></a>

## boost::charconv::detail::num_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/integer_search_trees.hpp, строка 21 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::num_digits(T x)
```

AST · строки 21–32

```
23 Объявляет — int digits = 0;
25 Цикл с условием — while (x)
27   Обновляет x операцией /= с 10
28   Операция — ++digits
31 Возвращает digits
```

<a id="sym-1625412"></a>

## boost::charconv::detail::num_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/integer_search_trees.hpp, строка 35 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::num_digits(std::uint32_t x)
```

AST · строки 35–76

```
37 Если (x >= UINT32_C(10000))
39   Если (x >= UINT32_C(10000000))
41     Если (x >= UINT32_C(100000000))
43       Если (x >= UINT32_C(1000000000))
45         Возвращает 10
47       Возвращает 9
49     Возвращает 8
52   Иначе
52     Если (x >= UINT32_C(100000))
54       Если (x >= UINT32_C(1000000))
56         Возвращает 7
58       Возвращает 6
60   Возвращает 5
62 Иначе
62   Если (x >= UINT32_C(100))
64     Если (x >= UINT32_C(1000))
66       Возвращает 4
68     Возвращает 3
70   Иначе
70     Если (x >= UINT32_C(10))
72       Возвращает 2
75 Возвращает 1
```

<a id="sym-1625413"></a>

## boost::charconv::detail::num_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/integer_search_trees.hpp, строка 79 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::num_digits(std::uint64_t x)
```

AST · строки 79–158

```
81 Если (x >= UINT64_C(10000000000))
83   Если (x >= UINT64_C(100000000000000))
85     Если (x >= UINT64_C(10000000000000000))
87       Если (x >= UINT64_C(100000000000000000))
89         Если (x >= UINT64_C(1000000000000000000))
91           Если (x >= UINT64_C(10000000000000000000))
93             Возвращает 20
95           Возвращает 19
97         Возвращает 18
99       Возвращает 17
101     Иначе
101       Если (x >= UINT64_C(1000000000000000))
103         Возвращает 16
105     Возвращает 15
107   Если (x >= UINT64_C(1000000000000))
109     Если (x >= UINT64_C(10000000000000))
111       Возвращает 14
113     Возвращает 13
115   Если (x >= UINT64_C(100000000000))
117     Возвращает 12
119   Возвращает 11
121 Иначе
121   Если (x >= UINT64_C(100000))
123     Если (x >= UINT64_C(10000000))
125       Если (x >= UINT64_C(100000000))
127         Если (x >= UINT64_C(1000000000))
129           Возвращает 10
131         Возвращает 9
133       Возвращает 8
135     Если (x >= UINT64_C(1000000))
137       Возвращает 7
139     Возвращает 6
141 Если (x >= UINT64_C(100))
143   Если (x >= UINT64_C(1000))
145     Если (x >= UINT64_C(10000))
147       Возвращает 5
149     Возвращает 4
151   Возвращает 3
153 Если (x >= UINT64_C(10))
155   Возвращает 2
157 Возвращает 1
```

<a id="sym-1625414"></a>

## boost::charconv::detail::num_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/integer_search_trees.hpp, строка 165 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::num_digits(uint128 x)
```

AST с фрагментами · строки 165–187

```
167 Если (x.high == 0)
169   Возвращает num_digits(x.low)
172 Объявляет — BOOST_CHARCONV_CXX14_CONSTEXPR_NO_INLINE uint128 digits_39 = static_cast<uint128>(UINT64_C(10000000000000000000)) * static_cast<uint128>(UINT64_C(10000000000000000000));
174 Объявляет — uint128 current_power_of_10 = digits_39;
176 Цикл — for (int i = 39; i > 0; --i)
178   Если (x >= current_power_of_10)
180     Возвращает i
183   Обновляет current_power_of_10 операцией /= с 10U
186 Возвращает 1
```

<a id="sym-1625415"></a>

## boost::charconv::detail::num_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/integer_search_trees.hpp, строка 204 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR int boost::charconv::detail::num_digits(boost::uint128_type x)
```

AST · строки 204–269

```
208 Объявляет — constexpr boost::uint128_type digits_39 = static_cast<boost::uint128_type>(UINT64_C(10000000000000000000)) * static_cast<boost::uint128_type>(UINT64_C(10000000000000000000));
211 Объявляет — constexpr boost::uint128_type digits_38 = digits_39 / 10;
212 Объявляет — constexpr boost::uint128_type digits_37 = digits_38 / 10;
213 Объявляет — constexpr boost::uint128_type digits_36 = digits_37 / 10;
214 Объявляет — constexpr boost::uint128_type digits_35 = digits_36 / 10;
215 Объявляет — constexpr boost::uint128_type digits_34 = digits_35 / 10;
216 Объявляет — constexpr boost::uint128_type digits_33 = digits_34 / 10;
217 Объявляет — constexpr boost::uint128_type digits_32 = digits_33 / 10;
218 Объявляет — constexpr boost::uint128_type digits_31 = digits_32 / 10;
219 Объявляет — constexpr boost::uint128_type digits_30 = digits_31 / 10;
220 Объявляет — constexpr boost::uint128_type digits_29 = digits_30 / 10;
221 Объявляет — constexpr boost::uint128_type digits_28 = digits_29 / 10;
222 Объявляет — constexpr boost::uint128_type digits_27 = digits_28 / 10;
223 Объявляет — constexpr boost::uint128_type digits_26 = digits_27 / 10;
224 Объявляет — constexpr boost::uint128_type digits_25 = digits_26 / 10;
225 Объявляет — constexpr boost::uint128_type digits_24 = digits_25 / 10;
226 Объявляет — constexpr boost::uint128_type digits_23 = digits_24 / 10;
227 Объявляет — constexpr boost::uint128_type digits_22 = digits_23 / 10;
228 Объявляет — constexpr boost::uint128_type digits_21 = digits_22 / 10;
230 Возвращает (x >= digits_39) ? 39 : (x >= digits_38) ? 38 : (x >= digits_37) ? 37 : (x >= digits_36) ? 36 : (x >= digits_35) ? 35 : (x >= digits_34) ? 34 : (x >= digits_33) ? 33 : (x >= digits_32) ? 32 : (x >= digits_31) ? 31 : (x >= digits_30) ? 30 : (x >= digits_29) ? 29 : (x >= digits_28) ? 28 : (x >= digits_27) ? 27 : (x >= digits_26) ? 26 : (x >= digits_25) ? 25 : (x >= digits_24) ? 24 : (x >= digits_23) ? 23 : (x >= digits_22) ? 22 : (x >= digits_21) ? 21 : (x >= powers_of_10[19]) ? 20 : (x >= powers_of_10[18]) ? 19 : (x >= powers_of_10[17]) ? 18 : (x >= powers_of_10[16]) ? 17 : (x >= powers_of_10[15]) ? 16 : (x >= powers_of_10[14]) ? 15 : (x >= powers_of_10[13]) ? 14 : (x >= powers_of_10[12]) ? 13 : (x >= powers_of_10[11]) ? 12 : (x >= powers_of_10[10]) ? 11 : (x >= powers_of_10[9]) ? 10 : (x >= powers_of_10[8]) ? 9 : (x >= powers_of_10[7]) ? 8 : (x >= powers_of_10[6]) ? 7 : (x >= powers_of_10[5]) ? 6 : (x >= powers_of_10[4]) ? 5 : (x >= powers_of_10[3]) ? 4 : (x >= powers_of_10[2]) ? 3 : (x >= powers_of_10[1]) ? 2 : (x >= powers_of_10[0]) ? 1 : 0
```

<a id="sym-1625416"></a>

## boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/issignaling.hpp, строка 16 · prototype

```
bool issignaling boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(T x)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625417)

<a id="sym-1625417"></a>

## boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/issignaling.hpp, строка 32 · function

```
bool issignaling boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(T x)
```

AST · строки 32–43

```
34 Объявляет — words128 bits;
35 Вызывает std::memcpy(&bits, &x, sizeof(T))
37 Объявляет — std::uint64_t hi_word = bits.hi;
38 Объявляет — std::uint64_t lo_word = bits.lo;
40 Обновляет hi_word операцией ^= с UINT64_C(0x0000800000000000)
41 Обновляет hi_word операцией |= с (lo_word | -lo_word) >> 63
42 Возвращает ((hi_word & INT64_MAX) > UINT64_C(0x7FFF800000000000))
```

<a id="sym-1625418"></a>

## boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/issignaling.hpp, строка 62 · function

```
bool issignaling<std::float16_t> boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(std::float16_t x)
```

AST · строки 62–67

```
64 Объявляет — std::uint16_t bits;
65 Вызывает std::memcpy(&bits, &x, sizeof(std::uint16_t))
66 Возвращает bits >= UINT16_C(0x7D00) && bits < UINT16_C(0x7E00)
```

<a id="sym-1625419"></a>

## boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/issignaling.hpp, строка 74 · function

```
bool issignaling<std::bfloat16_t> boost::charconv::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(std::bfloat16_t x)
```

AST · строки 74–79

```
76 Объявляет — std::uint16_t bits;
77 Вызывает std::memcpy(&bits, &x, sizeof(std::uint16_t))
78 Возвращает bits >= UINT16_C(0x7FA0) && bits < UINT16_C(0x7FC0)
```

<a id="sym-1625420"></a>

## boost::charconv::detail::memcpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/memcpy.hpp, строка 32 · function

```
char * boost::charconv::detail::memcpy(char * dest,const char * src,std::size_t count)
```

AST · строки 32–59

```
34 Если (BOOST_CHARCONV_IS_CONSTANT_EVALUATED(count))
36   Цикл — for (std::size_t i = 0; i < count; ++i)
38     Записывает в *(dest + i) значение *(src + i)
41   Возвращает dest
43 Иначе
48   Ветка препроцессора — #if defined(__GNUC__) && __GNUC__ == 11
49     Цикл — for (std::size_t i = 0; i < count; ++i)
51       Записывает в *(dest + i) значение *(src + i)
54     Возвращает dest
55     Ветка препроцессора — #else
56       Возвращает static_cast<char*>(std::memcpy(dest, src, count))
```

<a id="sym-1625421"></a>

## boost::charconv::detail::is_integer_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 28 · function

```
bool boost::charconv::detail::is_integer_char(char c)
```

AST · строки 28–31

```
30 Возвращает (c >= '0') && (c <= '9')
```

<a id="sym-1625422"></a>

## boost::charconv::detail::is_hex_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 33 · function

```
bool boost::charconv::detail::is_hex_char(char c)
```

AST · строки 33–36

```
35 Возвращает is_integer_char(c) || (((c >= 'a') && (c <= 'f')) || ((c >= 'A') && (c <= 'F')))
```

<a id="sym-1625423"></a>

## boost::charconv::detail::is_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 38 · function

```
bool boost::charconv::detail::is_delimiter(char c,chars_format fmt)
```

AST · строки 38–46

```
40 Если (fmt != chars_format::hex)
42   Возвращает !is_integer_char(c) && c != 'e' && c != 'E'
45 Возвращает !is_hex_char(c) && c != 'p' && c != 'P'
```

<a id="sym-1625424"></a>

## boost::charconv::detail::from_chars_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 48 · function

```
from_chars_result boost::charconv::detail::from_chars_dispatch(const char * first,const char * last,std::uint64_t & value,int base)
```

Возвращает результат boost::charconv::detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает boost::charconv::detail::from_chars(first, last, value, base)
```

<a id="sym-1625425"></a>

## boost::charconv::detail::from_chars_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 53 · function

```
from_chars_result boost::charconv::detail::from_chars_dispatch(const char * first,const char * last,uint128 & value,int base)
```

Возвращает результат boost::charconv::detail::from_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает boost::charconv::detail::from_chars128(first, last, value, base)
```

<a id="sym-1625426"></a>

## boost::charconv::detail::from_chars_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 59 · function

```
from_chars_result boost::charconv::detail::from_chars_dispatch(const char * first,const char * last,boost::uint128_type & value,int base)
```

Возвращает результат boost::charconv::detail::from_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает boost::charconv::detail::from_chars128(first, last, value, base)
```

<a id="sym-1625427"></a>

## boost::charconv::detail::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/parser.hpp, строка 84 · function

```
from_chars_result boost::charconv::detail::parser(const char * first,const char * last,bool & sign,Unsigned_Integer & significand,Integer & exponent,chars_format fmt=chars_format::general)
```

AST · строки 84–463

```
86 Если (first > last)
88   Возвращает {first, std::errc::invalid_argument}
91 Объявляет — auto next = first;
92 Объявляет — bool all_zeros = true;
95 Если (*next == '-')
97   Записывает в sign значение true
98   Операция — ++next
100 Иначе
100   Если (*next == '+')
102     Возвращает {next, std::errc::invalid_argument}
104   Иначе
106     Записывает в sign значение false
114 Если (next != last && (*next == 'i' || *next == 'I'))
116   Операция — ++next
117   Если (next != last && (*next == 'n' || *next == 'N'))
119     Операция — ++next
120     Если (next != last && (*next == 'f' || *next == 'F'))
122       Записывает в significand значение 0
123       Возвращает {next, std::errc::value_too_large}
127   Возвращает {next, std::errc::invalid_argument}
129 Иначе
129   Если (next != last && (*next == 'n' || *next == 'N'))
131     Операция — ++next
132     Если (next != last && (*next == 'a' || *next == 'A'))
134       Операция — ++next
135       Если (next != last && (*next == 'n' || *next == 'N'))
137         Операция — ++next
138         Если (next != last && (*next == '('))
140           Операция — ++next
141           Если (next != last && (*next == 's' || *next == 'S'))
143             Записывает в significand значение 1
144             Возвращает {next, std::errc::not_supported}
146           Иначе
146             Если (next != last && (*next == 'i' || *next == 'I'))
148               Записывает в significand значение 0
149               Возвращает {next, std::errc::not_supported}
152         Иначе
154           Записывает в significand значение 0
155           Возвращает {next, std::errc::not_supported}
160     Возвращает {next, std::errc::invalid_argument}
164 Цикл с условием — while (next != last && *next == '0')
166   Операция — ++next
170 Объявляет — char exp_char;
171 Объявляет — char capital_exp_char;
172 Если (fmt != chars_format::hex)
174   Записывает в exp_char значение 'e'
175   Записывает в capital_exp_char значение 'E'
177 Иначе
179   Записывает в exp_char значение 'p'
180   Записывает в capital_exp_char значение 'P'
183 Если (next == last || *next == exp_char || *next == -capital_exp_char)
185   Записывает в significand значение 0
186   Записывает в exponent значение 0
187   Возвращает {next, std::errc()}
191 Объявляет — constexpr std::size_t significand_buffer_size = limits<Unsigned_Integer>::max_chars10;
192 Объявляет — char significand_buffer[significand_buffer_size] {};
193 Объявляет — std::size_t i = 0;
194 Объявляет — std::size_t dot_position = 0;
195 Объявляет — Integer extra_zeros = 0;
196 Объявляет — Integer leading_zero_powers = 0;
197 Объявляет — const auto char_validation_func = (fmt != boost::charconv::chars_format::hex) ? is_integer_char : is_hex_char;
198 Объявляет — const int base = (fmt != boost::charconv::chars_format::hex) ? 10 : 16;
200 Цикл с условием — while (next != last && char_validation_func(*next) && i < significand_buffer_size)
202   Записывает в all_zeros значение false
203   Записывает в significand_buffer[i] значение *next
204   Операция — ++next
205   Операция — ++i
208 Объявляет — bool fractional = false;
209 Если (next == last)
212   Если (fmt == chars_format::scientific)
214     Возвращает {first, std::errc::invalid_argument}
217   Записывает в exponent значение 0
218   Объявляет — std::size_t offset = i;
220   Объявляет — from_chars_result r = from_chars_dispatch(significand_buffer, significand_buffer + offset, significand, base);
221   Выбор ветви — switch (r.ec)
223     Ветка std::errc::invalid_argument
224       Возвращает {first, std::errc::invalid_argument}
225     Ветка std::errc::result_out_of_range
226       Возвращает {next, std::errc::result_out_of_range}
227     Ветка default
228       Возвращает {next, std::errc()}
231 Иначе
231   Если (*next == '.')
233     Операция — ++next
234     Записывает в fractional значение true
235     Записывает в dot_position значение i
245     Если (all_zeros)
247       Цикл с условием — while (next != last && *next == '0')
249         Операция — ++next
250         Операция — --leading_zero_powers
253       Если (next == last)
255         Записывает в significand значение 0
256         Записывает в exponent значение 0
257         Возвращает {last, std::errc()}
261     Цикл с условием — while (next != last && char_validation_func(*next) && i < significand_buffer_size)
263       Записывает в significand_buffer[i] значение *next
264       Операция — ++next
265       Операция — ++i
269 Если (i == significand_buffer_size)
273   Объявляет — bool found_dot = false;
274   Цикл с условием — while (next != last && (char_validation_func(*next) || *next == '.'))
276     Операция — ++next
277     Если (!fractional && !found_dot)
279       Операция — ++extra_zeros
281     Если (next != last && *next == '.')
283       Записывает в found_dot значение true
288 Если (next == last || is_delimiter(*next, fmt))
290   Если (fmt == chars_format::scientific)
292     Возвращает {first, std::errc::invalid_argument}
294   Если (dot_position != 0 || fractional)
296     Записывает в exponent значение static_cast<Integer>(dot_position) - static_cast<Integer>(i) + extra_zeros + leading_zero_powers
298   Иначе
300     Записывает в exponent значение extra_zeros + leading_zero_powers
302   Объявляет — std::size_t offset = i;
304   Объявляет — from_chars_result r = from_chars_dispatch(significand_buffer, significand_buffer + offset, significand, base);
305   Выбор ветви — switch (r.ec)
307     Ветка std::errc::invalid_argument
308       Возвращает {first, std::errc::invalid_argument}
309     Ветка std::errc::result_out_of_range
310       Возвращает {next, std::errc::result_out_of_range}
311     Ветка default
312       Возвращает {next, std::errc()}
315 Иначе
315   Если (*next == exp_char || *next == capital_exp_char)
318     Если (next == first)
320       Возвращает {next, std::errc::invalid_argument}
323     Операция — ++next
324     Если (fmt == chars_format::fixed)
326       Возвращает {first, std::errc::invalid_argument}
329     Объявляет — std::size_t offset = i;
330     Объявляет — bool round = false;
333     Если (offset > significand_buffer_size)
335       Записывает в offset значение significand_buffer_size - 1
336       Записывает в i значение significand_buffer_size
337       Если (significand_buffer[offset] == '5' || significand_buffer[offset] == '6' || significand_buffer[offset] == '7' || significand_buffer[offset] == '8' || significand_buffer[offset] == '9')
343         Записывает в round значение true
352     Если (offset != 0)
354       Объявляет — from_chars_result r = from_chars_dispatch(significand_buffer, significand_buffer + offset, significand, base);
355       Выбор ветви — switch (r.ec)
357         Ветка std::errc::invalid_argument
358           Возвращает {first, std::errc::invalid_argument}
359         Ветка std::errc::result_out_of_range
360           Возвращает {next, std::errc::result_out_of_range}
361         Ветка default
362           Выходит из ближайшего цикла или switch — break;
365       Если (round)
367         Записывает в significand значение static_cast<Unsigned_Integer>(significand + 1u)
370     Иначе
371       Записывает в significand значение 0
373   Иначе
375     Возвращает {first, std::errc::invalid_argument}
379 Объявляет — constexpr std::size_t exponent_buffer_size = 6;
380 Объявляет — char exponent_buffer[exponent_buffer_size] {};
381 Объявляет — const auto significand_digits = i;
382 Записывает в i значение 0
385 Если (next != last && *next == '-')
387   Записывает в exponent_buffer[i] значение *next
388   Операция — ++next
389   Операция — ++i
391 Иначе
391   Если (next != last && *next == '+')
393     Операция — ++next
397 Цикл с условием — while (next != last && *next == '0')
399   Операция — ++next
403 Цикл с условием — while (next != last && is_integer_char(*next) && i < exponent_buffer_size)
405   Записывает в exponent_buffer[i] значение *next
406   Операция — ++next
407   Операция — ++i
411 Если (next != last && i == exponent_buffer_size)
413   Возвращает {next, std::errc::result_out_of_range}
417 Если (i == 0 || (i == 1 && exponent_buffer[0] == '-'))
419   Если (fractional)
421     Записывает в exponent значение static_cast<Integer>(dot_position - significand_digits)
423   Иначе
425     Записывает в exponent значение extra_zeros
428   Возвращает {next, std::errc()}
431 Объявляет — const auto r = from_chars(exponent_buffer, exponent_buffer + i, exponent);
433 Обновляет exponent операцией += с leading_zero_powers
435 Выбор ветви — switch (r.ec)
437   Ветка std::errc::invalid_argument
438     Возвращает {first, std::errc::invalid_argument}
439   Ветка std::errc::result_out_of_range
440     Возвращает {next, std::errc::result_out_of_range}
441   Ветка default
442     Если (fractional)
446       Если (fmt == chars_format::hex)
449         Обновляет exponent операцией -= с num_digits(significand) - static_cast<Integer>(dot_position)
451       Иначе
453         Обновляет exponent операцией -= с static_cast<Integer>(significand_digits - dot_position)
456     Иначе
458       Обновляет exponent операцией += с extra_zeros
461     Возвращает {next, std::errc()}
```

<a id="sym-1625428"></a>

## boost::charconv::detail::ryu::pow5bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 386 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint32_t boost::charconv::detail::ryu::pow5bits(const uint32_t e)
```

AST · строки 386–390

```
388 Вызывает BOOST_CHARCONV_ASSERT(e <= 1 << 15)
389 Возвращает static_cast<uint32_t>(((e * UINT64_C(163391164108059)) >> 46) + 1)
```

<a id="sym-1625429"></a>

## boost::charconv::detail::ryu::mul_128_256_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 393 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR void boost::charconv::detail::ryu::mul_128_256_shift(const uint64_t * const a,const uint64_t * const b,const uint32_t shift,const uint32_t corr,uint64_t * const result)
```

AST · строки 393–452

```
398 Вызывает BOOST_CHARCONV_ASSERT(shift > 0)
399 Вызывает BOOST_CHARCONV_ASSERT(shift < 256)
400 Объявляет — const unsigned_128_type b00 = static_cast<unsigned_128_type>(a[0]) * b[0];
401 Объявляет — const unsigned_128_type b01 = static_cast<unsigned_128_type>(a[0]) * b[1];
402 Объявляет — const unsigned_128_type b02 = static_cast<unsigned_128_type>(a[0]) * b[2];
403 Объявляет — const unsigned_128_type b03 = static_cast<unsigned_128_type>(a[0]) * b[3];
404 Объявляет — const unsigned_128_type b10 = static_cast<unsigned_128_type>(a[1]) * b[0];
405 Объявляет — const unsigned_128_type b11 = static_cast<unsigned_128_type>(a[1]) * b[1];
406 Объявляет — const unsigned_128_type b12 = static_cast<unsigned_128_type>(a[1]) * b[2];
407 Объявляет — const unsigned_128_type b13 = static_cast<unsigned_128_type>(a[1]) * b[3];
409 Объявляет — const unsigned_128_type s0 = b00;
410 Объявляет — const unsigned_128_type s1 = b01 + b10;
411 Объявляет — const unsigned_128_type c1 = s1 < b01;
412 Объявляет — const unsigned_128_type s2 = b02 + b11;
413 Объявляет — const unsigned_128_type c2 = s2 < b02;
414 Объявляет — const unsigned_128_type s3 = b03 + b12;
415 Объявляет — const unsigned_128_type c3 = s3 < b03;
417 Объявляет — const unsigned_128_type p0 = s0 + (s1 << 64);
418 Объявляет — const unsigned_128_type d0 = p0 < b00;
419 Объявляет — const unsigned_128_type q1 = s2 + (s1 >> 64) + (s3 << 64);
420 Объявляет — const unsigned_128_type d1 = q1 < s2;
421 Объявляет — const unsigned_128_type p1 = q1 + (c1 << 64) + d0;
422 Объявляет — const unsigned_128_type d2 = p1 < q1;
423 Объявляет — const unsigned_128_type p2 = b13 + (s3 >> 64) + c2 + (c3 << 64) + d1 + d2;
425 Если (shift < 128)
427   Объявляет — const unsigned_128_type r0 = corr + ((p0 >> shift) | (p1 << (128 - shift)));
428   Объявляет — const unsigned_128_type r1 = ((p1 >> shift) | (p2 << (128 - shift))) + (r0 < corr);
429   Записывает в result[0] значение static_cast<uint64_t>(r0)
430   Записывает в result[1] значение static_cast<uint64_t>(r0 >> 64)
431   Записывает в result[2] значение static_cast<uint64_t>(r1)
432   Записывает в result[3] значение static_cast<uint64_t>(r1 >> 64)
434 Иначе
434   Если (shift == 128)
436     Объявляет — const unsigned_128_type r0 = corr + p1;
437     Объявляет — const unsigned_128_type r1 = p2 + (r0 < corr);
438     Записывает в result[0] значение static_cast<uint64_t>(r0)
439     Записывает в result[1] значение static_cast<uint64_t>(r0 >> 64)
440     Записывает в result[2] значение static_cast<uint64_t>(r1)
441     Записывает в result[3] значение static_cast<uint64_t>(r1 >> 64)
443   Иначе
445     Объявляет — const unsigned_128_type r0 = corr + ((p1 >> (shift - 128)) | (p2 << (256 - shift)));
446     Объявляет — const unsigned_128_type r1 = (p2 >> (shift - 128)) + (r0 < corr);
447     Записывает в result[0] значение static_cast<uint64_t>(r0)
448     Записывает в result[1] значение static_cast<uint64_t>(r0 >> 64)
449     Записывает в result[2] значение static_cast<uint64_t>(r1)
450     Записывает в result[3] значение static_cast<uint64_t>(r1 >> 64)
```

<a id="sym-1625430"></a>

## boost::charconv::detail::ryu::generic_computePow5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 455 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::ryu::generic_computePow5(const uint32_t i,uint64_t * const result)
```

AST · строки 455–475

```
457 Объявляет — const uint32_t base = i / BOOST_CHARCONV_POW5_TABLE_SIZE;
458 Объявляет — const uint32_t base2 = base * BOOST_CHARCONV_POW5_TABLE_SIZE;
459 Объявляет — const uint64_t* const mul = ryu_tables::GENERIC_POW5_SPLIT[base];
460 Если (i == base2)
462   Записывает в result[0] значение mul[0]
463   Записывает в result[1] значение mul[1]
464   Записывает в result[2] значение mul[2]
465   Записывает в result[3] значение mul[3]
467 Иначе
469   Объявляет — const uint32_t offset = i - base2;
470   Объявляет — const uint64_t* const m = ryu_tables::GENERIC_POW5_TABLE[offset];
471   Объявляет — const uint32_t delta = pow5bits(i) - pow5bits(base2);
472   Объявляет — const uint32_t corr = static_cast<uint32_t>((ryu_tables::POW5_ERRORS[i / 32] >> (2 * (i % 32))) & 3);
473   Вызывает mul_128_256_shift(m, mul, delta, corr, result)
```

<a id="sym-1625431"></a>

## boost::charconv::detail::ryu::generic_computeInvPow5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 478 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::ryu::generic_computeInvPow5(const uint32_t i,uint64_t * const result)
```

AST · строки 478–498

```
480 Объявляет — const uint32_t base = (i + BOOST_CHARCONV_POW5_TABLE_SIZE - 1) / BOOST_CHARCONV_POW5_TABLE_SIZE;
481 Объявляет — const uint32_t base2 = base * BOOST_CHARCONV_POW5_TABLE_SIZE;
482 Объявляет — const uint64_t* const mul = ryu_tables::GENERIC_POW5_INV_SPLIT[base];
483 Если (i == base2)
485   Записывает в result[0] значение mul[0] + 1
486   Записывает в result[1] значение mul[1]
487   Записывает в result[2] значение mul[2]
488   Записывает в result[3] значение mul[3]
490 Иначе
492   Объявляет — const uint32_t offset = base2 - i;
493   Объявляет — const uint64_t* const m = ryu_tables::GENERIC_POW5_TABLE[offset];
494   Объявляет — const uint32_t delta = pow5bits(base2) - pow5bits(i);
495   Объявляет — const uint32_t corr = static_cast<uint32_t>((ryu_tables::POW5_INV_ERRORS[i / 32] >> (2 * (i % 32))) & 3) + UINT32_C(1);
496   Вызывает mul_128_256_shift(m, mul, delta, corr, result)
```

<a id="sym-1625432"></a>

## boost::charconv::detail::ryu::pow5Factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 500 · function

```
BOOST_CXX14_CONSTEXPR uint32_t boost::charconv::detail::ryu::pow5Factor(unsigned_128_type value)
```

AST · строки 500–511

```
502 Цикл — for (uint32_t count = 0; value > 0; ++count)
504   Если (value % 5 != 0)
506     Возвращает count
508   Обновляет value операцией /= с 5
510 Возвращает 0
```

<a id="sym-1625433"></a>

## boost::charconv::detail::ryu::multipleOfPowerOf5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 514 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::ryu::multipleOfPowerOf5(const unsigned_128_type value,const uint32_t p)
```

AST · строки 514–518

```
517 Возвращает pow5Factor(value) >= p
```

<a id="sym-1625434"></a>

## boost::charconv::detail::ryu::multipleOfPowerOf2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 521 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR bool boost::charconv::detail::ryu::multipleOfPowerOf2(const unsigned_128_type value,const uint32_t p)
```

AST · строки 521–524

```
523 Возвращает (value & ((static_cast<unsigned_128_type>(1) << p) - 1)) == 0
```

<a id="sym-1625435"></a>

## boost::charconv::detail::ryu::mulShift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 527 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR unsigned_128_type boost::charconv::detail::ryu::mulShift(const unsigned_128_type m,const uint64_t * const mul,const int32_t j)
```

AST · строки 527–536

```
529 Вызывает BOOST_CHARCONV_ASSERT(j > 128)
530 Объявляет — uint64_t a[2] {};
531 Записывает в a[0] значение static_cast<uint64_t>(m)
532 Записывает в a[1] значение static_cast<uint64_t>(m >> 64)
533 Объявляет — uint64_t result[4] {};
534 Вызывает mul_128_256_shift(a, mul, static_cast<uint32_t>(j), 0, result)
535 Возвращает (static_cast<unsigned_128_type>(result[1]) << 64) | result[0]
```

<a id="sym-1625436"></a>

## boost::charconv::detail::ryu::log10Pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 539 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint32_t boost::charconv::detail::ryu::log10Pow2(const int32_t e)
```

AST · строки 539–545

```
542 Вызывает BOOST_CHARCONV_ASSERT(e >= 0)
543 Вызывает BOOST_CHARCONV_ASSERT(e <= 1 << 15)
544 Возвращает static_cast<uint32_t>((static_cast<uint64_t>(e) * UINT64_C(169464822037455)) >> 49)
```

<a id="sym-1625437"></a>

## boost::charconv::detail::ryu::log10Pow5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/generic_128.hpp, строка 548 · function

```
BOOST_CHARCONV_CXX14_CONSTEXPR uint32_t boost::charconv::detail::ryu::log10Pow5(const int32_t e)
```

AST · строки 548–554

```
551 Вызывает assert(e >= 0)
552 Вызывает assert(e <= 1 << 15)
553 Возвращает static_cast<uint32_t>((static_cast<uint64_t>(e) * UINT64_C(196742565691928)) >> 48)
```

<a id="sym-1625438"></a>

## boost::charconv::detail::ryu::s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 35 · function

```
char * boost::charconv::detail::ryu::s(unsigned_128_type v)
```

AST · строки 35–45

```
36 Объявляет — int len = num_digits(v);
37 Объявляет — char* b = static_cast<char*>(malloc((len + 1) * sizeof(char)));
38 Цикл — for (int i = 0; i < len; i++)
39   Объявляет — const uint32_t c = static_cast<uint32_t>(v % 10);
40   Обновляет v операцией /= с 10
41   Записывает в b[len - 1 - i] значение static_cast<char>('0' + c)
43 Записывает в b[len] значение 0
44 Возвращает b
```

<a id="sym-1625439"></a>

## boost::charconv::detail::ryu::generic_binary_to_decimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 48 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::generic_binary_to_decimal(const unsigned_128_type bits,const uint32_t mantissaBits,const uint32_t exponentBits,const bool explicitLeadingBit)
```

AST · строки 48–283

```
52 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
53   Вызывает printf("IN=")
54   Цикл — for (int32_t bit = 127; bit >= 0; --bit)
56     Вызывает printf("%u", static_cast<uint32_t>((bits >> bit) & 1))
58   Вызывает printf("\n")
61 Объявляет — const uint32_t bias = (1u << (exponentBits - 1)) - 1;
62 Объявляет — const bool ieeeSign = ((bits >> (mantissaBits + exponentBits)) & 1) != 0;
63 Объявляет — const unsigned_128_type ieeeMantissa = bits & ((one << mantissaBits) - 1);
64 Объявляет — const uint32_t ieeeExponent = static_cast<uint32_t>((bits >> mantissaBits) & ((one << exponentBits) - 1u));
66 Если (ieeeExponent == 0 && ieeeMantissa == 0)
68   Объявляет — struct floating_decimal_128 fd {0, 0, ieeeSign};
69   Возвращает fd
71 Если (ieeeExponent == ((1u << exponentBits) - 1u))
73   Объявляет — struct floating_decimal_128 fd;
74   Записывает в fd.mantissa значение explicitLeadingBit ? ieeeMantissa & ((one << (mantissaBits - 1)) - 1) : ieeeMantissa
75   Записывает в fd.exponent значение fd128_exceptional_exponent
76   Записывает в fd.sign значение ieeeSign
77   Возвращает fd
80 Объявляет — int32_t e2;
81 Объявляет — unsigned_128_type m2;
83 Если (explicitLeadingBit)
86   Если (ieeeExponent == 0)
88     Записывает в e2 значение static_cast<int32_t>(1 - bias - mantissaBits + 1 - 2)
90   Иначе
92     Записывает в e2 значение static_cast<int32_t>(ieeeExponent - bias - mantissaBits + 1 - 2)
94   Записывает в m2 значение ieeeMantissa
96 Иначе
98   Если (ieeeExponent == 0)
100     Записывает в e2 значение static_cast<int32_t>(1 - bias - mantissaBits - 2)
101     Записывает в m2 значение ieeeMantissa
102   Иначе
104     Записывает в e2 значение static_cast<int32_t>(ieeeExponent - bias - mantissaBits - 2U)
105     Записывает в m2 значение (one << mantissaBits) | ieeeMantissa
108 Объявляет — const bool even = (m2 & 1) == 0;
109 Объявляет — const bool acceptBounds = even;
111 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
112   Вызывает printf("-> %s %s * 2^%d\n", ieeeSign ? "-" : "+", s(m2), e2 + 2)
116 Объявляет — const unsigned_128_type mv = 4 * m2;
118 Объявляет — const uint32_t mmShift = (ieeeMantissa != (explicitLeadingBit ? one << (mantissaBits - 1) : 0)) || (ieeeExponent == 0);
123 Объявляет — unsigned_128_type vr;
124 Объявляет — unsigned_128_type vp;
125 Объявляет — unsigned_128_type vm;
126 Объявляет — int32_t e10;
127 Объявляет — bool vmIsTrailingZeros = false;
128 Объявляет — bool vrIsTrailingZeros = false;
129 Если (e2 >= 0)
133   Объявляет — const uint32_t q = log10Pow2(e2) - (e2 > 3);
134   Записывает в e10 значение static_cast<int32_t>(q)
135   Объявляет — const int32_t k = BOOST_CHARCONV_POW5_INV_BITCOUNT + static_cast<int32_t>(pow5bits(q)) - 1;
136   Объявляет — const int32_t i = -e2 + static_cast<int32_t>(q) + k;
137   Объявляет — uint64_t pow5[4];
138   Вызывает generic_computeInvPow5(q, pow5)
139   Записывает в vr значение mulShift(4 * m2, pow5, i)
140   Записывает в vp значение mulShift(4 * m2 + 2, pow5, i)
141   Записывает в vm значение mulShift(4 * m2 - 1 - mmShift, pow5, i)
143   Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
144     Вызывает printf("%s * 2^%d / 10^%d\n", s(mv), e2, q)
145     Вызывает printf("V+=%s\nV =%s\nV-=%s\n", s(vp), s(vr), s(vm))
149   Если (q <= 55)
152     Если (mv % 5 == 0)
154       Записывает в vrIsTrailingZeros значение multipleOfPowerOf5(mv, q - 1)
156     Иначе
156       Если (acceptBounds)
161         Записывает в vmIsTrailingZeros значение multipleOfPowerOf5(mv - 1 - mmShift, q)
163       Иначе
166         Обновляет vp операцией -= с multipleOfPowerOf5(mv + 2, q)
170 Иначе
173   Объявляет — const uint32_t q = log10Pow5(-e2) - static_cast<uint32_t>(-e2 > 1);
174   Записывает в e10 значение static_cast<int32_t>(q) + e2
175   Объявляет — const int32_t i = -e2 - static_cast<int32_t>(q);
176   Объявляет — const int32_t k = static_cast<int32_t>(pow5bits(static_cast<uint32_t>(i))) - BOOST_CHARCONV_POW5_BITCOUNT;
177   Объявляет — const int32_t j = static_cast<int32_t>(q) - k;
178   Объявляет — uint64_t pow5[4];
179   Вызывает generic_computePow5(static_cast<uint32_t>(i), pow5)
180   Записывает в vr значение mulShift(4 * m2, pow5, j)
181   Записывает в vp значение mulShift(4 * m2 + 2, pow5, j)
182   Записывает в vm значение mulShift(4 * m2 - 1 - mmShift, pow5, j)
184   Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
185     Вызывает printf("%s * 5^%d / 10^%d\n", s(mv), -e2, q)
186     Вызывает printf("%d %d %d %d\n", q, i, k, j)
187     Вызывает printf("V+=%s\nV =%s\nV-=%s\n", s(vp), s(vr), s(vm))
190   Если (q <= 1)
194     Записывает в vrIsTrailingZeros значение true
195     Если (acceptBounds)
198       Записывает в vmIsTrailingZeros значение mmShift == 1
200     Иначе
203       Операция — --vp
206   Иначе
206     Если (q < 127)
213       Записывает в vrIsTrailingZeros значение multipleOfPowerOf2(mv, q - 1)
215       Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
216         Вызывает printf("vr is trailing zeros=%s\n", vrIsTrailingZeros ? "true" : "false")
221 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
222   Вызывает printf("e10=%d\n", e10)
223   Вызывает printf("V+=%s\nV =%s\nV-=%s\n", s(vp), s(vr), s(vm))
224   Вызывает printf("vm is trailing zeros=%s\n", vmIsTrailingZeros ? "true" : "false")
225   Вызывает printf("vr is trailing zeros=%s\n", vrIsTrailingZeros ? "true" : "false")
229 Объявляет — uint32_t removed = 0;
230 Объявляет — uint8_t lastRemovedDigit = 0;
231 Объявляет — unsigned_128_type output;
233 Цикл с условием — while (vp / 10 > vm / 10)
235   Обновляет vmIsTrailingZeros операцией &= с vm % 10 == 0
236   Обновляет vrIsTrailingZeros операцией &= с lastRemovedDigit == 0
237   Записывает в lastRemovedDigit значение static_cast<uint8_t>(vr % 10)
238   Обновляет vr операцией /= с 10
239   Обновляет vp операцией /= с 10
240   Обновляет vm операцией /= с 10
241   Операция — ++removed
244 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
245   Вызывает printf("V+=%s\nV =%s\nV-=%s\n", s(vp), s(vr), s(vm))
246   Вызывает printf("d-10=%s\n", vmIsTrailingZeros ? "true" : "false")
249 Если (vmIsTrailingZeros)
251   Цикл с условием — while (vm % 10 == 0)
253     Обновляет vrIsTrailingZeros операцией &= с lastRemovedDigit == 0
254     Записывает в lastRemovedDigit значение static_cast<uint8_t>(vr % 10)
255     Обновляет vr операцией /= с 10
256     Обновляет vp операцией /= с 10
257     Обновляет vm операцией /= с 10
258     Операция — ++removed
262 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
263   Вызывает printf("%s %d\n", s(vr), lastRemovedDigit)
264   Вызывает printf("vr is trailing zeros=%s\n", vrIsTrailingZeros ? "true" : "false")
267 Если (vrIsTrailingZeros && (lastRemovedDigit == 5) && (vr % 2 == 0))
270   Записывает в lastRemovedDigit значение 4
273 Записывает в output значение vr + static_cast<unsigned_128_type>((vr == vm && (!acceptBounds || !vmIsTrailingZeros)) || (lastRemovedDigit >= 5))
274 Объявляет — const int32_t exp = e10 + static_cast<int32_t>(removed);
276 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
277   Вызывает printf("V+=%s\nV =%s\nV-=%s\n", s(vp), s(vr), s(vm))
278   Вызывает printf("O=%s\n", s(output))
279   Вызывает printf("EXP=%d\n", exp)
282 Возвращает {output, exp, ieeeSign}
```

<a id="sym-1625440"></a>

## boost::charconv::detail::ryu::copy_special_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 285 · function

```
int boost::charconv::detail::ryu::copy_special_str(char * result,const std::ptrdiff_t result_size,const struct floating_decimal_128 fd)
```

AST · строки 285–362

```
287 Если (fd.sign)
289   Записывает в *result значение '-'
290   Операция — ++result
293 Если (fd.mantissa)
295   Если (fd.sign)
297     Если (fd.mantissa == static_cast<unsigned_128_type>(2305843009213693952) || fd.mantissa == static_cast<unsigned_128_type>(6917529027641081856) || fd.mantissa == static_cast<unsigned_128_type>(1) << 110)
301       Если (result_size >= 10)
303         Вызывает std::memcpy(result, "nan(snan)", 9)
304         Возвращает 10
306       Иначе
308         Возвращает -1
311     Иначе
313       Если (result_size >= 9)
315         Вызывает std::memcpy(result, "nan(ind)", 8)
316         Возвращает 9
318       Иначе
320         Возвращает -1
324   Иначе
326     Если (fd.mantissa == static_cast<unsigned_128_type>(2305843009213693952) || fd.mantissa == static_cast<unsigned_128_type>(6917529027641081856) || fd.mantissa == static_cast<unsigned_128_type>(1) << 110)
330       Если (result_size >= 9)
332         Вызывает std::memcpy(result, "nan(snan)", 9)
333         Возвращает 9
335       Иначе
337         Возвращает -1
340     Иначе
342       Если (result_size >= 3)
344         Вызывает std::memcpy(result, "nan", 3)
345         Возвращает 3
347       Иначе
349         Возвращает -1
355 Если (result_size >= 3 + static_cast<std::ptrdiff_t>(fd.sign))
357   Вызывает memcpy(result, "inf", 3)
358   Возвращает static_cast<int>(fd.sign) + 3
361 Возвращает -1
```

<a id="sym-1625441"></a>

## boost::charconv::detail::ryu::generic_to_chars_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 364 · function

```
int boost::charconv::detail::ryu::generic_to_chars_fixed(const struct floating_decimal_128 v,char * result,const ptrdiff_t result_size,int precision)
```

AST · строки 364–503

```
366 Если (v.exponent == fd128_exceptional_exponent)
368   Возвращает copy_special_str(result, result_size, v)
372 Если (v.sign)
374   Записывает в *result++ значение '-'
377 Объявляет — unsigned_128_type output = v.mantissa;
378 Объявляет — const auto r = to_chars_128integer_impl(result, result + result_size, output);
379 Если (r.ec != std::errc())
381   Возвращает -static_cast<int>(r.ec)
384 Объявляет — auto current_len = static_cast<int>(r.ptr - result);
386 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
387   Объявляет — char* man_print = s(v.mantissa);
388   Операция — std::cerr << "Exp: " << v.exponent << "\nMantissa: " << man_print << "\nMan len: " << current_len << std::endl
391   Вызывает free(man_print)
394 Если (v.exponent == 0)
397   Если (precision > 0)
399     Записывает в result[current_len++] значение '.'
400     Вызывает memset(result+current_len, '0', static_cast<size_t>(precision))
401     Обновляет current_len операцией += с precision
402     Записывает в precision значение 0
405 Иначе
405   Если (v.exponent > 0)
409     Если (current_len + v.exponent > result_size)
411       Возвращает -static_cast<int>(std::errc::value_too_large)
414     Записывает в result значение r.ptr
415     Вызывает memset(result, '0', static_cast<std::size_t>(v.exponent))
416     Обновляет result операцией += с static_cast<std::size_t>(v.exponent)
417     Записывает в *result++ значение '.'
418     Обновляет current_len операцией += с v.exponent + 1
420   Иначе
420     Если ((-v.exponent) < current_len)
423       Если (current_len + v.exponent + 1 > result_size)
425         Возвращает -static_cast<int>(std::errc::result_out_of_range)
428       Вызывает memmove(result + current_len + v.exponent + 1, result + current_len + v.exponent, static_cast<std::size_t>(-v.exponent))
429       Объявляет — const auto shift = result + current_len + v.exponent;
430       Объявляет — const auto shift_width = (shift - result) + 1;
431       Вызывает memcpy(shift, ".", 1U)
432       Операция — ++current_len
433       Если (current_len - shift_width > precision)
435         Если (precision > 0)
437           Записывает в current_len значение static_cast<int>(shift_width) + precision
440         Записывает в precision значение 0
443         Объявляет — const auto round_val = result[current_len];
444         Записывает в result[current_len] значение '\0'
448         Если (round_val >= '5')
450           Объявляет — auto current_spot = current_len - 1;
451           Объявляет — bool continue_rounding = true;
452           Цикл с условием — while (result[current_spot] != '.' && continue_rounding)
454             Если (result[current_spot] < '9')
456               Записывает в result[current_spot] значение static_cast<char>(static_cast<int>(result[current_spot]) + 1)
457               Записывает в continue_rounding значение false
459             Иначе
461               Записывает в result[current_spot] значение '0'
462               Записывает в continue_rounding значение true
464             Операция — --current_spot
466           Вызывает BOOST_CHARCONV_ASSERT(!continue_rounding)
469       Иначе
471         Обновляет precision операцией -= с current_len - static_cast<int>(shift_width)
472         Обновляет result операцией += с current_len + v.exponent + 1
475     Иначе
478       Если (-v.exponent + 2 > result_size)
480         Возвращает -static_cast<int>(std::errc::value_too_large)
483       Вызывает memmove(result - v.exponent - current_len + 2, result, static_cast<std::size_t>(current_len))
484       Вызывает memcpy(result, "0.", 2U)
485       Вызывает memset(result + 2, '0', static_cast<std::size_t>(0 - v.exponent - current_len))
486       Записывает в current_len значение -v.exponent + 2
487       Обновляет precision операцией -= с current_len - 2
488       Обновляет result операцией += с current_len
491 Если (precision > 0)
493   Если (current_len + precision > result_size)
495     Возвращает -static_cast<int>(std::errc::result_out_of_range)
498   Вызывает memset(result, '0', static_cast<std::size_t>(precision))
499   Обновляет current_len операцией += с precision
502 Возвращает current_len + static_cast<int>(v.sign)
```

<a id="sym-1625442"></a>

## boost::charconv::detail::ryu::generic_to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 512 · function

```
int boost::charconv::detail::ryu::generic_to_chars(const struct floating_decimal_128 v,char * result,const ptrdiff_t result_size,chars_format fmt=chars_format::general,int precision=-1)
```

AST · строки 512–679

```
515 Если (v.exponent == fd128_exceptional_exponent)
517   Возвращает copy_special_str(result, result_size, v)
520 Объявляет — unsigned_128_type output = v.mantissa;
521 Объявляет — const uint32_t olength = static_cast<uint32_t>(num_digits(output));
523 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
524   Вызывает printf("DIGITS=%s\n", s(v.mantissa))
525   Вызывает printf("OLEN=%u\n", olength)
526   Вызывает printf("EXP=%u\n", v.exponent + olength)
530 Если (fmt == chars_format::general)
532   Объявляет — const int64_t exp = v.exponent + static_cast<int64_t>(olength);
533   Если (std::abs(exp) <= olength)
535     Объявляет — auto ptr = generic_to_chars_fixed(v, result, result_size, precision);
536     Если (ptr >= 1 && result[ptr - 1] == '0')
538       Операция — --ptr
539       Цикл с условием — while (ptr > 0 && result[ptr] == '0')
541         Операция — --ptr
543       Операция — ++ptr
545     Возвращает ptr
550 Объявляет — size_t index = 0;
551 Если (v.sign)
553   Записывает в result[index++] значение '-'
556 Если (index + olength > static_cast<size_t>(result_size))
558   Возвращает -static_cast<int>(std::errc::value_too_large)
560 Иначе
560   Если (olength == 0)
562     Возвращает -2
565 Цикл — for (uint32_t i = 0; i < olength - 1; ++i)
567   Объявляет — const auto c = static_cast<uint32_t>(output % 10);
568   Обновляет output операцией /= с 10
569   Записывает в result[index + olength - i] значение static_cast<char>('0' + c)
571 Вызывает BOOST_CHARCONV_ASSERT(output < 10)
572 Записывает в result[index] значение static_cast<char>('0' + static_cast<uint32_t>(output % 10))
575 Если (olength > 1)
577   Записывает в result[index + 1] значение '.'
578   Обновляет index операцией += с olength + 1
580 Иначе
582   Операция — ++index
586 Если (precision != -1)
588   Если (static_cast<size_t>(precision) < index)
590     Если (fmt != chars_format::scientific)
592       Записывает в index значение static_cast<size_t>(precision) + 1 + static_cast<size_t>(v.sign)
594     Иначе
596       Записывает в index значение static_cast<size_t>(precision) + 2 + static_cast<size_t>(v.sign)
600     Если (result[index] >= '5' && index < olength + 1 + static_cast<size_t>(v.sign))
602       Объявляет — bool continue_rounding = false;
603       Объявляет — auto current_index = index;
604       Тело цикла — do
606         Операция — --current_index
607         Если (result[current_index] == '9')
609           Записывает в continue_rounding значение true
610           Записывает в result[current_index] значение '0'
612         Иначе
614           Записывает в continue_rounding значение false
615           Записывает в result[current_index] значение static_cast<char>(result[current_index] + static_cast<char>(1))
604       Условие продолжения — (continue_rounding && current_index > 2)
621     Если (fmt != chars_format::scientific)
623       Цикл с условием — while (result[index - 1] == '0')
625         Операция — --index
628     Иначе
631       Если (precision + 1 > static_cast<int>(olength))
633         Записывает в result[index - 1] значение '0'
637   Иначе
637     Если (static_cast<size_t>(precision) > index)
640       Возвращает -1
645 Записывает в result[index++] значение 'e'
646 Объявляет — int32_t exp = v.exponent + static_cast<int32_t>(olength) - 1;
647 Если (exp < 0)
649   Записывает в result[index++] значение '-'
650   Записывает в exp значение -exp
652 Иначе
654   Записывает в result[index++] значение '+'
657 Объявляет — uint32_t elength = static_cast<uint32_t>(num_digits(exp));
658 Цикл — for (uint32_t i = 0; i < elength; ++i)
661   Если (elength == 1)
663     Записывает в result[index + elength - 1 - i] значение '0'
664     Операция — ++index
667   Объявляет — const uint32_t c = static_cast<uint32_t>(exp % 10);
668   Обновляет exp операцией /= с 10
669   Записывает в result[index + elength - 1 - i] значение static_cast<char>('0' + c)
671 Если (elength == 0)
673   Записывает в result[index++] значение '0'
674   Записывает в result[index++] значение '0'
677 Обновляет index операцией += с elength
678 Возвращает static_cast<int>(index)
```

<a id="sym-1625443"></a>

## boost::charconv::detail::ryu::float_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 681 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::float_to_fd128(float f)
```

AST · строки 681–687

```
683 Операция — static_assert(sizeof(float) == sizeof(uint32_t), "Float is not 32 bits");
684 Объявляет — uint32_t bits = 0;
685 Вызывает std::memcpy(&bits, &f, sizeof(float))
686 Возвращает generic_binary_to_decimal(bits, 23, 8, false)
```

<a id="sym-1625444"></a>

## boost::charconv::detail::ryu::double_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 689 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::double_to_fd128(double d)
```

AST · строки 689–695

```
691 Операция — static_assert(sizeof(double) == sizeof(uint64_t), "Double is not 64 bits");
692 Объявляет — uint64_t bits = 0;
693 Вызывает std::memcpy(&bits, &d, sizeof(double))
694 Возвращает generic_binary_to_decimal(bits, 52, 11, false)
```

<a id="sym-1625445"></a>

## boost::charconv::detail::ryu::float16_t_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 701 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::float16_t_to_fd128(std::float16_t f)
```

AST · строки 701–706

```
703 Объявляет — uint16_t bits = 0;
704 Вызывает std::memcpy(&bits, &f, sizeof(std::float16_t))
705 Возвращает generic_binary_to_decimal(bits, 10, 5, false)
```

<a id="sym-1625446"></a>

## boost::charconv::detail::ryu::float16_t_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 712 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::float16_t_to_fd128(std::bfloat16_t f)
```

AST · строки 712–717

```
714 Объявляет — uint16_t bits = 0;
715 Вызывает std::memcpy(&bits, &f, sizeof(std::bfloat16_t))
716 Возвращает generic_binary_to_decimal(bits, 7, 8, false)
```

<a id="sym-1625447"></a>

## boost::charconv::detail::ryu::long_double_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 723 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::long_double_to_fd128(long double d)
```

AST · строки 723–743

```
725 Ветка препроцессора — #ifdef BOOST_CHARCONV_HAS_INT128
726   Объявляет — unsigned_128_type bits = 0;
727   Вызывает std::memcpy(&bits, &d, sizeof(long double))
728   Ветка препроцессора — #else
729     Объявляет — trivial_uint128 trivial_bits;
730     Вызывает std::memcpy(&trivial_bits, &d, sizeof(long double))
731     Объявляет — unsigned_128_type bits {trivial_bits};
734 Ветка препроцессора — #ifdef BOOST_CHARCONV_DEBUG
739   Обновляет bits операцией &= с (one << 80) - 1
742 Возвращает generic_binary_to_decimal(bits, 64, 15, true)
```

<a id="sym-1625448"></a>

## boost::charconv::detail::ryu::long_double_to_fd128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/ryu/ryu_generic_128.hpp, строка 747 · function

```
struct:floating_decimal_128 boost::charconv::detail::ryu::long_double_to_fd128(long double d)
```

AST · строки 747–761

```
749 Объявляет — unsigned_128_type bits = 0;
750 Вызывает std::memcpy(&bits, &d, sizeof(long double))
752 Ветка препроцессора — #if LDBL_MANT_DIG == 113 // binary128 (e.g. ARM, S390X, PPC64LE)
753   Ветка препроцессора — # ifdef __PPC64__
754     Возвращает generic_binary_to_decimal(bits, 112, 15, false)
755     Ветка препроцессора — # else
756       Возвращает generic_binary_to_decimal(bits, 112, 15, true)
758   Ветка препроцессора — #elif LDBL_MANT_DIG == 106 // ibm128 (e.g. PowerPC)
759     Возвращает generic_binary_to_decimal(bits, 105, 11, true)
```

<a id="sym-1625449"></a>

## boost::charconv::detail::decompose32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 64 · function

```
BOOST_CHARCONV_CONSTEXPR char * boost::charconv::detail::decompose32(std::uint32_t value,char * buffer)
```

AST · строки 64–77

```
66 Объявляет — constexpr auto mask = (std::uint64_t(1) << 57) - 1;
67 Объявляет — auto y = value * std::uint64_t(1441151881);
69 Цикл — for (std::size_t i {}; i < 10; i += 2)
71   Вызывает boost::charconv::detail::memcpy(buffer + i, radix_table + static_cast<std::size_t>(y >> 57) * 2, 2)
72   Обновляет y операцией &= с mask
73   Обновляет y операцией *= с 100
76 Возвращает buffer + 10
```

<a id="sym-1625450"></a>

## boost::charconv::detail::to_chars_integer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 85 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::detail::to_chars_integer_impl(char * first,char * last,Integer value)
```

AST с фрагментами · строки 85–210

```
87 Операция — using Unsigned_Integer = typename std::make_unsigned<Integer>::type;
88 Объявляет — Unsigned_Integer unsigned_value {};
90 Объявляет — char buffer[10] {};
91 Объявляет — int converted_value_digits {};
92 Объявляет — bool is_negative = false;
94 Если (first > last)
96   Возвращает {last, std::errc::invalid_argument}
100 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_signed<Integer>::value)
112 Операция — else { unsigned_value = static_cast<Unsigned_Integer>(value)
```

<a id="sym-1625451"></a>

## boost::charconv::detail::to_chars_128integer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 218 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::detail::to_chars_128integer_impl(char * first,char * last,Integer value)
```

AST с фрагментами · строки 218–302

```
220 Ветка препроцессора — #ifdef BOOST_CHARCONV_HAS_INT128
221   Операция — using Unsigned_Integer = boost::uint128_type;
222   Ветка препроцессора — #else
223     Операция — using Unsigned_Integer = uint128;
226 Объявляет — Unsigned_Integer unsigned_value {};
228 Объявляет — const std::ptrdiff_t user_buffer_size = last - first;
229 Объявляет — BOOST_ATTRIBUTE_UNUSED bool is_negative = false;
231 Если (first > last)
233   Возвращает {last, std::errc::invalid_argument}
237 Ветка препроцессора — #ifdef BOOST_CHARCONV_HAS_INT128
238   Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<boost::int128_type, Integer>::value)
250   Операция — else
253 Записывает в unsigned_value значение static_cast<Unsigned_Integer>(value)
256 Объявляет — auto converted_value = static_cast<Unsigned_Integer>(unsigned_value);
258 Объявляет — const int converted_value_digits = num_digits(converted_value);
260 Если (converted_value_digits > user_buffer_size)
262   Возвращает {last, std::errc::value_too_large}
265 Если (is_negative)
267   Записывает в *first++ значение '-'
271 Если (converted_value < (std::numeric_limits<std::uint64_t>::max)())
273   Возвращает to_chars_integer_impl(first, last, static_cast<std::uint64_t>(value))
276 Объявляет — constexpr std::uint32_t ten_9 = UINT32_C(1000000000);
277 Объявляет — char buffer[5][10] {};
278 Объявляет — int num_chars[5] {};
279 Объявляет — int i = 0;
281 Цикл с условием — while (converted_value != 0)
283   Объявляет — auto digits = static_cast<std::uint32_t>(converted_value % ten_9);
284   Записывает в num_chars[i] значение num_digits(digits)
285   Вызывает decompose32(digits, buffer[i])
286   Записывает в converted_value значение (converted_value - digits) / ten_9
287   Операция — ++i
290 Операция — --i
291 Объявляет — auto offset = static_cast<std::size_t>(num_chars[i]);
292 Вызывает boost::charconv::detail::memcpy(first, buffer[i] + 10 - offset, offset)
294 Цикл с условием — while (i > 0)
296   Операция — --i
297   Вызывает boost::charconv::detail::memcpy(first + offset, buffer[i] + 1, 9)
298   Обновляет offset операцией += с 9
301 Возвращает {first + converted_value_digits, std::errc()}
```

<a id="sym-1625452"></a>

## boost::charconv::detail::to_chars_integer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 316 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::detail::to_chars_integer_impl(char * first,char * last,Integer value,int base)
```

AST с фрагментами · строки 316–420

```
318 Если (!((first <= last) && (base >= 2 && base <= 36)))
320   Возвращает {last, std::errc::invalid_argument}
323 Если (value == 0)
325   Записывает в *first++ значение '0'
326   Возвращает {first, std::errc()}
329 Объявляет — Unsigned_Integer unsigned_value {};
330 Объявляет — const auto unsigned_base = static_cast<Unsigned_Integer>(base);
332 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_signed<Integer>::value)
344 Операция — else { unsigned_value = static_cast<Unsigned_Integer>(value)
```

<a id="sym-1625453"></a>

## boost::charconv::detail::to_chars_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 433 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::detail::to_chars_int(char * first,char * last,Integer value,int base=10)
```

AST · строки 433–442

```
435 Операция — using Unsigned_Integer = typename std::make_unsigned<Integer>::type;
436 Если (base == 10)
438   Возвращает to_chars_integer_impl(first, last, value)
441 Возвращает to_chars_integer_impl<Integer, Unsigned_Integer>(first, last, value, base)
```

<a id="sym-1625454"></a>

## boost::charconv::detail::to_chars128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_integer_impl.hpp, строка 446 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::detail::to_chars128(char * first,char * last,Integer value,int base=10)
```

AST · строки 446–454

```
448 Если (base == 10)
450   Возвращает to_chars_128integer_impl(first, last, value)
453 Возвращает to_chars_integer_impl<Integer, boost::uint128_type>(first, last, value, base)
```

<a id="sym-1625455"></a>

## boost::charconv::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_result.hpp, строка 19 · function

```
bool boost::charconv::operator ==(const to_chars_result & lhs,const to_chars_result & rhs)
```

AST · строки 19–22

```
21 Возвращает lhs.ptr == rhs.ptr && lhs.ec == rhs.ec
```

<a id="sym-1625456"></a>

## boost::charconv::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_result.hpp, строка 24 · function

```
bool boost::charconv::operator !=(const to_chars_result & lhs,const to_chars_result & rhs)
```

AST · строки 24–27

```
26 Возвращает !(lhs == rhs)
```

<a id="sym-1625457"></a>

## boost::charconv::to_chars_result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/to_chars_result.hpp, строка 29 · function

```
boost::charconv::to_chars_result::operator bool() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ec == std::errc{}
```

<a id="sym-1625458"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 22 · prototype

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,bool & value,int base=10)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625459"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 23 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,char & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625460"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 27 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,signed char & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625461"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 31 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,unsigned char & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625462"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 35 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,short & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625463"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 39 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,unsigned short & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625464"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 43 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,int & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625465"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 47 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,unsigned int & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625466"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 51 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,long & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625467"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 55 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,unsigned long & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625468"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 59 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,long long & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625469"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 63 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,unsigned long long & value,int base=10)
```

Возвращает результат detail::from_chars с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает detail::from_chars(first, last, value, base)
```

<a id="sym-1625470"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 69 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,boost::int128_type & value,int base=10)
```

Возвращает результат detail::from_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает detail::from_chars128(first, last, value, base)
```

<a id="sym-1625471"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 73 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(const char * first,const char * last,boost::uint128_type & value,int base=10)
```

Возвращает результат detail::from_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает detail::from_chars128(first, last, value, base)
```

<a id="sym-1625472"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 79 · prototype

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,bool & value,int base=10)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625473"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 80 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,char & value,int base=10)
```

AST · строки 80–83

```
82 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625474"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 84 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,signed char & value,int base=10)
```

AST · строки 84–87

```
86 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625475"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 88 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,unsigned char & value,int base=10)
```

AST · строки 88–91

```
90 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625476"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 92 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,short & value,int base=10)
```

AST · строки 92–95

```
94 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625477"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 96 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,unsigned short & value,int base=10)
```

AST · строки 96–99

```
98 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625478"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 100 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,int & value,int base=10)
```

AST · строки 100–103

```
102 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625479"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 104 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,unsigned int & value,int base=10)
```

AST · строки 104–107

```
106 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625480"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 108 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,long & value,int base=10)
```

AST · строки 108–111

```
110 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625481"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 112 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,unsigned long & value,int base=10)
```

AST · строки 112–115

```
114 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625482"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 116 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,long long & value,int base=10)
```

AST · строки 116–119

```
118 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625483"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 120 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,unsigned long long & value,int base=10)
```

AST · строки 120–123

```
122 Возвращает detail::from_chars(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625484"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 126 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,boost::int128_type & value,int base=10)
```

AST · строки 126–129

```
128 Возвращает detail::from_chars128(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625485"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 130 · function

```
BOOST_CHARCONV_GCC5_CONSTEXPR from_chars_result boost::charconv::from_chars(boost::core::string_view sv,boost::uint128_type & value,int base=10)
```

AST · строки 130–133

```
132 Возвращает detail::from_chars128(sv.data(), sv.data() + sv.size(), value, base)
```

<a id="sym-1625486"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 140 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,float & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625487"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 141 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625488"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 144 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,long double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625489"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 148 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,__float128 & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625490"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 153 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,std::float16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625491"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 156 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,std::float32_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625492"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 159 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,std::float64_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625493"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 162 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,std::float128_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625494"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 165 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(const char * first,const char * last,std::bfloat16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625495"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 168 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,float & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625496"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 169 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625497"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 172 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,long double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625498"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 176 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,__float128 & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625499"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 181 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,std::float16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625500"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 184 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,std::float32_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625501"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 187 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,std::float64_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625502"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 190 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,std::float128_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625503"></a>

## boost::charconv::from_chars_erange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 193 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars_erange(boost::core::string_view sv,std::bfloat16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625504"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 200 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,float & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625505"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 201 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625506"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 204 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,long double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625507"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 208 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,__float128 & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625508"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 211 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,std::float16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625509"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 214 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,std::float32_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625510"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 217 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,std::float64_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625511"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 220 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,std::float128_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625512"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 223 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(const char * first,const char * last,std::bfloat16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625513"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 226 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,float & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625514"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 227 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625515"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 230 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,long double & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625516"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 234 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,__float128 & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625517"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 237 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,std::float16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625518"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 240 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,std::float32_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625519"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 243 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,std::float64_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625520"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 246 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,std::float128_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625521"></a>

## boost::charconv::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/from_chars.hpp, строка 249 · prototype

```
BOOST_CHARCONV_DECL from_chars_result boost::charconv::from_chars(boost::core::string_view sv,std::bfloat16_t & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625522"></a>

## boost::charconv::detail::exp_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/limits.hpp, строка 25 · function

```
int boost::charconv::detail::exp_digits(int exp)
```

AST · строки 25–28

```
27 Возвращает exp < 100? 2: exp < 1000? 3: exp < 10000? 4: 5
```

<a id="sym-1625523"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 19 · prototype

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,bool value,int base)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1625524"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 20 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,char value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625525"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 24 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,signed char value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625526"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 28 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,unsigned char value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625527"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 32 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,short value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625528"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 36 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,unsigned short value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625529"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 40 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,int value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625530"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 44 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,unsigned int value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625531"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 48 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,long value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625532"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 52 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,unsigned long value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625533"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 56 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,long long value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625534"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 60 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,unsigned long long value,int base=10)
```

Возвращает результат detail::to_chars_int с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает detail::to_chars_int(first, last, value, base)
```

<a id="sym-1625535"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 66 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,boost::int128_type value,int base=10)
```

Возвращает результат detail::to_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает detail::to_chars128(first, last, value, base)
```

<a id="sym-1625536"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 70 · function

```
BOOST_CHARCONV_CONSTEXPR to_chars_result boost::charconv::to_chars(char * first,char * last,boost::uint128_type value,int base=10)
```

Возвращает результат detail::to_chars128 с аргументами first, last, value, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает detail::to_chars128(first, last, value, base)
```

<a id="sym-1625537"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 80 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,float value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625538"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 82 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,double value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625539"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 86 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,long double value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625540"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 90 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,float value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625541"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 92 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,double value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625542"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 96 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,long double value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625543"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 101 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,__float128 value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625544"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 104 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,__float128 value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625545"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 109 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float16_t value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625546"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 112 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float16_t value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625547"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 116 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float32_t value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625548"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 119 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float32_t value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625549"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 123 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float64_t value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625550"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 126 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float64_t value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625551"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 130 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float128_t value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625552"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 133 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::float128_t value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625553"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 137 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::bfloat16_t value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625554"></a>

## boost::charconv::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/to_chars.hpp, строка 140 · prototype

```
BOOST_CHARCONV_DECL to_chars_result boost::charconv::to_chars(char * first,char * last,std::bfloat16_t value,chars_format fmt,int precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625555"></a>

## boost::chrono::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/ceil.hpp, строка 25 · function

```
To boost::chrono::ceil(const duration<Rep,Period> & d)
```

AST · строки 25–31

```
27 Объявляет — To t = duration_cast<To>(d);
28 Если (t < d)
29   Операция — ++t
30 Возвращает t
```

<a id="sym-1625556"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 30 · function

```
system_clock::time_point boost::chrono::system_clock::now()
```

Границы Ctags · строки 30–35

```
32 Объявляет — timeval tv;
33 Вызывает gettimeofday(&tv, BOOST_NULLPTR)
34 Возвращает time_point(seconds(tv.tv_sec) + microseconds(tv.tv_usec))
```

<a id="sym-1625557"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 39 · function

```
system_clock::time_point boost::chrono::system_clock::now(system::error_code & ec)
```

AST · строки 39–48

```
41 Объявляет — timeval tv;
42 Вызывает gettimeofday(&tv, BOOST_NULLPTR)
43 Если (!::boost::chrono::is_throws(ec))
45   Вызывает ec.clear()
47 Возвращает time_point(seconds(tv.tv_sec) + microseconds(tv.tv_usec))
```

<a id="sym-1625558"></a>

## boost::chrono::system_clock::to_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 54 · function

```
time_t boost::chrono::system_clock::to_time_t(const time_point & t)
```

AST · строки 54–57

```
56 Возвращает time_t(duration_cast<seconds>(t.time_since_epoch()).count())
```

<a id="sym-1625559"></a>

## boost::chrono::system_clock::from_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 61 · function

```
system_clock::time_point boost::chrono::system_clock::from_time_t(time_t t)
```

AST · строки 61–64

```
63 Возвращает system_clock::time_point(seconds(t))
```

<a id="sym-1625560"></a>

## boost::chrono::chrono_detail::steady_simplified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 82 · function

```
BOOST_CHRONO_STATIC steady_clock::rep boost::chrono::chrono_detail::steady_simplified()
```

Возвращает результат mach_absolute_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает mach_absolute_time()
```

<a id="sym-1625561"></a>

## boost::chrono::chrono_detail::steady_simplified_ec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 90 · function

```
BOOST_CHRONO_STATIC steady_clock::rep boost::chrono::chrono_detail::steady_simplified_ec(system::error_code & ec)
```

AST · строки 90–97

```
92 Если (!::boost::chrono::is_throws(ec))
94   Вызывает ec.clear()
96 Возвращает mach_absolute_time()
```

<a id="sym-1625562"></a>

## boost::chrono::chrono_detail::compute_steady_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 102 · function

```
BOOST_CHRONO_STATIC double boost::chrono::chrono_detail::compute_steady_factor(kern_return_t & err)
```

AST · строки 102–110

```
104 Объявляет — mach_timebase_info_data_t MachInfo;
105 Записывает в err значение mach_timebase_info(&MachInfo)
106 Если ( err != 0 )
107   Возвращает 0
109 Возвращает static_cast<double>(MachInfo.numer) / MachInfo.denom
```

<a id="sym-1625563"></a>

## boost::chrono::chrono_detail::steady_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 114 · function

```
BOOST_CHRONO_STATIC steady_clock::rep boost::chrono::chrono_detail::steady_full()
```

AST · строки 114–123

```
116 Объявляет — kern_return_t err;
117 Объявляет — const double factor = chrono_detail::compute_steady_factor(err);
118 Если (err != 0)
120   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
122 Возвращает static_cast<steady_clock::rep>(mach_absolute_time() * factor)
```

<a id="sym-1625564"></a>

## boost::chrono::chrono_detail::steady_full_ec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 128 · function

```
BOOST_CHRONO_STATIC steady_clock::rep boost::chrono::chrono_detail::steady_full_ec(system::error_code & ec)
```

AST · строки 128–153

```
130 Объявляет — kern_return_t err;
131 Объявляет — const double factor = chrono_detail::compute_steady_factor(err);
132 Если (err != 0)
134   Если (::boost::chrono::is_throws(ec))
136     Вызывает boost::throw_exception( system::system_error( err, ::boost::system::system_category(), "chrono::steady_clock" ))
142   Иначе
144     Вызывает ec.assign( errno, ::boost::system::system_category() )
145     Возвращает steady_clock::rep()
148 Если (!::boost::chrono::is_throws(ec))
150   Вызывает ec.clear()
152 Возвращает static_cast<steady_clock::rep>(mach_absolute_time() * factor)
```

<a id="sym-1625565"></a>

## boost::chrono::chrono_detail::init_steady_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 163 · function

```
BOOST_CHRONO_STATIC FP boost::chrono::chrono_detail::init_steady_clock(kern_return_t & err)
```

AST · строки 163–177

```
165 Объявляет — mach_timebase_info_data_t MachInfo;
166 Записывает в err значение mach_timebase_info(&MachInfo)
167 Если ( err != 0 )
169   Возвращает BOOST_NULLPTR
172 Если (MachInfo.numer == MachInfo.denom)
174   Возвращает &chrono_detail::steady_simplified
176 Возвращает &chrono_detail::steady_full
```

<a id="sym-1625566"></a>

## boost::chrono::chrono_detail::init_steady_clock_ec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 182 · function

```
BOOST_CHRONO_STATIC FP_ec boost::chrono::chrono_detail::init_steady_clock_ec(kern_return_t & err)
```

AST · строки 182–196

```
184 Объявляет — mach_timebase_info_data_t MachInfo;
185 Записывает в err значение mach_timebase_info(&MachInfo)
186 Если ( err != 0 )
188   Возвращает BOOST_NULLPTR
191 Если (MachInfo.numer == MachInfo.denom)
193   Возвращает &chrono_detail::steady_simplified_ec
195 Возвращает &chrono_detail::steady_full_ec
```

<a id="sym-1625567"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 201 · function

```
steady_clock::time_point boost::chrono::steady_clock::now()
```

Границы Ctags · строки 201–210

```
203 Объявляет — kern_return_t err;
204 Объявляет — chrono_detail::FP fp = chrono_detail::init_steady_clock(err);
205 Если ( err != 0 )
207   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
209 Возвращает time_point(duration(fp()))
```

<a id="sym-1625568"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/chrono.hpp, строка 214 · function

```
steady_clock::time_point boost::chrono::steady_clock::now(system::error_code & ec)
```

AST · строки 214–239

```
216 Объявляет — kern_return_t err;
217 Объявляет — chrono_detail::FP_ec fp = chrono_detail::init_steady_clock_ec(err);
218 Если ( err != 0 )
220   Если (::boost::chrono::is_throws(ec))
222     Вызывает boost::throw_exception( system::system_error( err, ::boost::system::system_category(), "chrono::steady_clock" ))
228   Иначе
230     Вызывает ec.assign( err, ::boost::system::system_category() )
231     Возвращает time_point()
234 Если (!::boost::chrono::is_throws(ec))
236   Вызывает ec.clear()
238 Возвращает time_point(duration(fp(ec)))
```

<a id="sym-1625569"></a>

## boost::chrono::chrono_detail::tick_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 28 · function

```
long boost::chrono::chrono_detail::tick_factor()
```

AST · строки 28–45

```
31 Объявляет — long factor = 0;
32 Если (!factor)
34   Если ((factor = ::sysconf(_SC_CLK_TCK)) <= 0)
35     Записывает в factor значение -1
36   Иначе
38     Вызывает BOOST_ASSERT(factor <= 1000000000l)
39     Записывает в factor значение 1000000000l / factor
40     Если (!factor)
41       Записывает в factor значение -1
44 Возвращает factor
```

<a id="sym-1625570"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 49 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now()
```

AST · строки 49–87

```
51 Ветка препроцессора — #if 1
52   Объявляет — tms tm;
53   Объявляет — clock_t c = ::times(&tm);
54   Если (c == clock_t(-1))
56     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
57   Иначе
59     Объявляет — long factor = chrono_detail::tick_factor();
60     Если (factor != -1)
62       Возвращает time_point(nanoseconds(c * factor))
63     Иначе
65       Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
68   Возвращает time_point()
69   Ветка препроцессора — #else
70     Объявляет — clock_t c = ::clock();
71     Если (c == clock_t(-1))
73       Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
74     Иначе
76       Объявляет — long factor = chrono_detail::tick_factor();
77       Если (factor != -1)
79         Возвращает time_point(nanoseconds(c * factor))
80       Иначе
82         Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
85     Возвращает time_point()
```

<a id="sym-1625571"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 90 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now(system::error_code & ec)
```

AST · строки 90–164

```
93 Ветка препроцессора — #if 1
94   Объявляет — tms tm;
95   Объявляет — clock_t c = ::times(&tm);
96   Если (c == clock_t(-1))
98     Если (::boost::chrono::is_throws(ec))
100       Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock"))
101     Иначе
103       Вызывает ec.assign(errno, ::boost::system::system_category())
104       Возвращает time_point()
106   Иначе
108     Объявляет — long factor = chrono_detail::tick_factor();
109     Если (factor != -1)
111       Если (!::boost::chrono::is_throws(ec))
113         Вызывает ec.clear()
115       Возвращает time_point(nanoseconds(c * factor))
116     Иначе
118       Если (::boost::chrono::is_throws(ec))
120         Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock"))
121       Иначе
123         Вызывает ec.assign(errno, ::boost::system::system_category())
124         Возвращает time_point()
128   Ветка препроцессора — #else
129     Объявляет — clock_t c = ::clock();
130     Если (c == clock_t(-1))
132       Если (::boost::chrono::is_throws(ec))
134         Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock"))
135       Иначе
137         Вызывает ec.assign(errno, ::boost::system::system_category())
138         Возвращает time_point()
140     Иначе
142       Объявляет — long factor = chrono_detail::tick_factor();
143       Если (factor != -1)
145         Если (!::boost::chrono::is_throws(ec))
147           Вызывает ec.clear()
149         Возвращает time_point(nanoseconds(c * factor))
150       Иначе
152         Если (::boost::chrono::is_throws(ec))
154           Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock"))
155         Иначе
157           Вызывает ec.assign(errno, ::boost::system::system_category())
158           Возвращает time_point()
```

<a id="sym-1625572"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 168 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now(system::error_code & ec)
```

AST · строки 168–204

```
170 Объявляет — tms tm;
171 Объявляет — clock_t c = ::times(&tm);
172 Если (c == clock_t(-1))
174   Если (::boost::chrono::is_throws(ec))
176     Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_user_cpu_clock"))
177   Иначе
179     Вызывает ec.assign(errno, ::boost::system::system_category())
180     Возвращает time_point()
182 Иначе
184   Объявляет — long factor = chrono_detail::tick_factor();
185   Если (factor != -1)
187     Если (!::boost::chrono::is_throws(ec))
189       Вызывает ec.clear()
191     Возвращает time_point(nanoseconds((tm.tms_utime + tm.tms_cutime) * factor))
192   Иначе
194     Если (::boost::chrono::is_throws(ec))
196       Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_user_cpu_clock"))
197     Иначе
199       Вызывает ec.assign(errno, ::boost::system::system_category())
200       Возвращает time_point()
```

<a id="sym-1625573"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 207 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now()
```

AST · строки 207–227

```
209 Объявляет — tms tm;
210 Объявляет — clock_t c = ::times(&tm);
211 Если (c == clock_t(-1))
213   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
214 Иначе
216   Объявляет — long factor = chrono_detail::tick_factor();
217   Если (factor != -1)
219     Возвращает time_point(nanoseconds((tm.tms_utime + tm.tms_cutime) * factor))
221   Иначе
223     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
226 Возвращает time_point()
```

<a id="sym-1625574"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 228 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now()
```

AST · строки 228–248

```
230 Объявляет — tms tm;
231 Объявляет — clock_t c = ::times(&tm);
232 Если (c == clock_t(-1))
234   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
235 Иначе
237   Объявляет — long factor = chrono_detail::tick_factor();
238   Если (factor != -1)
240     Возвращает time_point(nanoseconds((tm.tms_stime + tm.tms_cstime) * factor))
242   Иначе
244     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
247 Возвращает time_point()
```

<a id="sym-1625575"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 251 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now(system::error_code & ec)
```

AST · строки 251–287

```
253 Объявляет — tms tm;
254 Объявляет — clock_t c = ::times(&tm);
255 Если (c == clock_t(-1))
257   Если (::boost::chrono::is_throws(ec))
259     Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_system_cpu_clock"))
260   Иначе
262     Вызывает ec.assign(errno, ::boost::system::system_category())
263     Возвращает time_point()
265 Иначе
267   Объявляет — long factor = chrono_detail::tick_factor();
268   Если (factor != -1)
270     Если (!::boost::chrono::is_throws(ec))
272       Вызывает ec.clear()
274     Возвращает time_point(nanoseconds((tm.tms_stime + tm.tms_cstime) * factor))
275   Иначе
277     Если (::boost::chrono::is_throws(ec))
279       Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_system_cpu_clock"))
280     Иначе
282       Вызывает ec.assign(errno, ::boost::system::system_category())
283       Возвращает time_point()
```

<a id="sym-1625576"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 290 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now()
```

AST · строки 290–312

```
292 Объявляет — tms tm;
293 Объявляет — clock_t c = ::times(&tm);
294 Если (c == clock_t(-1))
296   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
297 Иначе
299   Объявляет — long factor = chrono_detail::tick_factor();
300   Если (factor != -1)
302     Объявляет — time_point::rep r(c * factor, (tm.tms_utime + tm.tms_cutime) * factor, (tm.tms_stime + tm.tms_cstime) * factor);
305     Возвращает time_point(duration(r))
306   Иначе
308     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
311 Возвращает time_point()
```

<a id="sym-1625577"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/process_cpu_clocks.hpp, строка 315 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now(system::error_code & ec)
```

AST · строки 315–352

```
318 Объявляет — tms tm;
319 Объявляет — clock_t c = ::times(&tm);
320 Если (c == clock_t(-1))
322   Если (::boost::chrono::is_throws(ec))
324     Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_clock"))
325   Иначе
327     Вызывает ec.assign(errno, ::boost::system::system_category())
328     Возвращает time_point()
330 Иначе
332   Объявляет — long factor = chrono_detail::tick_factor();
333   Если (factor != -1)
335     Объявляет — time_point::rep r(c * factor, (tm.tms_utime + tm.tms_cutime) * factor, (tm.tms_stime + tm.tms_cstime) * factor);
338     Возвращает time_point(duration(r))
339   Иначе
341     Если (::boost::chrono::is_throws(ec))
343       Вызывает boost::throw_exception(system::system_error(errno, ::boost::system::system_category(), "chrono::process_clock"))
344     Иначе
346       Вызывает ec.assign(errno, ::boost::system::system_category())
347       Возвращает time_point()
```

<a id="sym-1625578"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/thread_clock.hpp, строка 24 · function

```
thread_clock::time_point boost::chrono::thread_clock::now()
```

AST · строки 24–48

```
27 Объявляет — mach_port_t port = pthread_mach_thread_np(pthread_self());
30 Объявляет — thread_basic_info_data_t info;
31 Объявляет — mach_msg_type_number_t count = THREAD_BASIC_INFO_COUNT;
32 Если ( thread_info(port, THREAD_BASIC_INFO, (thread_info_t)&info, &count) != KERN_SUCCESS )
34   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
35   Возвращает time_point()
39 Объявляет — duration user = duration( static_cast<thread_clock::rep>( info.user_time.seconds ) * 1000000000 + static_cast<thread_clock::rep>(info.user_time.microseconds ) * 1000);
43 Объявляет — duration system = duration( static_cast<thread_clock::rep>( info.system_time.seconds ) * 1000000000 + static_cast<thread_clock::rep>( info.system_time.microseconds ) * 1000);
47 Возвращает time_point( user + system )
```

<a id="sym-1625579"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/mac/thread_clock.hpp, строка 51 · function

```
thread_clock::time_point boost::chrono::thread_clock::now(system::error_code & ec)
```

AST · строки 51–90

```
54 Объявляет — mach_port_t port = pthread_mach_thread_np(pthread_self());
57 Объявляет — thread_basic_info_data_t info;
58 Объявляет — mach_msg_type_number_t count = THREAD_BASIC_INFO_COUNT;
59 Если ( thread_info(port, THREAD_BASIC_INFO, (thread_info_t)&info, &count) != KERN_SUCCESS )
61   Если (::boost::chrono::is_throws(ec))
63     Вызывает boost::throw_exception( system::system_error( EINVAL, ::boost::system::system_category(), "chrono::thread_clock" ))
69   Иначе
71     Вызывает ec.assign( errno, ::boost::system::system_category() )
72     Возвращает time_point()
75 Если (!::boost::chrono::is_throws(ec))
77   Вызывает ec.clear()
81 Объявляет — duration user = duration( static_cast<thread_clock::rep>( info.user_time.seconds ) * 1000000000 + static_cast<thread_clock::rep>(info.user_time.microseconds ) * 1000);
85 Объявляет — duration system = duration( static_cast<thread_clock::rep>( info.system_time.seconds ) * 1000000000 + static_cast<thread_clock::rep>( info.system_time.microseconds ) * 1000);
89 Возвращает time_point( user + system )
```

<a id="sym-1625580"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 22 · function

```
system_clock::time_point boost::chrono::system_clock::now()
```

AST · строки 22–32

```
24 Объявляет — timespec ts;
25 Если ( ::clock_gettime( CLOCK_REALTIME, &ts ) )
27   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
30 Возвращает time_point(duration( static_cast<system_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625581"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 35 · function

```
system_clock::time_point boost::chrono::system_clock::now(system::error_code & ec)
```

AST · строки 35–61

```
37 Объявляет — timespec ts;
38 Если ( ::clock_gettime( CLOCK_REALTIME, &ts ) )
40   Если (::boost::chrono::is_throws(ec))
42     Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::system_clock" ))
48   Иначе
50     Вызывает ec.assign( errno, ::boost::system::system_category() )
51     Возвращает time_point()
55 Если (!::boost::chrono::is_throws(ec))
57   Вызывает ec.clear()
59 Возвращает time_point(duration( static_cast<system_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625582"></a>

## boost::chrono::system_clock::to_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 64 · function

```
std::time_t boost::chrono::system_clock::to_time_t(const system_clock::time_point & t)
```

AST · строки 64–67

```
66 Возвращает static_cast<std::time_t>( t.time_since_epoch().count() / 1000000000 )
```

<a id="sym-1625583"></a>

## boost::chrono::system_clock::from_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 69 · function

```
system_clock::time_point boost::chrono::system_clock::from_time_t(std::time_t t)
```

AST · строки 69–72

```
71 Возвращает time_point(duration(static_cast<system_clock::rep>(t) * 1000000000))
```

<a id="sym-1625584"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 76 · function

```
steady_clock::time_point boost::chrono::steady_clock::now()
```

AST с фрагментами · строки 76–95

```
78 Объявляет — timespec ts;
79 Ветка препроцессора — #if BOOST_OS_CYGWIN
83   Тело цикла — do
85     Операция — #endif
86     Если ( ::clock_gettime( CLOCK_MONOTONIC, &ts ) )
88       Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
90     Ветка препроцессора — #if BOOST_OS_CYGWIN
83   Условие продолжения — (ts.tv_sec == 0 && ts.tv_nsec == 0)
93 Возвращает time_point(duration( static_cast<steady_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625585"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/chrono.hpp, строка 98 · function

```
steady_clock::time_point boost::chrono::steady_clock::now(system::error_code & ec)
```

AST с фрагментами · строки 98–134

```
100 Объявляет — timespec ts;
101 Ветка препроцессора — #if BOOST_OS_CYGWIN
105   Тело цикла — do
107     Операция — #endif
108     Если ( ::clock_gettime( CLOCK_MONOTONIC, &ts ) )
110       Если (::boost::chrono::is_throws(ec))
112         Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::steady_clock" ))
118       Иначе
120         Вызывает ec.assign( errno, ::boost::system::system_category() )
121         Возвращает time_point()
124     Ветка препроцессора — #if BOOST_OS_CYGWIN
105   Условие продолжения — (ts.tv_sec == 0 && ts.tv_nsec == 0)
128 Если (!::boost::chrono::is_throws(ec))
130   Вызывает ec.clear()
132 Возвращает time_point(duration( static_cast<steady_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625586"></a>

## boost::chrono::chrono_detail::tick_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 25 · function

```
nanoseconds::rep boost::chrono::chrono_detail::tick_factor()
```

AST · строки 25–41

```
28 Объявляет — long factor = 0;
29 Если ( !factor )
31   Если ( (factor = ::sysconf( _SC_CLK_TCK )) <= 0 )
32     Записывает в factor значение -1
33   Иначе
35     Вызывает BOOST_ASSERT( factor <= 1000000000l )
36     Записывает в factor значение 1000000000l / factor
37     Если ( !factor )
37       Записывает в factor значение -1
40 Возвращает factor
```

<a id="sym-1625587"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 44 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now()
```

AST · строки 44–65

```
46 Объявляет — tms tm;
47 Объявляет — clock_t c = ::times( &tm );
48 Если ( c == clock_t(-1) )
50   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
52 Иначе
54   Если ( chrono_detail::tick_factor() != -1 )
56     Возвращает time_point( nanoseconds(c*chrono_detail::tick_factor()))
59   Иначе
61     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
64 Возвращает time_point()
```

<a id="sym-1625588"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 68 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now(system::error_code & ec)
```

AST · строки 68–118

```
72 Объявляет — tms tm;
73 Объявляет — clock_t c = ::times( &tm );
74 Если ( c == clock_t(-1) )
76   Если (::boost::chrono::is_throws(ec))
78     Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock" ))
84   Иначе
86     Вызывает ec.assign( errno, ::boost::system::system_category() )
87     Возвращает time_point()
90 Иначе
92   Если ( chrono_detail::tick_factor() != -1 )
94     Если (!::boost::chrono::is_throws(ec))
96       Вызывает ec.clear()
98     Возвращает time_point( nanoseconds(c*chrono_detail::tick_factor()))
101   Иначе
103     Если (::boost::chrono::is_throws(ec))
105       Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock" ))
111     Иначе
113       Вызывает ec.assign( errno, ::boost::system::system_category() )
114       Возвращает time_point()
```

<a id="sym-1625589"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 121 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now()
```

AST · строки 121–142

```
123 Объявляет — tms tm;
124 Объявляет — clock_t c = ::times( &tm );
125 Если ( c == clock_t(-1) )
127   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
129 Иначе
131   Если ( chrono_detail::tick_factor() != -1 )
133     Возвращает time_point( nanoseconds((tm.tms_utime + tm.tms_cutime)*chrono_detail::tick_factor()))
136   Иначе
138     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
141 Возвращает time_point()
```

<a id="sym-1625590"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 145 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now(system::error_code & ec)
```

AST · строки 145–194

```
148 Объявляет — tms tm;
149 Объявляет — clock_t c = ::times( &tm );
150 Если ( c == clock_t(-1) )
152   Если (::boost::chrono::is_throws(ec))
154     Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_user_cpu_clock" ))
160   Иначе
162     Вызывает ec.assign( errno, ::boost::system::system_category() )
163     Возвращает time_point()
166 Иначе
168   Если ( chrono_detail::tick_factor() != -1 )
170     Если (!::boost::chrono::is_throws(ec))
172       Вызывает ec.clear()
174     Возвращает time_point( nanoseconds((tm.tms_utime + tm.tms_cutime)*chrono_detail::tick_factor()))
177   Иначе
179     Если (::boost::chrono::is_throws(ec))
181       Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_user_cpu_clock" ))
187     Иначе
189       Вызывает ec.assign( errno, ::boost::system::system_category() )
190       Возвращает time_point()
```

<a id="sym-1625591"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 197 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now()
```

AST · строки 197–219

```
199 Объявляет — tms tm;
200 Объявляет — clock_t c = ::times( &tm );
201 Если ( c == clock_t(-1) )
203   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
204   Возвращает time_point()
206 Иначе
208   Если ( chrono_detail::tick_factor() != -1 )
210     Возвращает time_point( nanoseconds((tm.tms_stime + tm.tms_cstime)*chrono_detail::tick_factor()))
213   Иначе
215     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
216     Возвращает time_point()
```

<a id="sym-1625592"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 222 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now(system::error_code & ec)
```

AST · строки 222–271

```
225 Объявляет — tms tm;
226 Объявляет — clock_t c = ::times( &tm );
227 Если ( c == clock_t(-1) )
229   Если (::boost::chrono::is_throws(ec))
231     Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_system_cpu_clock" ))
237   Иначе
239     Вызывает ec.assign( errno, ::boost::system::system_category() )
240     Возвращает time_point()
243 Иначе
245   Если ( chrono_detail::tick_factor() != -1 )
247     Если (!::boost::chrono::is_throws(ec))
249       Вызывает ec.clear()
251     Возвращает time_point( nanoseconds((tm.tms_stime + tm.tms_cstime)*chrono_detail::tick_factor()))
254   Иначе
256     Если (::boost::chrono::is_throws(ec))
258       Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_system_cpu_clock" ))
264     Иначе
266       Вызывает ec.assign( errno, ::boost::system::system_category() )
267       Возвращает time_point()
```

<a id="sym-1625593"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 274 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now()
```

AST · строки 274–299

```
276 Объявляет — tms tm;
277 Объявляет — clock_t c = ::times( &tm );
278 Если ( c == clock_t(-1) )
280   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
282 Иначе
284   Объявляет — nanoseconds::rep factor = chrono_detail::tick_factor();
285   Если ( factor != -1 )
287     Объявляет — time_point::rep r( c*factor, (tm.tms_utime + tm.tms_cutime)*factor, (tm.tms_stime + tm.tms_cstime)*factor);
291     Возвращает time_point(duration(r))
293   Иначе
295     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
298 Возвращает time_point()
```

<a id="sym-1625594"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/process_cpu_clocks.hpp, строка 302 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now(system::error_code & ec)
```

AST · строки 302–351

```
305 Объявляет — tms tm;
306 Объявляет — clock_t c = ::times( &tm );
307 Если ( c == clock_t(-1) )
309   Если (::boost::chrono::is_throws(ec))
311     Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_clock" ))
317   Иначе
319     Вызывает ec.assign( errno, ::boost::system::system_category() )
320     Возвращает time_point()
323 Иначе
325   Если ( chrono_detail::tick_factor() != -1 )
327     Объявляет — time_point::rep r( c*chrono_detail::tick_factor(), (tm.tms_utime + tm.tms_cutime)*chrono_detail::tick_factor(), (tm.tms_stime + tm.tms_cstime)*chrono_detail::tick_factor());
331     Возвращает time_point(duration(r))
333   Иначе
335     Если (::boost::chrono::is_throws(ec))
337       Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_clock" ))
343     Иначе
345       Вызывает ec.assign( errno, ::boost::system::system_category() )
346       Возвращает time_point()
```

<a id="sym-1625595"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/thread_clock.hpp, строка 26 · function

```
thread_clock::time_point boost::chrono::thread_clock::now()
```

AST с фрагментами · строки 26–49

```
28 Объявляет — struct timespec ts;
29 Ветка препроцессора — #if defined CLOCK_THREAD_CPUTIME_ID
31   Если ( ::clock_gettime( CLOCK_THREAD_CPUTIME_ID, &ts ) )
31     Операция — 
32   Ветка препроцессора — #else
34     Объявляет — pthread_t pth=pthread_self();
36     Объявляет — clockid_t clock_id;
37     Вызывает pthread_getcpuclockid(pth, &clock_id)
39     Если ( ::clock_gettime( clock_id, &ts ) )
39       Операция — 
42 Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
46 Возвращает time_point(duration( static_cast<thread_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625596"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/posix/thread_clock.hpp, строка 52 · function

```
thread_clock::time_point boost::chrono::thread_clock::now(system::error_code & ec)
```

AST с фрагментами · строки 52–90

```
54 Объявляет — struct timespec ts;
55 Ветка препроцессора — #if defined CLOCK_THREAD_CPUTIME_ID
57   Если ( ::clock_gettime( CLOCK_THREAD_CPUTIME_ID, &ts ) )
57     Операция — 
58   Ветка препроцессора — #else
60     Объявляет — pthread_t pth=pthread_self();
62     Объявляет — clockid_t clock_id;
63     Вызывает pthread_getcpuclockid(pth, &clock_id)
65     Если ( ::clock_gettime( clock_id, &ts ) )
65       Операция — 
68 Если (::boost::chrono::is_throws(ec))
70   Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::thread_clock" ))
76 Иначе
78   Вызывает ec.assign( errno, ::boost::system::system_category() )
79   Возвращает time_point()
82 Если (!::boost::chrono::is_throws(ec))
84   Вызывает ec.clear()
87 Возвращает time_point(duration( static_cast<thread_clock::rep>( ts.tv_sec ) * 1000000000 + ts.tv_nsec))
```

<a id="sym-1625597"></a>

## boost::chrono::chrono_detail::get_nanosecs_per_tic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 28 · function

```
BOOST_CHRONO_INLINE double boost::chrono::chrono_detail::get_nanosecs_per_tic()
```

Границы Ctags · строки 28–34

```
30 Объявляет — boost::winapi::LARGE_INTEGER_ freq;
31 Если ( !boost::winapi::QueryPerformanceFrequency( &freq ) )
32   Возвращает 0.0L
33 Возвращает double(1000000000.0L / freq.QuadPart)
```

<a id="sym-1625598"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 38 · function

```
steady_clock::time_point boost::chrono::steady_clock::now()
```

AST · строки 38–60

```
40 Объявляет — double nanosecs_per_tic = chrono_detail::get_nanosecs_per_tic();
42 Объявляет — boost::winapi::LARGE_INTEGER_ pcount;
43 Если ( nanosecs_per_tic <= 0.0L )
45   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - get_nanosecs_per_tic Internal Error")
46   Возвращает steady_clock::time_point()
48 Объявляет — unsigned times=0;
49 Цикл с условием — while ( ! boost::winapi::QueryPerformanceCounter( &pcount ) )
51   Если ( ++times > 3 )
53     Вызывает BOOST_ASSERT(0 && "Boost::Chrono - QueryPerformanceCounter Internal Error")
54     Возвращает steady_clock::time_point()
58 Возвращает steady_clock::time_point(steady_clock::duration( static_cast<steady_clock::rep>((nanosecs_per_tic) * pcount.QuadPart)))
```

<a id="sym-1625599"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 64 · function

```
steady_clock::time_point boost::chrono::steady_clock::now(system::error_code & ec)
```

AST · строки 64–96

```
66 Объявляет — double nanosecs_per_tic = chrono_detail::get_nanosecs_per_tic();
68 Объявляет — boost::winapi::LARGE_INTEGER_ pcount;
69 Если ( (nanosecs_per_tic <= 0.0L) || (!boost::winapi::QueryPerformanceCounter( &pcount )) )
72   Объявляет — boost::winapi::DWORD_ cause = ((nanosecs_per_tic <= 0.0L) ? boost::winapi::ERROR_NOT_SUPPORTED_ : boost::winapi::GetLastError());
76   Если (::boost::chrono::is_throws(ec))
77     Вызывает boost::throw_exception( system::system_error( cause, ::boost::system::system_category(), "chrono::steady_clock" ))
83   Иначе
85     Вызывает ec.assign( cause, ::boost::system::system_category() )
86     Возвращает steady_clock::time_point(duration(0))
90 Если (!::boost::chrono::is_throws(ec))
92   Вызывает ec.clear()
94 Возвращает time_point(duration( static_cast<steady_clock::rep>(nanosecs_per_tic * pcount.QuadPart)))
```

<a id="sym-1625600"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 100 · function

```
BOOST_CHRONO_INLINE system_clock::time_point boost::chrono::system_clock::now()
```

AST · строки 100–111

```
102 Объявляет — boost::winapi::FILETIME_ ft;
103 Вызывает boost::winapi::GetSystemTimeAsFileTime( &ft )
104 Возвращает system_clock::time_point( system_clock::duration( ((static_cast<__int64>( ft.dwHighDateTime ) << 32) | ft.dwLowDateTime) - 116444736000000000LL //- (134775LL*864000000000LL) ) )
```

<a id="sym-1625601"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 115 · function

```
BOOST_CHRONO_INLINE system_clock::time_point boost::chrono::system_clock::now(system::error_code & ec)
```

AST · строки 115–129

```
117 Объявляет — boost::winapi::FILETIME_ ft;
118 Вызывает boost::winapi::GetSystemTimeAsFileTime( &ft )
119 Если (!::boost::chrono::is_throws(ec))
121   Вызывает ec.clear()
123 Возвращает system_clock::time_point( system_clock::duration( ((static_cast<__int64>( ft.dwHighDateTime ) << 32) | ft.dwLowDateTime) - 116444736000000000LL //- (134775LL*864000000000LL) ))
```

<a id="sym-1625602"></a>

## boost::chrono::system_clock::to_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 133 · function

```
BOOST_CHRONO_INLINE std::time_t boost::chrono::system_clock::to_time_t(const system_clock::time_point & t)
```

AST · строки 133–138

```
135 Объявляет — __int64 temp = t.time_since_epoch().count();
136 Обновляет temp операцией /= с 10000000
137 Возвращает static_cast<std::time_t>( temp )
```

<a id="sym-1625603"></a>

## boost::chrono::system_clock::from_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/chrono.hpp, строка 141 · function

```
BOOST_CHRONO_INLINE system_clock::time_point boost::chrono::system_clock::from_time_t(std::time_t t)
```

AST · строки 141–146

```
143 Объявляет — __int64 temp = t;
144 Обновляет temp операцией *= с 10000000
145 Возвращает time_point(duration(temp))
```

<a id="sym-1625604"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 33 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now()
```

AST · строки 33–44

```
35 Объявляет — clock_t c = ::clock();
36 Если ( c == clock_t(-1) )
38   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
40 Операция — typedef ratio_divide<giga, ratio<CLOCKS_PER_SEC> >::type R;
41 Возвращает time_point( duration(static_cast<rep>(c)*R::num/R::den) )
```

<a id="sym-1625605"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 47 · function

```
process_real_cpu_clock::time_point boost::chrono::process_real_cpu_clock::now(system::error_code & ec)
```

AST · строки 47–67

```
50 Объявляет — clock_t c = ::clock();
51 Если ( c == clock_t(-1) )
53   Вызывает boost::throw_exception( system::system_error( errno, ::boost::system::system_category(), "chrono::process_real_cpu_clock" ))
59 Если (!::boost::chrono::is_throws(ec))
61   Вызывает ec.clear()
63 Операция — typedef ratio_divide<giga, ratio<CLOCKS_PER_SEC> >::type R;
64 Возвращает time_point( duration(static_cast<rep>(c)*R::num/R::den) )
```

<a id="sym-1625606"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 71 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now()
```

AST · строки 71–92

```
75 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
77 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
81   Возвращает time_point(duration( ((static_cast<process_user_cpu_clock::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime) * 100 ))
86 Иначе
88   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
89   Возвращает time_point()
```

<a id="sym-1625607"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 95 · function

```
process_user_cpu_clock::time_point boost::chrono::process_user_cpu_clock::now(system::error_code & ec)
```

AST · строки 95–133

```
100 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
102 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
106   Если (!::boost::chrono::is_throws(ec))
108     Вызывает ec.clear()
110   Возвращает time_point(duration( ((static_cast<process_user_cpu_clock::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime) * 100 ))
115 Иначе
117   Объявляет — boost::winapi::DWORD_ cause = boost::winapi::GetLastError();
118   Если (::boost::chrono::is_throws(ec))
120     Вызывает boost::throw_exception( system::system_error( cause, ::boost::system::system_category(), "chrono::process_user_cpu_clock" ))
126   Иначе
128     Вызывает ec.assign( cause, ::boost::system::system_category() )
129     Возвращает time_point()
```

<a id="sym-1625608"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 136 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now()
```

AST · строки 136–157

```
140 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
142 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
146   Возвращает time_point(duration( ((static_cast<process_system_cpu_clock::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime) * 100 ))
151 Иначе
153   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
154   Возвращает time_point()
```

<a id="sym-1625609"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 160 · function

```
process_system_cpu_clock::time_point boost::chrono::process_system_cpu_clock::now(system::error_code & ec)
```

AST · строки 160–198

```
165 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
167 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
171   Если (!::boost::chrono::is_throws(ec))
173     Вызывает ec.clear()
175   Возвращает time_point(duration( ((static_cast<process_system_cpu_clock::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime) * 100 ))
180 Иначе
182   Объявляет — boost::winapi::DWORD_ cause = boost::winapi::GetLastError();
183   Если (::boost::chrono::is_throws(ec))
185     Вызывает boost::throw_exception( system::system_error( cause, ::boost::system::system_category(), "chrono::process_system_cpu_clock" ))
191   Иначе
193     Вызывает ec.assign( cause, ::boost::system::system_category() )
194     Возвращает time_point()
```

<a id="sym-1625610"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 201 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now()
```

AST · строки 201–228

```
205 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
207 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
211   Объявляет — time_point::rep r(process_real_cpu_clock::now().time_since_epoch().count() , ((static_cast<process_user_cpu_clock::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime ) * 100, ((static_cast<process_system_cpu_clock::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime ) * 100 );
220   Возвращает time_point(duration(r))
222 Иначе
224   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
225   Возвращает time_point()
```

<a id="sym-1625611"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/process_cpu_clocks.hpp, строка 231 · function

```
process_cpu_clock::time_point boost::chrono::process_cpu_clock::now(system::error_code & ec)
```

AST · строки 231–275

```
236 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
238 Если ( boost::winapi::GetProcessTimes( boost::winapi::GetCurrentProcess(), &creation, &exit, &system_time, &user_time ) )
242   Если (!::boost::chrono::is_throws(ec))
244     Вызывает ec.clear()
246   Объявляет — time_point::rep r(process_real_cpu_clock::now().time_since_epoch().count() , ((static_cast<process_user_cpu_clock::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime ) * 100, ((static_cast<process_system_cpu_clock::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime ) * 100 );
255   Возвращает time_point(duration(r))
257 Иначе
259   Объявляет — boost::winapi::DWORD_ cause = boost::winapi::GetLastError();
260   Если (::boost::chrono::is_throws(ec))
262     Вызывает boost::throw_exception( system::system_error( cause, ::boost::system::system_category(), "chrono::process_cpu_clock" ))
268   Иначе
270     Вызывает ec.assign( cause, ::boost::system::system_category() )
271     Возвращает time_point()
```

<a id="sym-1625612"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/thread_clock.hpp, строка 29 · function

```
thread_clock::time_point boost::chrono::thread_clock::now(system::error_code & ec)
```

AST · строки 29–69

```
32 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
34 Если ( boost::winapi::GetThreadTimes( boost::winapi::GetCurrentThread (), &creation, &exit, &system_time, &user_time ) )
38   Объявляет — duration user = duration( ((static_cast<duration::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime) * 100 );
42   Объявляет — duration system = duration( ((static_cast<duration::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime) * 100 );
46   Если (!::boost::chrono::is_throws(ec))
48     Вызывает ec.clear()
50   Возвращает time_point(system+user)
53 Иначе
55   Если (::boost::chrono::is_throws(ec))
57     Вызывает boost::throw_exception( system::system_error( boost::winapi::GetLastError(), ::boost::system::system_category(), "chrono::thread_clock" ))
63   Иначе
65     Вызывает ec.assign( boost::winapi::GetLastError(), ::boost::system::system_category() )
66     Возвращает thread_clock::time_point(duration(0))
```

<a id="sym-1625613"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/inlined/win/thread_clock.hpp, строка 72 · function

```
thread_clock::time_point boost::chrono::thread_clock::now()
```

AST · строки 72–98

```
76 Объявляет — boost::winapi::FILETIME_ creation, exit, user_time, system_time;
78 Если ( boost::winapi::GetThreadTimes( boost::winapi::GetCurrentThread (), &creation, &exit, &system_time, &user_time ) )
82   Объявляет — duration user = duration( ((static_cast<duration::rep>(user_time.dwHighDateTime) << 32) | user_time.dwLowDateTime) * 100 );
86   Объявляет — duration system = duration( ((static_cast<duration::rep>(system_time.dwHighDateTime) << 32) | system_time.dwLowDateTime) * 100 );
90   Возвращает time_point(system+user)
92 Иначе
94   Вызывает BOOST_ASSERT(0 && "Boost::Chrono - Internal Error")
95   Возвращает time_point()
```

<a id="sym-1625614"></a>

## boost::chrono::detail::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/no_warning/signed_unsigned_cmp.hpp, строка 33 · function

```
bool boost::chrono::detail::lt(T t,U u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 33–36

```
35 Возвращает t < u
```

<a id="sym-1625615"></a>

## boost::chrono::detail::gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/no_warning/signed_unsigned_cmp.hpp, строка 39 · function

```
bool boost::chrono::detail::gt(T t,U u)
```

Результат определяет оператор > для левого операнда t и правого операнда u.

AST · строки 39–42

```
41 Возвращает t > u
```

<a id="sym-1625616"></a>

## boost::chrono::chrono_detail::free_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/scan_keyword.hpp, строка 34 · function

```
void boost::chrono::chrono_detail::free_aux(void * ptr)
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает free(ptr)
```

<a id="sym-1625617"></a>

## boost::chrono::chrono_detail::scan_keyword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/scan_keyword.hpp, строка 56 · function

```
ForwardIterator boost::chrono::chrono_detail::scan_keyword(InputIterator & b,InputIterator e,ForwardIterator kb,ForwardIterator ke,std::ios_base::iostate & err)
```

AST · строки 56–161

```
61 Операция — typedef typename std::iterator_traits<InputIterator>::value_type CharT;
62 Объявляет — size_t nkw = std::distance(kb, ke);
63 Объявляет — const unsigned char doesnt_match = '\0';
64 Объявляет — const unsigned char might_match = '\1';
65 Объявляет — const unsigned char does_match = '\2';
66 Объявляет — unsigned char statbuf[100];
67 Объявляет — unsigned char* status = statbuf;
70 Объявляет — unique_ptr<unsigned char, void(*)(void*)> stat_hold(BOOST_NULLPTR, free_aux);
71 Если (nkw > sizeof(statbuf))
73   Записывает в status значение (unsigned char*)malloc(nkw)
74   Если (status == BOOST_NULLPTR)
76     Вызывает throw_exception(std::bad_alloc())
78   Вызывает stat_hold.reset(status)
80 Объявляет — size_t n_might_match = nkw;
81 Объявляет — size_t n_does_match = 0;
83 Объявляет — unsigned char* st = status;
84 Цикл — for (ForwardIterator ky = kb; ky != ke; ++ky, ++st)
86   Если (!ky->empty())
87     Записывает в *st значение might_match
88   Иначе
90     Записывает в *st значение does_match
91     Операция — --n_might_match
92     Операция — ++n_does_match
96 Цикл — for (size_t indx = 0; b != e && n_might_match > 0; ++indx)
99   Объявляет — CharT c = *b;
100   Объявляет — bool consume = false;
107   Записывает в st значение status
108   Цикл — for (ForwardIterator ky = kb; ky != ke; ++ky, ++st)
110     Если (*st == might_match)
112       Объявляет — CharT kc = (*ky)[indx];
113       Если (c == kc)
115         Записывает в consume значение true
116         Если (ky->size() == indx+1)
118           Записывает в *st значение does_match
119           Операция — --n_might_match
120           Операция — ++n_does_match
123       Иначе
125         Записывает в *st значение doesnt_match
126         Операция — --n_might_match
131   Если (consume)
133     Операция — ++b
137     Если (n_might_match + n_does_match > 1)
139       Записывает в st значение status
140       Цикл — for (ForwardIterator ky = kb; ky != ke; ++ky, ++st)
142         Если (*st == does_match && ky->size() != indx+1)
144           Записывает в *st значение doesnt_match
145           Операция — --n_does_match
152 Если (b == e)
153   Обновляет err операцией |= с std::ios_base::eofbit
155 Цикл — for (st = status; kb != ke; ++kb, ++st)
156   Если (*st == does_match)
157     Выходит из ближайшего цикла или switch — break;
158 Если (kb == ke)
159   Обновляет err операцией |= с std::ios_base::failbit
160 Возвращает kb
```

<a id="sym-1625618"></a>

## boost::chrono::is_throws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/detail/system.hpp, строка 15 · function

```
bool boost::chrono::is_throws(system::error_code & ec)
```

AST · строки 15–15

```
15 Возвращает (&ec==&boost::throws())
```

<a id="sym-1625619"></a>

## boost::chrono::detail::duration_cast_aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 237 · function

```
BOOST_CONSTEXPR ToDuration boost::chrono::detail::duration_cast_aux::operator ()(const FromDuration & fd) const
```

AST · строки 237–240

```
239 Возвращает ToDuration(static_cast<typename ToDuration::rep>(fd.count()))
```

<a id="sym-1625620"></a>

## boost::chrono::detail::duration_cast_aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 252 · function

```
BOOST_CONSTEXPR ToDuration boost::chrono::detail::duration_cast_aux::operator ()(const FromDuration & fd) const
```

AST · строки 252–260

```
254 Операция — typedef typename common_type< typename ToDuration::rep, typename FromDuration::rep, boost::intmax_t>::type C;
258 Возвращает ToDuration(static_cast<typename ToDuration::rep>( static_cast<C>(fd.count()) / static_cast<C>(Period::den)))
```

<a id="sym-1625621"></a>

## boost::chrono::detail::duration_cast_aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 271 · function

```
BOOST_CONSTEXPR ToDuration boost::chrono::detail::duration_cast_aux::operator ()(const FromDuration & fd) const
```

AST · строки 271–279

```
273 Операция — typedef typename common_type< typename ToDuration::rep, typename FromDuration::rep, boost::intmax_t>::type C;
277 Возвращает ToDuration(static_cast<typename ToDuration::rep>( static_cast<C>(fd.count()) * static_cast<C>(Period::num)))
```

<a id="sym-1625622"></a>

## boost::chrono::detail::duration_cast_aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 291 · function

```
BOOST_CONSTEXPR ToDuration boost::chrono::detail::duration_cast_aux::operator ()(const FromDuration & fd) const
```

AST · строки 291–300

```
293 Операция — typedef typename common_type< typename ToDuration::rep, typename FromDuration::rep, boost::intmax_t>::type C;
297 Возвращает ToDuration(static_cast<typename ToDuration::rep>( static_cast<C>(fd.count()) * static_cast<C>(Period::num) / static_cast<C>(Period::den)))
```

<a id="sym-1625623"></a>

## boost::chrono::detail::duration_cast::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 314 · function

```
BOOST_CONSTEXPR ToDuration boost::chrono::detail::duration_cast::operator ()(const FromDuration & fd) const
```

AST · строки 314–317

```
316 Возвращает Aux()(fd)
```

<a id="sym-1625624"></a>

## boost::chrono::detail::chrono_numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 344 · function

```
BOOST_CHRONO_LIB_CONSTEXPR T boost::chrono::detail::chrono_numeric_limits::lowest()
```

Границы Ctags · строки 344–344

```
344 Возвращает (std::numeric_limits<T>::min) ()
```

<a id="sym-1625625"></a>

## boost::chrono::detail::chrono_numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 349 · function

```
BOOST_CHRONO_LIB_CONSTEXPR T boost::chrono::detail::chrono_numeric_limits::lowest()
```

Границы Ctags · строки 349–349

```
349 Возвращает (std::numeric_limits<T>::min) ()
```

<a id="sym-1625626"></a>

## boost::chrono::detail::chrono_numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 354 · function

```
BOOST_CHRONO_LIB_CONSTEXPR float boost::chrono::detail::chrono_numeric_limits::lowest()
```

Границы Ctags · строки 354–357

```
356 Возвращает -(std::numeric_limits<float>::max) ()
```

<a id="sym-1625627"></a>

## boost::chrono::detail::chrono_numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 362 · function

```
BOOST_CHRONO_LIB_CONSTEXPR double boost::chrono::detail::chrono_numeric_limits::lowest()
```

Границы Ctags · строки 362–365

```
364 Возвращает -(std::numeric_limits<double>::max) ()
```

<a id="sym-1625628"></a>

## boost::chrono::detail::chrono_numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 370 · function

```
BOOST_CHRONO_LIB_CONSTEXPR long double boost::chrono::detail::chrono_numeric_limits::lowest()
```

Границы Ctags · строки 370–373

```
372 Возвращает -(std::numeric_limits<long double>::max)()
```

<a id="sym-1625629"></a>

## boost::chrono::duration_values::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 384 · function

```
BOOST_CONSTEXPR Rep boost::chrono::duration_values::zero()
```

Возвращает результат Rep с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает Rep(0)
```

<a id="sym-1625630"></a>

## boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 385 · function

```
BOOST_CHRONO_LIB_CONSTEXPR Rep max boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 385–388

```
387 Возвращает (std::numeric_limits<Rep>::max)()
```

<a id="sym-1625631"></a>

## boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 390 · function

```
BOOST_CHRONO_LIB_CONSTEXPR Rep min boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 390–393

```
392 Возвращает detail::numeric_limits<Rep>::lowest()
```

<a id="sym-1625632"></a>

## boost::chrono::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 439 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::duration::duration()
```

AST · строки 439–439

```
439 Инициализирует — : rep_(duration_values<rep>::zero())
439 Пустое тело функции.
```

<a id="sym-1625633"></a>

## boost::chrono::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 447 · function

```
BOOST_SYMBOL_VISIBLE BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::duration::duration(const Rep2 & r,typename boost::enable_if<mpl::and_<boost::is_convertible<Rep2,rep>,mpl::or_<treat_as_floating_point<rep>,mpl::and_<mpl::not_<treat_as_floating_point<rep>>,mpl::not_<treat_as_floating_point<Rep2>>>>>>::type * =BOOST_NULLPTR)
```

AST · строки 447–460

```
460 Инициализирует — : rep_(r)
460 Пустое тело функции.
```

<a id="sym-1625634"></a>

## boost::chrono::duration::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 462 · function

```
duration & boost::chrono::duration::operator =(const duration & rhs)
```

Границы Ctags · строки 462–466

```
464 Если (&rhs != this)
464   Записывает в rep_ значение rhs.rep_
465 Возвращает *this
```

<a id="sym-1625635"></a>

## boost::chrono::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 467 · function

```
boost::chrono::duration::duration(const duration & rhs)
```

AST · строки 467–467

```
467 Инициализирует — : rep_(rhs.rep_)
467 Пустое тело функции.
```

<a id="sym-1625636"></a>

## boost::chrono::duration::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 469 · prototype

```
duration & boost::chrono::duration::operator =(const duration & rhs)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625634)

<a id="sym-1625637"></a>

## boost::chrono::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 470 · prototype

```
boost::chrono::duration::duration(const duration &)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625635)

<a id="sym-1625638"></a>

## boost::chrono::duration::duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 476 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::duration::duration(const duration<Rep2,Period2> & d,typename boost::enable_if<mpl::or_<treat_as_floating_point<rep>,mpl::and_<chrono_detail::is_evenly_divisible_by<Period2,period>,mpl::not_<treat_as_floating_point<Rep2>>>>>::type * =BOOST_NULLPTR)
```

AST · строки 476–487

```
487 Инициализирует — : rep_(chrono::detail::duration_cast<duration<Rep2, Period2>, duration>()(d).count())
487 Пустое тело функции.
```

<a id="sym-1625639"></a>

## boost::chrono::duration::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 492 · function

```
BOOST_CONSTEXPR rep boost::chrono::duration::count() const
```

AST · строки 492–492

```
492 Возвращает rep_
```

<a id="sym-1625640"></a>

## boost::chrono::duration::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 497 · function

```
BOOST_CONSTEXPR duration boost::chrono::duration::operator +() const
```

Возвращает результат duration с аргументами rep_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает duration(rep_)
```

<a id="sym-1625641"></a>

## boost::chrono::duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 499 · function

```
BOOST_CONSTEXPR duration boost::chrono::duration::operator -() const
```

Возвращает результат duration с аргументами -rep_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает duration(-rep_)
```

<a id="sym-1625642"></a>

## boost::chrono::duration::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 500 · function

```
duration & boost::chrono::duration::operator ++()
```

Границы Ctags · строки 500–500

```
500 Операция — ++rep_
500 Возвращает *this
```

<a id="sym-1625643"></a>

## boost::chrono::duration::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 501 · function

```
duration boost::chrono::duration::operator ++(int)
```

Возвращает результат duration с аргументами rep_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает duration(rep_++)
```

<a id="sym-1625644"></a>

## boost::chrono::duration::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 502 · function

```
duration & boost::chrono::duration::operator --()
```

Границы Ctags · строки 502–502

```
502 Операция — --rep_
502 Возвращает *this
```

<a id="sym-1625645"></a>

## boost::chrono::duration::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 503 · function

```
duration boost::chrono::duration::operator --(int)
```

Возвращает результат duration с аргументами rep_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает duration(rep_--)
```

<a id="sym-1625646"></a>

## boost::chrono::duration::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 505 · function

```
duration & boost::chrono::duration::operator +=(const duration & d)
```

Границы Ctags · строки 505–508

```
507 Обновляет rep_ операцией += с d.count()
507 Возвращает *this
```

<a id="sym-1625647"></a>

## boost::chrono::duration::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 509 · function

```
duration & boost::chrono::duration::operator -=(const duration & d)
```

Границы Ctags · строки 509–512

```
511 Обновляет rep_ операцией -= с d.count()
511 Возвращает *this
```

<a id="sym-1625648"></a>

## boost::chrono::duration::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 514 · function

```
duration & boost::chrono::duration::operator *=(const rep & rhs)
```

Границы Ctags · строки 514–514

```
514 Обновляет rep_ операцией *= с rhs
514 Возвращает *this
```

<a id="sym-1625649"></a>

## boost::chrono::duration::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 515 · function

```
duration & boost::chrono::duration::operator /=(const rep & rhs)
```

Границы Ctags · строки 515–515

```
515 Обновляет rep_ операцией /= с rhs
515 Возвращает *this
```

<a id="sym-1625650"></a>

## boost::chrono::duration::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 516 · function

```
duration & boost::chrono::duration::operator %=(const rep & rhs)
```

Границы Ctags · строки 516–516

```
516 Обновляет rep_ операцией %= с rhs
516 Возвращает *this
```

<a id="sym-1625651"></a>

## boost::chrono::duration::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 517 · function

```
duration & boost::chrono::duration::operator %=(const duration & rhs)
```

Границы Ctags · строки 517–520

```
519 Обновляет rep_ операцией %= с rhs.count()
519 Возвращает *this
```

<a id="sym-1625652"></a>

## boost::chrono::duration::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 523 · function

```
BOOST_CONSTEXPR duration boost::chrono::duration::zero()
```

AST · строки 523–526

```
525 Возвращает duration(duration_values<rep>::zero())
```

<a id="sym-1625653"></a>

## boost::chrono::duration::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 527 · function

```
BOOST_CHRONO_LIB_CONSTEXPR duration min boost::chrono::duration::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 527–530

```
529 Возвращает duration((duration_values<rep>::min)())
```

<a id="sym-1625654"></a>

## boost::chrono::duration::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 531 · function

```
BOOST_CHRONO_LIB_CONSTEXPR duration max boost::chrono::duration::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 531–534

```
533 Возвращает duration((duration_values<rep>::max)())
```

<a id="sym-1625655"></a>

## boost::chrono::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 546 · function

```
BOOST_CONSTEXPR typename common_type<duration<Rep1,Period1>,duration<Rep2,Period2>>::type boost::chrono::operator +(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 546–552

```
549 Операция — typedef typename common_type<duration<Rep1, Period1>, duration<Rep2, Period2> >::type common_duration;
551 Возвращает common_duration(common_duration(lhs).count()+common_duration(rhs).count())
```

<a id="sym-1625656"></a>

## boost::chrono::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 559 · function

```
BOOST_CONSTEXPR typename common_type<duration<Rep1,Period1>,duration<Rep2,Period2>>::type boost::chrono::operator -(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 559–565

```
562 Операция — typedef typename common_type<duration<Rep1, Period1>, duration<Rep2, Period2> >::type common_duration;
564 Возвращает common_duration(common_duration(lhs).count()-common_duration(rhs).count())
```

<a id="sym-1625657"></a>

## boost::chrono::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 578 · function

```
boost::chrono::operator *(const duration<Rep1,Period> & d,const Rep2 & s)
```

AST · строки 578–583

```
580 Операция — typedef typename common_type<Rep1, Rep2>::type common_rep;
581 Операция — typedef duration<common_rep, Period> common_duration;
582 Возвращает common_duration(common_duration(d).count()*static_cast<common_rep>(s))
```

<a id="sym-1625658"></a>

## boost::chrono::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 594 · function

```
boost::chrono::operator *(const Rep1 & s,const duration<Rep2,Period> & d)
```

AST · строки 594–597

```
596 Возвращает d * s
```

<a id="sym-1625659"></a>

## boost::chrono::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 607 · function

```
boost::chrono::operator /(const duration<Rep1,Period> & d,const Rep2 & s)
```

AST · строки 607–612

```
609 Операция — typedef typename common_type<Rep1, Rep2>::type common_rep;
610 Операция — typedef duration<common_rep, Period> common_duration;
611 Возвращает common_duration(common_duration(d).count()/static_cast<common_rep>(s))
```

<a id="sym-1625660"></a>

## boost::chrono::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 617 · function

```
BOOST_CONSTEXPR typename common_type<Rep1,Rep2>::type boost::chrono::operator /(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 617–622

```
619 Операция — typedef typename common_type<duration<Rep1, Period1>, duration<Rep2, Period2> >::type common_duration;
621 Возвращает common_duration(lhs).count() / common_duration(rhs).count()
```

<a id="sym-1625661"></a>

## boost::chrono::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 631 · function

```
boost::chrono::operator /(const Rep1 & s,const duration<Rep2,Period> & d)
```

AST · строки 631–636

```
633 Операция — typedef typename common_type<Rep1, Rep2>::type common_rep;
634 Операция — typedef duration<common_rep, Period> common_duration;
635 Возвращает static_cast<common_rep>(s)/common_duration(d).count()
```

<a id="sym-1625662"></a>

## boost::chrono::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 646 · function

```
boost::chrono::operator %(const duration<Rep1,Period> & d,const Rep2 & s)
```

AST · строки 646–651

```
648 Операция — typedef typename common_type<Rep1, Rep2>::type common_rep;
649 Операция — typedef duration<common_rep, Period> common_duration;
650 Возвращает common_duration(common_duration(d).count()%static_cast<common_rep>(s))
```

<a id="sym-1625663"></a>

## boost::chrono::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 656 · function

```
BOOST_CONSTEXPR typename common_type<duration<Rep1,Period1>,duration<Rep2,Period2>>::type boost::chrono::operator %(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 656–662

```
658 Операция — typedef typename common_type<duration<Rep1, Period1>, duration<Rep2, Period2> >::type common_duration;
661 Возвращает common_duration(common_duration(lhs).count()%common_duration(rhs).count())
```

<a id="sym-1625664"></a>

## boost::chrono::detail::duration_eq::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 674 · function

```
BOOST_CONSTEXPR bool boost::chrono::detail::duration_eq::operator ()(const LhsDuration & lhs,const RhsDuration & rhs) const
```

AST · строки 674–678

```
676 Операция — typedef typename common_type<LhsDuration, RhsDuration>::type common_duration;
677 Возвращает common_duration(lhs).count() == common_duration(rhs).count()
```

<a id="sym-1625665"></a>

## boost::chrono::detail::duration_eq::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 684 · function

```
BOOST_CONSTEXPR bool boost::chrono::detail::duration_eq::operator ()(const LhsDuration & lhs,const LhsDuration & rhs) const
```

AST · строки 684–687

```
686 Возвращает lhs.count() == rhs.count()
```

<a id="sym-1625666"></a>

## boost::chrono::detail::duration_lt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 693 · function

```
BOOST_CONSTEXPR bool boost::chrono::detail::duration_lt::operator ()(const LhsDuration & lhs,const RhsDuration & rhs) const
```

AST · строки 693–697

```
695 Операция — typedef typename common_type<LhsDuration, RhsDuration>::type common_duration;
696 Возвращает common_duration(lhs).count() < common_duration(rhs).count()
```

<a id="sym-1625667"></a>

## boost::chrono::detail::duration_lt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 703 · function

```
BOOST_CONSTEXPR bool boost::chrono::detail::duration_lt::operator ()(const LhsDuration & lhs,const LhsDuration & rhs) const
```

AST · строки 703–706

```
705 Возвращает lhs.count() < rhs.count()
```

<a id="sym-1625668"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 716 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 716–721

```
719 Возвращает boost::chrono::detail::duration_eq< duration<Rep1, Period1>, duration<Rep2, Period2> >()(lhs, rhs)
```

<a id="sym-1625669"></a>

## boost::chrono::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 728 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator !=(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 728–732

```
731 Возвращает !(lhs == rhs)
```

<a id="sym-1625670"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 739 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 739–744

```
742 Возвращает boost::chrono::detail::duration_lt< duration<Rep1, Period1>, duration<Rep2, Period2> >()(lhs, rhs)
```

<a id="sym-1625671"></a>

## boost::chrono::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 751 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator >(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 751–755

```
754 Возвращает rhs < lhs
```

<a id="sym-1625672"></a>

## boost::chrono::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 762 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <=(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 762–766

```
765 Возвращает !(rhs < lhs)
```

<a id="sym-1625673"></a>

## boost::chrono::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 773 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator >=(const duration<Rep1,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 773–777

```
776 Возвращает !(lhs < rhs)
```

<a id="sym-1625674"></a>

## boost::chrono::duration_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/duration.hpp, строка 788 · function

```
BOOST_CONSTEXPR typename boost::enable_if<boost::chrono::detail::is_duration<ToDuration>,ToDuration>::type boost::chrono::duration_cast(const duration<Rep,Period> & fd)
```

AST · строки 788–792

```
790 Возвращает boost::chrono::detail::duration_cast< duration<Rep, Period>, ToDuration>()(fd)
```

<a id="sym-1625675"></a>

## boost::chrono::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/floor.hpp, строка 25 · function

```
To boost::chrono::floor(const duration<Rep,Period> & d)
```

AST · строки 25–30

```
27 Объявляет — To t = duration_cast<To>(d);
28 Если (t>d)
28   Операция — --t
29 Возвращает t
```

<a id="sym-1625676"></a>

## boost::chrono::detail::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 55 · function

```
enable_if<is_integral<intermediate_type>,bool>::type boost::chrono::detail::reduce(intermediate_type & r,unsigned long long & den,std::ios_base::iostate & err)
```

AST · строки 55–71

```
58 Операция — typedef typename common_type<intermediate_type, unsigned long long>::type common_type_t;
61 Объявляет — common_type_t t = integer::gcd<common_type_t>(common_type_t(r), common_type_t(den));
62 Обновляет r операцией /= с t
63 Обновляет den операцией /= с t
64 Если (den != 1)
67   Обновляет err операцией |= с std::ios_base::failbit
68   Возвращает false
70 Возвращает true
```

<a id="sym-1625677"></a>

## boost::chrono::detail::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 73 · function

```
disable_if<is_integral<intermediate_type>,bool>::type boost::chrono::detail::reduce(intermediate_type &,unsigned long long &,std::ios_base::iostate &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–77

```
76 Возвращает true
```

<a id="sym-1625678"></a>

## boost::chrono::duration_get::duration_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 126 · function

```
boost::chrono::duration_get::duration_get(size_t refs=0)
```

AST · строки 126–129

```
126 Инициализирует — : std::locale::facet(refs)
128 Пустое тело функции.
```

<a id="sym-1625679"></a>

## boost::chrono::duration_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 176 · function

```
iter_type boost::chrono::duration_get::get(iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,duration<Rep,Period> & d,const char_type * pattern,const char_type * pat_end) const
```

AST · строки 176–189

```
179 Если (std::has_facet<duration_units<CharT> >(ios.getloc()))
181   Объявляет — duration_units<CharT> const&facet = std::use_facet<duration_units<CharT> >(ios.getloc());
182   Возвращает get(facet, s, end, ios, err, d, pattern, pat_end)
184 Иначе
186   Объявляет — duration_units_default<CharT> facet;
187   Возвращает get(facet, s, end, ios, err, d, pattern, pat_end)
```

<a id="sym-1625680"></a>

## boost::chrono::duration_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 192 · function

```
iter_type boost::chrono::duration_get::get(duration_units<CharT> const & facet,iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,duration<Rep,Period> & d,const char_type * pattern,const char_type * pat_end) const
```

AST · строки 192–323

```
196 Операция — typedef typename detail::duration_io_intermediate<Rep>::type intermediate_type;
197 Объявляет — intermediate_type r;
198 Объявляет — rt_ratio rt;
199 Объявляет — bool value_found = false, unit_found = false;
201 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(ios.getloc());
202 Цикл с условием — while (pattern != pat_end && err == std::ios_base::goodbit)
204   Если (s == end)
206     Обновляет err операцией |= с std::ios_base::eofbit
207     Выходит из ближайшего цикла или switch — break;
209   Если (ct.narrow(*pattern, 0) == '%')
211     Если (++pattern == pat_end)
213       Обновляет err операцией |= с std::ios_base::failbit
214       Возвращает s
216     Объявляет — char cmd = ct.narrow(*pattern, 0);
217     Выбор ветви — switch (cmd)
219       Ветка 'v'
221         Если (value_found)
223           Обновляет err операцией |= с std::ios_base::failbit
224           Возвращает s
226         Записывает в value_found значение true
227         Записывает в s значение get_value(s, end, ios, err, r)
228         Если (err & (std::ios_base::badbit | std::ios_base::failbit))
230           Возвращает s
232         Выходит из ближайшего цикла или switch — break;
234       Ветка 'u'
236         Если (unit_found)
238           Обновляет err операцией |= с std::ios_base::failbit
239           Возвращает s
241         Записывает в unit_found значение true
242         Записывает в s значение get_unit(facet, s, end, ios, err, rt)
243         Если (err & (std::ios_base::badbit | std::ios_base::failbit))
245           Возвращает s
247         Выходит из ближайшего цикла или switch — break;
249       Ветка default
250         Вызывает BOOST_ASSERT(false && "Boost::Chrono internal error.")
251         Выходит из ближайшего цикла или switch — break;
254     Операция — ++pattern
256   Иначе
256     Если (ct.is(std::ctype_base::space, *pattern))
258       Цикл — for (++pattern; pattern != pat_end && ct.is(std::ctype_base::space, *pattern); ++pattern)
259         Операция — ;
260       Цикл — for (; s != end && ct.is(std::ctype_base::space, *s); ++s)
261         Операция — ;
263     Иначе
263       Если (ct.toupper(*s) == ct.toupper(*pattern))
265         Операция — ++s
266         Операция — ++pattern
268       Иначе
270         Обновляет err операцией |= с std::ios_base::failbit
271         Возвращает s
276 Объявляет — unsigned long long num = rt.num;
277 Объявляет — unsigned long long den = rt.den;
281 Объявляет — unsigned long long gcd_n1_n2 = integer::gcd<unsigned long long>(num, Period::num);
282 Объявляет — unsigned long long gcd_d1_d2 = integer::gcd<unsigned long long>(den, Period::den);
283 Обновляет num операцией /= с gcd_n1_n2
284 Обновляет den операцией /= с gcd_d1_d2
285 Объявляет — unsigned long long n2 = Period::num / gcd_n1_n2;
286 Объявляет — unsigned long long d2 = Period::den / gcd_d1_d2;
287 Если (num > (std::numeric_limits<unsigned long long>::max)() / d2 || den > (std::numeric_limits<unsigned long long>::max)() / n2)
291   Обновляет err операцией |= с std::ios_base::failbit
292   Возвращает s
294 Обновляет num операцией *= с d2
295 Обновляет den операцией *= с n2
297 Операция — typedef typename common_type<intermediate_type, unsigned long long>::type common_type_t;
300 Если (!detail::reduce(r, den, err))
300   Возвращает s
302 Если (chrono::detail::gt(r, ( (duration_values<common_type_t>::max)() / num)))
305   Обновляет err операцией |= с std::ios_base::failbit
306   Возвращает s
308 Объявляет — common_type_t t = r * num;
309 Обновляет t операцией /= с den
310 Если (t > duration_values<common_type_t>::zero())
312   Если ( (duration_values<Rep>::max)() < Rep(t))
315     Обновляет err операцией |= с std::ios_base::failbit
316     Возвращает s
320 Записывает в d значение duration<Rep, Period> (Rep(t))
322 Возвращает s
```

<a id="sym-1625681"></a>

## boost::chrono::duration_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 339 · function

```
iter_type boost::chrono::duration_get::get(iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,duration<Rep,Period> & d) const
```

AST · строки 339–354

```
342 Если (std::has_facet<duration_units<CharT> >(ios.getloc()))
344   Объявляет — duration_units<CharT> const&facet = std::use_facet<duration_units<CharT> >(ios.getloc());
345   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
346   Возвращает get(facet, s, end, ios, err, d, str.data(), str.data() + str.size())
348 Иначе
350   Объявляет — duration_units_default<CharT> facet;
351   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
352   Возвращает get(facet, s, end, ios, err, d, str.data(), str.data() + str.size())
```

<a id="sym-1625682"></a>

## boost::chrono::duration_get::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 371 · function

```
iter_type boost::chrono::duration_get::get_value(iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,Rep & r) const
```

AST · строки 371–374

```
373 Возвращает std::use_facet<std::num_get<CharT, iter_type> >(ios.getloc()).get(s, end, ios, err, r)
```

<a id="sym-1625683"></a>

## boost::chrono::duration_get::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 376 · function

```
iter_type boost::chrono::duration_get::get_value(iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,process_times<Rep> & r) const
```

AST · строки 376–413

```
378 Если (s == end)
379   Обновляет err операцией |= с std::ios_base::eofbit
380   Возвращает s
381 Иначе
381   Если (*s != '{')
382     Обновляет err операцией |= с std::ios_base::failbit
383     Возвращает s
385 Операция — ++s
386 Записывает в s значение std::use_facet<std::num_get<CharT, iter_type> >(ios.getloc()).get(s, end, ios, err, r.real)
387 Если (s == end)
388   Обновляет err операцией |= с std::ios_base::eofbit
389   Возвращает s
390 Иначе
390   Если (*s != ';')
391     Обновляет err операцией |= с std::ios_base::failbit
392     Возвращает s
394 Операция — ++s
395 Записывает в s значение std::use_facet<std::num_get<CharT, iter_type> >(ios.getloc()).get(s, end, ios, err, r.user)
396 Если (s == end)
397   Обновляет err операцией |= с std::ios_base::eofbit
398   Возвращает s
399 Иначе
399   Если (*s != ';')
400     Обновляет err операцией |= с std::ios_base::failbit
401     Возвращает s
403 Операция — ++s
404 Записывает в s значение std::use_facet<std::num_get<CharT, iter_type> >(ios.getloc()).get(s, end, ios, err, r.system)
405 Если (s == end)
406   Обновляет err операцией |= с std::ios_base::eofbit
407   Возвращает s
408 Иначе
408   Если (*s != '}')
409     Обновляет err операцией |= с std::ios_base::failbit
410     Возвращает s
412 Возвращает s
```

<a id="sym-1625684"></a>

## boost::chrono::duration_get::get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 424 · function

```
iter_type boost::chrono::duration_get::get_unit(iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err,rt_ratio & rt) const
```

AST · строки 424–435

```
426 Если (std::has_facet<duration_units<CharT> >(is.getloc()))
428   Возвращает get_unit(std::use_facet<duration_units<CharT> >(is.getloc()), i, e, is, err, rt)
430 Иначе
432   Объявляет — duration_units_default<CharT> facet;
433   Возвращает get_unit(facet, i, e, is, err, rt)
```

<a id="sym-1625685"></a>

## boost::chrono::duration_get::get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 438 · function

```
iter_type boost::chrono::duration_get::get_unit(duration_units<CharT> const & facet,iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err,rt_ratio & rt) const
```

AST · строки 438–491

```
442 Если (*i == '[')
445   Операция — ++i
446   Записывает в i значение std::use_facet<std::num_get<CharT, iter_type> >(is.getloc()).get(i, e, is, err, rt.num)
447   Если ( (err & std::ios_base::failbit) != 0)
449     Возвращает i
452   Если (i == e)
454     Обновляет err операцией |= с std::ios_base::failbit
455     Возвращает i
457   Объявляет — CharT x = *i++;
458   Если (x != '/')
460     Обновляет err операцией |= с std::ios_base::failbit
461     Возвращает i
463   Записывает в i значение std::use_facet<std::num_get<CharT, iter_type> >(is.getloc()).get(i, e, is, err, rt.den)
464   Если ( (err & std::ios_base::failbit) != 0)
466     Возвращает i
468   Если (i == e)
470     Обновляет err операцией |= с std::ios_base::failbit
471     Возвращает i
473   Если (*i != ']')
475     Обновляет err операцией |= с std::ios_base::failbit
476     Возвращает i
478   Операция — ++i
479   Если (i == e)
481     Обновляет err операцией |= с std::ios_base::failbit
482     Возвращает i
485   Возвращает do_get_n_d_valid_unit(facet, i, e, is, err)
487 Иначе
489   Возвращает do_get_valid_unit(facet, i, e, is, err, rt)
```

<a id="sym-1625686"></a>

## boost::chrono::duration_get::~duration_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 501 · function

```
boost::chrono::duration_get::~duration_get()
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-1625687"></a>

## boost::chrono::duration_get::do_get_n_d_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 520 · function

```
iter_type boost::chrono::duration_get::do_get_n_d_valid_unit(duration_units<CharT> const & facet,iter_type i,iter_type e,std::ios_base &,std::ios_base::iostate & err) const
```

AST · строки 520–540

```
525 Объявляет — const string_type* units = facet.get_n_d_valid_units_start();
526 Объявляет — const string_type* units_end = facet.get_n_d_valid_units_end();
528 Объявляет — const string_type* k = chrono_detail::scan_keyword(i, e, units, units_end, //~ std::use_facet<std::ctype<CharT> >(loc), err);
531 Если (err & (std::ios_base::badbit | std::ios_base::failbit))
533   Возвращает i
535 Если (!facet.match_n_d_valid_unit(k))
537   Обновляет err операцией |= с std::ios_base::failbit
539 Возвращает i
```

<a id="sym-1625688"></a>

## boost::chrono::duration_get::do_get_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_get.hpp, строка 557 · function

```
iter_type boost::chrono::duration_get::do_get_valid_unit(duration_units<CharT> const & facet,iter_type i,iter_type e,std::ios_base &,std::ios_base::iostate & err,rt_ratio & rt) const
```

AST · строки 557–578

```
562 Объявляет — const string_type* units = facet.get_valid_units_start();
563 Объявляет — const string_type* units_end = facet.get_valid_units_end();
565 Записывает в err значение std::ios_base::goodbit
566 Объявляет — const string_type* k = chrono_detail::scan_keyword(i, e, units, units_end, //~ std::use_facet<std::ctype<CharT> >(loc), err);
569 Если (err & (std::ios_base::badbit | std::ios_base::failbit))
571   Возвращает i
573 Если (!facet.match_valid_unit(k, rt))
575   Обновляет err операцией |= с std::ios_base::failbit
577 Возвращает i
```

<a id="sym-1625689"></a>

## boost::chrono::duration_fmt::duration_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 44 · function

```
boost::chrono::duration_fmt::duration_fmt(duration_style style)
```

AST · строки 44–46

```
45 Инициализирует — : style_(style)
46 Пустое тело функции.
```

<a id="sym-1625690"></a>

## boost::chrono::duration_fmt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 51 · function

```
void boost::chrono::duration_fmt::operator ()(std::ios_base & ios) const
```

Передаёт управление set_duration_style с аргументами ios, style_. Сам вызов записан как отдельная инструкция.

AST · строки 51–55

```
54 Вызывает set_duration_style(ios, style_)
```

<a id="sym-1625691"></a>

## boost::chrono::duration_style_io_saver::duration_style_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 76 · function

```
boost::chrono::duration_style_io_saver::duration_style_io_saver(state_type & s)
```

AST · строки 76–79

```
76 Инициализирует — : s_save_(s), a_save_(get_duration_style(s))
78 Пустое тело функции.
```

<a id="sym-1625692"></a>

## boost::chrono::duration_style_io_saver::duration_style_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 86 · function

```
boost::chrono::duration_style_io_saver::duration_style_io_saver(state_type & s,aspect_type new_value)
```

AST · строки 86–90

```
86 Инициализирует — : s_save_(s), a_save_(get_duration_style(s))
89 Вызывает set_duration_style(s, new_value)
```

<a id="sym-1625693"></a>

## boost::chrono::duration_style_io_saver::~duration_style_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 97 · function

```
boost::chrono::duration_style_io_saver::~duration_style_io_saver()
```

Передаёт управление this->restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает this->restore()
```

<a id="sym-1625694"></a>

## boost::chrono::duration_style_io_saver::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 105 · function

```
void boost::chrono::duration_style_io_saver::restore()
```

Передаёт управление set_duration_style с аргументами s_save_, a_save_. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает set_duration_style(s_save_, a_save_)
```

<a id="sym-1625695"></a>

## boost::chrono::duration_style_io_saver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 111 · prototype

```
duration_style_io_saver & boost::chrono::duration_style_io_saver::operator =(duration_style_io_saver const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625696"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 134 · function

```
boost::enable_if_c<!duration_put_enabled<Rep>::value,std::basic_ostream<CharT,Traits> &>::type boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const duration<Rep,Period> & d)
```

AST с фрагментами · строки 134–188

```
136 Объявляет — std::basic_ostringstream<CharT, Traits> ostr;
137 Операция — ostr << d.count()
138 Объявляет — duration<int, Period> dd(0);
139 Объявляет — bool failed = false;
140 Операция — BOOST_TRY { std::ios_base::iostate err = std::ios_base::goodbit
143 Операция — BOOST_TRY { typename std::basic_ostream<CharT, Traits>::sentry opfx(os)
146 Если (bool(opfx))
148   Если (!std::has_facet<duration_put<CharT> >(os.getloc()))
150     Если (duration_put<CharT> ().put(os, os, os.fill(), dd, ostr.str().c_str()) .failed())
152       Записывает в err значение std::ios_base::badbit
155   Иначе
155     Если (std::use_facet<duration_put<CharT> >(os.getloc()) .put(os, os, os.fill(), dd, ostr.str().c_str()) .failed())
157       Записывает в err значение std::ios_base::badbit
159   Вызывает os.width(0)
```

<a id="sym-1625697"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 192 · function

```
boost::enable_if_c<duration_put_enabled<Rep>::value,std::basic_ostream<CharT,Traits> &>::type boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const duration<Rep,Period> & d)
```

AST с фрагментами · строки 192–242

```
194 Объявляет — bool failed = false;
195 Операция — BOOST_TRY { std::ios_base::iostate err = std::ios_base::goodbit
198 Операция — BOOST_TRY { typename std::basic_ostream<CharT, Traits>::sentry opfx(os)
201 Если (bool(opfx))
203   Если (!std::has_facet<duration_put<CharT> >(os.getloc()))
205     Если (duration_put<CharT> ().put(os, os, os.fill(), d) .failed())
207       Записывает в err значение std::ios_base::badbit
210   Иначе
210     Если (std::use_facet<duration_put<CharT> >(os.getloc()) .put(os, os, os.fill(), d) .failed())
212       Записывает в err значение std::ios_base::badbit
214   Вызывает os.width(0)
```

<a id="sym-1625698"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_io.hpp, строка 252 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,duration<Rep,Period> & d)
```

AST с фрагментами · строки 252–289

```
254 Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
256 Операция — BOOST_TRY { typename std::basic_istream<CharT, Traits>::sentry ipfx(is)
259 Если (bool(ipfx))
261   Если (!std::has_facet<duration_get<CharT> >(is.getloc()))
263     Вызывает duration_get<CharT> ().get(is, std::istreambuf_iterator<CharT, Traits>(), is, err, d)
265   Иначе
267     Вызывает std::use_facet<duration_get<CharT> >(is.getloc()) .get(is, std::istreambuf_iterator<CharT, Traits>(), is, err, d)
```

<a id="sym-1625699"></a>

## boost::chrono::duration_put::duration_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 72 · function

```
boost::chrono::duration_put::duration_put(size_t refs=0)
```

AST · строки 72–75

```
72 Инициализирует — : std::locale::facet(refs)
74 Пустое тело функции.
```

<a id="sym-1625700"></a>

## boost::chrono::duration_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 104 · function

```
iter_type boost::chrono::duration_put::put(iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d,const CharT * pattern,const CharT * pat_end,const char_type * val=BOOST_NULLPTR) const
```

AST · строки 104–118

```
107 Если (std::has_facet<duration_units<CharT> >(ios.getloc()))
109   Объявляет — duration_units<CharT> const&facet = std::use_facet<duration_units<CharT> >( ios.getloc());
111   Возвращает put(facet, s, ios, fill, d, pattern, pat_end, val)
113 Иначе
115   Объявляет — duration_units_default<CharT> facet;
116   Возвращает put(facet, s, ios, fill, d, pattern, pat_end, val)
```

<a id="sym-1625701"></a>

## boost::chrono::duration_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 121 · function

```
iter_type boost::chrono::duration_put::put(duration_units<CharT> const & units_facet,iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d,const CharT * pattern,const CharT * pat_end,const char_type * val=BOOST_NULLPTR) const
```

AST · строки 121–157

```
125 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(ios.getloc());
126 Цикл — for (; pattern != pat_end; ++pattern)
128   Если (ct.narrow(*pattern, 0) == '%')
130     Если (++pattern == pat_end)
132       Записывает в *s++ значение pattern[-1]
133       Выходит из ближайшего цикла или switch — break;
135     Объявляет — char fmt = ct.narrow(*pattern, 0);
136     Выбор ветви — switch (fmt)
138       Ветка 'v'
140         Записывает в s значение put_value(s, ios, fill, d, val)
141         Выходит из ближайшего цикла или switch — break;
143       Ветка 'u'
145         Записывает в s значение put_unit(units_facet, s, ios, fill, d)
146         Выходит из ближайшего цикла или switch — break;
148       Ветка default
149         Вызывает BOOST_ASSERT(false && "Boost::Chrono internal error.")
150         Выходит из ближайшего цикла или switch — break;
153   Иначе
154     Записывает в *s++ значение *pattern
156 Возвращает s
```

<a id="sym-1625702"></a>

## boost::chrono::duration_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 173 · function

```
iter_type boost::chrono::duration_put::put(iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d,const char_type * val=BOOST_NULLPTR) const
```

AST · строки 173–189

```
175 Если (std::has_facet<duration_units<CharT> >(ios.getloc()))
177   Объявляет — duration_units<CharT> const&facet = std::use_facet<duration_units<CharT> >( ios.getloc());
179   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
180   Возвращает put(facet, s, ios, fill, d, str.data(), str.data() + str.size(), val)
182 Иначе
184   Объявляет — duration_units_default<CharT> facet;
185   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
187   Возвращает put(facet, s, ios, fill, d, str.data(), str.data() + str.size(), val)
```

<a id="sym-1625703"></a>

## boost::chrono::duration_put::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 201 · function

```
iter_type boost::chrono::duration_put::put_value(iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d,const char_type * val=BOOST_NULLPTR) const
```

AST · строки 201–213

```
203 Если (val)
205   Цикл с условием — while (*val)
206     Записывает в *s значение *val
207     Операция — s++
207     Операция — val++
209   Возвращает s
211 Возвращает std::use_facet<std::num_put<CharT, iter_type> >(ios.getloc()).put(s, ios, fill, static_cast<typename detail::propagate<Rep>::type> (d.count()))
```

<a id="sym-1625704"></a>

## boost::chrono::duration_put::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 216 · function

```
iter_type boost::chrono::duration_put::put_value(iter_type s,std::ios_base & ios,char_type fill,duration<process_times<Rep>,Period> const & d,const char_type * =BOOST_NULLPTR) const
```

AST · строки 216–226

```
218 Записывает в *s++ значение CharT('{')
219 Записывает в s значение put_value(s, ios, fill, process_real_cpu_clock::duration(d.count().real))
220 Записывает в *s++ значение CharT(';')
221 Записывает в s значение put_value(s, ios, fill, process_user_cpu_clock::duration(d.count().user))
222 Записывает в *s++ значение CharT(';')
223 Записывает в s значение put_value(s, ios, fill, process_system_cpu_clock::duration(d.count().system))
224 Записывает в *s++ значение CharT('}')
225 Возвращает s
```

<a id="sym-1625705"></a>

## boost::chrono::duration_put::put_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 244 · function

```
iter_type boost::chrono::duration_put::put_unit(iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d) const
```

AST · строки 244–257

```
246 Если (std::has_facet<duration_units<CharT> >(ios.getloc()))
248   Объявляет — duration_units<CharT> const&facet = std::use_facet<duration_units<CharT> >( ios.getloc());
250   Возвращает put_unit(facet, s, ios, fill, d)
252 Иначе
254   Объявляет — duration_units_default<CharT> facet;
255   Возвращает put_unit(facet, s, ios, fill, d)
```

<a id="sym-1625706"></a>

## boost::chrono::duration_put::put_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 260 · function

```
iter_type boost::chrono::duration_put::put_unit(duration_units<CharT> const & facet,iter_type s,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d) const
```

AST · строки 260–276

```
263 Если (facet.template is_named_unit<Period>())
264   Объявляет — string_type str = facet.get_unit(get_duration_style(ios), d);
265   Записывает в s значение std::copy(str.begin(), str.end(), s)
266 Иначе
267   Записывает в *s++ значение CharT('[')
268   Вызывает std::use_facet<std::num_put<CharT, iter_type> >(ios.getloc()).put(s, ios, fill, Period::num)
269   Записывает в *s++ значение CharT('/')
270   Вызывает std::use_facet<std::num_put<CharT, iter_type> >(ios.getloc()).put(s, ios, fill, Period::den)
271   Записывает в *s++ значение CharT(']')
272   Объявляет — string_type str = facet.get_n_d_unit(get_duration_style(ios), d);
273   Записывает в s значение std::copy(str.begin(), str.end(), s)
275 Возвращает s
```

<a id="sym-1625707"></a>

## boost::chrono::duration_put::put_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 278 · function

```
iter_type boost::chrono::duration_put::put_unit(duration_units<CharT> const & facet,iter_type s,std::ios_base & ios,char_type fill,duration<process_times<Rep>,Period> const & d) const
```

AST · строки 278–295

```
281 Объявляет — duration<Rep,Period> real(d.count().real);
282 Если (facet.template is_named_unit<Period>())
283   Объявляет — string_type str = facet.get_unit(get_duration_style(ios), real);
284   Записывает в s значение std::copy(str.begin(), str.end(), s)
285 Иначе
286   Записывает в *s++ значение CharT('[')
287   Вызывает std::use_facet<std::num_put<CharT, iter_type> >(ios.getloc()).put(s, ios, fill, Period::num)
288   Записывает в *s++ значение CharT('/')
289   Вызывает std::use_facet<std::num_put<CharT, iter_type> >(ios.getloc()).put(s, ios, fill, Period::den)
290   Записывает в *s++ значение CharT(']')
291   Объявляет — string_type str = facet.get_n_d_unit(get_duration_style(ios), real);
292   Записывает в s значение std::copy(str.begin(), str.end(), s)
294 Возвращает s
```

<a id="sym-1625708"></a>

## boost::chrono::duration_put::~duration_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_put.hpp, строка 305 · function

```
boost::chrono::duration_put::~duration_put()
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-1625709"></a>

## boost::chrono::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_style.hpp, строка 24 · function

```
boost::chrono::BOOST_SCOPED_ENUM_DECLARE_BEGIN(duration_style)
```

Текст тела в диапазоне Ctags · строки 24–27

```
26 Строка реализации — prefix, symbol
```

<a id="sym-1625710"></a>

## boost::chrono::rt_ratio::rt_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 31 · function

```
boost::chrono::rt_ratio::rt_ratio(Period const &)
```

AST · строки 31–34

```
31 Инициализирует — : num(Period::type::num), den(Period::type::den)
33 Пустое тело функции.
```

<a id="sym-1625711"></a>

## boost::chrono::rt_ratio::rt_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 36 · function

```
boost::chrono::rt_ratio::rt_ratio(intmax_t n=0,intmax_t d=0)
```

AST · строки 36–39

```
36 Инициализирует — : num(n), den(d)
38 Пустое тело функции.
```

<a id="sym-1625712"></a>

## boost::chrono::duration_units::duration_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 79 · function

```
boost::chrono::duration_units::duration_units(size_t refs=0)
```

AST · строки 79–82

```
79 Инициализирует — : std::locale::facet(refs)
81 Пустое тело функции.
```

<a id="sym-1625713"></a>

## boost::chrono::duration_units::get_n_d_valid_units_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 87 · prototype

```
const string_type * boost::chrono::duration_units::get_n_d_valid_units_start() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625714"></a>

## boost::chrono::duration_units::get_n_d_valid_units_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 92 · prototype

```
const string_type * boost::chrono::duration_units::get_n_d_valid_units_end() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625715"></a>

## boost::chrono::duration_units::get_valid_units_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 97 · prototype

```
const string_type * boost::chrono::duration_units::get_valid_units_start() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625716"></a>

## boost::chrono::duration_units::get_valid_units_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 101 · prototype

```
const string_type * boost::chrono::duration_units::get_valid_units_end() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625717"></a>

## boost::chrono::duration_units::match_n_d_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 107 · prototype

```
bool boost::chrono::duration_units::match_n_d_valid_unit(const string_type * k) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625718"></a>

## boost::chrono::duration_units::match_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 113 · prototype

```
bool boost::chrono::duration_units::match_valid_unit(const string_type * k,rt_ratio & rt) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625719"></a>

## boost::chrono::duration_units::get_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 119 · prototype

```
string_type boost::chrono::duration_units::get_pattern() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625720"></a>

## boost::chrono::duration_units::get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 126 · function

```
string_type boost::chrono::duration_units::get_unit(duration_style style,duration<Rep,Period> const & d) const
```

AST · строки 126–129

```
128 Возвращает do_get_unit(style, rt_ratio(Period()), static_cast<intmax_t>(d.count()))
```

<a id="sym-1625721"></a>

## boost::chrono::duration_units::get_n_d_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 135 · function

```
string_type boost::chrono::duration_units::get_n_d_unit(duration_style style,duration<Rep,Period> const & d) const
```

AST · строки 135–138

```
137 Возвращает do_get_n_d_unit(style, rt_ratio(Period()), static_cast<intmax_t>(d.count()))
```

<a id="sym-1625722"></a>

## boost::chrono::duration_units::is_named_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 145 · function

```
bool boost::chrono::duration_units::is_named_unit() const
```

AST · строки 145–148

```
147 Возвращает do_is_named_unit(rt_ratio(Period()))
```

<a id="sym-1625723"></a>

## boost::chrono::duration_units::~duration_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 156 · function

```
boost::chrono::duration_units::~duration_units()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-1625724"></a>

## boost::chrono::duration_units::do_get_n_d_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 162 · prototype

```
string_type boost::chrono::duration_units::do_get_n_d_unit(duration_style style,rt_ratio rt,intmax_t v) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625725"></a>

## boost::chrono::duration_units::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 166 · prototype

```
string_type boost::chrono::duration_units::do_get_unit(duration_style style,rt_ratio rt,intmax_t v) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625726"></a>

## boost::chrono::duration_units::do_is_named_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 170 · prototype

```
bool boost::chrono::duration_units::do_is_named_unit(rt_ratio rt) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625727"></a>

## boost::chrono::duration_units_default::duration_units_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 225 · function

```
boost::chrono::duration_units_default::duration_units_default(size_t refs=0)
```

AST · строки 225–228

```
225 Инициализирует — : duration_units<CharT> (refs)
227 Пустое тело функции.
```

<a id="sym-1625728"></a>

## boost::chrono::duration_units_default::~duration_units_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 233 · function

```
boost::chrono::duration_units_default::~duration_units_default()
```

AST · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-1625729"></a>

## boost::chrono::duration_units_default::match_n_d_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 243 · function

```
bool boost::chrono::duration_units_default::match_n_d_valid_unit(const string_type * k) const
```

AST · строки 243–254

```
245 Объявляет — std::size_t index = (k - get_n_d_valid_units_start()) / (pfs_ + 1);
246 Выбор ветви — switch (index)
248   Ветка 0
249     Выходит из ближайшего цикла или switch — break;
250   Ветка default
251     Возвращает false
253 Возвращает true
```

<a id="sym-1625730"></a>

## boost::chrono::duration_units_default::match_valid_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 260 · function

```
bool boost::chrono::duration_units_default::match_valid_unit(const string_type * k,rt_ratio & rt) const
```

AST · строки 260–326

```
262 Объявляет — std::size_t index = (k - get_valid_units_start()) / (pfs_ + 1);
263 Выбор ветви — switch (index)
265   Ветка 0
266     Записывает в rt значение rt_ratio(atto())
267     Выходит из ближайшего цикла или switch — break;
268   Ветка 1
269     Записывает в rt значение rt_ratio(femto())
270     Выходит из ближайшего цикла или switch — break;
271   Ветка 2
272     Записывает в rt значение rt_ratio(pico())
273     Выходит из ближайшего цикла или switch — break;
274   Ветка 3
275     Записывает в rt значение rt_ratio(nano())
276     Выходит из ближайшего цикла или switch — break;
277   Ветка 4
278     Записывает в rt значение rt_ratio(micro())
279     Выходит из ближайшего цикла или switch — break;
280   Ветка 5
281     Записывает в rt значение rt_ratio(milli())
282     Выходит из ближайшего цикла или switch — break;
283   Ветка 6
284     Записывает в rt значение rt_ratio(centi())
285     Выходит из ближайшего цикла или switch — break;
286   Ветка 7
287     Записывает в rt значение rt_ratio(deci())
288     Выходит из ближайшего цикла или switch — break;
289   Ветка 8
290     Записывает в rt значение rt_ratio(deca())
291     Выходит из ближайшего цикла или switch — break;
292   Ветка 9
293     Записывает в rt значение rt_ratio(hecto())
294     Выходит из ближайшего цикла или switch — break;
295   Ветка 10
296     Записывает в rt значение rt_ratio(kilo())
297     Выходит из ближайшего цикла или switch — break;
298   Ветка 11
299     Записывает в rt значение rt_ratio(mega())
300     Выходит из ближайшего цикла или switch — break;
301   Ветка 12
302     Записывает в rt значение rt_ratio(giga())
303     Выходит из ближайшего цикла или switch — break;
304   Ветка 13
305     Записывает в rt значение rt_ratio(tera())
306     Выходит из ближайшего цикла или switch — break;
307   Ветка 14
308     Записывает в rt значение rt_ratio(peta())
309     Выходит из ближайшего цикла или switch — break;
310   Ветка 15
311     Записывает в rt значение rt_ratio(exa())
312     Выходит из ближайшего цикла или switch — break;
313   Ветка 16
314     Записывает в rt значение rt_ratio(ratio<1> ())
315     Выходит из ближайшего цикла или switch — break;
316   Ветка 17
317     Записывает в rt значение rt_ratio(ratio<60> ())
318     Выходит из ближайшего цикла или switch — break;
319   Ветка 18
320     Записывает в rt значение rt_ratio(ratio<3600> ())
321     Выходит из ближайшего цикла или switch — break;
322   Ветка default
323     Возвращает false
325 Возвращает true
```

<a id="sym-1625731"></a>

## boost::chrono::duration_units_default::get_n_d_valid_units_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 331 · function

```
const string_type * boost::chrono::duration_units_default::get_n_d_valid_units_start() const
```

AST · строки 331–334

```
333 Возвращает detail::duration_units_default_holder<CharT>::n_d_valid_units_
```

<a id="sym-1625732"></a>

## boost::chrono::duration_units_default::get_n_d_valid_units_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 338 · function

```
const string_type * boost::chrono::duration_units_default::get_n_d_valid_units_end() const
```

AST · строки 338–341

```
340 Возвращает detail::duration_units_default_holder<CharT>::n_d_valid_units_ + (pfs_ + 1)
```

<a id="sym-1625733"></a>

## boost::chrono::duration_units_default::get_valid_units_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 346 · function

```
const string_type * boost::chrono::duration_units_default::get_valid_units_start() const
```

AST · строки 346–349

```
348 Возвращает detail::duration_units_default_holder<CharT>::valid_units_
```

<a id="sym-1625734"></a>

## boost::chrono::duration_units_default::get_valid_units_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 353 · function

```
const string_type * boost::chrono::duration_units_default::get_valid_units_end() const
```

AST · строки 353–356

```
355 Возвращает detail::duration_units_default_holder<CharT>::valid_units_ + 19 * (pfs_ + 1)
```

<a id="sym-1625735"></a>

## boost::chrono::duration_units_default::get_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 358 · function

```
string_type boost::chrono::duration_units_default::get_pattern() const
```

AST · строки 358–365

```
360 Объявляет — static const CharT t[] = { '%', 'v', ' ', '%', 'u' };
362 Объявляет — static const string_type pattern(t, t + sizeof (t) / sizeof (t[0]));
364 Возвращает pattern
```

<a id="sym-1625736"></a>

## boost::chrono::duration_units_default::do_is_named_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 374 · function

```
bool boost::chrono::duration_units_default::do_is_named_unit(rt_ratio rt) const
```

AST · строки 374–412

```
376 Если (rt.num==1)
377   Выбор ветви — switch (rt.den)
379     Ветка BOOST_RATIO_INTMAX_C(1)
380     Ветка BOOST_RATIO_INTMAX_C(10)
381     Ветка BOOST_RATIO_INTMAX_C(100)
382     Ветка BOOST_RATIO_INTMAX_C(1000)
383     Ветка BOOST_RATIO_INTMAX_C(1000000)
384     Ветка BOOST_RATIO_INTMAX_C(1000000000)
385     Ветка BOOST_RATIO_INTMAX_C(1000000000000)
386     Ветка BOOST_RATIO_INTMAX_C(1000000000000000)
387     Ветка BOOST_RATIO_INTMAX_C(1000000000000000000)
388       Возвращает true
389     Ветка default
390       Возвращает false
392 Иначе
392   Если (rt.den==1)
393     Выбор ветви — switch (rt.num)
395       Ветка BOOST_RATIO_INTMAX_C(10)
396       Ветка BOOST_RATIO_INTMAX_C(60)
397       Ветка BOOST_RATIO_INTMAX_C(100)
398       Ветка BOOST_RATIO_INTMAX_C(1000)
399       Ветка BOOST_RATIO_INTMAX_C(3600)
400       Ветка BOOST_RATIO_INTMAX_C(1000000)
401       Ветка BOOST_RATIO_INTMAX_C(1000000000)
402       Ветка BOOST_RATIO_INTMAX_C(1000000000000)
403       Ветка BOOST_RATIO_INTMAX_C(1000000000000000)
404       Ветка BOOST_RATIO_INTMAX_C(1000000000000000000)
405         Возвращает true
406       Ветка default
407         Возвращает false
410 Возвращает false
```

<a id="sym-1625737"></a>

## boost::chrono::duration_units_default::do_get_n_d_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 418 · function

```
string_type boost::chrono::duration_units_default::do_get_n_d_unit(duration_style style,rt_ratio,intmax_t v) const
```

AST · строки 418–421

```
420 Возвращает do_get_unit(style, ratio<1>(), do_get_plural_form(v))
```

<a id="sym-1625738"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 426 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,rt_ratio rt,intmax_t v) const
```

AST · строки 426–482

```
428 Если (rt.num==1)
429   Выбор ветви — switch (rt.den)
431     Ветка BOOST_RATIO_INTMAX_C(1)
432       Возвращает do_get_unit(style, ratio<1>(), do_get_plural_form(v))
433     Ветка BOOST_RATIO_INTMAX_C(10)
434       Возвращает do_get_unit(style, deci(), do_get_plural_form(v))
435     Ветка BOOST_RATIO_INTMAX_C(100)
436       Возвращает do_get_unit(style, centi(), do_get_plural_form(v))
437     Ветка BOOST_RATIO_INTMAX_C(1000)
438       Возвращает do_get_unit(style, milli(), do_get_plural_form(v))
439     Ветка BOOST_RATIO_INTMAX_C(1000000)
440       Возвращает do_get_unit(style, micro(), do_get_plural_form(v))
441     Ветка BOOST_RATIO_INTMAX_C(1000000000)
442       Возвращает do_get_unit(style, nano(), do_get_plural_form(v))
443     Ветка BOOST_RATIO_INTMAX_C(1000000000000)
444       Возвращает do_get_unit(style, pico(), do_get_plural_form(v))
445     Ветка BOOST_RATIO_INTMAX_C(1000000000000000)
446       Возвращает do_get_unit(style, femto(), do_get_plural_form(v))
447     Ветка BOOST_RATIO_INTMAX_C(1000000000000000000)
448       Возвращает do_get_unit(style, atto(), do_get_plural_form(v))
449     Ветка default
450       Операция — ;
452 Иначе
452   Если (rt.den==1)
453     Выбор ветви — switch (rt.num)
455       Ветка BOOST_RATIO_INTMAX_C(10)
456         Возвращает do_get_unit(style, deca(), do_get_plural_form(v))
457       Ветка BOOST_RATIO_INTMAX_C(60)
458         Возвращает do_get_unit(style, ratio<60>(), do_get_plural_form(v))
459       Ветка BOOST_RATIO_INTMAX_C(100)
460         Возвращает do_get_unit(style, hecto(), do_get_plural_form(v))
461       Ветка BOOST_RATIO_INTMAX_C(1000)
462         Возвращает do_get_unit(style, kilo(), do_get_plural_form(v))
463       Ветка BOOST_RATIO_INTMAX_C(3600)
464         Возвращает do_get_unit(style, ratio<3600>(), do_get_plural_form(v))
465       Ветка BOOST_RATIO_INTMAX_C(1000000)
466         Возвращает do_get_unit(style, mega(), do_get_plural_form(v))
467       Ветка BOOST_RATIO_INTMAX_C(1000000000)
468         Возвращает do_get_unit(style, giga(), do_get_plural_form(v))
469       Ветка BOOST_RATIO_INTMAX_C(1000000000000)
470         Возвращает do_get_unit(style, tera(), do_get_plural_form(v))
471       Ветка BOOST_RATIO_INTMAX_C(1000000000000000)
472         Возвращает do_get_unit(style, peta(), do_get_plural_form(v))
473       Ветка BOOST_RATIO_INTMAX_C(1000000000000000000)
474         Возвращает do_get_unit(style, exa(), do_get_plural_form(v))
475       Ветка default
476         Операция — ;
479 Вызывает BOOST_ASSERT(false&&"ratio parameter can not be translated")
481 Возвращает string_type()
```

<a id="sym-1625739"></a>

## boost::chrono::duration_units_default::do_get_plural_forms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 488 · function

```
std::size_t boost::chrono::duration_units_default::do_get_plural_forms() const
```

Возвращает результат static_get_plural_forms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает static_get_plural_forms()
```

<a id="sym-1625740"></a>

## boost::chrono::duration_units_default::static_get_plural_forms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 492 · function

```
std::size_t boost::chrono::duration_units_default::static_get_plural_forms()
```

AST · строки 492–495

```
494 Возвращает pfs_
```

<a id="sym-1625741"></a>

## boost::chrono::duration_units_default::do_get_plural_form

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 503 · function

```
std::size_t boost::chrono::duration_units_default::do_get_plural_form(int_least64_t value) const
```

Возвращает результат static_get_plural_form с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает static_get_plural_form(value)
```

<a id="sym-1625742"></a>

## boost::chrono::duration_units_default::static_get_plural_form

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 507 · function

```
std::size_t boost::chrono::duration_units_default::static_get_plural_form(int_least64_t value)
```

AST · строки 507–510

```
509 Возвращает (value == -1 || value == 1) ? 0 : 1
```

<a id="sym-1625743"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 518 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,ratio<1> u,std::size_t pf) const
```

Возвращает результат static_get_unit с аргументами style,u,pf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает static_get_unit(style,u,pf)
```

<a id="sym-1625744"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 522 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,ratio<1>,std::size_t pf)
```

AST · строки 522–549

```
524 Объявляет — static const CharT t[] = { 's' };
526 Объявляет — static const string_type symbol(t, t + sizeof (t) / sizeof (t[0]));
527 Объявляет — static const CharT u[] = { 's', 'e', 'c', 'o', 'n', 'd' };
529 Объявляет — static const string_type singular(u, u + sizeof (u) / sizeof (u[0]));
530 Объявляет — static const CharT v[] = { 's', 'e', 'c', 'o', 'n', 'd', 's' };
532 Объявляет — static const string_type plural(v, v + sizeof (v) / sizeof (v[0]));
534 Если (style == duration_style::symbol)
536   Возвращает symbol
538 Если (pf == 0)
540   Возвращает singular
542 Если (pf == 1)
544   Возвращает plural
546 Вызывает BOOST_ASSERT(false&&"style/pf parameters not valid")
548 Возвращает string_type()
```

<a id="sym-1625745"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 557 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,ratio<60> u,std::size_t pf) const
```

Возвращает результат static_get_unit с аргументами style,u,pf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает static_get_unit(style,u,pf)
```

<a id="sym-1625746"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 561 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,ratio<60>,std::size_t pf)
```

AST · строки 561–581

```
563 Объявляет — static const CharT t[] = { 'm', 'i', 'n' };
565 Объявляет — static const string_type symbol(t, t + sizeof (t) / sizeof (t[0]));
567 Объявляет — static const CharT u[] = { 'm', 'i', 'n', 'u', 't', 'e' };
569 Объявляет — static const string_type singular(u, u + sizeof (u) / sizeof (u[0]));
570 Объявляет — static const CharT v[] = { 'm', 'i', 'n', 'u', 't', 'e', 's' };
572 Объявляет — static const string_type plural(v, v + sizeof (v) / sizeof (v[0]));
574 Если (style == duration_style::symbol)
574   Возвращает symbol
575 Если (pf == 0)
575   Возвращает singular
576 Если (pf == 1)
576   Возвращает plural
577 Вызывает BOOST_ASSERT(false&&"style/pf parameters not valid")
579 Возвращает string_type()
```

<a id="sym-1625747"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 589 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,ratio<3600> u,std::size_t pf) const
```

Возвращает результат static_get_unit с аргументами style,u,pf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает static_get_unit(style,u,pf)
```

<a id="sym-1625748"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 593 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,ratio<3600>,std::size_t pf)
```

AST · строки 593–612

```
595 Объявляет — static const CharT t[] = { 'h' };
597 Объявляет — static const string_type symbol(t, t + sizeof (t) / sizeof (t[0]));
598 Объявляет — static const CharT u[] = { 'h', 'o', 'u', 'r' };
600 Объявляет — static const string_type singular(u, u + sizeof (u) / sizeof (u[0]));
601 Объявляет — static const CharT v[] = { 'h', 'o', 'u', 'r', 's' };
603 Объявляет — static const string_type plural(v, v + sizeof (v) / sizeof (v[0]));
605 Если (style == duration_style::symbol)
605   Возвращает symbol
606 Если (pf == 0)
606   Возвращает singular
607 Если (pf == 1)
607   Возвращает plural
608 Вызывает BOOST_ASSERT(false&&"style/pf parameters not valid")
610 Возвращает string_type()
```

<a id="sym-1625749"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 619 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,atto u,std::size_t pf) const
```

AST · строки 619–622

```
621 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625750"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 623 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,atto u,std::size_t pf)
```

AST · строки 623–626

```
625 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625751"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 633 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,femto u,std::size_t pf) const
```

AST · строки 633–636

```
635 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625752"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 637 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,femto u,std::size_t pf)
```

AST · строки 637–640

```
639 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625753"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 647 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,pico u,std::size_t pf) const
```

AST · строки 647–650

```
649 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625754"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 651 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,pico u,std::size_t pf)
```

AST · строки 651–654

```
653 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625755"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 655 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,nano u,std::size_t pf) const
```

AST · строки 655–658

```
657 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625756"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 659 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,nano u,std::size_t pf)
```

AST · строки 659–662

```
661 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625757"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 663 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,micro u,std::size_t pf) const
```

AST · строки 663–666

```
665 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625758"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 667 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,micro u,std::size_t pf)
```

AST · строки 667–670

```
669 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625759"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 671 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,milli u,std::size_t pf) const
```

AST · строки 671–674

```
673 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625760"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 675 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,milli u,std::size_t pf)
```

AST · строки 675–678

```
677 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625761"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 679 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,centi u,std::size_t pf) const
```

AST · строки 679–682

```
681 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625762"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 683 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,centi u,std::size_t pf)
```

AST · строки 683–686

```
685 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625763"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 687 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,deci u,std::size_t pf) const
```

AST · строки 687–690

```
689 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625764"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 691 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,deci u,std::size_t pf)
```

AST · строки 691–694

```
693 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625765"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 695 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,deca u,std::size_t pf) const
```

AST · строки 695–698

```
697 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625766"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 699 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,deca u,std::size_t pf)
```

AST · строки 699–702

```
701 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625767"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 703 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,hecto u,std::size_t pf) const
```

AST · строки 703–706

```
705 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625768"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 707 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,hecto u,std::size_t pf)
```

AST · строки 707–710

```
709 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625769"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 711 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,kilo u,std::size_t pf) const
```

AST · строки 711–714

```
713 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625770"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 715 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,kilo u,std::size_t pf)
```

AST · строки 715–718

```
717 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625771"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 719 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,mega u,std::size_t pf) const
```

AST · строки 719–722

```
721 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625772"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 723 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,mega u,std::size_t pf)
```

AST · строки 723–726

```
725 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625773"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 727 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,giga u,std::size_t pf) const
```

AST · строки 727–730

```
729 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625774"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 731 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,giga u,std::size_t pf)
```

AST · строки 731–734

```
733 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625775"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 735 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,tera u,std::size_t pf) const
```

AST · строки 735–738

```
737 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625776"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 739 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,tera u,std::size_t pf)
```

AST · строки 739–742

```
741 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625777"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 743 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,peta u,std::size_t pf) const
```

AST · строки 743–746

```
745 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625778"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 747 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,peta u,std::size_t pf)
```

AST · строки 747–750

```
749 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625779"></a>

## boost::chrono::duration_units_default::do_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 751 · function

```
string_type boost::chrono::duration_units_default::do_get_unit(duration_style style,exa u,std::size_t pf) const
```

AST · строки 751–754

```
753 Возвращает do_get_ratio_prefix(style, u) + do_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625780"></a>

## boost::chrono::duration_units_default::static_get_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 755 · function

```
string_type boost::chrono::duration_units_default::static_get_unit(duration_style style,exa u,std::size_t pf)
```

AST · строки 755–758

```
757 Возвращает static_get_ratio_prefix(style, u) + static_get_unit(style, ratio<1> (), pf)
```

<a id="sym-1625781"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 767 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,atto u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625782"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 771 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,atto)
```

AST · строки 771–775

```
773 Если (style == duration_style::symbol)
773   Возвращает ratio_string<atto, CharT>::symbol()
774 Возвращает ratio_string<atto, CharT>::prefix()
```

<a id="sym-1625783"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 776 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,femto u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625784"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 780 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,femto)
```

AST · строки 780–784

```
782 Если (style == duration_style::symbol)
782   Возвращает ratio_string<femto, CharT>::symbol()
783 Возвращает ratio_string<femto, CharT>::prefix()
```

<a id="sym-1625785"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 785 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,pico u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625786"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 789 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,pico)
```

AST · строки 789–793

```
791 Если (style == duration_style::symbol)
791   Возвращает ratio_string<pico, CharT>::symbol()
792 Возвращает ratio_string<pico, CharT>::prefix()
```

<a id="sym-1625787"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 794 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,nano u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625788"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 798 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,nano)
```

AST · строки 798–802

```
800 Если (style == duration_style::symbol)
800   Возвращает ratio_string<nano, CharT>::symbol()
801 Возвращает ratio_string<nano, CharT>::prefix()
```

<a id="sym-1625789"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 803 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,micro u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625790"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 807 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,micro)
```

AST · строки 807–811

```
809 Если (style == duration_style::symbol)
809   Возвращает ratio_string<micro, CharT>::symbol()
810 Возвращает ratio_string<micro, CharT>::prefix()
```

<a id="sym-1625791"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 812 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,milli u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625792"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 816 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,milli)
```

AST · строки 816–820

```
818 Если (style == duration_style::symbol)
818   Возвращает ratio_string<milli, CharT>::symbol()
819 Возвращает ratio_string<milli, CharT>::prefix()
```

<a id="sym-1625793"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 821 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,centi u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625794"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 825 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,centi)
```

AST · строки 825–829

```
827 Если (style == duration_style::symbol)
827   Возвращает ratio_string<centi, CharT>::symbol()
828 Возвращает ratio_string<centi, CharT>::prefix()
```

<a id="sym-1625795"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 830 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,deci u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625796"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 834 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,deci)
```

AST · строки 834–838

```
836 Если (style == duration_style::symbol)
836   Возвращает ratio_string<deci, CharT>::symbol()
837 Возвращает ratio_string<deci, CharT>::prefix()
```

<a id="sym-1625797"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 839 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,deca u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625798"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 843 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,deca)
```

AST · строки 843–847

```
845 Если (style == duration_style::symbol)
845   Возвращает ratio_string<deca, CharT>::symbol()
846 Возвращает ratio_string<deca, CharT>::prefix()
```

<a id="sym-1625799"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 848 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,hecto u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625800"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 852 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,hecto)
```

AST · строки 852–856

```
854 Если (style == duration_style::symbol)
854   Возвращает ratio_string<hecto, CharT>::symbol()
855 Возвращает ratio_string<hecto, CharT>::prefix()
```

<a id="sym-1625801"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 857 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,kilo u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625802"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 861 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,kilo)
```

AST · строки 861–865

```
863 Если (style == duration_style::symbol)
863   Возвращает ratio_string<kilo, CharT>::symbol()
864 Возвращает ratio_string<kilo, CharT>::prefix()
```

<a id="sym-1625803"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 866 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,mega u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–869

```
868 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625804"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 870 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,mega)
```

AST · строки 870–874

```
872 Если (style == duration_style::symbol)
872   Возвращает ratio_string<mega, CharT>::symbol()
873 Возвращает ratio_string<mega, CharT>::prefix()
```

<a id="sym-1625805"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 875 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,giga u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625806"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 879 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,giga)
```

AST · строки 879–883

```
881 Если (style == duration_style::symbol)
881   Возвращает ratio_string<giga, CharT>::symbol()
882 Возвращает ratio_string<giga, CharT>::prefix()
```

<a id="sym-1625807"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 884 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,tera u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625808"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 888 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,tera)
```

AST · строки 888–892

```
890 Если (style == duration_style::symbol)
890   Возвращает ratio_string<tera, CharT>::symbol()
891 Возвращает ratio_string<tera, CharT>::prefix()
```

<a id="sym-1625809"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 893 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,peta u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625810"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 897 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,peta)
```

AST · строки 897–901

```
899 Если (style == duration_style::symbol)
899   Возвращает ratio_string<peta, CharT>::symbol()
900 Возвращает ratio_string<peta, CharT>::prefix()
```

<a id="sym-1625811"></a>

## boost::chrono::duration_units_default::do_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 902 · function

```
string_type boost::chrono::duration_units_default::do_get_ratio_prefix(duration_style style,exa u) const
```

Возвращает результат static_get_ratio_prefix с аргументами style, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает static_get_ratio_prefix(style, u)
```

<a id="sym-1625812"></a>

## boost::chrono::duration_units_default::static_get_ratio_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 906 · function

```
string_type boost::chrono::duration_units_default::static_get_ratio_prefix(duration_style style,exa)
```

AST · строки 906–910

```
908 Если (style == duration_style::symbol)
908   Возвращает ratio_string<exa, CharT>::symbol()
909 Возвращает ratio_string<exa, CharT>::prefix()
```

<a id="sym-1625813"></a>

## boost::chrono::duration_units_default::fill_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 914 · function

```
string_type * boost::chrono::duration_units_default::fill_units(string_type * it,Period) const
```

AST · строки 914–923

```
916 Объявляет — std::size_t pfs = do_get_plural_forms();
917 Цикл — for (std::size_t pf = 0; pf < pfs; ++pf)
919   Записывает в *it++ значение do_get_unit(duration_style::prefix, Period(), pf)
921 Записывает в *it++ значение do_get_unit(duration_style::symbol, Period(), 0)
922 Возвращает it
```

<a id="sym-1625814"></a>

## boost::chrono::duration_units_default::static_fill_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 926 · function

```
string_type * boost::chrono::duration_units_default::static_fill_units(string_type * it,Period)
```

AST · строки 926–935

```
928 Объявляет — std::size_t pfs = static_get_plural_forms();
929 Цикл — for (std::size_t pf = 0; pf < pfs; ++pf)
931   Записывает в *it++ значение static_get_unit(duration_style::prefix, Period(), pf)
933 Записывает в *it++ значение static_get_unit(duration_style::symbol, Period(), 0)
934 Возвращает it
```

<a id="sym-1625815"></a>

## boost::chrono::duration_units_default::static_init_valid_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 936 · function

```
string_type * boost::chrono::duration_units_default::static_init_valid_units(string_type * it)
```

AST · строки 936–958

```
938 Записывает в it значение static_fill_units(it, atto())
939 Записывает в it значение static_fill_units(it, femto())
940 Записывает в it значение static_fill_units(it, pico())
941 Записывает в it значение static_fill_units(it, nano())
942 Записывает в it значение static_fill_units(it, micro())
943 Записывает в it значение static_fill_units(it, milli())
944 Записывает в it значение static_fill_units(it, centi())
945 Записывает в it значение static_fill_units(it, deci())
946 Записывает в it значение static_fill_units(it, deca())
947 Записывает в it значение static_fill_units(it, hecto())
948 Записывает в it значение static_fill_units(it, kilo())
949 Записывает в it значение static_fill_units(it, mega())
950 Записывает в it значение static_fill_units(it, giga())
951 Записывает в it значение static_fill_units(it, tera())
952 Записывает в it значение static_fill_units(it, peta())
953 Записывает в it значение static_fill_units(it, exa())
954 Записывает в it значение static_fill_units(it, ratio<1> ())
955 Записывает в it значение static_fill_units(it, ratio<60> ())
956 Записывает в it значение static_fill_units(it, ratio<3600> ())
957 Возвращает it
```

<a id="sym-1625816"></a>

## boost::chrono::detail::duration_units_default_initializer_t::duration_units_default_initializer_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 967 · function

```
boost::chrono::detail::duration_units_default_initializer_t::duration_units_default_initializer_t()
```

AST · строки 967–981

```
969 Если (!duration_units_default_holder<CharT>::initialized_)
971   Операция — typedef typename duration_units_default_holder<CharT>::string_type string_type;
972   Записывает в duration_units_default_holder<CharT>::n_d_valid_units_ значение new string_type[3]
973   Записывает в duration_units_default_holder<CharT>::valid_units_ значение new string_type[19 * 3]
975   Объявляет — string_type* it = duration_units_default_holder<CharT>::n_d_valid_units_;
976   Записывает в it значение duration_units_default<CharT>::static_fill_units(it, ratio<1> ())
977   Записывает в it значение duration_units_default<CharT>::static_init_valid_units(duration_units_default_holder<CharT>::valid_units_)
979   Записывает в duration_units_default_holder<CharT>::initialized_ значение true
```

<a id="sym-1625817"></a>

## boost::chrono::detail::duration_units_default_initializer_t::~duration_units_default_initializer_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/duration_units.hpp, строка 982 · function

```
boost::chrono::detail::duration_units_default_initializer_t::~duration_units_default_initializer_t()
```

AST · строки 982–992

```
984 Если (duration_units_default_holder<CharT>::initialized_)
986   Операция — delete[] duration_units_default_holder<CharT>::n_d_valid_units_
987   Записывает в duration_units_default_holder<CharT>::n_d_valid_units_ значение BOOST_NULLPTR
988   Операция — delete[] duration_units_default_holder<CharT>::valid_units_
989   Записывает в duration_units_default_holder<CharT>::valid_units_ значение BOOST_NULLPTR
990   Записывает в duration_units_default_holder<CharT>::initialized_ значение false
```

<a id="sym-1625818"></a>

## boost::chrono::fmt_masks::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 26 · prototype

```
fmt_masks & boost::chrono::fmt_masks::operator =(fmt_masks const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625819"></a>

## boost::chrono::fmt_masks::fmt_masks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 29 · function

```
boost::chrono::fmt_masks::fmt_masks(std::ios_base & ios)
```

AST · строки 29–29

```
29 Инициализирует — : base_type(ios)
29 Пустое тело функции.
```

<a id="sym-1625820"></a>

## boost::chrono::fmt_masks::get_duration_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 36 · function

```
duration_style boost::chrono::fmt_masks::get_duration_style()
```

AST · строки 36–39

```
38 Возвращает (flags() & uses_symbol) ? duration_style::symbol : duration_style::prefix
```

<a id="sym-1625821"></a>

## boost::chrono::fmt_masks::set_duration_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 40 · function

```
void boost::chrono::fmt_masks::set_duration_style(duration_style style)
```

AST · строки 40–46

```
42 Если (style == duration_style::symbol)
43   Вызывает setf(uses_symbol)
44 Иначе
45   Вызывает unsetf(uses_symbol)
```

<a id="sym-1625822"></a>

## boost::chrono::fmt_masks::get_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 48 · function

```
timezone boost::chrono::fmt_masks::get_timezone()
```

AST · строки 48–51

```
50 Возвращает (flags() & uses_local) ? timezone::local : timezone::utc
```

<a id="sym-1625823"></a>

## boost::chrono::fmt_masks::set_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 52 · function

```
void boost::chrono::fmt_masks::set_timezone(timezone tz)
```

AST · строки 52–58

```
54 Если (tz == timezone::local)
55   Вызывает setf(uses_local)
56 Иначе
57   Вызывает unsetf(uses_local)
```

<a id="sym-1625824"></a>

## boost::chrono::get_duration_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 67 · function

```
duration_style boost::chrono::get_duration_style(std::ios_base & ios)
```

AST · строки 67–70

```
69 Возвращает fmt_masks(ios).get_duration_style()
```

<a id="sym-1625825"></a>

## boost::chrono::set_duration_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 71 · function

```
void boost::chrono::set_duration_style(std::ios_base & ios,duration_style style)
```

AST · строки 71–74

```
73 Вызывает fmt_masks(ios).set_duration_style(style)
```

<a id="sym-1625826"></a>

## boost::chrono::symbol_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 75 · function

```
std::ios_base & boost::chrono::symbol_format(std::ios_base & ios)
```

Границы Ctags · строки 75–79

```
77 Вызывает fmt_masks(ios).setf(fmt_masks::uses_symbol)
78 Возвращает ios
```

<a id="sym-1625827"></a>

## boost::chrono::name_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 80 · function

```
std::ios_base & boost::chrono::name_format(std::ios_base & ios)
```

Границы Ctags · строки 80–84

```
82 Вызывает fmt_masks(ios).unsetf(fmt_masks::uses_symbol)
83 Возвращает ios
```

<a id="sym-1625828"></a>

## boost::chrono::get_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 86 · function

```
timezone boost::chrono::get_timezone(std::ios_base & ios)
```

AST · строки 86–89

```
88 Возвращает fmt_masks(ios).get_timezone()
```

<a id="sym-1625829"></a>

## boost::chrono::set_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 90 · function

```
void boost::chrono::set_timezone(std::ios_base & ios,timezone tz)
```

AST · строки 90–93

```
92 Вызывает fmt_masks(ios).set_timezone(tz)
```

<a id="sym-1625830"></a>

## boost::chrono::local_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 94 · function

```
std::ios_base & boost::chrono::local_timezone(std::ios_base & ios)
```

Границы Ctags · строки 94–98

```
96 Вызывает fmt_masks(ios).setf(fmt_masks::uses_local)
97 Возвращает ios
```

<a id="sym-1625831"></a>

## boost::chrono::utc_timezone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 100 · function

```
std::ios_base & boost::chrono::utc_timezone(std::ios_base & ios)
```

Границы Ctags · строки 100–104

```
102 Вызывает fmt_masks(ios).unsetf(fmt_masks::uses_local)
103 Возвращает ios
```

<a id="sym-1625832"></a>

## boost::chrono::detail::ios_base_data_aux::ios_base_data_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 116 · function

```
boost::chrono::detail::ios_base_data_aux::ios_base_data_aux()
```

AST · строки 116–121

```
120 Пустое тело функции.
```

<a id="sym-1625833"></a>

## boost::chrono::get_time_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 136 · function

```
std::basic_string<CharT> boost::chrono::get_time_fmt(std::ios_base & ios)
```

AST · строки 136–140

```
138 Объявляет — ios_state_not_null_ptr<detail::ios_base_data<CharT>, detail::ios_base_data_aux<CharT> > ptr(ios);
139 Возвращает ptr->time_fmt
```

<a id="sym-1625834"></a>

## boost::chrono::set_time_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/ios_base_state.hpp, строка 142 · function

```
void boost::chrono::set_time_fmt(std::ios_base & ios,std::basic_string<CharT> const & fmt)
```

AST · строки 142–147

```
145 Объявляет — ios_state_not_null_ptr<detail::ios_base_data<CharT>, detail::ios_base_data_aux<CharT> > ptr(ios);
146 Записывает в ptr->time_fmt значение fmt
```

<a id="sym-1625835"></a>

## boost::chrono::time_point_get::time_point_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 52 · function

```
boost::chrono::time_point_get::time_point_get(size_t refs=0)
```

AST · строки 52–55

```
52 Инициализирует — : std::locale::facet(refs)
54 Пустое тело функции.
```

<a id="sym-1625836"></a>

## boost::chrono::time_point_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 101 · function

```
iter_type boost::chrono::time_point_get::get(iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err,time_point<Clock,Duration> & tp,const char_type * pattern,const char_type * pat_end) const
```

AST · строки 101–114

```
104 Если (std::has_facet<time_point_units<CharT> >(is.getloc()))
106   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(is.getloc());
107   Возвращает get(facet, i, e, is, err, tp, pattern, pat_end)
109 Иначе
111   Объявляет — time_point_units_default<CharT> facet;
112   Возвращает get(facet, i, e, is, err, tp, pattern, pat_end)
```

<a id="sym-1625837"></a>

## boost::chrono::time_point_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 117 · function

```
iter_type boost::chrono::time_point_get::get(time_point_units<CharT> const & facet,iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,time_point<Clock,Duration> & tp,const char_type * pattern,const char_type * pat_end) const
```

AST · строки 117–202

```
122 Объявляет — Duration d;
123 Объявляет — bool duration_found = false, epoch_found = false;
125 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(ios.getloc());
126 Записывает в err значение std::ios_base::goodbit
127 Цикл с условием — while (pattern != pat_end && err == std::ios_base::goodbit)
129   Если (s == end)
131     Обновляет err операцией |= с std::ios_base::eofbit
132     Выходит из ближайшего цикла или switch — break;
134   Если (ct.narrow(*pattern, 0) == '%')
136     Если (++pattern == pat_end)
138       Обновляет err операцией |= с std::ios_base::failbit
139       Возвращает s
141     Объявляет — char cmd = ct.narrow(*pattern, 0);
142     Выбор ветви — switch (cmd)
144       Ветка 'd'
146         Если (duration_found)
148           Обновляет err операцией |= с std::ios_base::failbit
149           Возвращает s
151         Записывает в duration_found значение true
152         Записывает в s значение get_duration(s, end, ios, err, d)
153         Если (err & (std::ios_base::badbit | std::ios_base::failbit))
155           Возвращает s
157         Выходит из ближайшего цикла или switch — break;
159       Ветка 'e'
161         Если (epoch_found)
163           Обновляет err операцией |= с std::ios_base::failbit
164           Возвращает s
166         Записывает в epoch_found значение true
167         Записывает в s значение get_epoch<Clock> (facet, s, end, ios, err)
168         Если (err & (std::ios_base::badbit | std::ios_base::failbit))
170           Возвращает s
172         Выходит из ближайшего цикла или switch — break;
174       Ветка default
175         Вызывает BOOST_ASSERT(false && "Boost::Chrono internal error.")
176         Выходит из ближайшего цикла или switch — break;
179     Операция — ++pattern
181   Иначе
181     Если (ct.is(std::ctype_base::space, *pattern))
183       Цикл — for (++pattern; pattern != pat_end && ct.is(std::ctype_base::space, *pattern); ++pattern)
184         Операция — ;
185       Цикл — for (; s != end && ct.is(std::ctype_base::space, *s); ++s)
186         Операция — ;
188     Иначе
188       Если (ct.toupper(*s) == ct.toupper(*pattern))
190         Операция — ++s
191         Операция — ++pattern
193       Иначе
195         Обновляет err операцией |= с std::ios_base::failbit
200 Записывает в tp значение time_point<Clock, Duration> (d)
201 Возвращает s
```

<a id="sym-1625838"></a>

## boost::chrono::time_point_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 216 · function

```
iter_type boost::chrono::time_point_get::get(iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err,time_point<Clock,Duration> & tp) const
```

AST · строки 216–231

```
219 Если (std::has_facet<time_point_units<CharT> >(is.getloc()))
221   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(is.getloc());
222   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
223   Возвращает get(facet, i, e, is, err, tp, str.data(), str.data() + str.size())
225 Иначе
227   Объявляет — time_point_units_default<CharT> facet;
228   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
229   Возвращает get(facet, i, e, is, err, tp, str.data(), str.data() + str.size())
```

<a id="sym-1625839"></a>

## boost::chrono::time_point_get::get_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 243 · function

```
iter_type boost::chrono::time_point_get::get_duration(iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err,duration<Rep,Period> & d) const
```

AST · строки 243–256

```
246 Если (std::has_facet<duration_get<CharT> >(is.getloc()))
248   Объявляет — duration_get<CharT> const &facet = std::use_facet<duration_get<CharT> >(is.getloc());
249   Возвращает get_duration(facet, i, e, is, err, d)
251 Иначе
253   Объявляет — duration_get<CharT> facet;
254   Возвращает get_duration(facet, i, e, is, err, d)
```

<a id="sym-1625840"></a>

## boost::chrono::time_point_get::get_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 259 · function

```
iter_type boost::chrono::time_point_get::get_duration(duration_get<CharT> const & facet,iter_type s,iter_type end,std::ios_base & ios,std::ios_base::iostate & err,duration<Rep,Period> & d) const
```

Возвращает результат facet.get с аргументами s, end, ios, err, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–263

```
262 Возвращает facet.get(s, end, ios, err, d)
```

<a id="sym-1625841"></a>

## boost::chrono::time_point_get::get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 277 · function

```
iter_type boost::chrono::time_point_get::get_epoch(iter_type i,iter_type e,std::ios_base & is,std::ios_base::iostate & err) const
```

AST · строки 277–289

```
279 Если (std::has_facet<time_point_units<CharT> >(is.getloc()))
281   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(is.getloc());
282   Возвращает get_epoch<Clock>(facet, i, e, is, err)
284 Иначе
286   Объявляет — time_point_units_default<CharT> facet;
287   Возвращает get_epoch<Clock>(facet, i, e, is, err)
```

<a id="sym-1625842"></a>

## boost::chrono::time_point_get::get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 292 · function

```
iter_type boost::chrono::time_point_get::get_epoch(time_point_units<CharT> const & facet,iter_type i,iter_type e,std::ios_base &,std::ios_base::iostate & err) const
```

AST · строки 292–305

```
295 Объявляет — const std::basic_string<CharT> epoch = facet.template get_epoch<Clock> ();
296 Объявляет — std::ptrdiff_t k = chrono_detail::scan_keyword(i, e, &epoch, &epoch + 1, //~ std::use_facet<std::ctype<CharT> >(ios.getloc()), err) - &epoch;
299 Если (k == 1)
301   Обновляет err операцией |= с std::ios_base::failbit
302   Возвращает i
304 Возвращает i
```

<a id="sym-1625843"></a>

## boost::chrono::time_point_get::~time_point_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_get.hpp, строка 315 · function

```
boost::chrono::time_point_get::~time_point_get()
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-1625844"></a>

## boost::chrono::detail::time_get::time_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 69 · function

```
boost::chrono::detail::time_get::time_get(std::time_get<CharT> const & that)
```

AST · строки 69–69

```
69 Инициализирует — : that_(that)
69 Пустое тело функции.
```

<a id="sym-1625845"></a>

## boost::chrono::detail::time_get::get_up_to_n_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 77 · function

```
int boost::chrono::detail::time_get::get_up_to_n_digits(InputIterator & b,InputIterator e,std::ios_base::iostate & err,const std::ctype<CharT> & ct,int n)
```

AST · строки 77–108

```
84 Если (b == e)
86   Обновляет err операцией |= с std::ios_base::eofbit | std::ios_base::failbit
87   Возвращает 0
90 Объявляет — CharT c = *b;
91 Если (!ct.is(std::ctype_base::digit, c))
93   Обновляет err операцией |= с std::ios_base::failbit
94   Возвращает 0
96 Объявляет — int r = ct.narrow(c, 0) - '0';
97 Цикл — for (++b, --n; b != e && n > 0; ++b, --n)
100   Записывает в c значение *b
101   Если (!ct.is(std::ctype_base::digit, c))
102     Возвращает r
103   Записывает в r значение r * 10 + ct.narrow(c, 0) - '0'
105 Если (b == e)
106   Обновляет err операцией |= с std::ios_base::eofbit
107 Возвращает r
```

<a id="sym-1625846"></a>

## boost::chrono::detail::time_get::get_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 111 · function

```
void boost::chrono::detail::time_get::get_day(int & d,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 111–122

```
117 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
118 Если (!(err & std::ios_base::failbit) && 1 <= t && t <= 31)
119   Записывает в d значение t
120 Иначе
121   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625847"></a>

## boost::chrono::detail::time_get::get_month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 124 · function

```
void boost::chrono::detail::time_get::get_month(int & m,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 124–135

```
130 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
131 Если (!(err & std::ios_base::failbit) && 1 <= t && t <= 12)
132   Записывает в m значение --t
133 Иначе
134   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625848"></a>

## boost::chrono::detail::time_get::get_year4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 138 · function

```
void boost::chrono::detail::time_get::get_year4(int & y,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 138–146

```
143 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 4);
144 Если (!(err & std::ios_base::failbit))
145   Записывает в y значение t - 1900
```

<a id="sym-1625849"></a>

## boost::chrono::detail::time_get::get_hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 149 · function

```
void boost::chrono::detail::time_get::get_hour(int & h,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 149–159

```
154 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
155 Если (!(err & std::ios_base::failbit) && t <= 23)
156   Записывает в h значение t
157 Иначе
158   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625850"></a>

## boost::chrono::detail::time_get::get_minute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 162 · function

```
void boost::chrono::detail::time_get::get_minute(int & m,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 162–172

```
167 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
168 Если (!(err & std::ios_base::failbit) && t <= 59)
169   Записывает в m значение t
170 Иначе
171   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625851"></a>

## boost::chrono::detail::time_get::get_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 174 · function

```
void boost::chrono::detail::time_get::get_second(int & s,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 174–184

```
179 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
180 Если (!(err & std::ios_base::failbit) && t <= 60)
181   Записывает в s значение t
182 Иначе
183   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625852"></a>

## boost::chrono::detail::time_get::get_white_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 186 · function

```
void boost::chrono::detail::time_get::get_white_space(iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 186–194

```
190 Цикл — for (; b != e && ct.is(std::ctype_base::space, *b); ++b)
191   Операция — ;
192 Если (b == e)
193   Обновляет err операцией |= с std::ios_base::eofbit
```

<a id="sym-1625853"></a>

## boost::chrono::detail::time_get::get_12_hour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 196 · function

```
void boost::chrono::detail::time_get::get_12_hour(int & h,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 196–206

```
201 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 2);
202 Если (!(err & std::ios_base::failbit) && 1 <= t && t <= 12)
203   Записывает в h значение t
204 Иначе
205   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625854"></a>

## boost::chrono::detail::time_get::get_percent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 208 · function

```
void boost::chrono::detail::time_get::get_percent(iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 208–221

```
212 Если (b == e)
214   Обновляет err операцией |= с std::ios_base::eofbit | std::ios_base::failbit
215   Завершает вызов без значения
217 Если (ct.narrow(*b, 0) != '%')
218   Обновляет err операцией |= с std::ios_base::failbit
219 Иначе
219   Если (++b == e)
220     Обновляет err операцией |= с std::ios_base::eofbit
```

<a id="sym-1625855"></a>

## boost::chrono::detail::time_get::get_day_year_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 223 · function

```
void boost::chrono::detail::time_get::get_day_year_num(int & d,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 223–233

```
228 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 3);
229 Если (!(err & std::ios_base::failbit) && 1 <= t && t <= 366)
230   Записывает в d значение --t
231 Иначе
232   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625856"></a>

## boost::chrono::detail::time_get::get_weekday

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 236 · function

```
void boost::chrono::detail::time_get::get_weekday(int & w,iter_type & b,iter_type e,std::ios_base::iostate & err,const std::ctype<char_type> & ct) const
```

AST · строки 236–246

```
241 Объявляет — int t = get_up_to_n_digits(b, e, err, ct, 1);
242 Если (!(err & std::ios_base::failbit) && t <= 6)
243   Записывает в w значение t
244 Иначе
245   Обновляет err операцией |= с std::ios_base::failbit
```

<a id="sym-1625857"></a>

## boost::chrono::detail::time_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 270 · function

```
InputIterator boost::chrono::detail::time_get::get(iter_type b,iter_type e,std::ios_base & iob,std::ios_base::iostate & err,std::tm * tm,char fmt,char) const
```

AST · строки 270–393

```
277 Записывает в err значение std::ios_base::goodbit
278 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(iob.getloc());
280 Выбор ветви — switch (fmt)
282   Ветка 'a'
283   Ветка 'A'
285     Объявляет — std::tm tm2;
286     Вызывает std::memset(&tm2, 0, sizeof(std::tm))
287     Вызывает that_.get_weekday(b, e, iob, err, &tm2)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка 'b'
292   Ветка 'B'
293   Ветка 'h'
295     Объявляет — std::tm tm2;
296     Вызывает std::memset(&tm2, 0, sizeof(std::tm))
297     Вызывает that_.get_monthname(b, e, iob, err, &tm2)
300     Выходит из ближайшего цикла или switch — break;
307   Ветка 'd'
308   Ветка 'e'
309     Вызывает get_day(tm->tm_mday, b, e, err, ct)
310     Выходит из ближайшего цикла или switch — break;
311   Ветка 'D'
313     Объявляет — const char_type fm[] = {'%', 'm', '/', '%', 'd', '/', '%', 'y'};
314     Записывает в b значение get(b, e, iob, err, tm, fm, fm + sizeof(fm)/sizeof(fm[0]))
316     Выходит из ближайшего цикла или switch — break;
317   Ветка 'F'
319     Объявляет — const char_type fm[] = {'%', 'Y', '-', '%', 'm', '-', '%', 'd'};
320     Записывает в b значение get(b, e, iob, err, tm, fm, fm + sizeof(fm)/sizeof(fm[0]))
322     Выходит из ближайшего цикла или switch — break;
323   Ветка 'H'
324     Вызывает get_hour(tm->tm_hour, b, e, err, ct)
325     Выходит из ближайшего цикла или switch — break;
326   Ветка 'I'
327     Вызывает get_12_hour(tm->tm_hour, b, e, err, ct)
328     Выходит из ближайшего цикла или switch — break;
329   Ветка 'j'
330     Вызывает get_day_year_num(tm->tm_yday, b, e, err, ct)
331     Выходит из ближайшего цикла или switch — break;
332   Ветка 'm'
333     Вызывает get_month(tm->tm_mon, b, e, err, ct)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка 'M'
336     Вызывает get_minute(tm->tm_min, b, e, err, ct)
337     Выходит из ближайшего цикла или switch — break;
338   Ветка 'n'
339   Ветка 't'
340     Вызывает get_white_space(b, e, err, ct)
341     Выходит из ближайшего цикла или switch — break;
345   Ветка 'r'
347     Объявляет — const char_type fm[] = {'%', 'I', ':', '%', 'M', ':', '%', 'S', ' ', '%', 'p'};
348     Записывает в b значение get(b, e, iob, err, tm, fm, fm + sizeof(fm)/sizeof(fm[0]))
350     Выходит из ближайшего цикла или switch — break;
351   Ветка 'R'
353     Объявляет — const char_type fm[] = {'%', 'H', ':', '%', 'M'};
354     Записывает в b значение get(b, e, iob, err, tm, fm, fm + sizeof(fm)/sizeof(fm[0]))
356     Выходит из ближайшего цикла или switch — break;
357   Ветка 'S'
358     Вызывает get_second(tm->tm_sec, b, e, err, ct)
359     Выходит из ближайшего цикла или switch — break;
360   Ветка 'T'
362     Объявляет — const char_type fm[] = {'%', 'H', ':', '%', 'M', ':', '%', 'S'};
363     Записывает в b значение get(b, e, iob, err, tm, fm, fm + sizeof(fm)/sizeof(fm[0]))
365     Выходит из ближайшего цикла или switch — break;
366   Ветка 'w'
368     Вызывает get_weekday(tm->tm_wday, b, e, err, ct)
370     Выходит из ближайшего цикла или switch — break;
371   Ветка 'x'
372     Возвращает that_.get_date(b, e, iob, err, tm)
382     Выходит из ближайшего цикла или switch — break;
383   Ветка 'Y'
384     Вызывает get_year4(tm->tm_year, b, e, err, ct)
385     Выходит из ближайшего цикла или switch — break;
386   Ветка '%'
387     Вызывает get_percent(b, e, err, ct)
388     Выходит из ближайшего цикла или switch — break;
389   Ветка default
390     Обновляет err операцией |= с std::ios_base::failbit
392 Возвращает b
```

<a id="sym-1625858"></a>

## boost::chrono::detail::time_get::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 396 · function

```
InputIterator boost::chrono::detail::time_get::get(iter_type b,iter_type e,std::ios_base & iob,std::ios_base::iostate & err,std::tm * tm,const char_type * fmtb,const char_type * fmte) const
```

AST · строки 396–451

```
402 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(iob.getloc());
403 Записывает в err значение std::ios_base::goodbit
404 Цикл с условием — while (fmtb != fmte && err == std::ios_base::goodbit)
406   Если (b == e)
408     Записывает в err значение std::ios_base::failbit
409     Выходит из ближайшего цикла или switch — break;
411   Если (ct.narrow(*fmtb, 0) == '%')
413     Если (++fmtb == fmte)
415       Записывает в err значение std::ios_base::failbit
416       Выходит из ближайшего цикла или switch — break;
418     Объявляет — char cmd = ct.narrow(*fmtb, 0);
419     Объявляет — char opt = '\0';
420     Если (cmd == 'E' || cmd == '0')
422       Если (++fmtb == fmte)
424         Записывает в err значение std::ios_base::failbit
425         Выходит из ближайшего цикла или switch — break;
427       Записывает в opt значение cmd
428       Записывает в cmd значение ct.narrow(*fmtb, 0)
430     Записывает в b значение get(b, e, iob, err, tm, cmd, opt)
431     Операция — ++fmtb
433   Иначе
433     Если (ct.is(std::ctype_base::space, *fmtb))
435       Цикл — for (++fmtb; fmtb != fmte && ct.is(std::ctype_base::space, *fmtb); ++fmtb)
436         Операция — ;
437       Цикл — for ( ; b != e && ct.is(std::ctype_base::space, *b); ++b)
438         Операция — ;
440     Иначе
440       Если (ct.toupper(*b) == ct.toupper(*fmtb))
442         Операция — ++b
443         Операция — ++fmtb
445       Иначе
446         Записывает в err значение std::ios_base::failbit
448 Если (b == e)
449   Обновляет err операцией |= с std::ios_base::eofbit
450 Возвращает b
```

<a id="sym-1625859"></a>

## boost::chrono::detail::time_manip::time_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 463 · function

```
boost::chrono::detail::time_manip::time_manip(timezone tz,std::basic_string<CharT> fmt)
```

AST · строки 463–468

```
465 Инициализирует — : fmt_(fmt), tz_(tz)
467 Пустое тело функции.
```

<a id="sym-1625860"></a>

## boost::chrono::detail::time_manip::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 473 · function

```
void boost::chrono::detail::time_manip::operator ()(std::ios_base & ios) const
```

AST · строки 473–477

```
475 Вызывает set_time_fmt<CharT> (ios, fmt_)
476 Вызывает set_timezone(ios, tz_)
```

<a id="sym-1625861"></a>

## boost::chrono::detail::time_man::time_man

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 485 · function

```
boost::chrono::detail::time_man::time_man(timezone tz)
```

AST · строки 485–490

```
487 Инициализирует — : tz_(tz)
489 Пустое тело функции.
```

<a id="sym-1625862"></a>

## boost::chrono::detail::time_man::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 495 · function

```
void boost::chrono::detail::time_man::operator ()(std::ios_base & ios) const
```

Передаёт управление set_timezone с аргументами ios, tz_. Сам вызов записан как отдельная инструкция.

AST · строки 495–499

```
498 Вызывает set_timezone(ios, tz_)
```

<a id="sym-1625863"></a>

## boost::chrono::time_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 505 · function

```
detail::time_manip<CharT> boost::chrono::time_fmt(timezone tz,const CharT * fmt)
```

AST · строки 505–508

```
507 Возвращает detail::time_manip<CharT>(tz, fmt)
```

<a id="sym-1625864"></a>

## boost::chrono::time_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 511 · function

```
detail::time_manip<CharT> boost::chrono::time_fmt(timezone tz,std::basic_string<CharT> fmt)
```

AST · строки 511–515

```
514 Возвращает detail::time_manip<CharT>(tz, fmt)
```

<a id="sym-1625865"></a>

## boost::chrono::time_fmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 517 · function

```
detail::time_man boost::chrono::time_fmt(timezone f)
```

Возвращает результат detail::time_man с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает detail::time_man(f)
```

<a id="sym-1625866"></a>

## boost::chrono::time_fmt_io_saver::time_fmt_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 543 · function

```
boost::chrono::time_fmt_io_saver::time_fmt_io_saver(state_type & s)
```

AST · строки 543–546

```
543 Инициализирует — : s_save_(s), a_save_(get_time_fmt<CharT>(s_save_))
545 Пустое тело функции.
```

<a id="sym-1625867"></a>

## boost::chrono::time_fmt_io_saver::time_fmt_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 553 · function

```
boost::chrono::time_fmt_io_saver::time_fmt_io_saver(state_type & s,aspect_type new_value)
```

AST · строки 553–557

```
553 Инициализирует — : s_save_(s), a_save_(get_time_fmt<CharT>(s_save_))
556 Вызывает set_time_fmt(s_save_, new_value)
```

<a id="sym-1625868"></a>

## boost::chrono::time_fmt_io_saver::~time_fmt_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 564 · function

```
boost::chrono::time_fmt_io_saver::~time_fmt_io_saver()
```

Передаёт управление this->restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает this->restore()
```

<a id="sym-1625869"></a>

## boost::chrono::time_fmt_io_saver::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 572 · function

```
void boost::chrono::time_fmt_io_saver::restore()
```

Передаёт управление set_time_fmt с аргументами s_save_, a_save_. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает set_time_fmt(s_save_, a_save_)
```

<a id="sym-1625870"></a>

## boost::chrono::timezone_io_saver::timezone_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 599 · function

```
boost::chrono::timezone_io_saver::timezone_io_saver(state_type & s)
```

AST · строки 599–602

```
599 Инициализирует — : s_save_(s), a_save_(get_timezone(s_save_))
601 Пустое тело функции.
```

<a id="sym-1625871"></a>

## boost::chrono::timezone_io_saver::timezone_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 609 · function

```
boost::chrono::timezone_io_saver::timezone_io_saver(state_type & s,aspect_type new_value)
```

AST · строки 609–613

```
609 Инициализирует — : s_save_(s), a_save_(get_timezone(s_save_))
612 Вызывает set_timezone(s_save_, new_value)
```

<a id="sym-1625872"></a>

## boost::chrono::timezone_io_saver::~timezone_io_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 620 · function

```
boost::chrono::timezone_io_saver::~timezone_io_saver()
```

Передаёт управление this->restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 620–623

```
622 Вызывает this->restore()
```

<a id="sym-1625873"></a>

## boost::chrono::timezone_io_saver::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 628 · function

```
void boost::chrono::timezone_io_saver::restore()
```

Передаёт управление set_timezone с аргументами s_save_, a_save_. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает set_timezone(s_save_, a_save_)
```

<a id="sym-1625874"></a>

## boost::chrono::timezone_io_saver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 633 · prototype

```
timezone_io_saver & boost::chrono::timezone_io_saver::operator =(timezone_io_saver const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625875"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 650 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const time_point<Clock,Duration> & tp)
```

AST с фрагментами · строки 650–704

```
653 Объявляет — bool failed = false;
654 Операция — BOOST_TRY { std::ios_base::iostate err = std::ios_base::goodbit
657 Операция — BOOST_TRY { typename std::basic_ostream<CharT, Traits>::sentry opfx(os)
660 Если (bool(opfx))
662   Если (!std::has_facet<time_point_put<CharT> >(os.getloc()))
664     Если (time_point_put<CharT> ().put(os, os, os.fill(), tp) .failed())
666       Записывает в err значение std::ios_base::badbit
669   Иначе
671     Если (std::use_facet<time_point_put<CharT> >(os.getloc()) .put(os, os, os.fill(), tp).failed())
673       Записывает в err значение std::ios_base::badbit
676   Вызывает os.width(0)
```

<a id="sym-1625876"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 708 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,time_point<Clock,Duration> & tp)
```

AST с фрагментами · строки 708–745

```
710 Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
712 Операция — BOOST_TRY { typename std::basic_istream<CharT, Traits>::sentry ipfx(is)
715 Если (bool(ipfx))
717   Если (!std::has_facet<time_point_get<CharT> >(is.getloc()))
719     Вызывает time_point_get<CharT> ().get(is, std::istreambuf_iterator<CharT, Traits>(), is, err, tp)
721   Иначе
723     Вызывает std::use_facet<time_point_get<CharT> >(is.getloc()).get(is, std::istreambuf_iterator<CharT, Traits>(), is, err, tp)
```

<a id="sym-1625877"></a>

## boost::chrono::detail::is_leap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 753 · function

```
int32_t boost::chrono::detail::is_leap(int32_t year)
```

AST · строки 753–762

```
755 Если (year % 400 == 0)
756   Возвращает 1
757 Если (year % 100 == 0)
758   Возвращает 0
759 Если (year % 4 == 0)
760   Возвращает 1
761 Возвращает 0
```

<a id="sym-1625878"></a>

## boost::chrono::detail::days_from_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 763 · function

```
int32_t boost::chrono::detail::days_from_0(int32_t year)
```

AST · строки 763–767

```
765 Операция — year--
766 Возвращает 365 * year + (year / 400) - (year/100) + (year / 4)
```

<a id="sym-1625879"></a>

## boost::chrono::detail::days_from_1970

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 768 · function

```
int32_t boost::chrono::detail::days_from_1970(int32_t year)
```

AST · строки 768–772

```
770 Объявляет — static const int32_t days_from_0_to_1970 = days_from_0(1970);
771 Возвращает days_from_0(year) - days_from_0_to_1970
```

<a id="sym-1625880"></a>

## boost::chrono::detail::days_from_1jan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 773 · function

```
int32_t boost::chrono::detail::days_from_1jan(int32_t year,int32_t month,int32_t day)
```

AST · строки 773–782

```
775 Объявляет — static const int32_t days[2][12] = { { 0,31,59,90,120,151,181,212,243,273,304,334}, { 0,31,60,91,121,152,182,213,244,274,305,335} };
781 Возвращает days[is_leap(year)][month-1] + day - 1
```

<a id="sym-1625881"></a>

## boost::chrono::detail::internal_timegm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 784 · function

```
time_t boost::chrono::detail::internal_timegm(std::tm const * t)
```

AST · строки 784–808

```
786 Объявляет — int year = t->tm_year + 1900;
787 Объявляет — int month = t->tm_mon;
788 Если (month > 11)
790   Обновляет year операцией += с month/12
791   Обновляет month операцией %= с 12
793 Иначе
793   Если (month < 0)
795     Объявляет — int years_diff = (-month + 11)/12;
796     Обновляет year операцией -= с years_diff
797     Обновляет month операцией += с 12 * years_diff
799 Операция — month++
800 Объявляет — int day = t->tm_mday;
801 Объявляет — int day_of_year = days_from_1jan(year,month,day);
802 Объявляет — int days_since_epoch = days_from_1970(year) + day_of_year ;
804 Объявляет — time_t seconds_in_day = 3600 * 24;
805 Объявляет — time_t result = seconds_in_day * days_since_epoch + 3600 * t->tm_hour + 60 * t->tm_min + t->tm_sec;
807 Возвращает result
```

<a id="sym-1625882"></a>

## boost::chrono::detail::days_before_years

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 820 · function

```
unsigned boost::chrono::detail::days_before_years(int32_t y)
```

AST · строки 820–823

```
822 Возвращает y * 365 + y / 4 - y / 100 + y / 400
```

<a id="sym-1625883"></a>

## boost::chrono::detail::civil_from_days

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 831 · function

```
void boost::chrono::detail::civil_from_days(Int z,Int & y,unsigned & m,unsigned & d)
```

AST · строки 831–848

```
833 Вызывает BOOST_STATIC_ASSERT_MSG(std::numeric_limits<unsigned>::digits >= 18, "This algorithm has not been ported to a 16 bit unsigned integer")
835 Вызывает BOOST_STATIC_ASSERT_MSG(std::numeric_limits<Int>::digits >= 20, "This algorithm has not been ported to a 16 bit signed integer")
837 Обновляет z операцией += с 719468
838 Объявляет — const Int era = (z >= 0 ? z : z - 146096) / 146097;
839 Объявляет — const unsigned doe = static_cast<unsigned>(z - era * 146097);
840 Объявляет — const unsigned yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
841 Записывает в y значение static_cast<Int>(yoe) + era * 400
842 Объявляет — const unsigned doy = doe - (365*yoe + yoe/4 - yoe/100);
843 Объявляет — const unsigned mp = (5*doy + 2)/153;
844 Записывает в d значение doy - (153*mp+2)/5 + 1
845 Записывает в m значение mp + (mp < 10 ? 3 : -9)
846 Обновляет y операцией += с (m <= 2)
847 Операция — --m
```

<a id="sym-1625884"></a>

## boost::chrono::detail::internal_gmtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 849 · function

```
std::tm * boost::chrono::detail::internal_gmtime(std::time_t const * t,std::tm * tm)
```

AST · строки 849–912

```
851 Если (t==0)
851   Возвращает 0
852 Если (tm==0)
852   Возвращает 0
854 Ветка препроцессора — #if 0
855   Объявляет — static const unsigned char day_of_year_month[2][366] = { { 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12 }, { 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12 } };
864   Объявляет — static const int32_t days_in_year_before[2][13] = { { -1, 30, 58, 89, 119, 150, 180, 211, 242, 272, 303, 333, 364 }, { -1, 30, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365 } };
871 Объявляет — const time_t seconds_in_day = 3600 * 24;
872 Объявляет — int32_t days_since_epoch = static_cast<int32_t>(*t / seconds_in_day);
873 Объявляет — int32_t hms = static_cast<int32_t>(*t - seconds_in_day*days_since_epoch);
874 Если (hms < 0)
875   Обновляет days_since_epoch операцией -= с 1
876   Записывает в hms значение seconds_in_day+hms
879 Ветка препроцессора — #if 0
880   Объявляет — int32_t x = days_since_epoch;
881   Объявляет — int32_t y = static_cast<int32_t> (static_cast<long long> (x + 2) * 400 / 146097);
883   Объявляет — const int32_t ym1 = y - 1;
884   Объявляет — int32_t doy = x - days_before_years(y);
885   Объявляет — const int32_t doy1 = x - days_before_years(ym1);
886   Объявляет — const int32_t N = std::numeric_limits<int>::digits - 1;
887   Объявляет — const int32_t mask1 = doy >> N;
888   Объявляет — const int32_t mask0 = ~mask1;
889   Записывает в doy значение (doy & mask0) | (doy1 & mask1)
890   Записывает в y значение (y & mask0) | (ym1 & mask1)
892   Обновляет y операцией += с 70
893   Записывает в tm->tm_year значение y
894   Объявляет — const int32_t leap = is_leap(y);
895   Записывает в tm->tm_mon значение day_of_year_month[leap][doy]-1
896   Записывает в tm->tm_mday значение doy - days_in_year_before[leap][tm->tm_mon]
897   Ветка препроцессора — #else
898     Объявляет — int32_t y;
899     Объявляет — unsigned m, d;
900     Вызывает civil_from_days(days_since_epoch, y, m, d)
901     Записывает в tm->tm_year значение y-1900
901     Записывает в tm->tm_mon значение m
901     Записывает в tm->tm_mday значение d
904 Записывает в tm->tm_hour значение hms / 3600
905 Объявляет — const int ms = hms % 3600;
906 Записывает в tm->tm_min значение ms / 60
907 Записывает в tm->tm_sec значение ms % 60
909 Записывает в tm->tm_isdst значение -1
910 Операция — (void)mktime(tm)
911 Возвращает tm
```

<a id="sym-1625885"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 921 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const time_point<system_clock,Duration> & tp)
```

AST с фрагментами · строки 921–1036

```
923 Объявляет — typename std::basic_ostream<CharT, Traits>::sentry ok(os);
924 Если (bool(ok))
926   Объявляет — bool failed = false;
927   Операция — BOOST_TRY { const CharT* pb = 0
930   Объявляет — const CharT* pe = pb;
931   Объявляет — std::basic_string<CharT> fmt = get_time_fmt<CharT> (os);
932   Записывает в pb значение fmt.data()
933   Записывает в pe значение pb + fmt.size()
935   Объявляет — timezone tz = get_timezone(os);
936   Объявляет — std::locale loc = os.getloc();
937   Объявляет — time_t t = system_clock::to_time_t(time_point_cast<system_clock::duration>(tp));
938   Объявляет — std::tm tm;
939   Вызывает std::memset(&tm, 0, sizeof(std::tm))
940   Если (tz == timezone::local)
942     Ветка препроцессора — #if defined BOOST_WINDOWS && ! defined(__CYGWIN__)
943       Ветка препроцессора — #if BOOST_MSVC < 1400 // localtime_s doesn't exist in vc7.1
944         Объявляет — std::tm *tmp = 0;
945         Если ((tmp=localtime(&t)) == 0)
946           Записывает в failed значение true
947         Иначе
948           Записывает в tm значение *tmp
949         Ветка препроцессора — # else
950           Если (localtime_s(&tm, &t) != 0)
950             Записывает в failed значение true
952       Ветка препроцессора — #else
953         Если (localtime_r(&t, &tm) == 0)
953           Записывает в failed значение true
956   Иначе
958     Ветка препроцессора — #if defined BOOST_CHRONO_INTERNAL_GMTIME
959       Если (detail::internal_gmtime(&t, &tm) == 0)
959         Записывает в failed значение true
961       Ветка препроцессора — #elif defined BOOST_WINDOWS && ! defined(__CYGWIN__)
962         Объявляет — std::tm *tmp = 0;
963         Если ((tmp = gmtime(&t)) == 0)
964           Записывает в failed значение true
965         Иначе
966           Записывает в tm значение *tmp
967         Ветка препроцессора — #else
968           Если (gmtime_r(&t, &tm) == 0)
968             Записывает в failed значение true
969           Записывает в tm.tm_isdst значение -1
970           Операция — (void)mktime(&tm)
975   Если (!failed)
977     Объявляет — const std::time_put<CharT>& tpf = std::use_facet<std::time_put<CharT> >(loc);
978     Если (pb == pe)
980       Объявляет — CharT pattern[] = { '%', 'Y', '-', '%', 'm', '-', '%', 'd', ' ', '%', 'H', ':', '%', 'M', ':' };
982       Записывает в pb значение pattern
983       Записывает в pe значение pb + sizeof (pattern) / sizeof(CharT)
984       Записывает в failed значение tpf.put(os, os, os.fill(), &tm, pb, pe).failed()
985       Если (!failed)
987         Объявляет — duration<fractional_seconds> d = tp - system_clock::from_time_t(t) + seconds(tm.tm_sec);
988         Если (d.count() < 10)
988           Операция — os << CharT('0')
992         Объявляет — std::ios::fmtflags flgs = os.flags();
993         Вызывает os.setf(std::ios::fixed, std::ios::floatfield)
997         Вызывает os.precision(9)
998         Операция — os << d.count()
1002         Вызывает os.flags(flgs)
1003         Если (tz == timezone::local)
1005           Объявляет — CharT sub_pattern[] = { ' ', '%', 'z' };
1007           Записывает в pb значение sub_pattern
1008           Записывает в pe значение pb + +sizeof (sub_pattern) / sizeof(CharT)
1009           Записывает в failed значение tpf.put(os, os, os.fill(), &tm, pb, pe).failed()
1011         Иначе
1013           Объявляет — CharT sub_pattern[] = { ' ', '+', '0', '0', '0', '0', 0 };
1015           Операция — os << sub_pattern
1019     Иначе
1021       Записывает в failed значение tpf.put(os, os, os.fill(), &tm, pb, pe).failed()
1025 Вложенное определение — BOOST_CATCH (...)
1029 Вложенное определение — BOOST_CATCH_END
```

<a id="sym-1625886"></a>

## boost::chrono::detail::extract_z

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 1043 · function

```
minutes boost::chrono::detail::extract_z(InputIterator & b,InputIterator e,std::ios_base::iostate & err,const std::ctype<CharT> & ct)
```

AST · строки 1043–1097

```
1045 Объявляет — int min = 0;
1046 Если (b != e)
1048   Объявляет — char cn = ct.narrow(*b, 0);
1049   Если (cn != '+' && cn != '-')
1051     Обновляет err операцией |= с std::ios_base::failbit
1052     Возвращает minutes(0)
1054   Объявляет — int sn = cn == '-' ? -1 : 1;
1055   Объявляет — int hr = 0;
1056   Цикл — for (int i = 0; i < 2; ++i)
1058     Если (++b == e)
1060       Обновляет err операцией |= с std::ios_base::eofbit | std::ios_base::failbit
1061       Возвращает minutes(0)
1063     Записывает в cn значение ct.narrow(*b, 0)
1064     Если (! ('0' <= cn && cn <= '9'))
1066       Обновляет err операцией |= с std::ios_base::failbit
1067       Возвращает minutes(0)
1069     Записывает в hr значение hr * 10 + cn - '0'
1071   Цикл — for (int i = 0; i < 2; ++i)
1073     Если (++b == e)
1075       Обновляет err операцией |= с std::ios_base::eofbit | std::ios_base::failbit
1076       Возвращает minutes(0)
1078     Записывает в cn значение ct.narrow(*b, 0)
1079     Если (! ('0' <= cn && cn <= '9'))
1081       Обновляет err операцией |= с std::ios_base::failbit
1082       Возвращает minutes(0)
1084     Записывает в min значение min * 10 + cn - '0'
1086   Если (++b == e)
1087     Обновляет err операцией |= с std::ios_base::eofbit
1089   Обновляет min операцией += с hr * 60
1090   Обновляет min операцией *= с sn
1092 Иначе
1094   Обновляет err операцией |= с std::ios_base::eofbit | std::ios_base::failbit
1096 Возвращает minutes(min)
```

<a id="sym-1625887"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_io.hpp, строка 1105 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,time_point<system_clock,Duration> & tp)
```

AST с фрагментами · строки 1105–1241

```
1107 Объявляет — typename std::basic_istream<CharT, Traits>::sentry ok(is);
1108 Если (bool(ok))
1110   Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
1111   Операция — BOOST_TRY { const CharT* pb = 0
1114   Объявляет — const CharT* pe = pb;
1115   Объявляет — std::basic_string<CharT> fmt = get_time_fmt<CharT> (is);
1116   Записывает в pb значение fmt.data()
1117   Записывает в pe значение pb + fmt.size()
1119   Объявляет — timezone tz = get_timezone(is);
1120   Объявляет — std::locale loc = is.getloc();
1121   Объявляет — const std::time_get<CharT>& tg = std::use_facet<std::time_get<CharT> >(loc);
1122   Объявляет — const std::ctype<CharT>& ct = std::use_facet<std::ctype<CharT> >(loc);
1123   Объявляет — tm tm;
1124   Вызывает std::memset(&tm, 0, sizeof(std::tm))
1126   Операция — typedef std::istreambuf_iterator<CharT, Traits> It;
1127   Если (pb == pe)
1129     Объявляет — CharT pattern[] = { '%', 'Y', '-', '%', 'm', '-', '%', 'd', ' ', '%', 'H', ':', '%', 'M', ':' };
1131     Записывает в pb значение pattern
1132     Записывает в pe значение pb + sizeof (pattern) / sizeof(CharT)
1134     Ветка препроцессора — #if defined BOOST_CHRONO_USES_INTERNAL_TIME_GET
1135       Объявляет — const detail::time_get<CharT>& dtg(tg);
1136       Вызывает dtg.get(is, 0, is, err, &tm, pb, pe)
1137       Ветка препроцессора — #else
1138         Вызывает tg.get(is, 0, is, err, &tm, pb, pe)
1140     Если (err & std::ios_base::failbit)
1140       Переходит к метке — goto exit;
1141     Объявляет — fractional_seconds sec;
1142     Объявляет — CharT c = CharT();
1143     Объявляет — std::ios::fmtflags flgs = is.flags();
1144     Вызывает is.setf(std::ios::fixed, std::ios::floatfield)
1145     Вызывает is.precision(9)
1146     Операция — is >> sec
1147     Вызывает is.flags(flgs)
1148     Если (is.fail())
1150       Обновляет err операцией |= с std::ios_base::failbit
1151       Переходит к метке — goto exit;
1153     Объявляет — It i(is);
1154     Объявляет — It eof;
1155     Записывает в c значение *i
1156     Если (++i == eof || c != ' ')
1158       Обновляет err операцией |= с std::ios_base::failbit
1159       Переходит к метке — goto exit;
1161     Объявляет — minutes min = detail::extract_z(i, eof, err, ct);
1163     Если (err & std::ios_base::failbit)
1163       Переходит к метке — goto exit;
1164     Объявляет — time_t t;
1166     Ветка препроцессора — #if defined BOOST_CHRONO_INTERNAL_TIMEGM
1167       Записывает в t значение detail::internal_timegm(&tm)
1168       Ветка препроцессора — #else
1169         Записывает в t значение timegm(&tm)
1171     Записывает в tp значение time_point_cast<Duration>( system_clock::from_time_t(t) - min + round<system_clock::duration> (duration<fractional_seconds> (sec)) )
1175   Иначе
1177     Объявляет — const CharT z[2] = { '%', 'z' };
1179     Объявляет — const CharT* fz = std::search(pb, pe, z, z + 2);
1180     Ветка препроцессора — #if defined BOOST_CHRONO_USES_INTERNAL_TIME_GET
1181       Объявляет — const detail::time_get<CharT>& dtg(tg);
1182       Вызывает dtg.get(is, 0, is, err, &tm, pb, fz)
1183       Ветка препроцессора — #else
1184         Вызывает tg.get(is, 0, is, err, &tm, pb, fz)
1186     Объявляет — minutes minu(0);
1187     Если (fz != pe)
1189       Если (err != std::ios_base::goodbit)
1191         Обновляет err операцией |= с std::ios_base::failbit
1192         Переходит к метке — goto exit;
1194       Объявляет — It i(is);
1195       Объявляет — It eof;
1196       Записывает в minu значение detail::extract_z(i, eof, err, ct)
1197       Если (err & std::ios_base::failbit)
1197         Переходит к метке — goto exit;
1198       Если (fz + 2 != pe)
1200         Если (err != std::ios_base::goodbit)
1202           Обновляет err операцией |= с std::ios_base::failbit
1203           Переходит к метке — goto exit;
1205         Ветка препроцессора — #if defined BOOST_CHRONO_USES_INTERNAL_TIME_GET
1206           Объявляет — const detail::time_get<CharT>& dtg(tg);
1207           Вызывает dtg.get(is, 0, is, err, &tm, fz + 2, pe)
1208           Ветка препроцессора — #else
1209             Вызывает tg.get(is, 0, is, err, &tm, fz + 2, pe)
1211         Если (err & std::ios_base::failbit)
1211           Переходит к метке — goto exit;
1214     Записывает в tm.tm_isdst значение -1
1215     Объявляет — time_t t;
1216     Если (tz == timezone::utc || fz != pe)
1218       Ветка препроцессора — #if defined BOOST_CHRONO_INTERNAL_TIMEGM
1219         Записывает в t значение detail::internal_timegm(&tm)
1220         Ветка препроцессора — #else
1221           Записывает в t значение timegm(&tm)
1224     Иначе
1226       Записывает в t значение mktime(&tm)
1228     Записывает в tp значение time_point_cast<Duration>( system_clock::from_time_t(t) - minu )
1233 Вложенное определение — BOOST_CATCH (...)
1237 Объявляет — BOOST_CATCH_END exit: is.setstate(err);
```

<a id="sym-1625888"></a>

## boost::chrono::time_point_put::time_point_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 61 · function

```
boost::chrono::time_point_put::time_point_put(size_t refs=0)
```

AST · строки 61–64

```
61 Инициализирует — : std::locale::facet(refs)
63 Пустое тело функции.
```

<a id="sym-1625889"></a>

## boost::chrono::time_point_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 93 · function

```
iter_type boost::chrono::time_point_put::put(iter_type i,std::ios_base & ios,char_type fill,time_point<Clock,Duration> const & tp,const CharT * pattern,const CharT * pat_end) const
```

AST · строки 93–107

```
96 Если (std::has_facet<time_point_units<CharT> >(ios.getloc()))
98   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(ios.getloc());
100   Возвращает put(facet, i, ios, fill, tp, pattern, pat_end)
102 Иначе
104   Объявляет — time_point_units_default<CharT> facet;
105   Возвращает put(facet, i, ios, fill, tp, pattern, pat_end)
```

<a id="sym-1625890"></a>

## boost::chrono::time_point_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 110 · function

```
iter_type boost::chrono::time_point_put::put(time_point_units<CharT> const & units_facet,iter_type s,std::ios_base & ios,char_type fill,time_point<Clock,Duration> const & tp,const CharT * pattern,const CharT * pat_end) const
```

AST · строки 110–146

```
114 Объявляет — const std::ctype<char_type>& ct = std::use_facet<std::ctype<char_type> >(ios.getloc());
115 Цикл — for (; pattern != pat_end; ++pattern)
117   Если (ct.narrow(*pattern, 0) == '%')
119     Если (++pattern == pat_end)
121       Записывает в *s++ значение pattern[-1]
122       Выходит из ближайшего цикла или switch — break;
124     Объявляет — char fmt = ct.narrow(*pattern, 0);
125     Выбор ветви — switch (fmt)
127       Ветка 'd'
129         Записывает в s значение put_duration(s, ios, fill, tp.time_since_epoch())
130         Выходит из ближайшего цикла или switch — break;
132       Ветка 'e'
134         Записывает в s значение put_epoch<Clock> (units_facet, s, ios)
135         Выходит из ближайшего цикла или switch — break;
137       Ветка default
138         Вызывает BOOST_ASSERT(false && "Boost::Chrono internal error.")
139         Выходит из ближайшего цикла или switch — break;
142   Иначе
143     Записывает в *s++ значение *pattern
145 Возвращает s
```

<a id="sym-1625891"></a>

## boost::chrono::time_point_put::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 163 · function

```
iter_type boost::chrono::time_point_put::put(iter_type i,std::ios_base & ios,char_type fill,time_point<Clock,Duration> const & tp) const
```

AST · строки 163–178

```
165 Если (std::has_facet<time_point_units<CharT> >(ios.getloc()))
167   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(ios.getloc());
169   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
170   Возвращает put(facet, i, ios, fill, tp, str.data(), str.data() + str.size())
172 Иначе
174   Объявляет — time_point_units_default<CharT> facet;
175   Объявляет — std::basic_string<CharT> str = facet.get_pattern();
176   Возвращает put(facet, i, ios, fill, tp, str.data(), str.data() + str.size())
```

<a id="sym-1625892"></a>

## boost::chrono::time_point_put::put_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 190 · function

```
iter_type boost::chrono::time_point_put::put_duration(iter_type i,std::ios_base & ios,char_type fill,duration<Rep,Period> const & d) const
```

AST · строки 190–202

```
192 Если (std::has_facet<duration_put<CharT> >(ios.getloc()))
194   Объявляет — duration_put<CharT> const &facet = std::use_facet<duration_put<CharT> >(ios.getloc());
195   Возвращает facet.put(i, ios, fill, d)
197 Иначе
199   Объявляет — duration_put<CharT> facet;
200   Возвращает facet.put(i, ios, fill, d)
```

<a id="sym-1625893"></a>

## boost::chrono::time_point_put::put_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 219 · function

```
iter_type boost::chrono::time_point_put::put_epoch(iter_type i,std::ios_base & os) const
```

AST · строки 219–231

```
221 Если (std::has_facet<time_point_units<CharT> >(os.getloc()))
223   Объявляет — time_point_units<CharT> const &facet = std::use_facet<time_point_units<CharT> >(os.getloc());
224   Возвращает put_epoch<Clock> (facet, i, os)
226 Иначе
228   Объявляет — time_point_units_default<CharT> facet;
229   Возвращает put_epoch<Clock> (facet, i, os)
```

<a id="sym-1625894"></a>

## boost::chrono::time_point_put::put_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 234 · function

```
iter_type boost::chrono::time_point_put::put_epoch(time_point_units<CharT> const & facet,iter_type s,std::ios_base &) const
```

AST · строки 234–239

```
236 Объявляет — string_type str = facet.template get_epoch<Clock>();
237 Записывает в s значение std::copy(str.begin(), str.end(), s)
238 Возвращает s
```

<a id="sym-1625895"></a>

## boost::chrono::time_point_put::~time_point_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_put.hpp, строка 249 · function

```
boost::chrono::time_point_put::~time_point_put()
```

AST · строки 249–251

```
250 Пустое тело функции.
```

<a id="sym-1625896"></a>

## boost::chrono::get_epoch_custom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 33 · function

```
std::basic_string<CharT> boost::chrono::get_epoch_custom(Clock,TPUFacet & f)
```

AST · строки 33–36

```
35 Возвращает f.do_get_epoch(Clock())
```

<a id="sym-1625897"></a>

## boost::chrono::time_point_units::time_point_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 71 · function

```
boost::chrono::time_point_units::time_point_units(size_t refs=0)
```

AST · строки 71–74

```
71 Инициализирует — : std::locale::facet(refs)
73 Пустое тело функции.
```

<a id="sym-1625898"></a>

## boost::chrono::time_point_units::get_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 79 · prototype

```
string_type boost::chrono::time_point_units::get_pattern() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625899"></a>

## boost::chrono::time_point_units::get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 85 · function

```
string_type boost::chrono::time_point_units::get_epoch() const
```

AST · строки 85–88

```
87 Возвращает get_epoch_custom<CharT>(Clock(), *this)
```

<a id="sym-1625900"></a>

## boost::chrono::time_point_units::~time_point_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 94 · function

```
boost::chrono::time_point_units::~time_point_units()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1625901"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 103 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(system_clock) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625902"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 110 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(steady_clock) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625903"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 118 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(process_real_cpu_clock) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625904"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 125 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(process_user_cpu_clock) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625905"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 131 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(process_system_cpu_clock) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625906"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 137 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(process_cpu_clock) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625907"></a>

## boost::chrono::time_point_units::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 146 · prototype

```
string_type boost::chrono::time_point_units::do_get_epoch(thread_clock) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1625908"></a>

## boost::chrono::time_point_units_default::time_point_units_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 169 · function

```
boost::chrono::time_point_units_default::time_point_units_default(size_t refs=0)
```

AST · строки 169–172

```
169 Инициализирует — : time_point_units<CharT> (refs)
171 Пустое тело функции.
```

<a id="sym-1625909"></a>

## boost::chrono::time_point_units_default::~time_point_units_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 173 · function

```
boost::chrono::time_point_units_default::~time_point_units_default()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1625910"></a>

## boost::chrono::time_point_units_default::get_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 178 · function

```
string_type boost::chrono::time_point_units_default::get_pattern() const
```

AST · строки 178–185

```
180 Объявляет — static const CharT t[] = { '%', 'd', '%', 'e' };
182 Объявляет — static const string_type pattern(t, t + sizeof (t) / sizeof (t[0]));
184 Возвращает pattern
```

<a id="sym-1625911"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 192 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(system_clock) const
```

AST · строки 192–195

```
194 Возвращает clock_string<system_clock,CharT>::since()
```

<a id="sym-1625912"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 200 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(steady_clock) const
```

AST · строки 200–203

```
202 Возвращает clock_string<steady_clock,CharT>::since()
```

<a id="sym-1625913"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 210 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(process_real_cpu_clock) const
```

AST · строки 210–213

```
212 Возвращает clock_string<process_real_cpu_clock,CharT>::since()
```

<a id="sym-1625914"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 219 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(process_user_cpu_clock) const
```

AST · строки 219–222

```
221 Возвращает clock_string<process_user_cpu_clock,CharT>::since()
```

<a id="sym-1625915"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 227 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(process_system_cpu_clock) const
```

AST · строки 227–230

```
229 Возвращает clock_string<process_system_cpu_clock,CharT>::since()
```

<a id="sym-1625916"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 235 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(process_cpu_clock) const
```

AST · строки 235–238

```
237 Возвращает clock_string<process_cpu_clock,CharT>::since()
```

<a id="sym-1625917"></a>

## boost::chrono::time_point_units_default::do_get_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/time_point_units.hpp, строка 247 · function

```
string_type boost::chrono::time_point_units_default::do_get_epoch(thread_clock) const
```

AST · строки 247–250

```
249 Возвращает clock_string<thread_clock,CharT>::since()
```

<a id="sym-1625918"></a>

## boost::chrono::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/timezone.hpp, строка 22 · function

```
boost::chrono::BOOST_SCOPED_ENUM_DECLARE_BEGIN(timezone)
```

Текст тела в диапазоне Ctags · строки 22–25

```
24 Строка реализации — utc, local
```

<a id="sym-1625919"></a>

## boost::chrono::xalloc_key_initializer::xalloc_key_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 54 · function

```
boost::chrono::xalloc_key_initializer::xalloc_key_initializer()
```

AST · строки 54–61

```
56 Если (!detail::xalloc_key_holder<T>::initialized)
58   Записывает в detail::xalloc_key_holder<T>::value значение std::ios_base::xalloc()
59   Записывает в detail::xalloc_key_holder<T>::initialized значение true
```

<a id="sym-1625920"></a>

## boost::chrono::ios_state_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 69 · prototype

```
ios_state_ptr & boost::chrono::ios_state_ptr::operator =(ios_state_ptr const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625921"></a>

## boost::chrono::ios_state_ptr::ios_state_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 81 · function

```
boost::chrono::ios_state_ptr::ios_state_ptr(std::ios_base & ios)
```

AST · строки 81–85

```
81 Инициализирует — : ios_(ios)
83 Пустое тело функции.
```

<a id="sym-1625922"></a>

## boost::chrono::ios_state_ptr::~ios_state_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 89 · function

```
boost::chrono::ios_state_ptr::~ios_state_ptr()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1625923"></a>

## boost::chrono::ios_state_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 99 · function

```
T const * boost::chrono::ios_state_ptr::get() const
```

Границы Ctags · строки 99–108

```
101 Вызывает register_once(index(), ios_)
102 Объявляет — void* &pw = ios_.pword(index());
103 Если (pw == 0)
105   Возвращает 0
107 Возвращает static_cast<const T*> (pw)
```

<a id="sym-1625924"></a>

## boost::chrono::ios_state_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 115 · function

```
T * boost::chrono::ios_state_ptr::get()
```

Границы Ctags · строки 115–124

```
117 Вызывает register_once(index(), ios_)
118 Объявляет — void* &pw = ios_.pword(index());
119 Если (pw == BOOST_NULLPTR)
121   Возвращает BOOST_NULLPTR
123 Возвращает static_cast<T*> (pw)
```

<a id="sym-1625925"></a>

## boost::chrono::ios_state_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 129 · function

```
T * boost::chrono::ios_state_ptr::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает get()
```

<a id="sym-1625926"></a>

## boost::chrono::ios_state_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 137 · function

```
T const * boost::chrono::ios_state_ptr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает get()
```

<a id="sym-1625927"></a>

## boost::chrono::ios_state_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 147 · function

```
T & boost::chrono::ios_state_ptr::operator *()
```

Границы Ctags · строки 147–150

```
149 Возвращает *get()
```

<a id="sym-1625928"></a>

## boost::chrono::ios_state_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 156 · function

```
T const & boost::chrono::ios_state_ptr::operator *() const
```

Границы Ctags · строки 156–159

```
158 Возвращает *get()
```

<a id="sym-1625929"></a>

## boost::chrono::ios_state_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 165 · function

```
T * boost::chrono::ios_state_ptr::release()
```

Границы Ctags · строки 165–171

```
167 Объявляет — void*& pw = ios_.pword(index());
168 Объявляет — T* ptr = static_cast<T*> (pw);
169 Записывает в pw значение 0
170 Возвращает ptr
```

<a id="sym-1625930"></a>

## boost::chrono::ios_state_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 178 · function

```
void boost::chrono::ios_state_ptr::reset(T * new_ptr=0)
```

AST · строки 178–184

```
180 Вызывает register_once(index(), ios_)
181 Объявляет — void*& pw = ios_.pword(index());
182 Операция — delete static_cast<T*> (pw)
183 Записывает в pw значение new_ptr
```

<a id="sym-1625931"></a>

## boost::chrono::ios_state_ptr::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 188 · function

```
boost::chrono::ios_state_ptr::operator bool_type() const
```

Границы Ctags · строки 188–191

```
190 Возвращает (get()!=0)?&ios_state_ptr::release:0
```

<a id="sym-1625932"></a>

## boost::chrono::ios_state_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 192 · function

```
bool boost::chrono::ios_state_ptr::operator !() const
```

AST · строки 192–195

```
194 Возвращает (get()==0)?&ios_state_ptr::release:0
```

<a id="sym-1625933"></a>

## boost::chrono::ios_state_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 200 · function

```
boost::chrono::ios_state_ptr::operator bool() const
```

Границы Ctags · строки 200–203

```
202 Возвращает get()!=0
```

<a id="sym-1625934"></a>

## boost::chrono::ios_state_ptr::getios

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 206 · function

```
std::ios_base & boost::chrono::ios_state_ptr::getios()
```

Границы Ctags · строки 206–209

```
208 Возвращает ios_
```

<a id="sym-1625935"></a>

## boost::chrono::ios_state_ptr::getios

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 210 · function

```
std::ios_base & boost::chrono::ios_state_ptr::getios() const
```

Границы Ctags · строки 210–213

```
212 Возвращает ios_
```

<a id="sym-1625936"></a>

## boost::chrono::ios_state_ptr::operator std::ios_base&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 217 · function

```
boost::chrono::ios_state_ptr::operator std::ios_base&()
```

Границы Ctags · строки 217–220

```
219 Возвращает ios_
```

<a id="sym-1625937"></a>

## boost::chrono::ios_state_ptr::operator std::ios_base&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 224 · function

```
boost::chrono::ios_state_ptr::operator std::ios_base&() const
```

Границы Ctags · строки 224–227

```
226 Возвращает ios_
```

<a id="sym-1625938"></a>

## boost::chrono::ios_state_ptr::is_registerd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 229 · function

```
bool boost::chrono::ios_state_ptr::is_registerd(std::ios_base & ios)
```

AST · строки 229–233

```
231 Объявляет — long iw = ios.iword(index());
232 Возвращает (iw == 1)
```

<a id="sym-1625939"></a>

## boost::chrono::ios_state_ptr::set_registered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 234 · function

```
void boost::chrono::ios_state_ptr::set_registered(std::ios_base & ios)
```

AST · строки 234–238

```
236 Объявляет — long& iw = ios.iword(index());
237 Записывает в iw значение 1
```

<a id="sym-1625940"></a>

## boost::chrono::ios_state_ptr::callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 239 · function

```
void boost::chrono::ios_state_ptr::callback(std::ios_base::event evt,std::ios_base & ios,int index)
```

AST · строки 239–266

```
241 Выбор ветви — switch (evt)
243   Ветка std::ios_base::erase_event
245     Объявляет — void*& pw = ios.pword(index);
246     Если (pw != BOOST_NULLPTR)
248       Объявляет — T* ptr = static_cast<T*> (pw);
249       Операция — delete ptr
250       Записывает в pw значение BOOST_NULLPTR
252     Выходит из ближайшего цикла или switch — break;
254   Ветка std::ios_base::copyfmt_event
256     Объявляет — void*& pw = ios.pword(index);
257     Если (pw != BOOST_NULLPTR)
259       Записывает в pw значение new T(*static_cast<T*> (pw))
261     Выходит из ближайшего цикла или switch — break;
263   Ветка default
264     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1625941"></a>

## boost::chrono::ios_state_ptr::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 268 · function

```
int boost::chrono::ios_state_ptr::index()
```

AST · строки 268–271

```
270 Возвращает detail::xalloc_key_holder<Final>::value
```

<a id="sym-1625942"></a>

## boost::chrono::ios_state_ptr::register_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 273 · function

```
void boost::chrono::ios_state_ptr::register_once(int indx,std::ios_base & ios)
```

AST · строки 273–281

```
276 Если (!is_registerd(ios))
278   Вызывает set_registered(ios)
279   Вызывает ios.register_callback(callback, indx)
```

<a id="sym-1625943"></a>

## boost::chrono::ios_state_not_null_ptr::ios_state_not_null_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 303 · function

```
boost::chrono::ios_state_not_null_ptr::ios_state_not_null_ptr(std::ios_base & ios)
```

AST · строки 303–310

```
303 Инициализирует — : base_type(ios)
306 Если (this->get() == BOOST_NULLPTR)
308   Вызывает this->base_type::reset(new T())
```

<a id="sym-1625944"></a>

## boost::chrono::ios_state_not_null_ptr::~ios_state_not_null_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 311 · function

```
boost::chrono::ios_state_not_null_ptr::~ios_state_not_null_ptr()
```

AST · строки 311–313

```
312 Пустое тело функции.
```

<a id="sym-1625945"></a>

## boost::chrono::ios_state_not_null_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 315 · function

```
void boost::chrono::ios_state_not_null_ptr::reset(T * new_value)
```

AST · строки 315–319

```
317 Вызывает BOOST_ASSERT(new_value!=BOOST_NULLPTR)
318 Вызывает this->base_type::reset(new_value)
```

<a id="sym-1625946"></a>

## boost::chrono::ios_flags::ios_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 335 · function

```
boost::chrono::ios_flags::ios_flags(std::ios_base & ios)
```

AST · строки 335–338

```
335 Инициализирует — : ios_(ios)
337 Пустое тело функции.
```

<a id="sym-1625947"></a>

## boost::chrono::ios_flags::~ios_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 339 · function

```
boost::chrono::ios_flags::~ios_flags()
```

AST · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-1625948"></a>

## boost::chrono::ios_flags::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 345 · function

```
long boost::chrono::ios_flags::flags() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает value()
```

<a id="sym-1625949"></a>

## boost::chrono::ios_flags::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 355 · function

```
long boost::chrono::ios_flags::flags(long v)
```

Границы Ctags · строки 355–360

```
357 Объявляет — long tmp = flags();
358 Записывает в ref() значение v
359 Возвращает tmp
```

<a id="sym-1625950"></a>

## boost::chrono::ios_flags::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 367 · function

```
long boost::chrono::ios_flags::setf(long v)
```

AST · строки 367–372

```
369 Объявляет — long tmp = value();
370 Обновляет ref() операцией |= с v
371 Возвращает tmp
```

<a id="sym-1625951"></a>

## boost::chrono::ios_flags::unsetf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 378 · function

```
void boost::chrono::ios_flags::unsetf(long mask)
```

AST · строки 378–381

```
380 Обновляет ref() операцией &= с ~mask
```

<a id="sym-1625952"></a>

## boost::chrono::ios_flags::setf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 390 · function

```
long boost::chrono::ios_flags::setf(long v,long mask)
```

AST · строки 390–396

```
392 Объявляет — long tmp = value();
393 Вызывает unsetf(mask)
394 Обновляет ref() операцией |= с v & mask
395 Возвращает tmp
```

<a id="sym-1625953"></a>

## boost::chrono::ios_flags::operator std::ios_base&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 401 · function

```
boost::chrono::ios_flags::operator std::ios_base&()
```

Границы Ctags · строки 401–404

```
403 Возвращает ios_
```

<a id="sym-1625954"></a>

## boost::chrono::ios_flags::operator std::ios_base const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 408 · function

```
boost::chrono::ios_flags::operator std::ios_base const&() const
```

Границы Ctags · строки 408–411

```
410 Возвращает ios_
```

<a id="sym-1625955"></a>

## boost::chrono::ios_flags::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 413 · function

```
long boost::chrono::ios_flags::value() const
```

Границы Ctags · строки 413–416

```
415 Возвращает ios_.iword(index())
```

<a id="sym-1625956"></a>

## boost::chrono::ios_flags::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 417 · function

```
long & boost::chrono::ios_flags::ref()
```

Границы Ctags · строки 417–420

```
419 Возвращает ios_.iword(index())
```

<a id="sym-1625957"></a>

## boost::chrono::ios_flags::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 421 · function

```
int boost::chrono::ios_flags::index()
```

AST · строки 421–424

```
423 Возвращает detail::xalloc_key_holder<Final>::value
```

<a id="sym-1625958"></a>

## boost::chrono::ios_flags::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/ios_base_state_ptr.hpp, строка 425 · prototype

```
ios_flags & boost::chrono::ios_flags::operator =(ios_flags const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1625959"></a>

## boost::chrono::manip::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/manip_base.hpp, строка 62 · function

```
void boost::chrono::manip::operator ()(std::ios_base & ios) const
```

AST · строки 62–65

```
64 Вызывает (*static_cast<const Final *> (this))(ios)
```

<a id="sym-1625960"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/manip_base.hpp, строка 76 · function

```
out_stream & boost::chrono::operator <<(out_stream & out,const manip<manip_type> & op)
```

Границы Ctags · строки 76–81

```
78 Если (out.good())
79   Вызывает op(out)
80 Возвращает out
```

<a id="sym-1625961"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/manip_base.hpp, строка 91 · function

```
in_stream & boost::chrono::operator >>(in_stream & in,const manip<manip_type> & op)
```

Границы Ctags · строки 91–96

```
93 Если (in.good())
94   Вызывает op(in)
95 Возвращает in
```

<a id="sym-1625962"></a>

## boost::chrono::to_basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/to_string.hpp, строка 20 · function

```
std::basic_string<CharT> boost::chrono::to_basic_string(T const & v)
```

AST · строки 20–24

```
21 Объявляет — std::basic_stringstream<CharT> sstr;
22 Операция — sstr << v
23 Возвращает sstr.str()
```

<a id="sym-1625963"></a>

## boost::chrono::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/to_string.hpp, строка 27 · function

```
std::string boost::chrono::to_string(T const & v)
```

AST · строки 27–29

```
28 Возвращает to_basic_string<char>(v)
```

<a id="sym-1625964"></a>

## boost::chrono::to_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/to_string.hpp, строка 32 · function

```
std::wstring boost::chrono::to_wstring(T const & v)
```

AST · строки 32–34

```
33 Возвращает to_basic_string<wchar_t>(v)
```

<a id="sym-1625965"></a>

## boost::chrono::to_u16string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/to_string.hpp, строка 38 · function

```
std::basic_string<char16_t> boost::chrono::to_u16string(T const & v)
```

AST · строки 38–40

```
39 Возвращает to_basic_string<char16_t>(v)
```

<a id="sym-1625966"></a>

## boost::chrono::to_u32string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io/utility/to_string.hpp, строка 42 · function

```
std::basic_string<char32_t> boost::chrono::to_u32string(T const & v)
```

AST · строки 42–44

```
43 Возвращает to_basic_string<char32_t>(v)
```

<a id="sym-1625967"></a>

## boost::chrono::duration_punct::short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 54 · function

```
string_type boost::chrono::duration_punct::short_name(Period) const
```

AST · строки 54–55

```
55 Возвращает ::boost::ratio_string<Period, CharT>::symbol() + short_seconds_
```

<a id="sym-1625968"></a>

## boost::chrono::duration_punct::short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 57 · function

```
string_type boost::chrono::duration_punct::short_name(ratio<1>) const
```

AST · строки 57–57

```
57 Возвращает short_seconds_
```

<a id="sym-1625969"></a>

## boost::chrono::duration_punct::short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 58 · function

```
string_type boost::chrono::duration_punct::short_name(ratio<60>) const
```

AST · строки 58–58

```
58 Возвращает short_minutes_
```

<a id="sym-1625970"></a>

## boost::chrono::duration_punct::short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 59 · function

```
string_type boost::chrono::duration_punct::short_name(ratio<3600>) const
```

AST · строки 59–59

```
59 Возвращает short_hours_
```

<a id="sym-1625971"></a>

## boost::chrono::duration_punct::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 62 · function

```
string_type boost::chrono::duration_punct::long_name(Period) const
```

AST · строки 62–63

```
63 Возвращает ::boost::ratio_string<Period, CharT>::prefix() + long_seconds_
```

<a id="sym-1625972"></a>

## boost::chrono::duration_punct::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 65 · function

```
string_type boost::chrono::duration_punct::long_name(ratio<1>) const
```

AST · строки 65–65

```
65 Возвращает long_seconds_
```

<a id="sym-1625973"></a>

## boost::chrono::duration_punct::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 66 · function

```
string_type boost::chrono::duration_punct::long_name(ratio<60>) const
```

AST · строки 66–66

```
66 Возвращает long_minutes_
```

<a id="sym-1625974"></a>

## boost::chrono::duration_punct::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 67 · function

```
string_type boost::chrono::duration_punct::long_name(ratio<3600>) const
```

AST · строки 67–67

```
67 Возвращает long_hours_
```

<a id="sym-1625975"></a>

## boost::chrono::duration_punct::init_C

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 69 · prototype

```
void boost::chrono::duration_punct::init_C()
```

[Разбор связанной реализации](symbols-1626.md#sym-1625987)

<a id="sym-1625976"></a>

## boost::chrono::duration_punct::duration_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 73 · function

```
boost::chrono::duration_punct::duration_punct(int use=use_long)
```

AST · строки 73–74

```
74 Инициализирует — : use_short_(use==use_short)
74 Вызывает init_C()
```

<a id="sym-1625977"></a>

## boost::chrono::duration_punct::duration_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 76 · prototype

```
boost::chrono::duration_punct::duration_punct(int use,const string_type & long_seconds,const string_type & long_minutes,const string_type & long_hours,const string_type & short_seconds,const string_type & short_minutes,const string_type & short_hours)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625988)

<a id="sym-1625978"></a>

## boost::chrono::duration_punct::duration_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 81 · prototype

```
boost::chrono::duration_punct::duration_punct(int use,const duration_punct & d)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625989)

<a id="sym-1625979"></a>

## boost::chrono::duration_punct::short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 84 · function

```
string_type boost::chrono::duration_punct::short_name() const
```

AST с фрагментами · строки 84–85

```
85 Возвращает short_name(typename Period::type())
```

<a id="sym-1625980"></a>

## boost::chrono::duration_punct::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 88 · function

```
string_type boost::chrono::duration_punct::long_name() const
```

AST с фрагментами · строки 88–89

```
89 Возвращает long_name(typename Period::type())
```

<a id="sym-1625981"></a>

## boost::chrono::duration_punct::plural

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 92 · function

```
string_type boost::chrono::duration_punct::plural() const
```

AST с фрагментами · строки 92–93

```
93 Возвращает long_name(typename Period::type())
```

<a id="sym-1625982"></a>

## boost::chrono::duration_punct::singular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 96 · function

```
string_type boost::chrono::duration_punct::singular() const
```

AST с фрагментами · строки 96–99

```
98 Возвращает string_type(long_name(typename Period::type()), 0, long_name(typename Period::type()).size()-1)
```

<a id="sym-1625983"></a>

## boost::chrono::duration_punct::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 102 · function

```
string_type boost::chrono::duration_punct::name() const
```

AST · строки 102–108

```
104 Если (use_short_)
104   Возвращает short_name<Period>()
105 Иначе
106   Возвращает long_name<Period>()
```

<a id="sym-1625984"></a>

## boost::chrono::duration_punct::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 110 · function

```
string_type boost::chrono::duration_punct::name(D v) const
```

AST · строки 110–120

```
112 Если (use_short_)
112   Возвращает short_name<Period>()
113 Иначе
115   Если (v==-1 || v==1)
116     Возвращает singular<Period>()
117   Иначе
118     Возвращает plural<Period>()
```

<a id="sym-1625985"></a>

## boost::chrono::duration_punct::is_short_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 122 · function

```
bool boost::chrono::duration_punct::is_short_name() const
```

AST · строки 122–122

```
122 Возвращает use_short_
```

<a id="sym-1625986"></a>

## boost::chrono::duration_punct::is_long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 123 · function

```
bool boost::chrono::duration_punct::is_long_name() const
```

Возвращает результат применения оператора ! к use_short_.

AST · строки 123–123

```
123 Возвращает !use_short_
```

<a id="sym-1625987"></a>

## boost::chrono::duration_punct::init_C

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 132 · function

```
void boost::chrono::duration_punct::init_C()
```

AST · строки 132–143

```
134 Записывает в short_seconds_ значение CharT('s')
135 Записывает в short_minutes_ значение CharT('m')
136 Записывает в short_hours_ значение CharT('h')
137 Объявляет — const CharT s[] = {'s', 'e', 'c', 'o', 'n', 'd', 's'};
138 Объявляет — const CharT m[] = {'m', 'i', 'n', 'u', 't', 'e', 's'};
139 Объявляет — const CharT h[] = {'h', 'o', 'u', 'r', 's'};
140 Вызывает long_seconds_.assign(s, s + sizeof(s)/sizeof(s[0]))
141 Вызывает long_minutes_.assign(m, m + sizeof(m)/sizeof(m[0]))
142 Вызывает long_hours_.assign(h, h + sizeof(h)/sizeof(h[0]))
```

<a id="sym-1625988"></a>

## boost::chrono::duration_punct::duration_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 146 · function

```
boost::chrono::duration_punct::duration_punct(int use,const string_type & long_seconds,const string_type & long_minutes,const string_type & long_hours,const string_type & short_seconds,const string_type & short_minutes,const string_type & short_hours)
```

AST · строки 146–157

```
150 Инициализирует — : use_short_(use==use_short), long_seconds_(long_seconds), long_minutes_(long_minutes), long_hours_(long_hours), short_seconds_(short_seconds), short_minutes_(short_minutes), short_hours_(short_hours)
157 Пустое тело функции.
```

<a id="sym-1625989"></a>

## boost::chrono::duration_punct::duration_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 160 · function

```
boost::chrono::duration_punct::duration_punct(int use,const duration_punct & d)
```

AST · строки 160–168

```
161 Инициализирует — : use_short_(use==use_short), long_seconds_(d.long_seconds_), long_minutes_(d.long_minutes_), long_hours_(d.long_hours_), short_seconds_(d.short_seconds_), short_minutes_(d.short_minutes_), short_hours_(d.short_hours_)
168 Пустое тело функции.
```

<a id="sym-1625990"></a>

## boost::chrono::duration_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 172 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::duration_short(std::basic_ostream<CharT,Traits> & os)
```

AST · строки 172–185

```
174 Операция — typedef duration_punct<CharT> Facet;
175 Объявляет — std::locale loc = os.getloc();
176 Если (std::has_facet<Facet>(loc))
178   Объявляет — const Facet& f = std::use_facet<Facet>(loc);
179   Если (f.is_long_name())
180     Вызывает os.imbue(std::locale(loc, new Facet(Facet::use_short, f)))
182 Иначе
183   Вызывает os.imbue(std::locale(loc, new Facet(Facet::use_short)))
184 Возвращает os
```

<a id="sym-1625991"></a>

## boost::chrono::duration_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 189 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::duration_long(std::basic_ostream<CharT,Traits> & os)
```

AST · строки 189–200

```
191 Операция — typedef duration_punct<CharT> Facet;
192 Объявляет — std::locale loc = os.getloc();
193 Если (std::has_facet<Facet>(loc))
195   Объявляет — const Facet& f = std::use_facet<Facet>(loc);
196   Если (f.is_short_name())
197     Вызывает os.imbue(std::locale(loc, new Facet(Facet::use_long, f)))
199 Возвращает os
```

<a id="sym-1625992"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 204 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const duration<Rep,Period> & d)
```

AST · строки 204–212

```
206 Операция — typedef duration_punct<CharT> Facet;
207 Объявляет — std::locale loc = os.getloc();
208 Если (!std::has_facet<Facet>(loc))
209   Вызывает os.imbue(std::locale(loc, new Facet))
210 Объявляет — const Facet& f = std::use_facet<Facet>(os.getloc());
211 Возвращает os << d.count() << ' ' << f.template name<Period>(d.count())
```

<a id="sym-1625993"></a>

## boost::chrono::chrono_detail::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 239 · function

```
enable_if<is_integral<intermediate_type>,bool>::type boost::chrono::chrono_detail::reduce(intermediate_type & r,unsigned long long & den,std::ios_base::iostate & err)
```

AST · строки 239–254

```
241 Операция — typedef typename common_type<intermediate_type, unsigned long long>::type common_type_t;
244 Объявляет — common_type_t t = integer::gcd<common_type_t>(common_type_t(r), common_type_t(den));
245 Обновляет r операцией /= с t
246 Обновляет den операцией /= с t
247 Если (den != 1)
250   Обновляет err операцией |= с std::ios_base::failbit
251   Возвращает false
253 Возвращает true
```

<a id="sym-1625994"></a>

## boost::chrono::chrono_detail::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 257 · function

```
disable_if<is_integral<intermediate_type>,bool>::type boost::chrono::chrono_detail::reduce(intermediate_type &,unsigned long long &,std::ios_base::iostate &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–260

```
259 Возвращает true
```

<a id="sym-1625995"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 266 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,duration<Rep,Period> & d)
```

AST · строки 266–589

```
269 Операция — typedef duration_punct<CharT> Facet;
270 Объявляет — std::locale loc = is.getloc();
272 Если (!std::has_facet<Facet>(loc))
274   Вызывает is.imbue(std::locale(loc, new Facet))
277 Записывает в loc значение is.getloc()
278 Объявляет — const Facet& f = std::use_facet<Facet>(loc);
279 Операция — typedef typename chrono_detail::duration_io_intermediate<Rep>::type intermediate_type;
280 Объявляет — intermediate_type r;
281 Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
284 Операция — is >> r
286 Если (is.good())
290   Операция — typedef std::istreambuf_iterator<CharT, Traits> in_iterator;
291   Объявляет — in_iterator i(is);
292   Объявляет — in_iterator e;
294   Если (i != e && *i == ' ')
297     Операция — ++i
298     Если (i != e)
302       Объявляет — unsigned long long num = 0;
303       Объявляет — unsigned long long den = 0;
304       Если (*i == '[')
308         Операция — ++i
309         Объявляет — CharT x;
310         Операция — is >> num >> x >> den
311         Если (!is.good() || (x != '/'))
314           Вызывает is.setstate(is.failbit)
315           Возвращает is
317         Записывает в i значение in_iterator(is)
318         Если (*i != ']')
321           Вызывает is.setstate(is.failbit)
322           Возвращает is
324         Операция — ++i
325         Объявляет — const std::basic_string<CharT> units[] = { f.template singular<ratio<1> >(), f.template plural<ratio<1> >(), f.template short_name<ratio<1> >() };
332         Объявляет — const std::basic_string<CharT>* k = chrono_detail::scan_keyword(i, e, units, units + sizeof(units)/sizeof(units[0]), //~ std::use_facet<std::ctype<CharT> >(loc), err);
337         Вызывает is.setstate(err)
338         Выбор ветви — switch ((k - units) / 3)
340           Ветка 0
342             Выходит из ближайшего цикла или switch — break;
343           Ветка default
344             Вызывает is.setstate(err)
346             Возвращает is
349       Иначе
353         Объявляет — const std::basic_string<CharT> units[] = { f.template singular<atto>(), f.template plural<atto>(), f.template short_name<atto>(), f.template singular<femto>(), f.template plural<femto>(), f.template short_name<femto>(), f.template singular<pico>(), f.template plural<pico>(), f.template short_name<pico>(), f.template singular<nano>(), f.template plural<nano>(), f.template short_name<nano>(), f.template singular<micro>(), f.template plural<micro>(), f.template short_name<micro>(), f.template singular<milli>(), f.template plural<milli>(), f.template short_name<milli>(), f.template singular<centi>(), f.template plural<centi>(), f.template short_name<centi>(), f.template singular<deci>(), f.template plural<deci>(), f.template short_name<deci>(), f.template singular<deca>(), f.template plural<deca>(), f.template short_name<deca>(), f.template singular<hecto>(), f.template plural<hecto>(), f.template short_name<hecto>(), f.template singular<kilo>(), f.template plural<kilo>(), f.template short_name<kilo>(), f.template singular<mega>(), f.template plural<mega>(), f.template short_name<mega>(), f.template singular<giga>(), f.template plural<giga>(), f.template short_name<giga>(), f.template singular<tera>(), f.template plural<tera>(), f.template short_name<tera>(), f.template singular<peta>(), f.template plural<peta>(), f.template short_name<peta>(), f.template singular<exa>(), f.template plural<exa>(), f.template short_name<exa>(), f.template singular<ratio<1> >(), f.template plural<ratio<1> >(), f.template short_name<ratio<1> >(), f.template singular<ratio<60> >(), f.template plural<ratio<60> >(), f.template short_name<ratio<60> >(), f.template singular<ratio<3600> >(), f.template plural<ratio<3600> >(), f.template short_name<ratio<3600> >() };
414         Объявляет — const std::basic_string<CharT>* k = chrono_detail::scan_keyword(i, e, units, units + sizeof(units)/sizeof(units[0]), //~ std::use_facet<std::ctype<CharT> >(loc), err);
419         Выбор ветви — switch ((k - units) / 3)
421           Ветка 0
422             Записывает в num значение 1ULL
423             Записывает в den значение 1000000000000000000ULL
424             Выходит из ближайшего цикла или switch — break;
425           Ветка 1
426             Записывает в num значение 1ULL
427             Записывает в den значение 1000000000000000ULL
428             Выходит из ближайшего цикла или switch — break;
429           Ветка 2
430             Записывает в num значение 1ULL
431             Записывает в den значение 1000000000000ULL
432             Выходит из ближайшего цикла или switch — break;
433           Ветка 3
434             Записывает в num значение 1ULL
435             Записывает в den значение 1000000000ULL
436             Выходит из ближайшего цикла или switch — break;
437           Ветка 4
438             Записывает в num значение 1ULL
439             Записывает в den значение 1000000ULL
440             Выходит из ближайшего цикла или switch — break;
441           Ветка 5
442             Записывает в num значение 1ULL
443             Записывает в den значение 1000ULL
444             Выходит из ближайшего цикла или switch — break;
445           Ветка 6
446             Записывает в num значение 1ULL
447             Записывает в den значение 100ULL
448             Выходит из ближайшего цикла или switch — break;
449           Ветка 7
450             Записывает в num значение 1ULL
451             Записывает в den значение 10ULL
452             Выходит из ближайшего цикла или switch — break;
453           Ветка 8
454             Записывает в num значение 10ULL
455             Записывает в den значение 1ULL
456             Выходит из ближайшего цикла или switch — break;
457           Ветка 9
458             Записывает в num значение 100ULL
459             Записывает в den значение 1ULL
460             Выходит из ближайшего цикла или switch — break;
461           Ветка 10
462             Записывает в num значение 1000ULL
463             Записывает в den значение 1ULL
464             Выходит из ближайшего цикла или switch — break;
465           Ветка 11
466             Записывает в num значение 1000000ULL
467             Записывает в den значение 1ULL
468             Выходит из ближайшего цикла или switch — break;
469           Ветка 12
470             Записывает в num значение 1000000000ULL
471             Записывает в den значение 1ULL
472             Выходит из ближайшего цикла или switch — break;
473           Ветка 13
474             Записывает в num значение 1000000000000ULL
475             Записывает в den значение 1ULL
476             Выходит из ближайшего цикла или switch — break;
477           Ветка 14
478             Записывает в num значение 1000000000000000ULL
479             Записывает в den значение 1ULL
480             Выходит из ближайшего цикла или switch — break;
481           Ветка 15
482             Записывает в num значение 1000000000000000000ULL
483             Записывает в den значение 1ULL
484             Выходит из ближайшего цикла или switch — break;
485           Ветка 16
486             Записывает в num значение 1
487             Записывает в den значение 1
488             Выходит из ближайшего цикла или switch — break;
489           Ветка 17
490             Записывает в num значение 60
491             Записывает в den значение 1
492             Выходит из ближайшего цикла или switch — break;
493           Ветка 18
494             Записывает в num значение 3600
495             Записывает в den значение 1
496             Выходит из ближайшего цикла или switch — break;
497           Ветка default
499             Вызывает is.setstate(err|is.failbit)
500             Возвращает is
507       Объявляет — unsigned long long gcd_n1_n2 = integer::gcd<unsigned long long>(num, Period::num);
508       Объявляет — unsigned long long gcd_d1_d2 = integer::gcd<unsigned long long>(den, Period::den);
509       Обновляет num операцией /= с gcd_n1_n2
510       Обновляет den операцией /= с gcd_d1_d2
511       Объявляет — unsigned long long n2 = Period::num / gcd_n1_n2;
512       Объявляет — unsigned long long d2 = Period::den / gcd_d1_d2;
513       Если (num > (std::numeric_limits<unsigned long long>::max)() / d2 || den > (std::numeric_limits<unsigned long long>::max)() / n2)
518         Вызывает is.setstate(err|is.failbit)
519         Возвращает is
521       Обновляет num операцией *= с d2
522       Обновляет den операцией *= с n2
524       Операция — typedef typename common_type<intermediate_type, unsigned long long>::type common_type_t;
528       Если (!chrono_detail::reduce(r, den, err))
531         Вызывает is.setstate(err|is.failbit)
532         Возвращает is
537       Если (chrono::detail::gt(r,((duration_values<common_type_t>::max)() / num)))
541         Вызывает is.setstate(err|is.failbit)
542         Возвращает is
545       Объявляет — common_type_t t = r * num;
546       Обновляет t операцией /= с den
549       Если (t > duration_values<common_type_t>::zero())
552         Если ( (duration_values<Rep>::max)() < Rep(t))
556           Вызывает is.setstate(err|is.failbit)
557           Возвращает is
562       Записывает в d значение duration<Rep, Period>(Rep(t))
563       Вызывает is.setstate(err)
565       Возвращает is
567     Иначе
569       Вызывает is.setstate(is.failbit | is.eofbit)
570       Возвращает is
573   Иначе
576     Если (i == e)
577       Вызывает is.setstate(is.failbit|is.eofbit)
578     Иначе
579       Вызывает is.setstate(is.failbit)
581     Возвращает is
584 Иначе
587   Возвращает is
```

<a id="sym-1625996"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 594 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,const time_point<Clock,Duration> & tp)
```

AST · строки 594–598

```
597 Возвращает os << tp.time_since_epoch() << clock_string<Clock, CharT>::since()
```

<a id="sym-1625997"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/io_v1/chrono_io.hpp, строка 602 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,time_point<Clock,Duration> & tp)
```

AST · строки 602–630

```
605 Объявляет — Duration d;
606 Операция — is >> d
607 Если (is.good())
609   Объявляет — const std::basic_string<CharT> units=clock_string<Clock, CharT>::since();
610   Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
611   Операция — typedef std::istreambuf_iterator<CharT, Traits> in_iterator;
612   Объявляет — in_iterator i(is);
613   Объявляет — in_iterator e;
614   Объявляет — std::ptrdiff_t k = chrono_detail::scan_keyword(i, e, &units, &units + 1, //~ std::use_facet<std::ctype<CharT> >(is.getloc()), err) - &units;
618   Вызывает is.setstate(err)
619   Если (k == 1)
621     Вызывает is.setstate(err | is.failbit)
623     Возвращает is
625   Записывает в tp значение time_point<Clock, Duration>(d)
627 Иначе
628   Вызывает is.setstate(is.failbit)
629 Возвращает is
```

<a id="sym-1625998"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 41 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_real_cpu_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1625999"></a>

## boost::chrono::process_real_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 43 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_real_cpu_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626000"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 56 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_user_cpu_clock::now()
```

Реализация для этой записи пока не установлена.

