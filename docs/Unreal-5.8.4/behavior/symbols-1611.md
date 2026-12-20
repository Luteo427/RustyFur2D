# Записи 1610001–1611000

[По модулям](README.md) · [Предыдущий том](symbols-1610.md) · [Следующий том](symbols-1612.md)

<a id="sym-1610001"></a>

## boost::algorithm::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/reduce.hpp, строка 66 · function

```
T boost::algorithm::reduce(const Range & r,T init,BinaryOperation bOp)
```

AST · строки 66–69

```
68 Возвращает boost::algorithm::reduce(boost::begin(r), boost::end(r), init, bOp)
```

<a id="sym-1610002"></a>

## boost::algorithm::transform_exclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_exclusive_scan.hpp, строка 42 · function

```
OutputIterator boost::algorithm::transform_exclusive_scan(InputIterator first,InputIterator last,OutputIterator result,T init,BinaryOperation bOp,UnaryOperation uOp)
```

AST · строки 42–58

```
46 Если (first != last)
48   Объявляет — T saved = init;
49   Тело цикла — do
51     Записывает в init значение bOp(init, uOp(*first))
52     Записывает в *result значение saved
53     Записывает в saved значение init
54     Операция — ++result
49   Условие продолжения — (++first != last)
57 Возвращает result
```

<a id="sym-1610003"></a>

## boost::algorithm::transform_inclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_inclusive_scan.hpp, строка 42 · function

```
OutputIterator boost::algorithm::transform_inclusive_scan(InputIterator first,InputIterator last,OutputIterator result,BinaryOperation bOp,UnaryOperation uOp,T init)
```

AST · строки 42–53

```
47 Цикл — for (; first != last; ++first, (void) ++result)
48   Записывает в init значение bOp(init, uOp(*first))
49   Записывает в *result значение init
52 Возвращает result
```

<a id="sym-1610004"></a>

## boost::algorithm::transform_inclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_inclusive_scan.hpp, строка 71 · function

```
OutputIterator boost::algorithm::transform_inclusive_scan(InputIterator first,InputIterator last,OutputIterator result,BinaryOperation bOp,UnaryOperation uOp)
```

AST · строки 71–84

```
75 Если (first != last)
76   Объявляет — typename std::iterator_traits<InputIterator>::value_type init = uOp(*first);
77   Записывает в *result++ значение init
78   Если (++first != last)
79     Возвращает boost::algorithm::transform_inclusive_scan (first, last, result, bOp, uOp, init)
83 Возвращает result
```

<a id="sym-1610005"></a>

## boost::algorithm::transform_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_reduce.hpp, строка 27 · function

```
T boost::algorithm::transform_reduce(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,T init,BinaryOperation1 bOp1,BinaryOperation2 bOp2)
```

AST · строки 27–34

```
31 Цикл — for (; first1 != last1; ++first1, (void) ++first2)
32   Записывает в init значение bOp1(init, bOp2(*first1, *first2))
33 Возвращает init
```

<a id="sym-1610006"></a>

## boost::algorithm::transform_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_reduce.hpp, строка 38 · function

```
T boost::algorithm::transform_reduce(InputIterator first,InputIterator last,T init,BinaryOperation bOp,UnaryOperation uOp)
```

AST · строки 38–44

```
41 Цикл — for (; first != last; ++first)
42   Записывает в init значение bOp(init, uOp(*first))
43 Возвращает init
```

<a id="sym-1610007"></a>

## boost::algorithm::transform_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/cxx17/transform_reduce.hpp, строка 47 · function

```
T boost::algorithm::transform_reduce(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,T init)
```

AST · строки 47–52

```
50 Возвращает boost::algorithm::transform_reduce(first1, last1, first2, init, std::plus<T>(), std::multiplies<T>())
```

<a id="sym-1610008"></a>

## boost::algorithm::find_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 20 · function

```
BOOST_CXX14_CONSTEXPR BidiIter boost::algorithm::find_backward(BidiIter first,BidiIter last,const T & x)
```

AST · строки 20–28

```
22 Объявляет — BidiIter it = last;
23 Цикл с условием — while (it != first)
24   Если (*--it == x)
25     Возвращает it
27 Возвращает last
```

<a id="sym-1610009"></a>

## boost::algorithm::find_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 32 · function

```
BOOST_CXX14_CONSTEXPR typename boost::range_iterator<Range>::type boost::algorithm::find_backward(Range & range,const T & x)
```

AST · строки 32–35

```
34 Возвращает ::boost::algorithm::find_backward(boost::begin(range), boost::end(range), x)
```

<a id="sym-1610010"></a>

## boost::algorithm::find_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 39 · function

```
BOOST_CXX14_CONSTEXPR BidiIter boost::algorithm::find_not_backward(BidiIter first,BidiIter last,const T & x)
```

AST · строки 39–47

```
41 Объявляет — BidiIter it = last;
42 Цикл с условием — while (it != first)
43   Если (*--it != x)
44     Возвращает it
46 Возвращает last
```

<a id="sym-1610011"></a>

## boost::algorithm::find_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 51 · function

```
BOOST_CXX14_CONSTEXPR typename boost::range_iterator<Range>::type boost::algorithm::find_not_backward(Range & range,const T & x)
```

AST · строки 51–54

```
53 Возвращает ::boost::algorithm::find_not_backward(boost::begin(range), boost::end(range), x)
```

<a id="sym-1610012"></a>

## boost::algorithm::find_if_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 58 · function

```
BOOST_CXX14_CONSTEXPR BidiIter boost::algorithm::find_if_backward(BidiIter first,BidiIter last,Pred p)
```

AST · строки 58–66

```
60 Объявляет — BidiIter it = last;
61 Цикл с условием — while (it != first)
62   Если (p(*--it))
63     Возвращает it
65 Возвращает last
```

<a id="sym-1610013"></a>

## boost::algorithm::find_if_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 70 · function

```
BOOST_CXX14_CONSTEXPR typename boost::range_iterator<Range>::type boost::algorithm::find_if_backward(Range & range,Pred p)
```

AST · строки 70–73

```
72 Возвращает ::boost::algorithm::find_if_backward(boost::begin(range), boost::end(range), p)
```

<a id="sym-1610014"></a>

## boost::algorithm::find_if_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BidiIter boost::algorithm::find_if_not_backward(BidiIter first,BidiIter last,Pred p)
```

AST · строки 77–85

```
79 Объявляет — BidiIter it = last;
80 Цикл с условием — while (it != first)
81   Если (!p(*--it))
82     Возвращает it
84 Возвращает last
```

<a id="sym-1610015"></a>

## boost::algorithm::find_if_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_backward.hpp, строка 89 · function

```
BOOST_CXX14_CONSTEXPR typename boost::range_iterator<Range>::type boost::algorithm::find_if_not_backward(Range & range,Pred p)
```

AST · строки 89–92

```
91 Возвращает ::boost::algorithm::find_if_not_backward(boost::begin(range), boost::end(range), p)
```

<a id="sym-1610016"></a>

## boost::algorithm::find_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_not.hpp, строка 20 · function

```
BOOST_CXX14_CONSTEXPR InputIter boost::algorithm::find_not(InputIter first,Sentinel last,const T & x)
```

AST · строки 20–27

```
22 Цикл — for (; first != last; ++first)
23   Если (*first != x)
24     Выходит из ближайшего цикла или switch — break;
26 Возвращает first
```

<a id="sym-1610017"></a>

## boost::algorithm::find_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/find_not.hpp, строка 31 · function

```
BOOST_CXX14_CONSTEXPR typename boost::range_iterator<Range>::type boost::algorithm::find_not(Range & r,const T & x)
```

AST · строки 31–34

```
33 Возвращает ::boost::algorithm::find_not(boost::begin(r), boost::end(r), x)
```

<a id="sym-1610018"></a>

## boost::algorithm::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/gather.hpp, строка 87 · function

```
std::pair<BidirectionalIterator,BidirectionalIterator> boost::algorithm::gather(BidirectionalIterator first,BidirectionalIterator last,BidirectionalIterator pivot,Pred pred)
```

AST · строки 87–96

```
92 Объявляет — using namespace boost::placeholders;
93 Возвращает std::make_pair ( std::stable_partition ( first, pivot, !boost::bind<bool> ( pred, _1 )), std::stable_partition ( pivot, last, boost::bind<bool> ( pred, _1 )))
```

<a id="sym-1610019"></a>

## boost::algorithm::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/gather.hpp, строка 111 · function

```
std::pair<typename boost::range_iterator<BidirectionalRange>::type,typename boost::range_iterator<BidirectionalRange>::type> boost::algorithm::gather(BidirectionalRange & range,typename boost::range_iterator<BidirectionalRange>::type pivot,Pred pred)
```

AST · строки 111–117

```
116 Возвращает boost::algorithm::gather ( boost::begin ( range ), boost::end ( range ), pivot, pred )
```

<a id="sym-1610020"></a>

## boost::algorithm::detail::encode_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 60 · function

```
OutputIterator boost::algorithm::detail::encode_one(T val,OutputIterator out,const char * hexDigits)
```

AST · строки 60–67

```
61 Объявляет — const std::size_t num_hex_digits = 2 * sizeof ( T );
62 Объявляет — char res [ num_hex_digits ];
63 Объявляет — char *p = res + num_hex_digits;
64 Цикл — for ( std::size_t i = 0; i < num_hex_digits; ++i, val >>= 4 )
65   Записывает в *--p значение hexDigits [ val & 0x0F ]
66 Возвращает std::copy ( res, res + num_hex_digits, out )
```

<a id="sym-1610021"></a>

## boost::algorithm::detail::hex_char_to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 70 · function

```
unsigned char boost::algorithm::detail::hex_char_to_int(T val)
```

AST · строки 70–78

```
71 Объявляет — char c = static_cast<char> ( val );
72 Объявляет — unsigned retval = 0;
73 Если ( c >= '0' && c <= '9' )
73   Записывает в retval значение c - '0'
74 Иначе
74   Если ( c >= 'A' && c <= 'F' )
74     Записывает в retval значение c - 'A' + 10
75   Иначе
75     Если ( c >= 'a' && c <= 'f' )
75       Записывает в retval значение c - 'a' + 10
76     Иначе
76       Вызывает BOOST_THROW_EXCEPTION (non_hex_input() << bad_char (c))
77 Возвращает static_cast<char>(retval)
```

<a id="sym-1610022"></a>

## boost::algorithm::detail::iter_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 113 · function

```
bool boost::algorithm::detail::iter_end(Iterator current,Iterator last)
```

Результат определяет оператор == для левого операнда current и правого операнда last.

AST · строки 113–113

```
113 Возвращает current == last
```

<a id="sym-1610023"></a>

## boost::algorithm::detail::ptr_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 116 · function

```
bool boost::algorithm::detail::ptr_end(const T * ptr,const T *)
```

AST · строки 116–116

```
116 Возвращает *ptr == '\0'
```

<a id="sym-1610024"></a>

## boost::algorithm::detail::decode_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 124 · function

```
boost::enable_if<boost::is_integral<typename hex_iterator_traits<OutputIterator>::value_type>,OutputIterator>::type boost::algorithm::detail::decode_one(InputIterator & first,InputIterator last,OutputIterator out,EndPred pred)
```

AST · строки 124–137

```
125 Операция — typedef typename hex_iterator_traits<OutputIterator>::value_type T;
126 Объявляет — T res (0);
129 Цикл — for ( std::size_t i = 0; i < 2 * sizeof ( T ); ++i, ++first )
130   Если ( pred ( first, last ))
131     Вызывает BOOST_THROW_EXCEPTION (not_enough_input ())
132   Записывает в res значение ( 16 * res ) + hex_char_to_int (*first)
135 Записывает в *out значение res
136 Возвращает ++out
```

<a id="sym-1610025"></a>

## boost::algorithm::hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 152 · function

```
boost::enable_if<boost::is_integral<typename detail::hex_iterator_traits<InputIterator>::value_type>,OutputIterator>::type boost::algorithm::hex(InputIterator first,InputIterator last,OutputIterator out)
```

AST · строки 152–156

```
153 Цикл — for ( ; first != last; ++first )
154   Записывает в out значение detail::encode_one ( *first, out, "0123456789ABCDEF" )
155 Возвращает out
```

<a id="sym-1610026"></a>

## boost::algorithm::hex_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 169 · function

```
boost::enable_if<boost::is_integral<typename detail::hex_iterator_traits<InputIterator>::value_type>,OutputIterator>::type boost::algorithm::hex_lower(InputIterator first,InputIterator last,OutputIterator out)
```

AST · строки 169–173

```
170 Цикл — for ( ; first != last; ++first )
171   Записывает в out значение detail::encode_one ( *first, out, "0123456789abcdef" )
172 Возвращает out
```

<a id="sym-1610027"></a>

## boost::algorithm::hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 185 · function

```
boost::enable_if<boost::is_integral<T>,OutputIterator>::type boost::algorithm::hex(const T * ptr,OutputIterator out)
```

AST · строки 185–189

```
186 Цикл с условием — while ( *ptr )
187   Записывает в out значение detail::encode_one ( *ptr++, out, "0123456789ABCDEF" )
188 Возвращает out
```

<a id="sym-1610028"></a>

## boost::algorithm::hex_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 201 · function

```
boost::enable_if<boost::is_integral<T>,OutputIterator>::type boost::algorithm::hex_lower(const T * ptr,OutputIterator out)
```

AST · строки 201–205

```
202 Цикл с условием — while ( *ptr )
203   Записывает в out значение detail::encode_one ( *ptr++, out, "0123456789abcdef" )
204 Возвращает out
```

<a id="sym-1610029"></a>

## boost::algorithm::hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 217 · function

```
boost::enable_if<boost::is_integral<typename detail::hex_iterator_traits<typename Range::iterator>::value_type>,OutputIterator>::type boost::algorithm::hex(const Range & r,OutputIterator out)
```

AST · строки 217–219

```
218 Возвращает hex (boost::begin(r), boost::end(r), out)
```

<a id="sym-1610030"></a>

## boost::algorithm::hex_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 231 · function

```
boost::enable_if<boost::is_integral<typename detail::hex_iterator_traits<typename Range::iterator>::value_type>,OutputIterator>::type boost::algorithm::hex_lower(const Range & r,OutputIterator out)
```

AST · строки 231–233

```
232 Возвращает hex_lower (boost::begin(r), boost::end(r), out)
```

<a id="sym-1610031"></a>

## boost::algorithm::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 245 · function

```
OutputIterator boost::algorithm::unhex(InputIterator first,InputIterator last,OutputIterator out)
```

AST · строки 245–249

```
246 Цикл с условием — while ( first != last )
247   Записывает в out значение detail::decode_one ( first, last, out, detail::iter_end<InputIterator> )
248 Возвращает out
```

<a id="sym-1610032"></a>

## boost::algorithm::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 260 · function

```
OutputIterator boost::algorithm::unhex(const T * ptr,OutputIterator out)
```

AST · строки 260–267

```
264 Цикл с условием — while ( *ptr )
265   Записывает в out значение detail::decode_one ( ptr, (const T *) NULL, out, detail::ptr_end<T> )
266 Возвращает out
```

<a id="sym-1610033"></a>

## boost::algorithm::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 278 · function

```
OutputIterator boost::algorithm::unhex(const Range & r,OutputIterator out)
```

AST · строки 278–280

```
279 Возвращает unhex (boost::begin(r), boost::end(r), out)
```

<a id="sym-1610034"></a>

## boost::algorithm::hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 289 · function

```
String boost::algorithm::hex(const String & input)
```

AST · строки 289–294

```
290 Объявляет — String output;
291 Вызывает output.reserve (input.size () * (2 * sizeof (typename String::value_type)))
292 Операция — (void) hex (input, std::back_inserter (output))
293 Возвращает output
```

<a id="sym-1610035"></a>

## boost::algorithm::hex_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 303 · function

```
String boost::algorithm::hex_lower(const String & input)
```

AST · строки 303–308

```
304 Объявляет — String output;
305 Вызывает output.reserve (input.size () * (2 * sizeof (typename String::value_type)))
306 Операция — (void) hex_lower (input, std::back_inserter (output))
307 Возвращает output
```

<a id="sym-1610036"></a>

## boost::algorithm::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/hex.hpp, строка 317 · function

```
String boost::algorithm::unhex(const String & input)
```

AST · строки 317–322

```
318 Объявляет — String output;
319 Вызывает output.reserve (input.size () / (2 * sizeof (typename String::value_type)))
320 Операция — (void) unhex (input, std::back_inserter (output))
321 Возвращает output
```

<a id="sym-1610037"></a>

## boost::algorithm::is_clamped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_clamped.hpp, строка 40 · function

```
BOOST_CXX14_CONSTEXPR bool boost::algorithm::is_clamped(T const & val,typename boost::type_identity<T>::type const & lo,typename boost::type_identity<T>::type const & hi,Pred p)
```

AST · строки 40–46

```
45 Возвращает p(val, lo) ? false : p(hi, val) ? false : true
```

<a id="sym-1610038"></a>

## boost::algorithm::is_clamped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_clamped.hpp, строка 63 · function

```
BOOST_CXX14_CONSTEXPR bool boost::algorithm::is_clamped(const T & val,typename boost::type_identity<T>::type const & lo,typename boost::type_identity<T>::type const & hi)
```

AST · строки 63–68

```
67 Возвращает boost::algorithm::is_clamped ( val, lo, hi, std::less<T>())
```

<a id="sym-1610039"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 39 · function

```
bool boost::algorithm::is_palindrome(BidirectionalIterator begin,BidirectionalIterator end,Predicate p)
```

AST · строки 39–61

```
41 Если (begin == end)
43   Возвращает true
46 Операция — --end
47 Цикл с условием — while(begin != end)
49   Если (!p(*begin, *end))
51     Возвращает false
53   Операция — ++begin
54   Если (begin == end)
56     Выходит из ближайшего цикла или switch — break;
58   Операция — --end
60 Возвращает true
```

<a id="sym-1610040"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 73 · function

```
bool boost::algorithm::is_palindrome(BidirectionalIterator begin,BidirectionalIterator end)
```

AST · строки 73–77

```
75 Возвращает is_palindrome(begin, end, std::equal_to<typename std::iterator_traits<BidirectionalIterator>::value_type> ())
```

<a id="sym-1610041"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 88 · function

```
bool boost::algorithm::is_palindrome(const R & range)
```

AST · строки 88–91

```
90 Возвращает is_palindrome(boost::begin(range), boost::end(range))
```

<a id="sym-1610042"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 103 · function

```
bool boost::algorithm::is_palindrome(const R & range,Predicate p)
```

AST · строки 103–106

```
105 Возвращает is_palindrome(boost::begin(range), boost::end(range), p)
```

<a id="sym-1610043"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 116 · function

```
bool boost::algorithm::is_palindrome(const char * str)
```

AST · строки 116–121

```
118 Если (!str)
119   Возвращает true
120 Возвращает is_palindrome(str, str + strlen(str))
```

<a id="sym-1610044"></a>

## boost::algorithm::is_palindrome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_palindrome.hpp, строка 133 · function

```
bool boost::algorithm::is_palindrome(const char * str,Predicate p)
```

AST · строки 133–138

```
135 Если (!str)
136   Возвращает true
137 Возвращает is_palindrome(str, str + strlen(str), p)
```

<a id="sym-1610045"></a>

## boost::algorithm::is_partitioned_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_partitioned_until.hpp, строка 33 · function

```
InputIterator boost::algorithm::is_partitioned_until(InputIterator first,InputIterator last,UnaryPredicate p)
```

AST · строки 33–44

```
36 Цикл — for ( ; first != last; ++first )
37   Если ( !p (*first))
38     Выходит из ближайшего цикла или switch — break;
40 Цикл — for ( ; first != last; ++first )
41   Если ( p (*first))
42     Возвращает first
43 Возвращает last
```

<a id="sym-1610046"></a>

## boost::algorithm::is_partitioned_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/is_partitioned_until.hpp, строка 57 · function

```
boost::range_iterator<const Range>::type boost::algorithm::is_partitioned_until(const Range & r,UnaryPredicate p)
```

AST · строки 57–60

```
59 Возвращает boost::algorithm::is_partitioned_until (boost::begin(r), boost::end(r), p)
```

<a id="sym-1610047"></a>

## boost::minmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax.hpp, строка 36 · function

```
tuple<T const &,T const &> boost::minmax(T const & a,T const & b)
```

AST · строки 36–38

```
37 Возвращает (b<a) ? make_tuple(cref(b),cref(a)) : make_tuple(cref(a),cref(b))
```

<a id="sym-1610048"></a>

## boost::minmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax.hpp, строка 42 · function

```
tuple<T const &,T const &> boost::minmax(T const & a,T const & b,BinaryPredicate comp)
```

AST · строки 42–44

```
43 Возвращает comp(b,a) ? make_tuple(cref(b),cref(a)) : make_tuple(cref(a),cref(b))
```

<a id="sym-1610049"></a>

## boost::detail::less_over_iter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 41 · function

```
bool boost::detail::less_over_iter::operator ()(Iterator const & it1,Iterator const & it2) const
```

AST · строки 41–42

```
42 Возвращает *it1 < *it2
```

<a id="sym-1610050"></a>

## boost::detail::binary_pred_over_iter::binary_pred_over_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 47 · function

```
boost::detail::binary_pred_over_iter::binary_pred_over_iter(BinaryPredicate const & p)
```

AST · строки 47–47

```
47 Инициализирует — : m_p( p )
47 Пустое тело функции.
```

<a id="sym-1610051"></a>

## boost::detail::binary_pred_over_iter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 48 · function

```
bool boost::detail::binary_pred_over_iter::operator ()(Iterator const & it1,Iterator const & it2) const
```

Возвращает результат m_p с аргументами *it1, *it2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–49

```
49 Возвращает m_p(*it1, *it2)
```

<a id="sym-1610052"></a>

## boost::detail::basic_minmax_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 58 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::basic_minmax_element(ForwardIter first,ForwardIter last,Compare comp)
```

AST · строки 58–119

```
60 Если (first == last)
61   Возвращает std::make_pair(last,last)
63 Объявляет — ForwardIter min_result = first;
64 Объявляет — ForwardIter max_result = first;
67 Объявляет — ForwardIter second = first;
67 Операция — ++second
68 Если (second == last)
69   Возвращает std::make_pair(min_result, max_result)
72 Объявляет — ForwardIter potential_min_result = last;
73 Если (comp(first, second))
74   Записывает в max_result значение second
75 Иначе
76   Записывает в min_result значение second
77   Записывает в potential_min_result значение first
81 Записывает в first значение ++second
81 Если (first != last)
81   Операция — ++second
82 Цикл с условием — while (second != last)
83   Если (comp(first, second))
84     Если (comp(first, min_result))
85       Записывает в min_result значение first
86       Записывает в potential_min_result значение last
88     Если (comp(max_result, second))
89       Записывает в max_result значение second
90   Иначе
91     Если (comp(second, min_result))
92       Записывает в min_result значение second
93       Записывает в potential_min_result значение first
95     Если (comp(max_result, first))
96       Записывает в max_result значение first
98   Записывает в first значение ++second
99   Если (first != last)
99     Операция — ++second
103 Если (first != last)
104   Если (comp(first, min_result))
105     Записывает в min_result значение first
106     Записывает в potential_min_result значение last
108   Иначе
108     Если (comp(max_result, first))
109       Записывает в max_result значение first
114 Если (potential_min_result != last && !comp(min_result, potential_min_result))
116   Записывает в min_result значение potential_min_result
118 Возвращает std::make_pair(min_result,max_result)
```

<a id="sym-1610053"></a>

## boost::minmax_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 125 · function

```
std::pair<ForwardIter,ForwardIter> boost::minmax_element(ForwardIter first,ForwardIter last)
```

AST · строки 125–129

```
127 Возвращает detail::basic_minmax_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610054"></a>

## boost::minmax_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 133 · function

```
std::pair<ForwardIter,ForwardIter> boost::minmax_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 133–137

```
135 Возвращает detail::basic_minmax_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610055"></a>

## boost::detail::basic_first_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 214 · function

```
ForwardIter boost::detail::basic_first_min_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 214–223

```
217 Если (first == last)
217   Возвращает last
218 Объявляет — ForwardIter min_result = first;
219 Цикл с условием — while (++first != last)
220   Если (comp(first, min_result))
221     Записывает в min_result значение first
222 Возвращает min_result
```

<a id="sym-1610056"></a>

## boost::detail::basic_last_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 227 · function

```
ForwardIter boost::detail::basic_last_min_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 227–236

```
230 Если (first == last)
230   Возвращает last
231 Объявляет — ForwardIter min_result = first;
232 Цикл с условием — while (++first != last)
233   Если (!comp(min_result, first))
234     Записывает в min_result значение first
235 Возвращает min_result
```

<a id="sym-1610057"></a>

## boost::detail::basic_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 240 · function

```
ForwardIter boost::detail::basic_first_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 240–249

```
243 Если (first == last)
243   Возвращает last
244 Объявляет — ForwardIter max_result = first;
245 Цикл с условием — while (++first != last)
246   Если (comp(max_result, first))
247     Записывает в max_result значение first
248 Возвращает max_result
```

<a id="sym-1610058"></a>

## boost::detail::basic_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 253 · function

```
ForwardIter boost::detail::basic_last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 253–262

```
256 Если (first == last)
256   Возвращает last
257 Объявляет — ForwardIter max_result = first;
258 Цикл с условием — while (++first != last)
259   Если (!comp(first, max_result))
260     Записывает в max_result значение first
261 Возвращает max_result
```

<a id="sym-1610059"></a>

## boost::first_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 268 · function

```
ForwardIter boost::first_min_element(ForwardIter first,ForwardIter last)
```

AST · строки 268–272

```
270 Возвращает detail::basic_first_min_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610060"></a>

## boost::first_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 276 · function

```
ForwardIter boost::first_min_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 276–280

```
278 Возвращает detail::basic_first_min_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610061"></a>

## boost::last_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 284 · function

```
ForwardIter boost::last_min_element(ForwardIter first,ForwardIter last)
```

AST · строки 284–288

```
286 Возвращает detail::basic_last_min_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610062"></a>

## boost::last_min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 292 · function

```
ForwardIter boost::last_min_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 292–296

```
294 Возвращает detail::basic_last_min_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610063"></a>

## boost::first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 300 · function

```
ForwardIter boost::first_max_element(ForwardIter first,ForwardIter last)
```

AST · строки 300–304

```
302 Возвращает detail::basic_first_max_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610064"></a>

## boost::first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 308 · function

```
ForwardIter boost::first_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 308–312

```
310 Возвращает detail::basic_first_max_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610065"></a>

## boost::last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 316 · function

```
ForwardIter boost::last_max_element(ForwardIter first,ForwardIter last)
```

AST · строки 316–320

```
318 Возвращает detail::basic_last_max_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610066"></a>

## boost::last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 324 · function

```
ForwardIter boost::last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 324–328

```
326 Возвращает detail::basic_last_max_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610067"></a>

## boost::detail::basic_first_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 337 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::basic_first_min_last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 337–379

```
340 Если (first == last)
341   Возвращает std::make_pair(last,last)
343 Объявляет — ForwardIter min_result = first;
344 Объявляет — ForwardIter max_result = first;
346 Объявляет — ForwardIter second = ++first;
347 Если (second == last)
348   Возвращает std::make_pair(min_result, max_result)
350 Если (comp(second, min_result))
351   Записывает в min_result значение second
352 Иначе
353   Записывает в max_result значение second
355 Записывает в first значение ++second
355 Если (first != last)
355   Операция — ++second
356 Цикл с условием — while (second != last)
357   Если (!comp(second, first))
358     Если (comp(first, min_result))
359       Записывает в min_result значение first
360     Если (!comp(second, max_result))
361       Записывает в max_result значение second
362   Иначе
363     Если (comp(second, min_result))
364       Записывает в min_result значение second
365     Если (!comp(first, max_result))
366       Записывает в max_result значение first
368   Записывает в first значение ++second
368   Если (first != last)
368     Операция — ++second
371 Если (first != last)
372   Если (comp(first, min_result))
373     Записывает в min_result значение first
374   Иначе
374     Если (!comp(first, max_result))
375       Записывает в max_result значение first
378 Возвращает std::make_pair(min_result, max_result)
```

<a id="sym-1610068"></a>

## boost::detail::basic_last_min_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 383 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::basic_last_min_first_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 383–424

```
386 Если (first == last)
386   Возвращает std::make_pair(last,last)
388 Объявляет — ForwardIter min_result = first;
389 Объявляет — ForwardIter max_result = first;
391 Объявляет — ForwardIter second = ++first;
392 Если (second == last)
393   Возвращает std::make_pair(min_result, max_result)
395 Если (comp(max_result, second))
396   Записывает в max_result значение second
397 Иначе
398   Записывает в min_result значение second
400 Записывает в first значение ++second
400 Если (first != last)
400   Операция — ++second
401 Цикл с условием — while (second != last)
402   Если (comp(first, second))
403     Если (!comp(min_result, first))
404       Записывает в min_result значение first
405     Если (comp(max_result, second))
406       Записывает в max_result значение second
407   Иначе
408     Если (!comp(min_result, second))
409       Записывает в min_result значение second
410     Если (comp(max_result, first))
411       Записывает в max_result значение first
413   Записывает в first значение ++second
413   Если (first != last)
413     Операция — ++second
416 Если (first != last)
417   Если (!comp(min_result, first))
418     Записывает в min_result значение first
419   Иначе
419     Если (comp(max_result, first))
420       Записывает в max_result значение first
423 Возвращает std::make_pair(min_result, max_result)
```

<a id="sym-1610069"></a>

## boost::detail::basic_last_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 428 · function

```
std::pair<ForwardIter,ForwardIter> boost::detail::basic_last_min_last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 428–483

```
431 Если (first == last)
431   Возвращает std::make_pair(last,last)
433 Объявляет — ForwardIter min_result = first;
434 Объявляет — ForwardIter max_result = first;
436 Объявляет — ForwardIter second = first;
436 Операция — ++second
437 Если (second == last)
438   Возвращает std::make_pair(min_result,max_result)
440 Объявляет — ForwardIter potential_max_result = last;
441 Если (comp(first, second))
442   Записывает в max_result значение second
443 Иначе
444   Записывает в min_result значение second
445   Записывает в potential_max_result значение second
448 Записывает в first значение ++second
448 Если (first != last)
448   Операция — ++second
449 Цикл с условием — while (second != last)
450   Если (comp(first, second))
451     Если (!comp(min_result, first))
452       Записывает в min_result значение first
453     Если (!comp(second, max_result))
454       Записывает в max_result значение second
455       Записывает в potential_max_result значение last
457   Иначе
458     Если (!comp(min_result, second))
459       Записывает в min_result значение second
460     Если (!comp(first, max_result))
461       Записывает в max_result значение first
462       Записывает в potential_max_result значение second
465   Записывает в first значение ++second
466   Если (first != last)
466     Операция — ++second
469 Если (first != last)
470   Если (!comp(min_result, first))
471     Записывает в min_result значение first
472   Если (!comp(first, max_result))
473     Записывает в max_result значение first
474     Записывает в potential_max_result значение last
478 Если (potential_max_result != last && !comp(potential_max_result, max_result))
480   Записывает в max_result значение potential_max_result
482 Возвращает std::make_pair(min_result,max_result)
```

<a id="sym-1610070"></a>

## boost::first_min_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 489 · function

```
std::pair<ForwardIter,ForwardIter> boost::first_min_first_max_element(ForwardIter first,ForwardIter last)
```

Возвращает результат minmax_element с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает minmax_element(first, last)
```

<a id="sym-1610071"></a>

## boost::first_min_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 496 · function

```
std::pair<ForwardIter,ForwardIter> boost::first_min_first_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

Возвращает результат minmax_element с аргументами first, last, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–500

```
499 Возвращает minmax_element(first, last, comp)
```

<a id="sym-1610072"></a>

## boost::first_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 504 · function

```
std::pair<ForwardIter,ForwardIter> boost::first_min_last_max_element(ForwardIter first,ForwardIter last)
```

AST · строки 504–508

```
506 Возвращает detail::basic_first_min_last_max_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610073"></a>

## boost::first_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 512 · function

```
std::pair<ForwardIter,ForwardIter> boost::first_min_last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 512–517

```
515 Возвращает detail::basic_first_min_last_max_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610074"></a>

## boost::last_min_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 521 · function

```
std::pair<ForwardIter,ForwardIter> boost::last_min_first_max_element(ForwardIter first,ForwardIter last)
```

AST · строки 521–525

```
523 Возвращает detail::basic_last_min_first_max_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610075"></a>

## boost::last_min_first_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 529 · function

```
std::pair<ForwardIter,ForwardIter> boost::last_min_first_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 529–534

```
532 Возвращает detail::basic_last_min_first_max_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610076"></a>

## boost::last_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 538 · function

```
std::pair<ForwardIter,ForwardIter> boost::last_min_last_max_element(ForwardIter first,ForwardIter last)
```

AST · строки 538–542

```
540 Возвращает detail::basic_last_min_last_max_element(first, last, detail::less_over_iter<ForwardIter>() )
```

<a id="sym-1610077"></a>

## boost::last_min_last_max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/minmax_element.hpp, строка 546 · function

```
std::pair<ForwardIter,ForwardIter> boost::last_min_last_max_element(ForwardIter first,ForwardIter last,BinaryPredicate comp)
```

AST · строки 546–551

```
549 Возвращает detail::basic_last_min_last_max_element(first, last, detail::binary_pred_over_iter<ForwardIter,BinaryPredicate>(comp) )
```

<a id="sym-1610078"></a>

## boost::algorithm::boyer_moore::boyer_moore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 60 · function

```
boost::algorithm::boyer_moore::boyer_moore(patIter first,patIter last)
```

AST · строки 60–68

```
61 Инициализирует — : pat_first ( first ), pat_last ( last ), k_pattern_length ( std::distance ( pat_first, pat_last )), skip_ ( k_pattern_length, -1 ), suffix_ ( k_pattern_length + 1 )
66 Вызывает this->build_skip_table ( first, last )
67 Вызывает this->build_suffix_table ( first, last )
```

<a id="sym-1610079"></a>

## boost::algorithm::boyer_moore::~boyer_moore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 70 · function

```
boost::algorithm::boyer_moore::~boyer_moore()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1610080"></a>

## boost::algorithm::boyer_moore::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 80 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore::operator () (corpusIter corpus_first,corpusIter corpus_last) const
```

AST · строки 80–95

```
81 Вызывает BOOST_STATIC_ASSERT (( boost::is_same< typename std::iterator_traits<patIter>::value_type, typename std::iterator_traits<corpusIter>::value_type>::value ))
85 Если ( corpus_first == corpus_last )
85   Возвращает std::make_pair(corpus_last, corpus_last)
86 Если ( pat_first == pat_last )
86   Возвращает std::make_pair(corpus_first, corpus_first)
88 Объявляет — const difference_type k_corpus_length = std::distance ( corpus_first, corpus_last );
90 Если ( k_corpus_length < k_pattern_length )
91   Возвращает std::make_pair(corpus_last, corpus_last)
94 Возвращает this->do_search ( corpus_first, corpus_last )
```

<a id="sym-1610081"></a>

## boost::algorithm::boyer_moore::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 99 · function

```
std::pair<typename boost::range_iterator<Range>::type,typename boost::range_iterator<Range>::type> boost::algorithm::boyer_moore::operator () (Range & r) const
```

AST · строки 99–101

```
100 Возвращает (*this) (boost::begin(r), boost::end(r))
```

<a id="sym-1610082"></a>

## boost::algorithm::boyer_moore::do_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 119 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore::do_search(corpusIter corpus_first,corpusIter corpus_last) const
```

AST · строки 119–146

```
121 Объявляет — corpusIter curPos = corpus_first;
122 Объявляет — const corpusIter lastPos = corpus_last - k_pattern_length;
123 Объявляет — difference_type j, k, m;
125 Цикл с условием — while ( curPos <= lastPos )
128   Записывает в j значение k_pattern_length
129   Цикл с условием — while ( pat_first [j-1] == curPos [j-1] )
130     Операция — j--
132     Если ( j == 0 )
133       Возвращает std::make_pair(curPos, curPos + k_pattern_length)
137   Записывает в k значение skip_ [ curPos [ j - 1 ]]
138   Записывает в m значение j - k - 1
139   Если ( k < j && m > suffix_ [ j ] )
140     Обновляет curPos операцией += с m
141   Иначе
142     Обновляет curPos операцией += с suffix_ [ j ]
145 Возвращает std::make_pair(corpus_last, corpus_last)
```

<a id="sym-1610083"></a>

## boost::algorithm::boyer_moore::build_skip_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 149 · function

```
void boost::algorithm::boyer_moore::build_skip_table(patIter first,patIter last)
```

AST · строки 149–152

```
150 Цикл — for ( std::size_t i = 0; first != last; ++first, ++i )
151   Вызывает skip_.insert ( *first, i )
```

<a id="sym-1610084"></a>

## boost::algorithm::boyer_moore::compute_bm_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 156 · function

```
void boost::algorithm::boyer_moore::compute_bm_prefix(Iter first,Iter last,Container & prefix)
```

AST · строки 156–174

```
157 Объявляет — const std::size_t count = std::distance ( first, last );
158 Вызывает BOOST_ASSERT ( count > 0 )
159 Вызывает BOOST_ASSERT ( prefix.size () == count )
161 Записывает в prefix[0] значение 0
162 Объявляет — std::size_t k = 0;
163 Цикл — for ( std::size_t i = 1; i < count; ++i )
164   Вызывает BOOST_ASSERT ( k < count )
165   Цикл с условием — while ( k > 0 && ( first[k] != first[i] ))
166     Вызывает BOOST_ASSERT ( k < count )
167     Записывает в k значение prefix [ k - 1 ]
170   Если ( first[k] == first[i] )
171     Операция — k++
172   Записывает в prefix [ i ] значение k
```

<a id="sym-1610085"></a>

## boost::algorithm::boyer_moore::build_suffix_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 176 · function

```
void boost::algorithm::boyer_moore::build_suffix_table(patIter first,patIter last)
```

AST · строки 176–200

```
177 Объявляет — const std::size_t count = (std::size_t) std::distance ( first, last );
179 Если ( count > 0 )
180   Объявляет — std::vector<typename std::iterator_traits<patIter>::value_type> reversed(count);
181   Операция — (void) std::reverse_copy ( first, last, reversed.begin ())
183   Объявляет — std::vector<difference_type> prefix (count);
184   Вызывает compute_bm_prefix ( first, last, prefix )
186   Объявляет — std::vector<difference_type> prefix_reversed (count);
187   Вызывает compute_bm_prefix ( reversed.begin (), reversed.end (), prefix_reversed )
189   Цикл — for ( std::size_t i = 0; i <= count; i++ )
190     Записывает в suffix_[i] значение count - prefix [count-1]
192   Цикл — for ( std::size_t i = 0; i < count; i++ )
193     Объявляет — const std::size_t j = count - prefix_reversed[i];
194     Объявляет — const difference_type k = i - prefix_reversed[i] + 1;
196     Если (suffix_[j] > k)
197       Записывает в suffix_[j] значение k
```

<a id="sym-1610086"></a>

## boost::algorithm::boyer_moore_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 218 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_search(corpusIter corpus_first,corpusIter corpus_last,patIter pat_first,patIter pat_last)
```

AST · строки 218–224

```
222 Объявляет — boyer_moore<patIter> bm ( pat_first, pat_last );
223 Возвращает bm ( corpus_first, corpus_last )
```

<a id="sym-1610087"></a>

## boost::algorithm::boyer_moore_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 227 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_search(corpusIter corpus_first,corpusIter corpus_last,const PatternRange & pattern)
```

AST · строки 227–233

```
230 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
231 Объявляет — boyer_moore<pattern_iterator> bm ( boost::begin(pattern), boost::end (pattern));
232 Возвращает bm ( corpus_first, corpus_last )
```

<a id="sym-1610088"></a>

## boost::algorithm::boyer_moore_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 240 · function

```
boost::algorithm::boyer_moore_search(CorpusRange & corpus,patIter pat_first,patIter pat_last)
```

AST · строки 240–244

```
242 Объявляет — boyer_moore<patIter> bm ( pat_first, pat_last );
243 Возвращает bm (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610089"></a>

## boost::algorithm::boyer_moore_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 248 · function

```
std::pair<typename boost::range_iterator<CorpusRange>::type,typename boost::range_iterator<CorpusRange>::type> boost::algorithm::boyer_moore_search(CorpusRange & corpus,const PatternRange & pattern)
```

AST · строки 248–253

```
250 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
251 Объявляет — boyer_moore<pattern_iterator> bm ( boost::begin(pattern), boost::end (pattern));
252 Возвращает bm (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610090"></a>

## boost::algorithm::make_boyer_moore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 259 · function

```
boost::algorithm::boyer_moore<typename boost::range_iterator<const Range>::type> boost::algorithm::make_boyer_moore(const Range & r)
```

AST · строки 259–262

```
260 Возвращает boost::algorithm::boyer_moore <typename boost::range_iterator<const Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610091"></a>

## boost::algorithm::make_boyer_moore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore.hpp, строка 266 · function

```
boost::algorithm::boyer_moore<typename boost::range_iterator<Range>::type> boost::algorithm::make_boyer_moore(Range & r)
```

AST · строки 266–269

```
267 Возвращает boost::algorithm::boyer_moore <typename boost::range_iterator<Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610092"></a>

## boost::algorithm::boyer_moore_horspool::boyer_moore_horspool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 51 · function

```
boost::algorithm::boyer_moore_horspool::boyer_moore_horspool(patIter first,patIter last)
```

AST · строки 51–64

```
52 Инициализирует — : pat_first ( first ), pat_last ( last ), k_pattern_length ( std::distance ( pat_first, pat_last )), skip_ ( k_pattern_length, k_pattern_length )
57 Объявляет — std::size_t i = 0;
58 Если ( first != last )
59   Цикл — for ( patIter iter = first; iter != last-1; ++iter, ++i )
60     Вызывает skip_.insert ( *iter, k_pattern_length - 1 - i )
61 Ветка препроцессора — #ifdef BOOST_ALGORITHM_BOYER_MOORE_HORSPOOL_DEBUG_HPP
62   Вызывает skip_.PrintSkipTable ()
```

<a id="sym-1610093"></a>

## boost::algorithm::boyer_moore_horspool::~boyer_moore_horspool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 66 · function

```
boost::algorithm::boyer_moore_horspool::~boyer_moore_horspool()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1610094"></a>

## boost::algorithm::boyer_moore_horspool::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 76 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_horspool::operator () (corpusIter corpus_first,corpusIter corpus_last) const
```

AST · строки 76–91

```
77 Вызывает BOOST_STATIC_ASSERT (( boost::is_same< typename std::iterator_traits<patIter>::value_type, typename std::iterator_traits<corpusIter>::value_type>::value ))
81 Если ( corpus_first == corpus_last )
81   Возвращает std::make_pair(corpus_last, corpus_last)
82 Если ( pat_first == pat_last )
82   Возвращает std::make_pair(corpus_first, corpus_first)
84 Объявляет — const difference_type k_corpus_length = std::distance ( corpus_first, corpus_last );
86 Если ( k_corpus_length < k_pattern_length )
87   Возвращает std::make_pair(corpus_last, corpus_last)
90 Возвращает this->do_search ( corpus_first, corpus_last )
```

<a id="sym-1610095"></a>

## boost::algorithm::boyer_moore_horspool::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 95 · function

```
std::pair<typename boost::range_iterator<Range>::type,typename boost::range_iterator<Range>::type> boost::algorithm::boyer_moore_horspool::operator () (Range & r) const
```

AST · строки 95–97

```
96 Возвращает (*this) (boost::begin(r), boost::end(r))
```

<a id="sym-1610096"></a>

## boost::algorithm::boyer_moore_horspool::do_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 114 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_horspool::do_search(corpusIter corpus_first,corpusIter corpus_last) const
```

AST · строки 114–131

```
115 Объявляет — corpusIter curPos = corpus_first;
116 Объявляет — const corpusIter lastPos = corpus_last - k_pattern_length;
117 Цикл с условием — while ( curPos <= lastPos )
119   Объявляет — std::size_t j = k_pattern_length - 1;
120   Цикл с условием — while ( pat_first [j] == curPos [j] )
122     Если ( j == 0 )
123       Возвращает std::make_pair(curPos, curPos + k_pattern_length)
124     Операция — j--
127   Обновляет curPos операцией += с skip_ [ curPos [ k_pattern_length - 1 ]]
130 Возвращает std::make_pair(corpus_last, corpus_last)
```

<a id="sym-1610097"></a>

## boost::algorithm::boyer_moore_horspool_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 148 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_horspool_search(corpusIter corpus_first,corpusIter corpus_last,patIter pat_first,patIter pat_last)
```

AST · строки 148–154

```
152 Объявляет — boyer_moore_horspool<patIter> bmh ( pat_first, pat_last );
153 Возвращает bmh ( corpus_first, corpus_last )
```

<a id="sym-1610098"></a>

## boost::algorithm::boyer_moore_horspool_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 157 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::boyer_moore_horspool_search(corpusIter corpus_first,corpusIter corpus_last,const PatternRange & pattern)
```

AST · строки 157–163

```
160 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
161 Объявляет — boyer_moore_horspool<pattern_iterator> bmh ( boost::begin(pattern), boost::end (pattern));
162 Возвращает bmh ( corpus_first, corpus_last )
```

<a id="sym-1610099"></a>

## boost::algorithm::boyer_moore_horspool_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 170 · function

```
boost::algorithm::boyer_moore_horspool_search(CorpusRange & corpus,patIter pat_first,patIter pat_last)
```

AST · строки 170–174

```
172 Объявляет — boyer_moore_horspool<patIter> bmh ( pat_first, pat_last );
173 Возвращает bm (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610100"></a>

## boost::algorithm::boyer_moore_horspool_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 178 · function

```
std::pair<typename boost::range_iterator<CorpusRange>::type,typename boost::range_iterator<CorpusRange>::type> boost::algorithm::boyer_moore_horspool_search(CorpusRange & corpus,const PatternRange & pattern)
```

AST · строки 178–183

```
180 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
181 Объявляет — boyer_moore_horspool<pattern_iterator> bmh ( boost::begin(pattern), boost::end (pattern));
182 Возвращает bmh (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610101"></a>

## boost::algorithm::make_boyer_moore_horspool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 189 · function

```
boost::algorithm::boyer_moore_horspool<typename boost::range_iterator<const Range>::type> boost::algorithm::make_boyer_moore_horspool(const Range & r)
```

AST · строки 189–192

```
190 Возвращает boost::algorithm::boyer_moore_horspool <typename boost::range_iterator<const Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610102"></a>

## boost::algorithm::make_boyer_moore_horspool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/boyer_moore_horspool.hpp, строка 196 · function

```
boost::algorithm::boyer_moore_horspool<typename boost::range_iterator<Range>::type> boost::algorithm::make_boyer_moore_horspool(Range & r)
```

AST · строки 196–199

```
197 Возвращает boost::algorithm::boyer_moore_horspool <typename boost::range_iterator<Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610103"></a>

## boost::algorithm::detail::skip_table::skip_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 51 · function

```
boost::algorithm::detail::skip_table::skip_table(std::size_t patSize,value_type default_value)
```

AST · строки 51–52

```
52 Инициализирует — : k_default_value ( default_value ), skip_ ( patSize )
52 Пустое тело функции.
```

<a id="sym-1610104"></a>

## boost::algorithm::detail::skip_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 54 · function

```
void boost::algorithm::detail::skip_table::insert(key_type key,value_type val)
```

AST · строки 54–56

```
55 Записывает в skip_ [ key ] значение val
```

<a id="sym-1610105"></a>

## boost::algorithm::detail::skip_table::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 58 · function

```
value_type boost::algorithm::detail::skip_table::operator [] (key_type key) const
```

AST · строки 58–61

```
59 Объявляет — typename skip_map::const_iterator it = skip_.find ( key );
60 Возвращает it == skip_.end () ? k_default_value : it->second
```

<a id="sym-1610106"></a>

## boost::algorithm::detail::skip_table::PrintSkipTable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 63 · function

```
void boost::algorithm::detail::skip_table::PrintSkipTable() const
```

AST · строки 63–69

```
64 Операция — std::cout << "BM(H) Skip Table <unordered_map>:" << std::endl
65 Цикл — for ( typename skip_map::const_iterator it = skip_.begin (); it != skip_.end (); ++it )
66   Если ( it->second != k_default_value )
67     Операция — std::cout << "  " << it->first << ": " << it->second << std::endl
68 Операция — std::cout << std::endl
```

<a id="sym-1610107"></a>

## boost::algorithm::detail::skip_table::skip_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 82 · function

```
boost::algorithm::detail::skip_table::skip_table(std::size_t,value_type default_value)
```

AST · строки 82–84

```
82 Инициализирует — : k_default_value ( default_value )
83 Вызывает std::fill_n ( skip_.begin(), skip_.size(), default_value )
```

<a id="sym-1610108"></a>

## boost::algorithm::detail::skip_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 86 · function

```
void boost::algorithm::detail::skip_table::insert(key_type key,value_type val)
```

AST · строки 86–88

```
87 Записывает в skip_ [ static_cast<unsigned_key_type> ( key ) ] значение val
```

<a id="sym-1610109"></a>

## boost::algorithm::detail::skip_table::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 90 · function

```
value_type boost::algorithm::detail::skip_table::operator [] (key_type key) const
```

AST · строки 90–92

```
91 Возвращает skip_ [ static_cast<unsigned_key_type> ( key ) ]
```

<a id="sym-1610110"></a>

## boost::algorithm::detail::skip_table::PrintSkipTable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/bm_traits.hpp, строка 94 · function

```
void boost::algorithm::detail::skip_table::PrintSkipTable() const
```

AST · строки 94–100

```
95 Операция — std::cout << "BM(H) Skip Table <boost:array>:" << std::endl
96 Цикл — for ( typename skip_map::const_iterator it = skip_.begin (); it != skip_.end (); ++it )
97   Если ( *it != k_default_value )
98     Операция — std::cout << "  " << std::distance (skip_.begin (), it) << ": " << *it << std::endl
99 Операция — std::cout << std::endl
```

<a id="sym-1610111"></a>

## boost::algorithm::detail::PrintTable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/detail/debugging.hpp, строка 20 · function

```
void boost::algorithm::detail::PrintTable(Iter first,Iter last)
```

AST · строки 20–25

```
21 Операция — std::cout << std::distance ( first, last ) << ": { "
22 Цикл — for ( Iter iter = first; iter != last; ++iter )
23   Операция — std::cout << *iter << " "
24 Операция — std::cout << "}" << std::endl
```

<a id="sym-1610112"></a>

## boost::algorithm::knuth_morris_pratt::knuth_morris_pratt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 49 · function

```
boost::algorithm::knuth_morris_pratt::knuth_morris_pratt(patIter first,patIter last)
```

AST · строки 49–61

```
50 Инициализирует — : pat_first ( first ), pat_last ( last ), k_pattern_length ( std::distance ( pat_first, pat_last )), skip_ ( k_pattern_length + 1 )
53 Ветка препроцессора — #ifdef NEW_KMP
54   Вызывает preKmp ( pat_first, pat_last )
55   Ветка препроцессора — #else
56     Вызывает init_skip_table ( pat_first, pat_last )
58 Ветка препроцессора — #ifdef BOOST_ALGORITHM_KNUTH_MORRIS_PRATT_DEBUG
59   Вызывает detail::PrintTable ( skip_.begin (), skip_.end ())
```

<a id="sym-1610113"></a>

## boost::algorithm::knuth_morris_pratt::~knuth_morris_pratt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 63 · function

```
boost::algorithm::knuth_morris_pratt::~knuth_morris_pratt()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1610114"></a>

## boost::algorithm::knuth_morris_pratt::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 74 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::knuth_morris_pratt::operator () (corpusIter corpus_first,corpusIter corpus_last) const
```

AST · строки 74–88

```
75 Вызывает BOOST_STATIC_ASSERT (( boost::is_same< typename std::iterator_traits<patIter>::value_type, typename std::iterator_traits<corpusIter>::value_type>::value ))
79 Если ( corpus_first == corpus_last )
79   Возвращает std::make_pair(corpus_last, corpus_last)
80 Если ( pat_first == pat_last )
80   Возвращает std::make_pair(corpus_first, corpus_first)
82 Объявляет — const difference_type k_corpus_length = std::distance ( corpus_first, corpus_last );
84 Если ( k_corpus_length < k_pattern_length )
85   Возвращает std::make_pair(corpus_last, corpus_last)
87 Возвращает do_search ( corpus_first, corpus_last, k_corpus_length )
```

<a id="sym-1610115"></a>

## boost::algorithm::knuth_morris_pratt::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 92 · function

```
std::pair<typename boost::range_iterator<Range>::type,typename boost::range_iterator<Range>::type> boost::algorithm::knuth_morris_pratt::operator () (Range & r) const
```

AST · строки 92–94

```
93 Возвращает (*this) (boost::begin(r), boost::end(r))
```

<a id="sym-1610116"></a>

## boost::algorithm::knuth_morris_pratt::do_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 111 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::knuth_morris_pratt::do_search(corpusIter corpus_first,corpusIter corpus_last,difference_type k_corpus_length) const
```

AST · строки 111–155

```
113 Объявляет — difference_type match_start = 0;
115 Ветка препроцессора — #ifdef NEW_KMP
116   Объявляет — int patternIdx = 0;
117   Цикл с условием — while ( match_start < k_corpus_length )
118     Цикл с условием — while ( patternIdx > -1 && pat_first[patternIdx] != corpus_first [match_start] )
119       Записывает в patternIdx значение skip_ [patternIdx]
121     Операция — patternIdx++
122     Операция — match_start++
124     Если ( patternIdx >= (int) k_pattern_length )
125       Возвращает corpus_first + match_start - patternIdx
128   Ветка препроцессора — #else
137     Объявляет — const difference_type last_match = k_corpus_length - k_pattern_length;
138     Объявляет — difference_type idx = 0;
140     Цикл с условием — while ( match_start <= last_match )
141       Цикл с условием — while ( pat_first [ idx ] == corpus_first [ match_start + idx ] )
142         Если ( ++idx == k_pattern_length )
143           Возвращает std::make_pair(corpus_first + match_start, corpus_first + match_start + k_pattern_length)
147       Обновляет match_start операцией += с idx - skip_ [ idx ]
148       Записывает в idx значение skip_ [ idx ] >= 0 ? skip_ [ idx ] : 0
154 Возвращает std::make_pair(corpus_last, corpus_last)
```

<a id="sym-1610117"></a>

## boost::algorithm::knuth_morris_pratt::preKmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 158 · function

```
void boost::algorithm::knuth_morris_pratt::preKmp(patIter first,patIter last)
```

AST · строки 158–175

```
159 Объявляет — const difference_type count = std::distance ( first, last );
161 Объявляет — difference_type i, j;
163 Записывает в i значение 0
164 Записывает в j значение skip_[0] = -1
165 Цикл с условием — while (i < count)
166   Цикл с условием — while (j > -1 && first[i] != first[j])
167     Записывает в j значение skip_[j]
168   Операция — i++
169   Операция — j++
170   Если (first[i] == first[j])
171     Записывает в skip_[i] значение skip_[j]
172   Иначе
173     Записывает в skip_[i] значение j
```

<a id="sym-1610118"></a>

## boost::algorithm::knuth_morris_pratt::init_skip_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 178 · function

```
void boost::algorithm::knuth_morris_pratt::init_skip_table(patIter first,patIter last)
```

AST · строки 178–192

```
179 Объявляет — const difference_type count = std::distance ( first, last );
181 Объявляет — difference_type j;
182 Записывает в skip_ [ 0 ] значение -1
183 Цикл — for ( int i = 1; i <= count; ++i )
184   Записывает в j значение skip_ [ i - 1 ]
185   Цикл с условием — while ( j >= 0 )
186     Если ( first [ j ] == first [ i - 1 ] )
187       Выходит из ближайшего цикла или switch — break;
188     Записывает в j значение skip_ [ j ]
190   Записывает в skip_ [ i ] значение j + 1
```

<a id="sym-1610119"></a>

## boost::algorithm::knuth_morris_pratt_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 210 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::knuth_morris_pratt_search(corpusIter corpus_first,corpusIter corpus_last,patIter pat_first,patIter pat_last)
```

AST · строки 210–216

```
214 Объявляет — knuth_morris_pratt<patIter> kmp ( pat_first, pat_last );
215 Возвращает kmp ( corpus_first, corpus_last )
```

<a id="sym-1610120"></a>

## boost::algorithm::knuth_morris_pratt_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 219 · function

```
std::pair<corpusIter,corpusIter> boost::algorithm::knuth_morris_pratt_search(corpusIter corpus_first,corpusIter corpus_last,const PatternRange & pattern)
```

AST · строки 219–225

```
222 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
223 Объявляет — knuth_morris_pratt<pattern_iterator> kmp ( boost::begin(pattern), boost::end (pattern));
224 Возвращает kmp ( corpus_first, corpus_last )
```

<a id="sym-1610121"></a>

## boost::algorithm::knuth_morris_pratt_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 232 · function

```
boost::algorithm::knuth_morris_pratt_search(CorpusRange & corpus,patIter pat_first,patIter pat_last)
```

AST · строки 232–236

```
234 Объявляет — knuth_morris_pratt<patIter> kmp ( pat_first, pat_last );
235 Возвращает kmp (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610122"></a>

## boost::algorithm::knuth_morris_pratt_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 240 · function

```
std::pair<typename boost::range_iterator<CorpusRange>::type,typename boost::range_iterator<CorpusRange>::type> boost::algorithm::knuth_morris_pratt_search(CorpusRange & corpus,const PatternRange & pattern)
```

AST · строки 240–245

```
242 Операция — typedef typename boost::range_iterator<const PatternRange>::type pattern_iterator;
243 Объявляет — knuth_morris_pratt<pattern_iterator> kmp ( boost::begin(pattern), boost::end (pattern));
244 Возвращает kmp (boost::begin (corpus), boost::end (corpus))
```

<a id="sym-1610123"></a>

## boost::algorithm::make_knuth_morris_pratt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 251 · function

```
boost::algorithm::knuth_morris_pratt<typename boost::range_iterator<const Range>::type> boost::algorithm::make_knuth_morris_pratt(const Range & r)
```

AST · строки 251–254

```
252 Возвращает boost::algorithm::knuth_morris_pratt <typename boost::range_iterator<const Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610124"></a>

## boost::algorithm::make_knuth_morris_pratt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/searching/knuth_morris_pratt.hpp, строка 258 · function

```
boost::algorithm::knuth_morris_pratt<typename boost::range_iterator<Range>::type> boost::algorithm::make_knuth_morris_pratt(Range & r)
```

AST · строки 258–261

```
259 Возвращает boost::algorithm::knuth_morris_pratt <typename boost::range_iterator<Range>::type> (boost::begin(r), boost::end(r))
```

<a id="sym-1610125"></a>

## boost::algorithm::sort_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/sort_subrange.hpp, строка 46 · function

```
void boost::algorithm::sort_subrange(Iterator first,Iterator last,Iterator sub_first,Iterator sub_last,Pred p)
```

AST · строки 46–58

```
51 Если (sub_first == sub_last)
51   Завершает вызов без значения
53 Если (sub_first != first)
54   Операция — (void) std::nth_element(first, sub_first, last, p)
55   Операция — ++sub_first
57 Вызывает std::partial_sort(sub_first, sub_last, last, p)
```

<a id="sym-1610126"></a>

## boost::algorithm::sort_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/sort_subrange.hpp, строка 63 · function

```
void boost::algorithm::sort_subrange(Iterator first,Iterator last,Iterator sub_first,Iterator sub_last)
```

AST · строки 63–67

```
65 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
66 Возвращает sort_subrange(first, last, sub_first, sub_last, std::less<value_type>())
```

<a id="sym-1610127"></a>

## boost::algorithm::partition_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/sort_subrange.hpp, строка 87 · function

```
void boost::algorithm::partition_subrange(Iterator first,Iterator last,Iterator sub_first,Iterator sub_last,Pred p)
```

AST · строки 87–99

```
92 Если (sub_first != first)
93   Операция — (void) std::nth_element(first, sub_first, last, p)
94   Операция — ++sub_first
97 Если (sub_last != last)
98   Операция — (void) std::nth_element(sub_first, sub_last, last, p)
```

<a id="sym-1610128"></a>

## boost::algorithm::partition_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/sort_subrange.hpp, строка 102 · function

```
void boost::algorithm::partition_subrange(Iterator first,Iterator last,Iterator sub_first,Iterator sub_last)
```

AST · строки 102–106

```
104 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
105 Возвращает partition_subrange(first, last, sub_first, sub_last, std::less<value_type>())
```

<a id="sym-1610129"></a>

## boost::algorithm::to_lower_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 55 · function

```
OutputIteratorT boost::algorithm::to_lower_copy(OutputIteratorT Output,const RangeT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 55–65

```
60 Возвращает ::boost::algorithm::detail::transform_range_copy( Output, ::boost::as_literal(Input), ::boost::algorithm::detail::to_lowerF< typename range_value<RangeT>::type >(Loc))
```

<a id="sym-1610130"></a>

## boost::algorithm::to_lower_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 72 · function

```
SequenceT boost::algorithm::to_lower_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 72–80

```
76 Возвращает ::boost::algorithm::detail::transform_range_copy<SequenceT>( Input, ::boost::algorithm::detail::to_lowerF< typename range_value<SequenceT>::type >(Loc))
```

<a id="sym-1610131"></a>

## boost::algorithm::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 91 · function

```
void boost::algorithm::to_lower(WritableRangeT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 91–99

```
95 Вызывает ::boost::algorithm::detail::transform_range( ::boost::as_literal(Input), ::boost::algorithm::detail::to_lowerF< typename range_value<WritableRangeT>::type >(Loc))
```

<a id="sym-1610132"></a>

## boost::algorithm::to_upper_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 120 · function

```
OutputIteratorT boost::algorithm::to_upper_copy(OutputIteratorT Output,const RangeT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 120–130

```
125 Возвращает ::boost::algorithm::detail::transform_range_copy( Output, ::boost::as_literal(Input), ::boost::algorithm::detail::to_upperF< typename range_value<RangeT>::type >(Loc))
```

<a id="sym-1610133"></a>

## boost::algorithm::to_upper_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 137 · function

```
SequenceT boost::algorithm::to_upper_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 137–145

```
141 Возвращает ::boost::algorithm::detail::transform_range_copy<SequenceT>( Input, ::boost::algorithm::detail::to_upperF< typename range_value<SequenceT>::type >(Loc))
```

<a id="sym-1610134"></a>

## boost::algorithm::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/case_conv.hpp, строка 156 · function

```
void boost::algorithm::to_upper(WritableRangeT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 156–164

```
160 Вызывает ::boost::algorithm::detail::transform_range( ::boost::as_literal(Input), ::boost::algorithm::detail::to_upperF< typename range_value<WritableRangeT>::type >(Loc))
```

<a id="sym-1610135"></a>

## boost::algorithm::is_classified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 44 · function

```
detail::is_classifiedF boost::algorithm::is_classified(std::ctype_base::mask Type,const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами Type, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает detail::is_classifiedF(Type, Loc)
```

<a id="sym-1610136"></a>

## boost::algorithm::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 57 · function

```
detail::is_classifiedF boost::algorithm::is_space(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::space, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает detail::is_classifiedF(std::ctype_base::space, Loc)
```

<a id="sym-1610137"></a>

## boost::algorithm::is_alnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 70 · function

```
detail::is_classifiedF boost::algorithm::is_alnum(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::alnum, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает detail::is_classifiedF(std::ctype_base::alnum, Loc)
```

<a id="sym-1610138"></a>

## boost::algorithm::is_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 83 · function

```
detail::is_classifiedF boost::algorithm::is_alpha(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::alpha, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает detail::is_classifiedF(std::ctype_base::alpha, Loc)
```

<a id="sym-1610139"></a>

## boost::algorithm::is_cntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 96 · function

```
detail::is_classifiedF boost::algorithm::is_cntrl(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::cntrl, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает detail::is_classifiedF(std::ctype_base::cntrl, Loc)
```

<a id="sym-1610140"></a>

## boost::algorithm::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 109 · function

```
detail::is_classifiedF boost::algorithm::is_digit(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::digit, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает detail::is_classifiedF(std::ctype_base::digit, Loc)
```

<a id="sym-1610141"></a>

## boost::algorithm::is_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 122 · function

```
detail::is_classifiedF boost::algorithm::is_graph(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::graph, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает detail::is_classifiedF(std::ctype_base::graph, Loc)
```

<a id="sym-1610142"></a>

## boost::algorithm::is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 135 · function

```
detail::is_classifiedF boost::algorithm::is_lower(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::lower, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает detail::is_classifiedF(std::ctype_base::lower, Loc)
```

<a id="sym-1610143"></a>

## boost::algorithm::is_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 148 · function

```
detail::is_classifiedF boost::algorithm::is_print(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::print, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает detail::is_classifiedF(std::ctype_base::print, Loc)
```

<a id="sym-1610144"></a>

## boost::algorithm::is_punct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 161 · function

```
detail::is_classifiedF boost::algorithm::is_punct(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::punct, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает detail::is_classifiedF(std::ctype_base::punct, Loc)
```

<a id="sym-1610145"></a>

## boost::algorithm::is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 174 · function

```
detail::is_classifiedF boost::algorithm::is_upper(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::upper, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает detail::is_classifiedF(std::ctype_base::upper, Loc)
```

<a id="sym-1610146"></a>

## boost::algorithm::is_xdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 187 · function

```
detail::is_classifiedF boost::algorithm::is_xdigit(const std::locale & Loc=std::locale ())
```

Возвращает результат detail::is_classifiedF с аргументами std::ctype_base::xdigit, Loc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает detail::is_classifiedF(std::ctype_base::xdigit, Loc)
```

<a id="sym-1610147"></a>

## boost::algorithm::is_any_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 203 · function

```
detail::is_any_ofF<BOOST_STRING_TYPENAME range_value<RangeT>::type> boost::algorithm::is_any_of(const RangeT & Set)
```

AST с фрагментами · строки 203–207

```
205 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_set(boost::as_literal(Set));
206 Возвращает detail::is_any_ofF<BOOST_STRING_TYPENAME range_value<RangeT>::type>(lit_set)
```

<a id="sym-1610148"></a>

## boost::algorithm::is_from_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 219 · function

```
detail::is_from_rangeF<CharT> boost::algorithm::is_from_range(CharT From,CharT To)
```

AST · строки 219–222

```
221 Возвращает detail::is_from_rangeF<CharT>(From,To)
```

<a id="sym-1610149"></a>

## boost::algorithm::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 238 · function

```
detail::pred_andF<Pred1T,Pred2T> boost::algorithm::operator &&(const predicate_facade<Pred1T> & Pred1,const predicate_facade<Pred2T> & Pred2)
```

AST · строки 238–248

```
245 Возвращает detail::pred_andF<Pred1T,Pred2T>( *static_cast<const Pred1T*>(&Pred1), *static_cast<const Pred2T*>(&Pred2) )
```

<a id="sym-1610150"></a>

## boost::algorithm::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 262 · function

```
detail::pred_orF<Pred1T,Pred2T> boost::algorithm::operator ||(const predicate_facade<Pred1T> & Pred1,const predicate_facade<Pred2T> & Pred2)
```

AST · строки 262–272

```
269 Возвращает detail::pred_orF<Pred1T,Pred2T>( *static_cast<const Pred1T*>(&Pred1), *static_cast<const Pred2T*>(&Pred2))
```

<a id="sym-1610151"></a>

## boost::algorithm::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/classification.hpp, строка 284 · function

```
detail::pred_notF<PredT> boost::algorithm::operator !(const predicate_facade<PredT> & Pred)
```

AST · строки 284–290

```
289 Возвращает detail::pred_notF<PredT>(*static_cast<const PredT*>(&Pred))
```

<a id="sym-1610152"></a>

## boost::algorithm::is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 41 · function

```
bool boost::algorithm::is_equal::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

Результат определяет оператор == для левого операнда Arg1 и правого операнда Arg2.

AST · строки 41–44

```
43 Возвращает Arg1==Arg2
```

<a id="sym-1610153"></a>

## boost::algorithm::is_iequal::is_iequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 58 · function

```
boost::algorithm::is_iequal::is_iequal(const std::locale & Loc=std::locale ())
```

AST · строки 58–59

```
58 Инициализирует — : m_Loc( Loc )
59 Пустое тело функции.
```

<a id="sym-1610154"></a>

## boost::algorithm::is_iequal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 66 · function

```
bool boost::algorithm::is_iequal::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

AST · строки 66–73

```
68 Ветка препроцессора — #if defined(BOOST_BORLANDC) && (BOOST_BORLANDC >= 0x560) && (BOOST_BORLANDC <= 0x564) && !defined(_USE_OLD_RW_STL)
69   Возвращает std::toupper(Arg1)==std::toupper(Arg2)
70   Ветка препроцессора — #else
71     Возвращает std::toupper<T1>(Arg1,m_Loc)==std::toupper<T2>(Arg2,m_Loc)
```

<a id="sym-1610155"></a>

## boost::algorithm::is_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 93 · function

```
bool boost::algorithm::is_less::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

Результат определяет оператор < для левого операнда Arg1 и правого операнда Arg2.

AST · строки 93–96

```
95 Возвращает Arg1<Arg2
```

<a id="sym-1610156"></a>

## boost::algorithm::is_iless::is_iless

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 111 · function

```
boost::algorithm::is_iless::is_iless(const std::locale & Loc=std::locale ())
```

AST · строки 111–112

```
111 Инициализирует — : m_Loc( Loc )
112 Пустое тело функции.
```

<a id="sym-1610157"></a>

## boost::algorithm::is_iless::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 119 · function

```
bool boost::algorithm::is_iless::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

AST · строки 119–126

```
121 Ветка препроцессора — #if defined(BOOST_BORLANDC) && (BOOST_BORLANDC >= 0x560) && (BOOST_BORLANDC <= 0x564) && !defined(_USE_OLD_RW_STL)
122   Возвращает std::toupper(Arg1)<std::toupper(Arg2)
123   Ветка препроцессора — #else
124     Возвращает std::toupper<T1>(Arg1,m_Loc)<std::toupper<T2>(Arg2,m_Loc)
```

<a id="sym-1610158"></a>

## boost::algorithm::is_not_greater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 146 · function

```
bool boost::algorithm::is_not_greater::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

Результат определяет оператор <= для левого операнда Arg1 и правого операнда Arg2.

AST · строки 146–149

```
148 Возвращает Arg1<=Arg2
```

<a id="sym-1610159"></a>

## boost::algorithm::is_not_igreater::is_not_igreater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 164 · function

```
boost::algorithm::is_not_igreater::is_not_igreater(const std::locale & Loc=std::locale ())
```

AST · строки 164–165

```
164 Инициализирует — : m_Loc( Loc )
165 Пустое тело функции.
```

<a id="sym-1610160"></a>

## boost::algorithm::is_not_igreater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/compare.hpp, строка 172 · function

```
bool boost::algorithm::is_not_igreater::operator ()(const T1 & Arg1,const T2 & Arg2) const
```

AST · строки 172–179

```
174 Ветка препроцессора — #if defined(BOOST_BORLANDC) && (BOOST_BORLANDC >= 0x560) && (BOOST_BORLANDC <= 0x564) && !defined(_USE_OLD_RW_STL)
175   Возвращает std::toupper(Arg1)<=std::toupper(Arg2)
176   Ветка препроцессора — #else
177     Возвращает std::toupper<T1>(Arg1,m_Loc)<=std::toupper<T2>(Arg2,m_Loc)
```

<a id="sym-1610161"></a>

## boost::algorithm::FinderConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/concept.hpp, строка 40 · function

```
void boost::algorithm::FinderConcept::constraints()
```

AST · строки 40–44

```
43 Записывает в r значение (*pF)(i,i)
```

<a id="sym-1610162"></a>

## boost::algorithm::FormatterConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/concept.hpp, строка 65 · function

```
void boost::algorithm::FormatterConcept::constraints()
```

AST · строки 65–70

```
68 Вызывает ::boost::begin((*pFo)( (*pF)(i,i) ))
69 Вызывает ::boost::end((*pFo)( (*pF)(i,i) ))
```

<a id="sym-1610163"></a>

## boost::algorithm::detail::to_lowerF::to_lowerF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 41 · function

```
boost::algorithm::detail::to_lowerF::to_lowerF(const std::locale & Loc)
```

AST · строки 41–41

```
41 Инициализирует — : m_Loc( &Loc )
41 Пустое тело функции.
```

<a id="sym-1610164"></a>

## boost::algorithm::detail::to_lowerF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 44 · function

```
CharT boost::algorithm::detail::to_lowerF::operator ()(CharT Ch) const
```

AST · строки 44–51

```
46 Ветка препроцессора — #if defined(BOOST_BORLANDC) && (BOOST_BORLANDC >= 0x560) && (BOOST_BORLANDC <= 0x564) && !defined(_USE_OLD_RW_STL)
47   Возвращает std::tolower( static_cast<typename boost::make_unsigned <CharT>::type> ( Ch ))
48   Ветка препроцессора — #else
49     Возвращает std::tolower<CharT>( Ch, *m_Loc )
```

<a id="sym-1610165"></a>

## boost::algorithm::detail::to_upperF::to_upperF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 63 · function

```
boost::algorithm::detail::to_upperF::to_upperF(const std::locale & Loc)
```

AST · строки 63–63

```
63 Инициализирует — : m_Loc( &Loc )
63 Пустое тело функции.
```

<a id="sym-1610166"></a>

## boost::algorithm::detail::to_upperF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 66 · function

```
CharT boost::algorithm::detail::to_upperF::operator ()(CharT Ch) const
```

AST · строки 66–73

```
68 Ветка препроцессора — #if defined(BOOST_BORLANDC) && (BOOST_BORLANDC >= 0x560) && (BOOST_BORLANDC <= 0x564) && !defined(_USE_OLD_RW_STL)
69   Возвращает std::toupper( static_cast<typename boost::make_unsigned <CharT>::type> ( Ch ))
70   Ветка препроцессора — #else
71     Возвращает std::toupper<CharT>( Ch, *m_Loc )
```

<a id="sym-1610167"></a>

## boost::algorithm::detail::transform_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 86 · function

```
OutputIteratorT boost::algorithm::detail::transform_range_copy(OutputIteratorT Output,const RangeT & Input,FunctorT Functor)
```

AST · строки 86–96

```
91 Возвращает std::transform( ::boost::begin(Input), ::boost::end(Input), Output, Functor)
```

<a id="sym-1610168"></a>

## boost::algorithm::detail::transform_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 100 · function

```
void boost::algorithm::detail::transform_range(const RangeT & Input,FunctorT Functor)
```

AST · строки 100–109

```
104 Вызывает std::transform( ::boost::begin(Input), ::boost::end(Input), ::boost::begin(Input), Functor)
```

<a id="sym-1610169"></a>

## boost::algorithm::detail::transform_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/case_conv.hpp, строка 112 · function

```
SequenceT boost::algorithm::detail::transform_range_copy(const RangeT & Input,FunctorT Functor)
```

AST · строки 112–123

```
116 Возвращает SequenceT( ::boost::make_transform_iterator( ::boost::begin(Input), Functor), ::boost::make_transform_iterator( ::boost::end(Input), Functor))
```

<a id="sym-1610170"></a>

## boost::algorithm::detail::is_classifiedF::is_classifiedF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 41 · function

```
boost::algorithm::detail::is_classifiedF::is_classifiedF(std::ctype_base::mask Type,std::locale const & Loc=std::locale ())
```

AST · строки 41–42

```
41 Инициализирует — : m_Type(Type), m_Locale(Loc)
42 Пустое тело функции.
```

<a id="sym-1610171"></a>

## boost::algorithm::detail::is_classifiedF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 45 · function

```
bool boost::algorithm::detail::is_classifiedF::operator ()(CharT Ch) const
```

AST · строки 45–48

```
47 Возвращает std::use_facet< std::ctype<CharT> >(m_Locale).is( m_Type, Ch )
```

<a id="sym-1610172"></a>

## boost::algorithm::detail::is_classifiedF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 52 · function

```
bool boost::algorithm::detail::is_classifiedF::operator ()(char const Ch) const
```

AST · строки 52–55

```
54 Возвращает std::use_facet< std::ctype<char> >(m_Locale).is( m_Type, Ch )
```

<a id="sym-1610173"></a>

## boost::algorithm::detail::is_any_ofF::is_any_ofF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 82 · function

```
boost::algorithm::detail::is_any_ofF::is_any_ofF(const RangeT & Range)
```

AST · строки 82–106

```
82 Инициализирует — : m_Size(0)
85 Записывает в m_Storage.m_dynSet значение 0
87 Объявляет — std::size_t Size=::boost::distance(Range);
88 Записывает в m_Size значение Size
89 Объявляет — set_value_type* Storage=0;
91 Если (use_fixed_storage(m_Size))
94   Записывает в Storage значение &m_Storage.m_fixSet[0]
96 Иначе
99   Записывает в m_Storage.m_dynSet значение new set_value_type[m_Size]
100   Записывает в Storage значение m_Storage.m_dynSet
104 Вызывает ::std::copy(::boost::begin(Range), ::boost::end(Range), Storage)
105 Вызывает ::std::sort(Storage, Storage+m_Size)
```

<a id="sym-1610174"></a>

## boost::algorithm::detail::is_any_ofF::is_any_ofF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 109 · function

```
boost::algorithm::detail::is_any_ofF::is_any_ofF(const is_any_ofF & Other)
```

AST · строки 109–132

```
109 Инициализирует — : m_Size(Other.m_Size)
112 Записывает в m_Storage.m_dynSet значение 0
113 Объявляет — const set_value_type* SrcStorage=0;
114 Объявляет — set_value_type* DestStorage=0;
116 Если (use_fixed_storage(m_Size))
119   Записывает в DestStorage значение &m_Storage.m_fixSet[0]
120   Записывает в SrcStorage значение &Other.m_Storage.m_fixSet[0]
122 Иначе
125   Записывает в m_Storage.m_dynSet значение new set_value_type[m_Size]
126   Записывает в DestStorage значение m_Storage.m_dynSet
127   Записывает в SrcStorage значение Other.m_Storage.m_dynSet
131 Вызывает ::std::memcpy(DestStorage, SrcStorage, sizeof(set_value_type)*m_Size)
```

<a id="sym-1610175"></a>

## boost::algorithm::detail::is_any_ofF::~is_any_ofF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 135 · function

```
boost::algorithm::detail::is_any_ofF::~is_any_ofF()
```

AST · строки 135–141

```
137 Если (!use_fixed_storage(m_Size) && m_Storage.m_dynSet!=0)
139   Операция — delete [] m_Storage.m_dynSet
```

<a id="sym-1610176"></a>

## boost::algorithm::detail::is_any_ofF::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 144 · function

```
is_any_ofF & boost::algorithm::detail::is_any_ofF::operator =(const is_any_ofF & Other)
```

Границы Ctags · строки 144–214

```
147 Если (this==&Other)
147   Возвращает *this
150 Объявляет — const set_value_type* SrcStorage;
151 Объявляет — set_value_type* DestStorage;
153 Если (use_fixed_storage(Other.m_Size))
156   Записывает в DestStorage значение &m_Storage.m_fixSet[0]
157   Записывает в SrcStorage значение &Other.m_Storage.m_fixSet[0]
160   Если (!use_fixed_storage(m_Size) && m_Storage.m_dynSet!=0)
162     Операция — delete [] m_Storage.m_dynSet
166   Записывает в m_Size значение Other.m_Size
168 Иначе
171   Записывает в SrcStorage значение Other.m_Storage.m_dynSet
174   Если (use_fixed_storage(m_Size))
177     Объявляет — set_value_type* pTemp=new set_value_type[Other.m_Size];
178     Записывает в DestStorage значение pTemp
179     Записывает в m_Storage.m_dynSet значение pTemp
180     Записывает в m_Size значение Other.m_Size
182   Иначе
185     Если (m_Storage.m_dynSet!=0 && m_Size>=Other.m_Size && m_Size<Other.m_Size*2)
188       Записывает в DestStorage значение m_Storage.m_dynSet
189       Записывает в m_Size значение Other.m_Size
191     Иначе
194       Объявляет — set_value_type* pTemp=new set_value_type[Other.m_Size];
195       Записывает в DestStorage значение pTemp
198       Если (m_Storage.m_dynSet!=0)
200         Операция — delete [] m_Storage.m_dynSet
203       Записывает в m_Storage.m_dynSet значение pTemp
205       Записывает в m_Size значение Other.m_Size
211 Вызывает ::std::memcpy(DestStorage, SrcStorage, sizeof(set_value_type)*m_Size)
213 Возвращает *this
```

<a id="sym-1610177"></a>

## boost::algorithm::detail::is_any_ofF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 218 · function

```
bool boost::algorithm::detail::is_any_ofF::operator ()(Char2T Ch) const
```

AST · строки 218–226

```
220 Объявляет — const set_value_type* Storage= (use_fixed_storage(m_Size)) ? &m_Storage.m_fixSet[0] : m_Storage.m_dynSet;
225 Возвращает ::std::binary_search(Storage, Storage+m_Size, Ch)
```

<a id="sym-1610178"></a>

## boost::algorithm::detail::is_any_ofF::use_fixed_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 229 · function

```
bool boost::algorithm::detail::is_any_ofF::use_fixed_storage(std::size_t size)
```

AST · строки 229–232

```
231 Возвращает size<=sizeof(set_value_type*)*2
```

<a id="sym-1610179"></a>

## boost::algorithm::detail::is_from_rangeF::is_from_rangeF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 262 · function

```
boost::algorithm::detail::is_from_rangeF::is_from_rangeF(CharT From,CharT To)
```

AST · строки 262–262

```
262 Инициализирует — : m_From(From), m_To(To)
262 Пустое тело функции.
```

<a id="sym-1610180"></a>

## boost::algorithm::detail::is_from_rangeF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 266 · function

```
bool boost::algorithm::detail::is_from_rangeF::operator ()(Char2T Ch) const
```

AST · строки 266–269

```
268 Возвращает ( m_From <= Ch ) && ( Ch <= m_To )
```

<a id="sym-1610181"></a>

## boost::algorithm::detail::pred_andF::pred_andF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 287 · function

```
boost::algorithm::detail::pred_andF::pred_andF(Pred1T Pred1,Pred2T Pred2)
```

AST · строки 287–288

```
287 Инициализирует — : m_Pred1(Pred1), m_Pred2(Pred2)
288 Пустое тело функции.
```

<a id="sym-1610182"></a>

## boost::algorithm::detail::pred_andF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 292 · function

```
bool boost::algorithm::detail::pred_andF::operator ()(CharT Ch) const
```

AST · строки 292–295

```
294 Возвращает m_Pred1(Ch) && m_Pred2(Ch)
```

<a id="sym-1610183"></a>

## boost::algorithm::detail::pred_orF::pred_orF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 312 · function

```
boost::algorithm::detail::pred_orF::pred_orF(Pred1T Pred1,Pred2T Pred2)
```

AST · строки 312–313

```
312 Инициализирует — : m_Pred1(Pred1), m_Pred2(Pred2)
313 Пустое тело функции.
```

<a id="sym-1610184"></a>

## boost::algorithm::detail::pred_orF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 317 · function

```
bool boost::algorithm::detail::pred_orF::operator ()(CharT Ch) const
```

AST · строки 317–320

```
319 Возвращает m_Pred1(Ch) || m_Pred2(Ch)
```

<a id="sym-1610185"></a>

## boost::algorithm::detail::pred_notF::pred_notF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 337 · function

```
boost::algorithm::detail::pred_notF::pred_notF(PredT Pred)
```

AST · строки 337–337

```
337 Инициализирует — : m_Pred(Pred)
337 Пустое тело функции.
```

<a id="sym-1610186"></a>

## boost::algorithm::detail::pred_notF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/classification.hpp, строка 341 · function

```
bool boost::algorithm::detail::pred_notF::operator ()(CharT Ch) const
```

AST · строки 341–344

```
343 Возвращает !m_Pred(Ch)
```

<a id="sym-1610187"></a>

## boost::algorithm::detail::find_format_copy_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 33 · function

```
OutputIteratorT boost::algorithm::detail::find_format_copy_impl2(OutputIteratorT Output,const InputT & Input,FormatterT Formatter,const FindResultT & FindResult,const FormatResultT & FormatResult)
```

AST с фрагментами · строки 33–65

```
40 Операция — typedef find_format_store< BOOST_STRING_TYPENAME range_const_iterator<InputT>::type, FormatterT, FormatResultT > store_type;
47 Объявляет — store_type M( FindResult, FormatResult, Formatter );
49 Если ( !M )
52   Записывает в Output значение std::copy( ::boost::begin(Input), ::boost::end(Input), Output )
53   Возвращает Output
57 Записывает в Output значение std::copy( ::boost::begin(Input), ::boost::begin(M), Output )
60 Записывает в Output значение std::copy( ::boost::begin(M.format_result()), ::boost::end(M.format_result()), Output )
62 Записывает в Output значение std::copy( M.end(), ::boost::end(Input), Output )
64 Возвращает Output
```

<a id="sym-1610188"></a>

## boost::algorithm::detail::find_format_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 72 · function

```
OutputIteratorT boost::algorithm::detail::find_format_copy_impl(OutputIteratorT Output,const InputT & Input,FormatterT Formatter,const FindResultT & FindResult)
```

AST · строки 72–88

```
78 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
79   Возвращает ::boost::algorithm::detail::find_format_copy_impl2( Output, Input, Formatter, FindResult, Formatter(FindResult) )
85 Иначе
86   Возвращает std::copy( ::boost::begin(Input), ::boost::end(Input), Output )
```

<a id="sym-1610189"></a>

## boost::algorithm::detail::find_format_copy_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 98 · function

```
InputT boost::algorithm::detail::find_format_copy_impl2(const InputT & Input,FormatterT Formatter,const FindResultT & FindResult,const FormatResultT & FormatResult)
```

AST с фрагментами · строки 98–128

```
104 Операция — typedef find_format_store< BOOST_STRING_TYPENAME range_const_iterator<InputT>::type, FormatterT, FormatResultT > store_type;
111 Объявляет — store_type M( FindResult, FormatResult, Formatter );
113 Если ( !M )
116   Возвращает InputT( Input )
119 Объявляет — InputT Output;
121 Вызывает boost::algorithm::detail::insert( Output, ::boost::end(Output), ::boost::begin(Input), M.begin() )
123 Вызывает boost::algorithm::detail::insert( Output, ::boost::end(Output), M.format_result() )
125 Вызывает boost::algorithm::detail::insert( Output, ::boost::end(Output), M.end(), ::boost::end(Input) )
127 Возвращает Output
```

<a id="sym-1610190"></a>

## boost::algorithm::detail::find_format_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 134 · function

```
InputT boost::algorithm::detail::find_format_copy_impl(const InputT & Input,FormatterT Formatter,const FindResultT & FindResult)
```

AST · строки 134–148

```
139 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
140   Возвращает ::boost::algorithm::detail::find_format_copy_impl2( Input, Formatter, FindResult, Formatter(FindResult) )
145 Иначе
146   Возвращает Input
```

<a id="sym-1610191"></a>

## boost::algorithm::detail::find_format_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 157 · function

```
void boost::algorithm::detail::find_format_impl2(InputT & Input,FormatterT Formatter,const FindResultT & FindResult,const FormatResultT & FormatResult)
```

AST с фрагментами · строки 157–180

```
163 Операция — typedef find_format_store< BOOST_STRING_TYPENAME range_iterator<InputT>::type, FormatterT, FormatResultT > store_type;
170 Объявляет — store_type M( FindResult, FormatResult, Formatter );
172 Если ( !M )
175   Завершает вызов без значения
179 Вызывает ::boost::algorithm::detail::replace( Input, M.begin(), M.end(), M.format_result() )
```

<a id="sym-1610192"></a>

## boost::algorithm::detail::find_format_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format.hpp, строка 186 · function

```
void boost::algorithm::detail::find_format_impl(InputT & Input,FormatterT Formatter,const FindResultT & FindResult)
```

AST · строки 186–198

```
191 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
192   Вызывает ::boost::algorithm::detail::find_format_impl2( Input, Formatter, FindResult, Formatter(FindResult) )
```

<a id="sym-1610193"></a>

## boost::algorithm::detail::find_format_all_copy_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 36 · function

```
OutputIteratorT boost::algorithm::detail::find_format_all_copy_impl2(OutputIteratorT Output,const InputT & Input,FinderT Finder,FormatterT Formatter,const FindResultT & FindResult,const FormatResultT & FormatResult)
```

AST с фрагментами · строки 36–75

```
44 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<InputT>::type input_iterator_type;
47 Операция — typedef find_format_store< input_iterator_type, FormatterT, FormatResultT > store_type;
53 Объявляет — store_type M( FindResult, FormatResult, Formatter );
56 Объявляет — input_iterator_type LastMatch=::boost::begin(Input);
59 Цикл с условием — while( M )
62   Записывает в Output значение std::copy( LastMatch, M.begin(), Output )
64   Записывает в Output значение std::copy( ::boost::begin(M.format_result()), ::boost::end(M.format_result()), Output )
67   Записывает в LastMatch значение M.end()
68   Записывает в M значение Finder( LastMatch, ::boost::end(Input) )
72 Записывает в Output значение std::copy( LastMatch, ::boost::end(Input), Output )
74 Возвращает Output
```

<a id="sym-1610194"></a>

## boost::algorithm::detail::find_format_all_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 83 · function

```
OutputIteratorT boost::algorithm::detail::find_format_all_copy_impl(OutputIteratorT Output,const InputT & Input,FinderT Finder,FormatterT Formatter,const FindResultT & FindResult)
```

AST · строки 83–101

```
90 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
91   Возвращает ::boost::algorithm::detail::find_format_all_copy_impl2( Output, Input, Finder, Formatter, FindResult, Formatter(FindResult) )
98 Иначе
99   Возвращает std::copy( ::boost::begin(Input), ::boost::end(Input), Output )
```

<a id="sym-1610195"></a>

## boost::algorithm::detail::find_format_all_copy_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 111 · function

```
InputT boost::algorithm::detail::find_format_all_copy_impl2(const InputT & Input,FinderT Finder,FormatterT Formatter,const FindResultT & FindResult,const FormatResultT & FormatResult)
```

AST с фрагментами · строки 111–152

```
118 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<InputT>::type input_iterator_type;
121 Операция — typedef find_format_store< input_iterator_type, FormatterT, FormatResultT > store_type;
127 Объявляет — store_type M( FindResult, FormatResult, Formatter );
130 Объявляет — input_iterator_type LastMatch=::boost::begin(Input);
133 Объявляет — InputT Output;
136 Цикл с условием — while( M )
139   Вызывает boost::algorithm::detail::insert( Output, ::boost::end(Output), LastMatch, M.begin() )
141   Вызывает boost::algorithm::detail::insert( Output, ::boost::end(Output), M.format_result() )
144   Записывает в LastMatch значение M.end()
145   Записывает в M значение Finder( LastMatch, ::boost::end(Input) )
149 Вызывает ::boost::algorithm::detail::insert( Output, ::boost::end(Output), LastMatch, ::boost::end(Input) )
151 Возвращает Output
```

<a id="sym-1610196"></a>

## boost::algorithm::detail::find_format_all_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 159 · function

```
InputT boost::algorithm::detail::find_format_all_copy_impl(const InputT & Input,FinderT Finder,FormatterT Formatter,const FindResultT & FindResult)
```

AST · строки 159–175

```
165 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
166   Возвращает ::boost::algorithm::detail::find_format_all_copy_impl2( Input, Finder, Formatter, FindResult, Formatter(FindResult) )
172 Иначе
173   Возвращает Input
```

<a id="sym-1610197"></a>

## boost::algorithm::detail::find_format_all_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 185 · function

```
void boost::algorithm::detail::find_format_all_impl2(InputT & Input,FinderT Finder,FormatterT Formatter,FindResultT FindResult,FormatResultT FormatResult)
```

AST с фрагментами · строки 185–248

```
192 Операция — typedef BOOST_STRING_TYPENAME range_iterator<InputT>::type input_iterator_type;
194 Операция — typedef find_format_store< input_iterator_type, FormatterT, FormatResultT > store_type;
200 Объявляет — store_type M( FindResult, FormatResult, Formatter );
203 Объявляет — std::deque< BOOST_STRING_TYPENAME range_value<InputT>::type> Storage;
207 Объявляет — input_iterator_type InsertIt=::boost::begin(Input);
208 Объявляет — input_iterator_type SearchIt=::boost::begin(Input);
210 Цикл с условием — while( M )
213   Записывает в InsertIt значение process_segment( Storage, Input, InsertIt, SearchIt, M.begin() )
221   Записывает в SearchIt значение M.end()
224   Вызывает ::boost::algorithm::detail::copy_to_storage( Storage, M.format_result() )
227   Записывает в M значение Finder( SearchIt, ::boost::end(Input) )
231 Записывает в InsertIt значение ::boost::algorithm::detail::process_segment( Storage, Input, InsertIt, SearchIt, ::boost::end(Input) )
238 Если ( Storage.empty() )
241   Вызывает ::boost::algorithm::detail::erase( Input, InsertIt, ::boost::end(Input) )
243 Иначе
246   Вызывает ::boost::algorithm::detail::insert( Input, ::boost::end(Input), Storage.begin(), Storage.end() )
```

<a id="sym-1610198"></a>

## boost::algorithm::detail::find_format_all_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_all.hpp, строка 255 · function

```
void boost::algorithm::detail::find_format_all_impl(InputT & Input,FinderT Finder,FormatterT Formatter,FindResultT FindResult)
```

AST · строки 255–269

```
261 Если ( ::boost::algorithm::detail::check_find_result(Input, FindResult) )
262   Вызывает ::boost::algorithm::detail::find_format_all_impl2( Input, Finder, Formatter, FindResult, Formatter(FindResult) )
```

<a id="sym-1610199"></a>

## boost::algorithm::detail::find_format_store::find_format_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_store.hpp, строка 42 · function

```
boost::algorithm::detail::find_format_store::find_format_store(const base_type & FindResult,const format_result_type & FormatResult,const formatter_type & Formatter)
```

AST · строки 42–48

```
45 Инициализирует — : base_type(FindResult), m_FormatResult(FormatResult), m_Formatter(Formatter)
48 Пустое тело функции.
```

<a id="sym-1610200"></a>

## boost::algorithm::detail::find_format_store::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_store.hpp, строка 52 · function

```
find_format_store & boost::algorithm::detail::find_format_store::operator =(FindResultT FindResult)
```

Границы Ctags · строки 52–60

```
54 Вызывает iterator_range<ForwardIteratorT>::operator=(FindResult)
55 Если ( !this->empty() )
56   Записывает в m_FormatResult значение m_Formatter(FindResult)
59 Возвращает *this
```

<a id="sym-1610201"></a>

## boost::algorithm::detail::find_format_store::format_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_store.hpp, строка 63 · function

```
const format_result_type & boost::algorithm::detail::find_format_store::format_result()
```

Границы Ctags · строки 63–66

```
65 Возвращает m_FormatResult
```

<a id="sym-1610202"></a>

## boost::algorithm::detail::check_find_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_format_store.hpp, строка 74 · function

```
bool boost::algorithm::detail::check_find_result(InputT &,FindResultT & FindResult)
```

AST с фрагментами · строки 74–80

```
76 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<InputT>::type input_iterator_type;
78 Объявляет — iterator_range<input_iterator_type> ResultRange(FindResult);
79 Возвращает !ResultRange.empty()
```

<a id="sym-1610203"></a>

## boost::algorithm::detail::find_iterator_base::find_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_iterator.hpp, строка 43 · function

```
boost::algorithm::detail::find_iterator_base::find_iterator_base()
```

AST · строки 43–59

```
58 Инициализирует — : m_Finder(Finder)
59 Пустое тело функции.
```

<a id="sym-1610204"></a>

## boost::algorithm::detail::find_iterator_base::~find_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_iterator.hpp, строка 62 · function

```
boost::algorithm::detail::find_iterator_base::~find_iterator_base()
```

Границы Ctags · строки 62–77

```
69 Если (!m_Finder.empty())
71   Возвращает m_Finder(Begin,End)
73 Иначе
75   Возвращает match_type(End,End)
```

<a id="sym-1610205"></a>

## boost::algorithm::detail::find_iterator_base::is_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/find_iterator.hpp, строка 80 · function

```
bool boost::algorithm::detail::find_iterator_base::is_null() const
```

Возвращает результат m_Finder.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает m_Finder.empty()
```

<a id="sym-1610206"></a>

## boost::algorithm::detail::first_finderF::first_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 43 · function

```
boost::algorithm::detail::first_finderF::first_finderF(const SearchT & Search,PredicateT Comp)
```

AST · строки 43–44

```
43 Инициализирует — : m_Search(::boost::begin(Search), ::boost::end(Search)), m_Comp(Comp)
44 Пустое тело функции.
```

<a id="sym-1610207"></a>

## boost::algorithm::detail::first_finderF::first_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 45 · function

```
boost::algorithm::detail::first_finderF::first_finderF(search_iterator_type SearchBegin,search_iterator_type SearchEnd,PredicateT Comp)
```

AST · строки 45–49

```
48 Инициализирует — : m_Search(SearchBegin, SearchEnd), m_Comp(Comp)
49 Пустое тело функции.
```

<a id="sym-1610208"></a>

## boost::algorithm::detail::first_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 54 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::first_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 54–86

```
58 Операция — typedef iterator_range<ForwardIteratorT> result_type;
59 Операция — typedef ForwardIteratorT input_iterator_type;
62 Цикл — for(input_iterator_type OuterIt=Begin; OuterIt!=End; ++OuterIt)
67   Если ( boost::empty(m_Search) )
68     Возвращает result_type( End, End )
70   Объявляет — input_iterator_type InnerIt=OuterIt;
71   Объявляет — search_iterator_type SubstrIt=m_Search.begin();
72   Цикл — for(; InnerIt!=End && SubstrIt!=m_Search.end(); ++InnerIt,++SubstrIt)
76     Если ( !( m_Comp(*InnerIt,*SubstrIt) ) )
77       Выходит из ближайшего цикла или switch — break;
81   Если ( SubstrIt==m_Search.end() )
82     Возвращает result_type( OuterIt, InnerIt )
85 Возвращает result_type( End, End )
```

<a id="sym-1610209"></a>

## boost::algorithm::detail::last_finderF::last_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 110 · function

```
boost::algorithm::detail::last_finderF::last_finderF(const SearchT & Search,PredicateT Comp)
```

AST · строки 110–111

```
110 Инициализирует — : m_Search(::boost::begin(Search), ::boost::end(Search)), m_Comp(Comp)
111 Пустое тело функции.
```

<a id="sym-1610210"></a>

## boost::algorithm::detail::last_finderF::last_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 112 · function

```
boost::algorithm::detail::last_finderF::last_finderF(search_iterator_type SearchBegin,search_iterator_type SearchEnd,PredicateT Comp)
```

AST · строки 112–116

```
115 Инициализирует — : m_Search(SearchBegin, SearchEnd), m_Comp(Comp)
116 Пустое тело функции.
```

<a id="sym-1610211"></a>

## boost::algorithm::detail::last_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 121 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::last_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST с фрагментами · строки 121–134

```
125 Операция — typedef iterator_range<ForwardIteratorT> result_type;
127 Если ( boost::empty(m_Search) )
128   Возвращает result_type( End, End )
130 Операция — typedef BOOST_STRING_TYPENAME std::iterator_traits<ForwardIteratorT>::iterator_category category;
133 Возвращает findit( Begin, End, category() )
```

<a id="sym-1610212"></a>

## boost::algorithm::detail::last_finderF::findit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 140 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::last_finderF::findit(ForwardIteratorT Begin,ForwardIteratorT End,std::forward_iterator_tag) const
```

AST · строки 140–160

```
145 Операция — typedef iterator_range<ForwardIteratorT> result_type;
147 Объявляет — first_finder_type first_finder( m_Search.begin(), m_Search.end(), m_Comp );
150 Объявляет — result_type M=first_finder( Begin, End );
151 Объявляет — result_type Last=M;
153 Цикл с условием — while( M )
155   Записывает в Last значение M
156   Записывает в M значение first_finder( ::boost::end(M), End )
159 Возвращает Last
```

<a id="sym-1610213"></a>

## boost::algorithm::detail::last_finderF::findit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 165 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::last_finderF::findit(ForwardIteratorT Begin,ForwardIteratorT End,std::bidirectional_iterator_tag) const
```

AST · строки 165–195

```
170 Операция — typedef iterator_range<ForwardIteratorT> result_type;
171 Операция — typedef ForwardIteratorT input_iterator_type;
174 Цикл — for(input_iterator_type OuterIt=End; OuterIt!=Begin; )
177   Объявляет — input_iterator_type OuterIt2=--OuterIt;
179   Объявляет — input_iterator_type InnerIt=OuterIt2;
180   Объявляет — search_iterator_type SubstrIt=m_Search.begin();
181   Цикл — for(; InnerIt!=End && SubstrIt!=m_Search.end(); ++InnerIt,++SubstrIt)
185     Если ( !( m_Comp(*InnerIt,*SubstrIt) ) )
186       Выходит из ближайшего цикла или switch — break;
190   Если ( SubstrIt==m_Search.end() )
191     Возвращает result_type( OuterIt2, InnerIt )
194 Возвращает result_type( End, End )
```

<a id="sym-1610214"></a>

## boost::algorithm::detail::nth_finderF::nth_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 222 · function

```
boost::algorithm::detail::nth_finderF::nth_finderF(const SearchT & Search,int Nth,PredicateT Comp)
```

AST · строки 222–228

```
225 Инициализирует — : m_Search(::boost::begin(Search), ::boost::end(Search)), m_Nth(Nth), m_Comp(Comp)
228 Пустое тело функции.
```

<a id="sym-1610215"></a>

## boost::algorithm::detail::nth_finderF::nth_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 229 · function

```
boost::algorithm::detail::nth_finderF::nth_finderF(search_iterator_type SearchBegin,search_iterator_type SearchEnd,int Nth,PredicateT Comp)
```

AST · строки 229–236

```
233 Инициализирует — : m_Search(SearchBegin, SearchEnd), m_Nth(Nth), m_Comp(Comp)
236 Пустое тело функции.
```

<a id="sym-1610216"></a>

## boost::algorithm::detail::nth_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 241 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::nth_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 241–254

```
245 Если (m_Nth>=0)
247   Возвращает find_forward(Begin, End, m_Nth)
249 Иначе
251   Возвращает find_backward(Begin, End, -m_Nth)
```

<a id="sym-1610217"></a>

## boost::algorithm::detail::nth_finderF::find_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 260 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::nth_finderF::find_forward(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N) const
```

AST · строки 260–290

```
265 Операция — typedef iterator_range<ForwardIteratorT> result_type;
268 Если ( boost::empty(m_Search) )
269   Возвращает result_type( End, End )
272 Объявляет — first_finder_type first_finder( m_Search.begin(), m_Search.end(), m_Comp );
275 Объявляет — result_type M( Begin, Begin );
277 Цикл — for( unsigned int n=0; n<=N; ++n )
280   Записывает в M значение first_finder( ::boost::end(M), End )
282   Если ( !M )
285     Возвращает M
289 Возвращает M
```

<a id="sym-1610218"></a>

## boost::algorithm::detail::nth_finderF::find_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 294 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::nth_finderF::find_backward(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N) const
```

AST · строки 294–324

```
299 Операция — typedef iterator_range<ForwardIteratorT> result_type;
302 Если ( boost::empty(m_Search) )
303   Возвращает result_type( End, End )
306 Объявляет — last_finder_type last_finder( m_Search.begin(), m_Search.end(), m_Comp );
309 Объявляет — result_type M( End, End );
311 Цикл — for( unsigned int n=1; n<=N; ++n )
314   Записывает в M значение last_finder( Begin, ::boost::begin(M) )
316   Если ( !M )
319     Возвращает M
323 Возвращает M
```

<a id="sym-1610219"></a>

## boost::algorithm::detail::find_head_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 337 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_head_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N,std::forward_iterator_tag)
```

AST · строки 337–351

```
343 Операция — typedef ForwardIteratorT input_iterator_type;
344 Операция — typedef iterator_range<ForwardIteratorT> result_type;
346 Объявляет — input_iterator_type It=Begin;
347 Цикл — for( unsigned int Index=0; Index<N && It!=End; ++Index,++It )
348   Операция — ;
350 Возвращает result_type( Begin, It )
```

<a id="sym-1610220"></a>

## boost::algorithm::detail::find_head_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 355 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_head_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N,std::random_access_iterator_tag)
```

AST · строки 355–367

```
361 Операция — typedef iterator_range<ForwardIteratorT> result_type;
363 Если ( (End<=Begin) || ( static_cast<unsigned int>(End-Begin) < N ) )
364   Возвращает result_type( Begin, End )
366 Возвращает result_type(Begin,Begin+N)
```

<a id="sym-1610221"></a>

## boost::algorithm::detail::find_head_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 372 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_head_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N)
```

Границы Ctags с фрагментами · строки 372–381

```
377 Операция — typedef BOOST_STRING_TYPENAME std::iterator_traits<ForwardIteratorT>::iterator_category category;
380 Возвращает ::boost::algorithm::detail::find_head_impl( Begin, End, N, category() )
```

<a id="sym-1610222"></a>

## boost::algorithm::detail::find_tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 385 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_tail_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N,std::forward_iterator_tag)
```

AST · строки 385–407

```
391 Операция — typedef ForwardIteratorT input_iterator_type;
392 Операция — typedef iterator_range<ForwardIteratorT> result_type;
394 Объявляет — unsigned int Index=0;
395 Объявляет — input_iterator_type It=Begin;
396 Объявляет — input_iterator_type It2=Begin;
399 Цикл — for( Index=0; Index<N && It2!=End; ++Index,++It2 )
400   Операция — ;
403 Цикл — for(; It2!=End; ++It,++It2 )
404   Операция — ;
406 Возвращает result_type( It, It2 )
```

<a id="sym-1610223"></a>

## boost::algorithm::detail::find_tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 411 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_tail_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N,std::bidirectional_iterator_tag)
```

AST · строки 411–425

```
417 Операция — typedef ForwardIteratorT input_iterator_type;
418 Операция — typedef iterator_range<ForwardIteratorT> result_type;
420 Объявляет — input_iterator_type It=End;
421 Цикл — for( unsigned int Index=0; Index<N && It!=Begin; ++Index,--It )
422   Операция — ;
424 Возвращает result_type( It, End )
```

<a id="sym-1610224"></a>

## boost::algorithm::detail::find_tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 429 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_tail_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N,std::random_access_iterator_tag)
```

AST · строки 429–441

```
435 Операция — typedef iterator_range<ForwardIteratorT> result_type;
437 Если ( (End<=Begin) || ( static_cast<unsigned int>(End-Begin) < N ) )
438   Возвращает result_type( Begin, End )
440 Возвращает result_type( End-N, End )
```

<a id="sym-1610225"></a>

## boost::algorithm::detail::find_tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 446 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::find_tail_impl(ForwardIteratorT Begin,ForwardIteratorT End,unsigned int N)
```

Границы Ctags с фрагментами · строки 446–455

```
451 Операция — typedef BOOST_STRING_TYPENAME std::iterator_traits<ForwardIteratorT>::iterator_category category;
454 Возвращает ::boost::algorithm::detail::find_tail_impl( Begin, End, N, category() )
```

<a id="sym-1610226"></a>

## boost::algorithm::detail::head_finderF::head_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 471 · function

```
boost::algorithm::detail::head_finderF::head_finderF(int N)
```

AST · строки 471–471

```
471 Инициализирует — : m_N(N)
471 Пустое тело функции.
```

<a id="sym-1610227"></a>

## boost::algorithm::detail::head_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 476 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::head_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 476–491

```
480 Если (m_N>=0)
482   Возвращает ::boost::algorithm::detail::find_head_impl( Begin, End, m_N )
484 Иначе
486   Объявляет — iterator_range<ForwardIteratorT> Res= ::boost::algorithm::detail::find_tail_impl( Begin, End, -m_N );
489   Возвращает ::boost::make_iterator_range(Begin, Res.begin())
```

<a id="sym-1610228"></a>

## boost::algorithm::detail::tail_finderF::tail_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 509 · function

```
boost::algorithm::detail::tail_finderF::tail_finderF(int N)
```

AST · строки 509–509

```
509 Инициализирует — : m_N(N)
509 Пустое тело функции.
```

<a id="sym-1610229"></a>

## boost::algorithm::detail::tail_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 514 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::tail_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 514–529

```
518 Если (m_N>=0)
520   Возвращает ::boost::algorithm::detail::find_tail_impl( Begin, End, m_N )
522 Иначе
524   Объявляет — iterator_range<ForwardIteratorT> Res= ::boost::algorithm::detail::find_head_impl( Begin, End, -m_N );
527   Возвращает ::boost::make_iterator_range(Res.end(), End)
```

<a id="sym-1610230"></a>

## boost::algorithm::detail::token_finderF::token_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 551 · function

```
boost::algorithm::detail::token_finderF::token_finderF(PredicateT Pred,token_compress_mode_type eCompress=token_compress_off)
```

AST · строки 551–554

```
553 Инициализирует — : m_Pred(Pred), m_eCompress(eCompress)
554 Пустое тело функции.
```

<a id="sym-1610231"></a>

## boost::algorithm::detail::token_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 559 · function

```
iterator_range<ForwardIteratorT> boost::algorithm::detail::token_finderF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 559–588

```
563 Операция — typedef iterator_range<ForwardIteratorT> result_type;
565 Объявляет — ForwardIteratorT It=std::find_if( Begin, End, m_Pred );
567 Если ( It==End )
569   Возвращает result_type( End, End )
571 Иначе
573   Объявляет — ForwardIteratorT It2=It;
575   Если ( m_eCompress==token_compress_on )
578     Цикл с условием — while( It2!=End && m_Pred(*It2) )
578       Операция — ++It2
580   Иначе
583     Операция — ++It2
586   Возвращает result_type( It, It2 )
```

<a id="sym-1610232"></a>

## boost::algorithm::detail::range_finderF::range_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 609 · function

```
boost::algorithm::detail::range_finderF::range_finderF(input_iterator_type Begin,input_iterator_type End)
```

AST · строки 609–611

```
611 Инициализирует — : m_Range(Begin, End)
611 Пустое тело функции.
```

<a id="sym-1610233"></a>

## boost::algorithm::detail::range_finderF::range_finderF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 613 · function

```
boost::algorithm::detail::range_finderF::range_finderF(const iterator_range<input_iterator_type> & Range)
```

AST · строки 613–614

```
613 Инициализирует — : m_Range(Range)
614 Пустое тело функции.
```

<a id="sym-1610234"></a>

## boost::algorithm::detail::range_finderF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder.hpp, строка 619 · function

```
iterator_range<ForwardIterator2T> boost::algorithm::detail::range_finderF::operator ()(ForwardIterator2T,ForwardIterator2T) const
```

AST с фрагментами · строки 619–628

```
623 Ветка препроцессора — #if BOOST_WORKAROUND( __MWERKS__, <= 0x3003 )
624   Возвращает iterator_range<const ForwardIterator2T>(this->m_Range)
625   Ветка препроцессора — #else
626     Возвращает m_Range
```

<a id="sym-1610235"></a>

## boost::algorithm::detail::regex_search_result::regex_search_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 43 · function

```
boost::algorithm::detail::regex_search_result::regex_search_result(const match_results_type & MatchResults)
```

AST · строки 43–45

```
43 Инициализирует — : base_type( MatchResults[0].first, MatchResults[0].second ), m_MatchResults( MatchResults )
45 Пустое тело функции.
```

<a id="sym-1610236"></a>

## boost::algorithm::detail::regex_search_result::regex_search_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 48 · function

```
boost::algorithm::detail::regex_search_result::regex_search_result(IteratorT End)
```

AST · строки 48–49

```
48 Инициализирует — : base_type( End, End )
49 Пустое тело функции.
```

<a id="sym-1610237"></a>

## boost::algorithm::detail::regex_search_result::regex_search_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 51 · function

```
boost::algorithm::detail::regex_search_result::regex_search_result(const regex_search_result & Other)
```

AST · строки 51–53

```
51 Инициализирует — : base_type( Other.begin(), Other.end() ), m_MatchResults( Other.m_MatchResults )
53 Пустое тело функции.
```

<a id="sym-1610238"></a>

## boost::algorithm::detail::regex_search_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 56 · function

```
regex_search_result & boost::algorithm::detail::regex_search_result::operator =(const regex_search_result & Other)
```

Границы Ctags · строки 56–61

```
58 Вызывает base_type::operator=( Other )
59 Записывает в m_MatchResults значение Other.m_MatchResults
60 Возвращает *this
```

<a id="sym-1610239"></a>

## boost::algorithm::detail::regex_search_result::match_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 64 · function

```
const match_results_type & boost::algorithm::detail::regex_search_result::match_results() const
```

Границы Ctags · строки 64–67

```
66 Возвращает m_MatchResults
```

<a id="sym-1610240"></a>

## boost::algorithm::detail::find_regexF::find_regexF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 85 · function

```
boost::algorithm::detail::find_regexF::find_regexF(regex_reference_type Rx,match_flag_type MatchFlags=match_default)
```

AST · строки 85–86

```
85 Инициализирует — : m_Rx(Rx), m_MatchFlags(MatchFlags)
86 Пустое тело функции.
```

<a id="sym-1610241"></a>

## boost::algorithm::detail::find_regexF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/finder_regex.hpp, строка 91 · function

```
regex_search_result<ForwardIteratorT> boost::algorithm::detail::find_regexF::operator ()(ForwardIteratorT Begin,ForwardIteratorT End) const
```

AST · строки 91–111

```
95 Операция — typedef ForwardIteratorT input_iterator_type;
96 Операция — typedef regex_search_result<ForwardIteratorT> result_type;
99 Объявляет — match_results<input_iterator_type> result;
101 Если ( ::boost::regex_search( Begin, End, result, m_Rx, m_MatchFlags ) )
104   Возвращает result_type( result )
106 Иначе
109   Возвращает result_type( End )
```

<a id="sym-1610242"></a>

## boost::algorithm::detail::const_formatF::const_formatF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 41 · function

```
boost::algorithm::detail::const_formatF::const_formatF(const RangeT & Format)
```

AST · строки 41–42

```
41 Инициализирует — : m_Format(::boost::begin(Format), ::boost::end(Format))
42 Пустое тело функции.
```

<a id="sym-1610243"></a>

## boost::algorithm::detail::const_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 47 · function

```
result_type & boost::algorithm::detail::const_formatF::operator ()(const Range2T &)
```

Границы Ctags · строки 47–50

```
49 Возвращает m_Format
```

<a id="sym-1610244"></a>

## boost::algorithm::detail::const_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 54 · function

```
const result_type & boost::algorithm::detail::const_formatF::operator ()(const Range2T &) const
```

Границы Ctags · строки 54–57

```
56 Возвращает m_Format
```

<a id="sym-1610245"></a>

## boost::algorithm::detail::identity_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 71 · function

```
const RangeT & boost::algorithm::detail::identity_formatF::operator ()(const Range2T & Replace) const
```

Границы Ctags · строки 71–74

```
73 Возвращает RangeT(::boost::begin(Replace), ::boost::end(Replace))
```

<a id="sym-1610246"></a>

## boost::algorithm::detail::empty_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 84 · function

```
empty_container<CharT> boost::algorithm::detail::empty_formatF::operator ()(const ReplaceT &) const
```

AST · строки 84–87

```
86 Возвращает empty_container<CharT>()
```

<a id="sym-1610247"></a>

## boost::algorithm::detail::dissect_formatF::dissect_formatF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 98 · function

```
boost::algorithm::detail::dissect_formatF::dissect_formatF(FinderT Finder)
```

AST · строки 98–99

```
98 Инициализирует — : m_Finder(Finder)
99 Пустое тело функции.
```

<a id="sym-1610248"></a>

## boost::algorithm::detail::dissect_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter.hpp, строка 105 · function

```
iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> boost::algorithm::detail::dissect_formatF::operator ()(const RangeT & Replace) const
```

AST · строки 105–108

```
107 Возвращает m_Finder(::boost::begin(Replace), ::boost::end(Replace))
```

<a id="sym-1610249"></a>

## boost::algorithm::detail::regex_formatF::regex_formatF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter_regex.hpp, строка 35 · function

```
boost::algorithm::detail::regex_formatF::regex_formatF(const StringT & Fmt,match_flag_type Flags=format_default)
```

AST · строки 35–36

```
35 Инициализирует — : m_Fmt(Fmt), m_Flags( Flags )
36 Пустое тело функции.
```

<a id="sym-1610250"></a>

## boost::algorithm::detail::regex_formatF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/formatter_regex.hpp, строка 39 · function

```
result_type boost::algorithm::detail::regex_formatF::operator ()(const regex_search_result<InputIteratorT> & Replace) const
```

AST · строки 39–50

```
42 Если ( Replace.empty() )
44   Возвращает result_type()
46 Иначе
48   Возвращает Replace.match_results().format( m_Fmt, m_Flags )
```

<a id="sym-1610251"></a>

## boost::algorithm::detail::ends_with_iter_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/predicate.hpp, строка 27 · function

```
bool boost::algorithm::detail::ends_with_iter_select(ForwardIterator1T Begin,ForwardIterator1T End,ForwardIterator2T SubBegin,ForwardIterator2T SubEnd,PredicateT Comp,std::bidirectional_iterator_tag)
```

AST · строки 27–44

```
35 Объявляет — ForwardIterator1T it=End;
36 Объявляет — ForwardIterator2T pit=SubEnd;
37 Цикл — for(;it!=Begin && pit!=SubBegin;)
39   Если ( !(Comp(*(--it),*(--pit))) )
40     Возвращает false
43 Возвращает pit==SubBegin
```

<a id="sym-1610252"></a>

## boost::algorithm::detail::ends_with_iter_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/predicate.hpp, строка 50 · function

```
bool boost::algorithm::detail::ends_with_iter_select(ForwardIterator1T Begin,ForwardIterator1T End,ForwardIterator2T SubBegin,ForwardIterator2T SubEnd,PredicateT Comp,std::forward_iterator_tag)
```

AST · строки 50–70

```
58 Если ( SubBegin==SubEnd )
61   Возвращает true
64 Объявляет — iterator_range<ForwardIterator1T> Result =last_finder( ::boost::make_iterator_range(SubBegin, SubEnd), Comp)(Begin, End);
69 Возвращает !Result.empty() && Result.end()==End
```

<a id="sym-1610253"></a>

## boost::algorithm::detail::move_from_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/replace_storage.hpp, строка 27 · function

```
OutputIteratorT boost::algorithm::detail::move_from_storage(StorageT & Storage,OutputIteratorT DestBegin,OutputIteratorT DestEnd)
```

AST · строки 27–42

```
32 Объявляет — OutputIteratorT OutputIt=DestBegin;
34 Цикл с условием — while( !Storage.empty() && OutputIt!=DestEnd )
36   Записывает в *OutputIt значение Storage.front()
37   Вызывает Storage.pop_front()
38   Операция — ++OutputIt
41 Возвращает OutputIt
```

<a id="sym-1610254"></a>

## boost::algorithm::detail::copy_to_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/replace_storage.hpp, строка 45 · function

```
void boost::algorithm::detail::copy_to_storage(StorageT & Storage,const WhatT & What)
```

AST · строки 45–50

```
49 Вызывает Storage.insert( Storage.end(), ::boost::begin(What), ::boost::end(What) )
```

<a id="sym-1610255"></a>

## boost::algorithm::detail::process_segment_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/replace_storage.hpp, строка 63 · function

```
ForwardIteratorT boost::algorithm::detail::process_segment_helper::operator ()(StorageT & Storage,InputT &,ForwardIteratorT InsertIt,ForwardIteratorT SegmentBegin,ForwardIteratorT SegmentEnd)
```

AST · строки 63–108

```
71 Объявляет — ForwardIteratorT It=::boost::algorithm::detail::move_from_storage( Storage, InsertIt, SegmentBegin );
78 Если ( Storage.empty() )
80   Если ( It==SegmentBegin )
83     Возвращает SegmentEnd
85   Иначе
88     Возвращает std::copy( SegmentBegin, SegmentEnd, It )
91 Иначе
94   Цикл с условием — while( It!=SegmentEnd )
97     Вызывает Storage.push_back( *It )
99     Записывает в *It значение Storage.front()
100     Вызывает Storage.pop_front()
103     Операция — ++It
106   Возвращает It
```

<a id="sym-1610256"></a>

## boost::algorithm::detail::process_segment_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/replace_storage.hpp, строка 119 · function

```
ForwardIteratorT boost::algorithm::detail::process_segment_helper::operator ()(StorageT & Storage,InputT & Input,ForwardIteratorT InsertIt,ForwardIteratorT SegmentBegin,ForwardIteratorT SegmentEnd)
```

AST · строки 119–133

```
128 Вызывает ::boost::algorithm::detail::replace( Input, InsertIt, SegmentBegin, Storage )
130 Вызывает Storage.clear()
132 Возвращает SegmentEnd
```

<a id="sym-1610257"></a>

## boost::algorithm::detail::process_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/replace_storage.hpp, строка 141 · function

```
ForwardIteratorT boost::algorithm::detail::process_segment(StorageT & Storage,InputT & Input,ForwardIteratorT InsertIt,ForwardIteratorT SegmentBegin,ForwardIteratorT SegmentEnd)
```

AST · строки 141–152

```
148 Возвращает process_segment_helper< has_stable_iterators<InputT>::value>()( Storage, Input, InsertIt, SegmentBegin, SegmentEnd )
```

<a id="sym-1610258"></a>

## boost::algorithm::detail::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 29 · function

```
void boost::algorithm::detail::insert(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator At,ForwardIteratorT Begin,ForwardIteratorT End)
```

Передаёт управление Input.insert с аргументами  At, Begin, End . Сам вызов записан как отдельная инструкция.

AST · строки 29–36

```
35 Вызывает Input.insert( At, Begin, End )
```

<a id="sym-1610259"></a>

## boost::algorithm::detail::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 39 · function

```
void boost::algorithm::detail::insert(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator At,const InsertT & Insert)
```

AST · строки 39–45

```
44 Вызывает ::boost::algorithm::detail::insert( Input, At, ::boost::begin(Insert), ::boost::end(Insert) )
```

<a id="sym-1610260"></a>

## boost::algorithm::detail::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 54 · function

```
InputT::iterator boost::algorithm::detail::erase(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To)
```

Возвращает результат Input.erase с аргументами  From, To . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–60

```
59 Возвращает Input.erase( From, To )
```

<a id="sym-1610261"></a>

## boost::algorithm::detail::replace_const_time_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 70 · function

```
void boost::algorithm::detail::replace_const_time_helper::operator ()(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,ForwardIteratorT Begin,ForwardIteratorT End)
```

AST с фрагментами · строки 70–98

```
78 Объявляет — ForwardIteratorT InsertIt=Begin;
79 Объявляет — BOOST_STRING_TYPENAME InputT::iterator InputIt=From;
80 Цикл — for(; InsertIt!=End && InputIt!=To; InsertIt++, InputIt++ )
82   Записывает в *InputIt значение *InsertIt
85 Если ( InsertIt!=End )
88   Вызывает Input.insert( InputIt, InsertIt, End )
90 Иначе
92   Если ( InputIt!=To )
95     Вызывает Input.erase( InputIt, To )
```

<a id="sym-1610262"></a>

## boost::algorithm::detail::replace_const_time_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 106 · function

```
void boost::algorithm::detail::replace_const_time_helper::operator ()(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,ForwardIteratorT Begin,ForwardIteratorT End)
```

AST с фрагментами · строки 106–125

```
113 Объявляет — BOOST_STRING_TYPENAME InputT::iterator At=Input.erase( From, To );
114 Если ( Begin!=End )
116   Если (!Input.empty())
118     Вызывает Input.insert( At, Begin, End )
120   Иначе
122     Вызывает Input.insert( Input.begin(), Begin, End )
```

<a id="sym-1610263"></a>

## boost::algorithm::detail::replace_native_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 133 · function

```
void boost::algorithm::detail::replace_native_helper::operator ()(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,ForwardIteratorT Begin,ForwardIteratorT End)
```

AST · строки 133–145

```
140 Вызывает replace_const_time_helper< boost::mpl::and_< has_const_time_insert<InputT>, has_const_time_erase<InputT> >::value >()( Input, From, To, Begin, End )
```

<a id="sym-1610264"></a>

## boost::algorithm::detail::replace_native_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 153 · function

```
void boost::algorithm::detail::replace_native_helper::operator ()(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,ForwardIteratorT Begin,ForwardIteratorT End)
```

Передаёт управление Input.replace с аргументами  From, To, Begin, End . Сам вызов записан как отдельная инструкция.

AST · строки 153–161

```
160 Вызывает Input.replace( From, To, Begin, End )
```

<a id="sym-1610265"></a>

## boost::algorithm::detail::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 167 · function

```
void boost::algorithm::detail::replace(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,ForwardIteratorT Begin,ForwardIteratorT End)
```

AST · строки 167–176

```
174 Вызывает replace_native_helper< has_native_replace<InputT>::value >()( Input, From, To, Begin, End )
```

<a id="sym-1610266"></a>

## boost::algorithm::detail::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/sequence.hpp, строка 179 · function

```
void boost::algorithm::detail::replace(InputT & Input,BOOST_STRING_TYPENAME InputT::iterator From,BOOST_STRING_TYPENAME InputT::iterator To,const InsertT & Insert)
```

AST · строки 179–193

```
185 Если (From!=To)
187   Вызывает ::boost::algorithm::detail::replace( Input, From, To, ::boost::begin(Insert), ::boost::end(Insert) )
189 Иначе
191   Вызывает ::boost::algorithm::detail::insert( Input, From, ::boost::begin(Insert), ::boost::end(Insert) )
```

<a id="sym-1610267"></a>

## boost::algorithm::detail::trim_end_iter_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/trim.hpp, строка 24 · function

```
ForwardIteratorT boost::algorithm::detail::trim_end_iter_select(ForwardIteratorT InBegin,ForwardIteratorT InEnd,PredicateT IsSpace,std::forward_iterator_tag)
```

AST · строки 24–42

```
30 Объявляет — ForwardIteratorT TrimIt=InBegin;
32 Цикл — for( ForwardIteratorT It=InBegin; It!=InEnd; ++It )
34   Если ( !IsSpace(*It) )
36     Записывает в TrimIt значение It
37     Операция — ++TrimIt
41 Возвращает TrimIt
```

<a id="sym-1610268"></a>

## boost::algorithm::detail::trim_end_iter_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/trim.hpp, строка 45 · function

```
ForwardIteratorT boost::algorithm::detail::trim_end_iter_select(ForwardIteratorT InBegin,ForwardIteratorT InEnd,PredicateT IsSpace,std::bidirectional_iterator_tag)
```

AST · строки 45–58

```
51 Цикл — for( ForwardIteratorT It=InEnd; It!=InBegin; )
53   Если ( !IsSpace(*(--It)) )
54     Возвращает ++It
57 Возвращает InBegin
```

<a id="sym-1610269"></a>

## boost::algorithm::detail::trim_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/trim.hpp, строка 61 · function

```
ForwardIteratorT boost::algorithm::detail::trim_begin(ForwardIteratorT InBegin,ForwardIteratorT InEnd,PredicateT IsSpace)
```

AST · строки 61–74

```
66 Объявляет — ForwardIteratorT It=InBegin;
67 Цикл — for(; It!=InEnd; ++It )
69   Если (!IsSpace(*It))
70     Возвращает It
73 Возвращает It
```

<a id="sym-1610270"></a>

## boost::algorithm::detail::trim_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/trim.hpp, строка 78 · function

```
ForwardIteratorT boost::algorithm::detail::trim_end(ForwardIteratorT InBegin,ForwardIteratorT InEnd,PredicateT IsSpace)
```

AST с фрагментами · строки 78–87

```
83 Операция — typedef BOOST_STRING_TYPENAME std::iterator_traits<ForwardIteratorT>::iterator_category category;
86 Возвращает ::boost::algorithm::detail::trim_end_iter_select( InBegin, InEnd, IsSpace, category() )
```

<a id="sym-1610271"></a>

## boost::algorithm::detail::empty_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 45 · function

```
const_iterator boost::algorithm::detail::empty_container::begin() const
```

AST · строки 45–48

```
47 Возвращает reinterpret_cast<const_iterator>(0)
```

<a id="sym-1610272"></a>

## boost::algorithm::detail::empty_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 50 · function

```
const_iterator boost::algorithm::detail::empty_container::end() const
```

AST · строки 50–53

```
52 Возвращает reinterpret_cast<const_iterator>(0)
```

<a id="sym-1610273"></a>

## boost::algorithm::detail::empty_container::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 55 · function

```
bool boost::algorithm::detail::empty_container::empty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-1610274"></a>

## boost::algorithm::detail::empty_container::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 60 · function

```
size_type boost::algorithm::detail::empty_container::size() const
```

AST · строки 60–63

```
62 Возвращает 0
```

<a id="sym-1610275"></a>

## boost::algorithm::detail::bounded_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 70 · function

```
OutputIteratorT boost::algorithm::detail::bounded_copy(InputIteratorT First,InputIteratorT Last,OutputIteratorT DestFirst,OutputIteratorT DestLast)
```

AST · строки 70–84

```
76 Объявляет — InputIteratorT InputIt=First;
77 Объявляет — OutputIteratorT OutputIt=DestFirst;
78 Цикл — for(; InputIt!=Last && OutputIt!=DestLast; InputIt++, OutputIt++ )
80   Записывает в *OutputIt значение *InputIt
83 Возвращает OutputIt
```

<a id="sym-1610276"></a>

## boost::algorithm::detail::copy_iterator_rangeF::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/detail/util.hpp, строка 96 · function

```
SeqT boost::algorithm::detail::copy_iterator_rangeF::operator ()(const iterator_range<IteratorT> & Range) const
```

AST · строки 96–99

```
98 Возвращает copy_range<SeqT>(Range)
```

<a id="sym-1610277"></a>

## boost::algorithm::erase_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 50 · function

```
OutputIteratorT boost::algorithm::erase_range_copy(OutputIteratorT Output,const RangeT & Input,const iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> & SearchRange)
```

AST · строки 50–62

```
57 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610278"></a>

## boost::algorithm::erase_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 69 · function

```
SequenceT boost::algorithm::erase_range_copy(const SequenceT & Input,const iterator_range<BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> & SearchRange)
```

AST · строки 69–79

```
75 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610279"></a>

## boost::algorithm::erase_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 90 · function

```
void boost::algorithm::erase_range(SequenceT & Input,const iterator_range<BOOST_STRING_TYPENAME range_iterator<SequenceT>::type> & SearchRange)
```

AST · строки 90–100

```
96 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610280"></a>

## boost::algorithm::erase_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 122 · function

```
OutputIteratorT boost::algorithm::erase_first_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search)
```

AST · строки 122–132

```
127 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610281"></a>

## boost::algorithm::erase_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 139 · function

```
SequenceT boost::algorithm::erase_first_copy(const SequenceT & Input,const RangeT & Search)
```

AST · строки 139–147

```
143 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610282"></a>

## boost::algorithm::erase_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 158 · function

```
void boost::algorithm::erase_first(SequenceT & Input,const RangeT & Search)
```

AST · строки 158–166

```
162 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610283"></a>

## boost::algorithm::ierase_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 190 · function

```
OutputIteratorT boost::algorithm::ierase_first_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

AST · строки 190–201

```
196 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610284"></a>

## boost::algorithm::ierase_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 208 · function

```
SequenceT boost::algorithm::ierase_first_copy(const SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 208–217

```
213 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610285"></a>

## boost::algorithm::ierase_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 229 · function

```
void boost::algorithm::ierase_first(SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 229–238

```
234 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610286"></a>

## boost::algorithm::erase_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 260 · function

```
OutputIteratorT boost::algorithm::erase_last_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search)
```

AST · строки 260–270

```
265 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610287"></a>

## boost::algorithm::erase_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 277 · function

```
SequenceT boost::algorithm::erase_last_copy(const SequenceT & Input,const RangeT & Search)
```

AST · строки 277–285

```
281 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610288"></a>

## boost::algorithm::erase_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 296 · function

```
void boost::algorithm::erase_last(SequenceT & Input,const RangeT & Search)
```

AST · строки 296–304

```
300 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610289"></a>

## boost::algorithm::ierase_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 328 · function

```
OutputIteratorT boost::algorithm::ierase_last_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

AST · строки 328–339

```
334 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610290"></a>

## boost::algorithm::ierase_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 346 · function

```
SequenceT boost::algorithm::ierase_last_copy(const SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 346–355

```
351 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610291"></a>

## boost::algorithm::ierase_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 367 · function

```
void boost::algorithm::ierase_last(SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 367–376

```
372 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610292"></a>

## boost::algorithm::erase_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 401 · function

```
OutputIteratorT boost::algorithm::erase_nth_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,int Nth)
```

AST · строки 401–412

```
407 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610293"></a>

## boost::algorithm::erase_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 419 · function

```
SequenceT boost::algorithm::erase_nth_copy(const SequenceT & Input,const RangeT & Search,int Nth)
```

AST · строки 419–428

```
424 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610294"></a>

## boost::algorithm::erase_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 441 · function

```
void boost::algorithm::erase_nth(SequenceT & Input,const RangeT & Search,int Nth)
```

AST · строки 441–450

```
446 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610295"></a>

## boost::algorithm::ierase_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 476 · function

```
OutputIteratorT boost::algorithm::ierase_nth_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,int Nth,const std::locale & Loc=std::locale ())
```

AST · строки 476–488

```
483 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610296"></a>

## boost::algorithm::ierase_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 495 · function

```
SequenceT boost::algorithm::ierase_nth_copy(const SequenceT & Input,const RangeT & Search,int Nth,const std::locale & Loc=std::locale ())
```

AST · строки 495–505

```
501 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc)), empty_formatter(Input) )
```

<a id="sym-1610297"></a>

## boost::algorithm::ierase_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 519 · function

```
void boost::algorithm::ierase_nth(SequenceT & Input,const RangeT & Search,int Nth,const std::locale & Loc=std::locale ())
```

AST · строки 519–529

```
525 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610298"></a>

## boost::algorithm::erase_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 553 · function

```
OutputIteratorT boost::algorithm::erase_all_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search)
```

AST · строки 553–563

```
558 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610299"></a>

## boost::algorithm::erase_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 570 · function

```
SequenceT boost::algorithm::erase_all_copy(const SequenceT & Input,const RangeT & Search)
```

AST · строки 570–578

```
574 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610300"></a>

## boost::algorithm::erase_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 589 · function

```
void boost::algorithm::erase_all(SequenceT & Input,const RangeT & Search)
```

AST · строки 589–597

```
593 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610301"></a>

## boost::algorithm::ierase_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 621 · function

```
OutputIteratorT boost::algorithm::ierase_all_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

AST · строки 621–632

```
627 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610302"></a>

## boost::algorithm::ierase_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 639 · function

```
SequenceT boost::algorithm::ierase_all_copy(const SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 639–648

```
644 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610303"></a>

## boost::algorithm::ierase_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 660 · function

```
void boost::algorithm::ierase_all(SequenceT & Input,const RangeT & Search,const std::locale & Loc=std::locale ())
```

AST · строки 660–669

```
665 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::empty_formatter(Input) )
```

<a id="sym-1610304"></a>

## boost::algorithm::erase_head_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 694 · function

```
OutputIteratorT boost::algorithm::erase_head_copy(OutputIteratorT Output,const RangeT & Input,int N)
```

AST · строки 694–704

```
699 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610305"></a>

## boost::algorithm::erase_head_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 711 · function

```
SequenceT boost::algorithm::erase_head_copy(const SequenceT & Input,int N)
```

AST · строки 711–719

```
715 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610306"></a>

## boost::algorithm::erase_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 733 · function

```
void boost::algorithm::erase_head(SequenceT & Input,int N)
```

AST · строки 733–741

```
737 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610307"></a>

## boost::algorithm::erase_tail_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 766 · function

```
OutputIteratorT boost::algorithm::erase_tail_copy(OutputIteratorT Output,const RangeT & Input,int N)
```

AST · строки 766–776

```
771 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610308"></a>

## boost::algorithm::erase_tail_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 783 · function

```
SequenceT boost::algorithm::erase_tail_copy(const SequenceT & Input,int N)
```

AST · строки 783–791

```
787 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610309"></a>

## boost::algorithm::erase_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/erase.hpp, строка 805 · function

```
void boost::algorithm::erase_tail(SequenceT & Input,int N)
```

AST · строки 805–813

```
809 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610310"></a>

## boost::algorithm::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 52 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::find(RangeT & Input,const FinderT & Finder)
```

AST с фрагментами · строки 52–59

```
56 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
58 Возвращает Finder(::boost::begin(lit_input),::boost::end(lit_input))
```

<a id="sym-1610311"></a>

## boost::algorithm::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 80 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::find_first(Range1T & Input,const Range2T & Search)
```

AST · строки 80–85

```
84 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::first_finder(Search))
```

<a id="sym-1610312"></a>

## boost::algorithm::ifind_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 106 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::ifind_first(Range1T & Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

AST · строки 106–112

```
111 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::first_finder(Search,is_iequal(Loc)))
```

<a id="sym-1610313"></a>

## boost::algorithm::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 133 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::find_last(Range1T & Input,const Range2T & Search)
```

AST · строки 133–138

```
137 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::last_finder(Search))
```

<a id="sym-1610314"></a>

## boost::algorithm::ifind_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 159 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::ifind_last(Range1T & Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

AST · строки 159–165

```
164 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)))
```

<a id="sym-1610315"></a>

## boost::algorithm::find_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 187 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::find_nth(Range1T & Input,const Range2T & Search,int Nth)
```

AST · строки 187–193

```
192 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::nth_finder(Search,Nth))
```

<a id="sym-1610316"></a>

## boost::algorithm::ifind_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 217 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<Range1T>::type> boost::algorithm::ifind_nth(Range1T & Input,const Range2T & Search,int Nth,const std::locale & Loc=std::locale ())
```

AST · строки 217–224

```
223 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::nth_finder(Search,Nth,is_iequal(Loc)))
```

<a id="sym-1610317"></a>

## boost::algorithm::find_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 249 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::find_head(RangeT & Input,int N)
```

AST · строки 249–254

```
253 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::head_finder(N))
```

<a id="sym-1610318"></a>

## boost::algorithm::find_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 280 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::find_tail(RangeT & Input,int N)
```

AST · строки 280–285

```
284 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::tail_finder(N))
```

<a id="sym-1610319"></a>

## boost::algorithm::find_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find.hpp, строка 309 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::find_token(RangeT & Input,PredicateT Pred,token_compress_mode_type eCompress=token_compress_off)
```

AST · строки 309–315

```
314 Возвращает ::boost::algorithm::find(Input, ::boost::algorithm::token_finder(Pred, eCompress))
```

<a id="sym-1610320"></a>

## boost::algorithm::find_format_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 57 · function

```
OutputIteratorT boost::algorithm::find_format_copy(OutputIteratorT Output,const RangeT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 57–82

```
64 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> ))
69 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> ))
75 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
77 Возвращает detail::find_format_copy_impl( Output, lit_input, Formatter, Finder( ::boost::begin(lit_input), ::boost::end(lit_input) ) )
```

<a id="sym-1610321"></a>

## boost::algorithm::find_format_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 92 · function

```
SequenceT boost::algorithm::find_format_copy(const SequenceT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 92–113

```
98 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
103 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
109 Возвращает detail::find_format_copy_impl( Input, Formatter, Finder(::boost::begin(Input), ::boost::end(Input)))
```

<a id="sym-1610322"></a>

## boost::algorithm::find_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 128 · function

```
void boost::algorithm::find_format(SequenceT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 128–149

```
134 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
139 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
145 Вызывает detail::find_format_impl( Input, Formatter, Finder(::boost::begin(Input), ::boost::end(Input)))
```

<a id="sym-1610323"></a>

## boost::algorithm::find_format_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 176 · function

```
OutputIteratorT boost::algorithm::find_format_all_copy(OutputIteratorT Output,const RangeT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 176–202

```
183 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> ))
188 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> ))
194 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
196 Возвращает detail::find_format_all_copy_impl( Output, lit_input, Finder, Formatter, Finder(::boost::begin(lit_input), ::boost::end(lit_input)))
```

<a id="sym-1610324"></a>

## boost::algorithm::find_format_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 212 · function

```
SequenceT boost::algorithm::find_format_all_copy(const SequenceT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 212–234

```
218 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
223 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
229 Возвращает detail::find_format_all_copy_impl( Input, Finder, Formatter, Finder( ::boost::begin(Input), ::boost::end(Input) ) )
```

<a id="sym-1610325"></a>

## boost::algorithm::find_format_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_format.hpp, строка 250 · function

```
void boost::algorithm::find_format_all(SequenceT & Input,FinderT Finder,FormatterT Formatter)
```

AST с фрагментами · строки 250–273

```
256 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
261 Вызывает BOOST_CONCEPT_ASSERT(( FormatterConcept< FormatterT, FinderT,BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> ))
267 Вызывает detail::find_format_all_impl( Input, Finder, Formatter, Finder(::boost::begin(Input), ::boost::end(Input)))
```

<a id="sym-1610326"></a>

## boost::algorithm::find_iterator::find_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 77 · function

```
boost::algorithm::find_iterator::find_iterator()
```

AST · строки 77–86

```
83 Инициализирует — : base_type(Other), m_Match(Other.m_Match), m_End(Other.m_End)
86 Пустое тело функции.
```

<a id="sym-1610327"></a>

## boost::algorithm::find_iterator::find_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 106 · function

```
find_iterator & operator=(const find_iterator & Other),{ if (this == &Other) return *this; this->base_type::operator=(Other); m_Match = Other.m_Match; m_End = Other.m_End; return *this; } boost::algorithm::find_iterator::find_iterator(IteratorT Begin,IteratorT End,FinderT Finder)
```

AST · строки 106–115

```
109 Инициализирует — : detail::find_iterator_base<IteratorT>(Finder,0), m_Match(Begin,Begin), m_End(End)
114 Вызывает increment()
```

<a id="sym-1610328"></a>

## boost::algorithm::find_iterator::find_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 123 · function

```
boost::algorithm::find_iterator::find_iterator(RangeT & Col,FinderT Finder)
```

AST с фрагментами · строки 123–133

```
125 Инициализирует — : detail::find_iterator_base<IteratorT>(Finder,0)
128 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_col(::boost::as_literal(Col));
129 Записывает в m_Match значение ::boost::make_iterator_range(::boost::begin(lit_col), ::boost::begin(lit_col))
130 Записывает в m_End значение ::boost::end(lit_col)
132 Вызывает increment()
```

<a id="sym-1610329"></a>

## boost::algorithm::find_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 139 · function

```
const match_type & boost::algorithm::find_iterator::dereference() const
```

Границы Ctags · строки 139–142

```
141 Возвращает m_Match
```

<a id="sym-1610330"></a>

## boost::algorithm::find_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 145 · function

```
void boost::algorithm::find_iterator::increment()
```

AST · строки 145–148

```
147 Записывает в m_Match значение this->do_find(m_Match.end(),m_End)
```

<a id="sym-1610331"></a>

## boost::algorithm::find_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 151 · function

```
bool boost::algorithm::find_iterator::equal(const find_iterator & Other) const
```

AST · строки 151–161

```
153 Объявляет — bool bEof=eof();
154 Объявляет — bool bOtherEof=Other.eof();
156 Возвращает bEof || bOtherEof ? bEof==bOtherEof : ( m_Match==Other.m_Match && m_End==Other.m_End )
```

<a id="sym-1610332"></a>

## boost::algorithm::find_iterator::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 172 · function

```
bool boost::algorithm::find_iterator::eof() const
```

AST · строки 172–180

```
174 Возвращает this->is_null() || ( m_Match.begin() == m_End && m_Match.end() == m_End )
```

<a id="sym-1610333"></a>

## boost::algorithm::make_find_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 195 · function

```
find_iterator<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::make_find_iterator(RangeT & Collection,FinderT Finder)
```

AST с фрагментами · строки 195–201

```
199 Возвращает find_iterator<BOOST_STRING_TYPENAME range_iterator<RangeT>::type>( Collection, Finder)
```

<a id="sym-1610334"></a>

## boost::algorithm::split_iterator::split_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 245 · function

```
boost::algorithm::split_iterator::split_iterator()
```

AST · строки 245–249

```
245 Инициализирует — : m_Next(), m_End(), m_bEof(true)
249 Пустое тело функции.
```

<a id="sym-1610335"></a>

## boost::algorithm::split_iterator::split_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 255 · function

```
boost::algorithm::split_iterator::split_iterator(const split_iterator & Other)
```

AST · строки 255–261

```
255 Инициализирует — : base_type(Other), m_Match(Other.m_Match), m_Next(Other.m_Next), m_End(Other.m_End), m_bEof(Other.m_bEof)
261 Пустое тело функции.
```

<a id="sym-1610336"></a>

## boost::algorithm::split_iterator::split_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 283 · function

```
split_iterator & operator=(const split_iterator & Other),{ if (this == &Other) return *this; this->base_type::operator=(Other); m_Match = Other.m_Match; m_Next = Other.m_Next; m_End = Other.m_End; m_bEof = Other.m_bEof; return *this; } boost::algorithm::split_iterator::split_iterator(IteratorT Begin,IteratorT End,FinderT Finder)
```

AST · строки 283–298

```
286 Инициализирует — : detail::find_iterator_base<IteratorT>(Finder,0), m_Match(Begin,Begin), m_Next(Begin), m_End(End), m_bEof(false)
294 Если (Begin!=End)
296   Вызывает increment()
```

<a id="sym-1610337"></a>

## boost::algorithm::split_iterator::split_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 305 · function

```
boost::algorithm::split_iterator::split_iterator(RangeT & Col,FinderT Finder)
```

AST с фрагментами · строки 305–321

```
307 Инициализирует — : detail::find_iterator_base<IteratorT>(Finder,0), m_bEof(false)
311 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_col(::boost::as_literal(Col));
312 Записывает в m_Match значение make_iterator_range(::boost::begin(lit_col), ::boost::begin(lit_col))
313 Записывает в m_Next значение ::boost::begin(lit_col)
314 Записывает в m_End значение ::boost::end(lit_col)
317 Если (m_Next!=m_End)
319   Вызывает increment()
```

<a id="sym-1610338"></a>

## boost::algorithm::split_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 328 · function

```
const match_type & boost::algorithm::split_iterator::dereference() const
```

Границы Ctags · строки 328–331

```
330 Возвращает m_Match
```

<a id="sym-1610339"></a>

## boost::algorithm::split_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 334 · function

```
void boost::algorithm::split_iterator::increment()
```

AST · строки 334–349

```
336 Объявляет — match_type FindMatch=this->do_find( m_Next, m_End );
338 Если (FindMatch.begin()==m_End && FindMatch.end()==m_End)
340   Если (m_Match.end()==m_End)
343     Записывает в m_bEof значение true
347 Записывает в m_Match значение match_type( m_Next, FindMatch.begin() )
348 Записывает в m_Next значение FindMatch.end()
```

<a id="sym-1610340"></a>

## boost::algorithm::split_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 352 · function

```
bool boost::algorithm::split_iterator::equal(const split_iterator & Other) const
```

AST · строки 352–363

```
354 Объявляет — bool bEof=eof();
355 Объявляет — bool bOtherEof=Other.eof();
357 Возвращает bEof || bOtherEof ? bEof==bOtherEof : ( m_Match==Other.m_Match && m_Next==Other.m_Next && m_End==Other.m_End )
```

<a id="sym-1610341"></a>

## boost::algorithm::split_iterator::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 374 · function

```
bool boost::algorithm::split_iterator::eof() const
```

AST · строки 374–377

```
376 Возвращает this->is_null() || m_bEof
```

<a id="sym-1610342"></a>

## boost::algorithm::make_split_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/find_iterator.hpp, строка 394 · function

```
split_iterator<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::make_split_iterator(RangeT & Collection,FinderT Finder)
```

AST с фрагментами · строки 394–400

```
398 Возвращает split_iterator<BOOST_STRING_TYPENAME range_iterator<RangeT>::type>( Collection, Finder)
```

<a id="sym-1610343"></a>

## boost::algorithm::first_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 52 · function

```
detail::first_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,is_equal> boost::algorithm::first_finder(const RangeT & Search)
```

AST с фрагментами · строки 52–59

```
54 Возвращает detail::first_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, is_equal>( ::boost::as_literal(Search), is_equal() )
```

<a id="sym-1610344"></a>

## boost::algorithm::first_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 69 · function

```
detail::first_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,PredicateT> boost::algorithm::first_finder(const RangeT & Search,PredicateT Comp)
```

AST с фрагментами · строки 69–77

```
72 Возвращает detail::first_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, PredicateT>( ::boost::as_literal(Search), Comp )
```

<a id="sym-1610345"></a>

## boost::algorithm::last_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 92 · function

```
detail::last_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,is_equal> boost::algorithm::last_finder(const RangeT & Search)
```

AST с фрагментами · строки 92–99

```
94 Возвращает detail::last_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, is_equal>( ::boost::as_literal(Search), is_equal() )
```

<a id="sym-1610346"></a>

## boost::algorithm::last_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 108 · function

```
detail::last_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,PredicateT> boost::algorithm::last_finder(const RangeT & Search,PredicateT Comp)
```

AST с фрагментами · строки 108–115

```
110 Возвращает detail::last_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, PredicateT>( ::boost::as_literal(Search), Comp )
```

<a id="sym-1610347"></a>

## boost::algorithm::nth_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 131 · function

```
detail::nth_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,is_equal> boost::algorithm::nth_finder(const RangeT & Search,int Nth)
```

AST с фрагментами · строки 131–140

```
135 Возвращает detail::nth_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, is_equal>( ::boost::as_literal(Search), Nth, is_equal() )
```

<a id="sym-1610348"></a>

## boost::algorithm::nth_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 149 · function

```
detail::nth_finderF<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type,PredicateT> boost::algorithm::nth_finder(const RangeT & Search,int Nth,PredicateT Comp)
```

AST с фрагментами · строки 149–159

```
154 Возвращает detail::nth_finderF< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type, PredicateT>( ::boost::as_literal(Search), Nth, Comp )
```

<a id="sym-1610349"></a>

## boost::algorithm::head_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 173 · function

```
detail::head_finderF boost::algorithm::head_finder(int N)
```

Возвращает результат detail::head_finderF с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает detail::head_finderF(N)
```

<a id="sym-1610350"></a>

## boost::algorithm::tail_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 190 · function

```
detail::tail_finderF boost::algorithm::tail_finder(int N)
```

Возвращает результат detail::tail_finderF с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает detail::tail_finderF(N)
```

<a id="sym-1610351"></a>

## boost::algorithm::token_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 215 · function

```
detail::token_finderF<PredicateT> boost::algorithm::token_finder(PredicateT Pred,token_compress_mode_type eCompress=token_compress_off)
```

AST · строки 215–220

```
219 Возвращает detail::token_finderF<PredicateT>( Pred, eCompress )
```

<a id="sym-1610352"></a>

## boost::algorithm::range_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 234 · function

```
detail::range_finderF<ForwardIteratorT> boost::algorithm::range_finder(ForwardIteratorT Begin,ForwardIteratorT End)
```

AST · строки 234–239

```
238 Возвращает detail::range_finderF<ForwardIteratorT>( Begin, End )
```

<a id="sym-1610353"></a>

## boost::algorithm::range_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/finder.hpp, строка 247 · function

```
detail::range_finderF<ForwardIteratorT> boost::algorithm::range_finder(iterator_range<ForwardIteratorT> Range)
```

AST · строки 247–250

```
249 Возвращает detail::range_finderF<ForwardIteratorT>( Range )
```

<a id="sym-1610354"></a>

## boost::algorithm::const_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/formatter.hpp, строка 48 · function

```
detail::const_formatF<iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type>> boost::algorithm::const_formatter(const RangeT & Format)
```

AST с фрагментами · строки 48–53

```
50 Возвращает detail::const_formatF< iterator_range< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> >(::boost::as_literal(Format))
```

<a id="sym-1610355"></a>

## boost::algorithm::identity_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/formatter.hpp, строка 66 · function

```
detail::identity_formatF<iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type>> boost::algorithm::identity_formatter()
```

AST с фрагментами · строки 66–71

```
68 Возвращает detail::identity_formatF< iterator_range< BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> >()
```

<a id="sym-1610356"></a>

## boost::algorithm::empty_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/formatter.hpp, строка 85 · function

```
detail::empty_formatF<BOOST_STRING_TYPENAME range_value<RangeT>::type> boost::algorithm::empty_formatter(const RangeT &)
```

AST с фрагментами · строки 85–89

```
87 Возвращает detail::empty_formatF< BOOST_STRING_TYPENAME range_value<RangeT>::type>()
```

<a id="sym-1610357"></a>

## boost::algorithm::dissect_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/formatter.hpp, строка 102 · function

```
detail::dissect_formatF<FinderT> boost::algorithm::dissect_formatter(const FinderT & Finder)
```

AST · строки 102–105

```
104 Возвращает detail::dissect_formatF<FinderT>(Finder)
```

<a id="sym-1610358"></a>

## boost::algorithm::iter_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/iter_find.hpp, строка 72 · function

```
SequenceSequenceT & boost::algorithm::iter_find(SequenceSequenceT & Result,RangeT && Input,FinderT Finder)
```

Границы Ctags с фрагментами · строки 72–116

```
81 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept< FinderT, BOOST_STRING_TYPENAME range_iterator<RangeT>::type> ))
87 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
89 Операция — typedef BOOST_STRING_TYPENAME range_iterator<RangeT>::type input_iterator_type;
91 Операция — typedef find_iterator<input_iterator_type> find_iterator_type;
92 Операция — typedef detail::copy_iterator_rangeF< BOOST_STRING_TYPENAME range_value<SequenceSequenceT>::type, input_iterator_type> copy_range_type;
97 Объявляет — input_iterator_type InputEnd=::boost::end(lit_input);
99 Операция — typedef transform_iterator<copy_range_type, find_iterator_type> transform_iter_type;
102 Объявляет — transform_iter_type itBegin= ::boost::make_transform_iterator( find_iterator_type( ::boost::begin(lit_input), InputEnd, Finder ), copy_range_type());
107 Объявляет — transform_iter_type itEnd= ::boost::make_transform_iterator( find_iterator_type(), copy_range_type());
112 Объявляет — SequenceSequenceT Tmp(itBegin, itEnd);
114 Вызывает Result.swap(Tmp)
115 Возвращает Result
```

<a id="sym-1610359"></a>

## boost::algorithm::iter_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/iter_find.hpp, строка 147 · function

```
SequenceSequenceT & boost::algorithm::iter_split(SequenceSequenceT & Result,RangeT && Input,FinderT Finder)
```

Границы Ctags с фрагментами · строки 147–190

```
156 Вызывает BOOST_CONCEPT_ASSERT(( FinderConcept<FinderT, BOOST_STRING_TYPENAME range_iterator<RangeT>::type> ))
161 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
163 Операция — typedef BOOST_STRING_TYPENAME range_iterator<RangeT>::type input_iterator_type;
165 Операция — typedef split_iterator<input_iterator_type> find_iterator_type;
166 Операция — typedef detail::copy_iterator_rangeF< BOOST_STRING_TYPENAME range_value<SequenceSequenceT>::type, input_iterator_type> copy_range_type;
171 Объявляет — input_iterator_type InputEnd=::boost::end(lit_input);
173 Операция — typedef transform_iterator<copy_range_type, find_iterator_type> transform_iter_type;
176 Объявляет — transform_iter_type itBegin= ::boost::make_transform_iterator( find_iterator_type( ::boost::begin(lit_input), InputEnd, Finder ), copy_range_type() );
181 Объявляет — transform_iter_type itEnd= ::boost::make_transform_iterator( find_iterator_type(), copy_range_type() );
186 Объявляет — SequenceSequenceT Tmp(itBegin, itEnd);
188 Вызывает Result.swap(Tmp)
189 Возвращает Result
```

<a id="sym-1610360"></a>

## boost::algorithm::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/join.hpp, строка 46 · function

```
range_value<SequenceSequenceT>::type boost::algorithm::join(const SequenceSequenceT & Input,const Range1T & Separator)
```

AST · строки 46–77

```
51 Операция — typedef typename range_value<SequenceSequenceT>::type ResultT;
52 Операция — typedef typename range_const_iterator<SequenceSequenceT>::type InputIteratorT;
55 Объявляет — InputIteratorT itBegin=::boost::begin(Input);
56 Объявляет — InputIteratorT itEnd=::boost::end(Input);
59 Объявляет — ResultT Result;
62 Если (itBegin!=itEnd)
64   Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
65   Операция — ++itBegin
68 Цикл — for(;itBegin!=itEnd; ++itBegin)
71   Вызывает detail::insert(Result, ::boost::end(Result), ::boost::as_literal(Separator))
73   Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
76 Возвращает Result
```

<a id="sym-1610361"></a>

## boost::algorithm::join_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/join.hpp, строка 96 · function

```
range_value<SequenceSequenceT>::type boost::algorithm::join_if(const SequenceSequenceT & Input,const Range1T & Separator,PredicateT Pred)
```

AST · строки 96–133

```
102 Операция — typedef typename range_value<SequenceSequenceT>::type ResultT;
103 Операция — typedef typename range_const_iterator<SequenceSequenceT>::type InputIteratorT;
106 Объявляет — InputIteratorT itBegin=::boost::begin(Input);
107 Объявляет — InputIteratorT itEnd=::boost::end(Input);
110 Объявляет — ResultT Result;
113 Цикл с условием — while(itBegin!=itEnd && !Pred(*itBegin))
113   Операция — ++itBegin
115 Если (itBegin!=itEnd)
117   Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
118   Операция — ++itBegin
121 Цикл — for(;itBegin!=itEnd; ++itBegin)
123   Если (Pred(*itBegin))
126     Вызывает detail::insert(Result, ::boost::end(Result), ::boost::as_literal(Separator))
128     Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
132 Возвращает Result
```

<a id="sym-1610362"></a>

## boost::algorithm::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 58 · function

```
bool boost::algorithm::starts_with(const Range1T & Input,const Range2T & Test,PredicateT Comp)
```

AST с фрагментами · строки 58–85

```
63 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> lit_input(::boost::as_literal(Input));
64 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type> lit_test(::boost::as_literal(Test));
66 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type Iterator1T;
68 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type Iterator2T;
71 Объявляет — Iterator1T InputEnd=::boost::end(lit_input);
72 Объявляет — Iterator2T TestEnd=::boost::end(lit_test);
74 Объявляет — Iterator1T it=::boost::begin(lit_input);
75 Объявляет — Iterator2T pit=::boost::begin(lit_test);
76 Цикл — for(; it!=InputEnd && pit!=TestEnd; ++it,++pit)
80   Если ( !(Comp(*it,*pit)) )
81     Возвращает false
84 Возвращает pit==TestEnd
```

<a id="sym-1610363"></a>

## boost::algorithm::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 92 · function

```
bool boost::algorithm::starts_with(const Range1T & Input,const Range2T & Test)
```

AST · строки 92–97

```
96 Возвращает ::boost::algorithm::starts_with(Input, Test, is_equal())
```

<a id="sym-1610364"></a>

## boost::algorithm::istarts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 113 · function

```
bool boost::algorithm::istarts_with(const Range1T & Input,const Range2T & Test,const std::locale & Loc=std::locale ())
```

AST · строки 113–119

```
118 Возвращает ::boost::algorithm::starts_with(Input, Test, is_iequal(Loc))
```

<a id="sym-1610365"></a>

## boost::algorithm::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 140 · function

```
bool boost::algorithm::ends_with(const Range1T & Input,const Range2T & Test,PredicateT Comp)
```

AST с фрагментами · строки 140–161

```
145 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> lit_input(::boost::as_literal(Input));
146 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type> lit_test(::boost::as_literal(Test));
148 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type Iterator1T;
150 Операция — typedef BOOST_STRING_TYPENAME std::iterator_traits<Iterator1T>::iterator_category category;
153 Возвращает detail:: ends_with_iter_select( ::boost::begin(lit_input), ::boost::end(lit_input), ::boost::begin(lit_test), ::boost::end(lit_test), Comp, category())
```

<a id="sym-1610366"></a>

## boost::algorithm::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 169 · function

```
bool boost::algorithm::ends_with(const Range1T & Input,const Range2T & Test)
```

AST · строки 169–174

```
173 Возвращает ::boost::algorithm::ends_with(Input, Test, is_equal())
```

<a id="sym-1610367"></a>

## boost::algorithm::iends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 190 · function

```
bool boost::algorithm::iends_with(const Range1T & Input,const Range2T & Test,const std::locale & Loc=std::locale ())
```

AST · строки 190–196

```
195 Возвращает ::boost::algorithm::ends_with(Input, Test, is_iequal(Loc))
```

<a id="sym-1610368"></a>

## boost::algorithm::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 214 · function

```
bool boost::algorithm::contains(const Range1T & Input,const Range2T & Test,PredicateT Comp)
```

AST с фрагментами · строки 214–231

```
219 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> lit_input(::boost::as_literal(Input));
220 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type> lit_test(::boost::as_literal(Test));
222 Если (::boost::empty(lit_test))
225   Возвращает true
229 Объявляет — bool bResult=(::boost::algorithm::first_finder(lit_test,Comp)(::boost::begin(lit_input), ::boost::end(lit_input)));
230 Возвращает bResult
```

<a id="sym-1610369"></a>

## boost::algorithm::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 238 · function

```
bool boost::algorithm::contains(const Range1T & Input,const Range2T & Test)
```

AST · строки 238–243

```
242 Возвращает ::boost::algorithm::contains(Input, Test, is_equal())
```

<a id="sym-1610370"></a>

## boost::algorithm::icontains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 258 · function

```
bool boost::algorithm::icontains(const Range1T & Input,const Range2T & Test,const std::locale & Loc=std::locale ())
```

AST · строки 258–264

```
263 Возвращает ::boost::algorithm::contains(Input, Test, is_iequal(Loc))
```

<a id="sym-1610371"></a>

## boost::algorithm::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 285 · function

```
bool boost::algorithm::equals(const Range1T & Input,const Range2T & Test,PredicateT Comp)
```

AST с фрагментами · строки 285–312

```
290 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> lit_input(::boost::as_literal(Input));
291 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type> lit_test(::boost::as_literal(Test));
293 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type Iterator1T;
295 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type Iterator2T;
298 Объявляет — Iterator1T InputEnd=::boost::end(lit_input);
299 Объявляет — Iterator2T TestEnd=::boost::end(lit_test);
301 Объявляет — Iterator1T it=::boost::begin(lit_input);
302 Объявляет — Iterator2T pit=::boost::begin(lit_test);
303 Цикл — for(; it!=InputEnd && pit!=TestEnd; ++it,++pit)
307   Если ( !(Comp(*it,*pit)) )
308     Возвращает false
311 Возвращает (pit==TestEnd) && (it==InputEnd)
```

<a id="sym-1610372"></a>

## boost::algorithm::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 319 · function

```
bool boost::algorithm::equals(const Range1T & Input,const Range2T & Test)
```

AST · строки 319–324

```
323 Возвращает ::boost::algorithm::equals(Input, Test, is_equal())
```

<a id="sym-1610373"></a>

## boost::algorithm::iequals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 342 · function

```
bool boost::algorithm::iequals(const Range1T & Input,const Range2T & Test,const std::locale & Loc=std::locale ())
```

AST · строки 342–348

```
347 Возвращает ::boost::algorithm::equals(Input, Test, is_iequal(Loc))
```

<a id="sym-1610374"></a>

## boost::algorithm::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 371 · function

```
bool boost::algorithm::lexicographical_compare(const Range1T & Arg1,const Range2T & Arg2,PredicateT Pred)
```

AST с фрагментами · строки 371–385

```
376 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> lit_arg1(::boost::as_literal(Arg1));
377 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range2T>::type> lit_arg2(::boost::as_literal(Arg2));
379 Возвращает std::lexicographical_compare( ::boost::begin(lit_arg1), ::boost::end(lit_arg1), ::boost::begin(lit_arg2), ::boost::end(lit_arg2), Pred)
```

<a id="sym-1610375"></a>

## boost::algorithm::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 392 · function

```
bool boost::algorithm::lexicographical_compare(const Range1T & Arg1,const Range2T & Arg2)
```

AST · строки 392–397

```
396 Возвращает ::boost::algorithm::lexicographical_compare(Arg1, Arg2, is_less())
```

<a id="sym-1610376"></a>

## boost::algorithm::ilexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 416 · function

```
bool boost::algorithm::ilexicographical_compare(const Range1T & Arg1,const Range2T & Arg2,const std::locale & Loc=std::locale ())
```

AST · строки 416–422

```
421 Возвращает ::boost::algorithm::lexicographical_compare(Arg1, Arg2, is_iless(Loc))
```

<a id="sym-1610377"></a>

## boost::algorithm::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/predicate.hpp, строка 439 · function

```
bool boost::algorithm::all(const RangeT & Input,PredicateT Pred)
```

AST с фрагментами · строки 439–456

```
443 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
445 Операция — typedef BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type Iterator1T;
448 Объявляет — Iterator1T InputEnd=::boost::end(lit_input);
449 Цикл — for( Iterator1T It=::boost::begin(lit_input); It!=InputEnd; ++It)
451   Если (!Pred(*It))
452     Возвращает false
455 Возвращает true
```

<a id="sym-1610378"></a>

## boost::algorithm::find_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 58 · function

```
iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> boost::algorithm::find_regex(RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST с фрагментами · строки 58–67

```
63 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_iterator<RangeT>::type> lit_input(::boost::as_literal(Input));
65 Возвращает ::boost::algorithm::regex_finder(Rx,Flags)( ::boost::begin(lit_input), ::boost::end(lit_input) )
```

<a id="sym-1610379"></a>

## boost::algorithm::replace_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 94 · function

```
OutputIteratorT boost::algorithm::replace_regex_copy(OutputIteratorT Output,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 94–106

```
101 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610380"></a>

## boost::algorithm::replace_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 117 · function

```
SequenceT boost::algorithm::replace_regex_copy(const SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 117–127

```
123 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610381"></a>

## boost::algorithm::replace_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 144 · function

```
void boost::algorithm::replace_regex(SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 144–154

```
150 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610382"></a>

## boost::algorithm::replace_all_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 180 · function

```
OutputIteratorT boost::algorithm::replace_all_regex_copy(OutputIteratorT Output,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 180–192

```
187 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610383"></a>

## boost::algorithm::replace_all_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 203 · function

```
SequenceT boost::algorithm::replace_all_regex_copy(const SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 203–213

```
209 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610384"></a>

## boost::algorithm::replace_all_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 230 · function

```
void boost::algorithm::replace_all_regex(SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,const std::basic_string<CharT,FormatStringTraitsT,FormatStringAllocatorT> & Format,match_flag_type Flags=match_default|format_default)
```

AST · строки 230–240

```
236 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::regex_formatter( Format, Flags ) )
```

<a id="sym-1610385"></a>

## boost::algorithm::erase_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 264 · function

```
OutputIteratorT boost::algorithm::erase_regex_copy(OutputIteratorT Output,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 264–275

```
270 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610386"></a>

## boost::algorithm::erase_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 285 · function

```
SequenceT boost::algorithm::erase_regex_copy(const SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 285–294

```
290 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610387"></a>

## boost::algorithm::erase_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 309 · function

```
void boost::algorithm::erase_regex(SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 309–318

```
314 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610388"></a>

## boost::algorithm::erase_all_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 343 · function

```
OutputIteratorT boost::algorithm::erase_all_regex_copy(OutputIteratorT Output,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 343–354

```
349 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610389"></a>

## boost::algorithm::erase_all_regex_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 364 · function

```
SequenceT boost::algorithm::erase_all_regex_copy(const SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 364–373

```
369 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610390"></a>

## boost::algorithm::erase_all_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 388 · function

```
void boost::algorithm::erase_all_regex(SequenceT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 388–397

```
393 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::regex_finder( Rx, Flags ), ::boost::algorithm::empty_formatter( Input ) )
```

<a id="sym-1610391"></a>

## boost::algorithm::find_all_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 428 · function

```
SequenceSequenceT & boost::algorithm::find_all_regex(SequenceSequenceT & Result,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

Границы Ctags · строки 428–438

```
434 Возвращает ::boost::algorithm::iter_find( Result, Input, ::boost::algorithm::regex_finder(Rx,Flags) )
```

<a id="sym-1610392"></a>

## boost::algorithm::split_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 469 · function

```
SequenceSequenceT & boost::algorithm::split_regex(SequenceSequenceT & Result,const RangeT & Input,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

Границы Ctags · строки 469–479

```
475 Возвращает ::boost::algorithm::iter_split( Result, Input, ::boost::algorithm::regex_finder(Rx,Flags) )
```

<a id="sym-1610393"></a>

## boost::algorithm::join_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 507 · function

```
range_value<SequenceSequenceT>::type boost::algorithm::join_if(const SequenceSequenceT & Input,const Range1T & Separator,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 507–549

```
514 Операция — typedef typename range_value<SequenceSequenceT>::type ResultT;
515 Операция — typedef typename range_const_iterator<SequenceSequenceT>::type InputIteratorT;
518 Объявляет — InputIteratorT itBegin=::boost::begin(Input);
519 Объявляет — InputIteratorT itEnd=::boost::end(Input);
522 Объявляет — ResultT Result;
526 Цикл с условием — while( itBegin!=itEnd && !::boost::regex_match(::boost::begin(*itBegin), ::boost::end(*itBegin), Rx, Flags))
528   Операция — ++itBegin
531 Если (itBegin!=itEnd)
533   Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
534   Операция — ++itBegin
537 Цикл — for(;itBegin!=itEnd; ++itBegin)
539   Если (::boost::regex_match(::boost::begin(*itBegin), ::boost::end(*itBegin), Rx, Flags))
542     Вызывает detail::insert(Result, ::boost::end(Result), ::boost::as_literal(Separator))
544     Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
548 Возвращает Result
```

<a id="sym-1610394"></a>

## boost::algorithm::join_if_regex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex.hpp, строка 575 · function

```
range_value<SequenceSequenceT>::type boost::algorithm::join_if_regex(const SequenceSequenceT & Input,const Range1T & Separator,const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type Flags=match_default)
```

AST · строки 575–617

```
582 Операция — typedef typename range_value<SequenceSequenceT>::type ResultT;
583 Операция — typedef typename range_const_iterator<SequenceSequenceT>::type InputIteratorT;
586 Объявляет — InputIteratorT itBegin=::boost::begin(Input);
587 Объявляет — InputIteratorT itEnd=::boost::end(Input);
590 Объявляет — ResultT Result;
594 Цикл с условием — while( itBegin!=itEnd && !::boost::regex_match(::boost::begin(*itBegin), ::boost::end(*itBegin), Rx, Flags))
596   Операция — ++itBegin
599 Если (itBegin!=itEnd)
601   Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
602   Операция — ++itBegin
605 Цикл — for(;itBegin!=itEnd; ++itBegin)
607   Если (::boost::regex_match(::boost::begin(*itBegin), ::boost::end(*itBegin), Rx, Flags))
610     Вызывает detail::insert(Result, ::boost::end(Result), ::boost::as_literal(Separator))
612     Вызывает detail::insert(Result, ::boost::end(Result), *itBegin)
616 Возвращает Result
```

<a id="sym-1610395"></a>

## boost::algorithm::regex_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex_find_format.hpp, строка 46 · function

```
detail::find_regexF<basic_regex<CharT,RegexTraitsT>> boost::algorithm::regex_finder(const basic_regex<CharT,RegexTraitsT> & Rx,match_flag_type MatchFlags=match_default)
```

AST · строки 46–53

```
50 Возвращает detail:: find_regexF< basic_regex<CharT, RegexTraitsT> >( Rx, MatchFlags )
```

<a id="sym-1610396"></a>

## boost::algorithm::regex_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/regex_find_format.hpp, строка 71 · function

```
detail::regex_formatF<std::basic_string<CharT,TraitsT,AllocT>> boost::algorithm::regex_formatter(const std::basic_string<CharT,TraitsT,AllocT> & Format,match_flag_type Flags=format_default)
```

AST · строки 71–79

```
75 Возвращает detail::regex_formatF< std::basic_string<CharT, TraitsT, AllocT> >( Format, Flags )
```

<a id="sym-1610397"></a>

## boost::algorithm::replace_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 56 · function

```
OutputIteratorT boost::algorithm::replace_range_copy(OutputIteratorT Output,const Range1T & Input,const iterator_range<BOOST_STRING_TYPENAME range_const_iterator<Range1T>::type> & SearchRange,const Range2T & Format)
```

AST · строки 56–69

```
64 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::const_formatter(Format))
```

<a id="sym-1610398"></a>

## boost::algorithm::replace_range_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 76 · function

```
SequenceT boost::algorithm::replace_range_copy(const SequenceT & Input,const iterator_range<BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type> & SearchRange,const RangeT & Format)
```

AST · строки 76–87

```
83 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::const_formatter(Format))
```

<a id="sym-1610399"></a>

## boost::algorithm::replace_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 99 · function

```
void boost::algorithm::replace_range(SequenceT & Input,const iterator_range<BOOST_STRING_TYPENAME range_iterator<SequenceT>::type> & SearchRange,const RangeT & Format)
```

AST · строки 99–110

```
106 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::range_finder(SearchRange), ::boost::algorithm::const_formatter(Format))
```

<a id="sym-1610400"></a>

## boost::algorithm::replace_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 135 · function

```
OutputIteratorT boost::algorithm::replace_first_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format)
```

AST · строки 135–146

```
141 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610401"></a>

## boost::algorithm::replace_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 153 · function

```
SequenceT boost::algorithm::replace_first_copy(const SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 153–162

```
158 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610402"></a>

## boost::algorithm::replace_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 174 · function

```
void boost::algorithm::replace_first(SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 174–183

```
179 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610403"></a>

## boost::algorithm::ireplace_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 210 · function

```
OutputIteratorT boost::algorithm::ireplace_first_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 210–222

```
217 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610404"></a>

## boost::algorithm::ireplace_first_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 229 · function

```
SequenceT boost::algorithm::ireplace_first_copy(const SequenceT & Input,const Range2T & Search,const Range1T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 229–239

```
235 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610405"></a>

## boost::algorithm::ireplace_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 253 · function

```
void boost::algorithm::ireplace_first(SequenceT & Input,const Range1T & Search,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 253–263

```
259 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610406"></a>

## boost::algorithm::replace_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 288 · function

```
OutputIteratorT boost::algorithm::replace_last_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format)
```

AST · строки 288–299

```
294 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610407"></a>

## boost::algorithm::replace_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 306 · function

```
SequenceT boost::algorithm::replace_last_copy(const SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 306–315

```
311 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610408"></a>

## boost::algorithm::replace_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 327 · function

```
void boost::algorithm::replace_last(SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 327–336

```
332 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::last_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610409"></a>

## boost::algorithm::ireplace_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 363 · function

```
OutputIteratorT boost::algorithm::ireplace_last_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 363–375

```
370 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610410"></a>

## boost::algorithm::ireplace_last_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 382 · function

```
SequenceT boost::algorithm::ireplace_last_copy(const SequenceT & Input,const Range1T & Search,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 382–392

```
388 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610411"></a>

## boost::algorithm::ireplace_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 406 · function

```
void boost::algorithm::ireplace_last(SequenceT & Input,const Range1T & Search,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 406–416

```
412 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::last_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610412"></a>

## boost::algorithm::replace_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 443 · function

```
OutputIteratorT boost::algorithm::replace_nth_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,int Nth,const Range3T & Format)
```

AST · строки 443–455

```
450 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610413"></a>

## boost::algorithm::replace_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 462 · function

```
SequenceT boost::algorithm::replace_nth_copy(const SequenceT & Input,const Range1T & Search,int Nth,const Range2T & Format)
```

AST · строки 462–472

```
468 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610414"></a>

## boost::algorithm::replace_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 486 · function

```
void boost::algorithm::replace_nth(SequenceT & Input,const Range1T & Search,int Nth,const Range2T & Format)
```

AST · строки 486–496

```
492 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::nth_finder(Search, Nth), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610415"></a>

## boost::algorithm::ireplace_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 525 · function

```
OutputIteratorT boost::algorithm::ireplace_nth_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,int Nth,const Range3T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 525–538

```
533 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc) ), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610416"></a>

## boost::algorithm::ireplace_nth_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 545 · function

```
SequenceT boost::algorithm::ireplace_nth_copy(const SequenceT & Input,const Range1T & Search,int Nth,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 545–556

```
552 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610417"></a>

## boost::algorithm::ireplace_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 572 · function

```
void boost::algorithm::ireplace_nth(SequenceT & Input,const Range1T & Search,int Nth,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 572–583

```
579 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::nth_finder(Search, Nth, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610418"></a>

## boost::algorithm::replace_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 608 · function

```
OutputIteratorT boost::algorithm::replace_all_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format)
```

AST · строки 608–619

```
614 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610419"></a>

## boost::algorithm::replace_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 626 · function

```
SequenceT boost::algorithm::replace_all_copy(const SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 626–635

```
631 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610420"></a>

## boost::algorithm::replace_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 647 · function

```
void boost::algorithm::replace_all(SequenceT & Input,const Range1T & Search,const Range2T & Format)
```

AST · строки 647–656

```
652 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::first_finder(Search), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610421"></a>

## boost::algorithm::ireplace_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 683 · function

```
OutputIteratorT boost::algorithm::ireplace_all_copy(OutputIteratorT Output,const Range1T & Input,const Range2T & Search,const Range3T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 683–695

```
690 Возвращает ::boost::algorithm::find_format_all_copy( Output, Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610422"></a>

## boost::algorithm::ireplace_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 702 · function

```
SequenceT boost::algorithm::ireplace_all_copy(const SequenceT & Input,const Range1T & Search,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 702–712

```
708 Возвращает ::boost::algorithm::find_format_all_copy( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610423"></a>

## boost::algorithm::ireplace_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 726 · function

```
void boost::algorithm::ireplace_all(SequenceT & Input,const Range1T & Search,const Range2T & Format,const std::locale & Loc=std::locale ())
```

AST · строки 726–736

```
732 Вызывает ::boost::algorithm::find_format_all( Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc)), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610424"></a>

## boost::algorithm::replace_head_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 764 · function

```
OutputIteratorT boost::algorithm::replace_head_copy(OutputIteratorT Output,const Range1T & Input,int N,const Range2T & Format)
```

AST · строки 764–775

```
770 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610425"></a>

## boost::algorithm::replace_head_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 782 · function

```
SequenceT boost::algorithm::replace_head_copy(const SequenceT & Input,int N,const RangeT & Format)
```

AST · строки 782–791

```
787 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610426"></a>

## boost::algorithm::replace_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 807 · function

```
void boost::algorithm::replace_head(SequenceT & Input,int N,const RangeT & Format)
```

AST · строки 807–816

```
812 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::head_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610427"></a>

## boost::algorithm::replace_tail_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 844 · function

```
OutputIteratorT boost::algorithm::replace_tail_copy(OutputIteratorT Output,const Range1T & Input,int N,const Range2T & Format)
```

AST · строки 844–855

```
850 Возвращает ::boost::algorithm::find_format_copy( Output, Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610428"></a>

## boost::algorithm::replace_tail_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 862 · function

```
SequenceT boost::algorithm::replace_tail_copy(const SequenceT & Input,int N,const RangeT & Format)
```

AST · строки 862–871

```
867 Возвращает ::boost::algorithm::find_format_copy( Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610429"></a>

## boost::algorithm::replace_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/replace.hpp, строка 887 · function

```
void boost::algorithm::replace_tail(SequenceT & Input,int N,const RangeT & Format)
```

AST · строки 887–896

```
892 Вызывает ::boost::algorithm::find_format( Input, ::boost::algorithm::tail_finder(N), ::boost::algorithm::const_formatter(Format) )
```

<a id="sym-1610430"></a>

## boost::algorithm::find_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/split.hpp, строка 62 · function

```
SequenceSequenceT & boost::algorithm::find_all(SequenceSequenceT & Result,Range1T && Input,const Range2T & Search)
```

Границы Ctags · строки 62–75

```
71 Возвращает ::boost::algorithm::iter_find( Result, Input, ::boost::algorithm::first_finder(Search) )
```

<a id="sym-1610431"></a>

## boost::algorithm::ifind_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/split.hpp, строка 101 · function

```
SequenceSequenceT & boost::algorithm::ifind_all(SequenceSequenceT & Result,Range1T && Input,const Range2T & Search,const std::locale & Loc=std::locale ())
```

Границы Ctags · строки 101–115

```
111 Возвращает ::boost::algorithm::iter_find( Result, Input, ::boost::algorithm::first_finder(Search, is_iequal(Loc) ) )
```

<a id="sym-1610432"></a>

## boost::algorithm::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/split.hpp, строка 148 · function

```
SequenceSequenceT & boost::algorithm::split(SequenceSequenceT & Result,RangeT && Input,PredicateT Pred,token_compress_mode_type eCompress=token_compress_off)
```

Границы Ctags · строки 148–162

```
158 Возвращает ::boost::algorithm::iter_split( Result, Input, ::boost::algorithm::token_finder( Pred, eCompress ) )
```

<a id="sym-1610433"></a>

## boost::algorithm::trim_left_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 61 · function

```
OutputIteratorT boost::algorithm::trim_left_copy_if(OutputIteratorT Output,const RangeT & Input,PredicateT IsSpace)
```

AST с фрагментами · строки 61–77

```
66 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_range(::boost::as_literal(Input));
68 Вызывает std::copy( ::boost::algorithm::detail::trim_begin( ::boost::begin(lit_range), ::boost::end(lit_range), IsSpace ), ::boost::end(lit_range), Output)
76 Возвращает Output
```

<a id="sym-1610434"></a>

## boost::algorithm::trim_left_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 84 · function

```
SequenceT boost::algorithm::trim_left_copy_if(const SequenceT & Input,PredicateT IsSpace)
```

AST · строки 84–92

```
86 Возвращает SequenceT( ::boost::algorithm::detail::trim_begin( ::boost::begin(Input), ::boost::end(Input), IsSpace ), ::boost::end(Input))
```

<a id="sym-1610435"></a>

## boost::algorithm::trim_left_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 106 · function

```
SequenceT boost::algorithm::trim_left_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 106–112

```
108 Возвращает ::boost::algorithm::trim_left_copy_if( Input, is_space(Loc))
```

<a id="sym-1610436"></a>

## boost::algorithm::trim_left_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 124 · function

```
void boost::algorithm::trim_left_if(SequenceT & Input,PredicateT IsSpace)
```

AST · строки 124–132

```
126 Вызывает Input.erase( ::boost::begin(Input), ::boost::algorithm::detail::trim_begin( ::boost::begin(Input), ::boost::end(Input), IsSpace))
```

<a id="sym-1610437"></a>

## boost::algorithm::trim_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 143 · function

```
void boost::algorithm::trim_left(SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 143–148

```
145 Вызывает ::boost::algorithm::trim_left_if( Input, is_space(Loc))
```

<a id="sym-1610438"></a>

## boost::algorithm::trim_right_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 169 · function

```
OutputIteratorT boost::algorithm::trim_right_copy_if(OutputIteratorT Output,const RangeT & Input,PredicateT IsSpace)
```

AST с фрагментами · строки 169–185

```
174 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_range(::boost::as_literal(Input));
176 Вызывает std::copy( ::boost::begin(lit_range), ::boost::algorithm::detail::trim_end( ::boost::begin(lit_range), ::boost::end(lit_range), IsSpace ), Output )
184 Возвращает Output
```

<a id="sym-1610439"></a>

## boost::algorithm::trim_right_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 192 · function

```
SequenceT boost::algorithm::trim_right_copy_if(const SequenceT & Input,PredicateT IsSpace)
```

AST · строки 192–201

```
194 Возвращает SequenceT( ::boost::begin(Input), ::boost::algorithm::detail::trim_end( ::boost::begin(Input), ::boost::end(Input), IsSpace) )
```

<a id="sym-1610440"></a>

## boost::algorithm::trim_right_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 215 · function

```
SequenceT boost::algorithm::trim_right_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 215–221

```
217 Возвращает ::boost::algorithm::trim_right_copy_if( Input, is_space(Loc))
```

<a id="sym-1610441"></a>

## boost::algorithm::trim_right_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 234 · function

```
void boost::algorithm::trim_right_if(SequenceT & Input,PredicateT IsSpace)
```

AST · строки 234–243

```
236 Вызывает Input.erase( ::boost::algorithm::detail::trim_end( ::boost::begin(Input), ::boost::end(Input), IsSpace ), ::boost::end(Input) )
```

<a id="sym-1610442"></a>

## boost::algorithm::trim_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 255 · function

```
void boost::algorithm::trim_right(SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 255–260

```
257 Вызывает ::boost::algorithm::trim_right_if( Input, is_space(Loc) )
```

<a id="sym-1610443"></a>

## boost::algorithm::trim_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 281 · function

```
OutputIteratorT boost::algorithm::trim_copy_if(OutputIteratorT Output,const RangeT & Input,PredicateT IsSpace)
```

AST с фрагментами · строки 281–303

```
286 Объявляет — iterator_range<BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type> lit_range(::boost::as_literal(Input));
288 Объявляет — BOOST_STRING_TYPENAME range_const_iterator<RangeT>::type TrimEnd= ::boost::algorithm::detail::trim_end( ::boost::begin(lit_range), ::boost::end(lit_range), IsSpace);
295 Вызывает std::copy( detail::trim_begin( ::boost::begin(lit_range), TrimEnd, IsSpace), TrimEnd, Output )
302 Возвращает Output
```

<a id="sym-1610444"></a>

## boost::algorithm::trim_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 310 · function

```
SequenceT boost::algorithm::trim_copy_if(const SequenceT & Input,PredicateT IsSpace)
```

AST с фрагментами · строки 310–326

```
312 Объявляет — BOOST_STRING_TYPENAME range_const_iterator<SequenceT>::type TrimEnd= ::boost::algorithm::detail::trim_end( ::boost::begin(Input), ::boost::end(Input), IsSpace);
319 Возвращает SequenceT( detail::trim_begin( ::boost::begin(Input), TrimEnd, IsSpace), TrimEnd )
```

<a id="sym-1610445"></a>

## boost::algorithm::trim_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 340 · function

```
SequenceT boost::algorithm::trim_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 340–346

```
342 Возвращает ::boost::algorithm::trim_copy_if( Input, is_space(Loc) )
```

<a id="sym-1610446"></a>

## boost::algorithm::trim_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 358 · function

```
void boost::algorithm::trim_if(SequenceT & Input,PredicateT IsSpace)
```

AST · строки 358–362

```
360 Вызывает ::boost::algorithm::trim_right_if( Input, IsSpace )
361 Вызывает ::boost::algorithm::trim_left_if( Input, IsSpace )
```

<a id="sym-1610447"></a>

## boost::algorithm::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim.hpp, строка 373 · function

```
void boost::algorithm::trim(SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 373–378

```
375 Вызывает ::boost::algorithm::trim_if( Input, is_space( Loc ) )
```

<a id="sym-1610448"></a>

## boost::algorithm::trim_all_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 56 · function

```
SequenceT boost::algorithm::trim_all_copy_if(const SequenceT & Input,PredicateT IsSpace)
```

AST · строки 56–63

```
58 Возвращает ::boost::find_format_all_copy( ::boost::trim_copy_if(Input, IsSpace), ::boost::token_finder(IsSpace, ::boost::token_compress_on), ::boost::dissect_formatter(::boost::head_finder(1)))
```

<a id="sym-1610449"></a>

## boost::algorithm::trim_all_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 76 · function

```
void boost::algorithm::trim_all_if(SequenceT & Input,PredicateT IsSpace)
```

AST · строки 76–83

```
78 Вызывает ::boost::trim_if(Input, IsSpace)
79 Вызывает ::boost::find_format_all( Input, ::boost::token_finder(IsSpace, ::boost::token_compress_on), ::boost::dissect_formatter(::boost::head_finder(1)))
```

<a id="sym-1610450"></a>

## boost::algorithm::trim_all_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 97 · function

```
SequenceT boost::algorithm::trim_all_copy(const SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 97–100

```
99 Возвращает trim_all_copy_if(Input, ::boost::is_space(Loc))
```

<a id="sym-1610451"></a>

## boost::algorithm::trim_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 114 · function

```
void boost::algorithm::trim_all(SequenceT & Input,const std::locale & Loc=std::locale ())
```

AST · строки 114–117

```
116 Вызывает trim_all_if(Input, ::boost::is_space(Loc))
```

<a id="sym-1610452"></a>

## boost::algorithm::trim_fill_copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 133 · function

```
SequenceT boost::algorithm::trim_fill_copy_if(const SequenceT & Input,const RangeT & Fill,PredicateT IsSpace)
```

AST · строки 133–140

```
135 Возвращает ::boost::find_format_all_copy( ::boost::trim_copy_if(Input, IsSpace), ::boost::token_finder(IsSpace, ::boost::token_compress_on), ::boost::const_formatter(::boost::as_literal(Fill)))
```

<a id="sym-1610453"></a>

## boost::algorithm::trim_fill_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 155 · function

```
void boost::algorithm::trim_fill_if(SequenceT & Input,const RangeT & Fill,PredicateT IsSpace)
```

AST · строки 155–162

```
157 Вызывает ::boost::trim_if(Input, IsSpace)
158 Вызывает ::boost::find_format_all( Input, ::boost::token_finder(IsSpace, ::boost::token_compress_on), ::boost::const_formatter(::boost::as_literal(Fill)))
```

<a id="sym-1610454"></a>

## boost::algorithm::trim_fill_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 178 · function

```
SequenceT boost::algorithm::trim_fill_copy(const SequenceT & Input,const RangeT & Fill,const std::locale & Loc=std::locale ())
```

AST · строки 178–181

```
180 Возвращает trim_fill_copy_if(Input, Fill, ::boost::is_space(Loc))
```

<a id="sym-1610455"></a>

## boost::algorithm::trim_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/algorithm/string/trim_all.hpp, строка 197 · function

```
void boost::algorithm::trim_fill(SequenceT & Input,const RangeT & Fill,const std::locale & Loc=std::locale ())
```

AST · строки 197–200

```
199 Вызывает trim_fill_if(Input, Fill, ::boost::is_space(Loc))
```

<a id="sym-1610456"></a>

## boost::alignment::align_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/align_down.hpp, строка 19 · function

```
BOOST_CONSTEXPR typename detail::not_pointer<T,T>::type boost::alignment::align_down(T value,std::size_t alignment)
```

AST · строки 19–22

```
21 Возвращает T(value & ~T(alignment - 1))
```

<a id="sym-1610457"></a>

## boost::alignment::align_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/align_up.hpp, строка 19 · function

```
BOOST_CONSTEXPR typename detail::not_pointer<T,T>::type boost::alignment::align_up(T value,std::size_t alignment)
```

AST · строки 19–22

```
21 Возвращает T((value + (T(alignment) - 1)) & ~T(alignment - 1))
```

<a id="sym-1610458"></a>

## boost::alignment::aligned_allocator::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 31 · prototype

```
boost::alignment::aligned_allocator::BOOST_STATIC_ASSERT(detail::is_alignment_constant<Alignment>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1610459"></a>

## boost::alignment::aligned_allocator::aligned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 53 · prototype

```
boost::alignment::aligned_allocator::aligned_allocator()
```

[Разбор связанной реализации](symbols-1611.md#sym-1610460)

<a id="sym-1610460"></a>

## boost::alignment::aligned_allocator::aligned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 55 · function

```
boost::alignment::aligned_allocator::aligned_allocator()
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1610461"></a>

## boost::alignment::aligned_allocator::aligned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 59 · function

```
boost::alignment::aligned_allocator::aligned_allocator(const aligned_allocator<U,Alignment> &)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-1610462"></a>

## boost::alignment::aligned_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 62 · function

```
pointer boost::alignment::aligned_allocator::allocate(size_type size,const_void_pointer=0)
```

AST · строки 62–75

```
63 Операция — enum { m = detail::max_size<Alignment, alignment_of<value_type>::value>::value }
67 Если (size == 0)
68   Возвращает 0
70 Объявляет — void* p = boost::alignment::aligned_alloc(m, sizeof(T) * size);
71 Если (!p)
72   Вызывает detail::throw_exception(std::bad_alloc())
74 Возвращает static_cast<T*>(p)
```

<a id="sym-1610463"></a>

## boost::alignment::aligned_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 77 · function

```
void boost::alignment::aligned_allocator::deallocate(pointer ptr,size_type)
```

Передаёт управление boost::alignment::aligned_free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает boost::alignment::aligned_free(ptr)
```

<a id="sym-1610464"></a>

## boost::alignment::aligned_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 81 · function

```
BOOST_CONSTEXPR size_type boost::alignment::aligned_allocator::max_size() const
```

Границы Ctags · строки 81–83

```
82 Возвращает detail::max_objects<T>::value
```

<a id="sym-1610465"></a>

## boost::alignment::aligned_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 88 · function

```
void boost::alignment::aligned_allocator::construct(U * ptr,Args &&...args)
```

AST · строки 88–90

```
89 Операция — ::new((void*)ptr) U(std::forward<Args>(args)...)
```

<a id="sym-1610466"></a>

## boost::alignment::aligned_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 93 · function

```
void boost::alignment::aligned_allocator::construct(U * ptr,V && value)
```

AST · строки 93–95

```
94 Операция — ::new((void*)ptr) U(std::forward<V>(value))
```

<a id="sym-1610467"></a>

## boost::alignment::aligned_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 99 · function

```
void boost::alignment::aligned_allocator::construct(U * ptr,const V & value)
```

AST · строки 99–101

```
100 Операция — ::new((void*)ptr) U(value)
```

<a id="sym-1610468"></a>

## boost::alignment::aligned_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 104 · function

```
void boost::alignment::aligned_allocator::construct(U * ptr,V & value)
```

AST · строки 104–106

```
105 Операция — ::new((void*)ptr) U(value)
```

<a id="sym-1610469"></a>

## boost::alignment::aligned_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 110 · function

```
void boost::alignment::aligned_allocator::construct(U * ptr)
```

AST · строки 110–112

```
111 Операция — ::new((void*)ptr) U()
```

<a id="sym-1610470"></a>

## boost::alignment::aligned_allocator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 115 · function

```
void boost::alignment::aligned_allocator::destroy(U * ptr)
```

AST · строки 115–118

```
116 Операция — (void)ptr
117 Вызывает ptr->~U()
```

<a id="sym-1610471"></a>

## boost::alignment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 123 · function

```
bool boost::alignment::operator ==(const aligned_allocator<T,Alignment> &,const aligned_allocator<U,Alignment> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–127

```
126 Возвращает true
```

<a id="sym-1610472"></a>

## boost::alignment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator.hpp, строка 131 · function

```
bool boost::alignment::operator !=(const aligned_allocator<T,Alignment> &,const aligned_allocator<U,Alignment> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–135

```
134 Возвращает false
```

<a id="sym-1610473"></a>

## boost::alignment::aligned_allocator_adaptor::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 35 · prototype

```
boost::alignment::aligned_allocator_adaptor::BOOST_STATIC_ASSERT(detail::is_alignment_constant<Alignment>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1610474"></a>

## boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 77 · function

```
boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor()
```

AST · строки 77–78

```
78 Инициализирует — : Allocator()
78 Пустое тело функции.
```

<a id="sym-1610475"></a>

## boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 82 · function

```
boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor(A && alloc)
```

AST · строки 82–83

```
83 Инициализирует — : Allocator(std::forward<A>(alloc))
83 Пустое тело функции.
```

<a id="sym-1610476"></a>

## boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 86 · function

```
boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor(const A & alloc)
```

AST · строки 86–87

```
87 Инициализирует — : Allocator(alloc)
87 Пустое тело функции.
```

<a id="sym-1610477"></a>

## boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 91 · function

```
boost::alignment::aligned_allocator_adaptor::aligned_allocator_adaptor(const aligned_allocator_adaptor<U,Alignment> & other)
```

AST · строки 91–93

```
93 Инициализирует — : Allocator(other.base())
93 Пустое тело функции.
```

<a id="sym-1610478"></a>

## boost::alignment::aligned_allocator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 95 · function

```
Allocator & boost::alignment::aligned_allocator_adaptor::base()
```

Границы Ctags · строки 95–97

```
96 Возвращает static_cast<Allocator&>(*this)
```

<a id="sym-1610479"></a>

## boost::alignment::aligned_allocator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 99 · function

```
const Allocator & boost::alignment::aligned_allocator_adaptor::base() const
```

Границы Ctags · строки 99–101

```
100 Возвращает static_cast<const Allocator&>(*this)
```

<a id="sym-1610480"></a>

## boost::alignment::aligned_allocator_adaptor::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 103 · function

```
pointer boost::alignment::aligned_allocator_adaptor::allocate(size_type size)
```

AST · строки 103–115

```
104 Операция — enum { m = min_align<value_type>::value }
107 Объявляет — std::size_t s = size * sizeof(value_type);
108 Объявляет — std::size_t n = s + m - 1;
109 Объявляет — char_alloc a(base());
110 Объявляет — char_ptr p = a.allocate(sizeof p + n);
111 Объявляет — void* r = boost::to_address(p) + sizeof p;
112 Операция — (void)boost::alignment::align(m, s, r, n)
113 Операция — ::new(static_cast<void*>(static_cast<char_ptr*>(r) - 1)) char_ptr(p)
114 Возвращает static_cast<pointer>(r)
```

<a id="sym-1610481"></a>

## boost::alignment::aligned_allocator_adaptor::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 117 · function

```
pointer boost::alignment::aligned_allocator_adaptor::allocate(size_type size,const_void_pointer hint)
```

AST · строки 117–137

```
118 Операция — enum { m = min_align<value_type>::value }
121 Объявляет — std::size_t s = size * sizeof(value_type);
122 Объявляет — std::size_t n = s + m - 1;
123 Объявляет — char_ptr h = char_ptr();
124 Если (hint)
125   Записывает в h значение *(static_cast<const char_ptr*>(hint) - 1)
127 Объявляет — char_alloc a(base());
128 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_ALLOCATOR)
129   Объявляет — char_ptr p = char_traits::allocate(a, sizeof p + n, h);
130   Ветка препроцессора — #else
131     Объявляет — char_ptr p = a.allocate(sizeof p + n, h);
133 Объявляет — void* r = boost::to_address(p) + sizeof p;
134 Операция — (void)boost::alignment::align(m, s, r, n)
135 Операция — ::new(static_cast<void*>(static_cast<char_ptr*>(r) - 1)) char_ptr(p)
136 Возвращает static_cast<pointer>(r)
```

<a id="sym-1610482"></a>

## boost::alignment::aligned_allocator_adaptor::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 139 · function

```
void boost::alignment::aligned_allocator_adaptor::deallocate(pointer ptr,size_type size)
```

AST · строки 139–148

```
140 Операция — enum { m = min_align<value_type>::value }
143 Объявляет — char_ptr* p = reinterpret_cast<char_ptr*>(ptr) - 1;
144 Объявляет — char_ptr r = *p;
145 Вызывает p->~char_ptr()
146 Объявляет — char_alloc a(base());
147 Вызывает a.deallocate(r, sizeof r + size * sizeof(value_type) + m - 1)
```

<a id="sym-1610483"></a>

## boost::alignment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 153 · function

```
bool boost::alignment::operator ==(const aligned_allocator_adaptor<A,Alignment> & a,const aligned_allocator_adaptor<B,Alignment> & b)
```

AST · строки 153–157

```
156 Возвращает a.base() == b.base()
```

<a id="sym-1610484"></a>

## boost::alignment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_allocator_adaptor.hpp, строка 161 · function

```
bool boost::alignment::operator !=(const aligned_allocator_adaptor<A,Alignment> & a,const aligned_allocator_adaptor<B,Alignment> & b)
```

AST · строки 161–165

```
164 Возвращает !(a == b)
```

<a id="sym-1610485"></a>

## boost::alignment::aligned_delete::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/aligned_delete.hpp, строка 19 · function

```
void boost::alignment::aligned_delete::operator ()(T * ptr) const
```

Границы Ctags · строки 19–25

```
21 Если (ptr)
22   Вызывает ptr->~T()
23   Вызывает boost::alignment::aligned_free(ptr)
```

<a id="sym-1610486"></a>

## boost::alignment::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/align.hpp, строка 18 · function

```
void * boost::alignment::align(std::size_t alignment,std::size_t size,void * & ptr,std::size_t & space)
```

AST · строки 18–33

```
21 Вызывает BOOST_ASSERT(boost::alignment::detail::is_alignment(alignment))
22 Если (size <= space)
23   Объявляет — char* p = reinterpret_cast<char*>(~(alignment - 1) & (reinterpret_cast<std::size_t>(ptr) + alignment - 1));
25   Объявляет — std::size_t n = p - static_cast<char*>(ptr);
26   Если (n <= space - size)
27     Записывает в ptr значение p
28     Обновляет space операцией -= с n
29     Возвращает p
32 Возвращает 0
```

<a id="sym-1610487"></a>

## boost::alignment::align_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/align_down.hpp, строка 18 · function

```
void * boost::alignment::align_down(void * ptr,std::size_t alignment)
```

AST · строки 18–23

```
20 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
21 Возвращает reinterpret_cast<void*>(~(alignment - 1) & reinterpret_cast<std::size_t>(ptr))
```

<a id="sym-1610488"></a>

## boost::alignment::align_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/align_up.hpp, строка 18 · function

```
void * boost::alignment::align_up(void * ptr,std::size_t alignment)
```

AST · строки 18–23

```
20 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
21 Возвращает reinterpret_cast<void*>(~(alignment - 1) & (reinterpret_cast<std::size_t>(ptr) + alignment - 1))
```

<a id="sym-1610489"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc.hpp, строка 21 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 21–39

```
23 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
24 Операция — enum { N = alignment_of<void*>::value }
27 Если (alignment < N)
28   Записывает в alignment значение N
30 Объявляет — std::size_t n = size + alignment - N;
31 Объявляет — void* p = std::malloc(sizeof(void*) + n);
32 Если (p)
33   Объявляет — void* r = static_cast<char*>(p) + sizeof(void*);
34   Операция — (void)boost::alignment::align(alignment, size, r, n)
35   Записывает в *(static_cast<void**>(r) - 1) значение p
36   Записывает в p значение r
38 Возвращает p
```

<a id="sym-1610490"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc.hpp, строка 42 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 42–47

```
44 Если (ptr)
45   Вызывает std::free(*(static_cast<void**>(ptr) - 1))
```

<a id="sym-1610491"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_android.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–23

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Возвращает ::memalign(alignment, size)
```

<a id="sym-1610492"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_android.hpp, строка 26 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 26–29

```
28 Вызывает ::free(ptr)
```

<a id="sym-1610493"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_macos.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–33

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Если (size == 0)
23   Возвращает 0
25 Если (alignment < sizeof(void*))
26   Записывает в alignment значение sizeof(void*)
28 Объявляет — void* p;
29 Если (::posix_memalign(&p, alignment, size) != 0)
30   Записывает в p значение 0
32 Возвращает p
```

<a id="sym-1610494"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_macos.hpp, строка 36 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 36–39

```
38 Вызывает ::free(ptr)
```

<a id="sym-1610495"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_mingw.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–23

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Возвращает ::__mingw_aligned_malloc(size, alignment)
```

<a id="sym-1610496"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_mingw.hpp, строка 26 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 26–29

```
28 Вызывает ::__mingw_aligned_free(ptr)
```

<a id="sym-1610497"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_msvc.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–23

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Возвращает ::_aligned_malloc(size, alignment)
```

<a id="sym-1610498"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_msvc.hpp, строка 26 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 26–29

```
28 Вызывает ::_aligned_free(ptr)
```

<a id="sym-1610499"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_new.hpp, строка 21 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 21–39

```
23 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
24 Операция — enum { N = alignment_of<void*>::value }
27 Если (alignment < N)
28   Записывает в alignment значение N
30 Объявляет — std::size_t n = size + alignment - N;
31 Объявляет — void* p = ::operator new(sizeof(void*) + n, std::nothrow);
32 Если (p)
33   Объявляет — void* r = static_cast<char*>(p) + sizeof(void*);
34   Операция — (void)boost::alignment::align(alignment, size, r, n)
35   Записывает в *(static_cast<void**>(r) - 1) значение p
36   Записывает в p значение r
38 Возвращает p
```

<a id="sym-1610500"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_new.hpp, строка 42 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 42–47

```
44 Если (ptr)
45   Вызывает ::operator delete(*(static_cast<void**>(ptr) - 1))
```

<a id="sym-1610501"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_posix.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–30

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Если (alignment < sizeof(void*))
23   Записывает в alignment значение sizeof(void*)
25 Объявляет — void* p;
26 Если (::posix_memalign(&p, alignment, size) != 0)
27   Записывает в p значение 0
29 Возвращает p
```

<a id="sym-1610502"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_posix.hpp, строка 33 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 33–36

```
35 Вызывает ::free(ptr)
```

<a id="sym-1610503"></a>

## boost::alignment::aligned_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_sunos.hpp, строка 19 · function

```
void * boost::alignment::aligned_alloc(std::size_t alignment,std::size_t size)
```

AST · строки 19–23

```
21 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
22 Возвращает ::memalign(alignment, size)
```

<a id="sym-1610504"></a>

## boost::alignment::aligned_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/aligned_alloc_sunos.hpp, строка 26 · function

```
void boost::alignment::aligned_free(void * ptr)
```

AST · строки 26–29

```
28 Вызывает ::free(ptr)
```

<a id="sym-1610505"></a>

## boost::alignment::is_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/is_aligned.hpp, строка 18 · function

```
bool boost::alignment::is_aligned(const volatile void * ptr,std::size_t alignment)
```

AST · строки 18–22

```
20 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
21 Возвращает (reinterpret_cast<std::size_t>(ptr) & (alignment - 1)) == 0
```

<a id="sym-1610506"></a>

## boost::alignment::is_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/is_aligned.hpp, строка 25 · function

```
bool boost::alignment::is_aligned(std::size_t alignment,const volatile void * ptr)
```

AST · строки 25–29

```
27 Вызывает BOOST_ASSERT(detail::is_alignment(alignment))
28 Возвращает (reinterpret_cast<std::size_t>(ptr) & (alignment - 1)) == 0
```

<a id="sym-1610507"></a>

## boost::alignment::detail::is_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/is_alignment.hpp, строка 19 · function

```
BOOST_CONSTEXPR bool boost::alignment::detail::is_alignment(std::size_t value)
```

AST · строки 19–22

```
21 Возвращает (value > 0) && ((value & (value - 1)) == 0)
```

<a id="sym-1610508"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/throw_exception.hpp, строка 19 · prototype

```
BOOST_NORETURN void boost::throw_exception(const std::exception &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1610509"></a>

## boost::alignment::detail::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/detail/throw_exception.hpp, строка 28 · function

```
BOOST_NORETURN void boost::alignment::detail::throw_exception(const E & error)
```

AST · строки 28–31

```
30 Выбрасывает исключение — throw error;
```

<a id="sym-1610510"></a>

## boost::alignment::is_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/align/is_aligned.hpp, строка 20 · function

```
BOOST_CONSTEXPR typename detail::not_pointer<T,bool>::type boost::alignment::is_aligned(T value,std::size_t alignment)
```

AST · строки 20–23

```
22 Возвращает (value & (T(alignment) - 1)) == 0
```

<a id="sym-1610511"></a>

## boost::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 39 · function

```
boost::any::any()
```

AST · строки 39–42

```
40 Инициализирует — : content(0)
41 Пустое тело функции.
```

<a id="sym-1610512"></a>

## boost::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 51 · function

```
boost::any::any(const ValueType & value)
```

AST · строки 51–60

```
52 Инициализирует — : content(new holder< typename std::remove_cv<typename std::decay<const ValueType>::type>::type >(value))
56 Операция — static_assert( !anys::detail::is_basic_any<ValueType>::value, "boost::any shall not be constructed from boost::anys::basic_any" );
```

<a id="sym-1610513"></a>

## boost::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 70 · function

```
boost::any::any(const any & other)
```

AST · строки 70–73

```
71 Инициализирует — : content(other.content ? other.content->clone() : 0)
72 Пустое тело функции.
```

<a id="sym-1610514"></a>

## boost::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 80 · function

```
boost::any::any(any && other)
```

AST · строки 80–84

```
81 Инициализирует — : content(other.content)
83 Записывает в other.content значение 0
```

<a id="sym-1610515"></a>

## boost::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 93 · function

```
boost::any::any(ValueType && value,typename std::enable_if<!std::is_same<any &,ValueType>::value>::type * =0,typename std::enable_if<!std::is_const<ValueType>::value>::type * =0)
```

AST · строки 93–102

```
96 Инициализирует — : content(new holder< typename std::decay<ValueType>::type >(std::forward<ValueType>(value)))
98 Операция — static_assert( !anys::detail::is_basic_any<typename std::decay<ValueType>::type>::value, "boost::any shall not be constructed from boost::anys::basic_any" );
```

<a id="sym-1610516"></a>

## boost::any::~any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 107 · function

```
boost::any::~any()
```

AST · строки 107–110

```
109 Операция — delete content
```

<a id="sym-1610517"></a>

## boost::any::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 118 · function

```
any & boost::any::swap(any & rhs)
```

Границы Ctags · строки 118–124

```
120 Объявляет — placeholder* tmp = content;
121 Записывает в content значение rhs.content
122 Записывает в rhs.content значение tmp
123 Возвращает *this
```

<a id="sym-1610518"></a>

## boost::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 135 · function

```
any & boost::any::operator =(const any & rhs)
```

Границы Ctags · строки 135–139

```
137 Вызывает any(rhs).swap(*this)
138 Возвращает *this
```

<a id="sym-1610519"></a>

## boost::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 149 · function

```
any & boost::any::operator =(any && rhs)
```

Границы Ctags · строки 149–154

```
151 Вызывает rhs.swap(*this)
152 Вызывает any().swap(rhs)
153 Возвращает *this
```

<a id="sym-1610520"></a>

## boost::any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 166 · function

```
any & boost::any::operator =(ValueType && rhs)
```

Границы Ctags · строки 166–174

```
168 Операция — static_assert( !anys::detail::is_basic_any<typename std::decay<ValueType>::type>::value, "boost::anys::basic_any shall not be assigned into boost::any" );
172 Вызывает any(std::forward<ValueType>(rhs)).swap(*this)
173 Возвращает *this
```

<a id="sym-1610521"></a>

## boost::any::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 180 · function

```
bool boost::any::empty() const
```

Возвращает результат применения оператора ! к content.

AST · строки 180–183

```
182 Возвращает !content
```

<a id="sym-1610522"></a>

## boost::any::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 186 · function

```
void boost::any::clear()
```

AST · строки 186–189

```
188 Вызывает any().swap(*this)
```

<a id="sym-1610523"></a>

## boost::any::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 197 · function

```
const boost::typeindex::type_info & boost::any::type() const
```

Границы Ctags · строки 197–200

```
199 Возвращает content ? content->type() : boost::typeindex::type_id<void>().type_info()
```

<a id="sym-1610524"></a>

## boost::any::placeholder::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 207 · prototype

```
placeholder * boost::any::placeholder::clone() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610525"></a>

## boost::any::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 216 · function

```
boost::any::holder::holder(const ValueType & value)
```

AST · строки 216–219

```
217 Инициализирует — : held(value)
218 Пустое тело функции.
```

<a id="sym-1610526"></a>

## boost::any::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 221 · function

```
boost::any::holder::holder(ValueType && value)
```

AST · строки 221–224

```
222 Инициализирует — : held(static_cast< ValueType&& >(value))
223 Пустое тело функции.
```

<a id="sym-1610527"></a>

## boost::any::holder::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 228 · function

```
const boost::typeindex::type_info & boost::any::holder::type() const
```

Границы Ctags · строки 228–231

```
230 Возвращает boost::typeindex::type_id<ValueType>().type_info()
```

<a id="sym-1610528"></a>

## boost::any::holder::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 233 · function

```
placeholder * boost::any::holder::clone() const
```

Границы Ctags · строки 233–236

```
235 Возвращает new holder(held)
```

<a id="sym-1610529"></a>

## boost::any::holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 243 · prototype

```
holder & boost::any::holder::operator =(const holder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610530"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 258 · function

```
void boost::swap(any & lhs,any & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает lhs.swap(rhs)
```

<a id="sym-1610531"></a>

## boost::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 271 · function

```
ValueType * boost::unsafe_any_cast(any * operand)
```

AST · строки 271–276

```
273 Возвращает std::addressof( static_cast<any::holder<ValueType> *>(operand->content)->held )
```

<a id="sym-1610532"></a>

## boost::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 279 · function

```
const ValueType * boost::unsafe_any_cast(const any * operand)
```

AST · строки 279–282

```
281 Возвращает boost::unsafe_any_cast<ValueType>(const_cast<any *>(operand))
```

<a id="sym-1610533"></a>

## boost::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 288 · function

```
ValueType * boost::any_cast(any * operand)
```

AST · строки 288–293

```
290 Возвращает operand && operand->type() == boost::typeindex::type_id<ValueType>() ? boost::unsafe_any_cast<typename std::remove_cv<ValueType>::type>(operand) : 0
```

<a id="sym-1610534"></a>

## boost::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 298 · function

```
const ValueType * boost::any_cast(const any * operand)
```

AST · строки 298–301

```
300 Возвращает boost::any_cast<ValueType>(const_cast<any *>(operand))
```

<a id="sym-1610535"></a>

## boost::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 307 · function

```
ValueType boost::any_cast(any & operand)
```

AST · строки 307–333

```
309 Операция — using nonref = typename std::remove_reference<ValueType>::type;
311 Объявляет — nonref * result = boost::any_cast<nonref>(std::addressof(operand));
312 Если (!result)
313   Вызывает boost::throw_exception(bad_any_cast())
319 Операция — typedef typename std::conditional< std::is_reference<ValueType>::value, ValueType, typename std::add_lvalue_reference<ValueType>::type >::type ref_type;
325 Ветка препроцессора — #ifdef BOOST_MSVC
326   Операция — # pragma warning(push)
327   Операция — # pragma warning(disable: 4172) // "returning address of local variable or temporary" but *result is not local!
329 Возвращает static_cast<ref_type>(*result)
330 Ветка препроцессора — #ifdef BOOST_MSVC
331   Операция — # pragma warning(pop)
```

<a id="sym-1610536"></a>

## boost::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 339 · function

```
ValueType boost::any_cast(const any & operand)
```

AST · строки 339–343

```
341 Операция — using nonref = typename std::remove_reference<ValueType>::type;
342 Возвращает boost::any_cast<const nonref &>(const_cast<any &>(operand))
```

<a id="sym-1610537"></a>

## boost::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any.hpp, строка 349 · function

```
ValueType boost::any_cast(any && operand)
```

AST · строки 349–357

```
351 Операция — static_assert( std::is_rvalue_reference<ValueType&&>::value /*true if ValueType is rvalue or just a value*/ || std::is_const< typename std::remove_reference<ValueType>::type >::value, "boost::any_cast shall not be used for getting nonconst references to temporary objects" );
356 Возвращает boost::any_cast<ValueType>(operand)
```

<a id="sym-1610538"></a>

## boost::bad_any_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/bad_any_cast.hpp, строка 35 · function

```
const char * boost::bad_any_cast::what() const
```

Границы Ctags · строки 35–39

```
37 Возвращает "boost::bad_any_cast: " "failed conversion using boost::any_cast"
```

<a id="sym-1610539"></a>

## boost::anys::basic_any::small_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 74 · function

```
void * boost::anys::basic_any::small_manager(operation op,basic_any & left,const basic_any * right,const boost::typeindex::type_info * info)
```

AST · строки 74–117

```
76 Выбор ветви — switch (op)
78   Ветка Destroy
79     Вызывает BOOST_ASSERT(!left.empty())
80     Вызывает reinterpret_cast<ValueType*>(&left.content.small_value)->~ValueType()
81     Выходит из ближайшего цикла или switch — break;
82   Ветка Move
83     Вызывает BOOST_ASSERT(left.empty())
84     Вызывает BOOST_ASSERT(right)
85     Вызывает BOOST_ASSERT(!right->empty())
86     Вызывает BOOST_ASSERT(right->type() == boost::typeindex::type_id<ValueType>())
87     Объявляет — ValueType* value = reinterpret_cast<ValueType*>(&const_cast<basic_any*>(right)->content.small_value);
88     Операция — new (&left.content.small_value) ValueType(std::move(*value))
89     Записывает в left.man значение right->man
90     Вызывает reinterpret_cast<ValueType const*>(&right->content.small_value)->~ValueType()
91     Записывает в const_cast<basic_any*>(right)->man значение 0
93     Операция — ;
94     Выходит из ближайшего цикла или switch — break;
96   Ветка Copy
97     Вызывает BOOST_ASSERT(left.empty())
98     Вызывает BOOST_ASSERT(right)
99     Вызывает BOOST_ASSERT(!right->empty())
100     Вызывает BOOST_ASSERT(right->type() == boost::typeindex::type_id<ValueType>())
101     Операция — new (&left.content.small_value) ValueType(*reinterpret_cast<const ValueType*>(&right->content.small_value))
102     Записывает в left.man значение right->man
103     Выходит из ближайшего цикла или switch — break;
104   Ветка AnyCast
105     Вызывает BOOST_ASSERT(info)
106     Вызывает BOOST_ASSERT(!left.empty())
107     Возвращает boost::typeindex::type_id<ValueType>() == *info ? reinterpret_cast<typename std::remove_cv<ValueType>::type *>(&left.content.small_value) : 0
109   Ветка UnsafeCast
110     Вызывает BOOST_ASSERT(!left.empty())
111     Возвращает reinterpret_cast<typename std::remove_cv<ValueType>::type *>(&left.content.small_value)
112   Ветка Typeinfo
113     Возвращает const_cast<void*>(static_cast<const void*>(&boost::typeindex::type_id<ValueType>().type_info()))
116 Возвращает 0
```

<a id="sym-1610540"></a>

## boost::anys::basic_any::large_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 120 · function

```
void * boost::anys::basic_any::large_manager(operation op,basic_any & left,const basic_any * right,const boost::typeindex::type_info * info)
```

AST · строки 120–159

```
122 Выбор ветви — switch (op)
124   Ветка Destroy
125     Вызывает BOOST_ASSERT(!left.empty())
126     Операция — delete static_cast<ValueType*>(left.content.large_value)
127     Выходит из ближайшего цикла или switch — break;
128   Ветка Move
129     Вызывает BOOST_ASSERT(left.empty())
130     Вызывает BOOST_ASSERT(right)
131     Вызывает BOOST_ASSERT(!right->empty())
132     Вызывает BOOST_ASSERT(right->type() == boost::typeindex::type_id<ValueType>())
133     Записывает в left.content.large_value значение right->content.large_value
134     Записывает в left.man значение right->man
135     Записывает в const_cast<basic_any*>(right)->content.large_value значение 0
136     Записывает в const_cast<basic_any*>(right)->man значение 0
137     Выходит из ближайшего цикла или switch — break;
138   Ветка Copy
139     Вызывает BOOST_ASSERT(left.empty())
140     Вызывает BOOST_ASSERT(right)
141     Вызывает BOOST_ASSERT(!right->empty())
142     Вызывает BOOST_ASSERT(right->type() == boost::typeindex::type_id<ValueType>())
143     Записывает в left.content.large_value значение new ValueType(*static_cast<const ValueType*>(right->content.large_value))
144     Записывает в left.man значение right->man
145     Выходит из ближайшего цикла или switch — break;
146   Ветка AnyCast
147     Вызывает BOOST_ASSERT(info)
148     Вызывает BOOST_ASSERT(!left.empty())
149     Возвращает boost::typeindex::type_id<ValueType>() == *info ? static_cast<typename std::remove_cv<ValueType>::type *>(left.content.large_value) : 0
151   Ветка UnsafeCast
152     Вызывает BOOST_ASSERT(!left.empty())
153     Возвращает reinterpret_cast<typename std::remove_cv<ValueType>::type *>(left.content.large_value)
154   Ветка Typeinfo
155     Возвращает const_cast<void*>(static_cast<const void*>(&boost::typeindex::type_id<ValueType>().type_info()))
158 Возвращает 0
```

<a id="sym-1610541"></a>

## boost::anys::basic_any::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 168 · function

```
void boost::anys::basic_any::create(basic_any & any,const ValueType & value,std::true_type)
```

AST · строки 168–174

```
170 Операция — using DecayedType = typename std::decay<const ValueType>::type;
172 Записывает в any.man значение &small_manager<DecayedType>
173 Операция — new (&any.content.small_value) ValueType(value)
```

<a id="sym-1610542"></a>

## boost::anys::basic_any::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 177 · function

```
void boost::anys::basic_any::create(basic_any & any,const ValueType & value,std::false_type)
```

AST · строки 177–183

```
179 Операция — using DecayedType = typename std::decay<const ValueType>::type;
181 Записывает в any.man значение &large_manager<DecayedType>
182 Записывает в any.content.large_value значение new DecayedType(value)
```

<a id="sym-1610543"></a>

## boost::anys::basic_any::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 186 · function

```
void boost::anys::basic_any::create(basic_any & any,ValueType && value,std::true_type)
```

AST · строки 186–191

```
188 Операция — using DecayedType = typename std::decay<const ValueType>::type;
189 Записывает в any.man значение &small_manager<DecayedType>
190 Операция — new (&any.content.small_value) DecayedType(std::forward<ValueType>(value))
```

<a id="sym-1610544"></a>

## boost::anys::basic_any::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 194 · function

```
void boost::anys::basic_any::create(basic_any & any,ValueType && value,std::false_type)
```

AST · строки 194–199

```
196 Операция — using DecayedType = typename std::decay<const ValueType>::type;
197 Записывает в any.man значение &large_manager<DecayedType>
198 Записывает в any.content.large_value значение new DecayedType(std::forward<ValueType>(value))
```

<a id="sym-1610545"></a>

## boost::anys::basic_any::basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 209 · function

```
boost::anys::basic_any::basic_any()
```

AST · строки 209–212

```
210 Инициализирует — : man(0), content()
211 Пустое тело функции.
```

<a id="sym-1610546"></a>

## boost::anys::basic_any::basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 225 · function

```
boost::anys::basic_any::basic_any(const ValueType & value)
```

AST · строки 225–237

```
226 Инициализирует — : man(0), content()
228 Операция — static_assert( !std::is_same<ValueType, boost::any>::value, "boost::anys::basic_any shall not be constructed from boost::any" );
232 Операция — static_assert( !anys::detail::is_basic_any<ValueType>::value, "boost::anys::basic_any<A, B> shall not be constructed from boost::anys::basic_any<C, D>" );
236 Вызывает create(*this, value, is_small_object<ValueType>())
```

<a id="sym-1610547"></a>

## boost::anys::basic_any::basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 247 · function

```
boost::anys::basic_any::basic_any(const basic_any & other)
```

AST · строки 247–254

```
248 Инициализирует — : man(0), content()
250 Если (other.man)
252   Вызывает other.man(Copy, *this, &other, 0)
```

<a id="sym-1610548"></a>

## boost::anys::basic_any::basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 261 · function

```
boost::anys::basic_any::basic_any(basic_any && other)
```

AST · строки 261–268

```
262 Инициализирует — : man(0), content()
264 Если (other.man)
266   Вызывает other.man(Move, *this, &other, 0)
```

<a id="sym-1610549"></a>

## boost::anys::basic_any::basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 281 · function

```
boost::anys::basic_any::basic_any(ValueType && value,typename std::enable_if<!std::is_same<basic_any &,ValueType>::value>::type * =0,typename std::enable_if<!std::is_const<ValueType>::value>::type * =0)
```

AST · строки 281–296

```
284 Инициализирует — : man(0), content()
286 Операция — using DecayedType = typename std::decay<ValueType>::type;
287 Операция — static_assert( !std::is_same<DecayedType, boost::any>::value, "boost::anys::basic_any shall not be constructed from boost::any" );
291 Операция — static_assert( !anys::detail::is_basic_any<DecayedType>::value, "boost::anys::basic_any<A, B> shall not be constructed from boost::anys::basic_any<C, D>" );
295 Вызывает create(*this, static_cast<ValueType&&>(value), is_small_object<DecayedType>())
```

<a id="sym-1610550"></a>

## boost::anys::basic_any::~basic_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 301 · function

```
boost::anys::basic_any::~basic_any()
```

AST · строки 301–307

```
303 Если (man)
305   Вызывает man(Destroy, *this, 0, 0)
```

<a id="sym-1610551"></a>

## boost::anys::basic_any::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 315 · function

```
basic_any & boost::anys::basic_any::swap(basic_any & rhs)
```

Границы Ctags · строки 315–338

```
317 Если (this == &rhs)
319   Возвращает *this
322 Если (man && rhs.man)
324   Объявляет — basic_any tmp;
325   Вызывает rhs.man(Move, tmp, &rhs, 0)
326   Вызывает man(Move, rhs, this, 0)
327   Вызывает tmp.man(Move, *this, &tmp, 0)
329 Иначе
329   Если (man)
331     Вызывает man(Move, rhs, this, 0)
333   Иначе
333     Если (rhs.man)
335       Вызывает rhs.man(Move, *this, &rhs, 0)
337 Возвращает *this
```

<a id="sym-1610552"></a>

## boost::anys::basic_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 349 · function

```
basic_any & boost::anys::basic_any::operator =(const basic_any & rhs)
```

Границы Ctags · строки 349–353

```
351 Вызывает basic_any(rhs).swap(*this)
352 Возвращает *this
```

<a id="sym-1610553"></a>

## boost::anys::basic_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 363 · function

```
basic_any & boost::anys::basic_any::operator =(basic_any && rhs)
```

Границы Ctags · строки 363–368

```
365 Вызывает rhs.swap(*this)
366 Вызывает basic_any().swap(rhs)
367 Возвращает *this
```

<a id="sym-1610554"></a>

## boost::anys::basic_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 384 · function

```
basic_any & boost::anys::basic_any::operator =(ValueType && rhs)
```

Границы Ctags · строки 384–397

```
386 Операция — using DecayedType = typename std::decay<ValueType>::type;
387 Операция — static_assert( !std::is_same<DecayedType, boost::any>::value, "boost::any shall not be assigned into boost::anys::basic_any" );
391 Операция — static_assert( !anys::detail::is_basic_any<DecayedType>::value || std::is_same<DecayedType, basic_any>::value, "boost::anys::basic_any<A, B> shall not be assigned into boost::anys::basic_any<C, D>" );
395 Вызывает basic_any(std::forward<ValueType>(rhs)).swap(*this)
396 Возвращает *this
```

<a id="sym-1610555"></a>

## boost::anys::basic_any::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 403 · function

```
bool boost::anys::basic_any::empty() const
```

Возвращает результат применения оператора ! к man.

AST · строки 403–406

```
405 Возвращает !man
```

<a id="sym-1610556"></a>

## boost::anys::basic_any::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 409 · function

```
void boost::anys::basic_any::clear()
```

AST · строки 409–412

```
411 Вызывает basic_any().swap(*this)
```

<a id="sym-1610557"></a>

## boost::anys::basic_any::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 420 · function

```
const boost::typeindex::type_info & boost::anys::basic_any::type() const
```

Границы Ctags · строки 420–425

```
422 Возвращает man ? *static_cast<const boost::typeindex::type_info*>(man(Typeinfo, const_cast<basic_any&>(*this), 0, 0)) : boost::typeindex::type_id<void>().type_info()
```

<a id="sym-1610558"></a>

## boost::anys::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 449 · function

```
void boost::anys::swap(basic_any<OptimizeForSize,OptimizeForAlignment> & lhs,basic_any<OptimizeForSize,OptimizeForAlignment> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает lhs.swap(rhs)
```

<a id="sym-1610559"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 457 · function

```
ValueType * boost::anys::any_cast(basic_any<Size,Alignment> * operand)
```

AST · строки 457–462

```
459 Возвращает operand->man ? static_cast<typename std::remove_cv<ValueType>::type *>(operand->man(basic_any<Size, Alignment>::AnyCast, *operand, 0, &boost::typeindex::type_id<ValueType>().type_info())) : 0
```

<a id="sym-1610560"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 467 · function

```
const ValueType * boost::anys::any_cast(const basic_any<OptimizeForSize,OptimizeForAlignment> * operand)
```

AST · строки 467–470

```
469 Возвращает boost::anys::any_cast<ValueType>(const_cast<basic_any<OptimizeForSize, OptimizeForAlignment> *>(operand))
```

<a id="sym-1610561"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 476 · function

```
ValueType boost::anys::any_cast(basic_any<OptimizeForSize,OptimizeForAlignment> & operand)
```

AST · строки 476–502

```
478 Операция — using nonref = typename std::remove_reference<ValueType>::type;
480 Объявляет — nonref * result = boost::anys::any_cast<nonref>(std::addressof(operand));
481 Если (!result)
482   Вызывает boost::throw_exception(bad_any_cast())
488 Операция — typedef typename std::conditional< std::is_reference<ValueType>::value, ValueType, typename std::add_lvalue_reference<ValueType>::type >::type ref_type;
494 Ветка препроцессора — #ifdef BOOST_MSVC
495   Операция — # pragma warning(push)
496   Операция — # pragma warning(disable: 4172) // "returning address of local variable or temporary" but *result is not local!
498 Возвращает static_cast<ref_type>(*result)
499 Ветка препроцессора — #ifdef BOOST_MSVC
500   Операция — # pragma warning(pop)
```

<a id="sym-1610562"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 508 · function

```
ValueType boost::anys::any_cast(const basic_any<OptimizeForSize,OptimizeForAlignment> & operand)
```

AST · строки 508–512

```
510 Операция — using nonref = typename std::remove_reference<ValueType>::type;
511 Возвращает boost::anys::any_cast<const nonref &>(const_cast<basic_any<OptimizeForSize, OptimizeForAlignment> &>(operand))
```

<a id="sym-1610563"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 518 · function

```
ValueType boost::anys::any_cast(basic_any<OptimizeForSize,OptimizeForAlignment> && operand)
```

AST · строки 518–526

```
520 Операция — static_assert( std::is_rvalue_reference<ValueType&&>::value /*true if ValueType is rvalue or just a value*/ || std::is_const< typename std::remove_reference<ValueType>::type >::value, "boost::any_cast shall not be used for getting nonconst references to temporary objects" );
525 Возвращает boost::anys::any_cast<ValueType>(operand)
```

<a id="sym-1610564"></a>

## boost::anys::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 537 · function

```
ValueType * boost::anys::unsafe_any_cast(basic_any<OptimizedForSize,OptimizeForAlignment> * operand)
```

AST · строки 537–540

```
539 Возвращает static_cast<ValueType*>(operand->man(basic_any<OptimizedForSize, OptimizeForAlignment>::UnsafeCast, *operand, 0, 0))
```

<a id="sym-1610565"></a>

## boost::anys::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/basic_any.hpp, строка 543 · function

```
const ValueType * boost::anys::unsafe_any_cast(const basic_any<OptimizeForSize,OptimizeForAlignment> * operand)
```

AST · строки 543–546

```
545 Возвращает boost::anys::unsafe_any_cast<ValueType>(const_cast<basic_any<OptimizeForSize, OptimizeForAlignment> *>(operand))
```

<a id="sym-1610566"></a>

## boost::anys::detail::placeholder::~placeholder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/detail/placeholder.hpp, строка 24 · function

```
boost::anys::detail::placeholder::~placeholder()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1610567"></a>

## boost::anys::detail::placeholder::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/detail/placeholder.hpp, строка 25 · prototype

```
const boost::typeindex::type_info & boost::anys::detail::placeholder::type() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610568"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 49 · prototype

```
boost::anys::unique_any::unique_any()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1610569"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 56 · prototype

```
boost::anys::unique_any::unique_any(unique_any && other)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1610570"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 65 · function

```
boost::anys::unique_any::unique_any(T && value,typename std::enable_if<!std::is_same<T &&,boost::any &&>::value>::type * =nullptr)
```

AST · строки 65–83

```
66 Инициализирует — : content(new holder< typename std::decay<T>::type >(std::forward<T>(value)))
68 Операция — static_assert( !boost::anys::detail::is_basic_any< typename std::decay<T>::type >::value, "boost::anys::unique_any could not be constructed from boost::anys::basic_any." );
73 Операция — static_assert( !std::is_same<unique_any, typename std::decay<T>::type >::value, "boost::anys::unique_any could not be copied, only moved." );
78 Операция — static_assert( !std::is_same<boost::any, typename std::decay<T>::type >::value, "boost::anys::unique_any could be constructed from an rvalue of boost::any, " "not a lvalue." );
```

<a id="sym-1610571"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 90 · function

```
boost::anys::unique_any::unique_any(BoostAny && value,typename std::enable_if<std::is_same<BoostAny &&,boost::any &&>::value>::type * =nullptr)
```

AST · строки 90–94

```
92 Вызывает content.reset(value.content)
93 Записывает в value.content значение nullptr
```

<a id="sym-1610572"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 103 · function

```
boost::anys::unique_any::unique_any(in_place_type_t<T>,Args &&...args)
```

AST · строки 103–106

```
104 Инициализирует — : content(new holder<typename std::decay<T>::type>(std::forward<Args>(args)...))
105 Пустое тело функции.
```

<a id="sym-1610573"></a>

## boost::anys::unique_any::unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 115 · function

```
boost::anys::unique_any::unique_any(in_place_type_t<T>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 115–118

```
116 Инициализирует — : content(new holder<typename std::decay<T>::type>(il, std::forward<Args>(args)...))
117 Пустое тело функции.
```

<a id="sym-1610574"></a>

## boost::anys::unique_any::~unique_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 123 · prototype

```
boost::anys::unique_any::~unique_any()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1610575"></a>

## boost::anys::unique_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 132 · prototype

```
unique_any & boost::anys::unique_any::operator =(unique_any && rhs)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1610576"></a>

## boost::anys::unique_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 143 · function

```
unique_any & boost::anys::unique_any::operator =(T && rhs)
```

Границы Ctags · строки 143–147

```
145 Вызывает unique_any(std::forward<T>(rhs)).swap(*this)
146 Возвращает *this
```

<a id="sym-1610577"></a>

## boost::anys::unique_any::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 157 · function

```
std::decay<T>::type & boost::anys::unique_any::emplace(Args &&...args)
```

Границы Ctags · строки 157–161

```
158 Объявляет — auto* raw_ptr = new holder<typename std::decay<T>::type>(std::forward<Args>(args)...);
159 Записывает в content значение std::unique_ptr<boost::anys::detail::placeholder>(raw_ptr)
160 Возвращает raw_ptr->held
```

<a id="sym-1610578"></a>

## boost::anys::unique_any::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 171 · function

```
std::decay<T>::type & boost::anys::unique_any::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 171–175

```
172 Объявляет — auto* raw_ptr = new holder<typename std::decay<T>::type>(il, std::forward<Args>(args)...);
173 Записывает в content значение std::unique_ptr<boost::anys::detail::placeholder>(raw_ptr)
174 Возвращает raw_ptr->held
```

<a id="sym-1610579"></a>

## boost::anys::unique_any::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 178 · function

```
void boost::anys::unique_any::reset()
```

Передаёт управление content.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает content.reset()
```

<a id="sym-1610580"></a>

## boost::anys::unique_any::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 187 · function

```
void boost::anys::unique_any::swap(unique_any & rhs)
```

Передаёт управление content.swap с аргументами rhs.content. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает content.swap(rhs.content)
```

<a id="sym-1610581"></a>

## boost::anys::unique_any::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 194 · function

```
bool boost::anys::unique_any::has_value() const
```

AST · строки 194–197

```
196 Возвращает !!content
```

<a id="sym-1610582"></a>

## boost::anys::unique_any::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 205 · function

```
const boost::typeindex::type_info & boost::anys::unique_any::type() const
```

Границы Ctags · строки 205–208

```
207 Возвращает content ? content->type() : boost::typeindex::type_id<void>().type_info()
```

<a id="sym-1610583"></a>

## boost::anys::unique_any::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 217 · function

```
boost::anys::unique_any::holder::holder(Args &&...args)
```

AST · строки 217–220

```
218 Инициализирует — : held(std::forward<Args>(args)...)
219 Пустое тело функции.
```

<a id="sym-1610584"></a>

## boost::anys::unique_any::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 223 · function

```
boost::anys::unique_any::holder::holder(std::initializer_list<U> il,Args &&...args)
```

AST · строки 223–226

```
224 Инициализирует — : held(il, std::forward<Args>(args)...)
225 Пустое тело функции.
```

<a id="sym-1610585"></a>

## boost::anys::unique_any::holder::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 228 · function

```
const boost::typeindex::type_info & boost::anys::unique_any::holder::type() const
```

Границы Ctags · строки 228–231

```
230 Возвращает boost::typeindex::type_id<T>().type_info()
```

<a id="sym-1610586"></a>

## boost::anys::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 247 · function

```
void boost::anys::swap(unique_any & lhs,unique_any & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает lhs.swap(rhs)
```

<a id="sym-1610587"></a>

## boost::anys::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 260 · function

```
T * boost::anys::unsafe_any_cast(unique_any * operand)
```

AST · строки 260–265

```
262 Возвращает std::addressof( static_cast<unique_any::holder<T>&>(*operand->content).held )
```

<a id="sym-1610588"></a>

## boost::anys::unsafe_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 268 · function

```
const T * boost::anys::unsafe_any_cast(const unique_any * operand)
```

AST · строки 268–271

```
270 Возвращает anys::unsafe_any_cast<T>(const_cast<unique_any *>(operand))
```

<a id="sym-1610589"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 277 · function

```
T * boost::anys::any_cast(unique_any * operand)
```

AST · строки 277–282

```
279 Возвращает operand && operand->type() == boost::typeindex::type_id<T>() ? anys::unsafe_any_cast<typename std::remove_cv<T>::type>(operand) : nullptr
```

<a id="sym-1610590"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 287 · function

```
const T * boost::anys::any_cast(const unique_any * operand)
```

AST · строки 287–290

```
289 Возвращает anys::any_cast<T>(const_cast<unique_any *>(operand))
```

<a id="sym-1610591"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 295 · function

```
T boost::anys::any_cast(unique_any & operand)
```

AST · строки 295–321

```
297 Операция — using nonref = typename std::remove_reference<T>::type;
299 Объявляет — nonref * result = anys::any_cast<nonref>(std::addressof(operand));
300 Если (!result)
301   Вызывает boost::throw_exception(bad_any_cast())
307 Операция — typedef typename std::conditional< std::is_reference<T>::value, T, T& >::type ref_type;
313 Ветка препроцессора — #ifdef BOOST_MSVC
314   Операция — # pragma warning(push)
315   Операция — # pragma warning(disable: 4172) // "returning address of local variable or temporary" but *result is not local!
317 Возвращает static_cast<ref_type>(*result)
318 Ветка препроцессора — #ifdef BOOST_MSVC
319   Операция — # pragma warning(pop)
```

<a id="sym-1610592"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 326 · function

```
T boost::anys::any_cast(const unique_any & operand)
```

AST · строки 326–330

```
328 Операция — using nonref = typename std::remove_reference<T>::type;
329 Возвращает anys::any_cast<const nonref &>(const_cast<unique_any &>(operand))
```

<a id="sym-1610593"></a>

## boost::anys::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/any/unique_any.hpp, строка 335 · function

```
T boost::anys::any_cast(unique_any && operand)
```

AST · строки 335–343

```
337 Операция — static_assert( std::is_rvalue_reference<T&&>::value /*true if T is rvalue or just a value*/ || std::is_const< typename std::remove_reference<T>::type >::value, "boost::any_cast shall not be used for getting nonconst references to temporary objects" );
342 Возвращает std::move(anys::any_cast<T&>(operand))
```

<a id="sym-1610594"></a>

## boost::archive::archive_exception::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 49 · prototype

```
BOOST_ARCHIVE_DECL unsigned int boost::archive::archive_exception::append(unsigned int l,const char * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610595"></a>

## boost::archive::archive_exception::archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 51 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::archive_exception::archive_exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610596"></a>

## boost::archive::archive_exception::archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 85 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::archive_exception::archive_exception(exception_code c,const char * e1=NULL,const char * e2=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610597"></a>

## boost::archive::archive_exception::archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 90 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::archive_exception::archive_exception(archive_exception const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610598"></a>

## boost::archive::archive_exception::~archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 91 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::archive_exception::~archive_exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610599"></a>

## boost::archive::archive_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/archive_exception.hpp, строка 92 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::archive_exception::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610600"></a>

## boost::archive::BOOST_ARCHIVE_VERSION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 37 · prototype

```
BOOST_ARCHIVE_DECL boost::serialization::library_version_type boost::archive::BOOST_ARCHIVE_VERSION()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610601"></a>

## boost::archive::version_type::version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 48 · function

```
boost::archive::version_type::version_type()
```

AST · строки 48–48

```
48 Инициализирует — : t(0)
48 Пустое тело функции.
```

<a id="sym-1610602"></a>

## boost::archive::version_type::version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 49 · function

```
boost::archive::version_type::version_type(const unsigned int & t_)
```

AST · строки 49–51

```
49 Инициализирует — : t(t_)
50 Вызывает BOOST_ASSERT(t_ <= boost::integer_traits<base_type>::const_max)
```

<a id="sym-1610603"></a>

## boost::archive::version_type::version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 52 · function

```
boost::archive::version_type::version_type(const version_type & t_)
```

AST · строки 52–54

```
52 Инициализирует — : t(t_.t)
54 Пустое тело функции.
```

<a id="sym-1610604"></a>

## boost::archive::version_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 55 · function

```
version_type & boost::archive::version_type::operator =(const version_type & rhs)
```

Границы Ctags · строки 55–58

```
56 Записывает в t значение rhs.t
57 Возвращает *this
```

<a id="sym-1610605"></a>

## boost::archive::version_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 60 · function

```
boost::archive::version_type::operator base_type() const
```

Границы Ctags · строки 60–62

```
61 Возвращает t
```

<a id="sym-1610606"></a>

## boost::archive::version_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 64 · function

```
boost::archive::version_type::operator base_type&()
```

Границы Ctags · строки 64–66

```
65 Возвращает t
```

<a id="sym-1610607"></a>

## boost::archive::version_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 67 · function

```
bool boost::archive::version_type::operator ==(const version_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 67–69

```
68 Возвращает t == rhs.t
```

<a id="sym-1610608"></a>

## boost::archive::version_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 70 · function

```
bool boost::archive::version_type::operator <(const version_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 70–72

```
71 Возвращает t < rhs.t
```

<a id="sym-1610609"></a>

## boost::archive::class_id_type::class_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 81 · function

```
boost::archive::class_id_type::class_id_type()
```

AST · строки 81–81

```
81 Инициализирует — : t(0)
81 Пустое тело функции.
```

<a id="sym-1610610"></a>

## boost::archive::class_id_type::class_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 82 · function

```
boost::archive::class_id_type::class_id_type(const int t_)
```

AST · строки 82–84

```
82 Инициализирует — : t(t_)
83 Вызывает BOOST_ASSERT(t_ <= boost::integer_traits<base_type>::const_max)
```

<a id="sym-1610611"></a>

## boost::archive::class_id_type::class_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 85 · function

```
boost::archive::class_id_type::class_id_type(const std::size_t t_)
```

AST · строки 85–87

```
85 Инициализирует — : t(t_)
85 Пустое тело функции.
```

<a id="sym-1610612"></a>

## boost::archive::class_id_type::class_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 88 · function

```
boost::archive::class_id_type::class_id_type(const class_id_type & t_)
```

AST · строки 88–90

```
88 Инициализирует — : t(t_.t)
90 Пустое тело функции.
```

<a id="sym-1610613"></a>

## boost::archive::class_id_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 91 · function

```
class_id_type & boost::archive::class_id_type::operator =(const class_id_type & rhs)
```

Границы Ctags · строки 91–94

```
92 Записывает в t значение rhs.t
93 Возвращает *this
```

<a id="sym-1610614"></a>

## boost::archive::class_id_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 97 · function

```
boost::archive::class_id_type::operator base_type() const
```

Границы Ctags · строки 97–99

```
98 Возвращает t
```

<a id="sym-1610615"></a>

## boost::archive::class_id_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 101 · function

```
boost::archive::class_id_type::operator base_type&()
```

Границы Ctags · строки 101–103

```
102 Возвращает t
```

<a id="sym-1610616"></a>

## boost::archive::class_id_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 104 · function

```
bool boost::archive::class_id_type::operator ==(const class_id_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 104–106

```
105 Возвращает t == rhs.t
```

<a id="sym-1610617"></a>

## boost::archive::class_id_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 107 · function

```
bool boost::archive::class_id_type::operator <(const class_id_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 107–109

```
108 Возвращает t < rhs.t
```

<a id="sym-1610618"></a>

## boost::archive::object_id_type::object_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 119 · function

```
boost::archive::object_id_type::object_id_type()
```

AST · строки 119–119

```
119 Инициализирует — : t(0)
119 Пустое тело функции.
```

<a id="sym-1610619"></a>

## boost::archive::object_id_type::object_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 122 · function

```
boost::archive::object_id_type::object_id_type(const std::size_t & t_)
```

AST · строки 122–126

```
122 Инициализирует — : t(static_cast<base_type>(t_))
125 Вызывает BOOST_ASSERT(t_ <= boost::integer_traits<base_type>::const_max)
```

<a id="sym-1610620"></a>

## boost::archive::object_id_type::object_id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 127 · function

```
boost::archive::object_id_type::object_id_type(const object_id_type & t_)
```

AST · строки 127–129

```
127 Инициализирует — : t(t_.t)
129 Пустое тело функции.
```

<a id="sym-1610621"></a>

## boost::archive::object_id_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 130 · function

```
object_id_type & boost::archive::object_id_type::operator =(const object_id_type & rhs)
```

Границы Ctags · строки 130–133

```
131 Записывает в t значение rhs.t
132 Возвращает *this
```

<a id="sym-1610622"></a>

## boost::archive::object_id_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 135 · function

```
boost::archive::object_id_type::operator base_type() const
```

Границы Ctags · строки 135–137

```
136 Возвращает t
```

<a id="sym-1610623"></a>

## boost::archive::object_id_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 139 · function

```
boost::archive::object_id_type::operator base_type&()
```

Границы Ctags · строки 139–141

```
140 Возвращает t
```

<a id="sym-1610624"></a>

## boost::archive::object_id_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 142 · function

```
bool boost::archive::object_id_type::operator ==(const object_id_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 142–144

```
143 Возвращает t == rhs.t
```

<a id="sym-1610625"></a>

## boost::archive::object_id_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 145 · function

```
bool boost::archive::object_id_type::operator <(const object_id_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 145–147

```
146 Возвращает t < rhs.t
```

<a id="sym-1610626"></a>

## boost::archive::tracking_type::tracking_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 156 · function

```
boost::archive::tracking_type::tracking_type(const bool t_=false)
```

AST · строки 156–158

```
157 Инициализирует — : t(t_)
158 Пустое тело функции.
```

<a id="sym-1610627"></a>

## boost::archive::tracking_type::tracking_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 159 · function

```
boost::archive::tracking_type::tracking_type(const tracking_type & t_)
```

AST · строки 159–161

```
160 Инициализирует — : t(t_.t)
161 Пустое тело функции.
```

<a id="sym-1610628"></a>

## boost::archive::tracking_type::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 162 · function

```
boost::archive::tracking_type::operator bool() const
```

Границы Ctags · строки 162–164

```
163 Возвращает t
```

<a id="sym-1610629"></a>

## boost::archive::tracking_type::operator bool&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 165 · function

```
boost::archive::tracking_type::operator bool&()
```

Границы Ctags · строки 165–167

```
166 Возвращает t
```

<a id="sym-1610630"></a>

## boost::archive::tracking_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 168 · function

```
tracking_type & boost::archive::tracking_type::operator =(const bool t_)
```

Границы Ctags · строки 168–171

```
169 Записывает в t значение t_
170 Возвращает *this
```

<a id="sym-1610631"></a>

## boost::archive::tracking_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 172 · function

```
bool boost::archive::tracking_type::operator ==(const tracking_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 172–174

```
173 Возвращает t == rhs.t
```

<a id="sym-1610632"></a>

## boost::archive::tracking_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 175 · function

```
bool boost::archive::tracking_type::operator ==(const bool & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.

AST · строки 175–177

```
176 Возвращает t == rhs
```

<a id="sym-1610633"></a>

## boost::archive::tracking_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 178 · function

```
tracking_type & boost::archive::tracking_type::operator =(const tracking_type & rhs)
```

Границы Ctags · строки 178–181

```
179 Записывает в t значение rhs.t
180 Возвращает *this
```

<a id="sym-1610634"></a>

## boost::archive::class_name_type::operator const char*&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 188 · function

```
boost::archive::class_name_type::operator const char*&() const
```

Границы Ctags · строки 188–190

```
189 Возвращает const_cast<const char * &>(t)
```

<a id="sym-1610635"></a>

## boost::archive::class_name_type::operator char*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 191 · function

```
boost::archive::class_name_type::operator char*()
```

Границы Ctags · строки 191–193

```
192 Возвращает t
```

<a id="sym-1610636"></a>

## boost::archive::class_name_type::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 194 · function

```
std::size_t boost::archive::class_name_type::size() const
```

Возвращает результат std::strlen с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает std::strlen(t)
```

<a id="sym-1610637"></a>

## boost::archive::class_name_type::class_name_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 197 · function

```
boost::archive::class_name_type::class_name_type(const char * key_)
```

AST · строки 197–198

```
198 Инициализирует — : t(const_cast<char *>(key_))
198 Пустое тело функции.
```

<a id="sym-1610638"></a>

## boost::archive::class_name_type::class_name_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 199 · function

```
boost::archive::class_name_type::class_name_type(char * key_)
```

AST · строки 199–200

```
200 Инициализирует — : t(key_)
200 Пустое тело функции.
```

<a id="sym-1610639"></a>

## boost::archive::class_name_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 201 · function

```
class_name_type & boost::archive::class_name_type::operator =(const class_name_type & rhs)
```

Границы Ctags · строки 201–204

```
202 Записывает в t значение rhs.t
203 Возвращает *this
```

<a id="sym-1610640"></a>

## boost::archive::BOOST_ARCHIVE_SIGNATURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_archive.hpp, строка 216 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_SIGNATURE()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610641"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 75 · function

```
void boost::archive::basic_binary_iarchive::load_override(T & t)
```

Передаёт управление this->detail_common_iarchive::load_override с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
76 Вызывает this->detail_common_iarchive::load_override(t)
```

<a id="sym-1610642"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 89 · function

```
void boost::archive::basic_binary_iarchive::load_override(class_id_optional_type &)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1610643"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 91 · function

```
void boost::archive::basic_binary_iarchive::load_override(tracking_type & t,int)
```

AST · строки 91–103

```
92 Объявляет — boost::serialization::library_version_type lv = this->get_library_version();
93 Если (boost::serialization::library_version_type(6) < lv)
94   Объявляет — int_least8_t x=0;
95   Операция — * this->This() >> x
96   Записывает в t значение boost::archive::tracking_type(x)
98 Иначе
99   Объявляет — bool x=0;
100   Операция — * this->This() >> x
101   Записывает в t значение boost::archive::tracking_type(x)
```

<a id="sym-1610644"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 104 · function

```
void boost::archive::basic_binary_iarchive::load_override(class_id_type & t)
```

AST · строки 104–132

```
105 Объявляет — boost::serialization::library_version_type lv = this->get_library_version();
124 Если (boost::serialization::library_version_type (7) < lv)
125   Вызывает this->detail_common_iarchive::load_override(t)
127 Иначе
128   Объявляет — int_least16_t x=0;
129   Операция — * this->This() >> x
130   Записывает в t значение boost::archive::class_id_type(x)
```

<a id="sym-1610645"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 133 · function

```
void boost::archive::basic_binary_iarchive::load_override(class_id_reference_type & t)
```

AST · строки 133–135

```
134 Вызывает load_override(static_cast<class_id_type &>(t))
```

<a id="sym-1610646"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 137 · function

```
void boost::archive::basic_binary_iarchive::load_override(version_type & t)
```

AST · строки 137–166

```
138 Объявляет — boost::serialization::library_version_type lv = this->get_library_version();
139 Если (boost::serialization::library_version_type(7) < lv)
140   Вызывает this->detail_common_iarchive::load_override(t)
142 Иначе
143   Если (boost::serialization::library_version_type(6) < lv)
144     Объявляет — uint_least8_t x=0;
145     Операция — * this->This() >> x
146     Записывает в t значение boost::archive::version_type(x)
148   Иначе
149     Если (boost::serialization::library_version_type(5) < lv)
150       Объявляет — uint_least16_t x=0;
151       Операция — * this->This() >> x
152       Записывает в t значение boost::archive::version_type(x)
154     Иначе
155       Если (boost::serialization::library_version_type(2) < lv)
157         Объявляет — unsigned char x=0;
158         Операция — * this->This() >> x
159         Записывает в t значение version_type(x)
161       Иначе
162         Объявляет — unsigned int x=0;
163         Операция — * this->This() >> x
164         Записывает в t значение boost::archive::version_type(x)
```

<a id="sym-1610647"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 168 · function

```
void boost::archive::basic_binary_iarchive::load_override(boost::serialization::item_version_type & t)
```

AST · строки 168–185

```
169 Объявляет — boost::serialization::library_version_type lv = this->get_library_version();
171 Если (boost::serialization::library_version_type(6) < lv)
172   Вызывает this->detail_common_iarchive::load_override(t)
174 Иначе
175   Если (boost::serialization::library_version_type(6) < lv)
176     Объявляет — uint_least16_t x=0;
177     Операция — * this->This() >> x
178     Записывает в t значение boost::serialization::item_version_type(x)
180   Иначе
181     Объявляет — unsigned int x=0;
182     Операция — * this->This() >> x
183     Записывает в t значение boost::serialization::item_version_type(x)
```

<a id="sym-1610648"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 187 · function

```
void boost::archive::basic_binary_iarchive::load_override(serialization::collection_size_type & t)
```

AST · строки 187–196

```
188 Если (boost::serialization::library_version_type(5) < this->get_library_version())
189   Вызывает this->detail_common_iarchive::load_override(t)
191 Иначе
192   Объявляет — unsigned int x=0;
193   Операция — * this->This() >> x
194   Записывает в t значение serialization::collection_size_type(x)
```

<a id="sym-1610649"></a>

## boost::archive::basic_binary_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 199 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iarchive::load_override(class_name_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611081)

<a id="sym-1610650"></a>

## boost::archive::basic_binary_iarchive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 201 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iarchive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611082)

<a id="sym-1610651"></a>

## boost::archive::basic_binary_iarchive::basic_binary_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iarchive.hpp, строка 203 · function

```
boost::archive::basic_binary_iarchive::basic_binary_iarchive(unsigned int flags)
```

AST · строки 203–205

```
203 Инициализирует — : detail::common_iarchive<Archive>(flags)
205 Пустое тело функции.
```

<a id="sym-1610652"></a>

## boost::archive::basic_binary_iprimitive::This

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 75 · function

```
Archive * boost::archive::basic_binary_iprimitive::This()
```

AST · строки 75–77

```
76 Возвращает static_cast<Archive *>(this)
```

<a id="sym-1610653"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 94 · function

```
void boost::archive::basic_binary_iprimitive::load(T & t)
```

AST · строки 94–96

```
95 Вызывает load_binary(& t, sizeof(T))
```

<a id="sym-1610654"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 102 · function

```
void boost::archive::basic_binary_iprimitive::load(bool & t)
```

AST · строки 102–107

```
103 Вызывает load_binary(& t, sizeof(t))
104 Объявляет — int i = t;
105 Вызывает BOOST_ASSERT(0 == i || 1 == i)
106 Операция — (void)i
```

<a id="sym-1610655"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 109 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iprimitive::load(std::string & s)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611085)

<a id="sym-1610656"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 112 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iprimitive::load(std::wstring & ws)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611087)

<a id="sym-1610657"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 115 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iprimitive::load(char * t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611086)

<a id="sym-1610658"></a>

## boost::archive::basic_binary_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 117 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iprimitive::load(wchar_t * t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611084)

<a id="sym-1610659"></a>

## boost::archive::basic_binary_iprimitive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 120 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_iprimitive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611083)

<a id="sym-1610660"></a>

## boost::archive::basic_binary_iprimitive::basic_binary_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 122 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_binary_iprimitive::basic_binary_iprimitive(std::basic_streambuf<Elem,Tr> & sb,bool no_codecvt)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611088)

<a id="sym-1610661"></a>

## boost::archive::basic_binary_iprimitive::~basic_binary_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 127 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_binary_iprimitive::~basic_binary_iprimitive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611089)

<a id="sym-1610662"></a>

## boost::archive::basic_binary_iprimitive::load_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 145 · function

```
void boost::archive::basic_binary_iprimitive::load_array(serialization::array_wrapper<ValueType> & a,unsigned int)
```

AST · строки 145–148

```
147 Вызывает load_binary(a.address(),a.count()*sizeof(ValueType))
```

<a id="sym-1610663"></a>

## boost::archive::basic_binary_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 151 · prototype

```
void boost::archive::basic_binary_iprimitive::load_binary(void * address,std::size_t count)
```

[Разбор связанной реализации](symbols-1611.md#sym-1610664)

<a id="sym-1610664"></a>

## boost::archive::basic_binary_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_iprimitive.hpp, строка 156 · function

```
void boost::archive::basic_binary_iprimitive::load_binary(void * address,std::size_t count)
```

AST · строки 156–190

```
161 Вызывает BOOST_ASSERT( static_cast<std::streamsize>(count / sizeof(Elem)) <= boost::integer_traits<std::streamsize>::const_max )
165 Объявляет — std::streamsize s = static_cast<std::streamsize>(count / sizeof(Elem));
166 Объявляет — std::streamsize scount = m_sb.sgetn( static_cast<Elem *>(address), s );
170 Если (scount != s)
171   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::input_stream_error) )
175 Вызывает BOOST_ASSERT(count % sizeof(Elem) <= boost::integer_traits<std::streamsize>::const_max)
176 Записывает в s значение static_cast<std::streamsize>(count % sizeof(Elem))
177 Если (0 < s)
182   Объявляет — Elem t;
183   Записывает в scount значение m_sb.sgetn(& t, 1)
184   Если (scount != 1)
185     Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::input_stream_error) )
188   Вызывает std::memcpy(static_cast<char*>(address) + (count - s), &t, static_cast<std::size_t>(s))
```

<a id="sym-1610665"></a>

## boost::archive::basic_binary_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oarchive.hpp, строка 79 · function

```
void boost::archive::basic_binary_oarchive::save_override(const T & t)
```

Передаёт управление this->detail_common_oarchive::save_override с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает this->detail_common_oarchive::save_override(t)
```

<a id="sym-1610666"></a>

## boost::archive::basic_binary_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oarchive.hpp, строка 94 · function

```
void boost::archive::basic_binary_oarchive::save_override(const class_id_optional_type &)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1610667"></a>

## boost::archive::basic_binary_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oarchive.hpp, строка 151 · function

```
void boost::archive::basic_binary_oarchive::save_override(const class_name_type & t)
```

AST · строки 151–154

```
152 Объявляет — const std::string s(t);
153 Операция — * this->This() << s
```

<a id="sym-1610668"></a>

## boost::archive::basic_binary_oarchive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oarchive.hpp, строка 169 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oarchive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611090)

<a id="sym-1610669"></a>

## boost::archive::basic_binary_oarchive::basic_binary_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oarchive.hpp, строка 171 · function

```
boost::archive::basic_binary_oarchive::basic_binary_oarchive(unsigned int flags)
```

AST · строки 171–173

```
171 Инициализирует — : detail::common_oarchive<Archive>(flags)
173 Пустое тело функции.
```

<a id="sym-1610670"></a>

## boost::archive::basic_binary_oprimitive::This

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 71 · function

```
Archive * boost::archive::basic_binary_oprimitive::This()
```

AST · строки 71–73

```
72 Возвращает static_cast<Archive *>(this)
```

<a id="sym-1610671"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 88 · function

```
void boost::archive::basic_binary_oprimitive::save(const T & t)
```

AST · строки 88–91

```
90 Вызывает save_binary(& t, sizeof(T))
```

<a id="sym-1610672"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 98 · function

```
void boost::archive::basic_binary_oprimitive::save(const bool t)
```

AST · строки 98–101

```
99 Вызывает BOOST_ASSERT(0 == static_cast<int>(t) || 1 == static_cast<int>(t))
100 Вызывает save_binary(& t, sizeof(t))
```

<a id="sym-1610673"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 103 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oprimitive::save(const std::string & s)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611093)

<a id="sym-1610674"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 106 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oprimitive::save(const std::wstring & ws)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611095)

<a id="sym-1610675"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 109 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oprimitive::save(const char * t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611092)

<a id="sym-1610676"></a>

## boost::archive::basic_binary_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 111 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oprimitive::save(const wchar_t * t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611094)

<a id="sym-1610677"></a>

## boost::archive::basic_binary_oprimitive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 114 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_binary_oprimitive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611091)

<a id="sym-1610678"></a>

## boost::archive::basic_binary_oprimitive::basic_binary_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 117 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_binary_oprimitive::basic_binary_oprimitive(std::basic_streambuf<Elem,Tr> & sb,bool no_codecvt)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611096)

<a id="sym-1610679"></a>

## boost::archive::basic_binary_oprimitive::~basic_binary_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 122 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_binary_oprimitive::~basic_binary_oprimitive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611097)

<a id="sym-1610680"></a>

## boost::archive::basic_binary_oprimitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 142 · function

```
void boost::archive::basic_binary_oprimitive::save_array(boost::serialization::array_wrapper<ValueType> const & a,unsigned int)
```

AST · строки 142–145

```
144 Вызывает save_binary(a.address(),a.count()*sizeof(ValueType))
```

<a id="sym-1610681"></a>

## boost::archive::basic_binary_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 147 · prototype

```
void boost::archive::basic_binary_oprimitive::save_binary(const void * address,std::size_t count)
```

[Разбор связанной реализации](symbols-1611.md#sym-1610682)

<a id="sym-1610682"></a>

## boost::archive::basic_binary_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_binary_oprimitive.hpp, строка 152 · function

```
void boost::archive::basic_binary_oprimitive::save_binary(const void * address,std::size_t count)
```

AST · строки 152–180

```
166 Записывает в count значение ( count + sizeof(Elem) - 1) / sizeof(Elem)
167 Объявляет — std::streamsize scount = m_sb.sputn( static_cast<const Elem *>(address), static_cast<std::streamsize>(count) );
171 Если (count != static_cast<std::size_t>(scount))
172   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::output_stream_error) )
```

<a id="sym-1610683"></a>

## boost::archive::basic_streambuf_locale_saver::basic_streambuf_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 49 · function

```
boost::archive::basic_streambuf_locale_saver::basic_streambuf_locale_saver(std::basic_streambuf<Ch,Tr> & s)
```

AST · строки 49–52

```
49 Инициализирует — : m_streambuf(s), m_locale(s.getloc())
52 Пустое тело функции.
```

<a id="sym-1610684"></a>

## boost::archive::basic_streambuf_locale_saver::~basic_streambuf_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 53 · function

```
boost::archive::basic_streambuf_locale_saver::~basic_streambuf_locale_saver()
```

AST · строки 53–56

```
54 Вызывает m_streambuf.pubsync()
55 Вызывает m_streambuf.pubimbue(m_locale)
```

<a id="sym-1610685"></a>

## boost::archive::basic_istream_locale_saver::basic_istream_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 67 · function

```
boost::archive::basic_istream_locale_saver::basic_istream_locale_saver(std::basic_istream<Ch,Tr> & s)
```

AST · строки 67–70

```
67 Инициализирует — : m_istream(s), m_locale(s.getloc())
70 Пустое тело функции.
```

<a id="sym-1610686"></a>

## boost::archive::basic_istream_locale_saver::~basic_istream_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 71 · function

```
boost::archive::basic_istream_locale_saver::~basic_istream_locale_saver()
```

AST · строки 71–75

```
73 Вызывает m_istream.sync()
74 Вызывает m_istream.imbue(m_locale)
```

<a id="sym-1610687"></a>

## boost::archive::basic_ostream_locale_saver::basic_ostream_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 86 · function

```
boost::archive::basic_ostream_locale_saver::basic_ostream_locale_saver(std::basic_ostream<Ch,Tr> & s)
```

AST · строки 86–89

```
86 Инициализирует — : m_ostream(s), m_locale(s.getloc())
89 Пустое тело функции.
```

<a id="sym-1610688"></a>

## boost::archive::basic_ostream_locale_saver::~basic_ostream_locale_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_streambuf_locale_saver.hpp, строка 90 · function

```
boost::archive::basic_ostream_locale_saver::~basic_ostream_locale_saver()
```

AST · строки 90–93

```
91 Вызывает m_ostream.flush()
92 Вызывает m_ostream.imbue(m_locale)
```

<a id="sym-1610689"></a>

## boost::archive::basic_text_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 69 · function

```
void boost::archive::basic_text_iarchive::load_override(T & t)
```

Передаёт управление this->detail_common_iarchive::load_override с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 69–71

```
70 Вызывает this->detail_common_iarchive::load_override(t)
```

<a id="sym-1610690"></a>

## boost::archive::basic_text_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 73 · function

```
void boost::archive::basic_text_iarchive::load_override(class_id_optional_type &)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1610691"></a>

## boost::archive::basic_text_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 76 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_iarchive::load_override(class_name_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611098)

<a id="sym-1610692"></a>

## boost::archive::basic_text_iarchive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 79 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_iarchive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611099)

<a id="sym-1610693"></a>

## boost::archive::basic_text_iarchive::basic_text_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 81 · function

```
boost::archive::basic_text_iarchive::basic_text_iarchive(unsigned int flags)
```

AST · строки 81–83

```
81 Инициализирует — : detail::common_iarchive<Archive>(flags)
83 Пустое тело функции.
```

<a id="sym-1610694"></a>

## boost::archive::basic_text_iarchive::~basic_text_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iarchive.hpp, строка 84 · function

```
boost::archive::basic_text_iarchive::~basic_text_iarchive()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1610695"></a>

## boost::archive::basic_text_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 87 · function

```
void boost::archive::basic_text_iprimitive::load(T & t)
```

AST · строки 87–94

```
89 Если (is >> t)
90   Завершает вызов без значения
91 Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::input_stream_error) )
```

<a id="sym-1610696"></a>

## boost::archive::basic_text_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 96 · function

```
void boost::archive::basic_text_iprimitive::load(char & t)
```

AST · строки 96–101

```
98 Объявляет — short int i;
99 Вызывает load(i)
100 Записывает в t значение i
```

<a id="sym-1610697"></a>

## boost::archive::basic_text_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 102 · function

```
void boost::archive::basic_text_iprimitive::load(signed char & t)
```

AST · строки 102–107

```
104 Объявляет — short int i;
105 Вызывает load(i)
106 Записывает в t значение i
```

<a id="sym-1610698"></a>

## boost::archive::basic_text_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 108 · function

```
void boost::archive::basic_text_iprimitive::load(unsigned char & t)
```

AST · строки 108–113

```
110 Объявляет — unsigned short int i;
111 Вызывает load(i)
112 Записывает в t значение i
```

<a id="sym-1610699"></a>

## boost::archive::basic_text_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 116 · function

```
void boost::archive::basic_text_iprimitive::load(wchar_t & t)
```

AST · строки 116–122

```
118 Вызывает BOOST_STATIC_ASSERT(sizeof(wchar_t) <= sizeof(int))
119 Объявляет — int i;
120 Вызывает load(i)
121 Записывает в t значение i
```

<a id="sym-1610700"></a>

## boost::archive::basic_text_iprimitive::basic_text_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 125 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_text_iprimitive::basic_text_iprimitive(IStream & is,bool no_codecvt)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611104)

<a id="sym-1610701"></a>

## boost::archive::basic_text_iprimitive::~basic_text_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 127 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_text_iprimitive::~basic_text_iprimitive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611105)

<a id="sym-1610702"></a>

## boost::archive::basic_text_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_iprimitive.hpp, строка 130 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_iprimitive::load_binary(void * address,std::size_t count)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611103)

<a id="sym-1610703"></a>

## boost::archive::basic_text_oarchive::newtoken

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 72 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_oarchive::newtoken()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611106)

<a id="sym-1610704"></a>

## boost::archive::basic_text_oarchive::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 74 · function

```
void boost::archive::basic_text_oarchive::newline()
```

Выполняет присваивание delimiter из eol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–76

```
75 Записывает в delimiter значение eol
```

<a id="sym-1610705"></a>

## boost::archive::basic_text_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 82 · function

```
void boost::archive::basic_text_oarchive::save_override(T & t)
```

Передаёт управление this->detail_common_oarchive::save_override с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает this->detail_common_oarchive::save_override(t)
```

<a id="sym-1610706"></a>

## boost::archive::basic_text_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 87 · function

```
void boost::archive::basic_text_oarchive::save_override(const object_id_type & t)
```

AST · строки 87–90

```
88 Вызывает this->This()->newline()
89 Вызывает this->detail_common_oarchive::save_override(t)
```

<a id="sym-1610707"></a>

## boost::archive::basic_text_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 93 · function

```
void boost::archive::basic_text_oarchive::save_override(const class_id_optional_type &)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1610708"></a>

## boost::archive::basic_text_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 95 · function

```
void boost::archive::basic_text_oarchive::save_override(const class_name_type & t)
```

AST · строки 95–98

```
96 Объявляет — const std::string s(t);
97 Операция — * this->This() << s
```

<a id="sym-1610709"></a>

## boost::archive::basic_text_oarchive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 101 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_oarchive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611107)

<a id="sym-1610710"></a>

## boost::archive::basic_text_oarchive::basic_text_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 103 · function

```
boost::archive::basic_text_oarchive::basic_text_oarchive(unsigned int flags)
```

AST · строки 103–106

```
103 Инициализирует — : detail::common_oarchive<Archive>(flags), delimiter(none)
106 Пустое тело функции.
```

<a id="sym-1610711"></a>

## boost::archive::basic_text_oarchive::~basic_text_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oarchive.hpp, строка 107 · function

```
boost::archive::basic_text_oarchive::~basic_text_oarchive()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1610712"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 91 · function

```
void boost::archive::basic_text_oprimitive::save(const bool t)
```

AST · строки 91–100

```
94 Вызывает BOOST_ASSERT(0 == static_cast<int>(t) || 1 == static_cast<int>(t))
95 Если (os.fail())
96   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::output_stream_error) )
99 Операция — os << t
```

<a id="sym-1610713"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 101 · function

```
void boost::archive::basic_text_oprimitive::save(const signed char t)
```

AST · строки 101–104

```
103 Вызывает save(static_cast<short int>(t))
```

<a id="sym-1610714"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 105 · function

```
void boost::archive::basic_text_oprimitive::save(const unsigned char t)
```

AST · строки 105–108

```
107 Вызывает save(static_cast<short unsigned int>(t))
```

<a id="sym-1610715"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 109 · function

```
void boost::archive::basic_text_oprimitive::save(const char t)
```

AST · строки 109–112

```
111 Вызывает save(static_cast<short int>(t))
```

<a id="sym-1610716"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 114 · function

```
void boost::archive::basic_text_oprimitive::save(const wchar_t t)
```

AST · строки 114–118

```
116 Вызывает BOOST_STATIC_ASSERT(sizeof(wchar_t) <= sizeof(int))
117 Вызывает save(static_cast<int>(t))
```

<a id="sym-1610717"></a>

## boost::archive::basic_text_oprimitive::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 125 · function

```
void boost::archive::basic_text_oprimitive::save_impl(const T & t,boost::mpl::bool_<false> &)
```

AST · строки 125–131

```
126 Если (os.fail())
127   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::output_stream_error) )
130 Операция — os << t
```

<a id="sym-1610718"></a>

## boost::archive::basic_text_oprimitive::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 155 · function

```
void boost::archive::basic_text_oprimitive::save_impl(const T & t,boost::mpl::bool_<true> &)
```

AST с фрагментами · строки 155–176

```
157 Если (os.fail())
158   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::output_stream_error) )
169 Фрагмент с неоднозначным синтаксисом — const unsigned int digits =
170 Ветка препроцессора — #ifndef BOOST_NO_CXX11_NUMERIC_LIMITS
171   Операция — std::numeric_limits<T>::max_digits10
172   Ветка препроцессора — #else
173     Операция — std::numeric_limits<T>::digits10 + 2
175 Операция — os << std::setprecision(digits) << std::scientific << t
```

<a id="sym-1610719"></a>

## boost::archive::basic_text_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 179 · function

```
void boost::archive::basic_text_oprimitive::save(const T & t)
```

AST · строки 179–182

```
180 Объявляет — typename is_float<T>::type tf;
181 Вызывает save_impl(t, tf)
```

<a id="sym-1610720"></a>

## boost::archive::basic_text_oprimitive::basic_text_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 185 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_text_oprimitive::basic_text_oprimitive(OStream & os,bool no_codecvt)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611109)

<a id="sym-1610721"></a>

## boost::archive::basic_text_oprimitive::~basic_text_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 187 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_text_oprimitive::~basic_text_oprimitive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611110)

<a id="sym-1610722"></a>

## boost::archive::basic_text_oprimitive::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 190 · function

```
void boost::archive::basic_text_oprimitive::put(typename OStream::char_type c)
```

AST · строки 190–196

```
191 Если (os.fail())
192   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::output_stream_error) )
195 Вызывает os.put(c)
```

<a id="sym-1610723"></a>

## boost::archive::basic_text_oprimitive::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 198 · function

```
void boost::archive::basic_text_oprimitive::put(const char * s)
```

AST · строки 198–201

```
199 Цикл с условием — while('\0' != *s)
200   Вызывает os.put(*s++)
```

<a id="sym-1610724"></a>

## boost::archive::basic_text_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_text_oprimitive.hpp, строка 203 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_text_oprimitive::save_binary(const void * address,std::size_t count)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611108)

<a id="sym-1610725"></a>

## boost::archive::BOOST_ARCHIVE_XML_OBJECT_ID

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 31 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_OBJECT_ID()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610726"></a>

## boost::archive::BOOST_ARCHIVE_XML_OBJECT_REFERENCE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 35 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_OBJECT_REFERENCE()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610727"></a>

## boost::archive::BOOST_ARCHIVE_XML_CLASS_ID

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 39 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_CLASS_ID()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610728"></a>

## boost::archive::BOOST_ARCHIVE_XML_CLASS_ID_REFERENCE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 43 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_CLASS_ID_REFERENCE()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610729"></a>

## boost::archive::BOOST_ARCHIVE_XML_CLASS_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 47 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_CLASS_NAME()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610730"></a>

## boost::archive::BOOST_ARCHIVE_XML_TRACKING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 51 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_TRACKING()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610731"></a>

## boost::archive::BOOST_ARCHIVE_XML_VERSION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 55 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_VERSION()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610732"></a>

## boost::archive::BOOST_ARCHIVE_XML_SIGNATURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_archive.hpp, строка 59 · prototype

```
BOOST_ARCHIVE_DECL const char * boost::archive::BOOST_ARCHIVE_XML_SIGNATURE()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610733"></a>

## boost::archive::basic_xml_iarchive::load_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 54 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_start(const char * name)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611120)

<a id="sym-1610734"></a>

## boost::archive::basic_xml_iarchive::load_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 56 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_end(const char * name)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611121)

<a id="sym-1610735"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 61 · function

```
void boost::archive::basic_xml_iarchive::load_override(T & t)
```

AST · строки 61–68

```
66 Вызывает BOOST_MPL_ASSERT((serialization::is_wrapper< T >))
67 Вызывает this->detail_common_iarchive::load_override(t)
```

<a id="sym-1610736"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 74 · function

```
void boost::archive::basic_xml_iarchive::load_override(const boost::serialization::nvp<T> & t)
```

AST · строки 74–80

```
77 Вызывает this->This()->load_start(t.name())
78 Вызывает this->detail_common_iarchive::load_override(t.value())
79 Вызывает this->This()->load_end(t.name())
```

<a id="sym-1610737"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 91 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_override(class_id_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611124)

<a id="sym-1610738"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 92 · function

```
void boost::archive::basic_xml_iarchive::load_override(class_id_optional_type &)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1610739"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 94 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_override(object_id_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611122)

<a id="sym-1610740"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 96 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_override(version_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611123)

<a id="sym-1610741"></a>

## boost::archive::basic_xml_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 98 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_iarchive::load_override(tracking_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611125)

<a id="sym-1610742"></a>

## boost::archive::basic_xml_iarchive::basic_xml_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 105 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_xml_iarchive::basic_xml_iarchive(unsigned int flags)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611126)

<a id="sym-1610743"></a>

## boost::archive::basic_xml_iarchive::~basic_xml_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_iarchive.hpp, строка 107 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_xml_iarchive::~basic_xml_iarchive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611127)

<a id="sym-1610744"></a>

## boost::archive::basic_xml_oarchive::indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 57 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::indent()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611131)

<a id="sym-1610745"></a>

## boost::archive::basic_xml_oarchive::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 59 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::init()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611143)

<a id="sym-1610746"></a>

## boost::archive::basic_xml_oarchive::windup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 61 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::windup()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611144)

<a id="sym-1610747"></a>

## boost::archive::basic_xml_oarchive::write_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 63 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::write_attribute(const char * attribute_name,int t,const char * conjunction="=\"")
```

[Разбор связанной реализации](symbols-1612.md#sym-1611129)

<a id="sym-1610748"></a>

## boost::archive::basic_xml_oarchive::write_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 69 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::write_attribute(const char * attribute_name,const char * key)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611130)

<a id="sym-1610749"></a>

## boost::archive::basic_xml_oarchive::save_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 75 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_start(const char * name)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611132)

<a id="sym-1610750"></a>

## boost::archive::basic_xml_oarchive::save_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 77 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_end(const char * name)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611133)

<a id="sym-1610751"></a>

## boost::archive::basic_xml_oarchive::end_preamble

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 79 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::end_preamble()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611134)

<a id="sym-1610752"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 84 · function

```
void boost::archive::basic_xml_oarchive::save_override(T & t)
```

AST · строки 84–91

```
89 Вызывает BOOST_MPL_ASSERT((serialization::is_wrapper< T >))
90 Вызывает this->detail_common_oarchive::save_override(t)
```

<a id="sym-1610753"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 96 · function

```
void boost::archive::basic_xml_oarchive::save_override(const::boost::serialization::nvp<T> & t)
```

AST · строки 96–102

```
99 Вызывает this->This()->save_start(t.name())
100 Вызывает this->detail_common_oarchive::save_override(t.const_value())
101 Вызывает this->This()->save_end(t.name())
```

<a id="sym-1610754"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 107 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const class_id_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611138)

<a id="sym-1610755"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 109 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const class_id_optional_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611140)

<a id="sym-1610756"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 111 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const class_id_reference_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611139)

<a id="sym-1610757"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 113 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const object_id_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611135)

<a id="sym-1610758"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 115 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const object_reference_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611136)

<a id="sym-1610759"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 117 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const version_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611137)

<a id="sym-1610760"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 119 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const class_name_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611141)

<a id="sym-1610761"></a>

## boost::archive::basic_xml_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 121 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::basic_xml_oarchive::save_override(const tracking_type & t)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611142)

<a id="sym-1610762"></a>

## boost::archive::basic_xml_oarchive::basic_xml_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 124 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_xml_oarchive::basic_xml_oarchive(unsigned int flags)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611145)

<a id="sym-1610763"></a>

## boost::archive::basic_xml_oarchive::~basic_xml_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/basic_xml_oarchive.hpp, строка 126 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL boost::archive::basic_xml_oarchive::~basic_xml_oarchive()
```

[Разбор связанной реализации](symbols-1612.md#sym-1611146)

<a id="sym-1610764"></a>

## boost::archive::binary_iarchive::binary_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive.hpp, строка 41 · function

```
boost::archive::binary_iarchive::binary_iarchive(std::istream & is,unsigned int flags=0)
```

AST · строки 41–47

```
41 Инициализирует — : binary_iarchive_impl< binary_iarchive, std::istream::char_type, std::istream::traits_type >(is, flags)
46 Вызывает init(flags)
```

<a id="sym-1610765"></a>

## boost::archive::binary_iarchive::binary_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive.hpp, строка 48 · function

```
boost::archive::binary_iarchive::binary_iarchive(std::streambuf & bsb,unsigned int flags=0)
```

AST · строки 48–54

```
48 Инициализирует — : binary_iarchive_impl< binary_iarchive, std::istream::char_type, std::istream::traits_type >(bsb, flags)
53 Вызывает init(flags)
```

<a id="sym-1610766"></a>

## boost::archive::binary_iarchive_impl::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive_impl.hpp, строка 57 · function

```
void boost::archive::binary_iarchive_impl::load_override(T & t)
```

AST · строки 57–59

```
58 Вызывает this->basic_binary_iarchive<Archive>::load_override(t)
```

<a id="sym-1610767"></a>

## boost::archive::binary_iarchive_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive_impl.hpp, строка 60 · function

```
void boost::archive::binary_iarchive_impl::init(unsigned int flags)
```

AST · строки 60–71

```
61 Если (0 != (flags & no_header))
62   Завершает вызов без значения
64 Ветка препроцессора — #if ! defined(__MWERKS__)
65   Вызывает this->basic_binary_iarchive<Archive>::init()
66   Вызывает this->basic_binary_iprimitive<Archive, Elem, Tr>::init()
67   Ветка препроцессора — #else
68     Вызывает basic_binary_iarchive<Archive>::init()
69     Вызывает basic_binary_iprimitive<Archive, Elem, Tr>::init()
```

<a id="sym-1610768"></a>

## boost::archive::binary_iarchive_impl::binary_iarchive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive_impl.hpp, строка 72 · function

```
boost::archive::binary_iarchive_impl::binary_iarchive_impl(std::basic_streambuf<Elem,Tr> & bsb,unsigned int flags)
```

AST · строки 72–81

```
75 Инициализирует — : basic_binary_iprimitive<Archive, Elem, Tr>( bsb, 0 != (flags & no_codecvt) ), basic_binary_iarchive<Archive>(flags)
81 Пустое тело функции.
```

<a id="sym-1610769"></a>

## boost::archive::binary_iarchive_impl::binary_iarchive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_iarchive_impl.hpp, строка 82 · function

```
boost::archive::binary_iarchive_impl::binary_iarchive_impl(std::basic_istream<Elem,Tr> & is,unsigned int flags)
```

AST · строки 82–91

```
85 Инициализирует — : basic_binary_iprimitive<Archive, Elem, Tr>( * is.rdbuf(), 0 != (flags & no_codecvt) ), basic_binary_iarchive<Archive>(flags)
91 Пустое тело функции.
```

<a id="sym-1610770"></a>

## boost::archive::binary_oarchive::binary_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive.hpp, строка 41 · function

```
boost::archive::binary_oarchive::binary_oarchive(std::ostream & os,unsigned int flags=0)
```

AST · строки 41–47

```
41 Инициализирует — : binary_oarchive_impl< binary_oarchive, std::ostream::char_type, std::ostream::traits_type >(os, flags)
46 Вызывает init(flags)
```

<a id="sym-1610771"></a>

## boost::archive::binary_oarchive::binary_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive.hpp, строка 48 · function

```
boost::archive::binary_oarchive::binary_oarchive(std::streambuf & bsb,unsigned int flags=0)
```

AST · строки 48–54

```
48 Инициализирует — : binary_oarchive_impl< binary_oarchive, std::ostream::char_type, std::ostream::traits_type >(bsb, flags)
53 Вызывает init(flags)
```

<a id="sym-1610772"></a>

## boost::archive::binary_oarchive_impl::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive_impl.hpp, строка 58 · function

```
void boost::archive::binary_oarchive_impl::save_override(T & t)
```

AST · строки 58–60

```
59 Вызывает this->basic_binary_oarchive<Archive>::save_override(t)
```

<a id="sym-1610773"></a>

## boost::archive::binary_oarchive_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive_impl.hpp, строка 61 · function

```
void boost::archive::binary_oarchive_impl::init(unsigned int flags)
```

AST · строки 61–72

```
62 Если (0 != (flags & no_header))
63   Завершает вызов без значения
65 Ветка препроцессора — #if ! defined(__MWERKS__)
66   Вызывает this->basic_binary_oarchive<Archive>::init()
67   Вызывает this->basic_binary_oprimitive<Archive, Elem, Tr>::init()
68   Ветка препроцессора — #else
69     Вызывает basic_binary_oarchive<Archive>::init()
70     Вызывает basic_binary_oprimitive<Archive, Elem, Tr>::init()
```

<a id="sym-1610774"></a>

## boost::archive::binary_oarchive_impl::binary_oarchive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive_impl.hpp, строка 73 · function

```
boost::archive::binary_oarchive_impl::binary_oarchive_impl(std::basic_streambuf<Elem,Tr> & bsb,unsigned int flags)
```

AST · строки 73–82

```
76 Инициализирует — : basic_binary_oprimitive<Archive, Elem, Tr>( bsb, 0 != (flags & no_codecvt) ), basic_binary_oarchive<Archive>(flags)
82 Пустое тело функции.
```

<a id="sym-1610775"></a>

## boost::archive::binary_oarchive_impl::binary_oarchive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_oarchive_impl.hpp, строка 83 · function

```
boost::archive::binary_oarchive_impl::binary_oarchive_impl(std::basic_ostream<Elem,Tr> & os,unsigned int flags)
```

AST · строки 83–92

```
86 Инициализирует — : basic_binary_oprimitive<Archive, Elem, Tr>( * os.rdbuf(), 0 != (flags & no_codecvt) ), basic_binary_oarchive<Archive>(flags)
92 Пустое тело функции.
```

<a id="sym-1610776"></a>

## boost::archive::binary_wiarchive::binary_wiarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_wiarchive.hpp, строка 37 · function

```
boost::archive::binary_wiarchive::binary_wiarchive(std::wistream & is,unsigned int flags=0)
```

AST · строки 37–41

```
37 Инициализирует — : binary_iarchive_impl< binary_wiarchive, std::wistream::char_type, std::wistream::traits_type >(is, flags)
41 Пустое тело функции.
```

<a id="sym-1610777"></a>

## boost::archive::binary_wiarchive::binary_wiarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_wiarchive.hpp, строка 42 · function

```
boost::archive::binary_wiarchive::binary_wiarchive(std::wstreambuf & bsb,unsigned int flags=0)
```

AST · строки 42–46

```
42 Инициализирует — : binary_iarchive_impl< binary_wiarchive, std::wistream::char_type, std::wistream::traits_type >(bsb, flags)
46 Пустое тело функции.
```

<a id="sym-1610778"></a>

## boost::archive::binary_woarchive::binary_woarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_woarchive.hpp, строка 40 · function

```
boost::archive::binary_woarchive::binary_woarchive(std::wostream & os,unsigned int flags=0)
```

AST · строки 40–44

```
40 Инициализирует — : binary_oarchive_impl< binary_woarchive, std::wostream::char_type, std::wostream::traits_type >(os, flags)
44 Пустое тело функции.
```

<a id="sym-1610779"></a>

## boost::archive::binary_woarchive::binary_woarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/binary_woarchive.hpp, строка 45 · function

```
boost::archive::binary_woarchive::binary_woarchive(std::wstreambuf & bsb,unsigned int flags=0)
```

AST · строки 45–49

```
45 Инициализирует — : binary_oarchive_impl< binary_woarchive, std::wostream::char_type, std::wostream::traits_type >(bsb, flags)
49 Пустое тело функции.
```

<a id="sym-1610780"></a>

## boost::archive::codecvt_null::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 55 · function

```
bool boost::archive::codecvt_null::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 55–57

```
56 Возвращает true
```

<a id="sym-1610781"></a>

## boost::archive::codecvt_null::codecvt_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 59 · function

```
boost::archive::codecvt_null::codecvt_null(std::size_t no_locale_manage=0)
```

AST · строки 59–61

```
59 Инициализирует — : std::codecvt<char, char, std::mbstate_t>(no_locale_manage)
61 Пустое тело функции.
```

<a id="sym-1610782"></a>

## boost::archive::codecvt_null::~codecvt_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 62 · function

```
boost::archive::codecvt_null::~codecvt_null()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1610783"></a>

## boost::archive::codecvt_null::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 70 · prototype

```
BOOST_SYMBOL_EXPORT std::codecvt_base::result boost::archive::codecvt_null::do_out(std::mbstate_t & state,const wchar_t * first1,const wchar_t * last1,const wchar_t * & next1,char * first2,char * last2,char * & next2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610784"></a>

## boost::archive::codecvt_null::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 81 · prototype

```
BOOST_SYMBOL_EXPORT std::codecvt_base::result boost::archive::codecvt_null::do_in(std::mbstate_t & state,const char * first1,const char * last1,const char * & next1,wchar_t * first2,wchar_t * last2,wchar_t * & next2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610785"></a>

## boost::archive::codecvt_null::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 91 · function

```
BOOST_SYMBOL_EXPORT int boost::archive::codecvt_null::do_encoding() const
```

Границы Ctags · строки 91–93

```
92 Возвращает sizeof(wchar_t) / sizeof(char)
```

<a id="sym-1610786"></a>

## boost::archive::codecvt_null::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 95 · function

```
BOOST_SYMBOL_EXPORT bool boost::archive::codecvt_null::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 95–97

```
96 Возвращает false
```

<a id="sym-1610787"></a>

## boost::archive::codecvt_null::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 99 · function

```
BOOST_SYMBOL_EXPORT int boost::archive::codecvt_null::do_max_length() const
```

Возвращает результат do_encoding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–101

```
100 Возвращает do_encoding()
```

<a id="sym-1610788"></a>

## boost::archive::codecvt_null::codecvt_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 103 · prototype

```
BOOST_SYMBOL_EXPORT boost::archive::codecvt_null::codecvt_null(std::size_t no_locale_manage=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610789"></a>

## boost::archive::codecvt_null::~codecvt_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/codecvt_null.hpp, строка 105 · prototype

```
BOOST_SYMBOL_EXPORT boost::archive::codecvt_null::~codecvt_null()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610790"></a>

## boost::archive::detail::archive_serializer_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/archive_serializer_map.hpp, строка 41 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL bool boost::archive::detail::archive_serializer_map::insert(const basic_serializer * bs)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611078)

<a id="sym-1610791"></a>

## boost::archive::detail::archive_serializer_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/archive_serializer_map.hpp, строка 42 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL void boost::archive::detail::archive_serializer_map::erase(const basic_serializer * bs)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611079)

<a id="sym-1610792"></a>

## boost::archive::detail::archive_serializer_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/archive_serializer_map.hpp, строка 43 · prototype

```
BOOST_ARCHIVE_OR_WARCHIVE_DECL const basic_serializer * boost::archive::detail::archive_serializer_map::find(const boost::serialization::extended_type_info & type_)
```

[Разбор связанной реализации](symbols-1612.md#sym-1611080)

<a id="sym-1610793"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 53 · prototype

```
void boost::archive::detail::basic_iarchive::vload(version_type & t)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610794"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 54 · prototype

```
void boost::archive::detail::basic_iarchive::vload(object_id_type & t)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610795"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 55 · prototype

```
void boost::archive::detail::basic_iarchive::vload(class_id_type & t)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610796"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 56 · prototype

```
void boost::archive::detail::basic_iarchive::vload(class_id_optional_type & t)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610797"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 57 · prototype

```
void boost::archive::detail::basic_iarchive::vload(class_name_type & t)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610798"></a>

## boost::archive::detail::basic_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 58 · prototype

```
void boost::archive::detail::basic_iarchive::vload(tracking_type & t)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610799"></a>

## boost::archive::detail::basic_iarchive::basic_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 60 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_iarchive::basic_iarchive(unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610800"></a>

## boost::archive::detail::basic_iarchive::get_helper_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 62 · function

```
boost::archive::detail::helper_collection & boost::archive::detail::basic_iarchive::get_helper_collection()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 62–64

```
63 Возвращает *this
```

<a id="sym-1610801"></a>

## boost::archive::detail::basic_iarchive::~basic_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 68 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_iarchive::~basic_iarchive()
```

Комментарий исходника

```
some msvc versions require that the following function be public
otherwise it should really protected.
```

<a id="sym-1610802"></a>

## boost::archive::detail::basic_iarchive::next_object_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 70 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::next_object_pointer(void * t)
```

Комментарий исходника

```
note: NOT part of the public API.
```

<a id="sym-1610803"></a>

## boost::archive::detail::basic_iarchive::register_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 71 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::register_basic_serializer(const basic_iserializer & bis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610804"></a>

## boost::archive::detail::basic_iarchive::load_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 74 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::load_object(void * t,const basic_iserializer & bis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610805"></a>

## boost::archive::detail::basic_iarchive::load_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 79 · prototype

```
BOOST_ARCHIVE_DECL const basic_pointer_iserializer * boost::archive::detail::basic_iarchive::load_pointer(void * & t,const basic_pointer_iserializer * bpis_ptr,const basic_pointer_iserializer * (* finder)(const boost::serialization::extended_type_info & eti))
```

Реализация для этой записи пока не установлена.

<a id="sym-1610806"></a>

## boost::archive::detail::basic_iarchive::set_library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 88 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::set_library_version(boost::serialization::library_version_type archive_library_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610807"></a>

## boost::archive::detail::basic_iarchive::get_library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 90 · prototype

```
BOOST_ARCHIVE_DECL boost::serialization::library_version_type boost::archive::detail::basic_iarchive::get_library_version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610808"></a>

## boost::archive::detail::basic_iarchive::get_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 92 · prototype

```
BOOST_ARCHIVE_DECL unsigned int boost::archive::detail::basic_iarchive::get_flags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610809"></a>

## boost::archive::detail::basic_iarchive::reset_object_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 94 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::reset_object_address(const void * new_address,const void * old_address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610810"></a>

## boost::archive::detail::basic_iarchive::delete_created_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iarchive.hpp, строка 96 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_iarchive::delete_created_pointers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610811"></a>

## boost::archive::detail::basic_iserializer::basic_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 51 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_iserializer::basic_iserializer(const boost::serialization::extended_type_info & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610812"></a>

## boost::archive::detail::basic_iserializer::~basic_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 54 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_iserializer::~basic_iserializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610813"></a>

## boost::archive::detail::basic_iserializer::serialized_as_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 56 · function

```
bool boost::archive::detail::basic_iserializer::serialized_as_pointer() const
```

Результат определяет оператор != для левого операнда m_bpis и правого операнда NULL.

AST · строки 56–58

```
57 Возвращает m_bpis != NULL
```

<a id="sym-1610814"></a>

## boost::archive::detail::basic_iserializer::set_bpis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 59 · function

```
void boost::archive::detail::basic_iserializer::set_bpis(basic_pointer_iserializer * bpis)
```

Выполняет присваивание m_bpis из bpis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–61

```
60 Записывает в m_bpis значение bpis
```

<a id="sym-1610815"></a>

## boost::archive::detail::basic_iserializer::get_bpis_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 62 · function

```
const basic_pointer_iserializer * boost::archive::detail::basic_iserializer::get_bpis_ptr() const
```

AST · строки 62–64

```
63 Возвращает m_bpis
```

<a id="sym-1610816"></a>

## boost::archive::detail::basic_iserializer::load_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 65 · prototype

```
void boost::archive::detail::basic_iserializer::load_object_data(basic_iarchive & ar,void * x,const unsigned int file_version) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610817"></a>

## boost::archive::detail::basic_iserializer::class_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 71 · prototype

```
bool boost::archive::detail::basic_iserializer::class_info() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610818"></a>

## boost::archive::detail::basic_iserializer::tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 73 · prototype

```
bool boost::archive::detail::basic_iserializer::tracking(const unsigned int) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610819"></a>

## boost::archive::detail::basic_iserializer::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 75 · prototype

```
version_type boost::archive::detail::basic_iserializer::version() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610820"></a>

## boost::archive::detail::basic_iserializer::is_polymorphic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 77 · prototype

```
bool boost::archive::detail::basic_iserializer::is_polymorphic() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610821"></a>

## boost::archive::detail::basic_iserializer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_iserializer.hpp, строка 78 · prototype

```
void boost::archive::detail::basic_iserializer::destroy(void * address) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610822"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 53 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const version_type t)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610823"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 54 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const object_id_type t)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610824"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 55 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const object_reference_type t)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610825"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 56 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const class_id_type t)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610826"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 57 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const class_id_optional_type t)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610827"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 58 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const class_id_reference_type t)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610828"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 59 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const class_name_type & t)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610829"></a>

## boost::archive::detail::basic_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 60 · prototype

```
void boost::archive::detail::basic_oarchive::vsave(const tracking_type t)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610830"></a>

## boost::archive::detail::basic_oarchive::basic_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 62 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_oarchive::basic_oarchive(unsigned int flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610831"></a>

## boost::archive::detail::basic_oarchive::get_helper_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 64 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::helper_collection & boost::archive::detail::basic_oarchive::get_helper_collection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610832"></a>

## boost::archive::detail::basic_oarchive::~basic_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 65 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_oarchive::~basic_oarchive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610833"></a>

## boost::archive::detail::basic_oarchive::register_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 68 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_oarchive::register_basic_serializer(const basic_oserializer & bos)
```

Комментарий исходника

```
note: NOT part of the public interface
```

<a id="sym-1610834"></a>

## boost::archive::detail::basic_oarchive::save_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 71 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_oarchive::save_object(const void * x,const basic_oserializer & bos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610835"></a>

## boost::archive::detail::basic_oarchive::save_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 75 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_oarchive::save_pointer(const void * t,const basic_pointer_oserializer * bpos_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610836"></a>

## boost::archive::detail::basic_oarchive::save_null_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 79 · function

```
void boost::archive::detail::basic_oarchive::save_null_pointer()
```

Передаёт управление vsave с аргументами BOOST_SERIALIZATION_NULL_POINTER_TAG. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает vsave(BOOST_SERIALIZATION_NULL_POINTER_TAG)
```

<a id="sym-1610837"></a>

## boost::archive::detail::basic_oarchive::end_preamble

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 83 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_oarchive::end_preamble()
```

Комментарий исходника

```
real public interface starts here
```

<a id="sym-1610838"></a>

## boost::archive::detail::basic_oarchive::get_library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 84 · prototype

```
BOOST_ARCHIVE_DECL boost::serialization::library_version_type boost::archive::detail::basic_oarchive::get_library_version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610839"></a>

## boost::archive::detail::basic_oarchive::get_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oarchive.hpp, строка 85 · prototype

```
BOOST_ARCHIVE_DECL unsigned int boost::archive::detail::basic_oarchive::get_flags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610840"></a>

## boost::archive::detail::basic_oserializer::basic_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 52 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_oserializer::basic_oserializer(const boost::serialization::extended_type_info & type_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610841"></a>

## boost::archive::detail::basic_oserializer::~basic_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 55 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_oserializer::~basic_oserializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610842"></a>

## boost::archive::detail::basic_oserializer::serialized_as_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 57 · function

```
bool boost::archive::detail::basic_oserializer::serialized_as_pointer() const
```

Результат определяет оператор != для левого операнда m_bpos и правого операнда NULL.

AST · строки 57–59

```
58 Возвращает m_bpos != NULL
```

<a id="sym-1610843"></a>

## boost::archive::detail::basic_oserializer::set_bpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 60 · function

```
void boost::archive::detail::basic_oserializer::set_bpos(basic_pointer_oserializer * bpos)
```

Выполняет присваивание m_bpos из bpos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в m_bpos значение bpos
```

<a id="sym-1610844"></a>

## boost::archive::detail::basic_oserializer::get_bpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 63 · function

```
const basic_pointer_oserializer * boost::archive::detail::basic_oserializer::get_bpos() const
```

AST · строки 63–65

```
64 Возвращает m_bpos
```

<a id="sym-1610845"></a>

## boost::archive::detail::basic_oserializer::save_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 66 · prototype

```
void boost::archive::detail::basic_oserializer::save_object_data(basic_oarchive & ar,const void * x) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610846"></a>

## boost::archive::detail::basic_oserializer::class_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 70 · prototype

```
bool boost::archive::detail::basic_oserializer::class_info() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610847"></a>

## boost::archive::detail::basic_oserializer::tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 72 · prototype

```
bool boost::archive::detail::basic_oserializer::tracking(const unsigned int flags) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610848"></a>

## boost::archive::detail::basic_oserializer::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 74 · prototype

```
version_type boost::archive::detail::basic_oserializer::version() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610849"></a>

## boost::archive::detail::basic_oserializer::is_polymorphic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_oserializer.hpp, строка 76 · prototype

```
bool boost::archive::detail::basic_oserializer::is_polymorphic() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610850"></a>

## boost::archive::detail::basic_pointer_iserializer::basic_pointer_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_iserializer.hpp, строка 46 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_pointer_iserializer::basic_pointer_iserializer(const boost::serialization::extended_type_info & type_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610851"></a>

## boost::archive::detail::basic_pointer_iserializer::~basic_pointer_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_iserializer.hpp, строка 49 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_pointer_iserializer::~basic_pointer_iserializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610852"></a>

## boost::archive::detail::basic_pointer_iserializer::heap_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_iserializer.hpp, строка 51 · prototype

```
void * boost::archive::detail::basic_pointer_iserializer::heap_allocation() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610853"></a>

## boost::archive::detail::basic_pointer_iserializer::get_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_iserializer.hpp, строка 52 · prototype

```
const basic_iserializer & boost::archive::detail::basic_pointer_iserializer::get_basic_serializer() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610854"></a>

## boost::archive::detail::basic_pointer_iserializer::load_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_iserializer.hpp, строка 53 · prototype

```
void boost::archive::detail::basic_pointer_iserializer::load_object_ptr(basic_iarchive & ar,void * x,const unsigned int file_version) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610855"></a>

## boost::archive::detail::basic_pointer_oserializer::basic_pointer_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_oserializer.hpp, строка 46 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_pointer_oserializer::basic_pointer_oserializer(const boost::serialization::extended_type_info & type_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610856"></a>

## boost::archive::detail::basic_pointer_oserializer::~basic_pointer_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_oserializer.hpp, строка 50 · prototype

```
BOOST_ARCHIVE_DECL boost::archive::detail::basic_pointer_oserializer::~basic_pointer_oserializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1610857"></a>

## boost::archive::detail::basic_pointer_oserializer::get_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_oserializer.hpp, строка 51 · prototype

```
const basic_oserializer & boost::archive::detail::basic_pointer_oserializer::get_basic_serializer() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610858"></a>

## boost::archive::detail::basic_pointer_oserializer::save_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_pointer_oserializer.hpp, строка 52 · prototype

```
void boost::archive::detail::basic_pointer_oserializer::save_object_ptr(basic_oarchive & ar,const void * x) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1610859"></a>

## boost::archive::detail::basic_serializer::basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer.hpp, строка 40 · function

```
boost::archive::detail::basic_serializer::basic_serializer(const boost::serialization::extended_type_info & eti)
```

AST · строки 40–44

```
42 Инициализирует — : m_eti(& eti)
44 Пустое тело функции.
```

<a id="sym-1610860"></a>

## boost::archive::detail::basic_serializer::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer.hpp, строка 47 · function

```
bool boost::archive::detail::basic_serializer::operator <(const basic_serializer & rhs) const
```

AST · строки 47–53

```
52 Возвращает get_eti() < rhs.get_eti()
```

<a id="sym-1610861"></a>

## boost::archive::detail::basic_serializer::get_debug_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer.hpp, строка 54 · function

```
const char * boost::archive::detail::basic_serializer::get_debug_info() const
```

Возвращает результат m_eti->get_debug_info без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает m_eti->get_debug_info()
```

<a id="sym-1610862"></a>

## boost::archive::detail::basic_serializer::get_eti

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer.hpp, строка 57 · function

```
const boost::serialization::extended_type_info & boost::archive::detail::basic_serializer::get_eti() const
```

Границы Ctags · строки 57–59

```
58 Возвращает * m_eti
```

<a id="sym-1610863"></a>

## boost::archive::detail::basic_serializer_arg::basic_serializer_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer.hpp, строка 64 · function

```
boost::archive::detail::basic_serializer_arg::basic_serializer_arg(const serialization::extended_type_info & eti)
```

AST · строки 64–66

```
64 Инициализирует — : basic_serializer(eti)
66 Пустое тело функции.
```

<a id="sym-1610864"></a>

## boost::archive::detail::basic_serializer_map::type_info_pointer_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer_map.hpp, строка 43 · prototype

```
bool boost::archive::detail::basic_serializer_map::type_info_pointer_compare::operator ()(const basic_serializer * lhs,const basic_serializer * rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610865"></a>

## boost::archive::detail::basic_serializer_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer_map.hpp, строка 53 · prototype

```
BOOST_ARCHIVE_DECL bool boost::archive::detail::basic_serializer_map::insert(const basic_serializer * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610866"></a>

## boost::archive::detail::basic_serializer_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer_map.hpp, строка 54 · prototype

```
BOOST_ARCHIVE_DECL void boost::archive::detail::basic_serializer_map::erase(const basic_serializer * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610867"></a>

## boost::archive::detail::basic_serializer_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer_map.hpp, строка 55 · prototype

```
BOOST_ARCHIVE_DECL const basic_serializer * boost::archive::detail::basic_serializer_map::find(const boost::serialization::extended_type_info & type_) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1610868"></a>

## boost::archive::detail::basic_serializer_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/basic_serializer_map.hpp, строка 60 · prototype

```
basic_serializer_map & boost::archive::detail::basic_serializer_map::operator =(basic_serializer_map const &)
```

Комментарий исходника

```
cw 8.3 requires this
```

<a id="sym-1610869"></a>

## boost::archive::detail::check_object_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 53 · function

```
void boost::archive::detail::check_object_level()
```

AST · строки 53–63

```
54 Операция — typedef typename mpl::greater_equal< serialization::implementation_level< T >, mpl::int_<serialization::primitive_type> >::type typex;
62 Вызывает BOOST_STATIC_ASSERT(typex::value)
```

<a id="sym-1610870"></a>

## boost::archive::detail::check_object_versioning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 66 · function

```
void boost::archive::detail::check_object_versioning()
```

AST · строки 66–81

```
67 Операция — typedef typename mpl::or_< typename mpl::greater< serialization::implementation_level< T >, mpl::int_<serialization::object_serializable> >, typename mpl::equal_to< serialization::version< T >, mpl::int_<0> > > typex;
80 Вызывает BOOST_STATIC_ASSERT(typex::value)
```

<a id="sym-1610871"></a>

## boost::archive::detail::check_object_tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 84 · function

```
void boost::archive::detail::check_object_tracking()
```

AST · строки 84–101

```
87 Вызывает BOOST_STATIC_ASSERT(! boost::is_const< T >::value)
88 Операция — typedef typename mpl::equal_to< serialization::tracking_level< T >, mpl::int_<serialization::track_never> >::type typex;
100 Вызывает BOOST_STATIC_WARNING(typex::value)
```

<a id="sym-1610872"></a>

## boost::archive::detail::check_pointer_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 106 · function

```
void boost::archive::detail::check_pointer_level()
```

AST · строки 106–140

```
109 Операция — typedef typename mpl::or_< typename mpl::greater< serialization::implementation_level< T >, mpl::int_<serialization::object_serializable> >, typename mpl::not_< typename mpl::equal_to< serialization::tracking_level< T >, mpl::int_<serialization::track_selectively> > > > typex;
139 Вызывает BOOST_STATIC_WARNING(typex::value)
```

<a id="sym-1610873"></a>

## boost::archive::detail::check_pointer_tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 143 · function

```
void boost::archive::detail::check_pointer_tracking()
```

AST · строки 143–151

```
144 Операция — typedef typename mpl::greater< serialization::tracking_level< T >, mpl::int_<serialization::track_never> >::type typex;
150 Вызывает BOOST_STATIC_WARNING(typex::value)
```

<a id="sym-1610874"></a>

## boost::archive::detail::check_const_loading

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/check.hpp, строка 154 · function

```
void boost::archive::detail::check_const_loading()
```

AST · строки 154–165

```
155 Операция — typedef typename mpl::or_< typename boost::serialization::is_wrapper< T >, typename mpl::not_< typename boost::is_const< T > > >::type typex;
164 Вызывает BOOST_STATIC_ASSERT(typex::value)
```

<a id="sym-1610875"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 45 · function

```
void boost::archive::detail::common_iarchive::vload(version_type & t)
```

AST · строки 45–47

```
46 Операция — * this->This() >> t
```

<a id="sym-1610876"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 48 · function

```
void boost::archive::detail::common_iarchive::vload(object_id_type & t)
```

AST · строки 48–50

```
49 Операция — * this->This() >> t
```

<a id="sym-1610877"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 51 · function

```
void boost::archive::detail::common_iarchive::vload(class_id_type & t)
```

AST · строки 51–53

```
52 Операция — * this->This() >> t
```

<a id="sym-1610878"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 54 · function

```
void boost::archive::detail::common_iarchive::vload(class_id_optional_type & t)
```

AST · строки 54–56

```
55 Операция — * this->This() >> t
```

<a id="sym-1610879"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 57 · function

```
void boost::archive::detail::common_iarchive::vload(tracking_type & t)
```

AST · строки 57–59

```
58 Операция — * this->This() >> t
```

<a id="sym-1610880"></a>

## boost::archive::detail::common_iarchive::vload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 60 · function

```
void boost::archive::detail::common_iarchive::vload(class_name_type & s)
```

AST · строки 60–62

```
61 Операция — * this->This() >> s
```

<a id="sym-1610881"></a>

## boost::archive::detail::common_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 66 · function

```
void boost::archive::detail::common_iarchive::load_override(T & t)
```

AST · строки 66–68

```
67 Вызывает archive::load(* this->This(), t)
```

<a id="sym-1610882"></a>

## boost::archive::detail::common_iarchive::load_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 71 · function

```
void boost::archive::detail::common_iarchive::load_start(const char *)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1610883"></a>

## boost::archive::detail::common_iarchive::load_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 72 · function

```
void boost::archive::detail::common_iarchive::load_end(const char *)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1610884"></a>

## boost::archive::detail::common_iarchive::common_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_iarchive.hpp, строка 74 · function

```
boost::archive::detail::common_iarchive::common_iarchive(unsigned int flags=0)
```

AST · строки 74–77

```
74 Инициализирует — : basic_iarchive(flags), interface_iarchive<Archive>()
77 Пустое тело функции.
```

<a id="sym-1610885"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 43 · function

```
void boost::archive::detail::common_oarchive::vsave(const version_type t)
```

AST · строки 43–45

```
44 Операция — * this->This() << t
```

<a id="sym-1610886"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 46 · function

```
void boost::archive::detail::common_oarchive::vsave(const object_id_type t)
```

AST · строки 46–48

```
47 Операция — * this->This() << t
```

<a id="sym-1610887"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 49 · function

```
void boost::archive::detail::common_oarchive::vsave(const object_reference_type t)
```

AST · строки 49–51

```
50 Операция — * this->This() << t
```

<a id="sym-1610888"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 52 · function

```
void boost::archive::detail::common_oarchive::vsave(const class_id_type t)
```

AST · строки 52–54

```
53 Операция — * this->This() << t
```

<a id="sym-1610889"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 55 · function

```
void boost::archive::detail::common_oarchive::vsave(const class_id_reference_type t)
```

AST · строки 55–57

```
56 Операция — * this->This() << t
```

<a id="sym-1610890"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 58 · function

```
void boost::archive::detail::common_oarchive::vsave(const class_id_optional_type t)
```

AST · строки 58–60

```
59 Операция — * this->This() << t
```

<a id="sym-1610891"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 61 · function

```
void boost::archive::detail::common_oarchive::vsave(const class_name_type & t)
```

AST · строки 61–63

```
62 Операция — * this->This() << t
```

<a id="sym-1610892"></a>

## boost::archive::detail::common_oarchive::vsave

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 64 · function

```
void boost::archive::detail::common_oarchive::vsave(const tracking_type t)
```

AST · строки 64–66

```
65 Операция — * this->This() << t
```

<a id="sym-1610893"></a>

## boost::archive::detail::common_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 70 · function

```
void boost::archive::detail::common_oarchive::save_override(T & t)
```

AST · строки 70–72

```
71 Вызывает archive::save(* this->This(), t)
```

<a id="sym-1610894"></a>

## boost::archive::detail::common_oarchive::save_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 73 · function

```
void boost::archive::detail::common_oarchive::save_start(const char *)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1610895"></a>

## boost::archive::detail::common_oarchive::save_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 74 · function

```
void boost::archive::detail::common_oarchive::save_end(const char *)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1610896"></a>

## boost::archive::detail::common_oarchive::common_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/common_oarchive.hpp, строка 75 · function

```
boost::archive::detail::common_oarchive::common_oarchive(unsigned int flags=0)
```

AST · строки 75–78

```
75 Инициализирует — : basic_oarchive(flags), interface_oarchive<Archive>()
78 Пустое тело функции.
```

<a id="sym-1610897"></a>

## boost::archive::detail::helper_collection::helper_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 37 · prototype

```
boost::archive::detail::helper_collection::helper_collection(const helper_collection &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610898"></a>

## boost::archive::detail::helper_collection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 38 · prototype

```
helper_collection & boost::archive::detail::helper_collection::operator =(const helper_collection &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1610899"></a>

## boost::archive::detail::helper_collection::make_helper_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 48 · function

```
boost::shared_ptr<void> boost::archive::detail::helper_collection::make_helper_ptr()
```

AST · строки 48–52

```
51 Возвращает boost::make_shared<T>()
```

<a id="sym-1610900"></a>

## boost::archive::detail::helper_collection::predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 62 · function

```
bool boost::archive::detail::helper_collection::predicate::operator ()(helper_value_type const & rhs)
```

Результат определяет оператор == для левого операнда m_ti и правого операнда rhs.first.

AST · строки 62–64

```
63 Возвращает m_ti == rhs.first
```

<a id="sym-1610901"></a>

## boost::archive::detail::helper_collection::predicate::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 65 · function

```
boost::archive::detail::helper_collection::predicate::predicate(const void * ti)
```

AST · строки 65–67

```
65 Инициализирует — : m_ti(ti)
67 Пустое тело функции.
```

<a id="sym-1610902"></a>

## boost::archive::detail::helper_collection::helper_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 70 · function

```
boost::archive::detail::helper_collection::helper_collection()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1610903"></a>

## boost::archive::detail::helper_collection::~helper_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 71 · function

```
boost::archive::detail::helper_collection::~helper_collection()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1610904"></a>

## boost::archive::detail::helper_collection::find_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/helper_collection.hpp, строка 74 · function

```
Helper & boost::archive::detail::helper_collection::find_helper(void * const id=0)
```

Границы Ctags · строки 74–93

```
75 Объявляет — collection::const_iterator it = std::find_if( m_collection.begin(), m_collection.end(), predicate(id) );
82 Объявляет — void * rval = 0;
83 Если (it == m_collection.end())
84   Вызывает m_collection.push_back( std::make_pair(id, make_helper_ptr<Helper>()) )
87   Записывает в rval значение m_collection.back().second.get()
89 Иначе
90   Записывает в rval значение it->second.get()
92 Возвращает *static_cast<Helper *>(rval)
```

<a id="sym-1610905"></a>

## boost::archive::detail::interface_iarchive::interface_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 37 · function

```
boost::archive::detail::interface_iarchive::interface_iarchive()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1610906"></a>

## boost::archive::detail::interface_iarchive::This

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 45 · function

```
Archive * boost::archive::detail::interface_iarchive::This()
```

AST · строки 45–47

```
46 Возвращает static_cast<Archive *>(this)
```

<a id="sym-1610907"></a>

## boost::archive::detail::interface_iarchive::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 51 · function

```
const basic_pointer_iserializer * boost::archive::detail::interface_iarchive::register_type(T * =NULL)
```

Границы Ctags · строки 51–58

```
52 Объявляет — const basic_pointer_iserializer & bpis = boost::serialization::singleton< pointer_iserializer<Archive, T> >::get_const_instance();
56 Вызывает this->This()->register_basic_serializer(bpis.get_basic_serializer())
57 Возвращает & bpis
```

<a id="sym-1610908"></a>

## boost::archive::detail::interface_iarchive::get_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 61 · function

```
Helper & boost::archive::detail::interface_iarchive::get_helper(void * const id=0)
```

AST · строки 61–64

```
62 Объявляет — helper_collection & hc = this->This()->get_helper_collection();
63 Возвращает hc.template find_helper<Helper>(id)
```

<a id="sym-1610909"></a>

## boost::archive::detail::interface_iarchive::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 67 · function

```
Archive & boost::archive::detail::interface_iarchive::operator >>(T & t)
```

Границы Ctags · строки 67–70

```
68 Вызывает this->This()->load_override(t)
69 Возвращает * this->This()
```

<a id="sym-1610910"></a>

## boost::archive::detail::interface_iarchive::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_iarchive.hpp, строка 74 · function

```
Archive & boost::archive::detail::interface_iarchive::operator &(T & t)
```

Границы Ctags · строки 74–76

```
75 Возвращает *(this->This()) >> t
```

<a id="sym-1610911"></a>

## boost::archive::detail::interface_oarchive::interface_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 39 · function

```
boost::archive::detail::interface_oarchive::interface_oarchive()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1610912"></a>

## boost::archive::detail::interface_oarchive::This

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 47 · function

```
Archive * boost::archive::detail::interface_oarchive::This()
```

AST · строки 47–49

```
48 Возвращает static_cast<Archive*>(this)
```

<a id="sym-1610913"></a>

## boost::archive::detail::interface_oarchive::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 53 · function

```
const basic_pointer_oserializer * boost::archive::detail::interface_oarchive::register_type(const T * =NULL)
```

AST · строки 53–60

```
54 Объявляет — const basic_pointer_oserializer & bpos = boost::serialization::singleton< pointer_oserializer<Archive, T> >::get_const_instance();
58 Вызывает this->This()->register_basic_serializer(bpos.get_basic_serializer())
59 Возвращает & bpos
```

<a id="sym-1610914"></a>

## boost::archive::detail::interface_oarchive::get_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 64 · function

```
Helper & boost::archive::detail::interface_oarchive::get_helper(void * const id=0)
```

AST · строки 64–67

```
65 Объявляет — helper_collection & hc = this->This()->get_helper_collection();
66 Возвращает hc.template find_helper<Helper>(id)
```

<a id="sym-1610915"></a>

## boost::archive::detail::interface_oarchive::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 70 · function

```
Archive & boost::archive::detail::interface_oarchive::operator <<(const T & t)
```

Границы Ctags · строки 70–73

```
71 Вызывает this->This()->save_override(t)
72 Возвращает * this->This()
```

<a id="sym-1610916"></a>

## boost::archive::detail::interface_oarchive::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/interface_oarchive.hpp, строка 77 · function

```
Archive & boost::archive::detail::interface_oarchive::operator &(const T & t)
```

Границы Ctags · строки 77–79

```
78 Возвращает * this ->This() << t
```

<a id="sym-1610917"></a>

## boost::archive::load_access::load_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 109 · function

```
void boost::archive::load_access::load_primitive(Archive & ar,T & t)
```

Передаёт управление ar.load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает ar.load(t)
```

<a id="sym-1610918"></a>

## boost::archive::detail::iserializer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 125 · function

```
void boost::archive::detail::iserializer::destroy(void * address) const
```

AST · строки 125–127

```
126 Вызывает boost::serialization::access::destroy(static_cast<T *>(address))
```

<a id="sym-1610919"></a>

## boost::archive::detail::iserializer::iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 129 · function

```
boost::archive::detail::iserializer::iserializer()
```

AST · строки 129–136

```
129 Инициализирует — : basic_iserializer( boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance() )
136 Пустое тело функции.
```

<a id="sym-1610920"></a>

## boost::archive::detail::iserializer::load_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 137 · prototype

```
BOOST_DLLEXPORT void boost::archive::detail::iserializer::load_object_data(basic_iarchive & ar,void * x,const unsigned int file_version) const
```

[Разбор связанной реализации](symbols-1611.md#sym-1610926)

<a id="sym-1610921"></a>

## boost::archive::detail::iserializer::class_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 142 · function

```
bool boost::archive::detail::iserializer::class_info() const
```

AST · строки 142–145

```
143 Возвращает boost::serialization::implementation_level< T >::value >= boost::serialization::object_class_info
```

<a id="sym-1610922"></a>

## boost::archive::detail::iserializer::tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 146 · function

```
bool boost::archive::detail::iserializer::tracking(const unsigned int) const
```

AST · строки 146–152

```
147 Возвращает boost::serialization::tracking_level< T >::value == boost::serialization::track_always || ( boost::serialization::tracking_level< T >::value == boost::serialization::track_selectively && serialized_as_pointer())
```

<a id="sym-1610923"></a>

## boost::archive::detail::iserializer::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 153 · function

```
version_type boost::archive::detail::iserializer::version() const
```

Возвращает результат version_type с аргументами ::boost::serialization::version< T >::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает version_type(::boost::serialization::version< T >::value)
```

<a id="sym-1610924"></a>

## boost::archive::detail::iserializer::is_polymorphic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 156 · function

```
bool boost::archive::detail::iserializer::is_polymorphic() const
```

AST · строки 156–158

```
157 Возвращает boost::is_polymorphic< T >::value
```

<a id="sym-1610925"></a>

## boost::archive::detail::iserializer::~iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 159 · function

```
boost::archive::detail::iserializer::~iserializer()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1610926"></a>

## boost::archive::detail::iserializer::load_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 167 · function

```
BOOST_DLLEXPORT void boost::archive::detail::iserializer::load_object_data(basic_iarchive & ar,void * x,const unsigned int file_version) const
```

AST · строки 167–194

```
177 Ветка препроцессора — #if 1
179   Если (file_version > static_cast<const unsigned int>(version()))
180     Вызывает boost::serialization::throw_exception( archive::archive_exception( boost::archive::archive_exception::unsupported_class_version, get_debug_info() ) )
189 Вызывает boost::serialization::serialize_adl( boost::serialization::smart_cast_reference<Archive &>(ar), * static_cast<T *>(x), file_version )
```

<a id="sym-1610927"></a>

## boost::archive::detail::heap_allocation::invoke_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 215 · function

```
T * boost::archive::detail::heap_allocation::invoke_new()
```

AST с фрагментами · строки 215–217

```
216 Возвращает static_cast<T *>(operator new(sizeof(T)))
```

<a id="sym-1610928"></a>

## boost::archive::detail::heap_allocation::invoke_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 218 · function

```
void boost::archive::detail::heap_allocation::invoke_delete(T * t)
```

AST с фрагментами · строки 218–220

```
219 Фрагмент с неоднозначным синтаксисом — (operator delete(t))
219 Операция — ;
```

<a id="sym-1610929"></a>

## boost::archive::detail::heap_allocation::heap_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 269 · function

```
boost::archive::detail::heap_allocation::heap_allocation()
```

AST · строки 269–271

```
270 Записывает в m_p значение invoke_new()
```

<a id="sym-1610930"></a>

## boost::archive::detail::heap_allocation::~heap_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 272 · function

```
boost::archive::detail::heap_allocation::~heap_allocation()
```

AST · строки 272–275

```
273 Если (0 != m_p)
274   Вызывает invoke_delete(m_p)
```

<a id="sym-1610931"></a>

## boost::archive::detail::heap_allocation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 276 · function

```
T * boost::archive::detail::heap_allocation::get() const
```

AST · строки 276–278

```
277 Возвращает m_p
```

<a id="sym-1610932"></a>

## boost::archive::detail::heap_allocation::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 280 · function

```
T * boost::archive::detail::heap_allocation::release()
```

AST · строки 280–284

```
281 Объявляет — T* p = m_p;
282 Записывает в m_p значение 0
283 Возвращает p
```

<a id="sym-1610933"></a>

## boost::archive::detail::pointer_iserializer::heap_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 294 · function

```
void * boost::archive::detail::pointer_iserializer::heap_allocation() const
```

AST · строки 294–299

```
295 Объявляет — detail::heap_allocation<T> h;
296 Объявляет — T * t = h.get();
297 Вызывает h.release()
298 Возвращает t
```

<a id="sym-1610934"></a>

## boost::archive::detail::pointer_iserializer::get_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 300 · function

```
const basic_iserializer & boost::archive::detail::pointer_iserializer::get_basic_serializer() const
```

Границы Ctags · строки 300–304

```
301 Возвращает boost::serialization::singleton< iserializer<Archive, T> >::get_const_instance()
```

<a id="sym-1610935"></a>

## boost::archive::detail::pointer_iserializer::load_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 305 · prototype

```
BOOST_DLLEXPORT void boost::archive::detail::pointer_iserializer::load_object_ptr(basic_iarchive & ar,void * x,const unsigned int file_version) const
```

[Разбор связанной реализации](symbols-1611.md#sym-1610937)

<a id="sym-1610936"></a>

## boost::archive::detail::pointer_iserializer::pointer_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 312 · prototype

```
boost::archive::detail::pointer_iserializer::pointer_iserializer()
```

[Разбор связанной реализации](symbols-1611.md#sym-1610938)

Комментарий исходника

```
this should always be a singleton so make the constructor protected
```

<a id="sym-1610937"></a>

## boost::archive::detail::pointer_iserializer::load_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 323 · function

```
BOOST_DLLEXPORT void boost::archive::detail::pointer_iserializer::load_object_ptr(basic_iarchive & ar,void * t,const unsigned int file_version) const
```

AST с фрагментами · строки 323–357

```
329 Объявляет — Archive & ar_impl = boost::serialization::smart_cast_reference<Archive &>(ar);
338 Операция — BOOST_TRY { // this addresses an obscure situation that occurs when // load_constructor de-serializes something through a pointer. ar.next_object_pointer(t)
342 Вызывает boost::serialization::load_construct_data_adl<Archive, T>( ar_impl, static_cast<T *>(t), file_version )
```

<a id="sym-1610938"></a>

## boost::archive::detail::pointer_iserializer::pointer_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 360 · function

```
boost::archive::detail::pointer_iserializer::pointer_iserializer()
```

AST · строки 360–372

```
360 Инициализирует — : basic_pointer_iserializer( boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance() )
368 Вызывает boost::serialization::singleton< iserializer<Archive, T> >::get_mutable_instance().set_bpis(this)
371 Вызывает archive_serializer_map<Archive>::insert(this)
```

<a id="sym-1610939"></a>

## boost::archive::detail::pointer_iserializer::~pointer_iserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 375 · function

```
boost::archive::detail::pointer_iserializer::~pointer_iserializer()
```

AST · строки 375–377

```
376 Вызывает archive_serializer_map<Archive>::erase(this)
```

<a id="sym-1610940"></a>

## boost::archive::detail::load_non_pointer_type::load_primitive::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 385 · function

```
void boost::archive::detail::load_non_pointer_type::load_primitive::invoke(Archive & ar,T & t)
```

Передаёт управление load_access::load_primitive с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 385–387

```
386 Вызывает load_access::load_primitive(ar, t)
```

<a id="sym-1610941"></a>

## boost::archive::detail::load_non_pointer_type::load_only::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 393 · function

```
void boost::archive::detail::load_non_pointer_type::load_only::invoke(Archive & ar,const T & t)
```

AST · строки 393–402

```
397 Вызывает boost::serialization::serialize_adl( ar, const_cast<T &>(t), boost::serialization::version< T >::value )
```

<a id="sym-1610942"></a>

## boost::archive::detail::load_non_pointer_type::load_standard::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 409 · function

```
void boost::archive::detail::load_non_pointer_type::load_standard::invoke(Archive & ar,const T & t)
```

AST · строки 409–417

```
410 Объявляет — void * x = boost::addressof(const_cast<T &>(t));
411 Вызывает ar.load_object( x, boost::serialization::singleton< iserializer<Archive, T> >::get_const_instance() )
```

<a id="sym-1610943"></a>

## boost::archive::detail::load_non_pointer_type::load_conditional::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 422 · function

```
void boost::archive::detail::load_non_pointer_type::load_conditional::invoke(Archive & ar,T & t)
```

Передаёт управление load_standard::invoke с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 422–427

```
424 Вызывает load_standard::invoke(ar, t)
```

<a id="sym-1610944"></a>

## boost::archive::detail::load_non_pointer_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 431 · function

```
void boost::archive::detail::load_non_pointer_type::invoke(Archive & ar,T & t)
```

AST с фрагментами · строки 431–464

```
432 Операция — typedef typename mpl::eval_if< // if its primitive mpl::equal_to< boost::serialization::implementation_level< T >, mpl::int_<boost::serialization::primitive_type> >, mpl::identity<load_primitive>, // else typename mpl::eval_if< // class info / version mpl::greater_equal< boost::serialization::implementation_level< T >, mpl::int_<boost::serialization::object_class_info> >, // do standard load mpl::identity<load_standard>, // else typename mpl::eval_if< // no tracking mpl::equal_to< boost::serialization::tracking_level< T >, mpl::int_<boost::serialization::track_never> >, // do a fast load mpl::identity<load_only>, // else // do a fast load only tracking is turned off mpl::identity<load_conditional> > > >::type typex;
461 Вызывает check_object_versioning< T >()
462 Вызывает check_object_level< T >()
463 Вызывает typex::invoke(ar, t)
```

<a id="sym-1610945"></a>

## boost::archive::detail::load_pointer_type::abstract::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 472 · function

```
const basic_pointer_iserializer * boost::archive::detail::load_pointer_type::abstract::register_type(Archive &)
```

AST · строки 472–476

```
474 Вызывает BOOST_STATIC_ASSERT(boost::is_polymorphic< T >::value)
475 Возвращает static_cast<basic_pointer_iserializer *>(NULL)
```

<a id="sym-1610946"></a>

## boost::archive::detail::load_pointer_type::non_abstract::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 482 · function

```
const basic_pointer_iserializer * boost::archive::detail::load_pointer_type::non_abstract::register_type(Archive & ar)
```

AST · строки 482–484

```
483 Возвращает ar.register_type(static_cast<T *>(NULL))
```

<a id="sym-1610947"></a>

## boost::archive::detail::load_pointer_type::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 488 · function

```
const basic_pointer_iserializer * boost::archive::detail::load_pointer_type::register_type(Archive & ar,const T * const)
```

AST · строки 488–500

```
493 Операция — typedef typename mpl::eval_if< boost::serialization::is_abstract<const T>, boost::mpl::identity<abstract>, boost::mpl::identity<non_abstract> >::type typex;
499 Возвращает typex::template register_type< T >(ar)
```

<a id="sym-1610948"></a>

## boost::archive::detail::load_pointer_type::pointer_tweak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 503 · function

```
T * boost::archive::detail::load_pointer_type::pointer_tweak(const boost::serialization::extended_type_info & eti,void const * const t,const T &)
```

AST · строки 503–524

```
509 Объявляет — void * upcast = const_cast<void *>( boost::serialization::void_upcast( eti, boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance(), t ) );
519 Если (NULL == upcast)
520   Вызывает boost::serialization::throw_exception( archive_exception(archive_exception::unregistered_class) )
523 Возвращает static_cast<T *>(upcast)
```

<a id="sym-1610949"></a>

## boost::archive::detail::load_pointer_type::check_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 527 · function

```
void boost::archive::detail::load_pointer_type::check_load(T * const)
```

AST · строки 527–530

```
528 Вызывает check_pointer_level< T >()
529 Вызывает check_pointer_tracking< T >()
```

<a id="sym-1610950"></a>

## boost::archive::detail::load_pointer_type::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 533 · function

```
const basic_pointer_iserializer * boost::archive::detail::load_pointer_type::find(const boost::serialization::extended_type_info & type)
```

AST · строки 533–537

```
534 Возвращает static_cast<const basic_pointer_iserializer *>( archive_serializer_map<Archive>::find(type) )
```

<a id="sym-1610951"></a>

## boost::archive::detail::load_pointer_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 540 · function

```
void boost::archive::detail::load_pointer_type::invoke(Archive & ar,Tptr & t)
```

AST · строки 540–556

```
541 Вызывает check_load(t)
542 Объявляет — const basic_pointer_iserializer * bpis_ptr = register_type(ar, t);
543 Объявляет — const basic_pointer_iserializer * newbpis_ptr = ar.load_pointer( // note major hack here !!! // I tried every way to convert Tptr &t (where Tptr might // include const) to void * &. This is the only way // I could make it work. RR (void * & )t, bpis_ptr, find );
553 Если (newbpis_ptr != bpis_ptr)
554   Записывает в t значение pointer_tweak(newbpis_ptr->get_eti(), t, *t)
```

<a id="sym-1610952"></a>

## boost::archive::detail::load_enum_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 562 · function

```
void boost::archive::detail::load_enum_type::invoke(Archive & ar,T & t)
```

AST · строки 562–567

```
564 Объявляет — int i;
565 Операция — ar >> boost::serialization::make_nvp(NULL, i)
566 Записывает в t значение static_cast< T >(i)
```

<a id="sym-1610953"></a>

## boost::archive::detail::load_array_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 573 · function

```
void boost::archive::detail::load_array_type::invoke(Archive & ar,T & t)
```

AST · строки 573–600

```
574 Операция — typedef typename remove_extent< T >::type value_type;
580 Объявляет — std::size_t current_count = sizeof(t) / ( static_cast<char *>(static_cast<void *>(&t[1])) - static_cast<char *>(static_cast<void *>(&t[0])) );
584 Объявляет — boost::serialization::collection_size_type count;
585 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
586 Если (static_cast<std::size_t>(count) > current_count)
587   Вызывает boost::serialization::throw_exception( archive::archive_exception( boost::archive::archive_exception::array_size_too_short ) )
593 Операция — ar >> serialization::make_array< value_type, boost::serialization::collection_size_type >( static_cast<value_type *>(&t[0]), count )
```

<a id="sym-1610954"></a>

## boost::archive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/iserializer.hpp, строка 606 · function

```
void boost::archive::load(Archive & ar,T & t)
```

AST с фрагментами · строки 606–627

```
611 Вызывает detail::check_const_loading< T >()
612 Операция — typedef typename mpl::eval_if<is_pointer< T >, mpl::identity<detail::load_pointer_type<Archive> > ,//else typename mpl::eval_if<is_array< T >, mpl::identity<detail::load_array_type<Archive> > ,//else typename mpl::eval_if<is_enum< T >, mpl::identity<detail::load_enum_type<Archive> > ,//else mpl::identity<detail::load_non_pointer_type<Archive> > > > >::type typex;
626 Вызывает typex::invoke(ar, t)
```

<a id="sym-1610955"></a>

## boost::archive::save_access::end_preamble

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 89 · function

```
void boost::archive::save_access::end_preamble(Archive & ar)
```

Передаёт управление ar.end_preamble без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает ar.end_preamble()
```

<a id="sym-1610956"></a>

## boost::archive::save_access::save_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 93 · function

```
void boost::archive::save_access::save_primitive(Archive & ar,const T & t)
```

AST · строки 93–96

```
94 Вызывает ar.end_preamble()
95 Вызывает ar.save(t)
```

<a id="sym-1610957"></a>

## boost::archive::detail::oserializer::oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 113 · function

```
BOOST_DLLEXPORT boost::archive::detail::oserializer::oserializer()
```

AST · строки 113–120

```
113 Инициализирует — : basic_oserializer( boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance() )
120 Пустое тело функции.
```

<a id="sym-1610958"></a>

## boost::archive::detail::oserializer::save_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 121 · prototype

```
BOOST_DLLEXPORT void boost::archive::detail::oserializer::save_object_data(basic_oarchive & ar,const void * x) const
```

[Разбор связанной реализации](symbols-1611.md#sym-1610964)

<a id="sym-1610959"></a>

## boost::archive::detail::oserializer::class_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 125 · function

```
bool boost::archive::detail::oserializer::class_info() const
```

AST · строки 125–128

```
126 Возвращает boost::serialization::implementation_level< T >::value >= boost::serialization::object_class_info
```

<a id="sym-1610960"></a>

## boost::archive::detail::oserializer::tracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 129 · function

```
bool boost::archive::detail::oserializer::tracking(const unsigned int) const
```

AST · строки 129–133

```
130 Возвращает boost::serialization::tracking_level< T >::value == boost::serialization::track_always || (boost::serialization::tracking_level< T >::value == boost::serialization::track_selectively && serialized_as_pointer())
```

<a id="sym-1610961"></a>

## boost::archive::detail::oserializer::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 134 · function

```
version_type boost::archive::detail::oserializer::version() const
```

Возвращает результат version_type с аргументами ::boost::serialization::version< T >::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает version_type(::boost::serialization::version< T >::value)
```

<a id="sym-1610962"></a>

## boost::archive::detail::oserializer::is_polymorphic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 137 · function

```
bool boost::archive::detail::oserializer::is_polymorphic() const
```

AST · строки 137–139

```
138 Возвращает boost::is_polymorphic< T >::value
```

<a id="sym-1610963"></a>

## boost::archive::detail::oserializer::~oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 140 · function

```
boost::archive::detail::oserializer::~oserializer()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1610964"></a>

## boost::archive::detail::oserializer::save_object_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 148 · function

```
BOOST_DLLEXPORT void boost::archive::detail::oserializer::save_object_data(basic_oarchive & ar,const void * x) const
```

AST · строки 148–160

```
154 Вызывает BOOST_STATIC_ASSERT(boost::is_const< T >::value == false)
155 Вызывает boost::serialization::serialize_adl( boost::serialization::smart_cast_reference<Archive &>(ar), * static_cast<T *>(const_cast<void *>(x)), version() )
```

<a id="sym-1610965"></a>

## boost::archive::detail::pointer_oserializer::get_basic_serializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 173 · function

```
const basic_oserializer & boost::archive::detail::pointer_oserializer::get_basic_serializer() const
```

AST · строки 173–177

```
174 Возвращает boost::serialization::singleton< oserializer<Archive, T> >::get_const_instance()
```

<a id="sym-1610966"></a>

## boost::archive::detail::pointer_oserializer::save_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 178 · prototype

```
BOOST_DLLEXPORT void boost::archive::detail::pointer_oserializer::save_object_ptr(basic_oarchive & ar,const void * x) const
```

[Разбор связанной реализации](symbols-1611.md#sym-1610968)

<a id="sym-1610967"></a>

## boost::archive::detail::pointer_oserializer::pointer_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 183 · prototype

```
boost::archive::detail::pointer_oserializer::pointer_oserializer()
```

[Разбор связанной реализации](symbols-1611.md#sym-1610969)

<a id="sym-1610968"></a>

## boost::archive::detail::pointer_oserializer::save_object_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 192 · function

```
BOOST_DLLEXPORT void boost::archive::detail::pointer_oserializer::save_object_ptr(basic_oarchive & ar,const void * x) const
```

AST · строки 192–209

```
196 Вызывает BOOST_ASSERT(NULL != x)
199 Объявляет — T * t = static_cast<T *>(const_cast<void *>(x));
200 Объявляет — const unsigned int file_version = boost::serialization::version< T >::value;
201 Объявляет — Archive & ar_impl = boost::serialization::smart_cast_reference<Archive &>(ar);
203 Вызывает boost::serialization::save_construct_data_adl<Archive, T>( ar_impl, t, file_version )
208 Операция — ar_impl << boost::serialization::make_nvp(NULL, * t)
```

<a id="sym-1610969"></a>

## boost::archive::detail::pointer_oserializer::pointer_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 212 · function

```
boost::archive::detail::pointer_oserializer::pointer_oserializer()
```

AST · строки 212–225

```
212 Инициализирует — : basic_pointer_oserializer( boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance() )
221 Вызывает boost::serialization::singleton< oserializer<Archive, T> >::get_mutable_instance().set_bpos(this)
224 Вызывает archive_serializer_map<Archive>::insert(this)
```

<a id="sym-1610970"></a>

## boost::archive::detail::pointer_oserializer::~pointer_oserializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 228 · function

```
boost::archive::detail::pointer_oserializer::~pointer_oserializer()
```

AST · строки 228–230

```
229 Вызывает archive_serializer_map<Archive>::erase(this)
```

<a id="sym-1610971"></a>

## boost::archive::detail::save_non_pointer_type::save_primitive::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 238 · function

```
void boost::archive::detail::save_non_pointer_type::save_primitive::invoke(Archive & ar,const T & t)
```

Передаёт управление save_access::save_primitive с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 238–240

```
239 Вызывает save_access::save_primitive(ar, t)
```

<a id="sym-1610972"></a>

## boost::archive::detail::save_non_pointer_type::save_only::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 245 · function

```
void boost::archive::detail::save_non_pointer_type::save_only::invoke(Archive & ar,const T & t)
```

AST · строки 245–253

```
248 Вызывает boost::serialization::serialize_adl( ar, const_cast<T &>(t), ::boost::serialization::version< T >::value )
```

<a id="sym-1610973"></a>

## boost::archive::detail::save_non_pointer_type::save_standard::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 259 · function

```
void boost::archive::detail::save_non_pointer_type::save_standard::invoke(Archive & ar,const T & t)
```

AST · строки 259–266

```
260 Вызывает ar.save_object( boost::addressof(t), boost::serialization::singleton< oserializer<Archive, T> >::get_const_instance() )
```

<a id="sym-1610974"></a>

## boost::archive::detail::save_non_pointer_type::save_conditional::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 275 · function

```
void boost::archive::detail::save_non_pointer_type::save_conditional::invoke(Archive & ar,const T & t)
```

Передаёт управление save_standard::invoke с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 275–280

```
277 Вызывает save_standard::invoke(ar, t)
```

<a id="sym-1610975"></a>

## boost::archive::detail::save_non_pointer_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 285 · function

```
void boost::archive::detail::save_non_pointer_type::invoke(Archive & ar,const T & t)
```

AST с фрагментами · строки 285–318

```
286 Операция — typedef typename mpl::eval_if< // if its primitive mpl::equal_to< boost::serialization::implementation_level< T >, mpl::int_<boost::serialization::primitive_type> >, mpl::identity<save_primitive>, // else typename mpl::eval_if< // class info / version mpl::greater_equal< boost::serialization::implementation_level< T >, mpl::int_<boost::serialization::object_class_info> >, // do standard save mpl::identity<save_standard>, // else typename mpl::eval_if< // no tracking mpl::equal_to< boost::serialization::tracking_level< T >, mpl::int_<boost::serialization::track_never> >, // do a fast save mpl::identity<save_only>, // else // do a fast save only tracking is turned off mpl::identity<save_conditional> > > >::type typex;
316 Вызывает check_object_versioning< T >()
317 Вызывает typex::invoke(ar, t)
```

<a id="sym-1610976"></a>

## boost::archive::detail::save_non_pointer_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 320 · function

```
void boost::archive::detail::save_non_pointer_type::invoke(Archive & ar,T & t)
```

AST · строки 320–324

```
321 Вызывает check_object_level< T >()
322 Вызывает check_object_tracking< T >()
323 Вызывает invoke(ar, const_cast<const T &>(t))
```

<a id="sym-1610977"></a>

## boost::archive::detail::save_pointer_type::abstract::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 332 · function

```
const basic_pointer_oserializer * boost::archive::detail::save_pointer_type::abstract::register_type(Archive &)
```

AST · строки 332–336

```
334 Вызывает BOOST_STATIC_ASSERT(boost::is_polymorphic< T >::value)
335 Возвращает NULL
```

<a id="sym-1610978"></a>

## boost::archive::detail::save_pointer_type::non_abstract::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 342 · function

```
const basic_pointer_oserializer * boost::archive::detail::save_pointer_type::non_abstract::register_type(Archive & ar)
```

AST · строки 342–344

```
343 Возвращает ar.register_type(static_cast<T *>(NULL))
```

<a id="sym-1610979"></a>

## boost::archive::detail::save_pointer_type::register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 348 · function

```
const basic_pointer_oserializer * boost::archive::detail::save_pointer_type::register_type(Archive & ar,T * const)
```

AST · строки 348–360

```
353 Операция — typedef typename mpl::eval_if< boost::serialization::is_abstract< T >, mpl::identity<abstract>, mpl::identity<non_abstract> >::type typex;
359 Возвращает typex::template register_type< T >(ar)
```

<a id="sym-1610980"></a>

## boost::archive::detail::save_pointer_type::non_polymorphic::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 365 · function

```
void boost::archive::detail::save_pointer_type::non_polymorphic::save(Archive & ar,T & t)
```

AST · строки 365–375

```
369 Объявляет — const basic_pointer_oserializer & bpos = boost::serialization::singleton< pointer_oserializer<Archive, T> >::get_const_instance();
374 Вызывает ar.save_pointer(& t, & bpos)
```

<a id="sym-1610981"></a>

## boost::archive::detail::save_pointer_type::polymorphic::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 381 · function

```
void boost::archive::detail::save_pointer_type::polymorphic::save(Archive & ar,T & t)
```

AST · строки 381–454

```
385 Объявляет — typename boost::serialization::type_info_implementation< T >::type const & i = boost::serialization::singleton< typename boost::serialization::type_info_implementation< T >::type >::get_const_instance();
392 Объявляет — boost::serialization::extended_type_info const * const this_type = & i;
396 Вызывает BOOST_ASSERT(NULL != this_type)
398 Объявляет — const boost::serialization::extended_type_info * true_type = i.get_derived_extended_type_info(t);
403 Если (NULL == true_type)
404   Вызывает boost::serialization::throw_exception( archive_exception( archive_exception::unregistered_class, "derived class not registered or exported" ) )
413 Объявляет — const void *vp = static_cast<const void *>(&t);
414 Если (*this_type == *true_type)
415   Объявляет — const basic_pointer_oserializer * bpos = register_type(ar, &t);
416   Вызывает ar.save_pointer(vp, bpos)
417   Завершает вызов без значения
421 Записывает в vp значение serialization::void_downcast( *true_type, *this_type, static_cast<const void *>(&t) )
426 Если (NULL == vp)
427   Вызывает boost::serialization::throw_exception( archive_exception( archive_exception::unregistered_cast, true_type->get_debug_info(), this_type->get_debug_info() ) )
439 Объявляет — const basic_pointer_oserializer * bpos = static_cast<const basic_pointer_oserializer *>( boost::serialization::singleton< archive_serializer_map<Archive> >::get_const_instance().find(*true_type) );
445 Вызывает BOOST_ASSERT(NULL != bpos)
446 Если (NULL == bpos)
447   Вызывает boost::serialization::throw_exception( archive_exception( archive_exception::unregistered_class, "derived class not registered or exported" ) )
453 Вызывает ar.save_pointer(vp, bpos)
```

<a id="sym-1610982"></a>

## boost::archive::detail::save_pointer_type::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 458 · function

```
void boost::archive::detail::save_pointer_type::save(Archive & ar,const T & t)
```

AST · строки 458–470

```
462 Вызывает check_pointer_level< T >()
463 Вызывает check_pointer_tracking< T >()
464 Операция — typedef typename mpl::eval_if< is_polymorphic< T >, mpl::identity<polymorphic>, mpl::identity<non_polymorphic> >::type type;
469 Вызывает type::save(ar, const_cast<T &>(t))
```

<a id="sym-1610983"></a>

## boost::archive::detail::save_pointer_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 473 · function

```
void boost::archive::detail::save_pointer_type::invoke(Archive & ar,const TPtr t)
```

AST · строки 473–483

```
474 Вызывает register_type(ar, t)
475 Если (NULL == t)
476   Объявляет — basic_oarchive & boa = boost::serialization::smart_cast_reference<basic_oarchive &>(ar);
478   Вызывает boa.save_null_pointer()
479   Вызывает save_access::end_preamble(ar)
480   Завершает вызов без значения
482 Вызывает save(ar, * t)
```

<a id="sym-1610984"></a>

## boost::archive::detail::save_enum_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 490 · function

```
void boost::archive::detail::save_enum_type::invoke(Archive & ar,const T & t)
```

AST · строки 490–494

```
492 Объявляет — const int i = static_cast<int>(t);
493 Операция — ar << boost::serialization::make_nvp(NULL, i)
```

<a id="sym-1610985"></a>

## boost::archive::detail::save_array_type::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 501 · function

```
void boost::archive::detail::save_array_type::invoke(Archive & ar,const T & t)
```

AST · строки 501–520

```
502 Операция — typedef typename boost::remove_extent< T >::type value_type;
504 Вызывает save_access::end_preamble(ar)
506 Объявляет — std::size_t c = sizeof(t) / ( static_cast<const char *>(static_cast<const void *>(&t[1])) - static_cast<const char *>(static_cast<const void *>(&t[0])) );
510 Объявляет — boost::serialization::collection_size_type count(c);
511 Операция — ar << BOOST_SERIALIZATION_NVP(count)
513 Операция — ar << serialization::make_array< const value_type, boost::serialization::collection_size_type >( static_cast<const value_type *>(&t[0]), count )
```

<a id="sym-1610986"></a>

## boost::archive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/oserializer.hpp, строка 526 · function

```
void boost::archive::save(Archive & ar,T & t)
```

AST с фрагментами · строки 526–542

```
527 Операция — typedef typename mpl::eval_if<is_pointer< T >, mpl::identity<detail::save_pointer_type<Archive> >, //else typename mpl::eval_if<is_enum< T >, mpl::identity<detail::save_enum_type<Archive> >, //else typename mpl::eval_if<is_array< T >, mpl::identity<detail::save_array_type<Archive> >, //else mpl::identity<detail::save_non_pointer_type<Archive> > > > >::type typex;
541 Вызывает typex::invoke(ar, t)
```

<a id="sym-1610987"></a>

## boost::archive::detail::polymorphic_iarchive_route::load_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 59 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load_object(void * t,const basic_iserializer & bis)
```

Передаёт управление ArchiveImplementation::load_object с аргументами t, bis. Сам вызов записан как отдельная инструкция.

AST · строки 59–64

```
63 Вызывает ArchiveImplementation::load_object(t, bis)
```

<a id="sym-1610988"></a>

## boost::archive::detail::polymorphic_iarchive_route::load_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 65 · function

```
const basic_pointer_iserializer * boost::archive::detail::polymorphic_iarchive_route::load_pointer(void * & t,const basic_pointer_iserializer * bpis_ptr,const basic_pointer_iserializer * (* finder)(const boost::serialization::extended_type_info & type))
```

Возвращает результат ArchiveImplementation::load_pointer с аргументами t, bpis_ptr, finder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–73

```
72 Возвращает ArchiveImplementation::load_pointer(t, bpis_ptr, finder)
```

<a id="sym-1610989"></a>

## boost::archive::detail::polymorphic_iarchive_route::set_library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 74 · function

```
void boost::archive::detail::polymorphic_iarchive_route::set_library_version(boost::serialization::library_version_type archive_library_version)
```

Передаёт управление ArchiveImplementation::set_library_version с аргументами archive_library_version. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает ArchiveImplementation::set_library_version(archive_library_version)
```

<a id="sym-1610990"></a>

## boost::archive::detail::polymorphic_iarchive_route::get_library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 77 · function

```
boost::serialization::library_version_type boost::archive::detail::polymorphic_iarchive_route::get_library_version() const
```

Возвращает результат ArchiveImplementation::get_library_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает ArchiveImplementation::get_library_version()
```

<a id="sym-1610991"></a>

## boost::archive::detail::polymorphic_iarchive_route::get_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 80 · function

```
unsigned int boost::archive::detail::polymorphic_iarchive_route::get_flags() const
```

Возвращает результат ArchiveImplementation::get_flags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает ArchiveImplementation::get_flags()
```

<a id="sym-1610992"></a>

## boost::archive::detail::polymorphic_iarchive_route::delete_created_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 83 · function

```
void boost::archive::detail::polymorphic_iarchive_route::delete_created_pointers()
```

Передаёт управление ArchiveImplementation::delete_created_pointers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает ArchiveImplementation::delete_created_pointers()
```

<a id="sym-1610993"></a>

## boost::archive::detail::polymorphic_iarchive_route::reset_object_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 86 · function

```
void boost::archive::detail::polymorphic_iarchive_route::reset_object_address(const void * new_address,const void * old_address)
```

Передаёт управление ArchiveImplementation::reset_object_address с аргументами new_address, old_address. Сам вызов записан как отдельная инструкция.

AST · строки 86–91

```
90 Вызывает ArchiveImplementation::reset_object_address(new_address, old_address)
```

<a id="sym-1610994"></a>

## boost::archive::detail::polymorphic_iarchive_route::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 92 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load_binary(void * t,std::size_t size)
```

Передаёт управление ArchiveImplementation::load_binary с аргументами t, size. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает ArchiveImplementation::load_binary(t, size)
```

<a id="sym-1610995"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 96 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(bool & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает ArchiveImplementation::load(t)
```

<a id="sym-1610996"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 99 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(char & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 99–101

```
100 Вызывает ArchiveImplementation::load(t)
```

<a id="sym-1610997"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 102 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(signed char & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 102–104

```
103 Вызывает ArchiveImplementation::load(t)
```

<a id="sym-1610998"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 105 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(unsigned char & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает ArchiveImplementation::load(t)
```

<a id="sym-1610999"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 110 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(wchar_t & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает ArchiveImplementation::load(t)
```

<a id="sym-1611000"></a>

## boost::archive::detail::polymorphic_iarchive_route::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/archive/detail/polymorphic_iarchive_route.hpp, строка 115 · function

```
void boost::archive::detail::polymorphic_iarchive_route::load(short & t)
```

Передаёт управление ArchiveImplementation::load с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 115–117

```
116 Вызывает ArchiveImplementation::load(t)
```

