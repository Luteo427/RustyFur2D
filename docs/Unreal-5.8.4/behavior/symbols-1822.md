# Записи 1821001–1822000

[По модулям](README.md) · [Предыдущий том](symbols-1821.md) · [Следующий том](symbols-1823.md)

<a id="sym-1821001"></a>

## testing::Ne

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3936 · function

```
internal::Ne2Matcher testing::Ne()
```

Возвращает результат internal::Ne2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3936–3936

```
3936 Возвращает internal::Ne2Matcher()
```

<a id="sym-1821002"></a>

## testing::FloatEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3940 · function

```
internal::FloatingEq2Matcher<float> testing::FloatEq()
```

AST · строки 3940–3942

```
3941 Возвращает internal::FloatingEq2Matcher<float>()
```

<a id="sym-1821003"></a>

## testing::DoubleEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3946 · function

```
internal::FloatingEq2Matcher<double> testing::DoubleEq()
```

AST · строки 3946–3948

```
3947 Возвращает internal::FloatingEq2Matcher<double>()
```

<a id="sym-1821004"></a>

## testing::NanSensitiveFloatEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3952 · function

```
internal::FloatingEq2Matcher<float> testing::NanSensitiveFloatEq()
```

AST · строки 3952–3954

```
3953 Возвращает internal::FloatingEq2Matcher<float>(true)
```

<a id="sym-1821005"></a>

## testing::NanSensitiveDoubleEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3958 · function

```
internal::FloatingEq2Matcher<double> testing::NanSensitiveDoubleEq()
```

AST · строки 3958–3960

```
3959 Возвращает internal::FloatingEq2Matcher<double>(true)
```

<a id="sym-1821006"></a>

## testing::FloatNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3964 · function

```
internal::FloatingEq2Matcher<float> testing::FloatNear(float max_abs_error)
```

AST · строки 3964–3966

```
3965 Возвращает internal::FloatingEq2Matcher<float>(max_abs_error)
```

<a id="sym-1821007"></a>

## testing::DoubleNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3970 · function

```
internal::FloatingEq2Matcher<double> testing::DoubleNear(double max_abs_error)
```

AST · строки 3970–3972

```
3971 Возвращает internal::FloatingEq2Matcher<double>(max_abs_error)
```

<a id="sym-1821008"></a>

## testing::NanSensitiveFloatNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3977 · function

```
internal::FloatingEq2Matcher<float> testing::NanSensitiveFloatNear(float max_abs_error)
```

AST · строки 3977–3980

```
3979 Возвращает internal::FloatingEq2Matcher<float>(max_abs_error, true)
```

<a id="sym-1821009"></a>

## testing::NanSensitiveDoubleNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3985 · function

```
internal::FloatingEq2Matcher<double> testing::NanSensitiveDoubleNear(double max_abs_error)
```

AST · строки 3985–3988

```
3987 Возвращает internal::FloatingEq2Matcher<double>(max_abs_error, true)
```

<a id="sym-1821010"></a>

## testing::Not

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3993 · function

```
internal::NotMatcher<InnerMatcher> testing::Not(InnerMatcher m)
```

AST · строки 3993–3995

```
3994 Возвращает internal::NotMatcher<InnerMatcher>(m)
```

<a id="sym-1821011"></a>

## testing::Truly

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4002 · function

```
PolymorphicMatcher<internal::TrulyMatcher<Predicate>> testing::Truly(Predicate pred)
```

AST · строки 4002–4004

```
4003 Возвращает MakePolymorphicMatcher(internal::TrulyMatcher<Predicate>(pred))
```

<a id="sym-1821012"></a>

## testing::SizeIs

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4014 · function

```
internal::SizeIsMatcher<SizeMatcher> testing::SizeIs(const SizeMatcher & size_matcher)
```

AST · строки 4014–4016

```
4015 Возвращает internal::SizeIsMatcher<SizeMatcher>(size_matcher)
```

<a id="sym-1821013"></a>

## testing::BeginEndDistanceIs

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4025 · function

```
internal::BeginEndDistanceIsMatcher<DistanceMatcher> testing::BeginEndDistanceIs(const DistanceMatcher & distance_matcher)
```

AST · строки 4025–4027

```
4026 Возвращает internal::BeginEndDistanceIsMatcher<DistanceMatcher>(distance_matcher)
```

<a id="sym-1821014"></a>

## testing::ContainerEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4036 · function

```
PolymorphicMatcher<internal::ContainerEqMatcher<typename std::remove_const<Container>::type>> testing::ContainerEq(const Container & rhs)
```

AST · строки 4036–4042

```
4039 Операция — typedef typename std::remove_const<Container>::type RawContainer;
4040 Возвращает MakePolymorphicMatcher( internal::ContainerEqMatcher<RawContainer>(rhs))
```

<a id="sym-1821015"></a>

## testing::WhenSortedBy

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4048 · function

```
internal::WhenSortedByMatcher<Comparator,ContainerMatcher> testing::WhenSortedBy(const Comparator & comparator,const ContainerMatcher & container_matcher)
```

AST · строки 4048–4052

```
4050 Возвращает internal::WhenSortedByMatcher<Comparator, ContainerMatcher>( comparator, container_matcher)
```

<a id="sym-1821016"></a>

## testing::WhenSorted

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4058 · function

```
internal::WhenSortedByMatcher<internal::LessComparator,ContainerMatcher> testing::WhenSorted(const ContainerMatcher & container_matcher)
```

AST · строки 4058–4062

```
4059 Возвращает internal::WhenSortedByMatcher<internal::LessComparator, ContainerMatcher>( internal::LessComparator(), container_matcher)
```

<a id="sym-1821017"></a>

## testing::Pointwise

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4073 · function

```
internal::PointwiseMatcher<TupleMatcher,typename std::remove_const<Container>::type> testing::Pointwise(const TupleMatcher & tuple_matcher,const Container & rhs)
```

AST · строки 4073–4080

```
4077 Операция — typedef typename std::remove_const<Container>::type RawContainer;
4078 Возвращает internal::PointwiseMatcher<TupleMatcher, RawContainer>( tuple_matcher, rhs)
```

<a id="sym-1821018"></a>

## testing::Pointwise

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4085 · function

```
internal::PointwiseMatcher<TupleMatcher,std::vector<T>> testing::Pointwise(const TupleMatcher & tuple_matcher,std::initializer_list<T> rhs)
```

AST · строки 4085–4088

```
4087 Возвращает Pointwise(tuple_matcher, std::vector<T>(rhs))
```

<a id="sym-1821019"></a>

## testing::UnorderedPointwise

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4108 · function

```
testing::UnorderedPointwise(const Tuple2Matcher & tuple2_matcher,const RhsContainer & rhs_container)
```

AST · строки 4108–4133

```
4113 Операция — typedef typename std::remove_const<RhsContainer>::type RawRhsContainer;
4117 Операция — typedef typename internal::StlContainerView<RawRhsContainer> RhsView;
4118 Операция — typedef typename RhsView::type RhsStlContainer;
4119 Операция — typedef typename RhsStlContainer::value_type Second;
4120 Объявляет — const RhsStlContainer& rhs_stl_container = RhsView::ConstReference(rhs_container);
4124 Объявляет — ::std::vector<internal::BoundSecondMatcher<Tuple2Matcher, Second> > matchers;
4125 Цикл — for (typename RhsStlContainer::const_iterator it = rhs_stl_container.begin(); it != rhs_stl_container.end(); ++it)
4127   Вызывает matchers.push_back( internal::MatcherBindSecond(tuple2_matcher, *it))
4132 Возвращает UnorderedElementsAreArray(matchers)
```

<a id="sym-1821020"></a>

## testing::UnorderedPointwise

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4140 · function

```
internal::UnorderedElementsAreArrayMatcher<typename internal::BoundSecondMatcher<Tuple2Matcher,T>> testing::UnorderedPointwise(const Tuple2Matcher & tuple2_matcher,std::initializer_list<T> rhs)
```

AST · строки 4140–4143

```
4142 Возвращает UnorderedPointwise(tuple2_matcher, std::vector<T>(rhs))
```

<a id="sym-1821021"></a>

## testing::Contains

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4165 · function

```
internal::ContainsMatcher<M> testing::Contains(M matcher)
```

AST · строки 4165–4167

```
4166 Возвращает internal::ContainsMatcher<M>(matcher)
```

<a id="sym-1821022"></a>

## testing::IsSupersetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4199 · function

```
internal::UnorderedElementsAreArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::IsSupersetOf(Iter first,Iter last)
```

AST · строки 4199–4203

```
4200 Операция — typedef typename ::std::iterator_traits<Iter>::value_type T;
4201 Возвращает internal::UnorderedElementsAreArrayMatcher<T>( internal::UnorderedMatcherRequire::Superset, first, last)
```

<a id="sym-1821023"></a>

## testing::IsSupersetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4206 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSupersetOf(const T * pointer,size_t count)
```

Возвращает результат IsSupersetOf с аргументами pointer, pointer + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4206–4209

```
4208 Возвращает IsSupersetOf(pointer, pointer + count)
```

<a id="sym-1821024"></a>

## testing::IsSupersetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4212 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSupersetOf(const T (& array)[N])
```

Возвращает результат IsSupersetOf с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4212–4215

```
4214 Возвращает IsSupersetOf(array, N)
```

<a id="sym-1821025"></a>

## testing::IsSupersetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4220 · function

```
internal::UnorderedElementsAreArrayMatcher<typename Container::value_type> testing::IsSupersetOf(const Container & container)
```

AST · строки 4220–4222

```
4221 Возвращает IsSupersetOf(container.begin(), container.end())
```

<a id="sym-1821026"></a>

## testing::IsSupersetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4225 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSupersetOf(::std::initializer_list<T> xs)
```

AST · строки 4225–4228

```
4227 Возвращает IsSupersetOf(xs.begin(), xs.end())
```

<a id="sym-1821027"></a>

## testing::IsSubsetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4256 · function

```
internal::UnorderedElementsAreArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::IsSubsetOf(Iter first,Iter last)
```

AST · строки 4256–4260

```
4257 Операция — typedef typename ::std::iterator_traits<Iter>::value_type T;
4258 Возвращает internal::UnorderedElementsAreArrayMatcher<T>( internal::UnorderedMatcherRequire::Subset, first, last)
```

<a id="sym-1821028"></a>

## testing::IsSubsetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4263 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSubsetOf(const T * pointer,size_t count)
```

Возвращает результат IsSubsetOf с аргументами pointer, pointer + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4263–4266

```
4265 Возвращает IsSubsetOf(pointer, pointer + count)
```

<a id="sym-1821029"></a>

## testing::IsSubsetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4269 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSubsetOf(const T (& array)[N])
```

Возвращает результат IsSubsetOf с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4269–4272

```
4271 Возвращает IsSubsetOf(array, N)
```

<a id="sym-1821030"></a>

## testing::IsSubsetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4277 · function

```
internal::UnorderedElementsAreArrayMatcher<typename Container::value_type> testing::IsSubsetOf(const Container & container)
```

AST · строки 4277–4279

```
4278 Возвращает IsSubsetOf(container.begin(), container.end())
```

<a id="sym-1821031"></a>

## testing::IsSubsetOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4282 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::IsSubsetOf(::std::initializer_list<T> xs)
```

AST · строки 4282–4285

```
4284 Возвращает IsSubsetOf(xs.begin(), xs.end())
```

<a id="sym-1821032"></a>

## testing::Each

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4315 · function

```
internal::EachMatcher<M> testing::Each(M matcher)
```

AST · строки 4315–4317

```
4316 Возвращает internal::EachMatcher<M>(matcher)
```

<a id="sym-1821033"></a>

## testing::Key

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4323 · function

```
internal::KeyMatcher<M> testing::Key(M inner_matcher)
```

AST · строки 4323–4325

```
4324 Возвращает internal::KeyMatcher<M>(inner_matcher)
```

<a id="sym-1821034"></a>

## testing::Pair

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4334 · function

```
internal::PairMatcher<FirstMatcher,SecondMatcher> testing::Pair(FirstMatcher first_matcher,SecondMatcher second_matcher)
```

AST · строки 4334–4337

```
4335 Возвращает internal::PairMatcher<FirstMatcher, SecondMatcher>( first_matcher, second_matcher)
```

<a id="sym-1821035"></a>

## testing::Matches

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4342 · function

```
internal::MatcherAsPredicate<M> testing::Matches(M matcher)
```

AST · строки 4342–4344

```
4343 Возвращает internal::MatcherAsPredicate<M>(matcher)
```

<a id="sym-1821036"></a>

## testing::Value

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4348 · function

```
bool testing::Value(const T & value,M matcher)
```

AST · строки 4348–4350

```
4349 Возвращает testing::Matches(matcher)(value)
```

<a id="sym-1821037"></a>

## testing::ExplainMatchResult

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4355 · function

```
bool testing::ExplainMatchResult(M matcher,const T & value,MatchResultListener * listener)
```

AST · строки 4355–4358

```
4357 Возвращает SafeMatcherCast<const T&>(matcher).MatchAndExplain(value, listener)
```

<a id="sym-1821038"></a>

## testing::DescribeMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4371 · function

```
std::string testing::DescribeMatcher(const M & matcher,bool negation=false)
```

AST · строки 4371–4380

```
4372 Объявляет — ::std::stringstream ss;
4373 Объявляет — Matcher<T> monomorphic_matcher = SafeMatcherCast<T>(matcher);
4374 Если (negation)
4375   Вызывает monomorphic_matcher.DescribeNegationTo(&ss)
4376 Иначе
4377   Вызывает monomorphic_matcher.DescribeTo(&ss)
4379 Возвращает ss.str()
```

<a id="sym-1821039"></a>

## testing::ElementsAre

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4385 · function

```
internal::ElementsAreMatcher<std::tuple<typename std::decay<const Args &>::type...>> testing::ElementsAre(const Args &...matchers)
```

AST · строки 4385–4389

```
4386 Возвращает internal::ElementsAreMatcher< std::tuple<typename std::decay<const Args&>::type...>>( std::make_tuple(matchers...))
```

<a id="sym-1821040"></a>

## testing::UnorderedElementsAre

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4394 · function

```
internal::UnorderedElementsAreMatcher<std::tuple<typename std::decay<const Args &>::type...>> testing::UnorderedElementsAre(const Args &...matchers)
```

AST · строки 4394–4398

```
4395 Возвращает internal::UnorderedElementsAreMatcher< std::tuple<typename std::decay<const Args&>::type...>>( std::make_tuple(matchers...))
```

<a id="sym-1821041"></a>

## testing::AllOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4402 · function

```
internal::AllOfMatcher<typename std::decay<const Args &>::type...> testing::AllOf(const Args &...matchers)
```

AST · строки 4402–4406

```
4404 Возвращает internal::AllOfMatcher<typename std::decay<const Args&>::type...>( matchers...)
```

<a id="sym-1821042"></a>

## testing::AnyOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4409 · function

```
internal::AnyOfMatcher<typename std::decay<const Args &>::type...> testing::AnyOf(const Args &...matchers)
```

AST · строки 4409–4413

```
4411 Возвращает internal::AnyOfMatcher<typename std::decay<const Args&>::type...>( matchers...)
```

<a id="sym-1821043"></a>

## testing::AnyOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4440 · function

```
internal::AnyOfArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::AnyOfArray(Iter first,Iter last)
```

AST · строки 4440–4443

```
4441 Возвращает internal::AnyOfArrayMatcher< typename ::std::iterator_traits<Iter>::value_type>(first, last)
```

<a id="sym-1821044"></a>

## testing::AllOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4448 · function

```
internal::AllOfArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::AllOfArray(Iter first,Iter last)
```

AST · строки 4448–4451

```
4449 Возвращает internal::AllOfArrayMatcher< typename ::std::iterator_traits<Iter>::value_type>(first, last)
```

<a id="sym-1821045"></a>

## testing::AnyOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4454 · function

```
internal::AnyOfArrayMatcher<T> testing::AnyOfArray(const T * ptr,size_t count)
```

Возвращает результат AnyOfArray с аргументами ptr, ptr + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4454–4456

```
4455 Возвращает AnyOfArray(ptr, ptr + count)
```

<a id="sym-1821046"></a>

## testing::AllOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4459 · function

```
internal::AllOfArrayMatcher<T> testing::AllOfArray(const T * ptr,size_t count)
```

Возвращает результат AllOfArray с аргументами ptr, ptr + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4459–4461

```
4460 Возвращает AllOfArray(ptr, ptr + count)
```

<a id="sym-1821047"></a>

## testing::AnyOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4464 · function

```
internal::AnyOfArrayMatcher<T> testing::AnyOfArray(const T (& array)[N])
```

Возвращает результат AnyOfArray с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4464–4466

```
4465 Возвращает AnyOfArray(array, N)
```

<a id="sym-1821048"></a>

## testing::AllOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4469 · function

```
internal::AllOfArrayMatcher<T> testing::AllOfArray(const T (& array)[N])
```

Возвращает результат AllOfArray с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4469–4471

```
4470 Возвращает AllOfArray(array, N)
```

<a id="sym-1821049"></a>

## testing::AnyOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4474 · function

```
internal::AnyOfArrayMatcher<typename Container::value_type> testing::AnyOfArray(const Container & container)
```

AST · строки 4474–4477

```
4476 Возвращает AnyOfArray(container.begin(), container.end())
```

<a id="sym-1821050"></a>

## testing::AllOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4480 · function

```
internal::AllOfArrayMatcher<typename Container::value_type> testing::AllOfArray(const Container & container)
```

AST · строки 4480–4483

```
4482 Возвращает AllOfArray(container.begin(), container.end())
```

<a id="sym-1821051"></a>

## testing::AnyOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4486 · function

```
internal::AnyOfArrayMatcher<T> testing::AnyOfArray(::std::initializer_list<T> xs)
```

AST · строки 4486–4489

```
4488 Возвращает AnyOfArray(xs.begin(), xs.end())
```

<a id="sym-1821052"></a>

## testing::AllOfArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4492 · function

```
internal::AllOfArrayMatcher<T> testing::AllOfArray(::std::initializer_list<T> xs)
```

AST · строки 4492–4495

```
4494 Возвращает AllOfArray(xs.begin(), xs.end())
```

<a id="sym-1821053"></a>

## testing::Args

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4501 · function

```
internal::ArgsMatcher<typename std::decay<InnerMatcher>::type,k...> testing::Args(InnerMatcher && matcher)
```

AST · строки 4501–4505

```
4503 Возвращает internal::ArgsMatcher<typename std::decay<InnerMatcher>::type, k...>( std::forward<InnerMatcher>(matcher))
```

<a id="sym-1821054"></a>

## testing::AllArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4515 · function

```
InnerMatcher testing::AllArgs(const InnerMatcher & matcher)
```

AST · строки 4515–4515

```
4515 Возвращает matcher
```

<a id="sym-1821055"></a>

## testing::Optional

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4526 · function

```
internal::OptionalMatcher<ValueMatcher> testing::Optional(const ValueMatcher & value_matcher)
```

AST · строки 4526–4529

```
4528 Возвращает internal::OptionalMatcher<ValueMatcher>(value_matcher)
```

<a id="sym-1821056"></a>

## testing::AnyWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4533 · function

```
PolymorphicMatcher<internal::any_cast_matcher::AnyCastMatcher<T>> testing::AnyWith(const Matcher<const T &> & matcher)
```

AST · строки 4533–4537

```
4535 Возвращает MakePolymorphicMatcher( internal::any_cast_matcher::AnyCastMatcher<T>(matcher))
```

<a id="sym-1821057"></a>

## testing::VariantWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 4544 · function

```
PolymorphicMatcher<internal::variant_matcher::VariantMatcher<T>> testing::VariantWith(const Matcher<const T &> & matcher)
```

AST · строки 4544–4548

```
4546 Возвращает MakePolymorphicMatcher( internal::variant_matcher::VariantMatcher<T>(matcher))
```

<a id="sym-1821058"></a>

## testing::internal::CopyElements

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 53 · function

```
OutputIterator testing::internal::CopyElements(InputIterator first,InputIterator last,OutputIterator output)
```

AST · строки 53–60

```
56 Цикл — for (; first != last; ++first, ++output)
57   Записывает в *output значение *first
59 Возвращает output
```

<a id="sym-1821059"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 77 · function

```
testing::ACTION_TEMPLATE(ReturnArg,HAS_1_TEMPLATE_PARAMS (int,k),AND_0_VALUE_PARAMS ())
```

AST · строки 77–81

```
80 Возвращает ::std::get<k>(args)
```

<a id="sym-1821060"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 85 · function

```
testing::ACTION_TEMPLATE(SaveArg,HAS_1_TEMPLATE_PARAMS (int,k),AND_1_VALUE_PARAMS (pointer))
```

AST · строки 85–89

```
88 Записывает в *pointer значение ::std::get<k>(args)
```

<a id="sym-1821061"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 93 · function

```
testing::ACTION_TEMPLATE(SaveArgPointee,HAS_1_TEMPLATE_PARAMS (int,k),AND_1_VALUE_PARAMS (pointer))
```

AST · строки 93–97

```
96 Записывает в *pointer значение *::std::get<k>(args)
```

<a id="sym-1821062"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 101 · function

```
testing::ACTION_TEMPLATE(SetArgReferee,HAS_1_TEMPLATE_PARAMS (int,k),AND_1_VALUE_PARAMS (value))
```

AST · строки 101–111

```
104 Операция — typedef typename ::std::tuple_element<k, args_type>::type argk_type;
108 Вызывает GTEST_COMPILE_ASSERT_(std::is_reference<argk_type>::value, SetArgReferee_must_be_used_with_a_reference_argument)
110 Записывает в ::std::get<k>(args) значение value
```

<a id="sym-1821063"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 118 · function

```
testing::ACTION_TEMPLATE(SetArrayArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_2_VALUE_PARAMS (first,last))
```

AST · строки 118–127

```
122 Ветка препроцессора — #ifdef _MSC_VER
123   Вызывает internal::CopyElements(first, last, ::std::get<k>(args))
124   Ветка препроцессора — #else
125     Вызывает ::std::copy(first, last, ::std::get<k>(args))
```

<a id="sym-1821064"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 131 · function

```
testing::ACTION_TEMPLATE(DeleteArg,HAS_1_TEMPLATE_PARAMS (int,k),AND_0_VALUE_PARAMS ())
```

AST · строки 131–135

```
134 Операция — delete ::std::get<k>(args)
```

<a id="sym-1821065"></a>

## testing::ACTION_P

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 138 · function

```
testing::ACTION_P(ReturnPointee,pointer)
```

AST · строки 138–138

```
138 Возвращает *pointer
```

<a id="sym-1821066"></a>

## testing::ACTION_P

Source/ThirdParty/GoogleTest/include/gmock/gmock-more-actions.h, строка 149 · function

```
testing::ACTION_P(Throw,exception)
```

AST · строки 149–149

```
149 Выбрасывает исключение — throw exception;
```

<a id="sym-1821067"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 74 · function

```
testing::NiceMock::NiceMock()
```

AST · строки 74–77

```
74 Инициализирует — : MockClass()
75 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821068"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 87 · function

```
testing::NiceMock::NiceMock(A && arg)
```

AST · строки 87–90

```
87 Инициализирует — : MockClass(std::forward<A>(arg))
88 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821069"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 93 · function

```
testing::NiceMock::NiceMock(A1 && arg1,A2 && arg2,An &&...args)
```

AST · строки 93–98

```
94 Инициализирует — : MockClass(std::forward<A1>(arg1), std::forward<A2>(arg2), std::forward<An>(args)...)
96 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821070"></a>

## testing::NiceMock::~NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 100 · function

```
testing::NiceMock::~NiceMock()
```

AST · строки 100–103

```
101 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821071"></a>

## testing::NiceMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 106 · prototype

```
testing::NiceMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(NiceMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821072"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 112 · function

```
testing::NaggyMock::NaggyMock()
```

AST · строки 112–115

```
112 Инициализирует — : MockClass()
113 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821073"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 125 · function

```
testing::NaggyMock::NaggyMock(A && arg)
```

AST · строки 125–128

```
125 Инициализирует — : MockClass(std::forward<A>(arg))
126 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821074"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 131 · function

```
testing::NaggyMock::NaggyMock(A1 && arg1,A2 && arg2,An &&...args)
```

AST · строки 131–136

```
132 Инициализирует — : MockClass(std::forward<A1>(arg1), std::forward<A2>(arg2), std::forward<An>(args)...)
134 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821075"></a>

## testing::NaggyMock::~NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 138 · function

```
testing::NaggyMock::~NaggyMock()
```

AST · строки 138–141

```
139 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821076"></a>

## testing::NaggyMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 144 · prototype

```
testing::NaggyMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(NaggyMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821077"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 150 · function

```
testing::StrictMock::StrictMock()
```

AST · строки 150–153

```
150 Инициализирует — : MockClass()
151 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821078"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 163 · function

```
testing::StrictMock::StrictMock(A && arg)
```

AST · строки 163–166

```
163 Инициализирует — : MockClass(std::forward<A>(arg))
164 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821079"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 169 · function

```
testing::StrictMock::StrictMock(A1 && arg1,A2 && arg2,An &&...args)
```

AST · строки 169–174

```
170 Инициализирует — : MockClass(std::forward<A1>(arg1), std::forward<A2>(arg2), std::forward<An>(args)...)
172 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821080"></a>

## testing::StrictMock::~StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 176 · function

```
testing::StrictMock::~StrictMock()
```

AST · строки 176–179

```
177 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1821081"></a>

## testing::StrictMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-nice-strict.h, строка 182 · prototype

```
testing::StrictMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(StrictMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821082"></a>

## testing::internal::GTEST_DECLARE_STATIC_MUTEX_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 122 · prototype

```
GTEST_API_ testing::internal::GTEST_DECLARE_STATIC_MUTEX_(g_gmock_mutex)
```

[Одноимённые определения макроса](macros.md#macro-599)

Комментарий исходника

```
Protects the mock object registry (in class Mock), all function
mockers, and all expectations.

The reason we don't use more fine-grained protection is: when a
mock function Foo() is called, it needs to consult its expectations
to see which one should be picked.  If another thread is allowed to
call a mock function (either Foo() or a different one) at the same
time, it could affect the "retired" attributes of Foo()'s
expectations when InSequence() is used, and thus affect which
expectation gets picked.  Therefore, we sequence all mock function
calls to ensure the integrity of the mock objects' states.
```

<a id="sym-1821083"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedFunctionMockerBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 132 · prototype

```
testing::internal::UntypedFunctionMockerBase::UntypedFunctionMockerBase()
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается UntypedFunctionMockerBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821084"></a>

## testing::internal::UntypedFunctionMockerBase::~UntypedFunctionMockerBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 133 · prototype

```
testing::internal::UntypedFunctionMockerBase::~UntypedFunctionMockerBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821085"></a>

## testing::internal::UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 138 · prototype

```
bool testing::internal::UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked()
```

Комментарий исходника

```
Verifies that all expectations on this mock function have been
satisfied.  Reports one or more Google Test non-fatal failures
and returns false if not.
```

<a id="sym-1821086"></a>

## testing::internal::UntypedFunctionMockerBase::ClearDefaultActionsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 142 · prototype

```
void testing::internal::UntypedFunctionMockerBase::ClearDefaultActionsLocked()
```

Комментарий исходника

```
Clears the ON_CALL()s set on this mock function.
```

<a id="sym-1821087"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedPerformDefaultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 154 · prototype

```
UntypedActionResultHolderBase * testing::internal::UntypedFunctionMockerBase::UntypedPerformDefaultAction(void * untyped_args,const std::string & call_description) const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821088"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedPerformAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 160 · prototype

```
UntypedActionResultHolderBase * testing::internal::UntypedFunctionMockerBase::UntypedPerformAction(const void * untyped_action,void * untyped_args) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821089"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedDescribeUninterestingCall

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 166 · prototype

```
void testing::internal::UntypedFunctionMockerBase::UntypedDescribeUninterestingCall(const void * untyped_args,::std::ostream * os) const
```

Комментарий исходника

```
Writes a message that the call is uninteresting (i.e. neither
explicitly expected nor explicitly unexpected) to the given
ostream.
```

<a id="sym-1821090"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedFindMatchingExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 177 · prototype

```
const ExpectationBase * testing::internal::UntypedFunctionMockerBase::UntypedFindMatchingExpectation(const void * untyped_args,const void ** untyped_action,bool * is_excessive,::std::ostream * what,::std::ostream * why)
```

Комментарий исходника

```
Returns the expectation that matches the given function arguments
(or NULL is there's no match); when a match is found,
untyped_action is set to point to the action that should be
performed (or NULL if the action is "do default"), and
is_excessive is modified to indicate whether the call exceeds the
expected number.
```

<a id="sym-1821091"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedPrintArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 184 · prototype

```
void testing::internal::UntypedFunctionMockerBase::UntypedPrintArgs(const void * untyped_args,::std::ostream * os) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821092"></a>

## testing::internal::UntypedFunctionMockerBase::RegisterOwner

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 191 · prototype

```
void testing::internal::UntypedFunctionMockerBase::RegisterOwner(const void * mock_obj)
```

Комментарий исходника

```
Sets the mock object this mock method belongs to, and registers
this information in the global mock registry.  Will be called
whenever an EXPECT_CALL() or ON_CALL() is executed on this mock
method.
```

<a id="sym-1821093"></a>

## testing::internal::UntypedFunctionMockerBase::SetOwnerAndName

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 197 · prototype

```
void testing::internal::UntypedFunctionMockerBase::SetOwnerAndName(const void * mock_obj,const char * name)
```

Комментарий исходника

```
Sets the mock object this mock method belongs to, and sets the
name of the mock function.  Will be called upon each invocation
of this mock function.
```

<a id="sym-1821094"></a>

## testing::internal::UntypedFunctionMockerBase::MockObject

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 203 · prototype

```
const void * testing::internal::UntypedFunctionMockerBase::MockObject() const
```

Комментарий исходника

```
Returns the mock object this mock method belongs to.  Must be
called after RegisterOwner() or SetOwnerAndName() has been
called.
```

<a id="sym-1821095"></a>

## testing::internal::UntypedFunctionMockerBase::Name

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 208 · prototype

```
const char * testing::internal::UntypedFunctionMockerBase::Name() const
```

Комментарий исходника

```
Returns the name of this mock method.  Must be called after
SetOwnerAndName() has been called.
```

<a id="sym-1821096"></a>

## testing::internal::UntypedFunctionMockerBase::UntypedInvokeWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 215 · prototype

```
UntypedActionResultHolderBase * testing::internal::UntypedFunctionMockerBase::UntypedInvokeWith(void * untyped_args)
```

Комментарий исходника

```
Returns the result of invoking this mock function with the given
arguments.  This function can be safely called from multiple
threads concurrently.  The caller is responsible for deleting the
result.
```

<a id="sym-1821097"></a>

## testing::internal::UntypedFunctionMockerBase::GetHandleOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 225 · prototype

```
Expectation testing::internal::UntypedFunctionMockerBase::GetHandleOf(ExpectationBase * exp)
```

Комментарий исходника

```
Returns an Expectation object that references and co-owns exp,
which must be an expectation on this mock function.
```

<a id="sym-1821098"></a>

## testing::internal::UntypedOnCallSpecBase::UntypedOnCallSpecBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 255 · function

```
testing::internal::UntypedOnCallSpecBase::UntypedOnCallSpecBase(const char * a_file,int a_line)
```

AST · строки 255–256

```
256 Инициализирует — : file_(a_file), line_(a_line), last_clause_(kNone)
256 Пустое тело функции.
```

<a id="sym-1821099"></a>

## testing::internal::UntypedOnCallSpecBase::file

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 259 · function

```
const char * testing::internal::UntypedOnCallSpecBase::file() const
```

AST · строки 259–259

```
259 Возвращает file_
```

<a id="sym-1821100"></a>

## testing::internal::UntypedOnCallSpecBase::line

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 260 · function

```
int testing::internal::UntypedOnCallSpecBase::line() const
```

AST · строки 260–260

```
260 Возвращает line_
```

<a id="sym-1821101"></a>

## testing::internal::UntypedOnCallSpecBase::AssertSpecProperty

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 273 · function

```
void testing::internal::UntypedOnCallSpecBase::AssertSpecProperty(bool property,const std::string & failure_message) const
```

Передаёт управление Assert с аргументами property, file_, line_, failure_message. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Assert(property, file_, line_, failure_message)
```

<a id="sym-1821102"></a>

## testing::internal::UntypedOnCallSpecBase::ExpectSpecProperty

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 279 · function

```
void testing::internal::UntypedOnCallSpecBase::ExpectSpecProperty(bool property,const std::string & failure_message) const
```

Передаёт управление Expect с аргументами property, file_, line_, failure_message. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает Expect(property, file_, line_, failure_message)
```

<a id="sym-1821103"></a>

## testing::internal::OnCallSpec::OnCallSpec

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 301 · function

```
testing::internal::OnCallSpec::OnCallSpec(const char * a_file,int a_line,const ArgumentMatcherTuple & matchers)
```

AST · строки 301–308

```
303 Инициализирует — : UntypedOnCallSpecBase(a_file, a_line), matchers_(matchers), // By default, extra_matcher_ should match anything. However, // we cannot initialize it with _ as that causes ambiguity between // Matcher's copy and move constructor for some argument types. extra_matcher_(A<const ArgumentTuple&>())
308 Пустое тело функции.
```

<a id="sym-1821104"></a>

## testing::internal::OnCallSpec::With

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 311 · function

```
OnCallSpec & testing::internal::OnCallSpec::With(const Matcher<const ArgumentTuple &> & m)
```

Границы Ctags · строки 311–320

```
313 Вызывает ExpectSpecProperty(last_clause_ < kWith, ".With() cannot appear " "more than once in an ON_CALL().")
316 Записывает в last_clause_ значение kWith
318 Записывает в extra_matcher_ значение m
319 Возвращает *this
```

<a id="sym-1821105"></a>

## testing::internal::OnCallSpec::WillByDefault

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 323 · function

```
OnCallSpec & testing::internal::OnCallSpec::WillByDefault(const Action<F> & action)
```

Границы Ctags · строки 323–333

```
324 Вызывает ExpectSpecProperty(last_clause_ < kWillByDefault, ".WillByDefault() must appear " "exactly once in an ON_CALL().")
327 Записывает в last_clause_ значение kWillByDefault
329 Вызывает ExpectSpecProperty(!action.IsDoDefault(), "DoDefault() cannot be used in ON_CALL().")
331 Записывает в action_ значение action
332 Возвращает *this
```

<a id="sym-1821106"></a>

## testing::internal::OnCallSpec::Matches

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 336 · function

```
bool testing::internal::OnCallSpec::Matches(const ArgumentTuple & args) const
```

AST · строки 336–338

```
337 Возвращает TupleMatches(matchers_, args) && extra_matcher_.Matches(args)
```

<a id="sym-1821107"></a>

## testing::internal::OnCallSpec::GetAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 341 · function

```
const Action<F> & testing::internal::OnCallSpec::GetAction() const
```

Границы Ctags · строки 341–346

```
342 Вызывает AssertSpecProperty(last_clause_ == kWillByDefault, ".WillByDefault() must appear exactly " "once in an ON_CALL().")
345 Возвращает action_
```

<a id="sym-1821108"></a>

## testing::Mock::AllowLeak

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 383 · prototype

```
void testing::Mock::AllowLeak(const void * mock_obj)
```

Комментарий исходника

```
Tells Google Mock to ignore mock_obj when checking for leaked
mock objects.
```

<a id="sym-1821109"></a>

## testing::Mock::VerifyAndClearExpectations

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 389 · prototype

```
bool testing::Mock::VerifyAndClearExpectations(void * mock_obj)
```

Комментарий исходника

```
Verifies and clears all expectations on the given mock object.
If the expectations aren't satisfied, generates one or more
Google Test non-fatal failures and returns false.
```

<a id="sym-1821110"></a>

## testing::Mock::VerifyAndClear

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 395 · prototype

```
bool testing::Mock::VerifyAndClear(void * mock_obj)
```

Комментарий исходника

```
Verifies all expectations on the given mock object and clears its
default actions and expectations.  Returns true if and only if the
verification was successful.
```

<a id="sym-1821111"></a>

## testing::Mock::IsNaggy

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 399 · prototype

```
bool testing::Mock::IsNaggy(void * mock_obj)
```

Комментарий исходника

```
Returns whether the mock was created as a naggy mock (default)
```

<a id="sym-1821112"></a>

## testing::Mock::IsNice

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 402 · prototype

```
bool testing::Mock::IsNice(void * mock_obj)
```

Комментарий исходника

```
Returns whether the mock was created as a nice mock
```

<a id="sym-1821113"></a>

## testing::Mock::IsStrict

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 405 · prototype

```
bool testing::Mock::IsStrict(void * mock_obj)
```

Комментарий исходника

```
Returns whether the mock was created as a strict mock
```

<a id="sym-1821114"></a>

## testing::Mock::AllowUninterestingCalls

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 427 · prototype

```
void testing::Mock::AllowUninterestingCalls(const void * mock_obj)
```

Комментарий исходника

```
Tells Google Mock to allow uninteresting calls on the given mock
object.
```

<a id="sym-1821115"></a>

## testing::Mock::WarnUninterestingCalls

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 432 · prototype

```
void testing::Mock::WarnUninterestingCalls(const void * mock_obj)
```

Комментарий исходника

```
Tells Google Mock to warn the user about uninteresting calls on
the given mock object.
```

<a id="sym-1821116"></a>

## testing::Mock::FailUninterestingCalls

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 437 · prototype

```
void testing::Mock::FailUninterestingCalls(const void * mock_obj)
```

Комментарий исходника

```
Tells Google Mock to fail uninteresting calls on the given mock
object.
```

<a id="sym-1821117"></a>

## testing::Mock::UnregisterCallReaction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 442 · prototype

```
void testing::Mock::UnregisterCallReaction(const void * mock_obj)
```

Комментарий исходника

```
Tells Google Mock the given mock object is being destroyed and
its entry in the call-reaction table should be removed.
```

<a id="sym-1821118"></a>

## testing::Mock::GetReactionOnUninterestingCalls

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 447 · prototype

```
internal::CallReaction testing::Mock::GetReactionOnUninterestingCalls(const void * mock_obj)
```

Комментарий исходника

```
Returns the reaction Google Mock will have on uninteresting calls
made on the given mock object.
```

<a id="sym-1821119"></a>

## testing::Mock::VerifyAndClearExpectationsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 454 · prototype

```
bool testing::Mock::VerifyAndClearExpectationsLocked(void * mock_obj)
```

Комментарий исходника

```
Verifies that all expectations on the given mock object have been
satisfied.  Reports one or more Google Test non-fatal failures
and returns false if not.
```

<a id="sym-1821120"></a>

## testing::Mock::ClearDefaultActionsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 458 · prototype

```
void testing::Mock::ClearDefaultActionsLocked(void * mock_obj)
```

Комментарий исходника

```
Clears all ON_CALL()s set on the given mock object.
```

<a id="sym-1821121"></a>

## testing::Mock::Register

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 462 · prototype

```
void testing::Mock::Register(const void * mock_obj,internal::UntypedFunctionMockerBase * mocker)
```

Комментарий исходника

```
Registers a mock object and a mock method it owns.
```

<a id="sym-1821122"></a>

## testing::Mock::RegisterUseByOnCallOrExpectCall

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 470 · prototype

```
void testing::Mock::RegisterUseByOnCallOrExpectCall(const void * mock_obj,const char * file,int line)
```

Комментарий исходника

```
Tells Google Mock where in the source code mock_obj is used in an
ON_CALL or EXPECT_CALL.  In case mock_obj is leaked, this
information helps the user identify which object it is.
```

<a id="sym-1821123"></a>

## testing::Mock::UnregisterLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 478 · prototype

```
void testing::Mock::UnregisterLocked(internal::UntypedFunctionMockerBase * mocker)
```

Комментарий исходника

```
Unregisters a mock method; removes the owning mock object from
the registry when the last mock method associated with it has
been unregistered.  This is called only in the destructor of
FunctionMocker.
```

<a id="sym-1821124"></a>

## testing::Expectation::Expectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 501 · prototype

```
testing::Expectation::Expectation()
```

Комментарий исходника

```
Constructs a null object that doesn't reference any expectation.
```

<a id="sym-1821125"></a>

## testing::Expectation::~Expectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 503 · prototype

```
testing::Expectation::~Expectation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821126"></a>

## testing::Expectation::Expectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 514 · prototype

```
testing::Expectation::Expectation(internal::ExpectationBase & exp)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821259)

Комментарий исходника

```
This single-argument ctor must not be explicit, in order to support the
Expectation e = EXPECT_CALL(...);
syntax.

A TypedExpectation object stores its pre-requisites as
Expectation objects, and needs to call the non-const Retire()
method on the ExpectationBase objects they reference.  Therefore
Expectation must receive a *non-const* reference to the
ExpectationBase object.
```

<a id="sym-1821127"></a>

## testing::Expectation::operator ==

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 521 · function

```
bool testing::Expectation::operator ==(const Expectation & rhs) const
```

Результат определяет оператор == для левого операнда expectation_base_ и правого операнда rhs.expectation_base_.

AST · строки 521–523

```
522 Возвращает expectation_base_ == rhs.expectation_base_
```

<a id="sym-1821128"></a>

## testing::Expectation::operator !=

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 525 · function

```
bool testing::Expectation::operator !=(const Expectation & rhs) const
```

AST · строки 525–525

```
525 Возвращает !(*this == rhs)
```

<a id="sym-1821129"></a>

## testing::Expectation::Less::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 542 · function

```
bool testing::Expectation::Less::operator ()(const Expectation & lhs,const Expectation & rhs) const
```

AST · строки 542–544

```
543 Возвращает lhs.expectation_base_.get() < rhs.expectation_base_.get()
```

<a id="sym-1821130"></a>

## testing::Expectation::Expectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 549 · prototype

```
testing::Expectation::Expectation(const std::shared_ptr<internal::ExpectationBase> & expectation_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821131"></a>

## testing::Expectation::expectation_base

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 553 · function

```
const std::shared_ptr<internal::ExpectationBase> & testing::Expectation::expectation_base() const
```

Границы Ctags · строки 553–555

```
554 Возвращает expectation_base_
```

<a id="sym-1821132"></a>

## testing::ExpectationSet::ExpectationSet

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 583 · function

```
testing::ExpectationSet::ExpectationSet()
```

AST · строки 583–583

```
583 Пустое тело функции.
```

<a id="sym-1821133"></a>

## testing::ExpectationSet::ExpectationSet

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 588 · function

```
testing::ExpectationSet::ExpectationSet(internal::ExpectationBase & exp)
```

AST · строки 588–590

```
589 Обновляет *this операцией += с Expectation(exp)
```

<a id="sym-1821134"></a>

## testing::ExpectationSet::ExpectationSet

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 595 · function

```
testing::ExpectationSet::ExpectationSet(const Expectation & e)
```

AST · строки 595–597

```
596 Обновляет *this операцией += с e
```

<a id="sym-1821135"></a>

## testing::ExpectationSet::operator ==

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 604 · function

```
bool testing::ExpectationSet::operator ==(const ExpectationSet & rhs) const
```

Результат определяет оператор == для левого операнда expectations_ и правого операнда rhs.expectations_.

AST · строки 604–606

```
605 Возвращает expectations_ == rhs.expectations_
```

<a id="sym-1821136"></a>

## testing::ExpectationSet::operator !=

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 608 · function

```
bool testing::ExpectationSet::operator !=(const ExpectationSet & rhs) const
```

AST · строки 608–608

```
608 Возвращает !(*this == rhs)
```

<a id="sym-1821137"></a>

## testing::ExpectationSet::operator +=

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 612 · function

```
ExpectationSet & testing::ExpectationSet::operator +=(const Expectation & e)
```

Границы Ctags · строки 612–615

```
613 Вызывает expectations_.insert(e)
614 Возвращает *this
```

<a id="sym-1821138"></a>

## testing::ExpectationSet::size

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 617 · function

```
int testing::ExpectationSet::size() const
```

AST · строки 617–617

```
617 Возвращает static_cast<int>(expectations_.size())
```

<a id="sym-1821139"></a>

## testing::ExpectationSet::begin

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 619 · function

```
const_iterator testing::ExpectationSet::begin() const
```

Возвращает результат expectations_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает expectations_.begin()
```

<a id="sym-1821140"></a>

## testing::ExpectationSet::end

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 620 · function

```
const_iterator testing::ExpectationSet::end() const
```

Возвращает результат expectations_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает expectations_.end()
```

<a id="sym-1821141"></a>

## testing::Sequence::Sequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 633 · function

```
testing::Sequence::Sequence()
```

AST · строки 633–633

```
633 Инициализирует — : last_expectation_(new Expectation)
633 Пустое тело функции.
```

<a id="sym-1821142"></a>

## testing::Sequence::AddExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 637 · prototype

```
void testing::Sequence::AddExpectation(const Expectation & expectation) const
```

Комментарий исходника

```
Adds an expectation to this sequence.  The caller must ensure
that no other thread is accessing this Sequence object.
```

<a id="sym-1821143"></a>

## testing::InSequence::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 670 · prototype

```
testing::InSequence::InSequence()
```

Вхождение вызова · строки 670–670

```
670 В теле другой функции вызывается InSequence(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821144"></a>

## testing::InSequence::~InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 671 · prototype

```
testing::InSequence::~InSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821145"></a>

## testing::InSequence::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 675 · prototype

```
testing::InSequence::GTEST_DISALLOW_COPY_AND_ASSIGN_(InSequence)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821146"></a>

## testing::internal::ExpectationBase::ExpectationBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 701 · prototype

```
testing::internal::ExpectationBase::ExpectationBase(const char * file,int line,const std::string & source_text)
```

Комментарий исходника

```
source_text is the EXPECT_CALL(...) source that created this Expectation.
```

<a id="sym-1821147"></a>

## testing::internal::ExpectationBase::~ExpectationBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 703 · prototype

```
testing::internal::ExpectationBase::~ExpectationBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821148"></a>

## testing::internal::ExpectationBase::file

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 706 · function

```
const char * testing::internal::ExpectationBase::file() const
```

AST · строки 706–706

```
706 Возвращает file_
```

<a id="sym-1821149"></a>

## testing::internal::ExpectationBase::line

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 707 · function

```
int testing::internal::ExpectationBase::line() const
```

AST · строки 707–707

```
707 Возвращает line_
```

<a id="sym-1821150"></a>

## testing::internal::ExpectationBase::source_text

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 708 · function

```
const char * testing::internal::ExpectationBase::source_text() const
```

Возвращает результат source_text_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–708

```
708 Возвращает source_text_.c_str()
```

<a id="sym-1821151"></a>

## testing::internal::ExpectationBase::cardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 710 · function

```
const Cardinality & testing::internal::ExpectationBase::cardinality() const
```

Границы Ctags · строки 710–710

```
710 Возвращает cardinality_
```

<a id="sym-1821152"></a>

## testing::internal::ExpectationBase::DescribeLocationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 713 · function

```
void testing::internal::ExpectationBase::DescribeLocationTo(::std::ostream * os) const
```

AST · строки 713–715

```
714 Операция — *os << FormatFileLocation(file(), line()) << " "
```

<a id="sym-1821153"></a>

## testing::internal::ExpectationBase::DescribeCallCountTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 719 · prototype

```
void testing::internal::ExpectationBase::DescribeCallCountTo(::std::ostream * os) const
```

Комментарий исходника

```
Describes how many times a function call matching this
expectation has occurred.
```

<a id="sym-1821154"></a>

## testing::internal::ExpectationBase::MaybeDescribeExtraMatcherTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 724 · prototype

```
void testing::internal::ExpectationBase::MaybeDescribeExtraMatcherTo(::std::ostream * os)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821155"></a>

## testing::internal::ExpectationBase::GetHandle

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 746 · prototype

```
Expectation testing::internal::ExpectationBase::GetHandle()
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821156"></a>

## testing::internal::ExpectationBase::AssertSpecProperty

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 749 · function

```
void testing::internal::ExpectationBase::AssertSpecProperty(bool property,const std::string & failure_message) const
```

Передаёт управление Assert с аргументами property, file_, line_, failure_message. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает Assert(property, file_, line_, failure_message)
```

<a id="sym-1821157"></a>

## testing::internal::ExpectationBase::ExpectSpecProperty

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 755 · function

```
void testing::internal::ExpectationBase::ExpectSpecProperty(bool property,const std::string & failure_message) const
```

Передаёт управление Expect с аргументами property, file_, line_, failure_message. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает Expect(property, file_, line_, failure_message)
```

<a id="sym-1821158"></a>

## testing::internal::ExpectationBase::SpecifyCardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 762 · prototype

```
void testing::internal::ExpectationBase::SpecifyCardinality(const Cardinality & cardinality)
```

Комментарий исходника

```
Explicitly specifies the cardinality of this expectation.  Used
by the subclasses to implement the .Times() clause.
```

<a id="sym-1821159"></a>

## testing::internal::ExpectationBase::cardinality_specified

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 766 · function

```
bool testing::internal::ExpectationBase::cardinality_specified() const
```

AST · строки 766–766

```
766 Возвращает cardinality_specified_
```

<a id="sym-1821160"></a>

## testing::internal::ExpectationBase::set_cardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 769 · function

```
void testing::internal::ExpectationBase::set_cardinality(const Cardinality & a_cardinality)
```

Выполняет присваивание cardinality_ из a_cardinality. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 769–771

```
770 Записывает в cardinality_ значение a_cardinality
```

<a id="sym-1821161"></a>

## testing::internal::ExpectationBase::RetireAllPreRequisites

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 778 · prototype

```
void testing::internal::ExpectationBase::RetireAllPreRequisites()
```

Комментарий исходника

```
Retires all pre-requisites of this expectation.
```

<a id="sym-1821162"></a>

## testing::internal::ExpectationBase::is_retired

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 782 · function

```
bool testing::internal::ExpectationBase::is_retired() const
```

Границы Ctags · строки 782–786

```
784 Вызывает g_gmock_mutex.AssertHeld()
785 Возвращает retired_
```

<a id="sym-1821163"></a>

## testing::internal::ExpectationBase::Retire

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 789 · function

```
void testing::internal::ExpectationBase::Retire()
```

Границы Ctags · строки 789–793

```
791 Вызывает g_gmock_mutex.AssertHeld()
792 Записывает в retired_ значение true
```

<a id="sym-1821164"></a>

## testing::internal::ExpectationBase::IsSatisfied

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 796 · function

```
bool testing::internal::ExpectationBase::IsSatisfied() const
```

Границы Ctags · строки 796–800

```
798 Вызывает g_gmock_mutex.AssertHeld()
799 Возвращает cardinality().IsSatisfiedByCallCount(call_count_)
```

<a id="sym-1821165"></a>

## testing::internal::ExpectationBase::IsSaturated

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 803 · function

```
bool testing::internal::ExpectationBase::IsSaturated() const
```

Границы Ctags · строки 803–807

```
805 Вызывает g_gmock_mutex.AssertHeld()
806 Возвращает cardinality().IsSaturatedByCallCount(call_count_)
```

<a id="sym-1821166"></a>

## testing::internal::ExpectationBase::IsOverSaturated

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 810 · function

```
bool testing::internal::ExpectationBase::IsOverSaturated() const
```

Границы Ctags · строки 810–814

```
812 Вызывает g_gmock_mutex.AssertHeld()
813 Возвращает cardinality().IsOverSaturatedByCallCount(call_count_)
```

<a id="sym-1821167"></a>

## testing::internal::ExpectationBase::AllPrerequisitesAreSatisfied

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 818 · prototype

```
bool testing::internal::ExpectationBase::AllPrerequisitesAreSatisfied() const
```

Комментарий исходника

```
Returns true if and only if all pre-requisites of this expectation are
satisfied.
```

<a id="sym-1821168"></a>

## testing::internal::ExpectationBase::FindUnsatisfiedPrerequisites

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 822 · prototype

```
void testing::internal::ExpectationBase::FindUnsatisfiedPrerequisites(ExpectationSet * result) const
```

Комментарий исходника

```
Adds unsatisfied pre-requisites of this expectation to 'result'.
```

<a id="sym-1821169"></a>

## testing::internal::ExpectationBase::call_count

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 826 · function

```
int testing::internal::ExpectationBase::call_count() const
```

Границы Ctags · строки 826–830

```
828 Вызывает g_gmock_mutex.AssertHeld()
829 Возвращает call_count_
```

<a id="sym-1821170"></a>

## testing::internal::ExpectationBase::IncrementCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 833 · function

```
void testing::internal::ExpectationBase::IncrementCallCount()
```

Границы Ctags · строки 833–837

```
835 Вызывает g_gmock_mutex.AssertHeld()
836 Операция — call_count_++
```

<a id="sym-1821171"></a>

## testing::internal::ExpectationBase::CheckActionCountIfNotDone

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 843 · prototype

```
void testing::internal::ExpectationBase::CheckActionCountIfNotDone() const
```

Комментарий исходника

```
Checks the action count (i.e. the number of WillOnce() and
WillRepeatedly() clauses) against the cardinality if this hasn't
been done before.  Prints a warning if there are too many or too
few actions.
```

<a id="sym-1821172"></a>

## testing::internal::ExpectationBase::UntypedTimes

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 853 · prototype

```
void testing::internal::ExpectationBase::UntypedTimes(const Cardinality & a_cardinality)
```

Комментарий исходника

```
Implements the .Times() clause.
```

<a id="sym-1821173"></a>

## testing::internal::ExpectationBase::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 883 · prototype

```
testing::internal::ExpectationBase::GTEST_DISALLOW_ASSIGN_(ExpectationBase)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1821174"></a>

## testing::internal::TypedExpectation::TypedExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 894 · function

```
testing::internal::TypedExpectation::TypedExpectation(FunctionMocker<F> * owner,const char * a_file,int a_line,const std::string & a_source_text,const ArgumentMatcherTuple & m)
```

AST · строки 894–904

```
897 Инициализирует — : ExpectationBase(a_file, a_line, a_source_text), owner_(owner), matchers_(m), // By default, extra_matcher_ should match anything. However, // we cannot initialize it with _ as that causes ambiguity between // Matcher's copy and move constructor for some argument types. extra_matcher_(A<const ArgumentTuple&>()), repeated_action_(DoDefault())
904 Пустое тело функции.
```

<a id="sym-1821175"></a>

## testing::internal::TypedExpectation::~TypedExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 906 · function

```
testing::internal::TypedExpectation::~TypedExpectation()
```

AST · строки 906–914

```
909 Вызывает CheckActionCountIfNotDone()
910 Цикл — for (UntypedActions::const_iterator it = untyped_actions_.begin(); it != untyped_actions_.end(); ++it)
912   Операция — delete static_cast<const Action<F>*>(*it)
```

<a id="sym-1821176"></a>

## testing::internal::TypedExpectation::With

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 917 · function

```
TypedExpectation & testing::internal::TypedExpectation::With(const Matcher<const ArgumentTuple &> & m)
```

Границы Ctags · строки 917–932

```
918 Если (last_clause_ == kWith)
919   Вызывает ExpectSpecProperty(false, ".With() cannot appear " "more than once in an EXPECT_CALL().")
922 Иначе
923   Вызывает ExpectSpecProperty(last_clause_ < kWith, ".With() must be the first " "clause in an EXPECT_CALL().")
927 Записывает в last_clause_ значение kWith
929 Записывает в extra_matcher_ значение m
930 Записывает в extra_matcher_specified_ значение true
931 Возвращает *this
```

<a id="sym-1821177"></a>

## testing::internal::TypedExpectation::Times

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 935 · function

```
TypedExpectation & testing::internal::TypedExpectation::Times(const Cardinality & a_cardinality)
```

Границы Ctags · строки 935–938

```
936 Вызывает ExpectationBase::UntypedTimes(a_cardinality)
937 Возвращает *this
```

<a id="sym-1821178"></a>

## testing::internal::TypedExpectation::Times

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 941 · function

```
TypedExpectation & testing::internal::TypedExpectation::Times(int n)
```

Границы Ctags · строки 941–943

```
942 Возвращает Times(Exactly(n))
```

<a id="sym-1821179"></a>

## testing::internal::TypedExpectation::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 946 · function

```
TypedExpectation & testing::internal::TypedExpectation::InSequence(const Sequence & s)
```

Границы Ctags · строки 946–955

```
947 Вызывает ExpectSpecProperty(last_clause_ <= kInSequence, ".InSequence() cannot appear after .After()," " .WillOnce(), .WillRepeatedly(), or " ".RetiresOnSaturation().")
951 Записывает в last_clause_ значение kInSequence
953 Вызывает s.AddExpectation(GetHandle())
954 Возвращает *this
```

<a id="sym-1821180"></a>

## testing::internal::TypedExpectation::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 956 · function

```
TypedExpectation & testing::internal::TypedExpectation::InSequence(const Sequence & s1,const Sequence & s2)
```

Границы Ctags · строки 956–958

```
957 Возвращает InSequence(s1).InSequence(s2)
```

<a id="sym-1821181"></a>

## testing::internal::TypedExpectation::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 959 · function

```
TypedExpectation & testing::internal::TypedExpectation::InSequence(const Sequence & s1,const Sequence & s2,const Sequence & s3)
```

Границы Ctags · строки 959–962

```
961 Возвращает InSequence(s1, s2).InSequence(s3)
```

<a id="sym-1821182"></a>

## testing::internal::TypedExpectation::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 963 · function

```
TypedExpectation & testing::internal::TypedExpectation::InSequence(const Sequence & s1,const Sequence & s2,const Sequence & s3,const Sequence & s4)
```

Границы Ctags · строки 963–966

```
965 Возвращает InSequence(s1, s2, s3).InSequence(s4)
```

<a id="sym-1821183"></a>

## testing::internal::TypedExpectation::InSequence

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 967 · function

```
TypedExpectation & testing::internal::TypedExpectation::InSequence(const Sequence & s1,const Sequence & s2,const Sequence & s3,const Sequence & s4,const Sequence & s5)
```

Границы Ctags · строки 967–971

```
970 Возвращает InSequence(s1, s2, s3, s4).InSequence(s5)
```

<a id="sym-1821184"></a>

## testing::internal::TypedExpectation::After

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 974 · function

```
TypedExpectation & testing::internal::TypedExpectation::After(const ExpectationSet & s)
```

Границы Ctags · строки 974–985

```
975 Вызывает ExpectSpecProperty(last_clause_ <= kAfter, ".After() cannot appear after .WillOnce()," " .WillRepeatedly(), or " ".RetiresOnSaturation().")
979 Записывает в last_clause_ значение kAfter
981 Цикл — for (ExpectationSet::const_iterator it = s.begin(); it != s.end(); ++it)
982   Обновляет immediate_prerequisites_ операцией += с *it
984 Возвращает *this
```

<a id="sym-1821185"></a>

## testing::internal::TypedExpectation::After

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 986 · function

```
TypedExpectation & testing::internal::TypedExpectation::After(const ExpectationSet & s1,const ExpectationSet & s2)
```

Границы Ctags · строки 986–988

```
987 Возвращает After(s1).After(s2)
```

<a id="sym-1821186"></a>

## testing::internal::TypedExpectation::After

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 989 · function

```
TypedExpectation & testing::internal::TypedExpectation::After(const ExpectationSet & s1,const ExpectationSet & s2,const ExpectationSet & s3)
```

Границы Ctags · строки 989–992

```
991 Возвращает After(s1, s2).After(s3)
```

<a id="sym-1821187"></a>

## testing::internal::TypedExpectation::After

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 993 · function

```
TypedExpectation & testing::internal::TypedExpectation::After(const ExpectationSet & s1,const ExpectationSet & s2,const ExpectationSet & s3,const ExpectationSet & s4)
```

Границы Ctags · строки 993–996

```
995 Возвращает After(s1, s2, s3).After(s4)
```

<a id="sym-1821188"></a>

## testing::internal::TypedExpectation::After

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 997 · function

```
TypedExpectation & testing::internal::TypedExpectation::After(const ExpectationSet & s1,const ExpectationSet & s2,const ExpectationSet & s3,const ExpectationSet & s4,const ExpectationSet & s5)
```

Границы Ctags · строки 997–1001

```
1000 Возвращает After(s1, s2, s3, s4).After(s5)
```

<a id="sym-1821189"></a>

## testing::internal::TypedExpectation::WillOnce

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1004 · function

```
TypedExpectation & testing::internal::TypedExpectation::WillOnce(const Action<F> & action)
```

Границы Ctags · строки 1004–1015

```
1005 Вызывает ExpectSpecProperty(last_clause_ <= kWillOnce, ".WillOnce() cannot appear after " ".WillRepeatedly() or .RetiresOnSaturation().")
1008 Записывает в last_clause_ значение kWillOnce
1010 Вызывает untyped_actions_.push_back(new Action<F>(action))
1011 Если (!cardinality_specified())
1012   Вызывает set_cardinality(Exactly(static_cast<int>(untyped_actions_.size())))
1014 Возвращает *this
```

<a id="sym-1821190"></a>

## testing::internal::TypedExpectation::WillRepeatedly

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1018 · function

```
TypedExpectation & testing::internal::TypedExpectation::WillRepeatedly(const Action<F> & action)
```

Границы Ctags · строки 1018–1040

```
1019 Если (last_clause_ == kWillRepeatedly)
1020   Вызывает ExpectSpecProperty(false, ".WillRepeatedly() cannot appear " "more than once in an EXPECT_CALL().")
1023 Иначе
1024   Вызывает ExpectSpecProperty(last_clause_ < kWillRepeatedly, ".WillRepeatedly() cannot appear " "after .RetiresOnSaturation().")
1028 Записывает в last_clause_ значение kWillRepeatedly
1029 Записывает в repeated_action_specified_ значение true
1031 Записывает в repeated_action_ значение action
1032 Если (!cardinality_specified())
1033   Вызывает set_cardinality(AtLeast(static_cast<int>(untyped_actions_.size())))
1038 Вызывает CheckActionCountIfNotDone()
1039 Возвращает *this
```

<a id="sym-1821191"></a>

## testing::internal::TypedExpectation::RetiresOnSaturation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1043 · function

```
TypedExpectation & testing::internal::TypedExpectation::RetiresOnSaturation()
```

Границы Ctags · строки 1043–1054

```
1044 Вызывает ExpectSpecProperty(last_clause_ < kRetiresOnSaturation, ".RetiresOnSaturation() cannot appear " "more than once.")
1047 Записывает в last_clause_ значение kRetiresOnSaturation
1048 Записывает в retires_on_saturation_ значение true
1052 Вызывает CheckActionCountIfNotDone()
1053 Возвращает *this
```

<a id="sym-1821192"></a>

## testing::internal::TypedExpectation::matchers

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1058 · function

```
const ArgumentMatcherTuple & testing::internal::TypedExpectation::matchers() const
```

Границы Ctags · строки 1058–1060

```
1059 Возвращает matchers_
```

<a id="sym-1821193"></a>

## testing::internal::TypedExpectation::extra_matcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1063 · function

```
const Matcher<const ArgumentTuple &> & testing::internal::TypedExpectation::extra_matcher() const
```

Границы Ctags · строки 1063–1065

```
1064 Возвращает extra_matcher_
```

<a id="sym-1821194"></a>

## testing::internal::TypedExpectation::repeated_action

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1068 · function

```
const Action<F> & testing::internal::TypedExpectation::repeated_action() const
```

Границы Ctags · строки 1068–1068

```
1068 Возвращает repeated_action_
```

<a id="sym-1821195"></a>

## testing::internal::TypedExpectation::MaybeDescribeExtraMatcherTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1072 · function

```
void testing::internal::TypedExpectation::MaybeDescribeExtraMatcherTo(::std::ostream * os)
```

AST · строки 1072–1078

```
1073 Если (extra_matcher_specified_)
1074   Операция — *os << "    Expected args: "
1075   Вызывает extra_matcher_.DescribeTo(os)
1076   Операция — *os << "\n"
```

<a id="sym-1821196"></a>

## testing::internal::TypedExpectation::GetHandle

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1086 · function

```
Expectation testing::internal::TypedExpectation::GetHandle()
```

Возвращает результат owner_->GetHandleOf с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1086

```
1086 Возвращает owner_->GetHandleOf(this)
```

<a id="sym-1821197"></a>

## testing::internal::TypedExpectation::Matches

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1093 · function

```
bool testing::internal::TypedExpectation::Matches(const ArgumentTuple & args) const
```

Границы Ctags · строки 1093–1097

```
1095 Вызывает g_gmock_mutex.AssertHeld()
1096 Возвращает TupleMatches(matchers_, args) && extra_matcher_.Matches(args)
```

<a id="sym-1821198"></a>

## testing::internal::TypedExpectation::ShouldHandleArguments

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1101 · function

```
bool testing::internal::TypedExpectation::ShouldHandleArguments(const ArgumentTuple & args) const
```

Границы Ctags · строки 1101–1111

```
1103 Вызывает g_gmock_mutex.AssertHeld()
1109 Вызывает CheckActionCountIfNotDone()
1110 Возвращает !is_retired() && AllPrerequisitesAreSatisfied() && Matches(args)
```

<a id="sym-1821199"></a>

## testing::internal::TypedExpectation::ExplainMatchResultTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1115 · function

```
void testing::internal::TypedExpectation::ExplainMatchResultTo(const ArgumentTuple & args,::std::ostream * os) const
```

Границы Ctags · строки 1115–1157

```
1119 Вызывает g_gmock_mutex.AssertHeld()
1121 Если (is_retired())
1122   Операция — *os << "         Expected: the expectation is active\n" << "           Actual: it is retired\n"
1124 Иначе
1124   Если (!Matches(args))
1125     Если (!TupleMatches(matchers_, args))
1126       Вызывает ExplainMatchFailureTupleTo(matchers_, args, os)
1128     Объявляет — StringMatchResultListener listener;
1129     Если (!extra_matcher_.MatchAndExplain(args, &listener))
1130       Операция — *os << "    Expected args: "
1131       Вызывает extra_matcher_.DescribeTo(os)
1132       Операция — *os << "\n           Actual: don't match"
1134       Вызывает internal::PrintIfNotEmpty(listener.str(), os)
1135       Операция — *os << "\n"
1137   Иначе
1137     Если (!AllPrerequisitesAreSatisfied())
1138       Операция — *os << "         Expected: all pre-requisites are satisfied\n" << "           Actual: the following immediate pre-requisites " << "are not satisfied:\n"
1141       Объявляет — ExpectationSet unsatisfied_prereqs;
1142       Вызывает FindUnsatisfiedPrerequisites(&unsatisfied_prereqs)
1143       Объявляет — int i = 0;
1144       Цикл — for (ExpectationSet::const_iterator it = unsatisfied_prereqs.begin(); it != unsatisfied_prereqs.end(); ++it)
1146         Вызывает it->expectation_base()->DescribeLocationTo(os)
1147         Операция — *os << "pre-requisite #" << i++ << "\n"
1149       Операция — *os << "                   (end of pre-requisites)\n"
1150     Иначе
1155       Операция — *os << "The call matches the expectation.\n"
```

<a id="sym-1821200"></a>

## testing::internal::TypedExpectation::GetCurrentAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1160 · function

```
const Action<F> & testing::internal::TypedExpectation::GetCurrentAction(const FunctionMocker<F> * mocker,const ArgumentTuple & args) const
```

Границы Ctags · строки 1160–1188

```
1163 Вызывает g_gmock_mutex.AssertHeld()
1164 Объявляет — const int count = call_count();
1165 Вызывает Assert(count >= 1, __FILE__, __LINE__, "call_count() is <= 0 when GetCurrentAction() is " "called - this should never happen.")
1169 Объявляет — const int action_count = static_cast<int>(untyped_actions_.size());
1170 Если (action_count > 0 && !repeated_action_specified_ && count > action_count)
1174   Объявляет — ::std::stringstream ss;
1175   Вызывает DescribeLocationTo(&ss)
1176   Операция — ss << "Actions ran out in " << source_text() << "...\n" << "Called " << count << " times, but only " << action_count << " WillOnce()" << (action_count == 1 ? " is" : "s are") << " specified - "
1180   Вызывает mocker->DescribeDefaultActionTo(args, &ss)
1181   Вызывает Log(kWarning, ss.str(), 1)
1184 Возвращает count <= action_count ? *static_cast<const Action<F>*>( untyped_actions_[static_cast<size_t>(count - 1)]) : repeated_action()
```

<a id="sym-1821201"></a>

## testing::internal::TypedExpectation::GetActionForArguments

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1197 · function

```
const Action<F> * testing::internal::TypedExpectation::GetActionForArguments(const FunctionMocker<F> * mocker,const ArgumentTuple & args,::std::ostream * what,::std::ostream * why)
```

Границы Ctags · строки 1197–1223

```
1202 Вызывает g_gmock_mutex.AssertHeld()
1203 Если (IsSaturated())
1205   Вызывает IncrementCallCount()
1206   Операция — *what << "Mock function called more times than expected - "
1207   Вызывает mocker->DescribeDefaultActionTo(args, what)
1208   Вызывает DescribeCallCountTo(why)
1210   Возвращает nullptr
1213 Вызывает IncrementCallCount()
1214 Вызывает RetireAllPreRequisites()
1216 Если (retires_on_saturation_ && IsSaturated())
1217   Вызывает Retire()
1221 Операция — *what << "Mock function call matches " << source_text() <<"...\n"
1222 Возвращает &(GetCurrentAction(mocker, args))
```

<a id="sym-1821202"></a>

## testing::internal::TypedExpectation::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1232 · prototype

```
testing::internal::TypedExpectation::GTEST_DISALLOW_COPY_AND_ASSIGN_(TypedExpectation)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821203"></a>

## testing::internal::LogWithLocation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1246 · prototype

```
GTEST_API_ void testing::internal::LogWithLocation(testing::internal::LogSeverity severity,const char * file,int line,const std::string & message)
```

Комментарий исходника

```
Logs a message including file and line number information.
```

<a id="sym-1821204"></a>

## testing::internal::MockSpec::MockSpec

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1259 · function

```
testing::internal::MockSpec::MockSpec(internal::FunctionMocker<F> * function_mocker,const ArgumentMatcherTuple & matchers)
```

AST · строки 1259–1261

```
1261 Инициализирует — : function_mocker_(function_mocker), matchers_(matchers)
1261 Пустое тело функции.
```

<a id="sym-1821205"></a>

## testing::internal::MockSpec::InternalDefaultActionSetAt

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1265 · function

```
internal::OnCallSpec<F> & testing::internal::MockSpec::InternalDefaultActionSetAt(const char * file,int line,const char * obj,const char * call)
```

Границы Ctags · строки 1265–1270

```
1267 Вызывает LogWithLocation(internal::kInfo, file, line, std::string("ON_CALL(") + obj + ", " + call + ") invoked")
1269 Возвращает function_mocker_->AddNewOnCallSpec(file, line, matchers_)
```

<a id="sym-1821206"></a>

## testing::internal::MockSpec::InternalExpectedAt

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1274 · function

```
internal::TypedExpectation<F> & testing::internal::MockSpec::InternalExpectedAt(const char * file,int line,const char * obj,const char * call)
```

Границы Ctags · строки 1274–1281

```
1276 Объявляет — const std::string source_text(std::string("EXPECT_CALL(") + obj + ", " + call + ")");
1278 Вызывает LogWithLocation(internal::kInfo, file, line, source_text + " invoked")
1279 Возвращает function_mocker_->AddNewExpectation( file, line, source_text, matchers_)
```

<a id="sym-1821207"></a>

## testing::internal::MockSpec::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1286 · function

```
MockSpec<F> & testing::internal::MockSpec::operator ()(const internal::WithoutMatchers &,void * const)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1286–1288

```
1287 Возвращает *this
```

<a id="sym-1821208"></a>

## testing::internal::MockSpec::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1299 · prototype

```
testing::internal::MockSpec::GTEST_DISALLOW_ASSIGN_(MockSpec)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1821209"></a>

## testing::internal::ReferenceOrValueWrapper::ReferenceOrValueWrapper

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1315 · function

```
testing::internal::ReferenceOrValueWrapper::ReferenceOrValueWrapper(T value)
```

AST · строки 1315–1317

```
1316 Инициализирует — : value_(std::move(value))
1316 Пустое тело функции.
```

<a id="sym-1821210"></a>

## testing::internal::ReferenceOrValueWrapper::Unwrap

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1322 · function

```
T testing::internal::ReferenceOrValueWrapper::Unwrap()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1322

```
1322 Возвращает std::move(value_)
```

<a id="sym-1821211"></a>

## testing::internal::ReferenceOrValueWrapper::Peek

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1328 · function

```
const T & testing::internal::ReferenceOrValueWrapper::Peek() const
```

Границы Ctags · строки 1328–1330

```
1329 Возвращает value_
```

<a id="sym-1821212"></a>

## testing::internal::ReferenceOrValueWrapper::ReferenceOrValueWrapper

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1344 · function

```
testing::internal::ReferenceOrValueWrapper::ReferenceOrValueWrapper(reference ref)
```

AST · строки 1344–1345

```
1345 Инициализирует — : value_ptr_(&ref)
1345 Пустое тело функции.
```

<a id="sym-1821213"></a>

## testing::internal::ReferenceOrValueWrapper::Unwrap

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1346 · function

```
T & testing::internal::ReferenceOrValueWrapper::Unwrap()
```

Границы Ctags · строки 1346–1346

```
1346 Возвращает *value_ptr_
```

<a id="sym-1821214"></a>

## testing::internal::ReferenceOrValueWrapper::Peek

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1347 · function

```
const T & testing::internal::ReferenceOrValueWrapper::Peek() const
```

Границы Ctags · строки 1347–1347

```
1347 Возвращает *value_ptr_
```

<a id="sym-1821215"></a>

## testing::internal::UntypedActionResultHolderBase::~UntypedActionResultHolderBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1370 · function

```
testing::internal::UntypedActionResultHolderBase::~UntypedActionResultHolderBase()
```

AST · строки 1370–1370

```
1370 Пустое тело функции.
```

<a id="sym-1821216"></a>

## testing::internal::UntypedActionResultHolderBase::PrintAsActionResult

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1373 · prototype

```
void testing::internal::UntypedActionResultHolderBase::PrintAsActionResult(::std::ostream * os) const
```

Явное объявление · строки 1373–1373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821217"></a>

## testing::internal::ActionResultHolder::Unwrap

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1381 · function

```
T testing::internal::ActionResultHolder::Unwrap()
```

Возвращает результат result_.Unwrap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1381–1383

```
1382 Возвращает result_.Unwrap()
```

<a id="sym-1821218"></a>

## testing::internal::ActionResultHolder::PrintAsActionResult

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1386 · function

```
void testing::internal::ActionResultHolder::PrintAsActionResult(::std::ostream * os) const
```

AST · строки 1386–1390

```
1387 Операция — *os << "\n          Returns: "
1389 Вызывает UniversalPrinter<T>::Print(result_.Peek(), os)
```

<a id="sym-1821219"></a>

## testing::internal::ActionResultHolder::PerformDefaultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1395 · function

```
ActionResultHolder * testing::internal::ActionResultHolder::PerformDefaultAction(const FunctionMocker<F> * func_mocker,typename Function<F>::ArgumentTuple && args,const std::string & call_description)
```

AST · строки 1395–1401

```
1399 Возвращает new ActionResultHolder(Wrapper(func_mocker->PerformDefaultAction( std::move(args), call_description)))
```

<a id="sym-1821220"></a>

## testing::internal::ActionResultHolder::PerformAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1406 · function

```
ActionResultHolder * testing::internal::ActionResultHolder::PerformAction(const Action<F> & action,typename Function<F>::ArgumentTuple && args)
```

AST · строки 1406–1410

```
1408 Возвращает new ActionResultHolder( Wrapper(action.Perform(std::move(args))))
```

<a id="sym-1821221"></a>

## testing::internal::ActionResultHolder::ActionResultHolder

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1415 · function

```
testing::internal::ActionResultHolder::ActionResultHolder(Wrapper result)
```

AST · строки 1415–1417

```
1416 Инициализирует — : result_(std::move(result))
1416 Пустое тело функции.
```

<a id="sym-1821222"></a>

## testing::internal::ActionResultHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1421 · prototype

```
testing::internal::ActionResultHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_(ActionResultHolder)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821223"></a>

## testing::internal::ActionResultHolder::Unwrap

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1428 · function

```
void testing::internal::ActionResultHolder::Unwrap()
```

AST · строки 1428–1428

```
1428 Пустое тело функции.
```

<a id="sym-1821224"></a>

## testing::internal::ActionResultHolder::PrintAsActionResult

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1430 · function

```
void testing::internal::ActionResultHolder::PrintAsActionResult(::std::ostream *) const
```

AST · строки 1430–1430

```
1430 Пустое тело функции.
```

<a id="sym-1821225"></a>

## testing::internal::ActionResultHolder::PerformDefaultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1435 · function

```
ActionResultHolder * testing::internal::ActionResultHolder::PerformDefaultAction(const FunctionMocker<F> * func_mocker,typename Function<F>::ArgumentTuple && args,const std::string & call_description)
```

AST · строки 1435–1441

```
1439 Вызывает func_mocker->PerformDefaultAction(std::move(args), call_description)
1440 Возвращает new ActionResultHolder
```

<a id="sym-1821226"></a>

## testing::internal::ActionResultHolder::PerformAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1446 · function

```
ActionResultHolder * testing::internal::ActionResultHolder::PerformAction(const Action<F> & action,typename Function<F>::ArgumentTuple && args)
```

AST · строки 1446–1450

```
1448 Вызывает action.Perform(std::move(args))
1449 Возвращает new ActionResultHolder
```

<a id="sym-1821227"></a>

## testing::internal::ActionResultHolder::ActionResultHolder

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1453 · function

```
testing::internal::ActionResultHolder::ActionResultHolder()
```

AST · строки 1453–1453

```
1453 Пустое тело функции.
```

<a id="sym-1821228"></a>

## testing::internal::ActionResultHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1454 · prototype

```
testing::internal::ActionResultHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_(ActionResultHolder)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821229"></a>

## testing::internal::FunctionMocker::FunctionMocker

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1469 · function

```
testing::internal::FunctionMocker::FunctionMocker()
```

AST · строки 1469–1469

```
1469 Пустое тело функции.
```

<a id="sym-1821230"></a>

## testing::internal::FunctionMocker::FunctionMocker

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1483 · prototype

```
testing::internal::FunctionMocker::FunctionMocker(const FunctionMocker &)
```

Явное объявление · строки 1483–1483

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1821231"></a>

## testing::internal::FunctionMocker::operator =

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1484 · prototype

```
FunctionMocker & testing::internal::FunctionMocker::operator =(const FunctionMocker &)
```

Явное объявление · строки 1484–1484

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1821232"></a>

## testing::internal::FunctionMocker::~FunctionMocker

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1489 · function

```
testing::internal::FunctionMocker::~FunctionMocker()
```

Границы Ctags · строки 1489–1494

```
1490 Объявляет — MutexLock l(&g_gmock_mutex);
1491 Вызывает VerifyAndClearExpectationsLocked()
1492 Вызывает Mock::UnregisterLocked(this)
1493 Вызывает ClearDefaultActionsLocked()
```

<a id="sym-1821233"></a>

## testing::internal::FunctionMocker::FindOnCallSpec

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1499 · function

```
const OnCallSpec<F> * testing::internal::FunctionMocker::FindOnCallSpec(const ArgumentTuple & args) const
```

AST · строки 1499–1510

```
1501 Цикл — for (UntypedOnCallSpecs::const_reverse_iterator it = untyped_on_call_specs_.rbegin(); it != untyped_on_call_specs_.rend(); ++it)
1504   Объявляет — const OnCallSpec<F>* spec = static_cast<const OnCallSpec<F>*>(*it);
1505   Если (spec->Matches(args))
1506     Возвращает spec
1509 Возвращает nullptr
```

<a id="sym-1821234"></a>

## testing::internal::FunctionMocker::PerformDefaultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1519 · function

```
Result testing::internal::FunctionMocker::PerformDefaultAction(ArgumentTuple && args,const std::string & call_description) const
```

AST · строки 1519–1538

```
1521 Объявляет — const OnCallSpec<F>* const spec = this->FindOnCallSpec(args);
1523 Если (spec != nullptr)
1524   Возвращает spec->GetAction().Perform(std::move(args))
1526 Объявляет — const std::string message = call_description + "\n    The mock function has no default action " "set, and its return type has no default value set.";
1530 Ветка препроцессора — #if GTEST_HAS_EXCEPTIONS
1531   Если (!DefaultValue<Result>::Exists())
1532     Выбрасывает исключение — throw std::runtime_error(message);
1534   Ветка препроцессора — #else
1535     Вызывает Assert(DefaultValue<Result>::Exists(), "", -1, message)
1537 Возвращает DefaultValue<Result>::Get()
```

<a id="sym-1821235"></a>

## testing::internal::FunctionMocker::UntypedPerformDefaultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1545 · function

```
UntypedActionResultHolderBase * testing::internal::FunctionMocker::UntypedPerformDefaultAction(void * untyped_args,const std::string & call_description) const
```

AST · строки 1545–1551

```
1548 Объявляет — ArgumentTuple* args = static_cast<ArgumentTuple*>(untyped_args);
1549 Возвращает ResultHolder::PerformDefaultAction(this, std::move(*args), call_description)
```

<a id="sym-1821236"></a>

## testing::internal::FunctionMocker::UntypedPerformAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1557 · function

```
UntypedActionResultHolderBase * testing::internal::FunctionMocker::UntypedPerformAction(const void * untyped_action,void * untyped_args) const
```

AST · строки 1557–1564

```
1561 Объявляет — const Action<F> action = *static_cast<const Action<F>*>(untyped_action);
1562 Объявляет — ArgumentTuple* args = static_cast<ArgumentTuple*>(untyped_args);
1563 Возвращает ResultHolder::PerformAction(action, std::move(*args))
```

<a id="sym-1821237"></a>

## testing::internal::FunctionMocker::ClearDefaultActionsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1568 · function

```
void testing::internal::FunctionMocker::ClearDefaultActionsLocked()
```

Границы Ctags · строки 1568–1592

```
1570 Вызывает g_gmock_mutex.AssertHeld()
1579 Объявляет — UntypedOnCallSpecs specs_to_delete;
1580 Вызывает untyped_on_call_specs_.swap(specs_to_delete)
1582 Вызывает g_gmock_mutex.Unlock()
1583 Цикл — for (UntypedOnCallSpecs::const_iterator it = specs_to_delete.begin(); it != specs_to_delete.end(); ++it)
1586   Операция — delete static_cast<const OnCallSpec<F>*>(*it)
1591 Вызывает g_gmock_mutex.Lock()
```

<a id="sym-1821238"></a>

## testing::internal::FunctionMocker::Invoke

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1597 · function

```
Result testing::internal::FunctionMocker::Invoke(Args...args)
```

Границы Ctags · строки 1597–1602

```
1598 Объявляет — ArgumentTuple tuple(std::forward<Args>(args)...);
1599 Объявляет — std::unique_ptr<ResultHolder> holder(DownCast_<ResultHolder*>( this->UntypedInvokeWith(static_cast<void*>(&tuple))));
1601 Возвращает holder->Unwrap()
```

<a id="sym-1821239"></a>

## testing::internal::FunctionMocker::With

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1604 · function

```
MockSpec<F> testing::internal::FunctionMocker::With(Matcher<Args>...m)
```

AST · строки 1604–1606

```
1605 Возвращает MockSpec<F>(this, ::std::make_tuple(std::move(m)...))
```

<a id="sym-1821240"></a>

## testing::internal::FunctionMocker::AddNewOnCallSpec

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1615 · function

```
OnCallSpec<F> & testing::internal::FunctionMocker::AddNewOnCallSpec(const char * file,int line,const ArgumentMatcherTuple & m)
```

Границы Ctags · строки 1615–1623

```
1619 Вызывает Mock::RegisterUseByOnCallOrExpectCall(MockObject(), file, line)
1620 Объявляет — OnCallSpec<F>* const on_call_spec = new OnCallSpec<F>(file, line, m);
1621 Вызывает untyped_on_call_specs_.push_back(on_call_spec)
1622 Возвращает *on_call_spec
```

<a id="sym-1821241"></a>

## testing::internal::FunctionMocker::AddNewExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1626 · function

```
TypedExpectation<F> & testing::internal::FunctionMocker::AddNewExpectation(const char * file,int line,const std::string & source_text,const ArgumentMatcherTuple & m)
```

Границы Ctags · строки 1626–1645

```
1630 Вызывает Mock::RegisterUseByOnCallOrExpectCall(MockObject(), file, line)
1631 Объявляет — TypedExpectation<F>* const expectation = new TypedExpectation<F>(this, file, line, source_text, m);
1633 Объявляет — const std::shared_ptr<ExpectationBase> untyped_expectation(expectation);
1636 Вызывает untyped_expectations_.push_back(untyped_expectation)
1639 Объявляет — Sequence* const implicit_sequence = g_gmock_implicit_sequence.get();
1640 Если (implicit_sequence != nullptr)
1641   Вызывает implicit_sequence->AddExpectation(Expectation(untyped_expectation))
1644 Возвращает *expectation
```

<a id="sym-1821242"></a>

## testing::internal::FunctionMocker::DescribeDefaultActionTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1655 · function

```
void testing::internal::FunctionMocker::DescribeDefaultActionTo(const ArgumentTuple & args,::std::ostream * os) const
```

AST · строки 1655–1666

```
1657 Объявляет — const OnCallSpec<F>* const spec = FindOnCallSpec(args);
1659 Если (spec == nullptr)
1660   Операция — *os << (std::is_void<Result>::value ? "returning directly.\n" : "returning default value.\n")
1662 Иначе
1663   Операция — *os << "taking default action specified at:\n" << FormatFileLocation(spec->file(), spec->line()) << "\n"
```

<a id="sym-1821243"></a>

## testing::internal::FunctionMocker::UntypedDescribeUninterestingCall

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1671 · function

```
void testing::internal::FunctionMocker::UntypedDescribeUninterestingCall(const void * untyped_args,::std::ostream * os) const
```

Границы Ctags · строки 1671–1680

```
1674 Объявляет — const ArgumentTuple& args = *static_cast<const ArgumentTuple*>(untyped_args);
1676 Операция — *os << "Uninteresting mock function call - "
1677 Вызывает DescribeDefaultActionTo(args, os)
1678 Операция — *os << "    Function call: " << Name()
1679 Вызывает UniversalPrint(args, os)
```

<a id="sym-1821244"></a>

## testing::internal::FunctionMocker::UntypedFindMatchingExpectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1698 · function

```
const ExpectationBase * testing::internal::FunctionMocker::UntypedFindMatchingExpectation(const void * untyped_args,const void ** untyped_action,bool * is_excessive,::std::ostream * what,::std::ostream * why)
```

Границы Ctags · строки 1698–1720

```
1702 Объявляет — const ArgumentTuple& args = *static_cast<const ArgumentTuple*>(untyped_args);
1704 Объявляет — MutexLock l(&g_gmock_mutex);
1705 Объявляет — TypedExpectation<F>* exp = this->FindMatchingExpectationLocked(args);
1706 Если (exp == nullptr)
1707   Вызывает this->FormatUnexpectedCallMessageLocked(args, what, why)
1708   Возвращает nullptr
1714 Записывает в *is_excessive значение exp->IsSaturated()
1715 Объявляет — const Action<F>* action = exp->GetActionForArguments(this, args, what, why);
1716 Если (action != nullptr && action->IsDoDefault())
1717   Записывает в action значение nullptr
1718 Записывает в *untyped_action значение action
1719 Возвращает exp
```

<a id="sym-1821245"></a>

## testing::internal::FunctionMocker::UntypedPrintArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1723 · function

```
void testing::internal::FunctionMocker::UntypedPrintArgs(const void * untyped_args,::std::ostream * os) const
```

AST · строки 1723–1728

```
1725 Объявляет — const ArgumentTuple& args = *static_cast<const ArgumentTuple*>(untyped_args);
1727 Вызывает UniversalPrint(args, os)
```

<a id="sym-1821246"></a>

## testing::internal::FunctionMocker::FindMatchingExpectationLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1732 · function

```
TypedExpectation<F> * testing::internal::FunctionMocker::FindMatchingExpectationLocked(const ArgumentTuple & args) const
```

Границы Ctags · строки 1732–1748

```
1735 Вызывает g_gmock_mutex.AssertHeld()
1738 Цикл — for (typename UntypedExpectations::const_reverse_iterator it = untyped_expectations_.rbegin(); it != untyped_expectations_.rend(); ++it)
1741   Объявляет — TypedExpectation<F>* const exp = static_cast<TypedExpectation<F>*>(it->get());
1743   Если (exp->ShouldHandleArguments(args))
1744     Возвращает exp
1747 Возвращает nullptr
```

<a id="sym-1821247"></a>

## testing::internal::FunctionMocker::FormatUnexpectedCallMessageLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1751 · function

```
void testing::internal::FunctionMocker::FormatUnexpectedCallMessageLocked(const ArgumentTuple & args,::std::ostream * os,::std::ostream * why) const
```

Границы Ctags · строки 1751–1760

```
1756 Вызывает g_gmock_mutex.AssertHeld()
1757 Операция — *os << "\nUnexpected mock function call - "
1758 Вызывает DescribeDefaultActionTo(args, os)
1759 Вызывает PrintTriedExpectationsLocked(args, why)
```

<a id="sym-1821248"></a>

## testing::internal::FunctionMocker::PrintTriedExpectationsLocked

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1764 · function

```
void testing::internal::FunctionMocker::PrintTriedExpectationsLocked(const ArgumentTuple & args,::std::ostream * why) const
```

Границы Ctags · строки 1764–1786

```
1768 Вызывает g_gmock_mutex.AssertHeld()
1769 Объявляет — const size_t count = untyped_expectations_.size();
1770 Операция — *why << "Google Mock tried the following " << count << " " << (count == 1 ? "expectation, but it didn't match" : "expectations, but none matched") << ":\n"
1774 Цикл — for (size_t i = 0; i < count; i++)
1775   Объявляет — TypedExpectation<F>* const expectation = static_cast<TypedExpectation<F>*>(untyped_expectations_[i].get());
1777   Операция — *why << "\n"
1778   Вызывает expectation->DescribeLocationTo(why)
1779   Если (count > 1)
1780     Операция — *why << "tried expectation #" << i << ": "
1782   Операция — *why << expectation->source_text() << "...\n"
1783   Вызывает expectation->ExplainMatchResultTo(args, why)
1784   Вызывает expectation->DescribeCallCountTo(why)
```

<a id="sym-1821249"></a>

## testing::internal::GTEST_DISABLE_MSC_WARNINGS_POP_

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1789 · prototype

```
testing::internal::GTEST_DISABLE_MSC_WARNINGS_POP_()
```

[Одноимённые определения макроса](macros.md#macro-604)

<a id="sym-1821250"></a>

## testing::MockFunction::MockFunction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1849 · function

```
testing::MockFunction::MockFunction()
```

AST · строки 1849–1849

```
1849 Пустое тело функции.
```

<a id="sym-1821251"></a>

## testing::MockFunction::MockFunction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1850 · prototype

```
testing::MockFunction::MockFunction(const MockFunction &)
```

Явное объявление · строки 1850–1850

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1821252"></a>

## testing::MockFunction::operator =

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1851 · prototype

```
MockFunction & testing::MockFunction::operator =(const MockFunction &)
```

Явное объявление · строки 1851–1851

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1821253"></a>

## testing::MockFunction::AsStdFunction

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1853 · function

```
std::function<R (Args...)> testing::MockFunction::AsStdFunction()
```

AST · строки 1853–1857

```
1854 Возвращает [this](Args... args) -> R { return this->Call(std::forward<Args>(args)...); }
```

<a id="sym-1821254"></a>

## testing::MockFunction::AsStdFunction::__anon4b5679a40102

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1854 · function

```
R testing::MockFunction::AsStdFunction::__anon4b5679a40102(Args... args)
```

Лямбда AST · строки 1854–1856

```
1854 Захват лямбды — [this]
1855 Возвращает this->Call(std::forward<Args>(args)...)
```

<a id="sym-1821255"></a>

## testing::MockFunction::Call

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1860 · function

```
R testing::MockFunction::Call(Args...args)
```

AST · строки 1860–1863

```
1861 Вызывает mock_.SetOwnerAndName(this, "Call")
1862 Возвращает mock_.Invoke(std::forward<Args>(args)...)
```

<a id="sym-1821256"></a>

## testing::MockFunction::gmock_Call

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1865 · function

```
internal::MockSpec<R (Args...)> testing::MockFunction::gmock_Call(Matcher<Args>...m)
```

AST · строки 1865–1868

```
1866 Вызывает mock_.RegisterOwner(this)
1867 Возвращает mock_.With(std::move(m)...)
```

<a id="sym-1821257"></a>

## testing::MockFunction::gmock_Call

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1870 · function

```
internal::MockSpec<R (Args...)> testing::MockFunction::gmock_Call(const internal::WithoutMatchers &,R (*)(Args...))
```

AST · строки 1870–1873

```
1872 Возвращает this->gmock_Call(::testing::A<Args>()...)
```

<a id="sym-1821258"></a>

## testing::Const

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1902 · function

```
const T & testing::Const(const T & x)
```

Границы Ctags · строки 1902–1902

```
1902 Возвращает x
```

<a id="sym-1821259"></a>

## testing::Expectation::Expectation

Source/ThirdParty/GoogleTest/include/gmock/gmock-spec-builders.h, строка 1905 · function

```
testing::Expectation::Expectation(internal::ExpectationBase & exp)
```

AST · строки 1905–1906

```
1906 Инициализирует — : expectation_base_(exp.GetHandle().expectation_base())
1906 Пустое тело функции.
```

<a id="sym-1821260"></a>

## testing::GMOCK_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 74 · prototype

```
testing::GMOCK_DECLARE_bool_(catch_leaked_mocks)
```

[Одноимённые определения макроса](macros.md#macro-592)

Комментарий исходника

```
Declares Google Mock flags that we want a user to use programmatically.
```

<a id="sym-1821261"></a>

## testing::GMOCK_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 75 · prototype

```
testing::GMOCK_DECLARE_string_(verbose)
```

[Одноимённые определения макроса](macros.md#macro-594)

<a id="sym-1821262"></a>

## testing::GMOCK_DECLARE_int32_

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 76 · prototype

```
testing::GMOCK_DECLARE_int32_(default_mock_behavior)
```

[Одноимённые определения макроса](macros.md#macro-593)

<a id="sym-1821263"></a>

## testing::InitGoogleMock

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 89 · prototype

```
GTEST_API_ void testing::InitGoogleMock(int * argc,char ** argv)
```

Комментарий исходника

```
Initializes Google Mock.  This must be called before running the
tests.  In particular, it parses the command line for the flags
that Google Mock recognizes.  Whenever a Google Mock flag is seen,
it is removed from argv, and *argc is decremented.

No value is returned.  Instead, the Google Mock flag variables are
updated.

Since Google Test is needed for Google Mock to work, this function
also initializes Google Test and parses its flags, if that hasn't
been done.
```

<a id="sym-1821264"></a>

## testing::InitGoogleMock

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 93 · prototype

```
GTEST_API_ void testing::InitGoogleMock(int * argc,wchar_t ** argv)
```

Комментарий исходника

```
This overloaded version can be used in Windows programs compiled in
UNICODE mode.
```

<a id="sym-1821265"></a>

## testing::InitGoogleMock

Source/ThirdParty/GoogleTest/include/gmock/gmock.h, строка 97 · prototype

```
GTEST_API_ void testing::InitGoogleMock()
```

Комментарий исходника

```
This overloaded version can be used on Arduino/embedded platforms where
there is no argc/argv.
```

<a id="sym-1821266"></a>

## testing::internal::IgnoredValue::IgnoredValue

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-generated-internal-utils.h, строка 63 · function

```
testing::internal::IgnoredValue::IgnoredValue(const T &)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1821267"></a>

## testing::internal::JoinAsTuple

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 66 · prototype

```
GTEST_API_ std::string testing::internal::JoinAsTuple(const Strings & fields)
```

Комментарий исходника

```
Joins a vector of strings as if they are fields of a tuple; returns
the joined string.
```

<a id="sym-1821268"></a>

## testing::internal::ConvertIdentifierNameToWords

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 72 · prototype

```
GTEST_API_ std::string testing::internal::ConvertIdentifierNameToWords(const char * id_name)
```

Комментарий исходника

```
Converts an identifier name to a space-separated list of lower-case
words.  Each maximum substring of the form [A-Za-z][a-z]*|\d+ is
treated as one word.  For example, both "FooBar123" and
"foo_bar_123" are converted to "foo bar 123".
```

<a id="sym-1821269"></a>

## testing::internal::GetRawPointer

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 92 · function

```
const typename Pointer::element_type * testing::internal::GetRawPointer(const Pointer & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает p.get()
```

<a id="sym-1821270"></a>

## testing::internal::GetRawPointer

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 97 · function

```
Element * testing::internal::GetRawPointer(Element * p)
```

AST · строки 97–97

```
97 Возвращает p
```

<a id="sym-1821271"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 127 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(bool,kBool)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821272"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 130 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(char,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

Комментарий исходника

```
All standard integer types.
```

<a id="sym-1821273"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 131 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(signed char,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821274"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 132 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(unsigned char,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821275"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 133 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(short,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821276"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 134 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(unsigned short,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821277"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 135 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(int,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821278"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 136 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(unsigned int,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821279"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 137 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(long,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821280"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 138 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(unsigned long,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821281"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 141 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(wchar_t,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821282"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 145 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(Int64,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

Комментарий исходника

```
Non-standard integer types.
```

<a id="sym-1821283"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 146 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(UInt64,kInteger)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821284"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 149 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(float,kFloatingPoint)
```

[Одноимённые определения макроса](macros.md#macro-591)

Комментарий исходника

```
All standard floating-point types.
```

<a id="sym-1821285"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 150 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(double,kFloatingPoint)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821286"></a>

## testing::internal::GMOCK_DECLARE_KIND_

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 151 · prototype

```
testing::internal::GMOCK_DECLARE_KIND_(long double,kFloatingPoint)
```

[Одноимённые определения макроса](macros.md#macro-591)

<a id="sym-1821287"></a>

## testing::internal::FailureReporterInterface::~FailureReporterInterface

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 254 · function

```
testing::internal::FailureReporterInterface::~FailureReporterInterface()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1821288"></a>

## testing::internal::FailureReporterInterface::ReportFailure

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 257 · prototype

```
void testing::internal::FailureReporterInterface::ReportFailure(FailureType type,const char * file,int line,const std::string & message)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821289"></a>

## testing::internal::GetFailureReporter

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 262 · prototype

```
GTEST_API_ FailureReporterInterface * testing::internal::GetFailureReporter()
```

Комментарий исходника

```
Returns the failure reporter used by Google Mock.
```

<a id="sym-1821290"></a>

## testing::internal::Assert

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 269 · function

```
void testing::internal::Assert(bool condition,const char * file,int line,const std::string & msg)
```

AST · строки 269–275

```
271 Если (!condition)
272   Вызывает GetFailureReporter()->ReportFailure(FailureReporterInterface::kFatal, file, line, msg)
```

<a id="sym-1821291"></a>

## testing::internal::Assert

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 276 · function

```
void testing::internal::Assert(bool condition,const char * file,int line)
```

Передаёт управление Assert с аргументами condition, file, line, "Assertion failed.". Сам вызов записан как отдельная инструкция.

AST · строки 276–278

```
277 Вызывает Assert(condition, file, line, "Assertion failed.")
```

<a id="sym-1821292"></a>

## testing::internal::Expect

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 282 · function

```
void testing::internal::Expect(bool condition,const char * file,int line,const std::string & msg)
```

AST · строки 282–288

```
284 Если (!condition)
285   Вызывает GetFailureReporter()->ReportFailure(FailureReporterInterface::kNonfatal, file, line, msg)
```

<a id="sym-1821293"></a>

## testing::internal::Expect

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 289 · function

```
void testing::internal::Expect(bool condition,const char * file,int line)
```

Передаёт управление Expect с аргументами condition, file, line, "Expectation failed.". Сам вызов записан как отдельная инструкция.

AST · строки 289–291

```
290 Вызывает Expect(condition, file, line, "Expectation failed.")
```

<a id="sym-1821294"></a>

## testing::internal::LogIsVisible

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 310 · prototype

```
GTEST_API_ bool testing::internal::LogIsVisible(LogSeverity severity)
```

Комментарий исходника

```
Returns true if and only if a log with the given severity is visible
according to the --gmock_verbose flag.
```

<a id="sym-1821295"></a>

## testing::internal::Log

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 319 · prototype

```
GTEST_API_ void testing::internal::Log(LogSeverity severity,const std::string & message,int stack_frames_to_skip)
```

Комментарий исходника

```
Prints the given message to stdout if and only if 'severity' >= the level
specified by the --gmock_verbose flag.  If stack_frames_to_skip >=
0, also prints the stack trace excluding the top
stack_frames_to_skip frames.  In opt mode, any positive
stack_frames_to_skip is treated as 0, since we don't know which
function calls will be inlined by the compiler and need to be
conservative.
```

<a id="sym-1821296"></a>

## testing::internal::WithoutMatchers::WithoutMatchers

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 330 · function

```
testing::internal::WithoutMatchers::WithoutMatchers()
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1821297"></a>

## testing::internal::GetWithoutMatchers

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 335 · prototype

```
GTEST_API_ WithoutMatchers testing::internal::GetWithoutMatchers()
```

Комментарий исходника

```
Internal use only: access the singleton instance of WithoutMatchers.
```

<a id="sym-1821298"></a>

## testing::internal::Invalid

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 352 · function

```
T testing::internal::Invalid()
```

AST · строки 352–358

```
353 Вызывает Assert(false, "", -1, "Internal error: attempt to return invalid value")
357 Возвращает Invalid<T>()
```

<a id="sym-1821299"></a>

## testing::internal::StlContainerView::ConstReference

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 386 · function

```
const_reference testing::internal::StlContainerView::ConstReference(const RawContainer & container)
```

AST · строки 386–390

```
387 Операция — static_assert(!std::is_const<RawContainer>::value, "RawContainer type must not be const");
389 Возвращает container
```

<a id="sym-1821300"></a>

## testing::internal::StlContainerView::Copy

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 391 · function

```
type testing::internal::StlContainerView::Copy(const RawContainer & container)
```

AST · строки 391–391

```
391 Возвращает container
```

<a id="sym-1821301"></a>

## testing::internal::StlContainerView::ConstReference

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 407 · function

```
const_reference testing::internal::StlContainerView::ConstReference(const Element (& array)[N])
```

AST · строки 407–411

```
408 Операция — static_assert(std::is_same<Element, RawElement>::value, "Element type must not be const");
410 Возвращает type(array, N, RelationToSourceReference())
```

<a id="sym-1821302"></a>

## testing::internal::StlContainerView::Copy

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 412 · function

```
type testing::internal::StlContainerView::Copy(const Element (& array)[N])
```

AST · строки 412–414

```
413 Возвращает type(array, N, RelationToSourceCopy())
```

<a id="sym-1821303"></a>

## testing::internal::StlContainerView::ConstReference

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 427 · function

```
const_reference testing::internal::StlContainerView::ConstReference(const::std::tuple<ElementPointer,Size> & array)
```

AST · строки 427–431

```
429 Возвращает type(std::get<0>(array), std::get<1>(array), RelationToSourceReference())
```

<a id="sym-1821304"></a>

## testing::internal::StlContainerView::Copy

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 432 · function

```
type testing::internal::StlContainerView::Copy(const::std::tuple<ElementPointer,Size> & array)
```

AST · строки 432–434

```
433 Возвращает type(std::get<0>(array), std::get<1>(array), RelationToSourceCopy())
```

<a id="sym-1821305"></a>

## testing::internal::IllegalDoDefault

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 457 · prototype

```
GTEST_API_ void testing::internal::IllegalDoDefault(const char * file,int line)
```

Комментарий исходника

```
Emit an assertion failure due to incorrect DoDefault() usage. Out-of-lined to
reduce code size.
```

<a id="sym-1821306"></a>

## testing::internal::ApplyImpl

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 460 · function

```
decltype(std::forward<F> (f)(std::get<Idx> (std::forward<Tuple> (args))...)) testing::internal::ApplyImpl(F && f,Tuple && args,IndexSequence<Idx...>)
```

AST · строки 460–463

```
462 Возвращает std::forward<F>(f)(std::get<Idx>(std::forward<Tuple>(args))...)
```

<a id="sym-1821307"></a>

## testing::internal::Apply

Source/ThirdParty/GoogleTest/include/gmock/internal/gmock-internal-utils.h, строка 467 · function

```
decltype(ApplyImpl (std::forward<F> (f),std::forward<Tuple> (args),MakeIndexSequence<std::tuple_size<Tuple>::value> ())) testing::internal::Apply(F && f,Tuple && args)
```

AST · строки 467–472

```
470 Возвращает ApplyImpl(std::forward<F>(f), std::forward<Tuple>(args), MakeIndexSequence<std::tuple_size<Tuple>::value>())
```

<a id="sym-1821308"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 50 · prototype

```
testing::GTEST_DECLARE_string_(death_test_style)
```

[Одноимённые определения макроса](macros.md#macro-602)

Комментарий исходника

```
This flag controls the style of death tests.  Valid values are "threadsafe",
meaning that the death test child process will re-execute the test binary
from the start, running only a single death test, or "fast",
meaning that the child process will execute the test logic immediately
after forking.
```

<a id="sym-1821309"></a>

## testing::internal::InDeathTestChild

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 61 · prototype

```
GTEST_API_ bool testing::internal::InDeathTestChild()
```

Комментарий исходника

```
Returns a Boolean value indicating whether the caller is currently
executing in the context of the death test child process.  Tools such as
Valgrind heap checkers may need this to modify their behavior in death
tests.  IMPORTANT: This is an internal utility.  Using it may break the
implementation of death tests.  User code MUST NOT use it.
```

<a id="sym-1821310"></a>

## testing::ExitedWithCode::ExitedWithCode

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 192 · prototype

```
testing::ExitedWithCode::ExitedWithCode(int exit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821311"></a>

## testing::ExitedWithCode::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 193 · prototype

```
bool testing::ExitedWithCode::operator ()(int exit_status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821312"></a>

## testing::ExitedWithCode::operator =

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 196 · prototype

```
void testing::ExitedWithCode::operator =(const ExitedWithCode & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1821313"></a>

## testing::KilledBySignal::KilledBySignal

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 207 · prototype

```
testing::KilledBySignal::KilledBySignal(int signum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821314"></a>

## testing::KilledBySignal::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-death-test.h, строка 208 · prototype

```
bool testing::KilledBySignal::operator ()(int exit_status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821315"></a>

## testing::MatchResultListener::MatchResultListener

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 85 · function

```
testing::MatchResultListener::MatchResultListener(::std::ostream * os)
```

AST · строки 85–85

```
85 Инициализирует — : stream_(os)
85 Пустое тело функции.
```

<a id="sym-1821316"></a>

## testing::MatchResultListener::~MatchResultListener

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 86 · prototype

```
testing::MatchResultListener::~MatchResultListener()
```

[Разбор связанной реализации](symbols-1822.md#sym-1821321)

<a id="sym-1821317"></a>

## testing::MatchResultListener::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 91 · function

```
MatchResultListener & testing::MatchResultListener::operator <<(const T & x)
```

Границы Ctags · строки 91–94

```
92 Если (stream_ != nullptr)
92   Операция — *stream_ << x
93 Возвращает *this
```

<a id="sym-1821318"></a>

## testing::MatchResultListener::stream

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 97 · function

```
::std::ostream * testing::MatchResultListener::stream()
```

AST · строки 97–97

```
97 Возвращает stream_
```

<a id="sym-1821319"></a>

## testing::MatchResultListener::IsInterested

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 103 · function

```
bool testing::MatchResultListener::IsInterested() const
```

Результат определяет оператор != для левого операнда stream_ и правого операнда nullptr.

AST · строки 103–103

```
103 Возвращает stream_ != nullptr
```

<a id="sym-1821320"></a>

## testing::MatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 108 · prototype

```
testing::MatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_(MatchResultListener)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821321"></a>

## testing::MatchResultListener::~MatchResultListener

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 111 · function

```
testing::MatchResultListener::~MatchResultListener()
```

AST · строки 111–112

```
111 Пустое тело функции.
```

<a id="sym-1821322"></a>

## testing::MatcherDescriberInterface::~MatcherDescriberInterface

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 118 · function

```
testing::MatcherDescriberInterface::~MatcherDescriberInterface()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1821323"></a>

## testing::MatcherDescriberInterface::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 125 · prototype

```
void testing::MatcherDescriberInterface::DescribeTo(::std::ostream * os) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821324"></a>

## testing::MatcherDescriberInterface::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 133 · function

```
void testing::MatcherDescriberInterface::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 133–137

```
134 Операция — *os << "not ("
135 Вызывает DescribeTo(os)
136 Операция — *os << ")"
```

<a id="sym-1821325"></a>

## testing::MatcherInterface::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 175 · prototype

```
bool testing::MatcherInterface::MatchAndExplain(T x,MatchResultListener * listener) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821326"></a>

## testing::internal::MatcherInterfaceAdapter::MatcherInterfaceAdapter

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 188 · function

```
testing::internal::MatcherInterfaceAdapter::MatcherInterfaceAdapter(const MatcherInterface<T> * impl)
```

AST · строки 188–189

```
189 Инициализирует — : impl_(impl)
189 Пустое тело функции.
```

<a id="sym-1821327"></a>

## testing::internal::MatcherInterfaceAdapter::~MatcherInterfaceAdapter

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 190 · function

```
testing::internal::MatcherInterfaceAdapter::~MatcherInterfaceAdapter()
```

AST · строки 190–190

```
190 Операция — delete impl_
```

<a id="sym-1821328"></a>

## testing::internal::MatcherInterfaceAdapter::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 192 · function

```
void testing::internal::MatcherInterfaceAdapter::DescribeTo(::std::ostream * os) const
```

Передаёт управление impl_->DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает impl_->DescribeTo(os)
```

<a id="sym-1821329"></a>

## testing::internal::MatcherInterfaceAdapter::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 194 · function

```
void testing::internal::MatcherInterfaceAdapter::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление impl_->DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 194–196

```
195 Вызывает impl_->DescribeNegationTo(os)
```

<a id="sym-1821330"></a>

## testing::internal::MatcherInterfaceAdapter::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 198 · function

```
bool testing::internal::MatcherInterfaceAdapter::MatchAndExplain(const T & x,MatchResultListener * listener) const
```

Возвращает результат impl_->MatchAndExplain с аргументами x, listener. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает impl_->MatchAndExplain(x, listener)
```

<a id="sym-1821331"></a>

## testing::internal::MatcherInterfaceAdapter::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 206 · prototype

```
testing::internal::MatcherInterfaceAdapter::GTEST_DISALLOW_COPY_AND_ASSIGN_(MatcherInterfaceAdapter)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821332"></a>

## testing::internal::AnyEq::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 211 · function

```
bool testing::internal::AnyEq::operator ()(const A & a,const B & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 211–211

```
211 Возвращает a == b
```

<a id="sym-1821333"></a>

## testing::internal::AnyNe::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 215 · function

```
bool testing::internal::AnyNe::operator ()(const A & a,const B & b) const
```

Результат определяет оператор != для левого операнда a и правого операнда b.

AST · строки 215–215

```
215 Возвращает a != b
```

<a id="sym-1821334"></a>

## testing::internal::AnyLt::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 219 · function

```
bool testing::internal::AnyLt::operator ()(const A & a,const B & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 219–219

```
219 Возвращает a < b
```

<a id="sym-1821335"></a>

## testing::internal::AnyGt::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 223 · function

```
bool testing::internal::AnyGt::operator ()(const A & a,const B & b) const
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 223–223

```
223 Возвращает a > b
```

<a id="sym-1821336"></a>

## testing::internal::AnyLe::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 227 · function

```
bool testing::internal::AnyLe::operator ()(const A & a,const B & b) const
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 227–227

```
227 Возвращает a <= b
```

<a id="sym-1821337"></a>

## testing::internal::AnyGe::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 231 · function

```
bool testing::internal::AnyGe::operator ()(const A & a,const B & b) const
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 231–231

```
231 Возвращает a >= b
```

<a id="sym-1821338"></a>

## testing::internal::DummyMatchResultListener::DummyMatchResultListener

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 237 · function

```
testing::internal::DummyMatchResultListener::DummyMatchResultListener()
```

AST · строки 237–237

```
237 Инициализирует — : MatchResultListener(nullptr)
237 Пустое тело функции.
```

<a id="sym-1821339"></a>

## testing::internal::DummyMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 240 · prototype

```
testing::internal::DummyMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_(DummyMatchResultListener)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821340"></a>

## testing::internal::StreamMatchResultListener::StreamMatchResultListener

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 248 · function

```
testing::internal::StreamMatchResultListener::StreamMatchResultListener(::std::ostream * os)
```

AST · строки 248–249

```
249 Инициализирует — : MatchResultListener(os)
249 Пустое тело функции.
```

<a id="sym-1821341"></a>

## testing::internal::StreamMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 252 · prototype

```
testing::internal::StreamMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_(StreamMatchResultListener)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821342"></a>

## testing::internal::MatcherBase::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 263 · function

```
bool testing::internal::MatcherBase::MatchAndExplain(const T & x,MatchResultListener * listener) const
```

Возвращает результат impl_->MatchAndExplain с аргументами x, listener. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает impl_->MatchAndExplain(x, listener)
```

<a id="sym-1821343"></a>

## testing::internal::MatcherBase::Matches

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 268 · function

```
bool testing::internal::MatcherBase::Matches(const T & x) const
```

AST · строки 268–271

```
269 Объявляет — DummyMatchResultListener dummy;
270 Возвращает MatchAndExplain(x, &dummy)
```

<a id="sym-1821344"></a>

## testing::internal::MatcherBase::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 274 · function

```
void testing::internal::MatcherBase::DescribeTo(::std::ostream * os) const
```

Передаёт управление impl_->DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 274–274

```
274 Вызывает impl_->DescribeTo(os)
```

<a id="sym-1821345"></a>

## testing::internal::MatcherBase::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 277 · function

```
void testing::internal::MatcherBase::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление impl_->DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает impl_->DescribeNegationTo(os)
```

<a id="sym-1821346"></a>

## testing::internal::MatcherBase::ExplainMatchResultTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 282 · function

```
void testing::internal::MatcherBase::ExplainMatchResultTo(const T & x,::std::ostream * os) const
```

AST · строки 282–285

```
283 Объявляет — StreamMatchResultListener listener(os);
284 Вызывает MatchAndExplain(x, &listener)
```

<a id="sym-1821347"></a>

## testing::internal::MatcherBase::GetDescriber

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 290 · function

```
const MatcherDescriberInterface * testing::internal::MatcherBase::GetDescriber() const
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–292

```
291 Возвращает impl_.get()
```

<a id="sym-1821348"></a>

## testing::internal::MatcherBase::MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 295 · function

```
testing::internal::MatcherBase::MatcherBase()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1821349"></a>

## testing::internal::MatcherBase::MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 298 · function

```
testing::internal::MatcherBase::MatcherBase(const MatcherInterface<const T &> * impl)
```

AST · строки 298–298

```
298 Инициализирует — : impl_(impl)
298 Пустое тело функции.
```

<a id="sym-1821350"></a>

## testing::internal::MatcherBase::MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 301 · function

```
testing::internal::MatcherBase::MatcherBase(const MatcherInterface<U> * impl,typename std::enable_if<!std::is_same<U,const U &>::value>::type * =nullptr)
```

AST · строки 301–305

```
305 Инициализирует — : impl_(new internal::MatcherInterfaceAdapter<U>(impl))
305 Пустое тело функции.
```

<a id="sym-1821351"></a>

## testing::internal::MatcherBase::MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 307 · prototype

```
testing::internal::MatcherBase::MatcherBase(const MatcherBase &)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1821352"></a>

## testing::internal::MatcherBase::operator =

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 308 · prototype

```
MatcherBase & testing::internal::MatcherBase::operator =(const MatcherBase &)
```

Явное объявление · строки 308–308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1821353"></a>

## testing::internal::MatcherBase::MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 309 · prototype

```
testing::internal::MatcherBase::MatcherBase(MatcherBase &&)
```

Явное объявление · строки 309–309

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1821354"></a>

## testing::internal::MatcherBase::operator =

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 310 · prototype

```
MatcherBase & testing::internal::MatcherBase::operator =(MatcherBase &&)
```

Явное объявление · строки 310–310

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1821355"></a>

## testing::internal::MatcherBase::~MatcherBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 312 · function

```
testing::internal::MatcherBase::~MatcherBase()
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1821356"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 330 · function

```
testing::Matcher::Matcher()
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1821357"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 333 · function

```
testing::Matcher::Matcher(const MatcherInterface<const T &> * impl)
```

AST · строки 333–334

```
334 Инициализирует — : internal::MatcherBase<T>(impl)
334 Пустое тело функции.
```

<a id="sym-1821358"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 337 · function

```
testing::Matcher::Matcher(const MatcherInterface<U> * impl,typename std::enable_if<!std::is_same<U,const U &>::value>::type * =nullptr)
```

AST · строки 337–341

```
341 Инициализирует — : internal::MatcherBase<T>(impl)
341 Пустое тело функции.
```

<a id="sym-1821359"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 345 · prototype

```
testing::Matcher::Matcher(T value)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821428)

Комментарий исходника

```
Implicit constructor here allows people to write
EXPECT_CALL(foo, Bar(5)) instead of EXPECT_CALL(foo, Bar(Eq(5))) sometimes
```

<a id="sym-1821360"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 355 · function

```
testing::Matcher::Matcher()
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-1821361"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 357 · function

```
testing::Matcher::Matcher(const MatcherInterface<const std::string &> * impl)
```

AST · строки 357–358

```
358 Инициализирует — : internal::MatcherBase<const std::string&>(impl)
358 Пустое тело функции.
```

<a id="sym-1821362"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 362 · prototype

```
testing::Matcher::Matcher(const std::string & s)
```

Комментарий исходника

```
Allows the user to write str instead of Eq(str) sometimes, where
str is a std::string object.
```

<a id="sym-1821363"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 365 · prototype

```
testing::Matcher::Matcher(const char * s)
```

Комментарий исходника

```
Allows the user to write "foo" instead of Eq("foo") sometimes.
```

<a id="sym-1821364"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 372 · function

```
testing::Matcher::Matcher()
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-1821365"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 374 · function

```
testing::Matcher::Matcher(const MatcherInterface<const std::string &> * impl)
```

AST · строки 374–375

```
375 Инициализирует — : internal::MatcherBase<std::string>(impl)
375 Пустое тело функции.
```

<a id="sym-1821366"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 376 · function

```
testing::Matcher::Matcher(const MatcherInterface<std::string> * impl)
```

AST · строки 376–377

```
377 Инициализирует — : internal::MatcherBase<std::string>(impl)
377 Пустое тело функции.
```

<a id="sym-1821367"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 381 · prototype

```
testing::Matcher::Matcher(const std::string & s)
```

Комментарий исходника

```
Allows the user to write str instead of Eq(str) sometimes, where
str is a string object.
```

<a id="sym-1821368"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 384 · prototype

```
testing::Matcher::Matcher(const char * s)
```

Комментарий исходника

```
Allows the user to write "foo" instead of Eq("foo") sometimes.
```

<a id="sym-1821369"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 395 · function

```
testing::Matcher::Matcher()
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1821370"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 397 · function

```
testing::Matcher::Matcher(const MatcherInterface<const absl::string_view &> * impl)
```

AST · строки 397–398

```
398 Инициализирует — : internal::MatcherBase<const absl::string_view&>(impl)
398 Пустое тело функции.
```

<a id="sym-1821371"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 402 · prototype

```
testing::Matcher::Matcher(const std::string & s)
```

Комментарий исходника

```
Allows the user to write str instead of Eq(str) sometimes, where
str is a std::string object.
```

<a id="sym-1821372"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 405 · prototype

```
testing::Matcher::Matcher(const char * s)
```

Комментарий исходника

```
Allows the user to write "foo" instead of Eq("foo") sometimes.
```

<a id="sym-1821373"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 408 · prototype

```
testing::Matcher::Matcher(absl::string_view s)
```

Комментарий исходника

```
Allows the user to pass absl::string_views directly.
```

<a id="sym-1821374"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 415 · function

```
testing::Matcher::Matcher()
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1821375"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 417 · function

```
testing::Matcher::Matcher(const MatcherInterface<const absl::string_view &> * impl)
```

AST · строки 417–418

```
418 Инициализирует — : internal::MatcherBase<absl::string_view>(impl)
418 Пустое тело функции.
```

<a id="sym-1821376"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 419 · function

```
testing::Matcher::Matcher(const MatcherInterface<absl::string_view> * impl)
```

AST · строки 419–420

```
420 Инициализирует — : internal::MatcherBase<absl::string_view>(impl)
420 Пустое тело функции.
```

<a id="sym-1821377"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 424 · prototype

```
testing::Matcher::Matcher(const std::string & s)
```

Комментарий исходника

```
Allows the user to write str instead of Eq(str) sometimes, where
str is a std::string object.
```

<a id="sym-1821378"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 427 · prototype

```
testing::Matcher::Matcher(const char * s)
```

Комментарий исходника

```
Allows the user to write "foo" instead of Eq("foo") sometimes.
```

<a id="sym-1821379"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 430 · prototype

```
testing::Matcher::Matcher(absl::string_view s)
```

Комментарий исходника

```
Allows the user to pass absl::string_views directly.
```

<a id="sym-1821380"></a>

## testing::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 436 · function

```
std::ostream & testing::operator <<(std::ostream & os,const Matcher<T> & matcher)
```

Границы Ctags · строки 436–439

```
437 Вызывает matcher.DescribeTo(&os)
438 Возвращает os
```

<a id="sym-1821381"></a>

## testing::PolymorphicMatcher::PolymorphicMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 456 · function

```
testing::PolymorphicMatcher::PolymorphicMatcher(const Impl & an_impl)
```

AST · строки 456–456

```
456 Инициализирует — : impl_(an_impl)
456 Пустое тело функции.
```

<a id="sym-1821382"></a>

## testing::PolymorphicMatcher::mutable_impl

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 460 · function

```
Impl & testing::PolymorphicMatcher::mutable_impl()
```

Границы Ctags · строки 460–460

```
460 Возвращает impl_
```

<a id="sym-1821383"></a>

## testing::PolymorphicMatcher::impl

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 464 · function

```
const Impl & testing::PolymorphicMatcher::impl() const
```

Границы Ctags · строки 464–464

```
464 Возвращает impl_
```

<a id="sym-1821384"></a>

## testing::PolymorphicMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 467 · function

```
testing::PolymorphicMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 467–469

```
468 Возвращает Matcher<T>(new MonomorphicImpl<const T&>(impl_))
```

<a id="sym-1821385"></a>

## testing::PolymorphicMatcher::MonomorphicImpl::MonomorphicImpl

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 475 · function

```
testing::PolymorphicMatcher::MonomorphicImpl::MonomorphicImpl(const Impl & impl)
```

AST · строки 475–475

```
475 Инициализирует — : impl_(impl)
475 Пустое тело функции.
```

<a id="sym-1821386"></a>

## testing::PolymorphicMatcher::MonomorphicImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 477 · function

```
void testing::PolymorphicMatcher::MonomorphicImpl::DescribeTo(::std::ostream * os) const
```

Передаёт управление impl_.DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 477–477

```
477 Вызывает impl_.DescribeTo(os)
```

<a id="sym-1821387"></a>

## testing::PolymorphicMatcher::MonomorphicImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 479 · function

```
void testing::PolymorphicMatcher::MonomorphicImpl::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление impl_.DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 479–481

```
480 Вызывает impl_.DescribeNegationTo(os)
```

<a id="sym-1821388"></a>

## testing::PolymorphicMatcher::MonomorphicImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 483 · function

```
bool testing::PolymorphicMatcher::MonomorphicImpl::MatchAndExplain(T x,MatchResultListener * listener) const
```

Возвращает результат impl_.MatchAndExplain с аргументами x, listener. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–485

```
484 Возвращает impl_.MatchAndExplain(x, listener)
```

<a id="sym-1821389"></a>

## testing::MakeMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 501 · function

```
Matcher<T> testing::MakeMatcher(const MatcherInterface<T> * impl)
```

AST · строки 501–503

```
502 Возвращает Matcher<T>(impl)
```

<a id="sym-1821390"></a>

## testing::MakePolymorphicMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 513 · function

```
PolymorphicMatcher<Impl> testing::MakePolymorphicMatcher(const Impl & impl)
```

AST · строки 513–515

```
514 Возвращает PolymorphicMatcher<Impl>(impl)
```

<a id="sym-1821391"></a>

## testing::internal::ComparisonBase::ComparisonBase

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 531 · function

```
testing::internal::ComparisonBase::ComparisonBase(const Rhs & rhs)
```

AST · строки 531–531

```
531 Инициализирует — : rhs_(rhs)
531 Пустое тело функции.
```

<a id="sym-1821392"></a>

## testing::internal::ComparisonBase::operator Matcher<Lhs>

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 533 · function

```
testing::internal::ComparisonBase::operator Matcher<Lhs>() const
```

Границы Ctags · строки 533–535

```
534 Возвращает Matcher<Lhs>(new Impl<const Lhs&>(rhs_))
```

<a id="sym-1821393"></a>

## testing::internal::ComparisonBase::Unwrap

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 539 · function

```
const T & testing::internal::ComparisonBase::Unwrap(const T & v)
```

Границы Ctags · строки 539–539

```
539 Возвращает v
```

<a id="sym-1821394"></a>

## testing::internal::ComparisonBase::Unwrap

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 541 · function

```
const T & testing::internal::ComparisonBase::Unwrap(std::reference_wrapper<T> v)
```

Границы Ctags · строки 541–541

```
541 Возвращает v
```

<a id="sym-1821395"></a>

## testing::internal::ComparisonBase::Impl::Impl

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 546 · function

```
testing::internal::ComparisonBase::Impl::Impl(const Rhs & rhs)
```

AST · строки 546–546

```
546 Инициализирует — : rhs_(rhs)
546 Пустое тело функции.
```

<a id="sym-1821396"></a>

## testing::internal::ComparisonBase::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 547 · function

```
bool testing::internal::ComparisonBase::Impl::MatchAndExplain(Lhs lhs,MatchResultListener *) const
```

AST · строки 547–550

```
549 Возвращает Op()(lhs, Unwrap(rhs_))
```

<a id="sym-1821397"></a>

## testing::internal::ComparisonBase::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 551 · function

```
void testing::internal::ComparisonBase::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 551–554

```
552 Операция — *os << D::Desc() << " "
553 Вызывает UniversalPrint(Unwrap(rhs_), os)
```

<a id="sym-1821398"></a>

## testing::internal::ComparisonBase::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 555 · function

```
void testing::internal::ComparisonBase::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 555–558

```
556 Операция — *os << D::NegatedDesc() << " "
557 Вызывает UniversalPrint(Unwrap(rhs_), os)
```

<a id="sym-1821399"></a>

## testing::internal::EqMatcher::EqMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 569 · function

```
testing::internal::EqMatcher::EqMatcher(const Rhs & rhs)
```

AST · строки 569–570

```
570 Инициализирует — : ComparisonBase<EqMatcher<Rhs>, Rhs, AnyEq>(rhs)
570 Пустое тело функции.
```

<a id="sym-1821400"></a>

## testing::internal::EqMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 571 · function

```
const char * testing::internal::EqMatcher::Desc()
```

AST · строки 571–571

```
571 Возвращает "is equal to"
```

<a id="sym-1821401"></a>

## testing::internal::EqMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 572 · function

```
const char * testing::internal::EqMatcher::NegatedDesc()
```

AST · строки 572–572

```
572 Возвращает "isn't equal to"
```

<a id="sym-1821402"></a>

## testing::internal::NeMatcher::NeMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 577 · function

```
testing::internal::NeMatcher::NeMatcher(const Rhs & rhs)
```

AST · строки 577–578

```
578 Инициализирует — : ComparisonBase<NeMatcher<Rhs>, Rhs, AnyNe>(rhs)
578 Пустое тело функции.
```

<a id="sym-1821403"></a>

## testing::internal::NeMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 579 · function

```
const char * testing::internal::NeMatcher::Desc()
```

AST · строки 579–579

```
579 Возвращает "isn't equal to"
```

<a id="sym-1821404"></a>

## testing::internal::NeMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 580 · function

```
const char * testing::internal::NeMatcher::NegatedDesc()
```

AST · строки 580–580

```
580 Возвращает "is equal to"
```

<a id="sym-1821405"></a>

## testing::internal::LtMatcher::LtMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 585 · function

```
testing::internal::LtMatcher::LtMatcher(const Rhs & rhs)
```

AST · строки 585–586

```
586 Инициализирует — : ComparisonBase<LtMatcher<Rhs>, Rhs, AnyLt>(rhs)
586 Пустое тело функции.
```

<a id="sym-1821406"></a>

## testing::internal::LtMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 587 · function

```
const char * testing::internal::LtMatcher::Desc()
```

AST · строки 587–587

```
587 Возвращает "is <"
```

<a id="sym-1821407"></a>

## testing::internal::LtMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 588 · function

```
const char * testing::internal::LtMatcher::NegatedDesc()
```

AST · строки 588–588

```
588 Возвращает "isn't <"
```

<a id="sym-1821408"></a>

## testing::internal::GtMatcher::GtMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 593 · function

```
testing::internal::GtMatcher::GtMatcher(const Rhs & rhs)
```

AST · строки 593–594

```
594 Инициализирует — : ComparisonBase<GtMatcher<Rhs>, Rhs, AnyGt>(rhs)
594 Пустое тело функции.
```

<a id="sym-1821409"></a>

## testing::internal::GtMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 595 · function

```
const char * testing::internal::GtMatcher::Desc()
```

AST · строки 595–595

```
595 Возвращает "is >"
```

<a id="sym-1821410"></a>

## testing::internal::GtMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 596 · function

```
const char * testing::internal::GtMatcher::NegatedDesc()
```

AST · строки 596–596

```
596 Возвращает "isn't >"
```

<a id="sym-1821411"></a>

## testing::internal::LeMatcher::LeMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 601 · function

```
testing::internal::LeMatcher::LeMatcher(const Rhs & rhs)
```

AST · строки 601–602

```
602 Инициализирует — : ComparisonBase<LeMatcher<Rhs>, Rhs, AnyLe>(rhs)
602 Пустое тело функции.
```

<a id="sym-1821412"></a>

## testing::internal::LeMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 603 · function

```
const char * testing::internal::LeMatcher::Desc()
```

AST · строки 603–603

```
603 Возвращает "is <="
```

<a id="sym-1821413"></a>

## testing::internal::LeMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 604 · function

```
const char * testing::internal::LeMatcher::NegatedDesc()
```

AST · строки 604–604

```
604 Возвращает "isn't <="
```

<a id="sym-1821414"></a>

## testing::internal::GeMatcher::GeMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 609 · function

```
testing::internal::GeMatcher::GeMatcher(const Rhs & rhs)
```

AST · строки 609–610

```
610 Инициализирует — : ComparisonBase<GeMatcher<Rhs>, Rhs, AnyGe>(rhs)
610 Пустое тело функции.
```

<a id="sym-1821415"></a>

## testing::internal::GeMatcher::Desc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 611 · function

```
const char * testing::internal::GeMatcher::Desc()
```

AST · строки 611–611

```
611 Возвращает "is >="
```

<a id="sym-1821416"></a>

## testing::internal::GeMatcher::NegatedDesc

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 612 · function

```
const char * testing::internal::GeMatcher::NegatedDesc()
```

AST · строки 612–612

```
612 Возвращает "isn't >="
```

<a id="sym-1821417"></a>

## testing::internal::MatchesRegexMatcher::MatchesRegexMatcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 620 · function

```
testing::internal::MatchesRegexMatcher::MatchesRegexMatcher(const RE * regex,bool full_match)
```

AST · строки 620–621

```
621 Инициализирует — : regex_(regex), full_match_(full_match)
621 Пустое тело функции.
```

<a id="sym-1821418"></a>

## testing::internal::MatchesRegexMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 624 · function

```
bool testing::internal::MatchesRegexMatcher::MatchAndExplain(const absl::string_view & s,MatchResultListener * listener) const
```

AST · строки 624–627

```
626 Возвращает MatchAndExplain(std::string(s), listener)
```

<a id="sym-1821419"></a>

## testing::internal::MatchesRegexMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 636 · function

```
bool testing::internal::MatchesRegexMatcher::MatchAndExplain(CharType * s,MatchResultListener * listener) const
```

AST · строки 636–638

```
637 Возвращает s != nullptr && MatchAndExplain(std::string(s), listener)
```

<a id="sym-1821420"></a>

## testing::internal::MatchesRegexMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 645 · function

```
bool testing::internal::MatchesRegexMatcher::MatchAndExplain(const MatcheeStringType & s,MatchResultListener *) const
```

AST · строки 645–650

```
647 Объявляет — const std::string& s2(s);
648 Возвращает full_match_ ? RE::FullMatch(s2, *regex_) : RE::PartialMatch(s2, *regex_)
```

<a id="sym-1821421"></a>

## testing::internal::MatchesRegexMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 652 · function

```
void testing::internal::MatchesRegexMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 652–655

```
653 Операция — *os << (full_match_ ? "matches" : "contains") << " regular expression "
654 Вызывает UniversalPrinter<std::string>::Print(regex_->pattern(), os)
```

<a id="sym-1821422"></a>

## testing::internal::MatchesRegexMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 657 · function

```
void testing::internal::MatchesRegexMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 657–661

```
658 Операция — *os << "doesn't " << (full_match_ ? "match" : "contain") << " regular expression "
660 Вызывает UniversalPrinter<std::string>::Print(regex_->pattern(), os)
```

<a id="sym-1821423"></a>

## testing::MatchesRegex

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 671 · function

```
PolymorphicMatcher<internal::MatchesRegexMatcher> testing::MatchesRegex(const internal::RE * regex)
```

AST · строки 671–674

```
673 Возвращает MakePolymorphicMatcher(internal::MatchesRegexMatcher(regex, true))
```

<a id="sym-1821424"></a>

## testing::MatchesRegex

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 675 · function

```
PolymorphicMatcher<internal::MatchesRegexMatcher> testing::MatchesRegex(const std::string & regex)
```

AST · строки 675–678

```
677 Возвращает MatchesRegex(new internal::RE(regex))
```

<a id="sym-1821425"></a>

## testing::ContainsRegex

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 682 · function

```
PolymorphicMatcher<internal::MatchesRegexMatcher> testing::ContainsRegex(const internal::RE * regex)
```

AST · строки 682–685

```
684 Возвращает MakePolymorphicMatcher(internal::MatchesRegexMatcher(regex, false))
```

<a id="sym-1821426"></a>

## testing::ContainsRegex

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 686 · function

```
PolymorphicMatcher<internal::MatchesRegexMatcher> testing::ContainsRegex(const std::string & regex)
```

AST · строки 686–689

```
688 Возвращает ContainsRegex(new internal::RE(regex))
```

<a id="sym-1821427"></a>

## testing::Eq

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 695 · function

```
internal::EqMatcher<T> testing::Eq(T x)
```

AST · строки 695–695

```
695 Возвращает internal::EqMatcher<T>(x)
```

<a id="sym-1821428"></a>

## testing::Matcher::Matcher

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 700 · function

```
testing::Matcher::Matcher(T value)
```

AST · строки 700–700

```
700 Записывает в *this значение Eq(value)
```

<a id="sym-1821429"></a>

## testing::TypedEq

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 715 · function

```
Matcher<Lhs> testing::TypedEq(const Rhs & rhs)
```

Возвращает результат Eq с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–715

```
715 Возвращает Eq(rhs)
```

<a id="sym-1821430"></a>

## testing::Ge

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 719 · function

```
internal::GeMatcher<Rhs> testing::Ge(Rhs x)
```

AST · строки 719–721

```
720 Возвращает internal::GeMatcher<Rhs>(x)
```

<a id="sym-1821431"></a>

## testing::Gt

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 725 · function

```
internal::GtMatcher<Rhs> testing::Gt(Rhs x)
```

AST · строки 725–727

```
726 Возвращает internal::GtMatcher<Rhs>(x)
```

<a id="sym-1821432"></a>

## testing::Le

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 731 · function

```
internal::LeMatcher<Rhs> testing::Le(Rhs x)
```

AST · строки 731–733

```
732 Возвращает internal::LeMatcher<Rhs>(x)
```

<a id="sym-1821433"></a>

## testing::Lt

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 737 · function

```
internal::LtMatcher<Rhs> testing::Lt(Rhs x)
```

AST · строки 737–739

```
738 Возвращает internal::LtMatcher<Rhs>(x)
```

<a id="sym-1821434"></a>

## testing::Ne

Source/ThirdParty/GoogleTest/include/gtest/gtest-matchers.h, строка 743 · function

```
internal::NeMatcher<Rhs> testing::Ne(Rhs x)
```

AST · строки 743–745

```
744 Возвращает internal::NeMatcher<Rhs>(x)
```

<a id="sym-1821435"></a>

## operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 60 · prototype

```
GTEST_DISABLE_MSC_WARNINGS_PUSH_ (4251)void operator <<(const testing::internal::Secret &,int)
```

Комментарий исходника

```
Ensures that there is at least one operator<< in the global namespace.
See Message& operator<<(...) below for why.
```

<a id="sym-1821436"></a>

## testing::Message::Message

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 98 · prototype

```
testing::Message::Message()
```

Комментарий исходника

```
Constructs an empty Message.
```

<a id="sym-1821437"></a>

## testing::Message::Message

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 101 · function

```
testing::Message::Message(const Message & msg)
```

AST · строки 101–103

```
101 Инициализирует — : ss_(new ::std::stringstream)
102 Операция — *ss_ << msg.GetString()
```

<a id="sym-1821438"></a>

## testing::Message::Message

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 106 · function

```
testing::Message::Message(const char * str)
```

AST · строки 106–108

```
106 Инициализирует — : ss_(new ::std::stringstream)
107 Операция — *ss_ << str
```

<a id="sym-1821439"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 112 · function

```
Message & testing::Message::operator <<(const T & val)
```

Границы Ctags · строки 112–130

```
127 Объявляет — using ::operator <<;
128 Операция — *ss_ << val
129 Возвращает *this
```

<a id="sym-1821440"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 146 · function

```
Message & testing::Message::operator <<(T * const & pointer)
```

Границы Ctags · строки 146–153

```
147 Если (pointer == nullptr)
148   Операция — *ss_ << "(null)"
149 Иначе
150   Операция — *ss_ << pointer
152 Возвращает *this
```

<a id="sym-1821441"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 161 · function

```
Message & testing::Message::operator <<(BasicNarrowIoManip val)
```

Границы Ctags · строки 161–164

```
162 Операция — *ss_ << val
163 Возвращает *this
```

<a id="sym-1821442"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 167 · function

```
Message & testing::Message::operator <<(bool b)
```

Границы Ctags · строки 167–169

```
168 Возвращает *this << (b ? "true" : "false")
```

<a id="sym-1821443"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 173 · prototype

```
Message & testing::Message::operator <<(const wchar_t * wide_c_str)
```

Комментарий исходника

```
These two overloads allow streaming a wide C string to a Message
using the UTF-8 encoding.
```

<a id="sym-1821444"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 174 · prototype

```
Message & testing::Message::operator <<(wchar_t * wide_c_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821445"></a>

## testing::Message::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 179 · prototype

```
Message & testing::Message::operator <<(const::std::wstring & wstr)
```

Комментарий исходника

```
Converts the given wide string to a narrow string using the UTF-8
encoding, and streams the result to this Message object.
```

<a id="sym-1821446"></a>

## testing::Message::GetString

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 186 · prototype

```
std::string testing::Message::GetString() const
```

Комментарий исходника

```
Gets the text streamed to this object so far as an std::string.
Each '\0' character in the buffer is replaced with "\\0".

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821447"></a>

## testing::Message::operator =

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 194 · prototype

```
void testing::Message::operator =(const Message &)
```

Комментарий исходника

```
We declare (but don't implement) this to prevent the compiler
from implementing the assignment operator.
```

<a id="sym-1821448"></a>

## testing::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 198 · function

```
std::ostream & testing::operator <<(std::ostream & os,const Message & sb)
```

Границы Ctags · строки 198–200

```
199 Возвращает os << sb.GetString()
```

<a id="sym-1821449"></a>

## testing::internal::StreamableToString

Source/ThirdParty/GoogleTest/include/gtest/gtest-message.h, строка 209 · function

```
std::string testing::internal::StreamableToString(const T & streamable)
```

AST · строки 209–211

```
210 Возвращает (Message() << streamable).GetString()
```

<a id="sym-1821450"></a>

## testing::Range

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 229 · function

```
internal::ParamGenerator<T> testing::Range(T start,T end,IncrementT step)
```

AST · строки 229–232

```
230 Возвращает internal::ParamGenerator<T>( new internal::RangeGenerator<T, IncrementT>(start, end, step))
```

<a id="sym-1821451"></a>

## testing::Range

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 235 · function

```
internal::ParamGenerator<T> testing::Range(T start,T end)
```

Возвращает результат Range с аргументами start, end, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–237

```
236 Возвращает Range(start, end, 1)
```

<a id="sym-1821452"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 297 · function

```
internal::ParamGenerator<typename std::iterator_traits<ForwardIterator>::value_type> testing::ValuesIn(ForwardIterator begin,ForwardIterator end)
```

AST · строки 297–301

```
298 Операция — typedef typename std::iterator_traits<ForwardIterator>::value_type ParamType;
299 Возвращает internal::ParamGenerator<ParamType>( new internal::ValuesInIteratorRangeGenerator<ParamType>(begin, end))
```

<a id="sym-1821453"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 304 · function

```
internal::ParamGenerator<T> testing::ValuesIn(const T (& array)[N])
```

Возвращает результат ValuesIn с аргументами array, array + N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–306

```
305 Возвращает ValuesIn(array, array + N)
```

<a id="sym-1821454"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 309 · function

```
internal::ParamGenerator<typename Container::value_type> testing::ValuesIn(const Container & container)
```

AST · строки 309–312

```
311 Возвращает ValuesIn(container.begin(), container.end())
```

<a id="sym-1821455"></a>

## testing::Values

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 335 · function

```
internal::ValueArray<T...> testing::Values(T...v)
```

AST · строки 335–337

```
336 Возвращает internal::ValueArray<T...>(std::move(v)...)
```

<a id="sym-1821456"></a>

## testing::Bool

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 359 · function

```
internal::ParamGenerator<bool> testing::Bool()
```

Возвращает результат Values с аргументами false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–361

```
360 Возвращает Values(false, true)
```

<a id="sym-1821457"></a>

## testing::Combine

Source/ThirdParty/GoogleTest/include/gtest/gtest-param-test.h, строка 410 · function

```
internal::CartesianProductHolder<Generator...> testing::Combine(const Generator &...g)
```

AST · строки 410–412

```
411 Возвращает internal::CartesianProductHolder<Generator...>(g...)
```

<a id="sym-1821458"></a>

## testing::internal2::PrintBytesInObjectTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 128 · prototype

```
GTEST_API_ void testing::internal2::PrintBytesInObjectTo(const unsigned char * obj_bytes,size_t count,::std::ostream * os)
```

Комментарий исходника

```
Prints the given number of bytes in the given object to the given
ostream.
```

<a id="sym-1821459"></a>

## testing::internal2::TypeWithoutFormatter::PrintValue

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 153 · function

```
void testing::internal2::TypeWithoutFormatter::PrintValue(const T & value,::std::ostream * os)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_GTEST_PRINTERS_H_
```

AST · строки 153–158

```
154 Вызывает PrintBytesInObjectTo( static_cast<const unsigned char*>( reinterpret_cast<const void*>(std::addressof(value))), sizeof(value), os)
```

<a id="sym-1821460"></a>

## testing::internal2::TypeWithoutFormatter::PrintValue

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 169 · function

```
void testing::internal2::TypeWithoutFormatter::PrintValue(const T & value,::std::ostream * os)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_GTEST_PRINTERS_H_
```

AST · строки 169–175

```
170 Объявляет — std::string pretty_str = value.ShortDebugString();
171 Если (pretty_str.length() > kProtobufOneLinerMaxLength)
172   Записывает в pretty_str значение "\n" + value.DebugString()
174 Операция — *os << ("<" + pretty_str + ">")
```

<a id="sym-1821461"></a>

## testing::internal2::TypeWithoutFormatter::PrintValue

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 188 · function

```
void testing::internal2::TypeWithoutFormatter::PrintValue(const T & value,::std::ostream * os)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_GTEST_PRINTERS_H_
```

AST · строки 188–191

```
189 Объявляет — const internal::BiggestInt kBigInt = value;
190 Операция — *os << kBigInt
```

<a id="sym-1821462"></a>

## testing::internal2::TypeWithoutFormatter::PrintValue

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 203 · prototype

```
void testing::internal2::TypeWithoutFormatter::PrintValue(const T & value,::std::ostream * os)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1822.md#sym-1821459) · [вариант 2](symbols-1822.md#sym-1821460) · [вариант 3](symbols-1822.md#sym-1821461) · [вариант 4](symbols-1822.md#sym-1821528)

Комментарий исходника

```
Since T has neither operator<< nor PrintTo() but can be implicitly
converted to absl::string_view, we print it as a absl::string_view.

Note: the implementation is further below, as it depends on
internal::PrintTo symbol which is defined later in the file.
```

<a id="sym-1821463"></a>

## testing::internal2::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 232 · function

```
::std::basic_ostream<Char,CharTraits> & testing::internal2::operator <<(::std::basic_ostream<Char,CharTraits> & os,const T & x)
```

Границы Ctags с фрагментами · строки 232–248

```
234 Вызывает TypeWithoutFormatter<T, (internal::IsAProtocolMessage<T>::value ? kProtobuf : std::is_convertible< const T&, internal::BiggestInt>::value ? kConvertibleToInteger : #if GTEST_HAS_ABSL std::is_convertible< const T&, absl::string_view>::value ? kConvertibleToStringView : #endif kOtherType)>::PrintValue(x, &os)
247 Возвращает os
```

<a id="sym-1821464"></a>

## testing_internal::DefaultPrintNonContainerTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 260 · function

```
void testing_internal::DefaultPrintNonContainerTo(const T & value,::std::ostream * os)
```

AST · строки 260–288

```
272 Объявляет — using namespace ::testing::internal2;
287 Операция — *os << value
```

<a id="sym-1821465"></a>

## testing::internal::FormatForComparison::Format

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 313 · function

```
::std::string testing::internal::FormatForComparison::Format(const ToPrint & value)
```

AST · строки 313–315

```
314 Возвращает ::testing::PrintToString(value)
```

<a id="sym-1821466"></a>

## testing::internal::FormatForComparison::Format

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 322 · function

```
::std::string testing::internal::FormatForComparison::Format(const ToPrint * value)
```

AST · строки 322–324

```
323 Возвращает FormatForComparison<const ToPrint*, OtherOperand>::Format(value)
```

<a id="sym-1821467"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 339 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_(char)
```

[Одноимённые определения макроса](macros.md#macro-607)

<a id="sym-1821468"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 340 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_(const char)
```

[Одноимённые определения макроса](macros.md#macro-607)

<a id="sym-1821469"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 341 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_(wchar_t)
```

[Одноимённые определения макроса](macros.md#macro-607)

<a id="sym-1821470"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 342 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_POINTER_(const wchar_t)
```

[Одноимённые определения макроса](macros.md#macro-607)

<a id="sym-1821471"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 358 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_(char,::std::string)
```

[Одноимённые определения макроса](macros.md#macro-608)

<a id="sym-1821472"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 359 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_(const char,::std::string)
```

[Одноимённые определения макроса](macros.md#macro-608)

<a id="sym-1821473"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 362 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_(wchar_t,::std::wstring)
```

[Одноимённые определения макроса](macros.md#macro-608)

<a id="sym-1821474"></a>

## testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 363 · prototype

```
testing::internal::GTEST_IMPL_FORMAT_C_STRING_AS_STRING_(const wchar_t,::std::wstring)
```

[Одноимённые определения макроса](macros.md#macro-608)

<a id="sym-1821475"></a>

## testing::internal::FormatForComparisonFailureMessage

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 377 · function

```
std::string testing::internal::FormatForComparisonFailureMessage(const T1 & value,const T2 &)
```

AST · строки 377–380

```
379 Возвращает FormatForComparison<T1, T2>::Format(value)
```

<a id="sym-1821476"></a>

## testing::internal::UniversalPrint

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 393 · prototype

```
void testing::internal::UniversalPrint(const T & value,::std::ostream * os)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821524)

<a id="sym-1821477"></a>

## testing::internal::DefaultPrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 406 · function

```
void testing::internal::DefaultPrintTo(WrapPrinterType<kPrintContainer>,const C & container,::std::ostream * os)
```

AST · строки 406–430

```
408 Объявляет — const size_t kMaxCount = 32;
409 Операция — *os << '{'
410 Объявляет — size_t count = 0;
411 Цикл — for (typename C::const_iterator it = container.begin(); it != container.end(); ++it, ++count)
413   Если (count > 0)
414     Операция — *os << ','
415     Если (count == kMaxCount)
416       Операция — *os << " ..."
417       Выходит из ближайшего цикла или switch — break;
420   Операция — *os << ' '
423   Вызывает internal::UniversalPrint(*it, os)
426 Если (count > 0)
427   Операция — *os << ' '
429 Операция — *os << '}'
```

<a id="sym-1821478"></a>

## testing::internal::DefaultPrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 439 · function

```
void testing::internal::DefaultPrintTo(WrapPrinterType<kPrintPointer>,T * p,::std::ostream * os)
```

AST · строки 439–449

```
441 Если (p == nullptr)
442   Операция — *os << "NULL"
443 Иначе
447   Операция — *os << p
```

<a id="sym-1821479"></a>

## testing::internal::DefaultPrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 451 · function

```
void testing::internal::DefaultPrintTo(WrapPrinterType<kPrintFunctionPointer>,T * p,::std::ostream * os)
```

AST · строки 451–461

```
453 Если (p == nullptr)
454   Операция — *os << "NULL"
455 Иначе
459   Операция — *os << reinterpret_cast<const void*>(p)
```

<a id="sym-1821480"></a>

## testing::internal::DefaultPrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 466 · function

```
void testing::internal::DefaultPrintTo(WrapPrinterType<kPrintOther>,const T & value,::std::ostream * os)
```

AST · строки 466–469

```
468 Вызывает ::testing_internal::DefaultPrintNonContainerTo(value, os)
```

<a id="sym-1821481"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 483 · function

```
void testing::internal::PrintTo(const T & value,::std::ostream * os)
```

AST · строки 483–514

```
503 Вызывает DefaultPrintTo( WrapPrinterType < (sizeof(IsContainerTest<T>(0)) == sizeof(IsContainer)) && !IsRecursiveContainer<T>::value ? kPrintContainer : !std::is_pointer<T>::value ? kPrintOther : std::is_function<typename std::remove_pointer<T>::type>::value ? kPrintFunctionPointer : kPrintPointer > (), value, os)
```

<a id="sym-1821482"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 521 · prototype

```
GTEST_API_ void testing::internal::PrintTo(unsigned char c,::std::ostream * os)
```

Комментарий исходника

```
Overloads for various char types.
```

<a id="sym-1821483"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 522 · prototype

```
GTEST_API_ void testing::internal::PrintTo(signed char c,::std::ostream * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821484"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 523 · function

```
void testing::internal::PrintTo(char c,::std::ostream * os)
```

AST · строки 523–528

```
527 Вызывает PrintTo(static_cast<unsigned char>(c), os)
```

<a id="sym-1821485"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 531 · function

```
void testing::internal::PrintTo(bool x,::std::ostream * os)
```

AST · строки 531–533

```
532 Операция — *os << (x ? "true" : "false")
```

<a id="sym-1821486"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 542 · prototype

```
GTEST_API_ void testing::internal::PrintTo(wchar_t wc,::std::ostream * os)
```

Комментарий исходника

```
Overload for wchar_t type.
Prints a wchar_t as a symbol if it is printable or as its internal
code otherwise and also as its decimal code (except for L'\0').
The L'\0' char is printed as "L'\\0'". The decimal code is printed
as signed integer when wchar_t is implemented by the compiler
as a signed type and is printed as an unsigned integer when wchar_t
is implemented as an unsigned type.
```

<a id="sym-1821487"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 545 · prototype

```
GTEST_API_ void testing::internal::PrintTo(const char * s,::std::ostream * os)
```

Комментарий исходника

```
Overloads for C strings.
```

<a id="sym-1821488"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 546 · function

```
void testing::internal::PrintTo(char * s,::std::ostream * os)
```

AST · строки 546–548

```
547 Вызывает PrintTo(ImplicitCast_<const char*>(s), os)
```

<a id="sym-1821489"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 552 · function

```
void testing::internal::PrintTo(const signed char * s,::std::ostream * os)
```

AST · строки 552–554

```
553 Вызывает PrintTo(ImplicitCast_<const void*>(s), os)
```

<a id="sym-1821490"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 555 · function

```
void testing::internal::PrintTo(signed char * s,::std::ostream * os)
```

AST · строки 555–557

```
556 Вызывает PrintTo(ImplicitCast_<const void*>(s), os)
```

<a id="sym-1821491"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 558 · function

```
void testing::internal::PrintTo(const unsigned char * s,::std::ostream * os)
```

AST · строки 558–560

```
559 Вызывает PrintTo(ImplicitCast_<const void*>(s), os)
```

<a id="sym-1821492"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 561 · function

```
void testing::internal::PrintTo(unsigned char * s,::std::ostream * os)
```

AST · строки 561–563

```
562 Вызывает PrintTo(ImplicitCast_<const void*>(s), os)
```

<a id="sym-1821493"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 572 · prototype

```
GTEST_API_ void testing::internal::PrintTo(const wchar_t * s,::std::ostream * os)
```

Комментарий исходника

```
Overloads for wide C strings
```

<a id="sym-1821494"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 573 · function

```
void testing::internal::PrintTo(wchar_t * s,::std::ostream * os)
```

AST · строки 573–575

```
574 Вызывает PrintTo(ImplicitCast_<const wchar_t*>(s), os)
```

<a id="sym-1821495"></a>

## testing::internal::PrintRawArrayTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 584 · function

```
void testing::internal::PrintRawArrayTo(const T a[],size_t count,::std::ostream * os)
```

AST · строки 584–590

```
585 Вызывает UniversalPrint(a[0], os)
586 Цикл — for (size_t i = 1; i != count; i++)
587   Операция — *os << ", "
588   Вызывает UniversalPrint(a[i], os)
```

<a id="sym-1821496"></a>

## testing::internal::PrintStringTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 593 · prototype

```
GTEST_API_ void testing::internal::PrintStringTo(const::std::string & s,::std::ostream * os)
```

Комментарий исходника

```
Overloads for ::std::string.
```

<a id="sym-1821497"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 594 · function

```
void testing::internal::PrintTo(const::std::string & s,::std::ostream * os)
```

Передаёт управление PrintStringTo с аргументами s, os. Сам вызов записан как отдельная инструкция.

AST · строки 594–596

```
595 Вызывает PrintStringTo(s, os)
```

<a id="sym-1821498"></a>

## testing::internal::PrintWideStringTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 600 · prototype

```
GTEST_API_ void testing::internal::PrintWideStringTo(const::std::wstring & s,::std::ostream * os)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 602](symbols-1822.md#sym-1821499)

<a id="sym-1821499"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 601 · function

```
void testing::internal::PrintTo(const::std::wstring & s,::std::ostream * os)
```

Передаёт управление PrintWideStringTo с аргументами s, os. Сам вызов записан как отдельная инструкция.

AST · строки 601–603

```
602 Вызывает PrintWideStringTo(s, os)
```

<a id="sym-1821500"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 608 · function

```
void testing::internal::PrintTo(absl::string_view sp,::std::ostream * os)
```

AST · строки 608–610

```
609 Вызывает PrintTo(::std::string(sp), os)
```

<a id="sym-1821501"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 613 · function

```
void testing::internal::PrintTo(std::nullptr_t,::std::ostream * os)
```

AST · строки 613–613

```
613 Операция — *os << "(nullptr)"
```

<a id="sym-1821502"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 616 · function

```
void testing::internal::PrintTo(std::reference_wrapper<T> ref,::std::ostream * os)
```

AST · строки 616–618

```
617 Вызывает UniversalPrinter<T&>::Print(ref.get(), os)
```

<a id="sym-1821503"></a>

## testing::internal::PrintTupleTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 623 · function

```
void testing::internal::PrintTupleTo(const T &,std::integral_constant<size_t,0>,::std::ostream *)
```

AST · строки 623–624

```
624 Пустое тело функции.
```

<a id="sym-1821504"></a>

## testing::internal::PrintTupleTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 627 · function

```
void testing::internal::PrintTupleTo(const T & t,std::integral_constant<size_t,I>,::std::ostream * os)
```

AST с фрагментами · строки 627–637

```
629 Вызывает PrintTupleTo(t, std::integral_constant<size_t, I - 1>(), os)
630 Вызывает GTEST_INTENTIONAL_CONST_COND_PUSH_()
631 Если (I > 1)
632   Операция — GTEST_INTENTIONAL_CONST_COND_POP_() *os << ", "
635 Вызывает UniversalPrinter<typename std::tuple_element<I - 1, T>::type>::Print( std::get<I - 1>(t), os)
```

<a id="sym-1821505"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 640 · function

```
void testing::internal::PrintTo(const::std::tuple<Types...> & t,::std::ostream * os)
```

AST · строки 640–644

```
641 Операция — *os << "("
642 Вызывает PrintTupleTo(t, std::integral_constant<size_t, sizeof...(Types)>(), os)
643 Операция — *os << ")"
```

<a id="sym-1821506"></a>

## testing::internal::PrintTo

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 648 · function

```
void testing::internal::PrintTo(const::std::pair<T1,T2> & value,::std::ostream * os)
```

AST · строки 648–656

```
649 Операция — *os << '('
652 Вызывает UniversalPrinter<T1>::Print(value.first, os)
653 Операция — *os << ", "
654 Вызывает UniversalPrinter<T2>::Print(value.second, os)
655 Операция — *os << ')'
```

<a id="sym-1821507"></a>

## testing::internal::UniversalPrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 670 · function

```
GTEST_DISABLE_MSC_WARNINGS_PUSH_ (4180)void testing::internal::UniversalPrinter::Print(const T & value,::std::ostream * os)
```

Передаёт управление PrintTo с аргументами value, os. Сам вызов записан как отдельная инструкция.

AST · строки 670–680

```
679 Вызывает PrintTo(value, os)
```

<a id="sym-1821508"></a>

## testing::internal::UniversalPrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 692 · function

```
void testing::internal::UniversalPrinter::Print(const::absl::optional<T> & value,::std::ostream * os)
```

AST · строки 692–700

```
693 Операция — *os << '('
694 Если (!value)
695   Операция — *os << "nullopt"
696 Иначе
697   Вызывает UniversalPrint(*value, os)
699 Операция — *os << ')'
```

<a id="sym-1821509"></a>

## testing::internal::UniversalPrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 708 · function

```
void testing::internal::UniversalPrinter::Print(const::absl::variant<T...> & value,::std::ostream * os)
```

AST · строки 708–712

```
709 Операция — *os << '('
710 Вызывает absl::visit(Visitor{os}, value)
711 Операция — *os << ')'
```

<a id="sym-1821510"></a>

## testing::internal::UniversalPrinter::Visitor::operator ()

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 717 · function

```
void testing::internal::UniversalPrinter::Visitor::operator ()(const U & u) const
```

AST · строки 717–720

```
718 Операция — *os << "'" << GetTypeName<U>() << "' with value "
719 Вызывает UniversalPrint(u, os)
```

<a id="sym-1821511"></a>

## testing::internal::UniversalPrintArray

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 730 · function

```
void testing::internal::UniversalPrintArray(const T * begin,size_t len,::std::ostream * os)
```

AST · строки 730–749

```
731 Если (len == 0)
732   Операция — *os << "{}"
733 Иначе
734   Операция — *os << "{ "
735   Объявляет — const size_t kThreshold = 18;
736   Объявляет — const size_t kChunkSize = 8;
740   Если (len <= kThreshold)
741     Вызывает PrintRawArrayTo(begin, len, os)
742   Иначе
743     Вызывает PrintRawArrayTo(begin, kChunkSize, os)
744     Операция — *os << ", ..., "
745     Вызывает PrintRawArrayTo(begin + len - kChunkSize, kChunkSize, os)
747   Операция — *os << " }"
```

<a id="sym-1821512"></a>

## testing::internal::UniversalPrintArray

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 751 · prototype

```
GTEST_API_ void testing::internal::UniversalPrintArray(const char * begin,size_t len,::std::ostream * os)
```

Комментарий исходника

```
This overload prints a (const) char array compactly.
```

<a id="sym-1821513"></a>

## testing::internal::UniversalPrintArray

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 755 · prototype

```
GTEST_API_ void testing::internal::UniversalPrintArray(const wchar_t * begin,size_t len,::std::ostream * os)
```

Комментарий исходника

```
This overload prints a (const) wchar_t array compactly.
```

<a id="sym-1821514"></a>

## testing::internal::UniversalPrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 764 · function

```
void testing::internal::UniversalPrinter::Print(const T (& a)[N],::std::ostream * os)
```

Передаёт управление UniversalPrintArray с аргументами a, N, os. Сам вызов записан как отдельная инструкция.

AST · строки 764–766

```
765 Вызывает UniversalPrintArray(a, N, os)
```

<a id="sym-1821515"></a>

## testing::internal::UniversalPrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 777 · function

```
GTEST_DISABLE_MSC_WARNINGS_PUSH_ (4180)void testing::internal::UniversalPrinter::Print(const T & value,::std::ostream * os)
```

AST · строки 777–784

```
780 Операция — *os << "@" << reinterpret_cast<const void*>(&value) << " "
783 Вызывает UniversalPrint(value, os)
```

<a id="sym-1821516"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 796 · function

```
void testing::internal::UniversalTersePrinter::Print(const T & value,::std::ostream * os)
```

Передаёт управление UniversalPrint с аргументами value, os. Сам вызов записан как отдельная инструкция.

AST · строки 796–798

```
797 Вызывает UniversalPrint(value, os)
```

<a id="sym-1821517"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 803 · function

```
void testing::internal::UniversalTersePrinter::Print(const T & value,::std::ostream * os)
```

Передаёт управление UniversalPrint с аргументами value, os. Сам вызов записан как отдельная инструкция.

AST · строки 803–805

```
804 Вызывает UniversalPrint(value, os)
```

<a id="sym-1821518"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 810 · function

```
void testing::internal::UniversalTersePrinter::Print(const T (& value)[N],::std::ostream * os)
```

AST · строки 810–812

```
811 Вызывает UniversalPrinter<T[N]>::Print(value, os)
```

<a id="sym-1821519"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 817 · function

```
void testing::internal::UniversalTersePrinter::Print(const char * str,::std::ostream * os)
```

AST · строки 817–823

```
818 Если (str == nullptr)
819   Операция — *os << "NULL"
820 Иначе
821   Вызывает UniversalPrint(std::string(str), os)
```

<a id="sym-1821520"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 828 · function

```
void testing::internal::UniversalTersePrinter::Print(char * str,::std::ostream * os)
```

AST · строки 828–830

```
829 Вызывает UniversalTersePrinter<const char*>::Print(str, os)
```

<a id="sym-1821521"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 837 · function

```
void testing::internal::UniversalTersePrinter::Print(const wchar_t * str,::std::ostream * os)
```

AST · строки 837–843

```
838 Если (str == nullptr)
839   Операция — *os << "NULL"
840 Иначе
841   Вызывает UniversalPrint(::std::wstring(str), os)
```

<a id="sym-1821522"></a>

## testing::internal::UniversalTersePrinter::Print

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 850 · function

```
void testing::internal::UniversalTersePrinter::Print(wchar_t * str,::std::ostream * os)
```

AST · строки 850–852

```
851 Вызывает UniversalTersePrinter<const wchar_t*>::Print(str, os)
```

<a id="sym-1821523"></a>

## testing::internal::UniversalTersePrint

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 856 · function

```
void testing::internal::UniversalTersePrint(const T & value,::std::ostream * os)
```

AST · строки 856–858

```
857 Вызывает UniversalTersePrinter<T>::Print(value, os)
```

<a id="sym-1821524"></a>

## testing::internal::UniversalPrint

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 865 · function

```
void testing::internal::UniversalPrint(const T & value,::std::ostream * os)
```

AST · строки 865–870

```
868 Операция — typedef T T1;
869 Вызывает UniversalPrinter<T1>::Print(value, os)
```

<a id="sym-1821525"></a>

## testing::internal::TersePrintPrefixToStrings

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 877 · function

```
void testing::internal::TersePrintPrefixToStrings(const Tuple &,std::integral_constant<size_t,0>,Strings *)
```

AST · строки 877–878

```
878 Пустое тело функции.
```

<a id="sym-1821526"></a>

## testing::internal::TersePrintPrefixToStrings

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 880 · function

```
void testing::internal::TersePrintPrefixToStrings(const Tuple & t,std::integral_constant<size_t,I>,Strings * strings)
```

AST · строки 880–888

```
883 Вызывает TersePrintPrefixToStrings(t, std::integral_constant<size_t, I - 1>(), strings)
885 Объявляет — ::std::stringstream ss;
886 Вызывает UniversalTersePrint(std::get<I - 1>(t), &ss)
887 Вызывает strings->push_back(ss.str())
```

<a id="sym-1821527"></a>

## testing::internal::UniversalTersePrintTupleFieldsToStrings

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 894 · function

```
Strings testing::internal::UniversalTersePrintTupleFieldsToStrings(const Tuple & value)
```

AST · строки 894–900

```
895 Объявляет — Strings result;
896 Вызывает TersePrintPrefixToStrings( value, std::integral_constant<size_t, std::tuple_size<Tuple>::value>(), &result)
899 Возвращает result
```

<a id="sym-1821528"></a>

## testing::internal2::TypeWithoutFormatter::PrintValue

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 907 · function

```
void testing::internal2::TypeWithoutFormatter::PrintValue(const T & value,::std::ostream * os)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_GTEST_PRINTERS_H_
#if GTEST_HAS_ABSL
```

AST · строки 907–910

```
909 Вызывает internal::PrintTo(absl::string_view(value), os)
```

<a id="sym-1821529"></a>

## testing::PrintToString

Source/ThirdParty/GoogleTest/include/gtest/gtest-printers.h, строка 915 · function

```
::std::string testing::PrintToString(const T & value)
```

AST · строки 915–919

```
916 Объявляет — ::std::stringstream ss;
917 Вызывает internal::UniversalTersePrinter<T>::Print(value, &ss)
918 Возвращает ss.str()
```

<a id="sym-1821530"></a>

## testing::ScopedFakeTestPartResultReporter::ScopedFakeTestPartResultReporter

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 68 · prototype

```
testing::ScopedFakeTestPartResultReporter::ScopedFakeTestPartResultReporter(TestPartResultArray * result)
```

Комментарий исходника

```
The c'tor sets this object as the test part result reporter used
by Google Test.  The 'result' parameter specifies where to report the
results. This reporter will only catch failures generated in the current
thread. DEPRECATED
```

<a id="sym-1821531"></a>

## testing::ScopedFakeTestPartResultReporter::ScopedFakeTestPartResultReporter

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 71 · prototype

```
testing::ScopedFakeTestPartResultReporter::ScopedFakeTestPartResultReporter(InterceptMode intercept_mode,TestPartResultArray * result)
```

Комментарий исходника

```
Same as above, but you can choose the interception scope of this object.
```

<a id="sym-1821532"></a>

## testing::ScopedFakeTestPartResultReporter::ReportTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 82 · prototype

```
void testing::ScopedFakeTestPartResultReporter::ReportTestPartResult(const TestPartResult & result)
```

Комментарий исходника

```
Appends the TestPartResult object to the TestPartResultArray
received in the constructor.

This method is from the TestPartResultReporterInterface
interface.
```

<a id="sym-1821533"></a>

## testing::ScopedFakeTestPartResultReporter::Init

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 85 · prototype

```
void testing::ScopedFakeTestPartResultReporter::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821534"></a>

## testing::ScopedFakeTestPartResultReporter::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 91 · prototype

```
testing::ScopedFakeTestPartResultReporter::GTEST_DISALLOW_COPY_AND_ASSIGN_(ScopedFakeTestPartResultReporter)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821535"></a>

## testing::internal::SingleFailureChecker::SingleFailureChecker

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 104 · prototype

```
testing::internal::SingleFailureChecker::SingleFailureChecker(const TestPartResultArray * results,TestPartResult::Type type,const std::string & substr)
```

Комментарий исходника

```
The constructor remembers the arguments.
```

<a id="sym-1821536"></a>

## testing::internal::SingleFailureChecker::~SingleFailureChecker

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 106 · prototype

```
testing::internal::SingleFailureChecker::~SingleFailureChecker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821537"></a>

## testing::internal::SingleFailureChecker::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-spi.h, строка 112 · prototype

```
testing::internal::SingleFailureChecker::GTEST_DISALLOW_COPY_AND_ASSIGN_(SingleFailureChecker)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821538"></a>

## testing::TestPartResult::TestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 63 · function

```
testing::TestPartResult::TestPartResult(Type a_type,const char * a_file_name,int a_line_number,const char * a_message)
```

AST · строки 63–69

```
65 Инициализирует — : type_(a_type), file_name_(a_file_name == nullptr ? "" : a_file_name), line_number_(a_line_number), summary_(ExtractSummary(a_message)), message_(a_message)
69 Пустое тело функции.
```

<a id="sym-1821539"></a>

## testing::TestPartResult::type

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 72 · function

```
Type testing::TestPartResult::type() const
```

AST · строки 72–72

```
72 Возвращает type_
```

<a id="sym-1821540"></a>

## testing::TestPartResult::file_name

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 76 · function

```
const char * testing::TestPartResult::file_name() const
```

AST · строки 76–78

```
77 Возвращает file_name_.empty() ? nullptr : file_name_.c_str()
```

<a id="sym-1821541"></a>

## testing::TestPartResult::line_number

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 82 · function

```
int testing::TestPartResult::line_number() const
```

AST · строки 82–82

```
82 Возвращает line_number_
```

<a id="sym-1821542"></a>

## testing::TestPartResult::summary

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 85 · function

```
const char * testing::TestPartResult::summary() const
```

Возвращает результат summary_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает summary_.c_str()
```

<a id="sym-1821543"></a>

## testing::TestPartResult::message

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 88 · function

```
const char * testing::TestPartResult::message() const
```

Возвращает результат message_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает message_.c_str()
```

<a id="sym-1821544"></a>

## testing::TestPartResult::skipped

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 91 · function

```
bool testing::TestPartResult::skipped() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда kSkip.

AST · строки 91–91

```
91 Возвращает type_ == kSkip
```

<a id="sym-1821545"></a>

## testing::TestPartResult::passed

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 94 · function

```
bool testing::TestPartResult::passed() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда kSuccess.

AST · строки 94–94

```
94 Возвращает type_ == kSuccess
```

<a id="sym-1821546"></a>

## testing::TestPartResult::nonfatally_failed

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 97 · function

```
bool testing::TestPartResult::nonfatally_failed() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда kNonFatalFailure.

AST · строки 97–97

```
97 Возвращает type_ == kNonFatalFailure
```

<a id="sym-1821547"></a>

## testing::TestPartResult::fatally_failed

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 100 · function

```
bool testing::TestPartResult::fatally_failed() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда kFatalFailure.

AST · строки 100–100

```
100 Возвращает type_ == kFatalFailure
```

<a id="sym-1821548"></a>

## testing::TestPartResult::failed

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 103 · function

```
bool testing::TestPartResult::failed() const
```

AST · строки 103–103

```
103 Возвращает fatally_failed() || nonfatally_failed()
```

<a id="sym-1821549"></a>

## testing::TestPartResult::ExtractSummary

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 110 · prototype

```
std::string testing::TestPartResult::ExtractSummary(const char * message)
```

Комментарий исходника

```
Gets the summary of the failure message by omitting the stack
trace in it.
```

<a id="sym-1821550"></a>

## testing::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 123 · prototype

```
std::ostream & testing::operator <<(std::ostream & os,const TestPartResult & result)
```

Комментарий исходника

```
Prints a TestPartResult object.
```

<a id="sym-1821551"></a>

## testing::TestPartResultArray::TestPartResultArray

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 131 · function

```
testing::TestPartResultArray::TestPartResultArray()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1821552"></a>

## testing::TestPartResultArray::Append

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 134 · prototype

```
void testing::TestPartResultArray::Append(const TestPartResult & result)
```

Комментарий исходника

```
Appends the given TestPartResult to the array.
```

<a id="sym-1821553"></a>

## testing::TestPartResultArray::GetTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 137 · prototype

```
const TestPartResult & testing::TestPartResultArray::GetTestPartResult(int index) const
```

Комментарий исходника

```
Returns the TestPartResult at the given index (0-based).
```

<a id="sym-1821554"></a>

## testing::TestPartResultArray::size

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 140 · prototype

```
int testing::TestPartResultArray::size() const
```

Комментарий исходника

```
Returns the number of TestPartResult objects in the array.
```

<a id="sym-1821555"></a>

## testing::TestPartResultArray::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 145 · prototype

```
testing::TestPartResultArray::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestPartResultArray)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821556"></a>

## testing::TestPartResultReporterInterface::~TestPartResultReporterInterface

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 151 · function

```
testing::TestPartResultReporterInterface::~TestPartResultReporterInterface()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1821557"></a>

## testing::TestPartResultReporterInterface::ReportTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 153 · prototype

```
void testing::TestPartResultReporterInterface::ReportTestPartResult(const TestPartResult & result)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821558"></a>

## testing::internal::HasNewFatalFailureHelper::HasNewFatalFailureHelper

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 167 · prototype

```
testing::internal::HasNewFatalFailureHelper::HasNewFatalFailureHelper()
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается HasNewFatalFailureHelper(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821559"></a>

## testing::internal::HasNewFatalFailureHelper::ReportTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 169 · prototype

```
void testing::internal::HasNewFatalFailureHelper::ReportTestPartResult(const TestPartResult & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821560"></a>

## testing::internal::HasNewFatalFailureHelper::has_new_fatal_failure

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 170 · function

```
bool testing::internal::HasNewFatalFailureHelper::has_new_fatal_failure() const
```

AST · строки 170–170

```
170 Возвращает has_new_fatal_failure_
```

<a id="sym-1821561"></a>

## testing::internal::HasNewFatalFailureHelper::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest-test-part.h, строка 175 · prototype

```
testing::internal::HasNewFatalFailureHelper::GTEST_DISALLOW_COPY_AND_ASSIGN_(HasNewFatalFailureHelper)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821562"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 90 · prototype

```
testing::GTEST_DECLARE_bool_(also_run_disabled_tests)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag temporary enables the disabled tests.
```

<a id="sym-1821563"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 93 · prototype

```
testing::GTEST_DECLARE_bool_(break_on_failure)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag brings the debugger on an assertion failure.
```

<a id="sym-1821564"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 97 · prototype

```
testing::GTEST_DECLARE_bool_(catch_exceptions)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag controls whether Google Test catches all test-thrown exceptions
and logs them as failures.
```

<a id="sym-1821565"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 102 · prototype

```
testing::GTEST_DECLARE_string_(color)
```

[Одноимённые определения макроса](macros.md#macro-602)

Комментарий исходника

```
This flag enables using colors in terminal output. Available values are
"yes" to enable colors, "no" (disable colors), or "auto" (the default)
to let Google Test decide.
```

<a id="sym-1821566"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 106 · prototype

```
testing::GTEST_DECLARE_string_(filter)
```

[Одноимённые определения макроса](macros.md#macro-602)

Комментарий исходника

```
This flag sets up the filter to select by name using a glob pattern
the tests to run. If the filter is not given all tests are executed.
```

<a id="sym-1821567"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 110 · prototype

```
testing::GTEST_DECLARE_bool_(install_failure_signal_handler)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag controls whether Google Test installs a signal handler that dumps
debugging information when fatal signals are raised.
```

<a id="sym-1821568"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 114 · prototype

```
testing::GTEST_DECLARE_bool_(list_tests)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag causes the Google Test to list tests. None of the tests listed
are actually run if the flag is provided.
```

<a id="sym-1821569"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 118 · prototype

```
testing::GTEST_DECLARE_string_(output)
```

[Одноимённые определения макроса](macros.md#macro-602)

Комментарий исходника

```
This flag controls whether Google Test emits a detailed XML report to a file
in addition to its normal textual output.
```

<a id="sym-1821570"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 122 · prototype

```
testing::GTEST_DECLARE_bool_(print_time)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flags control whether Google Test prints the elapsed time for each
test.
```

<a id="sym-1821571"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 125 · prototype

```
testing::GTEST_DECLARE_bool_(print_utf8)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flags control whether Google Test prints UTF8 characters as text.
```

<a id="sym-1821572"></a>

## testing::GTEST_DECLARE_int32_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 128 · prototype

```
testing::GTEST_DECLARE_int32_(random_seed)
```

[Одноимённые определения макроса](macros.md#macro-601)

Комментарий исходника

```
This flag specifies the random number seed.
```

<a id="sym-1821573"></a>

## testing::GTEST_DECLARE_int32_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 132 · prototype

```
testing::GTEST_DECLARE_int32_(repeat)
```

[Одноимённые определения макроса](macros.md#macro-601)

Комментарий исходника

```
This flag sets how many times the tests are repeated. The default value
is 1. If the value is -1 the tests are repeating forever.
```

<a id="sym-1821574"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 136 · prototype

```
testing::GTEST_DECLARE_bool_(show_internal_stack_frames)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
This flag controls whether Google Test includes Google Test internal
stack frames in failure stack traces.
```

<a id="sym-1821575"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 139 · prototype

```
testing::GTEST_DECLARE_bool_(shuffle)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
When this flag is specified, tests' order is randomized on every iteration.
```

<a id="sym-1821576"></a>

## testing::GTEST_DECLARE_int32_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 143 · prototype

```
testing::GTEST_DECLARE_int32_(stack_trace_depth)
```

[Одноимённые определения макроса](macros.md#macro-601)

Комментарий исходника

```
This flag specifies the maximum number of stack frames to be
printed in a failure message.
```

<a id="sym-1821577"></a>

## testing::GTEST_DECLARE_bool_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 148 · prototype

```
testing::GTEST_DECLARE_bool_(throw_on_failure)
```

[Одноимённые определения макроса](macros.md#macro-600)

Комментарий исходника

```
When this flag is specified, a failed assertion will throw an
exception if exceptions are enabled, or exit the program with a
non-zero code otherwise. For use with an external test framework.
```

<a id="sym-1821578"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 153 · prototype

```
testing::GTEST_DECLARE_string_(stream_result_to)
```

[Одноимённые определения макроса](macros.md#macro-602)

Комментарий исходника

```
When this flag is set with a "host:port" string, on supported
platforms test results are streamed to the specified port on
the specified host machine.
```

<a id="sym-1821579"></a>

## testing::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 156 · prototype

```
testing::GTEST_DECLARE_string_(flagfile)
```

[Одноимённые определения макроса](macros.md#macro-602)

<a id="sym-1821580"></a>

## testing::internal::GetUnitTestImpl

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 177 · prototype

```
class:UnitTestImpl * testing::internal::GetUnitTestImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821581"></a>

## testing::internal::ReportFailureInUnknownLocation

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 178 · prototype

```
void testing::internal::ReportFailureInUnknownLocation(TestPartResult::Type result_type,const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821582"></a>

## testing::AssertionResult::AssertionResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 279 · prototype

```
testing::AssertionResult::AssertionResult(const AssertionResult & other)
```

Комментарий исходника

```
Copy constructor.
Used in EXPECT_TRUE/FALSE(assertion_result).
```

<a id="sym-1821583"></a>

## testing::AssertionResult::AssertionResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 293 · function

```
testing::AssertionResult::AssertionResult(const T & success,typename std::enable_if<!std::is_convertible<T,AssertionResult>::value>::type * =nullptr)
```

AST · строки 293–299

```
299 Инициализирует — : success_(success)
299 Пустое тело функции.
```

<a id="sym-1821584"></a>

## testing::AssertionResult::GTEST_DISABLE_MSC_WARNINGS_POP_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 302 · function

```
testing::AssertionResult::GTEST_DISABLE_MSC_WARNINGS_POP_()
```

Границы Ctags · строки 302–309

```
307 Вызывает swap(other)
308 Возвращает *this
```

<a id="sym-1821585"></a>

## testing::AssertionResult::operator bool

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 312 · function

```
testing::AssertionResult::operator bool() const
```

Границы Ctags · строки 312–312

```
312 Возвращает success_
```

<a id="sym-1821586"></a>

## testing::AssertionResult::operator !

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 315 · prototype

```
AssertionResult testing::AssertionResult::operator !() const
```

Комментарий исходника

```
Returns the assertion's negation. Used with EXPECT/ASSERT_FALSE.
```

<a id="sym-1821587"></a>

## testing::AssertionResult::message

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 321 · function

```
const char * testing::AssertionResult::message() const
```

AST · строки 321–323

```
322 Возвращает message_.get() != nullptr ? message_->c_str() : ""
```

<a id="sym-1821588"></a>

## testing::AssertionResult::failure_message

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 325 · function

```
const char * testing::AssertionResult::failure_message() const
```

Возвращает результат message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает message()
```

<a id="sym-1821589"></a>

## testing::AssertionResult::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 328 · function

```
AssertionResult & testing::AssertionResult::operator <<(const T & value)
```

Границы Ctags · строки 328–331

```
329 Вызывает AppendMessage(Message() << value)
330 Возвращает *this
```

<a id="sym-1821590"></a>

## testing::AssertionResult::operator <<

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 335 · function

```
AssertionResult & testing::AssertionResult::operator <<(::std::ostream & (* basic_manipulator)(::std::ostream & stream))
```

Границы Ctags · строки 335–339

```
337 Вызывает AppendMessage(Message() << basic_manipulator)
338 Возвращает *this
```

<a id="sym-1821591"></a>

## testing::AssertionResult::AppendMessage

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 343 · function

```
void testing::AssertionResult::AppendMessage(const Message & a_message)
```

AST · строки 343–346

```
344 Если (message_.get() == nullptr)
344   Вызывает message_.reset(new ::std::string)
345 Вызывает message_->append(a_message.GetString().c_str())
```

<a id="sym-1821592"></a>

## testing::AssertionResult::swap

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 349 · prototype

```
void testing::AssertionResult::swap(AssertionResult & other)
```

Комментарий исходника

```
Swap the contents of this AssertionResult with other.
```

<a id="sym-1821593"></a>

## testing::AssertionSuccess

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 361 · prototype

```
GTEST_API_ AssertionResult testing::AssertionSuccess()
```

Комментарий исходника

```
Makes a successful assertion result.
```

<a id="sym-1821594"></a>

## testing::AssertionFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 364 · prototype

```
GTEST_API_ AssertionResult testing::AssertionFailure()
```

Комментарий исходника

```
Makes a failed assertion result.
```

<a id="sym-1821595"></a>

## testing::AssertionFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 368 · prototype

```
GTEST_API_ AssertionResult testing::AssertionFailure(const Message & msg)
```

Комментарий исходника

```
Makes a failed assertion result with the given failure message.
Deprecated; use AssertionFailure() << msg.
```

<a id="sym-1821596"></a>

## testing::Test::~Test

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 407 · prototype

```
testing::Test::~Test()
```

Комментарий исходника

```
The d'tor is virtual as we intend to inherit from Test.
```

<a id="sym-1821597"></a>

## testing::Test::SetUpTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 417 · function

```
void testing::Test::SetUpTestSuite()
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-1821598"></a>

## testing::Test::TearDownTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 427 · function

```
void testing::Test::TearDownTestSuite()
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1821599"></a>

## testing::Test::TearDownTestCase

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 431 · function

```
void testing::Test::TearDownTestCase()
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-1821600"></a>

## testing::Test::SetUpTestCase

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 432 · function

```
void testing::Test::SetUpTestCase()
```

AST · строки 432–432

```
432 Пустое тело функции.
```

<a id="sym-1821601"></a>

## testing::Test::HasFatalFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 436 · prototype

```
bool testing::Test::HasFatalFailure()
```

Комментарий исходника

```
Returns true if and only if the current test has a fatal failure.
```

<a id="sym-1821602"></a>

## testing::Test::HasNonfatalFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 439 · prototype

```
bool testing::Test::HasNonfatalFailure()
```

Комментарий исходника

```
Returns true if and only if the current test has a non-fatal failure.
```

<a id="sym-1821603"></a>

## testing::Test::IsSkipped

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 442 · prototype

```
bool testing::Test::IsSkipped()
```

Комментарий исходника

```
Returns true if and only if the current test was skipped.
```

<a id="sym-1821604"></a>

## testing::Test::HasFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 446 · function

```
bool testing::Test::HasFailure()
```

AST · строки 446–446

```
446 Возвращает HasFatalFailure() || HasNonfatalFailure()
```

<a id="sym-1821605"></a>

## testing::Test::RecordProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 461 · prototype

```
void testing::Test::RecordProperty(const std::string & key,const std::string & value)
```

Комментарий исходника

```
Logs a property for the current test, test suite, or for the entire
invocation of the test program when used outside of the context of a
test suite.  Only the last value for a given key is remembered.  These
are public static so they can be called from utility functions that are
not members of the test fixture.  Calls to RecordProperty made during
lifespan of the test (from the moment its constructor starts to the
moment its destructor finishes) will be output in XML as attributes of
the <testcase> element.  Properties recorded from fixture's
SetUpTestSuite or TearDownTestSuite are logged as attributes of the
corresponding <testsuite> element.  Calls to RecordProperty made in the
global context (before or after invocation of RUN_ALL_TESTS and from
SetUp/TearDown method of Environment objects registered with Google
Test) will be output as attributes of the <testsuites> element.
```

<a id="sym-1821606"></a>

## testing::Test::RecordProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 462 · prototype

```
void testing::Test::RecordProperty(const std::string & key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821607"></a>

## testing::Test::Test

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 466 · prototype

```
testing::Test::Test()
```

Комментарий исходника

```
Creates a Test object.
```

<a id="sym-1821608"></a>

## testing::Test::SetUp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 469 · prototype

```
void testing::Test::SetUp()
```

Комментарий исходника

```
Sets up the test fixture.
```

<a id="sym-1821609"></a>

## testing::Test::TearDown

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 472 · prototype

```
void testing::Test::TearDown()
```

Комментарий исходника

```
Tears down the test fixture.
```

<a id="sym-1821610"></a>

## testing::Test::HasSameFixtureClass

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 477 · prototype

```
bool testing::Test::HasSameFixtureClass()
```

Комментарий исходника

```
Returns true if and only if the current test has the same fixture class
as the first test in the current test suite.
```

<a id="sym-1821611"></a>

## testing::Test::TestBody

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 485 · prototype

```
void testing::Test::TestBody()
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821612"></a>

## testing::Test::Run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 488 · prototype

```
void testing::Test::Run()
```

Комментарий исходника

```
Sets up, executes, and tears down the test.
```

<a id="sym-1821613"></a>

## testing::Test::DeleteSelf_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 492 · function

```
void testing::Test::DeleteSelf_()
```

AST · строки 492–492

```
492 Операция — delete this
```

<a id="sym-1821614"></a>

## testing::Test::Setup

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 513 · function

```
Setup_should_be_spelled_SetUp * testing::Test::Setup()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 513–513

```
513 Возвращает nullptr
```

<a id="sym-1821615"></a>

## testing::Test::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 516 · prototype

```
testing::Test::GTEST_DISALLOW_COPY_AND_ASSIGN_(Test)
```

[Одноимённые определения макроса](macros.md#macro-606)

Комментарий исходника

```
We disallow copying Tests.
```

<a id="sym-1821616"></a>

## testing::TestProperty::TestProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 530 · function

```
testing::TestProperty::TestProperty(const std::string & a_key,const std::string & a_value)
```

AST · строки 530–532

```
530 Инициализирует — : key_(a_key), value_(a_value)
531 Пустое тело функции.
```

<a id="sym-1821617"></a>

## testing::TestProperty::key

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 535 · function

```
const char * testing::TestProperty::key() const
```

Возвращает результат key_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–537

```
536 Возвращает key_.c_str()
```

<a id="sym-1821618"></a>

## testing::TestProperty::value

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 540 · function

```
const char * testing::TestProperty::value() const
```

Возвращает результат value_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–542

```
541 Возвращает value_.c_str()
```

<a id="sym-1821619"></a>

## testing::TestProperty::SetValue

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 545 · function

```
void testing::TestProperty::SetValue(const std::string & new_value)
```

Выполняет присваивание value_ из new_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 545–547

```
546 Записывает в value_ значение new_value
```

<a id="sym-1821620"></a>

## testing::TestResult::TestResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 565 · prototype

```
testing::TestResult::TestResult()
```

Комментарий исходника

```
Creates an empty TestResult.
```

<a id="sym-1821621"></a>

## testing::TestResult::~TestResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 568 · prototype

```
testing::TestResult::~TestResult()
```

Комментарий исходника

```
D'tor.  Do not inherit from TestResult.
```

<a id="sym-1821622"></a>

## testing::TestResult::total_part_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 572 · prototype

```
int testing::TestResult::total_part_count() const
```

Комментарий исходника

```
Gets the number of all test parts.  This is the sum of the number
of successful test parts and the number of failed test parts.
```

<a id="sym-1821623"></a>

## testing::TestResult::test_property_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 575 · prototype

```
int testing::TestResult::test_property_count() const
```

Комментарий исходника

```
Returns the number of the test properties.
```

<a id="sym-1821624"></a>

## testing::TestResult::Passed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 578 · function

```
bool testing::TestResult::Passed() const
```

AST · строки 578–578

```
578 Возвращает !Skipped() && !Failed()
```

<a id="sym-1821625"></a>

## testing::TestResult::Skipped

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 581 · prototype

```
bool testing::TestResult::Skipped() const
```

Комментарий исходника

```
Returns true if and only if the test was skipped.
```

<a id="sym-1821626"></a>

## testing::TestResult::Failed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 584 · prototype

```
bool testing::TestResult::Failed() const
```

Комментарий исходника

```
Returns true if and only if the test failed.
```

<a id="sym-1821627"></a>

## testing::TestResult::HasFatalFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 587 · prototype

```
bool testing::TestResult::HasFatalFailure() const
```

Комментарий исходника

```
Returns true if and only if the test fatally failed.
```

<a id="sym-1821628"></a>

## testing::TestResult::HasNonfatalFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 590 · prototype

```
bool testing::TestResult::HasNonfatalFailure() const
```

Комментарий исходника

```
Returns true if and only if the test has a non-fatal failure.
```

<a id="sym-1821629"></a>

## testing::TestResult::elapsed_time

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 593 · function

```
TimeInMillis testing::TestResult::elapsed_time() const
```

AST · строки 593–593

```
593 Возвращает elapsed_time_
```

<a id="sym-1821630"></a>

## testing::TestResult::start_timestamp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 597 · function

```
TimeInMillis testing::TestResult::start_timestamp() const
```

AST · строки 597–597

```
597 Возвращает start_timestamp_
```

<a id="sym-1821631"></a>

## testing::TestResult::GetTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 601 · prototype

```
const TestPartResult & testing::TestResult::GetTestPartResult(int i) const
```

Комментарий исходника

```
Returns the i-th test part result among all the results. i can range from 0
to total_part_count() - 1. If i is not in that range, aborts the program.
```

<a id="sym-1821632"></a>

## testing::TestResult::GetTestProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 606 · prototype

```
const TestProperty & testing::TestResult::GetTestProperty(int i) const
```

Комментарий исходника

```
Returns the i-th test property. i can range from 0 to
test_property_count() - 1. If i is not in that range, aborts the
program.
```

<a id="sym-1821633"></a>

## testing::TestResult::test_part_results

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 620 · function

```
const std::vector<TestPartResult> & testing::TestResult::test_part_results() const
```

Границы Ctags · строки 620–622

```
621 Возвращает test_part_results_
```

<a id="sym-1821634"></a>

## testing::TestResult::test_properties

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 625 · function

```
const std::vector<TestProperty> & testing::TestResult::test_properties() const
```

Границы Ctags · строки 625–627

```
626 Возвращает test_properties_
```

<a id="sym-1821635"></a>

## testing::TestResult::set_start_timestamp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 630 · function

```
void testing::TestResult::set_start_timestamp(TimeInMillis start)
```

Выполняет присваивание start_timestamp_ из start. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 630–630

```
630 Записывает в start_timestamp_ значение start
```

<a id="sym-1821636"></a>

## testing::TestResult::set_elapsed_time

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 633 · function

```
void testing::TestResult::set_elapsed_time(TimeInMillis elapsed)
```

Выполняет присваивание elapsed_time_ из elapsed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 633–633

```
633 Записывает в elapsed_time_ значение elapsed
```

<a id="sym-1821637"></a>

## testing::TestResult::RecordProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 641 · prototype

```
void testing::TestResult::RecordProperty(const std::string & xml_element,const TestProperty & test_property)
```

Комментарий исходника

```
Adds a test property to the list. The property is validated and may add
a non-fatal failure if invalid (e.g., if it conflicts with reserved
key names). If a property is already recorded for the same key, the
value will be updated, rather than storing multiple values for the same
key.  xml_element specifies the element for which the property is being
recorded and is used for validation.
```

<a id="sym-1821638"></a>

## testing::TestResult::ValidateTestProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 647 · prototype

```
bool testing::TestResult::ValidateTestProperty(const std::string & xml_element,const TestProperty & test_property)
```

Комментарий исходника

```
Adds a failure if the key is a reserved attribute of Google Test
testsuite tags.  Returns true if the property is valid.
FIXME: Validate attribute names are legal and human readable.
```

<a id="sym-1821639"></a>

## testing::TestResult::AddTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 651 · prototype

```
void testing::TestResult::AddTestPartResult(const TestPartResult & test_part_result)
```

Комментарий исходника

```
Adds a test part result to the list.
```

<a id="sym-1821640"></a>

## testing::TestResult::death_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 654 · function

```
int testing::TestResult::death_test_count() const
```

AST · строки 654–654

```
654 Возвращает death_test_count_
```

<a id="sym-1821641"></a>

## testing::TestResult::increment_death_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 657 · function

```
int testing::TestResult::increment_death_test_count()
```

AST · строки 657–657

```
657 Возвращает ++death_test_count_
```

<a id="sym-1821642"></a>

## testing::TestResult::ClearTestPartResults

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 660 · prototype

```
void testing::TestResult::ClearTestPartResults()
```

Комментарий исходника

```
Clears the test part results.
```

<a id="sym-1821643"></a>

## testing::TestResult::Clear

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 663 · prototype

```
void testing::TestResult::Clear()
```

Комментарий исходника

```
Clears the object.
```

<a id="sym-1821644"></a>

## testing::TestResult::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 681 · prototype

```
testing::TestResult::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestResult)
```

[Одноимённые определения макроса](macros.md#macro-606)

Комментарий исходника

```
We disallow copying TestResult.
```

<a id="sym-1821645"></a>

## testing::TestInfo::~TestInfo

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 699 · prototype

```
testing::TestInfo::~TestInfo()
```

Комментарий исходника

```
Destructs a TestInfo object.  This function is not virtual, so
don't inherit from TestInfo.
```

<a id="sym-1821646"></a>

## testing::TestInfo::test_suite_name

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 702 · function

```
const char * testing::TestInfo::test_suite_name() const
```

Возвращает результат test_suite_name_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–702

```
702 Возвращает test_suite_name_.c_str()
```

<a id="sym-1821647"></a>

## testing::TestInfo::test_case_name

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 706 · function

```
const char * testing::TestInfo::test_case_name() const
```

Возвращает результат test_suite_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–706

```
706 Возвращает test_suite_name()
```

<a id="sym-1821648"></a>

## testing::TestInfo::name

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 710 · function

```
const char * testing::TestInfo::name() const
```

Возвращает результат name_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–710

```
710 Возвращает name_.c_str()
```

<a id="sym-1821649"></a>

## testing::TestInfo::type_param

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 714 · function

```
const char * testing::TestInfo::type_param() const
```

AST · строки 714–717

```
715 Если (type_param_.get() != nullptr)
715   Возвращает type_param_->c_str()
716 Возвращает nullptr
```

<a id="sym-1821650"></a>

## testing::TestInfo::value_param

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 721 · function

```
const char * testing::TestInfo::value_param() const
```

AST · строки 721–724

```
722 Если (value_param_.get() != nullptr)
722   Возвращает value_param_->c_str()
723 Возвращает nullptr
```

<a id="sym-1821651"></a>

## testing::TestInfo::file

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 727 · function

```
const char * testing::TestInfo::file() const
```

Возвращает результат location_.file.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает location_.file.c_str()
```

<a id="sym-1821652"></a>

## testing::TestInfo::line

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 730 · function

```
int testing::TestInfo::line() const
```

AST · строки 730–730

```
730 Возвращает location_.line
```

<a id="sym-1821653"></a>

## testing::TestInfo::is_in_another_shard

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 733 · function

```
bool testing::TestInfo::is_in_another_shard() const
```

AST · строки 733–733

```
733 Возвращает is_in_another_shard_
```

<a id="sym-1821654"></a>

## testing::TestInfo::should_run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 751 · function

```
bool testing::TestInfo::should_run() const
```

AST · строки 751–751

```
751 Возвращает should_run_
```

<a id="sym-1821655"></a>

## testing::TestInfo::is_reportable

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 754 · function

```
bool testing::TestInfo::is_reportable() const
```

AST · строки 754–758

```
757 Возвращает matches_filter_ && !is_in_another_shard_
```

<a id="sym-1821656"></a>

## testing::TestInfo::result

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 761 · function

```
const TestResult * testing::TestInfo::result() const
```

Применяет унарный оператор & к result_ и возвращает результат.

AST · строки 761–761

```
761 Возвращает &result_
```

<a id="sym-1821657"></a>

## testing::TestInfo::TestInfo

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 780 · prototype

```
testing::TestInfo::TestInfo(const std::string & test_suite_name,const std::string & name,const char * a_type_param,const char * a_value_param,internal::CodeLocation a_code_location,internal::TypeId fixture_class_id,internal::TestFactoryBase * factory)
```

Комментарий исходника

```
Constructs a TestInfo object. The newly constructed instance assumes
ownership of the factory object.
```

<a id="sym-1821658"></a>

## testing::TestInfo::increment_death_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 789 · function

```
int testing::TestInfo::increment_death_test_count()
```

Возвращает результат result_.increment_death_test_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–791

```
790 Возвращает result_.increment_death_test_count()
```

<a id="sym-1821659"></a>

## testing::TestInfo::Run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 795 · prototype

```
void testing::TestInfo::Run()
```

Комментарий исходника

```
Creates the test object, runs it, records its result, and then
deletes it.
```

<a id="sym-1821660"></a>

## testing::TestInfo::ClearTestResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 797 · function

```
void testing::TestInfo::ClearTestResult(TestInfo * test_info)
```

Передаёт управление test_info->result_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 797–799

```
798 Вызывает test_info->result_.Clear()
```

<a id="sym-1821661"></a>

## testing::TestInfo::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 824 · prototype

```
testing::TestInfo::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestInfo)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821662"></a>

## testing::TestSuite::TestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 844 · prototype

```
testing::TestSuite::TestSuite(const char * name,const char * a_type_param,internal::SetUpTestSuiteFunc set_up_tc,internal::TearDownTestSuiteFunc tear_down_tc)
```

Комментарий исходника

```
Creates a TestSuite with the given name.

TestSuite does NOT have a default constructor.  Always use this
constructor to create a TestSuite object.

Arguments:

name:         name of the test suite
a_type_param: the name of the test's type parameter, or NULL if
this is not a type-parameterized test.
set_up_tc:    pointer to the function that sets up the test suite
tear_down_tc: pointer to the function that tears down the test suite
```

<a id="sym-1821663"></a>

## testing::TestSuite::~TestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 849 · prototype

```
testing::TestSuite::~TestSuite()
```

Комментарий исходника

```
Destructor of TestSuite.
```

<a id="sym-1821664"></a>

## testing::TestSuite::name

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 852 · function

```
const char * testing::TestSuite::name() const
```

Возвращает результат name_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает name_.c_str()
```

<a id="sym-1821665"></a>

## testing::TestSuite::type_param

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 856 · function

```
const char * testing::TestSuite::type_param() const
```

AST · строки 856–859

```
857 Если (type_param_.get() != nullptr)
857   Возвращает type_param_->c_str()
858 Возвращает nullptr
```

<a id="sym-1821666"></a>

## testing::TestSuite::should_run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 862 · function

```
bool testing::TestSuite::should_run() const
```

AST · строки 862–862

```
862 Возвращает should_run_
```

<a id="sym-1821667"></a>

## testing::TestSuite::successful_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 865 · prototype

```
int testing::TestSuite::successful_test_count() const
```

Комментарий исходника

```
Gets the number of successful tests in this test suite.
```

<a id="sym-1821668"></a>

## testing::TestSuite::skipped_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 868 · prototype

```
int testing::TestSuite::skipped_test_count() const
```

Комментарий исходника

```
Gets the number of skipped tests in this test suite.
```

<a id="sym-1821669"></a>

## testing::TestSuite::failed_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 871 · prototype

```
int testing::TestSuite::failed_test_count() const
```

Комментарий исходника

```
Gets the number of failed tests in this test suite.
```

<a id="sym-1821670"></a>

## testing::TestSuite::reportable_disabled_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 874 · prototype

```
int testing::TestSuite::reportable_disabled_test_count() const
```

Комментарий исходника

```
Gets the number of disabled tests that will be reported in the XML report.
```

<a id="sym-1821671"></a>

## testing::TestSuite::disabled_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 877 · prototype

```
int testing::TestSuite::disabled_test_count() const
```

Комментарий исходника

```
Gets the number of disabled tests in this test suite.
```

<a id="sym-1821672"></a>

## testing::TestSuite::reportable_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 880 · prototype

```
int testing::TestSuite::reportable_test_count() const
```

Комментарий исходника

```
Gets the number of tests to be printed in the XML report.
```

<a id="sym-1821673"></a>

## testing::TestSuite::test_to_run_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 883 · prototype

```
int testing::TestSuite::test_to_run_count() const
```

Комментарий исходника

```
Get the number of tests in this test suite that should run.
```

<a id="sym-1821674"></a>

## testing::TestSuite::total_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 886 · prototype

```
int testing::TestSuite::total_test_count() const
```

Комментарий исходника

```
Gets the number of all tests in this test suite.
```

<a id="sym-1821675"></a>

## testing::TestSuite::Passed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 889 · function

```
bool testing::TestSuite::Passed() const
```

AST · строки 889–889

```
889 Возвращает !Failed()
```

<a id="sym-1821676"></a>

## testing::TestSuite::Failed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 892 · function

```
bool testing::TestSuite::Failed() const
```

AST · строки 892–892

```
892 Возвращает failed_test_count() > 0
```

<a id="sym-1821677"></a>

## testing::TestSuite::elapsed_time

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 895 · function

```
TimeInMillis testing::TestSuite::elapsed_time() const
```

AST · строки 895–895

```
895 Возвращает elapsed_time_
```

<a id="sym-1821678"></a>

## testing::TestSuite::start_timestamp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 899 · function

```
TimeInMillis testing::TestSuite::start_timestamp() const
```

AST · строки 899–899

```
899 Возвращает start_timestamp_
```

<a id="sym-1821679"></a>

## testing::TestSuite::GetTestInfo

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 903 · prototype

```
const TestInfo * testing::TestSuite::GetTestInfo(int i) const
```

Комментарий исходника

```
Returns the i-th test among all the tests. i can range from 0 to
total_test_count() - 1. If i is not in that range, returns NULL.
```

<a id="sym-1821680"></a>

## testing::TestSuite::ad_hoc_test_result

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 907 · function

```
const TestResult & testing::TestSuite::ad_hoc_test_result() const
```

Границы Ctags · строки 907–907

```
907 Возвращает ad_hoc_test_result_
```

<a id="sym-1821681"></a>

## testing::TestSuite::test_info_list

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 914 · function

```
std::vector<TestInfo * > & testing::TestSuite::test_info_list()
```

Границы Ctags · строки 914–914

```
914 Возвращает test_info_list_
```

<a id="sym-1821682"></a>

## testing::TestSuite::test_info_list

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 917 · function

```
const std::vector<TestInfo * > & testing::TestSuite::test_info_list() const
```

Границы Ctags · строки 917–919

```
918 Возвращает test_info_list_
```

<a id="sym-1821683"></a>

## testing::TestSuite::GetMutableTestInfo

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 923 · prototype

```
TestInfo * testing::TestSuite::GetMutableTestInfo(int i)
```

Комментарий исходника

```
Returns the i-th test among all the tests. i can range from 0 to
total_test_count() - 1. If i is not in that range, returns NULL.
```

<a id="sym-1821684"></a>

## testing::TestSuite::set_should_run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 926 · function

```
void testing::TestSuite::set_should_run(bool should)
```

Выполняет присваивание should_run_ из should. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 926–926

```
926 Записывает в should_run_ значение should
```

<a id="sym-1821685"></a>

## testing::TestSuite::AddTestInfo

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 930 · prototype

```
void testing::TestSuite::AddTestInfo(TestInfo * test_info)
```

Комментарий исходника

```
Adds a TestInfo to this test suite.  Will delete the TestInfo upon
destruction of the TestSuite object.
```

<a id="sym-1821686"></a>

## testing::TestSuite::ClearResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 933 · prototype

```
void testing::TestSuite::ClearResult()
```

Комментарий исходника

```
Clears the results of all tests in this test suite.
```

<a id="sym-1821687"></a>

## testing::TestSuite::ClearTestSuiteResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 936 · function

```
void testing::TestSuite::ClearTestSuiteResult(TestSuite * test_suite)
```

Передаёт управление test_suite->ClearResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 936–938

```
937 Вызывает test_suite->ClearResult()
```

<a id="sym-1821688"></a>

## testing::TestSuite::Run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 941 · prototype

```
void testing::TestSuite::Run()
```

Комментарий исходника

```
Runs every test in this TestSuite.
```

<a id="sym-1821689"></a>

## testing::TestSuite::RunSetUpTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 945 · function

```
void testing::TestSuite::RunSetUpTestSuite()
```

AST · строки 945–949

```
946 Если (set_up_tc_ != nullptr)
947   Вызывает (*set_up_tc_)()
```

<a id="sym-1821690"></a>

## testing::TestSuite::RunTearDownTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 953 · function

```
void testing::TestSuite::RunTearDownTestSuite()
```

AST · строки 953–957

```
954 Если (tear_down_tc_ != nullptr)
955   Вызывает (*tear_down_tc_)()
```

<a id="sym-1821691"></a>

## testing::TestSuite::TestPassed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 960 · function

```
bool testing::TestSuite::TestPassed(const TestInfo * test_info)
```

AST · строки 960–962

```
961 Возвращает test_info->should_run() && test_info->result()->Passed()
```

<a id="sym-1821692"></a>

## testing::TestSuite::TestSkipped

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 965 · function

```
bool testing::TestSuite::TestSkipped(const TestInfo * test_info)
```

AST · строки 965–967

```
966 Возвращает test_info->should_run() && test_info->result()->Skipped()
```

<a id="sym-1821693"></a>

## testing::TestSuite::TestFailed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 970 · function

```
bool testing::TestSuite::TestFailed(const TestInfo * test_info)
```

AST · строки 970–972

```
971 Возвращает test_info->should_run() && test_info->result()->Failed()
```

<a id="sym-1821694"></a>

## testing::TestSuite::TestReportableDisabled

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 976 · function

```
bool testing::TestSuite::TestReportableDisabled(const TestInfo * test_info)
```

AST · строки 976–978

```
977 Возвращает test_info->is_reportable() && test_info->is_disabled_
```

<a id="sym-1821695"></a>

## testing::TestSuite::TestDisabled

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 981 · function

```
bool testing::TestSuite::TestDisabled(const TestInfo * test_info)
```

AST · строки 981–983

```
982 Возвращает test_info->is_disabled_
```

<a id="sym-1821696"></a>

## testing::TestSuite::TestReportable

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 986 · function

```
bool testing::TestSuite::TestReportable(const TestInfo * test_info)
```

Возвращает результат test_info->is_reportable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–988

```
987 Возвращает test_info->is_reportable()
```

<a id="sym-1821697"></a>

## testing::TestSuite::ShouldRunTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 991 · function

```
bool testing::TestSuite::ShouldRunTest(const TestInfo * test_info)
```

Возвращает результат test_info->should_run без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–993

```
992 Возвращает test_info->should_run()
```

<a id="sym-1821698"></a>

## testing::TestSuite::ShuffleTests

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 996 · prototype

```
void testing::TestSuite::ShuffleTests(internal::Random * random)
```

Комментарий исходника

```
Shuffles the tests in this test suite.
```

<a id="sym-1821699"></a>

## testing::TestSuite::UnshuffleTests

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 999 · prototype

```
void testing::TestSuite::UnshuffleTests()
```

Комментарий исходника

```
Restores the test order to before the first shuffle.
```

<a id="sym-1821700"></a>

## testing::TestSuite::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1028 · prototype

```
testing::TestSuite::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestSuite)
```

[Одноимённые определения макроса](macros.md#macro-606)

Комментарий исходника

```
We disallow copying TestSuites.
```

<a id="sym-1821701"></a>

## testing::Environment::~Environment

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1048 · function

```
testing::Environment::~Environment()
```

AST · строки 1048–1048

```
1048 Пустое тело функции.
```

<a id="sym-1821702"></a>

## testing::Environment::SetUp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1051 · function

```
void testing::Environment::SetUp()
```

AST · строки 1051–1051

```
1051 Пустое тело функции.
```

<a id="sym-1821703"></a>

## testing::Environment::TearDown

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1054 · function

```
void testing::Environment::TearDown()
```

AST · строки 1054–1054

```
1054 Пустое тело функции.
```

<a id="sym-1821704"></a>

## testing::Environment::Setup

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1059 · function

```
Setup_should_be_spelled_SetUp * testing::Environment::Setup()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1059–1059

```
1059 Возвращает nullptr
```

<a id="sym-1821705"></a>

## testing::AssertionException::AssertionException

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1068 · function

```
testing::AssertionException::AssertionException(const TestPartResult & result)
```

AST · строки 1068–1069

```
1069 Инициализирует — : GoogleTestFailureException(result)
1069 Пустое тело функции.
```

<a id="sym-1821706"></a>

## testing::TestEventListener::~TestEventListener

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1078 · function

```
testing::TestEventListener::~TestEventListener()
```

AST · строки 1078–1078

```
1078 Пустое тело функции.
```

<a id="sym-1821707"></a>

## testing::TestEventListener::OnTestProgramStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1081 · prototype

```
void testing::TestEventListener::OnTestProgramStart(const UnitTest & unit_test)
```

Явное объявление · строки 1081–1081

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821708"></a>

## testing::TestEventListener::OnTestIterationStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1086 · prototype

```
void testing::TestEventListener::OnTestIterationStart(const UnitTest & unit_test,int iteration)
```

Явное объявление · строки 1086–1086

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821709"></a>

## testing::TestEventListener::OnEnvironmentsSetUpStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1090 · prototype

```
void testing::TestEventListener::OnEnvironmentsSetUpStart(const UnitTest & unit_test)
```

Явное объявление · строки 1090–1090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821710"></a>

## testing::TestEventListener::OnEnvironmentsSetUpEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1093 · prototype

```
void testing::TestEventListener::OnEnvironmentsSetUpEnd(const UnitTest & unit_test)
```

Явное объявление · строки 1093–1093

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821711"></a>

## testing::TestEventListener::OnTestSuiteStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1096 · function

```
void testing::TestEventListener::OnTestSuiteStart(const TestSuite &)
```

AST · строки 1096–1096

```
1096 Пустое тело функции.
```

<a id="sym-1821712"></a>

## testing::TestEventListener::OnTestCaseStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1100 · function

```
void testing::TestEventListener::OnTestCaseStart(const TestCase &)
```

AST · строки 1100–1100

```
1100 Пустое тело функции.
```

<a id="sym-1821713"></a>

## testing::TestEventListener::OnTestStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1104 · prototype

```
void testing::TestEventListener::OnTestStart(const TestInfo & test_info)
```

Явное объявление · строки 1104–1104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821714"></a>

## testing::TestEventListener::OnTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1109 · prototype

```
void testing::TestEventListener::OnTestPartResult(const TestPartResult & test_part_result)
```

Явное объявление · строки 1109–1109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821715"></a>

## testing::TestEventListener::OnTestEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1112 · prototype

```
void testing::TestEventListener::OnTestEnd(const TestInfo & test_info)
```

Явное объявление · строки 1112–1112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821716"></a>

## testing::TestEventListener::OnTestSuiteEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1115 · function

```
void testing::TestEventListener::OnTestSuiteEnd(const TestSuite &)
```

AST · строки 1115–1115

```
1115 Пустое тело функции.
```

<a id="sym-1821717"></a>

## testing::TestEventListener::OnTestCaseEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1119 · function

```
void testing::TestEventListener::OnTestCaseEnd(const TestCase &)
```

AST · строки 1119–1119

```
1119 Пустое тело функции.
```

<a id="sym-1821718"></a>

## testing::TestEventListener::OnEnvironmentsTearDownStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1123 · prototype

```
void testing::TestEventListener::OnEnvironmentsTearDownStart(const UnitTest & unit_test)
```

Явное объявление · строки 1123–1123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821719"></a>

## testing::TestEventListener::OnEnvironmentsTearDownEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1126 · prototype

```
void testing::TestEventListener::OnEnvironmentsTearDownEnd(const UnitTest & unit_test)
```

Явное объявление · строки 1126–1126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821720"></a>

## testing::TestEventListener::OnTestIterationEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1129 · prototype

```
void testing::TestEventListener::OnTestIterationEnd(const UnitTest & unit_test,int iteration)
```

Явное объявление · строки 1129–1129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821721"></a>

## testing::TestEventListener::OnTestProgramEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1133 · prototype

```
void testing::TestEventListener::OnTestProgramEnd(const UnitTest & unit_test)
```

Явное объявление · строки 1133–1133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821722"></a>

## testing::EmptyTestEventListener::OnTestProgramStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1143 · function

```
void testing::EmptyTestEventListener::OnTestProgramStart(const UnitTest &)
```

AST · строки 1143–1143

```
1143 Пустое тело функции.
```

<a id="sym-1821723"></a>

## testing::EmptyTestEventListener::OnTestIterationStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1144 · function

```
void testing::EmptyTestEventListener::OnTestIterationStart(const UnitTest &,int)
```

AST · строки 1144–1145

```
1145 Пустое тело функции.
```

<a id="sym-1821724"></a>

## testing::EmptyTestEventListener::OnEnvironmentsSetUpStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1146 · function

```
void testing::EmptyTestEventListener::OnEnvironmentsSetUpStart(const UnitTest &)
```

AST · строки 1146–1146

```
1146 Пустое тело функции.
```

<a id="sym-1821725"></a>

## testing::EmptyTestEventListener::OnEnvironmentsSetUpEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1147 · function

```
void testing::EmptyTestEventListener::OnEnvironmentsSetUpEnd(const UnitTest &)
```

AST · строки 1147–1147

```
1147 Пустое тело функции.
```

<a id="sym-1821726"></a>

## testing::EmptyTestEventListener::OnTestSuiteStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1148 · function

```
void testing::EmptyTestEventListener::OnTestSuiteStart(const TestSuite &)
```

AST · строки 1148–1148

```
1148 Пустое тело функции.
```

<a id="sym-1821727"></a>

## testing::EmptyTestEventListener::OnTestCaseStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1151 · function

```
void testing::EmptyTestEventListener::OnTestCaseStart(const TestCase &)
```

AST · строки 1151–1151

```
1151 Пустое тело функции.
```

<a id="sym-1821728"></a>

## testing::EmptyTestEventListener::OnTestStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1154 · function

```
void testing::EmptyTestEventListener::OnTestStart(const TestInfo &)
```

AST · строки 1154–1154

```
1154 Пустое тело функции.
```

<a id="sym-1821729"></a>

## testing::EmptyTestEventListener::OnTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1155 · function

```
void testing::EmptyTestEventListener::OnTestPartResult(const TestPartResult &)
```

AST · строки 1155–1155

```
1155 Пустое тело функции.
```

<a id="sym-1821730"></a>

## testing::EmptyTestEventListener::OnTestEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1156 · function

```
void testing::EmptyTestEventListener::OnTestEnd(const TestInfo &)
```

AST · строки 1156–1156

```
1156 Пустое тело функции.
```

<a id="sym-1821731"></a>

## testing::EmptyTestEventListener::OnTestSuiteEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1157 · function

```
void testing::EmptyTestEventListener::OnTestSuiteEnd(const TestSuite &)
```

AST · строки 1157–1157

```
1157 Пустое тело функции.
```

<a id="sym-1821732"></a>

## testing::EmptyTestEventListener::OnTestCaseEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1159 · function

```
void testing::EmptyTestEventListener::OnTestCaseEnd(const TestCase &)
```

AST · строки 1159–1159

```
1159 Пустое тело функции.
```

<a id="sym-1821733"></a>

## testing::EmptyTestEventListener::OnEnvironmentsTearDownStart

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1162 · function

```
void testing::EmptyTestEventListener::OnEnvironmentsTearDownStart(const UnitTest &)
```

AST · строки 1162–1162

```
1162 Пустое тело функции.
```

<a id="sym-1821734"></a>

## testing::EmptyTestEventListener::OnEnvironmentsTearDownEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1163 · function

```
void testing::EmptyTestEventListener::OnEnvironmentsTearDownEnd(const UnitTest &)
```

AST · строки 1163–1163

```
1163 Пустое тело функции.
```

<a id="sym-1821735"></a>

## testing::EmptyTestEventListener::OnTestIterationEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1164 · function

```
void testing::EmptyTestEventListener::OnTestIterationEnd(const UnitTest &,int)
```

AST · строки 1164–1165

```
1165 Пустое тело функции.
```

<a id="sym-1821736"></a>

## testing::EmptyTestEventListener::OnTestProgramEnd

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1166 · function

```
void testing::EmptyTestEventListener::OnTestProgramEnd(const UnitTest &)
```

AST · строки 1166–1166

```
1166 Пустое тело функции.
```

<a id="sym-1821737"></a>

## testing::TestEventListeners::TestEventListeners

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1172 · prototype

```
testing::TestEventListeners::TestEventListeners()
```

Вхождение вызова · строки 1172–1172

```
1172 В теле другой функции вызывается TestEventListeners(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821738"></a>

## testing::TestEventListeners::~TestEventListeners

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1173 · prototype

```
testing::TestEventListeners::~TestEventListeners()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821739"></a>

## testing::TestEventListeners::Append

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1178 · prototype

```
void testing::TestEventListeners::Append(TestEventListener * listener)
```

Комментарий исходника

```
Appends an event listener to the end of the list. Google Test assumes
the ownership of the listener (i.e. it will delete the listener when
the test program finishes).
```

<a id="sym-1821740"></a>

## testing::TestEventListeners::Release

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1183 · prototype

```
TestEventListener * testing::TestEventListeners::Release(TestEventListener * listener)
```

Комментарий исходника

```
Removes the given event listener from the list and returns it.  It then
becomes the caller's responsibility to delete the listener. Returns
NULL if the listener is not found in the list.
```

<a id="sym-1821741"></a>

## testing::TestEventListeners::default_result_printer

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1190 · function

```
TestEventListener * testing::TestEventListeners::default_result_printer() const
```

AST · строки 1190–1192

```
1191 Возвращает default_result_printer_
```

<a id="sym-1821742"></a>

## testing::TestEventListeners::default_xml_generator

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1201 · function

```
TestEventListener * testing::TestEventListeners::default_xml_generator() const
```

AST · строки 1201–1203

```
1202 Возвращает default_xml_generator_
```

<a id="sym-1821743"></a>

## testing::TestEventListeners::repeater

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1215 · prototype

```
TestEventListener * testing::TestEventListeners::repeater()
```

Комментарий исходника

```
Returns repeater that broadcasts the TestEventListener events to all
subscribers.
```

<a id="sym-1821744"></a>

## testing::TestEventListeners::SetDefaultResultPrinter

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1222 · prototype

```
void testing::TestEventListeners::SetDefaultResultPrinter(TestEventListener * listener)
```

Комментарий исходника

```
Sets the default_result_printer attribute to the provided listener.
The listener is also added to the listener list and previous
default_result_printer is removed from it and deleted. The listener can
also be NULL in which case it will not be added to the list. Does
nothing if the previous and the current listener objects are the same.
```

<a id="sym-1821745"></a>

## testing::TestEventListeners::SetDefaultXmlGenerator

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1229 · prototype

```
void testing::TestEventListeners::SetDefaultXmlGenerator(TestEventListener * listener)
```

Комментарий исходника

```
Sets the default_xml_generator attribute to the provided listener.  The
listener is also added to the listener list and previous
default_xml_generator is removed from it and deleted. The listener can
also be NULL in which case it will not be added to the list. Does
nothing if the previous and the current listener objects are the same.
```

<a id="sym-1821746"></a>

## testing::TestEventListeners::EventForwardingEnabled

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1233 · prototype

```
bool testing::TestEventListeners::EventForwardingEnabled() const
```

Комментарий исходника

```
Controls whether events will be forwarded by the repeater to the
listeners in the list.
```

<a id="sym-1821747"></a>

## testing::TestEventListeners::SuppressEventForwarding

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1234 · prototype

```
void testing::TestEventListeners::SuppressEventForwarding()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821748"></a>

## testing::TestEventListeners::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1244 · prototype

```
testing::TestEventListeners::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestEventListeners)
```

[Одноимённые определения макроса](macros.md#macro-606)

Комментарий исходника

```
We disallow copying TestEventListeners.
```

<a id="sym-1821749"></a>

## testing::UnitTest::GetInstance

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1262 · prototype

```
UnitTest * testing::UnitTest::GetInstance()
```

Комментарий исходника

```
Gets the singleton UnitTest object.  The first time this method
is called, a UnitTest object is constructed and returned.
Consecutive calls will return the same object.
```

<a id="sym-1821750"></a>

## testing::UnitTest::Run

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1270 · prototype

```
int testing::UnitTest::Run()
```

Комментарий исходника

```
Runs all tests in this UnitTest object and prints the result.
Returns 0 if successful, or 1 otherwise.

This method can only be called from the main thread.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821751"></a>

## testing::UnitTest::original_working_dir

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1274 · prototype

```
const char * testing::UnitTest::original_working_dir() const
```

Комментарий исходника

```
Returns the working directory when the first TEST() or TEST_F()
was executed.  The UnitTest object owns the string.
```

<a id="sym-1821752"></a>

## testing::UnitTest::current_test_suite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1278 · prototype

```
const TestSuite * testing::UnitTest::current_test_suite() const
```

Комментарий исходника

```
Returns the TestSuite object for the test that's currently running,
or NULL if no test is running.
```

<a id="sym-1821753"></a>

## testing::UnitTest::current_test_case

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1282 · prototype

```
const TestCase * testing::UnitTest::current_test_case() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821754"></a>

## testing::UnitTest::current_test_info

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1287 · prototype

```
const TestInfo * testing::UnitTest::current_test_info() const
```

Комментарий исходника

```
Returns the TestInfo object for the test that's currently running,
or NULL if no test is running.
```

<a id="sym-1821755"></a>

## testing::UnitTest::random_seed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1291 · prototype

```
int testing::UnitTest::random_seed() const
```

Комментарий исходника

```
Returns the random seed used at the start of the current test run.
```

<a id="sym-1821756"></a>

## testing::UnitTest::parameterized_test_registry

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1297 · prototype

```
internal::ParameterizedTestSuiteRegistry & testing::UnitTest::parameterized_test_registry()
```

Комментарий исходника

```
Returns the ParameterizedTestSuiteRegistry object used to keep track of
value-parameterized tests and instantiate and register them.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821757"></a>

## testing::UnitTest::successful_test_suite_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1301 · prototype

```
int testing::UnitTest::successful_test_suite_count() const
```

Комментарий исходника

```
Gets the number of successful test suites.
```

<a id="sym-1821758"></a>

## testing::UnitTest::failed_test_suite_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1304 · prototype

```
int testing::UnitTest::failed_test_suite_count() const
```

Комментарий исходника

```
Gets the number of failed test suites.
```

<a id="sym-1821759"></a>

## testing::UnitTest::total_test_suite_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1307 · prototype

```
int testing::UnitTest::total_test_suite_count() const
```

Комментарий исходника

```
Gets the number of all test suites.
```

<a id="sym-1821760"></a>

## testing::UnitTest::test_suite_to_run_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1311 · prototype

```
int testing::UnitTest::test_suite_to_run_count() const
```

Комментарий исходника

```
Gets the number of all test suites that contain at least one test
that should run.
```

<a id="sym-1821761"></a>

## testing::UnitTest::successful_test_case_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1315 · prototype

```
int testing::UnitTest::successful_test_case_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821762"></a>

## testing::UnitTest::failed_test_case_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1316 · prototype

```
int testing::UnitTest::failed_test_case_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821763"></a>

## testing::UnitTest::total_test_case_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1317 · prototype

```
int testing::UnitTest::total_test_case_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821764"></a>

## testing::UnitTest::test_case_to_run_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1318 · prototype

```
int testing::UnitTest::test_case_to_run_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821765"></a>

## testing::UnitTest::successful_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1322 · prototype

```
int testing::UnitTest::successful_test_count() const
```

Комментарий исходника

```
Gets the number of successful tests.
```

<a id="sym-1821766"></a>

## testing::UnitTest::skipped_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1325 · prototype

```
int testing::UnitTest::skipped_test_count() const
```

Комментарий исходника

```
Gets the number of skipped tests.
```

<a id="sym-1821767"></a>

## testing::UnitTest::failed_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1328 · prototype

```
int testing::UnitTest::failed_test_count() const
```

Комментарий исходника

```
Gets the number of failed tests.
```

<a id="sym-1821768"></a>

## testing::UnitTest::reportable_disabled_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1331 · prototype

```
int testing::UnitTest::reportable_disabled_test_count() const
```

Комментарий исходника

```
Gets the number of disabled tests that will be reported in the XML report.
```

<a id="sym-1821769"></a>

## testing::UnitTest::disabled_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1334 · prototype

```
int testing::UnitTest::disabled_test_count() const
```

Комментарий исходника

```
Gets the number of disabled tests.
```

<a id="sym-1821770"></a>

## testing::UnitTest::reportable_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1337 · prototype

```
int testing::UnitTest::reportable_test_count() const
```

Комментарий исходника

```
Gets the number of tests to be printed in the XML report.
```

<a id="sym-1821771"></a>

## testing::UnitTest::total_test_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1340 · prototype

```
int testing::UnitTest::total_test_count() const
```

Комментарий исходника

```
Gets the number of all tests.
```

<a id="sym-1821772"></a>

## testing::UnitTest::test_to_run_count

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1343 · prototype

```
int testing::UnitTest::test_to_run_count() const
```

Комментарий исходника

```
Gets the number of tests that should run.
```

<a id="sym-1821773"></a>

## testing::UnitTest::start_timestamp

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1347 · prototype

```
TimeInMillis testing::UnitTest::start_timestamp() const
```

Комментарий исходника

```
Gets the time of the test program start, in ms from the start of the
UNIX epoch.
```

<a id="sym-1821774"></a>

## testing::UnitTest::elapsed_time

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1350 · prototype

```
TimeInMillis testing::UnitTest::elapsed_time() const
```

Комментарий исходника

```
Gets the elapsed time, in milliseconds.
```

<a id="sym-1821775"></a>

## testing::UnitTest::Passed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1354 · prototype

```
bool testing::UnitTest::Passed() const
```

Комментарий исходника

```
Returns true if and only if the unit test passed (i.e. all test suites
passed).
```

<a id="sym-1821776"></a>

## testing::UnitTest::Failed

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1358 · prototype

```
bool testing::UnitTest::Failed() const
```

Комментарий исходника

```
Returns true if and only if the unit test failed (i.e. some test suite
failed or something outside of all tests failed).
```

<a id="sym-1821777"></a>

## testing::UnitTest::GetTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1362 · prototype

```
const TestSuite * testing::UnitTest::GetTestSuite(int i) const
```

Комментарий исходника

```
Gets the i-th test suite among all the test suites. i can range from 0 to
total_test_suite_count() - 1. If i is not in that range, returns NULL.
```

<a id="sym-1821778"></a>

## testing::UnitTest::GetTestCase

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1366 · prototype

```
const TestCase * testing::UnitTest::GetTestCase(int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1821779"></a>

## testing::UnitTest::ad_hoc_test_result

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1371 · prototype

```
const TestResult & testing::UnitTest::ad_hoc_test_result() const
```

Комментарий исходника

```
Returns the TestResult containing information on test failures and
properties logged outside of individual test suites.
```

<a id="sym-1821780"></a>

## testing::UnitTest::listeners

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1375 · prototype

```
TestEventListeners & testing::UnitTest::listeners()
```

Комментарий исходника

```
Returns the list of event listeners that can be used to track events
inside Google Test.
```

<a id="sym-1821781"></a>

## testing::UnitTest::AddEnvironment

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1387 · prototype

```
Environment * testing::UnitTest::AddEnvironment(Environment * env)
```

Комментарий исходника

```
Registers and returns a global test environment.  When a test
program is run, all global test environments will be set-up in
the order they were registered.  After all tests in the program
have finished, all global test environments will be torn-down in
the *reverse* order they were registered.

The UnitTest object takes ownership of the given environment.

This method can only be called from the main thread.
```

<a id="sym-1821782"></a>

## testing::UnitTest::AddTestPartResult

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1393 · prototype

```
void testing::UnitTest::AddTestPartResult(TestPartResult::Type result_type,const char * file_name,int line_number,const std::string & message,const std::string & os_stack_trace)
```

Комментарий исходника

```
Adds a TestPartResult to the current TestResult object.  All
Google Test assertion macros (e.g. ASSERT_TRUE, EXPECT_EQ, etc)
eventually call this to report their results.  The user code
should use the assertion macros instead of calling this directly.
```

<a id="sym-1821783"></a>

## testing::UnitTest::RecordProperty

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1405 · prototype

```
void testing::UnitTest::RecordProperty(const std::string & key,const std::string & value)
```

Комментарий исходника

```
Adds a TestProperty to the current TestResult object when invoked from
inside a test, to current TestSuite's ad_hoc_test_result_ when invoked
from SetUpTestSuite or TearDownTestSuite, or to the global property set
when invoked elsewhere.  If the result already contains a property with
the same key, the value will be updated.
```

<a id="sym-1821784"></a>

## testing::UnitTest::GetMutableTestSuite

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1409 · prototype

```
TestSuite * testing::UnitTest::GetMutableTestSuite(int i)
```

Комментарий исходника

```
Gets the i-th test suite among all the test suites. i can range from 0 to
total_test_suite_count() - 1. If i is not in that range, returns NULL.
```

<a id="sym-1821785"></a>

## testing::UnitTest::impl

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1412 · function

```
internal::UnitTestImpl * testing::UnitTest::impl()
```

AST · строки 1412–1412

```
1412 Возвращает impl_
```

<a id="sym-1821786"></a>

## testing::UnitTest::impl

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1413 · function

```
const internal::UnitTestImpl * testing::UnitTest::impl() const
```

AST · строки 1413–1413

```
1413 Возвращает impl_
```

<a id="sym-1821787"></a>

## testing::UnitTest::UnitTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1429 · prototype

```
testing::UnitTest::UnitTest()
```

Комментарий исходника

```
Creates an empty UnitTest.
```

<a id="sym-1821788"></a>

## testing::UnitTest::~UnitTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1432 · prototype

```
testing::UnitTest::~UnitTest()
```

Комментарий исходника

```
D'tor
```

<a id="sym-1821789"></a>

## testing::UnitTest::PushGTestTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1436 · prototype

```
void testing::UnitTest::PushGTestTrace(const internal::TraceInfo & trace)
```

Комментарий исходника

```
Pushes a trace defined by SCOPED_TRACE() on to the per-thread
Google Test trace stack.
```

<a id="sym-1821790"></a>

## testing::UnitTest::PopGTestTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1440 · prototype

```
void testing::UnitTest::PopGTestTrace()
```

Комментарий исходника

```
Pops a trace from the per-thread Google Test trace stack.
```

<a id="sym-1821791"></a>

## testing::UnitTest::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1454 · prototype

```
testing::UnitTest::GTEST_DISALLOW_COPY_AND_ASSIGN_(UnitTest)
```

[Одноимённые определения макроса](macros.md#macro-606)

Комментарий исходника

```
We disallow copying UnitTest.
```

<a id="sym-1821792"></a>

## testing::AddGlobalTestEnvironment

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1475 · function

```
Environment * testing::AddGlobalTestEnvironment(Environment * env)
```

AST · строки 1475–1477

```
1476 Возвращает UnitTest::GetInstance()->AddEnvironment(env)
```

<a id="sym-1821793"></a>

## testing::InitGoogleTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1488 · prototype

```
GTEST_API_ void testing::InitGoogleTest(int * argc,char ** argv)
```

Комментарий исходника

```
Initializes Google Test.  This must be called before calling
RUN_ALL_TESTS().  In particular, it parses a command line for the
flags that Google Test recognizes.  Whenever a Google Test flag is
seen, it is removed from argv, and *argc is decremented.

No value is returned.  Instead, the Google Test flag variables are
updated.

Calling the function for the second time has no user-visible effect.
```

<a id="sym-1821794"></a>

## testing::InitGoogleTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1492 · prototype

```
GTEST_API_ void testing::InitGoogleTest(int * argc,wchar_t ** argv)
```

Комментарий исходника

```
This overloaded version can be used in Windows programs compiled in
UNICODE mode.
```

<a id="sym-1821795"></a>

## testing::InitGoogleTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1496 · prototype

```
GTEST_API_ void testing::InitGoogleTest()
```

Комментарий исходника

```
This overloaded version can be used on Arduino/embedded platforms where
there is no argc/argv.
```

<a id="sym-1821796"></a>

## testing::internal::CmpHelperEQFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1504 · function

```
AssertionResult testing::internal::CmpHelperEQFailure(const char * lhs_expression,const char * rhs_expression,const T1 & lhs,const T2 & rhs)
```

AST · строки 1504–1512

```
1507 Возвращает EqFailure(lhs_expression, rhs_expression, FormatForComparisonFailureMessage(lhs, rhs), FormatForComparisonFailureMessage(rhs, lhs), false)
```

<a id="sym-1821797"></a>

## testing::internal::operator ==

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1518 · function

```
bool testing::internal::operator ==(faketype,faketype)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1518–1518

```
1518 Возвращает true
```

<a id="sym-1821798"></a>

## testing::internal::operator !=

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1519 · function

```
bool testing::internal::operator !=(faketype,faketype)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1519–1519

```
1519 Возвращает false
```

<a id="sym-1821799"></a>

## testing::internal::CmpHelperEQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1523 · function

```
AssertionResult testing::internal::CmpHelperEQ(const char * lhs_expression,const char * rhs_expression,const T1 & lhs,const T2 & rhs)
```

AST · строки 1523–1532

```
1527 Если (lhs == rhs)
1528   Возвращает AssertionSuccess()
1531 Возвращает CmpHelperEQFailure(lhs_expression, rhs_expression, lhs, rhs)
```

<a id="sym-1821800"></a>

## testing::internal::CmpHelperEQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1537 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperEQ(const char * lhs_expression,const char * rhs_expression,BiggestInt lhs,BiggestInt rhs)
```

Комментарий исходника

```
With this overloaded version, we allow anonymous enums to be used
in {ASSERT|EXPECT}_EQ when compiled with gcc 4, as anonymous enums
can be implicitly cast to BiggestInt.
```

<a id="sym-1821801"></a>

## testing::internal::EqHelper::Compare

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1551 · function

```
AssertionResult testing::internal::EqHelper::Compare(const char * lhs_expression,const char * rhs_expression,const T1 & lhs,const T2 & rhs)
```

Возвращает результат CmpHelperEQ с аргументами lhs_expression, rhs_expression, lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1555

```
1554 Возвращает CmpHelperEQ(lhs_expression, rhs_expression, lhs, rhs)
```

<a id="sym-1821802"></a>

## testing::internal::EqHelper::Compare

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1563 · function

```
AssertionResult testing::internal::EqHelper::Compare(const char * lhs_expression,const char * rhs_expression,BiggestInt lhs,BiggestInt rhs)
```

Возвращает результат CmpHelperEQ с аргументами lhs_expression, rhs_expression, lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1568

```
1567 Возвращает CmpHelperEQ(lhs_expression, rhs_expression, lhs, rhs)
```

<a id="sym-1821803"></a>

## testing::internal::EqHelper::Compare

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1571 · function

```
AssertionResult testing::internal::EqHelper::Compare(const char * lhs_expression,const char * rhs_expression,std::nullptr_t,T * rhs)
```

AST · строки 1571–1578

```
1576 Возвращает CmpHelperEQ(lhs_expression, rhs_expression, static_cast<T*>(nullptr), rhs)
```

<a id="sym-1821804"></a>

## testing::internal::CmpHelperOpFailure

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1585 · function

```
AssertionResult testing::internal::CmpHelperOpFailure(const char * expr1,const char * expr2,const T1 & val1,const T2 & val2,const char * op)
```

AST · строки 1585–1592

```
1588 Возвращает AssertionFailure() << "Expected: (" << expr1 << ") " << op << " (" << expr2 << "), actual: " << FormatForComparisonFailureMessage(val1, val2) << " vs " << FormatForComparisonFailureMessage(val2, val1)
```

<a id="sym-1821805"></a>

## testing::internal::CmpHelperSTREQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1636 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTREQ(const char * s1_expression,const char * s2_expression,const char * s1,const char * s2)
```

Комментарий исходника

```
The helper function for {ASSERT|EXPECT}_STREQ.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821806"></a>

## testing::internal::CmpHelperSTRCASEEQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1644 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTRCASEEQ(const char * s1_expression,const char * s2_expression,const char * s1,const char * s2)
```

Комментарий исходника

```
The helper function for {ASSERT|EXPECT}_STRCASEEQ.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821807"></a>

## testing::internal::CmpHelperSTRNE

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1652 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTRNE(const char * s1_expression,const char * s2_expression,const char * s1,const char * s2)
```

Комментарий исходника

```
The helper function for {ASSERT|EXPECT}_STRNE.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821808"></a>

## testing::internal::CmpHelperSTRCASENE

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1660 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTRCASENE(const char * s1_expression,const char * s2_expression,const char * s1,const char * s2)
```

Комментарий исходника

```
The helper function for {ASSERT|EXPECT}_STRCASENE.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821809"></a>

## testing::internal::CmpHelperSTREQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1669 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTREQ(const char * s1_expression,const char * s2_expression,const wchar_t * s1,const wchar_t * s2)
```

Комментарий исходника

```
Helper function for *_STREQ on wide strings.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821810"></a>

## testing::internal::CmpHelperSTRNE

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1677 · prototype

```
GTEST_API_ AssertionResult testing::internal::CmpHelperSTRNE(const char * s1_expression,const char * s2_expression,const wchar_t * s1,const wchar_t * s2)
```

Комментарий исходника

```
Helper function for *_STRNE on wide strings.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821811"></a>

## testing::IsSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1692 · prototype

```
GTEST_API_ AssertionResult testing::IsSubstring(const char * needle_expr,const char * haystack_expr,const char * needle,const char * haystack)
```

Комментарий исходника

```
IsSubstring() and IsNotSubstring() are intended to be used as the
first argument to {EXPECT,ASSERT}_PRED_FORMAT2(), not by
themselves.  They check whether needle is a substring of haystack
(NULL is considered a substring of itself only), and return an
appropriate error message when they fail.

The {needle,haystack}_expr arguments are the stringified
expressions that generated the two real arguments.
```

<a id="sym-1821812"></a>

## testing::IsSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1695 · prototype

```
GTEST_API_ AssertionResult testing::IsSubstring(const char * needle_expr,const char * haystack_expr,const wchar_t * needle,const wchar_t * haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821813"></a>

## testing::IsNotSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1698 · prototype

```
GTEST_API_ AssertionResult testing::IsNotSubstring(const char * needle_expr,const char * haystack_expr,const char * needle,const char * haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821814"></a>

## testing::IsNotSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1701 · prototype

```
GTEST_API_ AssertionResult testing::IsNotSubstring(const char * needle_expr,const char * haystack_expr,const wchar_t * needle,const wchar_t * haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821815"></a>

## testing::IsSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1704 · prototype

```
GTEST_API_ AssertionResult testing::IsSubstring(const char * needle_expr,const char * haystack_expr,const::std::string & needle,const::std::string & haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821816"></a>

## testing::IsNotSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1707 · prototype

```
GTEST_API_ AssertionResult testing::IsNotSubstring(const char * needle_expr,const char * haystack_expr,const::std::string & needle,const::std::string & haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821817"></a>

## testing::IsSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1712 · prototype

```
GTEST_API_ AssertionResult testing::IsSubstring(const char * needle_expr,const char * haystack_expr,const::std::wstring & needle,const::std::wstring & haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821818"></a>

## testing::IsNotSubstring

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1715 · prototype

```
GTEST_API_ AssertionResult testing::IsNotSubstring(const char * needle_expr,const char * haystack_expr,const::std::wstring & needle,const::std::wstring & haystack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821819"></a>

## testing::internal::CmpHelperFloatingPointEQ

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1730 · function

```
AssertionResult testing::internal::CmpHelperFloatingPointEQ(const char * lhs_expression,const char * rhs_expression,RawType lhs_value,RawType rhs_value)
```

AST · строки 1730–1753

```
1734 Объявляет — const FloatingPoint<RawType> lhs(lhs_value), rhs(rhs_value);
1736 Если (lhs.AlmostEquals(rhs))
1737   Возвращает AssertionSuccess()
1740 Объявляет — ::std::stringstream lhs_ss;
1741 Операция — lhs_ss << std::setprecision(std::numeric_limits<RawType>::digits10 + 2) << lhs_value
1744 Объявляет — ::std::stringstream rhs_ss;
1745 Операция — rhs_ss << std::setprecision(std::numeric_limits<RawType>::digits10 + 2) << rhs_value
1748 Возвращает EqFailure(lhs_expression, rhs_expression, StringStreamToString(&lhs_ss), StringStreamToString(&rhs_ss), false)
```

<a id="sym-1821820"></a>

## testing::internal::DoubleNearPredFormat

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1758 · prototype

```
GTEST_API_ AssertionResult testing::internal::DoubleNearPredFormat(const char * expr1,const char * expr2,const char * abs_error_expr,double val1,double val2,double abs_error)
```

Комментарий исходника

```
Helper function for implementing ASSERT_NEAR.

INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
```

<a id="sym-1821821"></a>

## testing::internal::AssertHelper::AssertHelper

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1770 · prototype

```
testing::internal::AssertHelper::AssertHelper(TestPartResult::Type type,const char * file,int line,const char * message)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1821822"></a>

## testing::internal::AssertHelper::~AssertHelper

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1774 · prototype

```
testing::internal::AssertHelper::~AssertHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821823"></a>

## testing::internal::AssertHelper::operator =

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1778 · prototype

```
void testing::internal::AssertHelper::operator =(const Message & message) const
```

Комментарий исходника

```
Message assignment is a semantic trick to enable assertion
streaming; see the GTEST_MESSAGE_ macro below.
```

<a id="sym-1821824"></a>

## testing::internal::AssertHelper::AssertHelperData::AssertHelperData

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1786 · function

```
testing::internal::AssertHelper::AssertHelperData::AssertHelperData(TestPartResult::Type t,const char * srcfile,int line_num,const char * msg)
```

AST · строки 1786–1790

```
1790 Инициализирует — : type(t), file(srcfile), line(line_num), message(msg)
1790 Пустое тело функции.
```

<a id="sym-1821825"></a>

## testing::internal::AssertHelper::AssertHelperData::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1798 · prototype

```
testing::internal::AssertHelper::AssertHelperData::GTEST_DISALLOW_COPY_AND_ASSIGN_(AssertHelperData)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821826"></a>

## testing::internal::AssertHelper::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1803 · prototype

```
testing::internal::AssertHelper::GTEST_DISALLOW_COPY_AND_ASSIGN_(AssertHelper)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821827"></a>

## testing::internal::ColoredPrintf

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1808 · prototype

```
GTEST_API_ GTEST_ATTRIBUTE_PRINTF_ (2,3)void testing::internal::ColoredPrintf(GTestColor color,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821828"></a>

## testing::WithParamInterface::~WithParamInterface

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1852 · function

```
testing::WithParamInterface::~WithParamInterface()
```

AST · строки 1852–1852

```
1852 Пустое тело функции.
```

<a id="sym-1821829"></a>

## testing::WithParamInterface::GetParam

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1856 · function

```
const ParamType & testing::WithParamInterface::GetParam()
```

Границы Ctags · строки 1856–1861

```
1857 Операция — GTEST_CHECK_(parameter_ != nullptr) << "GetParam() can only be called inside a value-parameterized test " << "-- did you intend to write TEST_P instead of TEST_F?"
1860 Возвращает *parameter_
```

<a id="sym-1821830"></a>

## testing::WithParamInterface::SetParam

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 1866 · function

```
void testing::WithParamInterface::SetParam(const ParamType * parameter)
```

Выполняет присваивание parameter_ из parameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1866–1868

```
1867 Записывает в parameter_ значение parameter
```

<a id="sym-1821831"></a>

## testing::FloatLE

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2159 · prototype

```
GTEST_API_ AssertionResult testing::FloatLE(const char * expr1,const char * expr2,float val1,float val2)
```

Комментарий исходника

```
Asserts that val1 is less than, or almost equal to, val2.  Fails
otherwise.  In particular, it fails if either val1 or val2 is NaN.
```

<a id="sym-1821832"></a>

## testing::DoubleLE

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2161 · prototype

```
GTEST_API_ AssertionResult testing::DoubleLE(const char * expr1,const char * expr2,double val1,double val2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821833"></a>

## testing::ScopedTrace::ScopedTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2223 · function

```
testing::ScopedTrace::ScopedTrace(const char * file,int line,const T & message)
```

AST · строки 2223–2225

```
2224 Вызывает PushTrace(file, line, (Message() << message).GetString())
```

<a id="sym-1821834"></a>

## testing::ScopedTrace::ScopedTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2228 · function

```
testing::ScopedTrace::ScopedTrace(const char * file,int line,const char * message)
```

AST · строки 2228–2230

```
2229 Вызывает PushTrace(file, line, message ? message : "(null)")
```

<a id="sym-1821835"></a>

## testing::ScopedTrace::ScopedTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2232 · function

```
testing::ScopedTrace::ScopedTrace(const char * file,int line,const std::string & message)
```

Передаёт управление PushTrace с аргументами file, line, message. Сам вызов записан как отдельная инструкция.

AST · строки 2232–2234

```
2233 Вызывает PushTrace(file, line, message)
```

<a id="sym-1821836"></a>

## testing::ScopedTrace::~ScopedTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2240 · prototype

```
testing::ScopedTrace::~ScopedTrace()
```

Комментарий исходника

```
The d'tor pops the info pushed by the c'tor.

Note that the d'tor is not virtual in order to be efficient.
Don't inherit from ScopedTrace!
```

<a id="sym-1821837"></a>

## testing::ScopedTrace::PushTrace

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2243 · prototype

```
void testing::ScopedTrace::PushTrace(const char * file,int line,std::string message)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2224](symbols-1822.md#sym-1821833) · [строка 2229](symbols-1822.md#sym-1821834) · [строка 2233](symbols-1822.md#sym-1821835)

<a id="sym-1821838"></a>

## testing::ScopedTrace::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2245 · prototype

```
testing::ScopedTrace::GTEST_DISALLOW_COPY_AND_ASSIGN_(ScopedTrace)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821839"></a>

## testing::StaticAssertTypeEq

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2300 · function

```
bool testing::StaticAssertTypeEq()
```

AST · строки 2300–2304

```
2301 Операция — static_assert(std::is_same<T1, T2>::value, "type1 and type2 are not the same type");
2303 Возвращает true
```

<a id="sym-1821840"></a>

## testing::TempDir

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2374 · prototype

```
GTEST_API_ std::string testing::TempDir()
```

Комментарий исходника

```
Returns a path to temporary directory.
Tries to determine an appropriate directory for the platform.
```

<a id="sym-1821841"></a>

## testing::RegisterTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2438 · function

```
TestInfo * testing::RegisterTest(const char * test_suite_name,const char * test_name,const char * type_param,const char * value_param,const char * file,int line,Factory factory)
```

AST · строки 2438–2458

```
2441 Операция — using TestT = typename std::remove_pointer<decltype(factory())>::type;
2443 Операция — class FactoryImpl : public internal::TestFactoryBase { public: explicit FactoryImpl(Factory f) : factory_(std::move(f)) {} Test* CreateTest() override { return factory_(); } private: Factory factory_; }
2452 Возвращает internal::MakeAndRegisterTestInfo( test_suite_name, test_name, type_param, value_param, internal::CodeLocation(file, line), internal::GetTypeId<TestT>(), internal::SuiteApiResolver<TestT>::GetSetUpCaseOrSuite(file, line), internal::SuiteApiResolver<TestT>::GetTearDownCaseOrSuite(file, line), new FactoryImpl{std::move(factory)})
```

<a id="sym-1821842"></a>

## testing::RegisterTest::FactoryImpl::FactoryImpl

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2445 · function

```
testing::RegisterTest::FactoryImpl::FactoryImpl(Factory f)
```

AST · строки 2445–2445

```
2445 Инициализирует — : factory_(std::move(f))
2445 Пустое тело функции.
```

<a id="sym-1821843"></a>

## testing::RegisterTest::FactoryImpl::CreateTest

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2446 · function

```
Test * testing::RegisterTest::FactoryImpl::CreateTest()
```

Возвращает результат factory_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2446–2446

```
2446 Возвращает factory_()
```

<a id="sym-1821844"></a>

## RUN_ALL_TESTS

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2470 · prototype

```
int RUN_ALL_TESTS()
```

[Разбор связанной реализации](symbols-1822.md#sym-1821845)

Комментарий исходника

```
Use this function in main() to run all tests.  It returns 0 if all
tests are successful, or 1 otherwise.

RUN_ALL_TESTS() should be invoked after the command line has been
parsed by InitGoogleTest().

This function was formerly a macro; thus, it is in the global
namespace and has an all-caps name.
```

<a id="sym-1821845"></a>

## RUN_ALL_TESTS

Source/ThirdParty/GoogleTest/include/gtest/gtest.h, строка 2472 · function

```
int RUN_ALL_TESTS()
```

AST · строки 2472–2474

```
2473 Возвращает ::testing::UnitTest::GetInstance()->Run()
```

<a id="sym-1821846"></a>

## testing::AssertPred1Helper

Source/ThirdParty/GoogleTest/include/gtest/gtest_pred_impl.h, строка 87 · function

```
AssertionResult testing::AssertPred1Helper(const char * pred_text,const char * e1,Pred pred,const T1 & v1)
```

AST · строки 87–97

```
91 Если (pred(v1))
91   Возвращает AssertionSuccess()
93 Возвращает AssertionFailure() << pred_text << "(" << e1 << ") evaluates to false, where" << "\n" << e1 << " evaluates to " << ::testing::PrintToString(v1)
```

<a id="sym-1821847"></a>

## testing::AssertPred2Helper

Source/ThirdParty/GoogleTest/include/gtest/gtest_pred_impl.h, строка 130 · function

```
AssertionResult testing::AssertPred2Helper(const char * pred_text,const char * e1,const char * e2,Pred pred,const T1 & v1,const T2 & v2)
```

AST · строки 130–144

```
136 Если (pred(v1, v2))
136   Возвращает AssertionSuccess()
138 Возвращает AssertionFailure() << pred_text << "(" << e1 << ", " << e2 << ") evaluates to false, where" << "\n" << e1 << " evaluates to " << ::testing::PrintToString(v1) << "\n" << e2 << " evaluates to " << ::testing::PrintToString(v2)
```

<a id="sym-1821848"></a>

## testing::AssertPred3Helper

Source/ThirdParty/GoogleTest/include/gtest/gtest_pred_impl.h, строка 180 · function

```
AssertionResult testing::AssertPred3Helper(const char * pred_text,const char * e1,const char * e2,const char * e3,Pred pred,const T1 & v1,const T2 & v2,const T3 & v3)
```

AST · строки 180–197

```
188 Если (pred(v1, v2, v3))
188   Возвращает AssertionSuccess()
190 Возвращает AssertionFailure() << pred_text << "(" << e1 << ", " << e2 << ", " << e3 << ") evaluates to false, where" << "\n" << e1 << " evaluates to " << ::testing::PrintToString(v1) << "\n" << e2 << " evaluates to " << ::testing::PrintToString(v2) << "\n" << e3 << " evaluates to " << ::testing::PrintToString(v3)
```

<a id="sym-1821849"></a>

## testing::AssertPred4Helper

Source/ThirdParty/GoogleTest/include/gtest/gtest_pred_impl.h, строка 236 · function

```
AssertionResult testing::AssertPred4Helper(const char * pred_text,const char * e1,const char * e2,const char * e3,const char * e4,Pred pred,const T1 & v1,const T2 & v2,const T3 & v3,const T4 & v4)
```

AST · строки 236–256

```
246 Если (pred(v1, v2, v3, v4))
246   Возвращает AssertionSuccess()
248 Возвращает AssertionFailure() << pred_text << "(" << e1 << ", " << e2 << ", " << e3 << ", " << e4 << ") evaluates to false, where" << "\n" << e1 << " evaluates to " << ::testing::PrintToString(v1) << "\n" << e2 << " evaluates to " << ::testing::PrintToString(v2) << "\n" << e3 << " evaluates to " << ::testing::PrintToString(v3) << "\n" << e4 << " evaluates to " << ::testing::PrintToString(v4)
```

<a id="sym-1821850"></a>

## testing::AssertPred5Helper

Source/ThirdParty/GoogleTest/include/gtest/gtest_pred_impl.h, строка 298 · function

```
AssertionResult testing::AssertPred5Helper(const char * pred_text,const char * e1,const char * e2,const char * e3,const char * e4,const char * e5,Pred pred,const T1 & v1,const T2 & v2,const T3 & v3,const T4 & v4,const T5 & v5)
```

AST · строки 298–321

```
310 Если (pred(v1, v2, v3, v4, v5))
310   Возвращает AssertionSuccess()
312 Возвращает AssertionFailure() << pred_text << "(" << e1 << ", " << e2 << ", " << e3 << ", " << e4 << ", " << e5 << ") evaluates to false, where" << "\n" << e1 << " evaluates to " << ::testing::PrintToString(v1) << "\n" << e2 << " evaluates to " << ::testing::PrintToString(v2) << "\n" << e3 << " evaluates to " << ::testing::PrintToString(v3) << "\n" << e4 << " evaluates to " << ::testing::PrintToString(v4) << "\n" << e5 << " evaluates to " << ::testing::PrintToString(v5)
```

<a id="sym-1821851"></a>

## testing::internal::GTEST_DECLARE_string_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 48 · prototype

```
testing::internal::GTEST_DECLARE_string_(internal_run_death_test)
```

[Одноимённые определения макроса](macros.md#macro-602)

<a id="sym-1821852"></a>

## testing::internal::DeathTest::Create

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 83 · prototype

```
bool testing::internal::DeathTest::Create(const char * statement,Matcher<const std::string &> matcher,const char * file,int line,DeathTest ** test)
```

Комментарий исходника

```
Create returns false if there was an error determining the
appropriate action to take for the current death test; for example,
if the gtest_death_test_style flag is set to an invalid value.
The LastMessage method will return a more detailed message in that
case.  Otherwise, the DeathTest pointer pointed to by the "test"
argument is set.  If the death test should be skipped, the pointer
is set to NULL; otherwise, it is set to the address of a new concrete
DeathTest object that controls the execution of the current test.
```

<a id="sym-1821853"></a>

## testing::internal::DeathTest::DeathTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 85 · prototype

```
testing::internal::DeathTest::DeathTest()
```

Вхождение вызова · строки 85–85

```
85 В теле другой функции вызывается DeathTest(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821854"></a>

## testing::internal::DeathTest::~DeathTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 86 · function

```
testing::internal::DeathTest::~DeathTest()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1821855"></a>

## testing::internal::DeathTest::ReturnSentinel::ReturnSentinel

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 91 · function

```
testing::internal::DeathTest::ReturnSentinel::ReturnSentinel(DeathTest * test)
```

AST · строки 91–91

```
91 Инициализирует — : test_(test)
91 Пустое тело функции.
```

<a id="sym-1821856"></a>

## testing::internal::DeathTest::ReturnSentinel::~ReturnSentinel

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 92 · function

```
testing::internal::DeathTest::ReturnSentinel::~ReturnSentinel()
```

Передаёт управление test_->Abort с аргументами TEST_ENCOUNTERED_RETURN_STATEMENT. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает test_->Abort(TEST_ENCOUNTERED_RETURN_STATEMENT)
```

<a id="sym-1821857"></a>

## testing::internal::DeathTest::ReturnSentinel::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 95 · prototype

```
testing::internal::DeathTest::ReturnSentinel::GTEST_DISALLOW_COPY_AND_ASSIGN_(ReturnSentinel)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821858"></a>

## testing::internal::DeathTest::AssumeRole

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 113 · prototype

```
TestRole testing::internal::DeathTest::AssumeRole()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821859"></a>

## testing::internal::DeathTest::Wait

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 116 · prototype

```
int testing::internal::DeathTest::Wait()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821860"></a>

## testing::internal::DeathTest::Passed

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 125 · prototype

```
bool testing::internal::DeathTest::Passed(bool exit_status_ok)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821861"></a>

## testing::internal::DeathTest::Abort

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 128 · prototype

```
void testing::internal::DeathTest::Abort(AbortReason reason)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821862"></a>

## testing::internal::DeathTest::LastMessage

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 132 · prototype

```
const char * testing::internal::DeathTest::LastMessage()
```

Комментарий исходника

```
Returns a human-readable outcome message regarding the outcome of
the last death test.
```

<a id="sym-1821863"></a>

## testing::internal::DeathTest::set_last_death_test_message

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 134 · prototype

```
void testing::internal::DeathTest::set_last_death_test_message(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821864"></a>

## testing::internal::DeathTest::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 140 · prototype

```
testing::internal::DeathTest::GTEST_DISALLOW_COPY_AND_ASSIGN_(DeathTest)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821865"></a>

## testing::internal::DeathTestFactory::~DeathTestFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 148 · function

```
testing::internal::DeathTestFactory::~DeathTestFactory()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1821866"></a>

## testing::internal::DeathTestFactory::Create

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 149 · prototype

```
bool testing::internal::DeathTestFactory::Create(const char * statement,Matcher<const std::string &> matcher,const char * file,int line,DeathTest ** test)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821867"></a>

## testing::internal::DefaultDeathTestFactory::Create

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 157 · prototype

```
bool testing::internal::DefaultDeathTestFactory::Create(const char * statement,Matcher<const std::string &> matcher,const char * file,int line,DeathTest ** test)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821868"></a>

## testing::internal::ExitedUnsuccessfully

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 163 · prototype

```
GTEST_API_ bool testing::internal::ExitedUnsuccessfully(int exit_status)
```

Комментарий исходника

```
Returns true if exit_status describes a process that was terminated
by a signal, or exited normally with a nonzero exit code.
```

<a id="sym-1821869"></a>

## testing::internal::MakeDeathTestMatcher

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 168 · function

```
Matcher<const::std::string &> testing::internal::MakeDeathTestMatcher(::testing::internal::RE regex)
```

AST · строки 168–171

```
170 Возвращает ContainsRegex(regex.pattern())
```

<a id="sym-1821870"></a>

## testing::internal::MakeDeathTestMatcher

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 172 · function

```
Matcher<const::std::string &> testing::internal::MakeDeathTestMatcher(const char * regex)
```

Возвращает результат ContainsRegex с аргументами regex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает ContainsRegex(regex)
```

<a id="sym-1821871"></a>

## testing::internal::MakeDeathTestMatcher

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 175 · function

```
Matcher<const::std::string &> testing::internal::MakeDeathTestMatcher(const::std::string & regex)
```

Возвращает результат ContainsRegex с аргументами regex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает ContainsRegex(regex)
```

<a id="sym-1821872"></a>

## testing::internal::MakeDeathTestMatcher

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 182 · function

```
Matcher<const::std::string &> testing::internal::MakeDeathTestMatcher(Matcher<const::std::string &> matcher)
```

AST · строки 182–185

```
184 Возвращает matcher
```

<a id="sym-1821873"></a>

## testing::internal::InternalRunDeathTestFlag::InternalRunDeathTestFlag

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 268 · function

```
testing::internal::InternalRunDeathTestFlag::InternalRunDeathTestFlag(const std::string & a_file,int a_line,int an_index,int a_write_fd)
```

AST · строки 268–273

```
272 Инициализирует — : file_(a_file), line_(a_line), index_(an_index), write_fd_(a_write_fd)
273 Пустое тело функции.
```

<a id="sym-1821874"></a>

## testing::internal::InternalRunDeathTestFlag::~InternalRunDeathTestFlag

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 275 · function

```
testing::internal::InternalRunDeathTestFlag::~InternalRunDeathTestFlag()
```

AST · строки 275–278

```
276 Если (write_fd_ >= 0)
277   Вызывает posix::Close(write_fd_)
```

<a id="sym-1821875"></a>

## testing::internal::InternalRunDeathTestFlag::file

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 280 · function

```
const std::string & testing::internal::InternalRunDeathTestFlag::file() const
```

Границы Ctags · строки 280–280

```
280 Возвращает file_
```

<a id="sym-1821876"></a>

## testing::internal::InternalRunDeathTestFlag::line

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 281 · function

```
int testing::internal::InternalRunDeathTestFlag::line() const
```

AST · строки 281–281

```
281 Возвращает line_
```

<a id="sym-1821877"></a>

## testing::internal::InternalRunDeathTestFlag::index

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 282 · function

```
int testing::internal::InternalRunDeathTestFlag::index() const
```

AST · строки 282–282

```
282 Возвращает index_
```

<a id="sym-1821878"></a>

## testing::internal::InternalRunDeathTestFlag::write_fd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 283 · function

```
int testing::internal::InternalRunDeathTestFlag::write_fd() const
```

AST · строки 283–283

```
283 Возвращает write_fd_
```

<a id="sym-1821879"></a>

## testing::internal::InternalRunDeathTestFlag::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 291 · prototype

```
testing::internal::InternalRunDeathTestFlag::GTEST_DISALLOW_COPY_AND_ASSIGN_(InternalRunDeathTestFlag)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821880"></a>

## testing::internal::ParseInternalRunDeathTestFlag

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-death-test-internal.h, строка 297 · prototype

```
InternalRunDeathTestFlag * testing::internal::ParseInternalRunDeathTestFlag()
```

Комментарий исходника

```
Returns a newly created InternalRunDeathTestFlag object with fields
initialized from the GTEST_FLAG(internal_run_death_test) flag if
the flag is specified; otherwise returns NULL.
```

<a id="sym-1821881"></a>

## testing::internal::FilePath::FilePath

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 64 · function

```
testing::internal::FilePath::FilePath()
```

AST · строки 64–64

```
64 Инициализирует — : pathname_("")
64 Пустое тело функции.
```

<a id="sym-1821882"></a>

## testing::internal::FilePath::FilePath

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 65 · function

```
testing::internal::FilePath::FilePath(const FilePath & rhs)
```

AST · строки 65–65

```
65 Инициализирует — : pathname_(rhs.pathname_)
65 Пустое тело функции.
```

<a id="sym-1821883"></a>

## testing::internal::FilePath::FilePath

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 67 · function

```
testing::internal::FilePath::FilePath(const std::string & pathname)
```

AST · строки 67–69

```
67 Инициализирует — : pathname_(pathname)
68 Вызывает Normalize()
```

<a id="sym-1821884"></a>

## testing::internal::FilePath::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 71 · function

```
FilePath & testing::internal::FilePath::operator =(const FilePath & rhs)
```

Границы Ctags · строки 71–74

```
72 Вызывает Set(rhs)
73 Возвращает *this
```

<a id="sym-1821885"></a>

## testing::internal::FilePath::Set

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 76 · function

```
void testing::internal::FilePath::Set(const FilePath & rhs)
```

Выполняет присваивание pathname_ из rhs.pathname_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–78

```
77 Записывает в pathname_ значение rhs.pathname_
```

<a id="sym-1821886"></a>

## testing::internal::FilePath::string

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 80 · function

```
const std::string & testing::internal::FilePath::string() const
```

Границы Ctags · строки 80–80

```
80 Возвращает pathname_
```

<a id="sym-1821887"></a>

## testing::internal::FilePath::c_str

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 81 · function

```
const char * testing::internal::FilePath::c_str() const
```

Возвращает результат pathname_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает pathname_.c_str()
```

<a id="sym-1821888"></a>

## testing::internal::FilePath::GetCurrentDir

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 84 · prototype

```
FilePath testing::internal::FilePath::GetCurrentDir()
```

Комментарий исходника

```
Returns the current working directory, or "" if unsuccessful.
```

<a id="sym-1821889"></a>

## testing::internal::FilePath::MakeFileName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 90 · prototype

```
FilePath testing::internal::FilePath::MakeFileName(const FilePath & directory,const FilePath & base_name,int number,const char * extension)
```

Комментарий исходника

```
Given directory = "dir", base_name = "test", number = 0,
extension = "xml", returns "dir/test.xml". If number is greater
than zero (e.g., 12), returns "dir/test_12.xml".
On Windows platform, uses \ as the separator rather than /.
```

<a id="sym-1821890"></a>

## testing::internal::FilePath::ConcatPaths

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 98 · prototype

```
FilePath testing::internal::FilePath::ConcatPaths(const FilePath & directory,const FilePath & relative_path)
```

Комментарий исходника

```
Given directory = "dir", relative_path = "test.xml",
returns "dir/test.xml".
On Windows, uses \ as the separator rather than /.
```

<a id="sym-1821891"></a>

## testing::internal::FilePath::GenerateUniqueFileName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 109 · prototype

```
FilePath testing::internal::FilePath::GenerateUniqueFileName(const FilePath & directory,const FilePath & base_name,const char * extension)
```

Комментарий исходника

```
Returns a pathname for a file that does not currently exist. The pathname
will be directory/base_name.extension or
directory/base_name_<number>.extension if directory/base_name.extension
already exists. The number will be incremented until a pathname is found
that does not already exist.
Examples: 'dir/foo_test.xml' or 'dir/foo_test_1.xml'.
There could be a race condition if two or more processes are calling this
function at the same time -- they could both pick the same filename.
```

<a id="sym-1821892"></a>

## testing::internal::FilePath::IsEmpty

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 114 · function

```
bool testing::internal::FilePath::IsEmpty() const
```

Возвращает результат pathname_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает pathname_.empty()
```

<a id="sym-1821893"></a>

## testing::internal::FilePath::RemoveTrailingPathSeparator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 119 · prototype

```
FilePath testing::internal::FilePath::RemoveTrailingPathSeparator() const
```

Комментарий исходника

```
If input name has a trailing separator character, removes it and returns
the name, otherwise return the name string unmodified.
On Windows platform, uses \ as the separator, other platforms use /.
```

<a id="sym-1821894"></a>

## testing::internal::FilePath::RemoveDirectoryName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 127 · prototype

```
FilePath testing::internal::FilePath::RemoveDirectoryName() const
```

Комментарий исходника

```
Returns a copy of the FilePath with the directory part removed.
Example: FilePath("path/to/file").RemoveDirectoryName() returns
FilePath("file"). If there is no directory part ("just_a_file"), it returns
the FilePath unmodified. If there is no file part ("just_a_dir/") it
returns an empty FilePath ("").
On Windows platform, '\' is the path separator, otherwise it is '/'.
```

<a id="sym-1821895"></a>

## testing::internal::FilePath::RemoveFileName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 135 · prototype

```
FilePath testing::internal::FilePath::RemoveFileName() const
```

Комментарий исходника

```
RemoveFileName returns the directory path with the filename removed.
Example: FilePath("path/to/file").RemoveFileName() returns "path/to/".
If the FilePath is "a_file" or "/a_file", RemoveFileName returns
FilePath("./") or, on Windows, FilePath(".\\"). If the filepath does
not have a file, like "just/a/dir/", it returns the FilePath unmodified.
On Windows platform, '\' is the path separator, otherwise it is '/'.
```

<a id="sym-1821896"></a>

## testing::internal::FilePath::RemoveExtension

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 141 · prototype

```
FilePath testing::internal::FilePath::RemoveExtension(const char * extension) const
```

Комментарий исходника

```
Returns a copy of the FilePath with the case-insensitive extension removed.
Example: FilePath("dir/file.exe").RemoveExtension("EXE") returns
FilePath("dir/file"). If a case-insensitive extension is not
found, returns a copy of the original FilePath.
```

<a id="sym-1821897"></a>

## testing::internal::FilePath::CreateDirectoriesRecursively

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 147 · prototype

```
bool testing::internal::FilePath::CreateDirectoriesRecursively() const
```

Комментарий исходника

```
Creates directories so that path exists. Returns true if successful or if
the directories already exist; returns false if unable to create
directories for any reason. Will also return false if the FilePath does
not represent a directory (that is, it doesn't end with a path separator).
```

<a id="sym-1821898"></a>

## testing::internal::FilePath::CreateFolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 153 · prototype

```
bool testing::internal::FilePath::CreateFolder() const
```

Комментарий исходника

```
Create the directory so that path exists. Returns true if successful or
if the directory already exists; returns false if unable to create the
directory for any reason, including if the parent directory does not
exist. Not named "CreateDirectory" because that's a macro on Windows.
```

<a id="sym-1821899"></a>

## testing::internal::FilePath::FileOrDirectoryExists

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 157 · prototype

```
bool testing::internal::FilePath::FileOrDirectoryExists() const
```

Комментарий исходника

```
Returns true if FilePath describes something in the file-system,
either a file, directory, or whatever, and that something exists.
```

<a id="sym-1821900"></a>

## testing::internal::FilePath::DirectoryExists

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 161 · prototype

```
bool testing::internal::FilePath::DirectoryExists() const
```

Комментарий исходника

```
Returns true if pathname describes a directory in the file-system
that exists.
```

<a id="sym-1821901"></a>

## testing::internal::FilePath::IsDirectory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 166 · prototype

```
bool testing::internal::FilePath::IsDirectory() const
```

Комментарий исходника

```
Returns true if FilePath ends with a path separator, which indicates that
it is intended to represent a directory. Returns false otherwise.
This does NOT check that a directory (or file) actually exists.
```

<a id="sym-1821902"></a>

## testing::internal::FilePath::IsRootDirectory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 170 · prototype

```
bool testing::internal::FilePath::IsRootDirectory() const
```

Комментарий исходника

```
Returns true if pathname describes a root directory. (Windows has one
root directory per disk drive.)
```

<a id="sym-1821903"></a>

## testing::internal::FilePath::IsAbsolutePath

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 173 · prototype

```
bool testing::internal::FilePath::IsAbsolutePath() const
```

Комментарий исходника

```
Returns true if pathname describes an absolute path.
```

<a id="sym-1821904"></a>

## testing::internal::FilePath::Normalize

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 196 · prototype

```
void testing::internal::FilePath::Normalize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 68](symbols-1822.md#sym-1821883)

<a id="sym-1821905"></a>

## testing::internal::FilePath::FindLastPathSeparator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-filepath.h, строка 201 · prototype

```
const char * testing::internal::FilePath::FindLastPathSeparator() const
```

Комментарий исходника

```
Returns a pointer to the last occurence of a valid path separator in
the FilePath. On Windows, for example, both '/' and '\' are valid path
separators. Returns NULL if no path separator was found.
```

<a id="sym-1821906"></a>

## testing::PrintToString

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 97 · prototype

```
::std::string testing::PrintToString(const T & value)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821529)

<a id="sym-1821907"></a>

## testing::internal::IgnoredValue::IgnoredValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 123 · function

```
testing::internal::IgnoredValue::IgnoredValue(const T &)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1821908"></a>

## testing::internal::AppendUserMessage

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 127 · prototype

```
GTEST_API_ std::string testing::internal::AppendUserMessage(const std::string & gtest_msg,const Message & user_msg)
```

Комментарий исходника

```
Appends the user-supplied message to the Google-Test-generated message.
```

<a id="sym-1821909"></a>

## testing::internal::GoogleTestFailureException::GoogleTestFailureException

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 143 · prototype

```
testing::internal::GoogleTestFailureException::GoogleTestFailureException(const TestPartResult & failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821910"></a>

## testing::internal::edit_distance::CalculateOptimalEdits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 157 · prototype

```
GTEST_API_ std::vector<EditType> testing::internal::edit_distance::CalculateOptimalEdits(const std::vector<size_t> & left,const std::vector<size_t> & right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821911"></a>

## testing::internal::edit_distance::CalculateOptimalEdits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 161 · prototype

```
GTEST_API_ std::vector<EditType> testing::internal::edit_distance::CalculateOptimalEdits(const std::vector<std::string> & left,const std::vector<std::string> & right)
```

Комментарий исходника

```
Same as above, but the input is represented as strings.
```

<a id="sym-1821912"></a>

## testing::internal::edit_distance::CreateUnifiedDiff

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 166 · prototype

```
GTEST_API_ std::string testing::internal::edit_distance::CreateUnifiedDiff(const std::vector<std::string> & left,const std::vector<std::string> & right,size_t context=2)
```

Комментарий исходника

```
Create a diff of the input strings in Unified diff format.
```

<a id="sym-1821913"></a>

## testing::internal::DiffStrings

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 176 · prototype

```
GTEST_API_ std::string testing::internal::DiffStrings(const std::string & left,const std::string & right,size_t * total_line_count)
```

Комментарий исходника

```
Calculate the diff between 'left' and 'right' and return it in unified diff
format.
If not null, stores in 'total_line_count' the total number of lines found
in left + right.
```

<a id="sym-1821914"></a>

## testing::internal::EqFailure

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 195 · prototype

```
GTEST_API_ AssertionResult testing::internal::EqFailure(const char * expected_expression,const char * actual_expression,const std::string & expected_value,const std::string & actual_value,bool ignoring_case)
```

Комментарий исходника

```
Constructs and returns the message for an equality assertion
(e.g. ASSERT_EQ, EXPECT_STREQ, etc) failure.

The first four parameters are the expressions used in the assertion
and their values, as strings.  For example, for ASSERT_EQ(foo, bar)
where foo is 5 and bar is 6, we have:

expected_expression: "foo"
actual_expression:   "bar"
expected_value:      "5"
actual_value:        "6"

The ignoring_case parameter is true if and only if the assertion is a
*_STRCASEEQ*.  When it's true, the string " (ignoring case)" will
be inserted into the message.
```

<a id="sym-1821915"></a>

## testing::internal::GetBoolAssertionFailureMessage

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 202 · prototype

```
GTEST_API_ std::string testing::internal::GetBoolAssertionFailureMessage(const AssertionResult & assertion_result,const char * expression_text,const char * actual_predicate_value,const char * expected_predicate_value)
```

Комментарий исходника

```
Constructs a failure message for Boolean assertions such as EXPECT_TRUE.
```

<a id="sym-1821916"></a>

## testing::internal::FloatingPoint::FloatingPoint

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 286 · function

```
testing::internal::FloatingPoint::FloatingPoint(const RawType & x)
```

Выполняет присваивание u_.value_ из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–286

```
286 Записывает в u_.value_ значение x
```

<a id="sym-1821917"></a>

## testing::internal::FloatingPoint::ReinterpretBits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 293 · function

```
RawType testing::internal::FloatingPoint::ReinterpretBits(const Bits bits)
```

AST · строки 293–297

```
294 Объявляет — FloatingPoint fp(0);
295 Записывает в fp.u_.bits_ значение bits
296 Возвращает fp.u_.value_
```

<a id="sym-1821918"></a>

## testing::internal::FloatingPoint::Infinity

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 300 · function

```
RawType testing::internal::FloatingPoint::Infinity()
```

Возвращает результат ReinterpretBits с аргументами kExponentBitMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–302

```
301 Возвращает ReinterpretBits(kExponentBitMask)
```

<a id="sym-1821919"></a>

## testing::internal::FloatingPoint::Max

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 305 · prototype

```
RawType testing::internal::FloatingPoint::Max()
```

Комментарий исходника

```
Returns the maximum representable finite floating-point number.
```

<a id="sym-1821920"></a>

## testing::internal::FloatingPoint::bits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 310 · function

```
const Bits & testing::internal::FloatingPoint::bits() const
```

Границы Ctags · строки 310–310

```
310 Возвращает u_.bits_
```

<a id="sym-1821921"></a>

## testing::internal::FloatingPoint::exponent_bits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 313 · function

```
Bits testing::internal::FloatingPoint::exponent_bits() const
```

AST · строки 313–313

```
313 Возвращает kExponentBitMask & u_.bits_
```

<a id="sym-1821922"></a>

## testing::internal::FloatingPoint::fraction_bits

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 316 · function

```
Bits testing::internal::FloatingPoint::fraction_bits() const
```

AST · строки 316–316

```
316 Возвращает kFractionBitMask & u_.bits_
```

<a id="sym-1821923"></a>

## testing::internal::FloatingPoint::sign_bit

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 319 · function

```
Bits testing::internal::FloatingPoint::sign_bit() const
```

AST · строки 319–319

```
319 Возвращает kSignBitMask & u_.bits_
```

<a id="sym-1821924"></a>

## testing::internal::FloatingPoint::is_nan

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 322 · function

```
bool testing::internal::FloatingPoint::is_nan() const
```

AST · строки 322–326

```
325 Возвращает (exponent_bits() == kExponentBitMask) && (fraction_bits() != 0)
```

<a id="sym-1821925"></a>

## testing::internal::FloatingPoint::AlmostEquals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 334 · function

```
bool testing::internal::FloatingPoint::AlmostEquals(const FloatingPoint & rhs) const
```

AST · строки 334–341

```
337 Если (is_nan() || rhs.is_nan())
337   Возвращает false
339 Возвращает DistanceBetweenSignAndMagnitudeNumbers(u_.bits_, rhs.u_.bits_) <= kMaxUlps
```

<a id="sym-1821926"></a>

## testing::internal::FloatingPoint::SignAndMagnitudeToBiased

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 365 · function

```
Bits testing::internal::FloatingPoint::SignAndMagnitudeToBiased(const Bits & sam)
```

AST · строки 365–373

```
366 Если (kSignBitMask & sam)
368   Возвращает ~sam + 1
369 Иначе
371   Возвращает kSignBitMask | sam
```

<a id="sym-1821927"></a>

## testing::internal::FloatingPoint::DistanceBetweenSignAndMagnitudeNumbers

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 377 · function

```
Bits testing::internal::FloatingPoint::DistanceBetweenSignAndMagnitudeNumbers(const Bits & sam1,const Bits & sam2)
```

AST · строки 377–382

```
379 Объявляет — const Bits biased1 = SignAndMagnitudeToBiased(sam1);
380 Объявляет — const Bits biased2 = SignAndMagnitudeToBiased(sam2);
381 Возвращает (biased1 >= biased2) ? (biased1 - biased2) : (biased2 - biased1)
```

<a id="sym-1821928"></a>

## testing::internal::FloatingPoint::Max

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 390 · function

```
float testing::internal::FloatingPoint::Max()
```

AST · строки 390–390

```
390 Возвращает FLT_MAX
```

<a id="sym-1821929"></a>

## testing::internal::FloatingPoint::Max

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 392 · function

```
double testing::internal::FloatingPoint::Max()
```

AST · строки 392–392

```
392 Возвращает DBL_MAX
```

<a id="sym-1821930"></a>

## testing::internal::GetTypeId

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 423 · function

```
TypeId testing::internal::GetTypeId()
```

AST · строки 423–429

```
428 Возвращает &(TypeIdHelper<T>::dummy_)
```

<a id="sym-1821931"></a>

## testing::internal::GetTestTypeId

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 436 · prototype

```
GTEST_API_ TypeId testing::internal::GetTestTypeId()
```

Комментарий исходника

```
Returns the type ID of ::testing::Test.  Always call this instead
of GetTypeId< ::testing::Test>() to get the type ID of
::testing::Test, as the latter may give the wrong result due to a
suspected linker bug when compiling Google Test as a Mac OS X
framework.
```

<a id="sym-1821932"></a>

## testing::internal::TestFactoryBase::~TestFactoryBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 442 · function

```
testing::internal::TestFactoryBase::~TestFactoryBase()
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1821933"></a>

## testing::internal::TestFactoryBase::CreateTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 446 · prototype

```
Test * testing::internal::TestFactoryBase::CreateTest()
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1821934"></a>

## testing::internal::TestFactoryBase::TestFactoryBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 449 · function

```
testing::internal::TestFactoryBase::TestFactoryBase()
```

AST · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-1821935"></a>

## testing::internal::TestFactoryBase::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 452 · prototype

```
testing::internal::TestFactoryBase::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestFactoryBase)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821936"></a>

## testing::internal::TestFactoryImpl::CreateTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 460 · function

```
Test * testing::internal::TestFactoryImpl::CreateTest()
```

AST · строки 460–460

```
460 Возвращает new TestClass
```

<a id="sym-1821937"></a>

## testing::internal::IsHRESULTSuccess

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 469 · prototype

```
GTEST_API_ AssertionResult testing::internal::IsHRESULTSuccess(const char * expr,long hr)
```

Комментарий исходника

```
Predicate-formatters for implementing the HRESULT checking macros
{ASSERT|EXPECT}_HRESULT_{SUCCEEDED|FAILED}
We pass a long instead of HRESULT to avoid causing an
include dependency for the HRESULT type.
```

<a id="sym-1821938"></a>

## testing::internal::IsHRESULTFailure

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 471 · prototype

```
GTEST_API_ AssertionResult testing::internal::IsHRESULTFailure(const char * expr,long hr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821939"></a>

## testing::internal::CodeLocation::CodeLocation

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 481 · function

```
testing::internal::CodeLocation::CodeLocation(const std::string & a_file,int a_line)
```

AST · строки 481–482

```
482 Инициализирует — : file(a_file), line(a_line)
482 Пустое тело функции.
```

<a id="sym-1821940"></a>

## testing::internal::GetNotDefaultOrNull

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 494 · function

```
SetUpTearDownSuiteFuncType testing::internal::GetNotDefaultOrNull(SetUpTearDownSuiteFuncType a,SetUpTearDownSuiteFuncType def)
```

AST · строки 494–497

```
496 Возвращает a == def ? nullptr : a
```

<a id="sym-1821941"></a>

## testing::internal::SuiteApiResolver::GetSetUpCaseOrSuite

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 509 · function

```
SetUpTearDownSuiteFuncType testing::internal::SuiteApiResolver::GetSetUpCaseOrSuite(const char * filename,int line_num)
```

AST · строки 509–522

```
511 Объявляет — SetUpTearDownSuiteFuncType test_case_fp = GetNotDefaultOrNull(&T::SetUpTestCase, &Test::SetUpTestCase);
513 Объявляет — SetUpTearDownSuiteFuncType test_suite_fp = GetNotDefaultOrNull(&T::SetUpTestSuite, &Test::SetUpTestSuite);
516 Операция — GTEST_CHECK_(!test_case_fp || !test_suite_fp) << "Test can not provide both SetUpTestSuite and SetUpTestCase, please " "make sure there is only one present at " << filename << ":" << line_num
521 Возвращает test_case_fp != nullptr ? test_case_fp : test_suite_fp
```

<a id="sym-1821942"></a>

## testing::internal::SuiteApiResolver::GetTearDownCaseOrSuite

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 524 · function

```
SetUpTearDownSuiteFuncType testing::internal::SuiteApiResolver::GetTearDownCaseOrSuite(const char * filename,int line_num)
```

AST · строки 524–537

```
526 Объявляет — SetUpTearDownSuiteFuncType test_case_fp = GetNotDefaultOrNull(&T::TearDownTestCase, &Test::TearDownTestCase);
528 Объявляет — SetUpTearDownSuiteFuncType test_suite_fp = GetNotDefaultOrNull(&T::TearDownTestSuite, &Test::TearDownTestSuite);
531 Операция — GTEST_CHECK_(!test_case_fp || !test_suite_fp) << "Test can not provide both TearDownTestSuite and TearDownTestCase," " please make sure there is only one present at" << filename << ":" << line_num
536 Возвращает test_case_fp != nullptr ? test_case_fp : test_suite_fp
```

<a id="sym-1821943"></a>

## testing::internal::MakeAndRegisterTestInfo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 558 · prototype

```
GTEST_API_ TestInfo * testing::internal::MakeAndRegisterTestInfo(const char * test_suite_name,const char * name,const char * type_param,const char * value_param,CodeLocation code_location,TypeId fixture_class_id,SetUpTestSuiteFunc set_up_tc,TearDownTestSuiteFunc tear_down_tc,TestFactoryBase * factory)
```

Комментарий исходника

```
Creates a new TestInfo object and registers it with Google Test;
returns the created object.

Arguments:

test_suite_name:   name of the test suite
name:             name of the test
type_param        the name of the test's type parameter, or NULL if
this is not a typed or a type-parameterized test.
value_param       text representation of the test's value parameter,
or NULL if this is not a type-parameterized test.
code_location:    code location where the test is defined
fixture_class_id: ID of the test fixture class
set_up_tc:        pointer to the function that sets up the test suite
tear_down_tc:     pointer to the function that tears down the test suite
factory:          pointer to the factory that creates a test object.
The newly created TestInfo instance will assume
ownership of the factory object.
```

<a id="sym-1821944"></a>

## testing::internal::SkipPrefix

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 567 · prototype

```
GTEST_API_ bool testing::internal::SkipPrefix(const char * prefix,const char ** pstr)
```

Комментарий исходника

```
If *pstr starts with the given prefix, modifies *pstr to be right
past the prefix and returns true; otherwise leaves *pstr unchanged
and returns false.  None of pstr, *pstr, and prefix can be NULL.
```

<a id="sym-1821945"></a>

## testing::internal::TypedTestSuitePState::TypedTestSuitePState

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 577 · function

```
testing::internal::TypedTestSuitePState::TypedTestSuitePState()
```

AST · строки 577–577

```
577 Инициализирует — : registered_(false)
577 Пустое тело функции.
```

<a id="sym-1821946"></a>

## testing::internal::TypedTestSuitePState::AddTestName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 582 · function

```
bool testing::internal::TypedTestSuitePState::AddTestName(const char * file,int line,const char * case_name,const char * test_name)
```

AST · строки 582–595

```
584 Если (registered_)
585   Вызывает fprintf(stderr, "%s Test %s must be defined before " "REGISTER_TYPED_TEST_SUITE_P(%s, ...).\n", FormatFileLocation(file, line).c_str(), test_name, case_name)
589   Вызывает fflush(stderr)
590   Вызывает posix::Abort()
592 Вызывает registered_tests_.insert( ::std::make_pair(test_name, CodeLocation(file, line)))
594 Возвращает true
```

<a id="sym-1821947"></a>

## testing::internal::TypedTestSuitePState::TestExists

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 597 · function

```
bool testing::internal::TypedTestSuitePState::TestExists(const std::string & test_name) const
```

AST · строки 597–599

```
598 Возвращает registered_tests_.count(test_name) > 0
```

<a id="sym-1821948"></a>

## testing::internal::TypedTestSuitePState::GetCodeLocation

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 601 · function

```
const CodeLocation & testing::internal::TypedTestSuitePState::GetCodeLocation(const std::string & test_name) const
```

Границы Ctags · строки 601–605

```
602 Объявляет — RegisteredTestsMap::const_iterator it = registered_tests_.find(test_name);
603 Вызывает GTEST_CHECK_(it != registered_tests_.end())
604 Возвращает it->second
```

<a id="sym-1821949"></a>

## testing::internal::TypedTestSuitePState::VerifyRegisteredTestNames

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 610 · prototype

```
const char * testing::internal::TypedTestSuitePState::VerifyRegisteredTestNames(const char * file,int line,const char * registered_tests)
```

Комментарий исходника

```
Verifies that registered_tests match the test names in
defined_test_names_; returns registered_tests if successful, or
aborts the program otherwise.
```

<a id="sym-1821950"></a>

## testing::internal::GTEST_DISABLE_MSC_WARNINGS_POP_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 625 · function

```
testing::internal::GTEST_DISABLE_MSC_WARNINGS_POP_() const
```

Границы Ctags · строки 625–636

```
630 Объявляет — const char* comma = strchr(str, ',');
631 Если (comma == nullptr)
632   Возвращает nullptr
634 Цикл с условием — while (IsSpace(*(++comma)))
635 Возвращает comma
```

<a id="sym-1821951"></a>

## testing::internal::GetPrefixUntilComma

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 640 · function

```
std::string testing::internal::GetPrefixUntilComma(const char * str)
```

AST · строки 640–643

```
641 Объявляет — const char* comma = strchr(str, ',');
642 Возвращает comma == nullptr ? str : std::string(str, comma)
```

<a id="sym-1821952"></a>

## testing::internal::SplitString

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 647 · prototype

```
void testing::internal::SplitString(const::std::string & str,char delimiter,::std::vector<::std::string> * dest)
```

Комментарий исходника

```
Splits a given string on a given delimiter, populating a given
vector with the fields.
```

<a id="sym-1821953"></a>

## testing::internal::DefaultNameGenerator::GetName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 654 · function

```
std::string testing::internal::DefaultNameGenerator::GetName(int i)
```

Возвращает результат StreamableToString с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–656

```
655 Возвращает StreamableToString(i)
```

<a id="sym-1821954"></a>

## testing::internal::GenerateNamesRecursively

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 665 · function

```
void testing::internal::GenerateNamesRecursively(Types0,std::vector<std::string> *,int)
```

AST · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-1821955"></a>

## testing::internal::GenerateNamesRecursively

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 668 · function

```
void testing::internal::GenerateNamesRecursively(Types,std::vector<std::string> * result,int i)
```

AST с фрагментами · строки 668–672

```
669 Вызывает result->push_back(NameGenerator::template GetName<typename Types::Head>(i))
670 Фрагмент с неоднозначным синтаксисом — GenerateNamesRecursively<NameGenerator>(typename Types::Tail(), result, i + 1)
671 Операция — ;
```

<a id="sym-1821956"></a>

## testing::internal::GenerateNames

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 675 · function

```
std::vector<std::string> testing::internal::GenerateNames()
```

AST · строки 675–679

```
676 Объявляет — std::vector<std::string> result;
677 Вызывает GenerateNamesRecursively<NameGenerator>(Types(), &result, 0)
678 Возвращает result
```

<a id="sym-1821957"></a>

## testing::internal::TypeParameterizedTest::std::string

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 706 · prototype

```
MakeAndRegisterTestInfo ((+(prefix[0]=='\\0'?"":"/")+case_name+"/"+type_names[static_cast<size_t> (index)]).c_str (),StripTrailingSpaces (GetPrefixUntilComma (test_names)).c_str (),GetTypeName<Type> ().c_str (),nullptr,code_location,GetTypeId<FixtureClass> (),SuiteApiResolver<TestClass>::GetSetUpCaseOrSuite (code_location.file.c_str (),code_location.line),SuiteApiResolver<TestClass>::GetTearDownCaseOrSuite (code_location.file.c_str (),code_location.line),new TestFactoryImpl<TestClass>) testing::internal::TypeParameterizedTest::std::string(prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821958"></a>

## testing::internal::TypeParameterizedTest::Register

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 734 · function

```
bool testing::internal::TypeParameterizedTest::Register(const char *,const CodeLocation &,const char *,const char *,int,const std::vector<std::string> &=std::vector<std::string> ())
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 734–740

```
739 Возвращает true
```

<a id="sym-1821959"></a>

## testing::internal::TypeParameterizedTestSuite::fflush

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 762 · prototype

```
testing::internal::TypeParameterizedTestSuite::fflush(stderr)
```

Вхождение вызова · строки 762–762

```
762 В теле другой функции вызывается fflush(stderr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1821960"></a>

## testing::internal::TypeParameterizedTestSuite::posix::Abort

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 763 · prototype

```
testing::internal::TypeParameterizedTestSuite::posix::Abort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1821961"></a>

## testing::internal::TypeParameterizedTestSuite::Register

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 786 · function

```
bool testing::internal::TypeParameterizedTestSuite::Register(const char *,const CodeLocation &,const TypedTestSuitePState *,const char *,const char *,const std::vector<std::string> &=std::vector<std::string> ())
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 786–792

```
791 Возвращает true
```

<a id="sym-1821962"></a>

## testing::internal::GetCurrentOsStackTraceExceptTop

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 807 · prototype

```
GTEST_API_ std::string testing::internal::GetCurrentOsStackTraceExceptTop(UnitTest * unit_test,int skip_count)
```

Комментарий исходника

```
Returns the current OS stack trace as an std::string.

The maximum number of stack frames to be included is specified by
the gtest_stack_trace_depth flag.  The skip_count parameter
specifies the number of top frames to be skipped, which doesn't
count against the number of frames to be included.

For example, if Foo() calls Bar(), which in turn calls
GetCurrentOsStackTraceExceptTop(..., 1), Foo() will be included in
the trace but Bar() and GetCurrentOsStackTraceExceptTop() won't.
```

<a id="sym-1821963"></a>

## testing::internal::AlwaysTrue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 814 · prototype

```
GTEST_API_ bool testing::internal::AlwaysTrue()
```

Комментарий исходника

```
Always returns true.
```

<a id="sym-1821964"></a>

## testing::internal::AlwaysFalse

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 817 · function

```
bool testing::internal::AlwaysFalse()
```

AST · строки 817–817

```
817 Возвращает !AlwaysTrue()
```

<a id="sym-1821965"></a>

## testing::internal::ConstCharPtr::ConstCharPtr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 823 · function

```
testing::internal::ConstCharPtr::ConstCharPtr(const char * str)
```

AST · строки 823–823

```
823 Инициализирует — : value(str)
823 Пустое тело функции.
```

<a id="sym-1821966"></a>

## testing::internal::ConstCharPtr::operator bool

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 824 · function

```
testing::internal::ConstCharPtr::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 824–824

```
824 Возвращает true
```

<a id="sym-1821967"></a>

## testing::internal::Random::Random

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 837 · function

```
testing::internal::Random::Random(UInt32 seed)
```

AST · строки 837–837

```
837 Инициализирует — : state_(seed)
837 Пустое тело функции.
```

<a id="sym-1821968"></a>

## testing::internal::Random::Reseed

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 839 · function

```
void testing::internal::Random::Reseed(UInt32 seed)
```

Выполняет присваивание state_ из seed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 839–839

```
839 Записывает в state_ значение seed
```

<a id="sym-1821969"></a>

## testing::internal::Random::Generate

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 843 · prototype

```
UInt32 testing::internal::Random::Generate(UInt32 range)
```

Комментарий исходника

```
Generates a random number from [0, range).  Crashes if 'range' is
0 or greater than kMaxRange.
```

<a id="sym-1821970"></a>

## testing::internal::Random::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 847 · prototype

```
testing::internal::Random::GTEST_DISALLOW_COPY_AND_ASSIGN_(Random)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1821971"></a>

## testing::internal::IsContainerTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 892 · function

```
IsContainer testing::internal::IsContainerTest(int)
```

AST · строки 892–894

```
893 Возвращает 0
```

<a id="sym-1821972"></a>

## testing::internal::IsContainerTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 898 · function

```
IsNotContainer testing::internal::IsContainerTest(long)
```

AST · строки 898–898

```
898 Возвращает '\0'
```

<a id="sym-1821973"></a>

## testing::internal::IsHashTable::test

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 908 · prototype

```
char testing::internal::IsHashTable::test(typename U::hasher *,typename U::reverse_iterator *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821974"></a>

## testing::internal::IsHashTable::test

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 910 · prototype

```
int testing::internal::IsHashTable::test(typename U::hasher *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821975"></a>

## testing::internal::IsHashTable::test

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 912 · prototype

```
char testing::internal::IsHashTable::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1821976"></a>

## testing::internal::ArrayEq

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 957 · prototype

```
bool testing::internal::ArrayEq(const T * lhs,size_t size,const U * rhs)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821979)

<a id="sym-1821977"></a>

## testing::internal::ArrayEq

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 961 · function

```
bool testing::internal::ArrayEq(const T & lhs,const U & rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 961–961

```
961 Возвращает lhs == rhs
```

<a id="sym-1821978"></a>

## testing::internal::ArrayEq

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 965 · function

```
bool testing::internal::ArrayEq(const T (& lhs)[N],const U (& rhs)[N])
```

Возвращает результат internal::ArrayEq с аргументами lhs, N, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–967

```
966 Возвращает internal::ArrayEq(lhs, N, rhs)
```

<a id="sym-1821979"></a>

## testing::internal::ArrayEq

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 973 · function

```
bool testing::internal::ArrayEq(const T * lhs,size_t size,const U * rhs)
```

AST · строки 973–979

```
974 Цикл — for (size_t i = 0; i != size; i++)
975   Если (!internal::ArrayEq(lhs[i], rhs[i]))
976     Возвращает false
978 Возвращает true
```

<a id="sym-1821980"></a>

## testing::internal::ArrayAwareFind

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 984 · function

```
Iter testing::internal::ArrayAwareFind(Iter begin,Iter end,const Element & elem)
```

AST · строки 984–990

```
985 Цикл — for (Iter it = begin; it != end; ++it)
986   Если (internal::ArrayEq(*it, elem))
987     Возвращает it
989 Возвращает end
```

<a id="sym-1821981"></a>

## testing::internal::CopyArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 997 · prototype

```
void testing::internal::CopyArray(const T * from,size_t size,U * to)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821984)

<a id="sym-1821982"></a>

## testing::internal::CopyArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1001 · function

```
void testing::internal::CopyArray(const T & from,U * to)
```

AST · строки 1001–1001

```
1001 Записывает в *to значение from
```

<a id="sym-1821983"></a>

## testing::internal::CopyArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1005 · function

```
void testing::internal::CopyArray(const T (& from)[N],U (* to)[N])
```

Передаёт управление internal::CopyArray с аргументами from, N, *to. Сам вызов записан как отдельная инструкция.

AST · строки 1005–1007

```
1006 Вызывает internal::CopyArray(from, N, *to)
```

<a id="sym-1821984"></a>

## testing::internal::CopyArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1013 · function

```
void testing::internal::CopyArray(const T * from,size_t size,U * to)
```

AST · строки 1013–1017

```
1014 Цикл — for (size_t i = 0; i != size; i++)
1015   Вызывает internal::CopyArray(from[i], to + i)
```

<a id="sym-1821985"></a>

## testing::internal::NativeArray::NativeArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1043 · function

```
testing::internal::NativeArray::NativeArray(const Element * array,size_t count,RelationToSourceReference)
```

Передаёт управление InitRef с аргументами array, count. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1045

```
1044 Вызывает InitRef(array, count)
```

<a id="sym-1821986"></a>

## testing::internal::NativeArray::NativeArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1048 · function

```
testing::internal::NativeArray::NativeArray(const Element * array,size_t count,RelationToSourceCopy)
```

Передаёт управление InitCopy с аргументами array, count. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1050

```
1049 Вызывает InitCopy(array, count)
```

<a id="sym-1821987"></a>

## testing::internal::NativeArray::NativeArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1053 · function

```
testing::internal::NativeArray::NativeArray(const NativeArray & rhs)
```

AST с фрагментами · строки 1053–1055

```
1054 Вызывает (this->*rhs.clone_)(rhs.array_, rhs.size_)
```

<a id="sym-1821988"></a>

## testing::internal::NativeArray::~NativeArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1057 · function

```
testing::internal::NativeArray::~NativeArray()
```

AST · строки 1057–1060

```
1058 Если (clone_ != &NativeArray::InitRef)
1059   Операция — delete[] array_
```

<a id="sym-1821989"></a>

## testing::internal::NativeArray::size

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1063 · function

```
size_t testing::internal::NativeArray::size() const
```

AST · строки 1063–1063

```
1063 Возвращает size_
```

<a id="sym-1821990"></a>

## testing::internal::NativeArray::begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1064 · function

```
const_iterator testing::internal::NativeArray::begin() const
```

AST · строки 1064–1064

```
1064 Возвращает array_
```

<a id="sym-1821991"></a>

## testing::internal::NativeArray::end

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1065 · function

```
const_iterator testing::internal::NativeArray::end() const
```

AST · строки 1065–1065

```
1065 Возвращает array_ + size_
```

<a id="sym-1821992"></a>

## testing::internal::NativeArray::operator ==

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1066 · function

```
bool testing::internal::NativeArray::operator ==(const NativeArray & rhs) const
```

AST · строки 1066–1069

```
1067 Возвращает size() == rhs.size() && ArrayEq(begin(), size(), rhs.begin())
```

<a id="sym-1821993"></a>

## testing::internal::NativeArray::InitCopy

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1077 · function

```
void testing::internal::NativeArray::InitCopy(const Element * array,size_t a_size)
```

AST · строки 1077–1083

```
1078 Объявляет — Element* const copy = new Element[a_size];
1079 Вызывает CopyArray(array, a_size, copy)
1080 Записывает в array_ значение copy
1081 Записывает в size_ значение a_size
1082 Записывает в clone_ значение &NativeArray::InitCopy
```

<a id="sym-1821994"></a>

## testing::internal::NativeArray::InitRef

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1086 · function

```
void testing::internal::NativeArray::InitRef(const Element * array,size_t a_size)
```

AST · строки 1086–1090

```
1087 Записывает в array_ значение array
1088 Записывает в size_ значение a_size
1089 Записывает в clone_ значение &NativeArray::InitRef
```

<a id="sym-1821995"></a>

## testing::internal::NativeArray::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1096 · prototype

```
testing::internal::NativeArray::GTEST_DISALLOW_ASSIGN_(NativeArray)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1821996"></a>

## testing::internal::FlatTupleElemBase::FlatTupleElemBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1158 · prototype

```
testing::internal::FlatTupleElemBase::FlatTupleElemBase()
```

Явное объявление · строки 1158–1158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1821997"></a>

## testing::internal::FlatTupleElemBase::FlatTupleElemBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1159 · function

```
testing::internal::FlatTupleElemBase::FlatTupleElemBase(value_type t)
```

AST · строки 1159–1159

```
1159 Инициализирует — : value(std::move(t))
1159 Пустое тело функции.
```

<a id="sym-1821998"></a>

## testing::internal::FlatTupleBase::FlatTupleBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1170 · prototype

```
testing::internal::FlatTupleBase::FlatTupleBase()
```

Явное объявление · строки 1170–1170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1821999"></a>

## testing::internal::FlatTupleBase::FlatTupleBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1171 · function

```
testing::internal::FlatTupleBase::FlatTupleBase(T...t)
```

AST · строки 1171–1172

```
1172 Инициализирует — : FlatTupleElemBase<FlatTuple<T...>, Idx>(std::move(t))...
1172 Пустое тело функции.
```

<a id="sym-1822000"></a>

## testing::internal::FlatTuple::FlatTuple

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1191 · prototype

```
testing::internal::FlatTuple::FlatTuple()
```

Явное объявление · строки 1191–1191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

