# Записи 2066001–2067000

[По модулям](README.md) · [Предыдущий том](symbols-2066.md) · [Следующий том](symbols-2068.md)

<a id="sym-2066001"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 41 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(WithId && that)
```

AST · строки 41–41

```
41 Инициализирует — : id_(that.id_)
41 Записывает в that.id_ значение 0
```

<a id="sym-2066002"></a>

## absl::container_internal::hash_testing_internal::WithId::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 42 · function

```
WithId & absl::container_internal::hash_testing_internal::WithId::operator =(const WithId & that)
```

Границы Ctags · строки 42–45

```
43 Записывает в id_ значение that.id_
44 Возвращает *this
```

<a id="sym-2066003"></a>

## absl::container_internal::hash_testing_internal::WithId::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 46 · function

```
WithId & absl::container_internal::hash_testing_internal::WithId::operator =(WithId && that)
```

Границы Ctags · строки 46–50

```
47 Записывает в id_ значение that.id_
48 Записывает в that.id_ значение 0
49 Возвращает *this
```

<a id="sym-2066004"></a>

## absl::container_internal::hash_testing_internal::WithId::id

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 52 · function

```
size_t absl::container_internal::hash_testing_internal::WithId::id() const
```

AST · строки 52–52

```
52 Возвращает id_
```

<a id="sym-2066005"></a>

## absl::container_internal::hash_testing_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 54 · function

```
bool absl::container_internal::hash_testing_internal::operator ==(const WithId & a,const WithId & b)
```

Результат определяет оператор == для левого операнда a.id_ и правого операнда b.id_.

AST · строки 54–56

```
55 Возвращает a.id_ == b.id_
```

<a id="sym-2066006"></a>

## absl::container_internal::hash_testing_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 57 · function

```
bool absl::container_internal::hash_testing_internal::operator !=(const WithId & a,const WithId & b)
```

AST · строки 57–57

```
57 Возвращает !(a == b)
```

<a id="sym-2066007"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 60 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(size_t id)
```

AST · строки 60–60

```
60 Инициализирует — : id_(id)
60 Пустое тело функции.
```

<a id="sym-2066008"></a>

## absl::container_internal::hash_testing_internal::WithId::next_id

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 66 · function

```
size_t absl::container_internal::hash_testing_internal::WithId::next_id()
```

AST · строки 66–70

```
68 Объявляет — static size_t gId = 1;
69 Возвращает gId++
```

<a id="sym-2066009"></a>

## absl::container_internal::NonStandardLayout::NonStandardLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 76 · function

```
absl::container_internal::NonStandardLayout::NonStandardLayout()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2066010"></a>

## absl::container_internal::NonStandardLayout::NonStandardLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 77 · function

```
absl::container_internal::NonStandardLayout::NonStandardLayout(std::string s)
```

AST · строки 77–77

```
77 Инициализирует — : value(std::move(s))
77 Пустое тело функции.
```

<a id="sym-2066011"></a>

## absl::container_internal::NonStandardLayout::~NonStandardLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 78 · function

```
absl::container_internal::NonStandardLayout::~NonStandardLayout()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-2066012"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 80 · function

```
bool absl::container_internal::operator ==(const NonStandardLayout & a,const NonStandardLayout & b)
```

Результат определяет оператор == для левого операнда a.value и правого операнда b.value.

AST · строки 80–83

```
82 Возвращает a.value == b.value
```

<a id="sym-2066013"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 84 · function

```
bool absl::container_internal::operator !=(const NonStandardLayout & a,const NonStandardLayout & b)
```

Результат определяет оператор != для левого операнда a.value и правого операнда b.value.

AST · строки 84–87

```
86 Возвращает a.value != b.value
```

<a id="sym-2066014"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 90 · function

```
H absl::container_internal::AbslHashValue(H h,const NonStandardLayout & v)
```

AST · строки 90–92

```
91 Возвращает H::combine(std::move(h), v.value)
```

<a id="sym-2066015"></a>

## absl::container_internal::StatefulTestingHash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 101 · function

```
size_t absl::container_internal::StatefulTestingHash::operator ()(const T & t) const
```

AST · строки 101–103

```
102 Возвращает absl::Hash<T>{}(t)
```

<a id="sym-2066016"></a>

## absl::container_internal::StatefulTestingEqual::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 110 · function

```
bool absl::container_internal::StatefulTestingEqual::operator ()(const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 110–112

```
111 Возвращает t == u
```

<a id="sym-2066017"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 122 · function

```
absl::container_internal::Alloc::Alloc(size_t id=0)
```

AST · строки 122–122

```
122 Инициализирует — : id_(id)
122 Пустое тело функции.
```

<a id="sym-2066018"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 124 · prototype

```
absl::container_internal::Alloc::Alloc(const Alloc &)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066019"></a>

## absl::container_internal::Alloc::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 125 · prototype

```
Alloc & absl::container_internal::Alloc::operator =(const Alloc &)
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066020"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 128 · function

```
absl::container_internal::Alloc::Alloc(const Alloc<U> & that)
```

AST · строки 128–128

```
128 Инициализирует — : std::allocator<T>(that), id_(that.id())
128 Пустое тело функции.
```

<a id="sym-2066021"></a>

## absl::container_internal::Alloc::id

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 135 · function

```
size_t absl::container_internal::Alloc::id() const
```

AST · строки 135–135

```
135 Возвращает id_
```

<a id="sym-2066022"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 137 · function

```
bool absl::container_internal::operator ==(const Alloc & a,const Alloc & b)
```

Результат определяет оператор == для левого операнда a.id_ и правого операнда b.id_.

AST · строки 137–139

```
138 Возвращает a.id_ == b.id_
```

<a id="sym-2066023"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 140 · function

```
bool absl::container_internal::operator !=(const Alloc & a,const Alloc & b)
```

AST · строки 140–140

```
140 Возвращает !(a == b)
```

<a id="sym-2066024"></a>

## absl::container_internal::items

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 147 · function

```
std::vector<std::pair<typename Map::key_type,typename Map::mapped_type>> absl::container_internal::items(const Map & m)
```

AST · строки 147–154

```
149 Объявляет — using std::get;
150 Объявляет — std::vector<std::pair<typename Map::key_type, typename Map::mapped_type>> res;
151 Вызывает res.reserve(m.size())
152 Перебор — for (const auto& v : m)
152   Вызывает res.emplace_back(get<0>(v), get<1>(v))
153 Возвращает res
```

<a id="sym-2066025"></a>

## absl::container_internal::keys

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 157 · function

```
std::vector<typename std::decay<typename Set::key_type>::type> absl::container_internal::keys(const Set & s)
```

AST · строки 157–163

```
159 Объявляет — std::vector<typename std::decay<typename Set::key_type>::type> res;
160 Вызывает res.reserve(s.size())
161 Перебор — for (const auto& v : s)
161   Вызывает res.emplace_back(v)
162 Возвращает res
```

<a id="sym-2066026"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 44 · function

```
key_type & absl::container_internal::hash_policy_traits::ReturnKey::Impl(Key && k,int)
```

Границы Ctags · строки 44–47

```
45 Возвращает *std::launder( const_cast<key_type*>(std::addressof(std::forward<Key>(k))))
```

<a id="sym-2066027"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 51 · function

```
Key absl::container_internal::hash_policy_traits::ReturnKey::Impl(Key && k,char)
```

AST · строки 51–53

```
52 Возвращает std::forward<Key>(k)
```

<a id="sym-2066028"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 59 · function

```
decltype(Impl (std::forward<Key> (k),0)) absl::container_internal::hash_policy_traits::ReturnKey::operator ()(Key && k,const Args &...) const
```

AST · строки 59–62

```
61 Возвращает Impl(std::forward<Key>(k), 0)
```

<a id="sym-2066029"></a>

## absl::container_internal::hash_policy_traits::space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 98 · function

```
size_t absl::container_internal::hash_policy_traits::space_used(const slot_type * slot)
```

Возвращает результат P::space_used с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает P::space_used(slot)
```

<a id="sym-2066030"></a>

## absl::container_internal::hash_policy_traits::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 132 · function

```
decltype(P::apply (std::forward<F> (f),std::forward<Ts> (ts)...)) absl::container_internal::hash_policy_traits::apply(F && f,Ts &&...ts)
```

AST · строки 132–135

```
134 Возвращает P::apply(std::forward<F>(f), std::forward<Ts>(ts)...)
```

<a id="sym-2066031"></a>

## absl::container_internal::hash_policy_traits::mutable_key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 140 · function

```
decltype(P::apply (ReturnKey (),hash_policy_traits::element (slot))) absl::container_internal::hash_policy_traits::mutable_key(slot_type * slot)
```

AST · строки 140–143

```
142 Возвращает P::apply(ReturnKey(), hash_policy_traits::element(slot))
```

<a id="sym-2066032"></a>

## absl::container_internal::hash_policy_traits::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 148 · function

```
decltype(P::value (elem)) absl::container_internal::hash_policy_traits::value(T * elem)
```

Возвращает результат P::value с аргументами elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает P::value(elem)
```

<a id="sym-2066033"></a>

## absl::container_internal::hash_policy_traits::get_hash_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 155 · function

```
HashSlotFn absl::container_internal::hash_policy_traits::get_hash_slot_fn()
```

AST · строки 155–169

```
158 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
159   Операция — #pragma GCC diagnostic push
161   Операция — #pragma GCC diagnostic ignored "-Waddress"
163 Возвращает Policy::template get_hash_slot_fn<Hash>() == nullptr ? &hash_slot_fn_non_type_erased<Hash> : Policy::template get_hash_slot_fn<Hash>()
166 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
167   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2066034"></a>

## absl::container_internal::hash_policy_traits::soo_enabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 172 · function

```
bool absl::container_internal::hash_policy_traits::soo_enabled()
```

Возвращает результат soo_enabled_impl с аргументами Rank1{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает soo_enabled_impl(Rank1{})
```

<a id="sym-2066035"></a>

## absl::container_internal::hash_policy_traits::HashElement::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 178 · function

```
size_t absl::container_internal::hash_policy_traits::HashElement::operator ()(const K & key,Args &&...) const
```

Возвращает результат h с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает h(key)
```

<a id="sym-2066036"></a>

## absl::container_internal::hash_policy_traits::hash_slot_fn_non_type_erased

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 185 · function

```
size_t absl::container_internal::hash_policy_traits::hash_slot_fn_non_type_erased(const void * hash_fn,void * slot)
```

AST · строки 185–188

```
186 Возвращает Policy::apply(HashElement<Hash>{*static_cast<const Hash*>(hash_fn)}, Policy::element(static_cast<slot_type*>(slot)))
```

<a id="sym-2066037"></a>

## absl::container_internal::hash_policy_traits::soo_enabled_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 196 · function

```
decltype(P::soo_enabled ()) absl::container_internal::hash_policy_traits::soo_enabled_impl(Rank1)
```

Возвращает результат P::soo_enabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает P::soo_enabled()
```

<a id="sym-2066038"></a>

## absl::container_internal::hash_policy_traits::soo_enabled_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_traits.h, строка 200 · function

```
bool absl::container_internal::hash_policy_traits::soo_enabled_impl(Rank0)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-2066039"></a>

## absl::container_internal::GetHashtableDebugNumProbes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug.h, строка 49 · function

```
size_t absl::container_internal::GetHashtableDebugNumProbes(const C & c,const typename C::key_type & key)
```

AST · строки 49–53

```
51 Возвращает absl::container_internal::hashtable_debug_internal:: HashtableDebugAccess<C>::GetNumProbes(c, key)
```

<a id="sym-2066040"></a>

## absl::container_internal::GetHashtableDebugNumProbesHistogram

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug.h, строка 58 · function

```
std::vector<size_t> absl::container_internal::GetHashtableDebugNumProbesHistogram(const C & container)
```

AST · строки 58–68

```
59 Объявляет — std::vector<size_t> v;
60 Цикл — for (auto it = container.begin(); it != container.end(); ++it)
61   Объявляет — size_t num_probes = GetHashtableDebugNumProbes( container, absl::container_internal::hashtable_debug_internal::GetKey<C>(*it, 0));
64   Вызывает v.resize((std::max)(v.size(), num_probes + 1))
65   Операция — v[num_probes]++
67 Возвращает v
```

<a id="sym-2066041"></a>

## absl::container_internal::GetHashtableDebugProbeSummary

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug.h, строка 79 · function

```
HashtableDebugProbeSummary absl::container_internal::GetHashtableDebugProbeSummary(const C & container)
```

AST · строки 79–88

```
80 Объявляет — auto probes = GetHashtableDebugNumProbesHistogram(container);
81 Объявляет — HashtableDebugProbeSummary summary = {};
82 Цикл — for (size_t i = 0; i < probes.size(); ++i)
83   Обновляет summary.total_elements операцией += с probes[i]
84   Обновляет summary.total_num_probes операцией += с probes[i] * i
86 Записывает в summary.mean значение 1.0 * summary.total_num_probes / summary.total_elements
87 Возвращает summary
```

<a id="sym-2066042"></a>

## absl::container_internal::AllocatedByteSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug.h, строка 93 · function

```
size_t absl::container_internal::AllocatedByteSize(const C & c)
```

AST · строки 93–96

```
94 Возвращает absl::container_internal::hashtable_debug_internal:: HashtableDebugAccess<C>::AllocatedByteSize(c)
```

<a id="sym-2066043"></a>

## absl::container_internal::hashtable_debug_internal::GetKey

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug_hooks.h, строка 36 · function

```
decltype(get<0> (pair)) absl::container_internal::hashtable_debug_internal::GetKey(const typename T::value_type & pair,int)
```

AST · строки 36–38

```
37 Возвращает get<0>(pair)
```

<a id="sym-2066044"></a>

## absl::container_internal::hashtable_debug_internal::GetKey

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug_hooks.h, строка 42 · function

```
const typename T::key_type & absl::container_internal::hashtable_debug_internal::GetKey(const typename T::key_type & key,char)
```

Границы Ctags · строки 42–44

```
43 Возвращает key
```

<a id="sym-2066045"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtable_debug_hooks.h, строка 58 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes(const Container & c,const typename Container::key_type & key)
```

AST · строки 58–67

```
60 Если (!c.bucket_count())
60   Возвращает {}
61 Объявляет — size_t num_probes = 0;
62 Объявляет — size_t bucket = c.bucket(key);
63 Цикл — for (auto it = c.begin(bucket), e = c.end(bucket);; ++it, ++num_probes)
64   Если (it == e)
64     Возвращает num_probes
65   Если (c.key_eq()(key, GetKey<Container>(*it, 0)))
65     Возвращает num_probes
```

<a id="sym-2066046"></a>

## absl::container_internal::HashtablezInfo::HashtablezInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 68 · prototype

```
absl::container_internal::HashtablezInfo::HashtablezInfo()
```

Комментарий исходника

```
Constructs the object but does not fill in any fields.
```

<a id="sym-2066047"></a>

## absl::container_internal::HashtablezInfo::~HashtablezInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 69 · prototype

```
absl::container_internal::HashtablezInfo::~HashtablezInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2066048"></a>

## absl::container_internal::HashtablezInfo::HashtablezInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 70 · prototype

```
absl::container_internal::HashtablezInfo::HashtablezInfo(const HashtablezInfo &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2066049"></a>

## absl::container_internal::HashtablezInfo::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 71 · prototype

```
HashtablezInfo & absl::container_internal::HashtablezInfo::operator =(const HashtablezInfo &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2066050"></a>

## absl::container_internal::HashtablezInfo::PrepareForSampling

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 75 · prototype

```
void absl::container_internal::HashtablezInfo::PrepareForSampling(int64_t stride,size_t inline_element_size_value,size_t key_size,size_t value_size,uint16_t soo_capacity_value)
```

Комментарий исходника

```
Puts the object into a clean state, fills in the logically `const` members,
blocking for any readers that are currently sampling the object.
```

<a id="sym-2066051"></a>

## absl::container_internal::RecordRehashSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 112 · prototype

```
void absl::container_internal::RecordRehashSlow(HashtablezInfo * info,size_t total_probe_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066052"></a>

## absl::container_internal::RecordReservationSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 114 · prototype

```
void absl::container_internal::RecordReservationSlow(HashtablezInfo * info,size_t target_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066053"></a>

## absl::container_internal::RecordClearedReservationSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 116 · prototype

```
void absl::container_internal::RecordClearedReservationSlow(HashtablezInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066054"></a>

## absl::container_internal::RecordStorageChangedSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 118 · prototype

```
void absl::container_internal::RecordStorageChangedSlow(HashtablezInfo * info,size_t size,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066055"></a>

## absl::container_internal::RecordInsertSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 121 · prototype

```
void absl::container_internal::RecordInsertSlow(HashtablezInfo * info,size_t hash,size_t distance_from_desired)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066056"></a>

## absl::container_internal::RecordEraseSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 124 · prototype

```
void absl::container_internal::RecordEraseSlow(HashtablezInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066057"></a>

## absl::container_internal::SampleSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 133 · prototype

```
HashtablezInfo * absl::container_internal::SampleSlow(SamplingState & next_sample,size_t inline_element_size,size_t key_size,size_t value_size,uint16_t soo_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066058"></a>

## absl::container_internal::UnsampleSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 136 · prototype

```
void absl::container_internal::UnsampleSlow(HashtablezInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066059"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 145 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle()
```

AST · строки 145–145

```
145 Инициализирует — : info_(nullptr)
145 Пустое тело функции.
```

<a id="sym-2066060"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 146 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(HashtablezInfo * info)
```

AST · строки 146–146

```
146 Инициализирует — : info_(info)
146 Пустое тело функции.
```

<a id="sym-2066061"></a>

## absl::container_internal::HashtablezInfoHandle::Unregister

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 150 · function

```
void absl::container_internal::HashtablezInfoHandle::Unregister()
```

AST · строки 150–153

```
151 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
151   Завершает вызов без значения
152 Вызывает UnsampleSlow(info_)
```

<a id="sym-2066062"></a>

## absl::container_internal::HashtablezInfoHandle::IsSampled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 155 · function

```
bool absl::container_internal::HashtablezInfoHandle::IsSampled() const
```

Возвращает результат ABSL_PREDICT_FALSE с аргументами info_ != nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает ABSL_PREDICT_FALSE(info_ != nullptr)
```

<a id="sym-2066063"></a>

## absl::container_internal::HashtablezInfoHandle::RecordStorageChanged

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 157 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordStorageChanged(size_t size,size_t capacity)
```

AST · строки 157–160

```
158 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
158   Завершает вызов без значения
159 Вызывает RecordStorageChangedSlow(info_, size, capacity)
```

<a id="sym-2066064"></a>

## absl::container_internal::HashtablezInfoHandle::RecordRehash

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 162 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordRehash(size_t total_probe_length)
```

AST · строки 162–165

```
163 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
163   Завершает вызов без значения
164 Вызывает RecordRehashSlow(info_, total_probe_length)
```

<a id="sym-2066065"></a>

## absl::container_internal::HashtablezInfoHandle::RecordReservation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 167 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordReservation(size_t target_capacity)
```

AST · строки 167–170

```
168 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
168   Завершает вызов без значения
169 Вызывает RecordReservationSlow(info_, target_capacity)
```

<a id="sym-2066066"></a>

## absl::container_internal::HashtablezInfoHandle::RecordClearedReservation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 172 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordClearedReservation()
```

AST · строки 172–175

```
173 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
173   Завершает вызов без значения
174 Вызывает RecordClearedReservationSlow(info_)
```

<a id="sym-2066067"></a>

## absl::container_internal::HashtablezInfoHandle::RecordInsert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 177 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordInsert(size_t hash,size_t distance_from_desired)
```

AST · строки 177–180

```
178 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
178   Завершает вызов без значения
179 Вызывает RecordInsertSlow(info_, hash, distance_from_desired)
```

<a id="sym-2066068"></a>

## absl::container_internal::HashtablezInfoHandle::RecordErase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 182 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordErase()
```

AST · строки 182–185

```
183 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
183   Завершает вызов без значения
184 Вызывает RecordEraseSlow(info_)
```

<a id="sym-2066069"></a>

## absl::container_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 187 · function

```
void absl::container_internal::swap(HashtablezInfoHandle & lhs,HashtablezInfoHandle & rhs)
```

Передаёт управление std::swap с аргументами lhs.info_, rhs.info_. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает std::swap(lhs.info_, rhs.info_)
```

<a id="sym-2066070"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 201 · prototype

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle()
```

[Разбор связанной реализации](symbols-2067.md#sym-2066059)

<a id="sym-2066071"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 202 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(std::nullptr_t)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-2066072"></a>

## absl::container_internal::HashtablezInfoHandle::Unregister

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 204 · function

```
void absl::container_internal::HashtablezInfoHandle::Unregister()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-2066073"></a>

## absl::container_internal::HashtablezInfoHandle::IsSampled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 205 · function

```
bool absl::container_internal::HashtablezInfoHandle::IsSampled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–205

```
205 Возвращает false
```

<a id="sym-2066074"></a>

## absl::container_internal::HashtablezInfoHandle::RecordStorageChanged

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 206 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordStorageChanged(size_t,size_t)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-2066075"></a>

## absl::container_internal::HashtablezInfoHandle::RecordRehash

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 207 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordRehash(size_t)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-2066076"></a>

## absl::container_internal::HashtablezInfoHandle::RecordReservation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 208 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordReservation(size_t)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-2066077"></a>

## absl::container_internal::HashtablezInfoHandle::RecordClearedReservation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 209 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordClearedReservation()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-2066078"></a>

## absl::container_internal::HashtablezInfoHandle::RecordInsert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 210 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordInsert(size_t,size_t)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-2066079"></a>

## absl::container_internal::HashtablezInfoHandle::RecordErase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 211 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordErase()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-2066080"></a>

## absl::container_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 213 · function

```
void absl::container_internal::swap(HashtablezInfoHandle &,HashtablezInfoHandle &)
```

AST · строки 213–214

```
214 Пустое тело функции.
```

<a id="sym-2066081"></a>

## absl::container_internal::Sample

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 223 · function

```
HashtablezInfoHandle absl::container_internal::Sample(ABSL_ATTRIBUTE_UNUSED size_t inline_element_size,ABSL_ATTRIBUTE_UNUSED size_t key_size,ABSL_ATTRIBUTE_UNUSED size_t value_size,ABSL_ATTRIBUTE_UNUSED uint16_t soo_capacity)
```

AST · строки 223–238

```
228 Ветка препроцессора — #if defined(ABSL_INTERNAL_HASHTABLEZ_SAMPLE)
229   Если (ABSL_PREDICT_TRUE(--global_next_sample.next_sample > 0))
230     Возвращает HashtablezInfoHandle(nullptr)
232   Возвращает HashtablezInfoHandle(SampleSlow(global_next_sample, inline_element_size, key_size, value_size, soo_capacity))
235   Ветка препроцессора — #else
236     Возвращает HashtablezInfoHandle(nullptr)
```

<a id="sym-2066082"></a>

## absl::container_internal::GlobalHashtablezSampler

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 244 · prototype

```
HashtablezSampler & absl::container_internal::GlobalHashtablezSampler()
```

Комментарий исходника

```
Returns a global Sampler.
```

<a id="sym-2066083"></a>

## absl::container_internal::SetHashtablezConfigListener

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 247 · prototype

```
void absl::container_internal::SetHashtablezConfigListener(HashtablezConfigListener l)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066084"></a>

## absl::container_internal::IsHashtablezEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 250 · prototype

```
bool absl::container_internal::IsHashtablezEnabled()
```

Комментарий исходника

```
Enables or disables sampling for Swiss tables.
```

<a id="sym-2066085"></a>

## absl::container_internal::SetHashtablezEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 251 · prototype

```
void absl::container_internal::SetHashtablezEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066086"></a>

## absl::container_internal::SetHashtablezEnabledInternal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 252 · prototype

```
void absl::container_internal::SetHashtablezEnabledInternal(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066087"></a>

## absl::container_internal::GetHashtablezSampleParameter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 255 · prototype

```
int32_t absl::container_internal::GetHashtablezSampleParameter()
```

Комментарий исходника

```
Sets the rate at which Swiss tables will be sampled.
```

<a id="sym-2066088"></a>

## absl::container_internal::SetHashtablezSampleParameter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 256 · prototype

```
void absl::container_internal::SetHashtablezSampleParameter(int32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066089"></a>

## absl::container_internal::SetHashtablezSampleParameterInternal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 257 · prototype

```
void absl::container_internal::SetHashtablezSampleParameterInternal(int32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066090"></a>

## absl::container_internal::GetHashtablezMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 260 · prototype

```
size_t absl::container_internal::GetHashtablezMaxSamples()
```

Комментарий исходника

```
Sets a soft max for the number of samples that will be kept.
```

<a id="sym-2066091"></a>

## absl::container_internal::SetHashtablezMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 261 · prototype

```
void absl::container_internal::SetHashtablezMaxSamples(size_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066092"></a>

## absl::container_internal::SetHashtablezMaxSamplesInternal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 262 · prototype

```
void absl::container_internal::SetHashtablezMaxSamplesInternal(size_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066093"></a>

## absl::container_internal::ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hashtablez_sampler.h, строка 269 · prototype

```
bool absl::container_internal::ABSL_INTERNAL_C_SYMBOL(AbslContainerInternalSampleEverything)
```

[Одноимённые определения макроса](macros.md#macro-9)

Комментарий исходника

```
Configuration override.
This allows process-wide sampling without depending on order of
initialization of static storage duration objects.
The definition of this constant is weak, which allows us to inject a
different value for it at link time.
```

<a id="sym-2066094"></a>

## absl::inlined_vector_internal::DestroyAdapter::DestroyElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 92 · function

```
void absl::inlined_vector_internal::DestroyAdapter::DestroyElements(A & allocator,Pointer<A> destroy_first,SizeType<A> destroy_size)
```

AST · строки 92–98

```
94 Цикл — for (SizeType<A> i = destroy_size; i != 0;)
95   Операция — --i
96   Вызывает AllocatorTraits<A>::destroy(allocator, destroy_first + i)
```

<a id="sym-2066095"></a>

## absl::inlined_vector_internal::DestroyAdapter::DestroyElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 103 · function

```
void absl::inlined_vector_internal::DestroyAdapter::DestroyElements(A & allocator,Pointer<A> destroy_first,SizeType<A> destroy_size)
```

AST · строки 103–108

```
105 Вызывает static_cast<void>(allocator)
106 Вызывает static_cast<void>(destroy_first)
107 Вызывает static_cast<void>(destroy_size)
```

<a id="sym-2066096"></a>

## absl::inlined_vector_internal::MallocAdapter::Allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 121 · function

```
Allocation<A> absl::inlined_vector_internal::MallocAdapter::Allocate(A & allocator,SizeType<A> requested_capacity)
```

AST · строки 121–124

```
122 Возвращает {AllocatorTraits<A>::allocate(allocator, requested_capacity), requested_capacity}
```

<a id="sym-2066097"></a>

## absl::inlined_vector_internal::MallocAdapter::Deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 126 · function

```
void absl::inlined_vector_internal::MallocAdapter::Deallocate(A & allocator,Pointer<A> pointer,SizeType<A> capacity)
```

AST · строки 126–129

```
128 Вызывает AllocatorTraits<A>::deallocate(allocator, pointer, capacity)
```

<a id="sym-2066098"></a>

## absl::inlined_vector_internal::ConstructElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 133 · function

```
void absl::inlined_vector_internal::ConstructElements(absl::internal::type_identity_t<A> & allocator,Pointer<A> construct_first,ValueAdapter & values,SizeType<A> construct_size)
```

AST с фрагментами · строки 133–143

```
136 Цикл — for (SizeType<A> i = 0; i < construct_size; ++i)
137   Операция — ABSL_INTERNAL_TRY { values.ConstructNext(allocator, construct_first + i)
138 Операция — ABSL_INTERNAL_CATCH_ANY { DestroyAdapter<A>::DestroyElements(allocator, construct_first, i)
140 Операция — ABSL_INTERNAL_RETHROW
```

<a id="sym-2066099"></a>

## absl::inlined_vector_internal::AssignElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 146 · function

```
void absl::inlined_vector_internal::AssignElements(Pointer<A> assign_first,ValueAdapter & values,SizeType<A> assign_size)
```

AST · строки 146–151

```
148 Цикл — for (SizeType<A> i = 0; i < assign_size; ++i)
149   Вызывает values.AssignNext(assign_first + i)
```

<a id="sym-2066100"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::IteratorValueAdapter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 163 · function

```
absl::inlined_vector_internal::IteratorValueAdapter::IteratorValueAdapter(const Iterator & it)
```

AST · строки 163–163

```
163 Инициализирует — : it_(it)
163 Пустое тело функции.
```

<a id="sym-2066101"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::ConstructNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 165 · function

```
void absl::inlined_vector_internal::IteratorValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 165–168

```
166 Вызывает AllocatorTraits<A>::construct(allocator, construct_at, *it_)
167 Операция — ++it_
```

<a id="sym-2066102"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::AssignNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 170 · function

```
void absl::inlined_vector_internal::IteratorValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 170–173

```
171 Записывает в *assign_at значение *it_
172 Операция — ++it_
```

<a id="sym-2066103"></a>

## absl::inlined_vector_internal::CopyValueAdapter::CopyValueAdapter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 182 · function

```
absl::inlined_vector_internal::CopyValueAdapter::CopyValueAdapter(ConstPointer<A> p)
```

AST · строки 182–182

```
182 Инициализирует — : ptr_(p)
182 Пустое тело функции.
```

<a id="sym-2066104"></a>

## absl::inlined_vector_internal::CopyValueAdapter::ConstructNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 184 · function

```
void absl::inlined_vector_internal::CopyValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 184–186

```
185 Вызывает AllocatorTraits<A>::construct(allocator, construct_at, *ptr_)
```

<a id="sym-2066105"></a>

## absl::inlined_vector_internal::CopyValueAdapter::AssignNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 188 · function

```
void absl::inlined_vector_internal::CopyValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 188–188

```
188 Записывает в *assign_at значение *ptr_
```

<a id="sym-2066106"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::DefaultValueAdapter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 197 · function

```
absl::inlined_vector_internal::DefaultValueAdapter::DefaultValueAdapter()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-2066107"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::ConstructNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 199 · function

```
void absl::inlined_vector_internal::DefaultValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 199–201

```
200 Вызывает AllocatorTraits<A>::construct(allocator, construct_at)
```

<a id="sym-2066108"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::AssignNext

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 203 · function

```
void absl::inlined_vector_internal::DefaultValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 203–203

```
203 Записывает в *assign_at значение ValueType<A>()
```

<a id="sym-2066109"></a>

## absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 209 · function

```
absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction(A & allocator)
```

AST · строки 209–210

```
210 Инициализирует — : allocator_data_(allocator, nullptr), capacity_(0)
210 Пустое тело функции.
```

<a id="sym-2066110"></a>

## absl::inlined_vector_internal::AllocationTransaction::~AllocationTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 212 · function

```
absl::inlined_vector_internal::AllocationTransaction::~AllocationTransaction()
```

AST · строки 212–216

```
213 Если (DidAllocate())
214   Вызывает MallocAdapter<A>::Deallocate(GetAllocator(), GetData(), GetCapacity())
```

<a id="sym-2066111"></a>

## absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 218 · prototype

```
absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction(const AllocationTransaction &)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2066112"></a>

## absl::inlined_vector_internal::AllocationTransaction::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 219 · prototype

```
void absl::inlined_vector_internal::AllocationTransaction::operator =(const AllocationTransaction &)
```

Явное объявление · строки 219–219

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2066113"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 221 · function

```
A & absl::inlined_vector_internal::AllocationTransaction::GetAllocator()
```

Границы Ctags · строки 221–221

```
221 Возвращает allocator_data_.template get<0>()
```

<a id="sym-2066114"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 222 · function

```
Pointer<A> & absl::inlined_vector_internal::AllocationTransaction::GetData()
```

Границы Ctags · строки 222–222

```
222 Возвращает allocator_data_.template get<1>()
```

<a id="sym-2066115"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 223 · function

```
SizeType<A> & absl::inlined_vector_internal::AllocationTransaction::GetCapacity()
```

Границы Ctags · строки 223–223

```
223 Возвращает capacity_
```

<a id="sym-2066116"></a>

## absl::inlined_vector_internal::AllocationTransaction::DidAllocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 225 · function

```
bool absl::inlined_vector_internal::AllocationTransaction::DidAllocate()
```

AST · строки 225–225

```
225 Возвращает GetData() != nullptr
```

<a id="sym-2066117"></a>

## absl::inlined_vector_internal::AllocationTransaction::Allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 227 · function

```
Pointer<A> absl::inlined_vector_internal::AllocationTransaction::Allocate(SizeType<A> requested_capacity)
```

AST · строки 227–233

```
228 Объявляет — Allocation<A> result = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
230 Записывает в GetData() значение result.data
231 Записывает в GetCapacity() значение result.capacity
232 Возвращает result.data
```

<a id="sym-2066118"></a>

## absl::inlined_vector_internal::AllocationTransaction::Release

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 235 · function

```
ABSL_MUST_USE_RESULT Allocation<A> absl::inlined_vector_internal::AllocationTransaction::Release()
```

AST · строки 235–239

```
236 Объявляет — Allocation<A> result = {GetData(), GetCapacity()};
237 Вызывает Reset()
238 Возвращает result
```

<a id="sym-2066119"></a>

## absl::inlined_vector_internal::AllocationTransaction::Reset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 242 · function

```
void absl::inlined_vector_internal::AllocationTransaction::Reset()
```

AST · строки 242–245

```
243 Записывает в GetData() значение nullptr
244 Вложенное определение — GetCapacity() = 0;
```

<a id="sym-2066120"></a>

## absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 254 · function

```
absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction(A & allocator)
```

AST · строки 254–255

```
255 Инициализирует — : allocator_data_(allocator, nullptr), size_(0)
255 Пустое тело функции.
```

<a id="sym-2066121"></a>

## absl::inlined_vector_internal::ConstructionTransaction::~ConstructionTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 257 · function

```
absl::inlined_vector_internal::ConstructionTransaction::~ConstructionTransaction()
```

AST · строки 257–261

```
258 Если (DidConstruct())
259   Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), GetData(), GetSize())
```

<a id="sym-2066122"></a>

## absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 263 · prototype

```
absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction(const ConstructionTransaction &)
```

Явное объявление · строки 263–263

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2066123"></a>

## absl::inlined_vector_internal::ConstructionTransaction::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 264 · prototype

```
void absl::inlined_vector_internal::ConstructionTransaction::operator =(const ConstructionTransaction &)
```

Явное объявление · строки 264–264

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2066124"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 266 · function

```
A & absl::inlined_vector_internal::ConstructionTransaction::GetAllocator()
```

Границы Ctags · строки 266–266

```
266 Возвращает allocator_data_.template get<0>()
```

<a id="sym-2066125"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 267 · function

```
Pointer<A> & absl::inlined_vector_internal::ConstructionTransaction::GetData()
```

Границы Ctags · строки 267–267

```
267 Возвращает allocator_data_.template get<1>()
```

<a id="sym-2066126"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 268 · function

```
SizeType<A> & absl::inlined_vector_internal::ConstructionTransaction::GetSize()
```

Границы Ctags · строки 268–268

```
268 Возвращает size_
```

<a id="sym-2066127"></a>

## absl::inlined_vector_internal::ConstructionTransaction::DidConstruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 270 · function

```
bool absl::inlined_vector_internal::ConstructionTransaction::DidConstruct()
```

AST · строки 270–270

```
270 Возвращает GetData() != nullptr
```

<a id="sym-2066128"></a>

## absl::inlined_vector_internal::ConstructionTransaction::Construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 272 · function

```
void absl::inlined_vector_internal::ConstructionTransaction::Construct(Pointer<A> data,ValueAdapter & values,SizeType<A> size)
```

AST · строки 272–276

```
273 Вызывает ConstructElements<A>(GetAllocator(), data, values, size)
274 Записывает в GetData() значение data
275 Записывает в GetSize() значение size
```

<a id="sym-2066129"></a>

## absl::inlined_vector_internal::ConstructionTransaction::Commit

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 277 · function

```
void absl::inlined_vector_internal::ConstructionTransaction::Commit()
```

AST · строки 277–280

```
278 Записывает в GetData() значение nullptr
279 Вложенное определение — GetSize() = 0;
```

<a id="sym-2066130"></a>

## absl::inlined_vector_internal::Storage::NextCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 328 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::NextCapacity(SizeType<A> current_capacity)
```

AST · строки 328–330

```
329 Возвращает current_capacity * 2
```

<a id="sym-2066131"></a>

## absl::inlined_vector_internal::Storage::ComputeCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 332 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::ComputeCapacity(SizeType<A> current_capacity,SizeType<A> requested_capacity)
```

AST · строки 332–335

```
334 Возвращает (std::max)(NextCapacity(current_capacity), requested_capacity)
```

<a id="sym-2066132"></a>

## absl::inlined_vector_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 341 · function

```
absl::inlined_vector_internal::Storage::Storage()
```

AST · строки 341–341

```
341 Инициализирует — : metadata_(A(), /* size and is_allocated */ 0u)
341 Пустое тело функции.
```

<a id="sym-2066133"></a>

## absl::inlined_vector_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 343 · function

```
absl::inlined_vector_internal::Storage::Storage(const A & allocator)
```

AST · строки 343–344

```
344 Инициализирует — : metadata_(allocator, /* size and is_allocated */ 0u)
344 Пустое тело функции.
```

<a id="sym-2066134"></a>

## absl::inlined_vector_internal::Storage::~Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 346 · function

```
absl::inlined_vector_internal::Storage::~Storage()
```

AST · строки 346–362

```
348 Если (GetSizeAndIsAllocated() == 0)
349   Завершает вызов без значения
355 Если (absl::is_trivially_destructible<ValueType<A>>::value && std::is_same<A, std::allocator<ValueType<A>>>::value)
357   Вызывает DeallocateIfAllocated()
358   Завершает вызов без значения
361 Вызывает DestroyContents()
```

<a id="sym-2066135"></a>

## absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 368 · function

```
SizeType<A> & absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated()
```

Границы Ctags · строки 368–368

```
368 Возвращает metadata_.template get<1>()
```

<a id="sym-2066136"></a>

## absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 370 · function

```
const SizeType<A> & absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated() const
```

Границы Ctags · строки 370–372

```
371 Возвращает metadata_.template get<1>()
```

<a id="sym-2066137"></a>

## absl::inlined_vector_internal::Storage::GetSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 374 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetSize() const
```

AST · строки 374–374

```
374 Возвращает GetSizeAndIsAllocated() >> 1
```

<a id="sym-2066138"></a>

## absl::inlined_vector_internal::Storage::GetIsAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 376 · function

```
bool absl::inlined_vector_internal::Storage::GetIsAllocated() const
```

AST · строки 376–376

```
376 Возвращает GetSizeAndIsAllocated() & 1
```

<a id="sym-2066139"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 378 · function

```
Pointer<A> absl::inlined_vector_internal::Storage::GetAllocatedData()
```

AST · строки 378–388

```
380 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
381   Операция — #pragma GCC diagnostic push
382   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
384 Возвращает data_.allocated.allocated_data
385 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
386   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2066140"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 390 · function

```
ConstPointer<A> absl::inlined_vector_internal::Storage::GetAllocatedData() const
```

AST · строки 390–392

```
391 Возвращает data_.allocated.allocated_data
```

<a id="sym-2066141"></a>

## absl::inlined_vector_internal::Storage::GetInlinedData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 400 · function

```
ABSL_ATTRIBUTE_NO_SANITIZE_CFI Pointer<A> absl::inlined_vector_internal::Storage::GetInlinedData()
```

AST · строки 400–402

```
401 Возвращает reinterpret_cast<Pointer<A>>(data_.inlined.inlined_data)
```

<a id="sym-2066142"></a>

## absl::inlined_vector_internal::Storage::GetInlinedData

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 404 · function

```
ABSL_ATTRIBUTE_NO_SANITIZE_CFI ConstPointer<A> absl::inlined_vector_internal::Storage::GetInlinedData() const
```

AST · строки 404–406

```
405 Возвращает reinterpret_cast<ConstPointer<A>>(data_.inlined.inlined_data)
```

<a id="sym-2066143"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 408 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetAllocatedCapacity() const
```

AST · строки 408–410

```
409 Возвращает data_.allocated.allocated_capacity
```

<a id="sym-2066144"></a>

## absl::inlined_vector_internal::Storage::GetInlinedCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 412 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetInlinedCapacity() const
```

AST · строки 412–414

```
413 Возвращает static_cast<SizeType<A>>(kOptimalInlinedSize)
```

<a id="sym-2066145"></a>

## absl::inlined_vector_internal::Storage::MakeStorageView

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 416 · function

```
StorageView<A> absl::inlined_vector_internal::Storage::MakeStorageView()
```

AST · строки 416–421

```
417 Возвращает GetIsAllocated() ? StorageView<A>{GetAllocatedData(), GetSize(), GetAllocatedCapacity()} : StorageView<A>{GetInlinedData(), GetSize(), GetInlinedCapacity()}
```

<a id="sym-2066146"></a>

## absl::inlined_vector_internal::Storage::GetAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 423 · function

```
A & absl::inlined_vector_internal::Storage::GetAllocator()
```

Границы Ctags · строки 423–423

```
423 Возвращает metadata_.template get<0>()
```

<a id="sym-2066147"></a>

## absl::inlined_vector_internal::Storage::GetAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 425 · function

```
const A & absl::inlined_vector_internal::Storage::GetAllocator() const
```

Границы Ctags · строки 425–425

```
425 Возвращает metadata_.template get<0>()
```

<a id="sym-2066148"></a>

## absl::inlined_vector_internal::Storage::InitFrom

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 431 · prototype

```
ABSL_ATTRIBUTE_NOINLINE void absl::inlined_vector_internal::Storage::InitFrom(const Storage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066149"></a>

## absl::inlined_vector_internal::Storage::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 434 · prototype

```
void absl::inlined_vector_internal::Storage::Initialize(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066176)

<a id="sym-2066150"></a>

## absl::inlined_vector_internal::Storage::Assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 437 · prototype

```
void absl::inlined_vector_internal::Storage::Assign(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066177)

<a id="sym-2066151"></a>

## absl::inlined_vector_internal::Storage::Resize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 440 · prototype

```
void absl::inlined_vector_internal::Storage::Resize(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066178)

<a id="sym-2066152"></a>

## absl::inlined_vector_internal::Storage::Insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 443 · prototype

```
Iterator<A> absl::inlined_vector_internal::Storage::Insert(ConstIterator<A> pos,ValueAdapter values,SizeType<A> insert_count)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066179)

<a id="sym-2066153"></a>

## absl::inlined_vector_internal::Storage::EmplaceBack

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 447 · prototype

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBack(Args &&...args)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066180)

<a id="sym-2066154"></a>

## absl::inlined_vector_internal::Storage::Erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 449 · prototype

```
Iterator<A> absl::inlined_vector_internal::Storage::Erase(ConstIterator<A> from,ConstIterator<A> to)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066182)

<a id="sym-2066155"></a>

## absl::inlined_vector_internal::Storage::Reserve

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 451 · prototype

```
void absl::inlined_vector_internal::Storage::Reserve(SizeType<A> requested_capacity)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066183)

<a id="sym-2066156"></a>

## absl::inlined_vector_internal::Storage::ShrinkToFit

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 453 · prototype

```
void absl::inlined_vector_internal::Storage::ShrinkToFit()
```

[Разбор связанной реализации](symbols-2067.md#sym-2066184)

<a id="sym-2066157"></a>

## absl::inlined_vector_internal::Storage::Swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 455 · prototype

```
void absl::inlined_vector_internal::Storage::Swap(Storage * other_storage_ptr)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066185)

<a id="sym-2066158"></a>

## absl::inlined_vector_internal::Storage::SetIsAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 457 · function

```
void absl::inlined_vector_internal::Storage::SetIsAllocated()
```

AST · строки 457–459

```
458 Обновляет GetSizeAndIsAllocated() операцией |= с static_cast<SizeType<A>>(1)
```

<a id="sym-2066159"></a>

## absl::inlined_vector_internal::Storage::UnsetIsAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 461 · function

```
void absl::inlined_vector_internal::Storage::UnsetIsAllocated()
```

AST · строки 461–463

```
462 Обновляет GetSizeAndIsAllocated() операцией &= с ((std::numeric_limits<SizeType<A>>::max)() - 1)
```

<a id="sym-2066160"></a>

## absl::inlined_vector_internal::Storage::SetSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 465 · function

```
void absl::inlined_vector_internal::Storage::SetSize(SizeType<A> size)
```

AST · строки 465–468

```
466 Записывает в GetSizeAndIsAllocated() значение (size << 1) | static_cast<SizeType<A>>(GetIsAllocated())
```

<a id="sym-2066161"></a>

## absl::inlined_vector_internal::Storage::SetAllocatedSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 470 · function

```
void absl::inlined_vector_internal::Storage::SetAllocatedSize(SizeType<A> size)
```

AST · строки 470–472

```
471 Записывает в GetSizeAndIsAllocated() значение (size << 1) | static_cast<SizeType<A>>(1)
```

<a id="sym-2066162"></a>

## absl::inlined_vector_internal::Storage::SetInlinedSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 474 · function

```
void absl::inlined_vector_internal::Storage::SetInlinedSize(SizeType<A> size)
```

AST · строки 474–476

```
475 Записывает в GetSizeAndIsAllocated() значение size << static_cast<SizeType<A>>(1)
```

<a id="sym-2066163"></a>

## absl::inlined_vector_internal::Storage::AddSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 478 · function

```
void absl::inlined_vector_internal::Storage::AddSize(SizeType<A> count)
```

AST · строки 478–480

```
479 Обновляет GetSizeAndIsAllocated() операцией += с count << static_cast<SizeType<A>>(1)
```

<a id="sym-2066164"></a>

## absl::inlined_vector_internal::Storage::SubtractSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 482 · function

```
void absl::inlined_vector_internal::Storage::SubtractSize(SizeType<A> count)
```

AST · строки 482–486

```
483 Вызывает ABSL_HARDENING_ASSERT(count <= GetSize())
485 Обновляет GetSizeAndIsAllocated() операцией -= с count << static_cast<SizeType<A>>(1)
```

<a id="sym-2066165"></a>

## absl::inlined_vector_internal::Storage::SetAllocation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 488 · function

```
void absl::inlined_vector_internal::Storage::SetAllocation(Allocation<A> allocation)
```

AST · строки 488–491

```
489 Записывает в data_.allocated.allocated_data значение allocation.data
490 Записывает в data_.allocated.allocated_capacity значение allocation.capacity
```

<a id="sym-2066166"></a>

## absl::inlined_vector_internal::Storage::MemcpyFrom

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 493 · function

```
void absl::inlined_vector_internal::Storage::MemcpyFrom(const Storage & other_storage)
```

AST · строки 493–523

```
506 Операция — using V = ValueType<A>;
507 Вызывает ABSL_HARDENING_ASSERT( other_storage.GetIsAllocated() || (std::is_same<A, std::allocator<V>>::value && ( // First case above absl::is_trivially_relocatable<V>::value || // Second case above (absl::is_trivially_move_assignable<V>::value && absl::is_trivially_destructible<V>::value) || // Third case above (absl::is_trivially_copy_constructible<V>::value || absl::is_trivially_copy_assignable<V>::value))))
521 Записывает в GetSizeAndIsAllocated() значение other_storage.GetSizeAndIsAllocated()
522 Записывает в data_ значение other_storage.data_
```

<a id="sym-2066167"></a>

## absl::inlined_vector_internal::Storage::DeallocateIfAllocated

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 525 · function

```
void absl::inlined_vector_internal::Storage::DeallocateIfAllocated()
```

AST · строки 525–530

```
526 Если (GetIsAllocated())
527   Вызывает MallocAdapter<A>::Deallocate(GetAllocator(), GetAllocatedData(), GetAllocatedCapacity())
```

<a id="sym-2066168"></a>

## absl::inlined_vector_internal::Storage::DestroyContents

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 533 · prototype

```
ABSL_ATTRIBUTE_NOINLINE void absl::inlined_vector_internal::Storage::DestroyContents()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 361](symbols-2067.md#sym-2066134)

<a id="sym-2066169"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 558 · prototype

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseSwapPolicy,Storage * other,SizeType<A> n)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066186)

<a id="sym-2066170"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 559 · prototype

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseConstructPolicy,Storage * other,SizeType<A> n)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066187)

<a id="sym-2066171"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 561 · prototype

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(MemcpyPolicy,Storage * other)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066188)

<a id="sym-2066172"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 563 · prototype

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(NotMemcpyPolicy,Storage * other)
```

[Разбор связанной реализации](symbols-2067.md#sym-2066189)

<a id="sym-2066173"></a>

## absl::inlined_vector_internal::Storage::EmplaceBackSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 566 · prototype

```
ABSL_ATTRIBUTE_NOINLINE Reference<A> absl::inlined_vector_internal::Storage::EmplaceBackSlow(Args &&...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 840](symbols-2067.md#sym-2066180)

<a id="sym-2066174"></a>

## absl::inlined_vector_internal::Storage::DestroyContents

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 573 · function

```
void absl::inlined_vector_internal::Storage::DestroyContents()
```

AST · строки 573–577

```
574 Объявляет — Pointer<A> data = GetIsAllocated() ? GetAllocatedData() : GetInlinedData();
575 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), data, GetSize())
576 Вызывает DeallocateIfAllocated()
```

<a id="sym-2066175"></a>

## absl::inlined_vector_internal::Storage::InitFrom

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 580 · function

```
void absl::inlined_vector_internal::Storage::InitFrom(const Storage & other)
```

AST · строки 580–613

```
581 Объявляет — const SizeType<A> n = other.GetSize();
582 Вызывает ABSL_HARDENING_ASSERT(n > 0)
583 Объявляет — ConstPointer<A> src;
584 Объявляет — Pointer<A> dst;
585 Если (!other.GetIsAllocated())
586   Записывает в dst значение GetInlinedData()
587   Записывает в src значение other.GetInlinedData()
588 Иначе
592   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(GetInlinedCapacity(), n);
593   Объявляет — Allocation<A> allocation = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
595   Вызывает SetAllocation(allocation)
596   Записывает в dst значение allocation.data
597   Записывает в src значение other.GetAllocatedData()
603 Если (absl::is_trivially_copy_constructible<ValueType<A>>::value && std::is_same<A, std::allocator<ValueType<A>>>::value)
605   Вызывает std::memcpy(reinterpret_cast<char*>(dst), reinterpret_cast<const char*>(src), n * sizeof(ValueType<A>))
607 Иначе
608   Объявляет — auto values = IteratorValueAdapter<A, ConstPointer<A>>(src);
609   Вызывает ConstructElements<A>(GetAllocator(), dst, values, n)
612 Записывает в GetSizeAndIsAllocated() значение other.GetSizeAndIsAllocated()
```

<a id="sym-2066176"></a>

## absl::inlined_vector_internal::Storage::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 617 · function

```
void absl::inlined_vector_internal::Storage::Initialize(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 617–645

```
620 Вызывает ABSL_HARDENING_ASSERT(!GetIsAllocated())
621 Вызывает ABSL_HARDENING_ASSERT(GetSize() == 0)
623 Объявляет — Pointer<A> construct_data;
624 Если (new_size > GetInlinedCapacity())
628   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(GetInlinedCapacity(), new_size);
630   Объявляет — Allocation<A> allocation = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
632   Записывает в construct_data значение allocation.data
633   Вызывает SetAllocation(allocation)
634   Вызывает SetIsAllocated()
635 Иначе
636   Записывает в construct_data значение GetInlinedData()
639 Вызывает ConstructElements<A>(GetAllocator(), construct_data, values, new_size)
644 Вызывает AddSize(new_size)
```

<a id="sym-2066177"></a>

## absl::inlined_vector_internal::Storage::Assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 649 · function

```
void absl::inlined_vector_internal::Storage::Assign(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 649–688

```
651 Объявляет — StorageView<A> storage_view = MakeStorageView();
653 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
655 Объявляет — absl::Span<ValueType<A>> assign_loop;
656 Объявляет — absl::Span<ValueType<A>> construct_loop;
657 Объявляет — absl::Span<ValueType<A>> destroy_loop;
659 Если (new_size > storage_view.capacity)
660   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
662   Записывает в construct_loop значение {allocation_tx.Allocate(requested_capacity), new_size}
663   Записывает в destroy_loop значение {storage_view.data, storage_view.size}
664 Иначе
664   Если (new_size > storage_view.size)
665     Записывает в assign_loop значение {storage_view.data, storage_view.size}
666     Записывает в construct_loop значение {storage_view.data + storage_view.size, new_size - storage_view.size}
668   Иначе
669     Записывает в assign_loop значение {storage_view.data, new_size}
670     Записывает в destroy_loop значение {storage_view.data + new_size, storage_view.size - new_size}
673 Вызывает AssignElements<A>(assign_loop.data(), values, assign_loop.size())
675 Вызывает ConstructElements<A>(GetAllocator(), construct_loop.data(), values, construct_loop.size())
678 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), destroy_loop.data(), destroy_loop.size())
681 Если (allocation_tx.DidAllocate())
682   Вызывает DeallocateIfAllocated()
683   Вызывает SetAllocation(std::move(allocation_tx).Release())
684   Вызывает SetIsAllocated()
687 Вызывает SetSize(new_size)
```

<a id="sym-2066178"></a>

## absl::inlined_vector_internal::Storage::Resize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 692 · function

```
void absl::inlined_vector_internal::Storage::Resize(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 692–731

```
694 Объявляет — StorageView<A> storage_view = MakeStorageView();
695 Объявляет — Pointer<A> const base = storage_view.data;
696 Объявляет — const SizeType<A> size = storage_view.size;
697 Объявляет — A& alloc = GetAllocator();
698 Если (new_size <= size)
700   Вызывает DestroyAdapter<A>::DestroyElements(alloc, base + new_size, size - new_size)
701 Иначе
701   Если (new_size <= storage_view.capacity)
703     Вызывает ConstructElements<A>(alloc, base + size, values, new_size - size)
704   Иначе
712     Объявляет — AllocationTransaction<A> allocation_tx(alloc);
713     Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
715     Объявляет — Pointer<A> new_data = allocation_tx.Allocate(requested_capacity);
717     Объявляет — ConstructionTransaction<A> construction_tx(alloc);
718     Вызывает construction_tx.Construct(new_data + size, values, new_size - size)
720     Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( (MoveIterator<A>(base)));
722     Вызывает ConstructElements<A>(alloc, new_data, move_values, size)
724     Вызывает DestroyAdapter<A>::DestroyElements(alloc, base, size)
725     Вызывает std::move(construction_tx).Commit()
726     Вызывает DeallocateIfAllocated()
727     Вызывает SetAllocation(std::move(allocation_tx).Release())
728     Вызывает SetIsAllocated()
730 Вызывает SetSize(new_size)
```

<a id="sym-2066179"></a>

## absl::inlined_vector_internal::Storage::Insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 735 · function

```
Iterator<A> absl::inlined_vector_internal::Storage::Insert(ConstIterator<A> pos,ValueAdapter values,SizeType<A> insert_count)
```

AST · строки 735–824

```
737 Объявляет — StorageView<A> storage_view = MakeStorageView();
739 Объявляет — auto insert_index = static_cast<SizeType<A>>( std::distance(ConstIterator<A>(storage_view.data), pos));
741 Объявляет — SizeType<A> insert_end_index = insert_index + insert_count;
742 Объявляет — SizeType<A> new_size = storage_view.size + insert_count;
744 Если (new_size > storage_view.capacity)
745   Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
746   Объявляет — ConstructionTransaction<A> construction_tx(GetAllocator());
747   Объявляет — ConstructionTransaction<A> move_construction_tx(GetAllocator());
749   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
752   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
754   Объявляет — Pointer<A> new_data = allocation_tx.Allocate(requested_capacity);
756   Вызывает construction_tx.Construct(new_data + insert_index, values, insert_count)
758   Вызывает move_construction_tx.Construct(new_data, move_values, insert_index)
760   Вызывает ConstructElements<A>(GetAllocator(), new_data + insert_end_index, move_values, storage_view.size - insert_index)
763   Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), storage_view.data, storage_view.size)
766   Вызывает std::move(construction_tx).Commit()
767   Вызывает std::move(move_construction_tx).Commit()
768   Вызывает DeallocateIfAllocated()
769   Вызывает SetAllocation(std::move(allocation_tx).Release())
771   Вызывает SetAllocatedSize(new_size)
772   Возвращает Iterator<A>(new_data + insert_index)
773 Иначе
774   Объявляет — SizeType<A> move_construction_destination_index = (std::max)(insert_end_index, storage_view.size);
777   Объявляет — ConstructionTransaction<A> move_construction_tx(GetAllocator());
779   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_construction_values( MoveIterator<A>(storage_view.data + (move_construction_destination_index - insert_count)));
782   Объявляет — absl::Span<ValueType<A>> move_construction = { storage_view.data + move_construction_destination_index, new_size - move_construction_destination_index};
786   Объявляет — Pointer<A> move_assignment_values = storage_view.data + insert_index;
787   Объявляет — absl::Span<ValueType<A>> move_assignment = { storage_view.data + insert_end_index, move_construction_destination_index - insert_end_index};
791   Объявляет — absl::Span<ValueType<A>> insert_assignment = {move_assignment_values, move_construction.size()};
794   Объявляет — absl::Span<ValueType<A>> insert_construction = { insert_assignment.data() + insert_assignment.size(), insert_count - insert_assignment.size()};
798   Вызывает move_construction_tx.Construct(move_construction.data(), move_construction_values, move_construction.size())
802   Цикл — for (Pointer<A> destination = move_assignment.data() + move_assignment.size(), last_destination = move_assignment.data(), source = move_assignment_values + move_assignment.size(); ;)
807     Операция — --destination
808     Операция — --source
809     Если (destination < last_destination)
809       Выходит из ближайшего цикла или switch — break;
810     Записывает в *destination значение std::move(*source)
813   Вызывает AssignElements<A>(insert_assignment.data(), values, insert_assignment.size())
816   Вызывает ConstructElements<A>(GetAllocator(), insert_construction.data(), values, insert_construction.size())
819   Вызывает std::move(move_construction_tx).Commit()
821   Вызывает AddSize(insert_count)
822   Возвращает Iterator<A>(storage_view.data + insert_index)
```

<a id="sym-2066180"></a>

## absl::inlined_vector_internal::Storage::EmplaceBack

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 828 · function

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBack(Args &&...args)
```

AST · строки 828–841

```
829 Объявляет — StorageView<A> storage_view = MakeStorageView();
830 Объявляет — const SizeType<A> n = storage_view.size;
831 Если (ABSL_PREDICT_TRUE(n != storage_view.capacity))
833   Объявляет — Pointer<A> last_ptr = storage_view.data + n;
834   Вызывает AllocatorTraits<A>::construct(GetAllocator(), last_ptr, std::forward<Args>(args)...)
836   Вызывает AddSize(1)
837   Возвращает *last_ptr
840 Возвращает EmplaceBackSlow(std::forward<Args>(args)...)
```

<a id="sym-2066181"></a>

## absl::inlined_vector_internal::Storage::EmplaceBackSlow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 845 · function

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBackSlow(Args &&...args)
```

AST с фрагментами · строки 845–875

```
846 Объявляет — StorageView<A> storage_view = MakeStorageView();
847 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
848 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
850 Объявляет — SizeType<A> requested_capacity = NextCapacity(storage_view.capacity);
851 Объявляет — Pointer<A> construct_data = allocation_tx.Allocate(requested_capacity);
852 Объявляет — Pointer<A> last_ptr = construct_data + storage_view.size;
855 Вызывает AllocatorTraits<A>::construct(GetAllocator(), last_ptr, std::forward<Args>(args)...)
858 Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(GetAllocator(), allocation_tx.GetData(), move_values, storage_view.size)
```

<a id="sym-2066182"></a>

## absl::inlined_vector_internal::Storage::Erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 878 · function

```
Iterator<A> absl::inlined_vector_internal::Storage::Erase(ConstIterator<A> from,ConstIterator<A> to)
```

AST · строки 878–913

```
880 Объявляет — StorageView<A> storage_view = MakeStorageView();
882 Объявляет — auto erase_size = static_cast<SizeType<A>>(std::distance(from, to));
883 Объявляет — auto erase_index = static_cast<SizeType<A>>( std::distance(ConstIterator<A>(storage_view.data), from));
885 Объявляет — SizeType<A> erase_end_index = erase_index + erase_size;
891 Если (absl::is_trivially_relocatable<ValueType<A>>::value && std::is_nothrow_destructible<ValueType<A>>::value && std::is_same<A, std::allocator<ValueType<A>>>::value)
894   Вызывает DestroyAdapter<A>::DestroyElements( GetAllocator(), storage_view.data + erase_index, erase_size)
896   Вызывает std::memmove( reinterpret_cast<char*>(storage_view.data + erase_index), reinterpret_cast<const char*>(storage_view.data + erase_end_index), (storage_view.size - erase_end_index) * sizeof(ValueType<A>))
900 Иначе
901   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data + erase_end_index));
904   Вызывает AssignElements<A>(storage_view.data + erase_index, move_values, storage_view.size - erase_end_index)
907   Вызывает DestroyAdapter<A>::DestroyElements( GetAllocator(), storage_view.data + (storage_view.size - erase_size), erase_size)
911 Вызывает SubtractSize(erase_size)
912 Возвращает Iterator<A>(storage_view.data + erase_index)
```

<a id="sym-2066183"></a>

## absl::inlined_vector_internal::Storage::Reserve

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 916 · function

```
void absl::inlined_vector_internal::Storage::Reserve(SizeType<A> requested_capacity)
```

AST · строки 916–939

```
917 Объявляет — StorageView<A> storage_view = MakeStorageView();
919 Если (ABSL_PREDICT_FALSE(requested_capacity <= storage_view.capacity))
919   Завершает вызов без значения
921 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
923 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
926 Объявляет — SizeType<A> new_requested_capacity = ComputeCapacity(storage_view.capacity, requested_capacity);
928 Объявляет — Pointer<A> new_data = allocation_tx.Allocate(new_requested_capacity);
930 Вызывает ConstructElements<A>(GetAllocator(), new_data, move_values, storage_view.size)
933 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), storage_view.data, storage_view.size)
936 Вызывает DeallocateIfAllocated()
937 Вызывает SetAllocation(std::move(allocation_tx).Release())
938 Вызывает SetIsAllocated()
```

<a id="sym-2066184"></a>

## absl::inlined_vector_internal::Storage::ShrinkToFit

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 942 · function

```
void absl::inlined_vector_internal::Storage::ShrinkToFit()
```

AST с фрагментами · строки 942–988

```
944 Вызывает ABSL_HARDENING_ASSERT(GetIsAllocated())
946 Объявляет — StorageView<A> storage_view{GetAllocatedData(), GetSize(), GetAllocatedCapacity()};
949 Если (ABSL_PREDICT_FALSE(storage_view.size == storage_view.capacity))
949   Завершает вызов без значения
951 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
953 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
956 Объявляет — Pointer<A> construct_data;
957 Если (storage_view.size > GetInlinedCapacity())
958   Объявляет — SizeType<A> requested_capacity = storage_view.size;
959   Записывает в construct_data значение allocation_tx.Allocate(requested_capacity)
960   Если (allocation_tx.GetCapacity() >= storage_view.capacity)
962     Завершает вызов без значения
964 Иначе
965   Записывает в construct_data значение GetInlinedData()
968 Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(GetAllocator(), construct_data, move_values, storage_view.size)
```

<a id="sym-2066185"></a>

## absl::inlined_vector_internal::Storage::Swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 991 · function

```
void absl::inlined_vector_internal::Storage::Swap(Storage * other_storage_ptr)
```

AST с фрагментами · строки 991–1032

```
992 Объявляет — using std::swap;
993 Вызывает ABSL_HARDENING_ASSERT(this != other_storage_ptr)
995 Если (GetIsAllocated() && other_storage_ptr->GetIsAllocated())
996   Вызывает swap(data_.allocated, other_storage_ptr->data_.allocated)
997 Иначе
997   Если (!GetIsAllocated() && !other_storage_ptr->GetIsAllocated())
998     Вызывает SwapInlinedElements(SwapInlinedElementsPolicy{}, other_storage_ptr)
999   Иначе
1000     Объявляет — Storage* allocated_ptr = this;
1001     Объявляет — Storage* inlined_ptr = other_storage_ptr;
1002     Если (!allocated_ptr->GetIsAllocated())
1002       Вызывает swap(allocated_ptr, inlined_ptr)
1004     Объявляет — StorageView<A> allocated_storage_view{ allocated_ptr->GetAllocatedData(), allocated_ptr->GetSize(), allocated_ptr->GetAllocatedCapacity()};
1008     Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(inlined_ptr->GetInlinedData()));
1011     Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(inlined_ptr->GetAllocator(), allocated_ptr->GetInlinedData(), move_values, inlined_ptr->GetSize())
1016 Операция — ABSL_INTERNAL_CATCH_ANY { allocated_ptr->SetAllocation(Allocation<A>{ allocated_storage_view.data, allocated_storage_view.capacity})
1019 Операция — ABSL_INTERNAL_RETHROW
```

<a id="sym-2066186"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 1035 · function

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseSwapPolicy,Storage * other,SizeType<A> n)
```

AST · строки 1035–1039

```
1037 Вызывает std::swap_ranges(GetInlinedData(), GetInlinedData() + n, other->GetInlinedData())
```

<a id="sym-2066187"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 1042 · function

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseConstructPolicy,Storage * other,SizeType<A> n)
```

AST · строки 1042–1058

```
1044 Объявляет — Pointer<A> a = GetInlinedData();
1045 Объявляет — Pointer<A> b = other->GetInlinedData();
1047 Объявляет — A& allocator_a = GetAllocator();
1048 Объявляет — A& allocator_b = other->GetAllocator();
1049 Цикл — for (SizeType<A> i = 0; i < n; ++i, ++a, ++b)
1050   Объявляет — ValueType<A> tmp(std::move(*a));
1052   Вызывает AllocatorTraits<A>::destroy(allocator_a, a)
1053   Вызывает AllocatorTraits<A>::construct(allocator_b, a, std::move(*b))
1055   Вызывает AllocatorTraits<A>::destroy(allocator_b, b)
1056   Вызывает AllocatorTraits<A>::construct(allocator_a, b, std::move(tmp))
```

<a id="sym-2066188"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 1061 · function

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(MemcpyPolicy,Storage * other)
```

AST · строки 1061–1065

```
1062 Объявляет — Data tmp = data_;
1063 Записывает в data_ значение other->data_
1064 Записывает в other->data_ значение tmp
```

<a id="sym-2066189"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/inlined_vector.h, строка 1069 · function

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(NotMemcpyPolicy policy,Storage * other)
```

AST · строки 1069–1094

```
1074 Объявляет — Storage* small_ptr = this;
1075 Объявляет — Storage* large_ptr = other;
1076 Если (small_ptr->GetSize() > large_ptr->GetSize())
1077   Вызывает std::swap(small_ptr, large_ptr)
1080 Объявляет — auto small_size = small_ptr->GetSize();
1081 Объявляет — auto diff = large_ptr->GetSize() - small_size;
1082 Вызывает SwapN(policy, other, small_size)
1084 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(large_ptr->GetInlinedData() + small_size));
1087 Вызывает ConstructElements<A>(large_ptr->GetAllocator(), small_ptr->GetInlinedData() + small_size, move_values, diff)
1091 Вызывает DestroyAdapter<A>::DestroyElements(large_ptr->GetAllocator(), large_ptr->GetInlinedData() + small_size, diff)
```

<a id="sym-2066190"></a>

## absl::container_internal::internal_layout::adl_barrier::Find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 281 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Find(Needle,Needle,Ts...)
```

AST · строки 281–284

```
282 Операция — static_assert(!Contains<Needle, Ts...>(), "Duplicate element type");
283 Возвращает 0
```

<a id="sym-2066191"></a>

## absl::container_internal::internal_layout::adl_barrier::Find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 287 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Find(Needle,T,Ts...)
```

AST · строки 287–289

```
288 Возвращает adl_barrier::Find(Needle(), Ts()...) + 1
```

<a id="sym-2066192"></a>

## absl::container_internal::internal_layout::adl_barrier::IsPow2

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 291 · function

```
bool absl::container_internal::internal_layout::adl_barrier::IsPow2(size_t n)
```

AST · строки 291–291

```
291 Возвращает !(n & (n - 1))
```

<a id="sym-2066193"></a>

## absl::container_internal::internal_layout::adl_barrier::Align

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 295 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Align(size_t n,size_t m)
```

AST · строки 295–295

```
295 Возвращает (n + m - 1) & ~(m - 1)
```

<a id="sym-2066194"></a>

## absl::container_internal::internal_layout::adl_barrier::Min

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 297 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Min(size_t a,size_t b)
```

AST · строки 297–297

```
297 Возвращает b < a ? b : a
```

<a id="sym-2066195"></a>

## absl::container_internal::internal_layout::adl_barrier::Max

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 299 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Max(size_t a)
```

AST · строки 299–299

```
299 Возвращает a
```

<a id="sym-2066196"></a>

## absl::container_internal::internal_layout::adl_barrier::Max

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 302 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Max(size_t a,size_t b,Ts...rest)
```

Возвращает результат adl_barrier::Max с аргументами b < a ? a : b, rest.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает adl_barrier::Max(b < a ? a : b, rest...)
```

<a id="sym-2066197"></a>

## absl::container_internal::internal_layout::adl_barrier::TypeName

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 307 · function

```
std::string absl::container_internal::internal_layout::adl_barrier::TypeName()
```

AST · строки 307–315

```
308 Объявляет — std::string out;
309 Ветка препроцессора — #if ABSL_INTERNAL_HAS_RTTI
310   Вызывает absl::StrAppend(&out, "<", absl::debugging_internal::DemangleString(typeid(T).name()), ">")
314 Возвращает out
```

<a id="sym-2066198"></a>

## absl::container_internal::internal_layout::LayoutImpl::ElementIndex

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 385 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::ElementIndex()
```

AST · строки 385–390

```
386 Операция — static_assert(Contains<Type<T>, Type<typename Type<Elements>::type>...>(), "Type not found");
388 Возвращает adl_barrier::Find(Type<T>(), Type<typename Type<Elements>::type>()...)
```

<a id="sym-2066199"></a>

## absl::container_internal::internal_layout::LayoutImpl::LayoutImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 404 · function

```
absl::container_internal::internal_layout::LayoutImpl::LayoutImpl(IntToSize<RuntimeSizeSeq>...sizes)
```

AST · строки 404–405

```
405 Инициализирует — : size_{sizes...}
405 Пустое тело функции.
```

<a id="sym-2066200"></a>

## absl::container_internal::internal_layout::LayoutImpl::Alignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 409 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Alignment()
```

Возвращает результат adl_barrier::Max с аргументами AlignOf<Elements>::value.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает adl_barrier::Max(AlignOf<Elements>::value...)
```

<a id="sym-2066201"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 422 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 422–424

```
423 Возвращает 0
```

<a id="sym-2066202"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 427 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 427–432

```
428 Операция — static_assert(N < NumOffsets, "Index out of bounds");
429 Возвращает adl_barrier::Align( Offset<N - 1>() + SizeOf<ElementType<N - 1>>::value * Size<N - 1>(), ElementAlignment<N>::value)
```

<a id="sym-2066203"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 443 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 443–445

```
444 Возвращает Offset<ElementIndex<T>()>()
```

<a id="sym-2066204"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offsets

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 448 · function

```
std::array<size_t,NumOffsets> absl::container_internal::internal_layout::LayoutImpl::Offsets() const
```

AST · строки 448–450

```
449 Возвращает {{Offset<OffsetSeq>()...}}
```

<a id="sym-2066205"></a>

## absl::container_internal::internal_layout::LayoutImpl::Size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 461 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Size() const
```

Возвращает результат индексирования kStaticSizes значением N. Проверка допустимости индекса внутри оператора [] зависит от типа kStaticSizes.

AST · строки 461–463

```
462 Возвращает kStaticSizes[N]
```

<a id="sym-2066206"></a>

## absl::container_internal::internal_layout::LayoutImpl::Size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 466 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Size() const
```

AST · строки 466–469

```
467 Операция — static_assert(N < NumSizes, "Index out of bounds");
468 Возвращает size_[N - NumStaticSizes]
```

<a id="sym-2066207"></a>

## absl::container_internal::internal_layout::LayoutImpl::Size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 480 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Size() const
```

AST · строки 480–482

```
481 Возвращает Size<ElementIndex<T>()>()
```

<a id="sym-2066208"></a>

## absl::container_internal::internal_layout::LayoutImpl::Sizes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 485 · function

```
std::array<size_t,NumSizes> absl::container_internal::internal_layout::LayoutImpl::Sizes() const
```

AST · строки 485–487

```
486 Возвращает {{Size<SizeSeq>()...}}
```

<a id="sym-2066209"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 502 · function

```
CopyConst<Char,ElementType<N>> * absl::container_internal::internal_layout::LayoutImpl::Pointer(Char * p) const
```

AST · строки 502–512

```
503 Операция — using C = typename std::remove_const<Char>::type;
504 Операция — static_assert( std::is_same<C, char>() || std::is_same<C, unsigned char>() || std::is_same<C, signed char>(), "The argument must be a pointer to [const] [signed|unsigned] char");
508 Объявляет — constexpr size_t alignment = Alignment();
509 Операция — (void)alignment
510 Вызывает assert(reinterpret_cast<uintptr_t>(p) % alignment == 0)
511 Возвращает reinterpret_cast<CopyConst<Char, ElementType<N>>*>(p + Offset<N>())
```

<a id="sym-2066210"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 528 · function

```
CopyConst<Char,T> * absl::container_internal::internal_layout::LayoutImpl::Pointer(Char * p) const
```

AST · строки 528–530

```
529 Возвращает Pointer<ElementIndex<T>()>(p)
```

<a id="sym-2066211"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointers

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 546 · function

```
auto absl::container_internal::internal_layout::LayoutImpl::Pointers(Char * p) const
```

AST · строки 546–549

```
547 Возвращает std::tuple<CopyConst<Char, ElementType<OffsetSeq>>*...>( Pointer<OffsetSeq>(p)...)
```

<a id="sym-2066212"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slice

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 564 · function

```
SliceType<CopyConst<Char,ElementType<N>>> absl::container_internal::internal_layout::LayoutImpl::Slice(Char * p) const
```

AST · строки 564–566

```
565 Возвращает SliceType<CopyConst<Char, ElementType<N>>>(Pointer<N>(p), Size<N>())
```

<a id="sym-2066213"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slice

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 581 · function

```
SliceType<CopyConst<Char,T>> absl::container_internal::internal_layout::LayoutImpl::Slice(Char * p) const
```

AST · строки 581–583

```
582 Возвращает Slice<ElementIndex<T>()>(p)
```

<a id="sym-2066214"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slices

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 602 · function

```
auto absl::container_internal::internal_layout::LayoutImpl::Slices(ABSL_ATTRIBUTE_UNUSED Char * p) const
```

AST · строки 602–605

```
603 Возвращает std::tuple<SliceType<CopyConst<Char, ElementType<SizeSeq>>>...>( Slice<SizeSeq>(p)...)
```

<a id="sym-2066215"></a>

## absl::container_internal::internal_layout::LayoutImpl::AllocSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 614 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::AllocSize() const
```

AST · строки 614–618

```
615 Операция — static_assert(NumTypes == NumSizes, "You must specify sizes of all fields");
616 Возвращает Offset<NumTypes - 1>() + SizeOf<ElementType<NumTypes - 1>>::value * Size<NumTypes - 1>()
```

<a id="sym-2066216"></a>

## absl::container_internal::internal_layout::LayoutImpl::PoisonPadding

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 628 · function

```
void absl::container_internal::internal_layout::LayoutImpl::PoisonPadding(const Char * p) const
```

AST · строки 628–630

```
629 Вызывает Pointer<0>(p)
```

<a id="sym-2066217"></a>

## absl::container_internal::internal_layout::LayoutImpl::PoisonPadding

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 633 · function

```
void absl::container_internal::internal_layout::LayoutImpl::PoisonPadding(const Char * p) const
```

AST · строки 633–645

```
634 Операция — static_assert(N < NumOffsets, "Index out of bounds");
635 Операция — (void)p
636 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
637   Вызывает PoisonPadding<Char, N - 1>(p)
639   Если (ElementAlignment<N - 1>::value % ElementAlignment<N>::value)
640     Объявляет — size_t start = Offset<N - 1>() + SizeOf<ElementType<N - 1>>::value * Size<N - 1>();
642     Вызывает ASAN_POISON_MEMORY_REGION(p + start, Offset<N>() - start)
```

<a id="sym-2066218"></a>

## absl::container_internal::internal_layout::LayoutImpl::DebugString

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 663 · function

```
std::string absl::container_internal::internal_layout::LayoutImpl::DebugString() const
```

AST · строки 663–680

```
664 Объявляет — const auto offsets = Offsets();
665 Объявляет — const size_t sizes[] = {SizeOf<ElementType<OffsetSeq>>::value...};
666 Объявляет — const std::string types[] = { adl_barrier::TypeName<ElementType<OffsetSeq>>()...};
668 Объявляет — std::string res = absl::StrCat("@0", types[0], "(", sizes[0], ")");
669 Цикл — for (size_t i = 0; i != NumOffsets - 1; ++i)
670   Вызывает absl::StrAppend(&res, "[", DebugSize(i), "]; @", offsets[i + 1], types[i + 1], "(", sizes[i + 1], ")")
675 Объявляет — int last = static_cast<int>(NumSizes) - 1;
676 Если (NumTypes == NumSizes && last >= 0)
677   Вызывает absl::StrAppend(&res, "[", DebugSize(static_cast<size_t>(last)), "]")
679 Возвращает res
```

<a id="sym-2066219"></a>

## absl::container_internal::internal_layout::LayoutImpl::DebugSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 683 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::DebugSize(size_t n) const
```

AST · строки 683–689

```
684 Если (n < NumStaticSizes)
685   Возвращает kStaticSizes[n]
686 Иначе
687   Возвращает size_[n - NumStaticSizes]
```

<a id="sym-2066220"></a>

## absl::container_internal::internal_layout::LayoutWithStaticSizes::Partial

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/layout.h, строка 758 · function

```
PartialType<sizeof...(Sizes)> absl::container_internal::internal_layout::LayoutWithStaticSizes::Partial(Sizes &&...sizes)
```

AST · строки 758–763

```
759 Операция — static_assert(sizeof...(Sizes) + StaticSizeSeq::size() <= sizeof...(Ts), "");
761 Возвращает PartialType<sizeof...(Sizes)>( static_cast<size_t>(std::forward<Sizes>(sizes))...)
```

<a id="sym-2066221"></a>

## absl::container_internal::node_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 56 · function

```
void absl::container_internal::node_slot_policy::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 56–58

```
57 Записывает в *slot значение Policy::new_element(alloc, std::forward<Args>(args)...)
```

<a id="sym-2066222"></a>

## absl::container_internal::node_slot_policy::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 61 · function

```
void absl::container_internal::node_slot_policy::destroy(Alloc * alloc,slot_type * slot)
```

Передаёт управление Policy::delete_element с аргументами alloc, *slot. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает Policy::delete_element(alloc, *slot)
```

<a id="sym-2066223"></a>

## absl::container_internal::node_slot_policy::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 67 · function

```
std::true_type absl::container_internal::node_slot_policy::transfer(Alloc *,slot_type * new_slot,slot_type * old_slot)
```

AST · строки 67–71

```
69 Записывает в *new_slot значение *old_slot
70 Возвращает {}
```

<a id="sym-2066224"></a>

## absl::container_internal::node_slot_policy::space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 73 · function

```
size_t absl::container_internal::node_slot_policy::space_used(const slot_type * slot)
```

AST · строки 73–76

```
74 Если (slot == nullptr)
74   Возвращает Policy::element_space_used(nullptr)
75 Возвращает Policy::element_space_used(*slot)
```

<a id="sym-2066225"></a>

## absl::container_internal::node_slot_policy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 78 · function

```
Reference absl::container_internal::node_slot_policy::element(slot_type * slot)
```

AST · строки 78–78

```
78 Возвращает **slot
```

<a id="sym-2066226"></a>

## absl::container_internal::node_slot_policy::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 81 · function

```
decltype(P::value (elem)) absl::container_internal::node_slot_policy::value(T * elem)
```

Возвращает результат P::value с аргументами elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает P::value(elem)
```

<a id="sym-2066227"></a>

## absl::container_internal::node_slot_policy::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/node_slot_policy.h, строка 86 · function

```
decltype(P::apply (std::forward<Ts> (ts)...)) absl::container_internal::node_slot_policy::apply(Ts &&...ts)
```

AST · строки 86–88

```
87 Возвращает P::apply(std::forward<Ts>(ts)...)
```

<a id="sym-2066228"></a>

## absl::container_internal::raw_hash_map::raw_hash_map

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 64 · function

```
absl::container_internal::raw_hash_map::raw_hash_map()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2066229"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 76 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(key_arg<K> && k,V && v)
```

AST · строки 76–79

```
78 Возвращает insert_or_assign_impl(std::forward<K>(k), std::forward<V>(v))
```

<a id="sym-2066230"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 82 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(key_arg<K> && k,const V & v)
```

AST · строки 82–85

```
84 Возвращает insert_or_assign_impl(std::forward<K>(k), v)
```

<a id="sym-2066231"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 88 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(const key_arg<K> & k,V && v)
```

AST · строки 88–91

```
90 Возвращает insert_or_assign_impl(k, std::forward<V>(v))
```

<a id="sym-2066232"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 94 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(const key_arg<K> & k,const V & v)
```

Возвращает результат insert_or_assign_impl с аргументами k, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает insert_or_assign_impl(k, v)
```

<a id="sym-2066233"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 101 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,key_arg<K> && k,V && v)
```

AST · строки 101–104

```
103 Возвращает insert_or_assign(std::forward<K>(k), std::forward<V>(v)).first
```

<a id="sym-2066234"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 107 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,key_arg<K> && k,const V & v)
```

AST · строки 107–110

```
109 Возвращает insert_or_assign(std::forward<K>(k), v).first
```

<a id="sym-2066235"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 113 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,const key_arg<K> & k,V && v)
```

AST · строки 113–116

```
115 Возвращает insert_or_assign(k, std::forward<V>(v)).first
```

<a id="sym-2066236"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 119 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,const key_arg<K> & k,const V & v)
```

AST · строки 119–122

```
121 Возвращает insert_or_assign(k, v).first
```

<a id="sym-2066237"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 131 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace(key_arg<K> && k,Args &&...args)
```

AST · строки 131–134

```
133 Возвращает try_emplace_impl(std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2066238"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 139 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace(const key_arg<K> & k,Args &&...args)
```

AST · строки 139–142

```
141 Возвращает try_emplace_impl(k, std::forward<Args>(args)...)
```

<a id="sym-2066239"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 145 · function

```
iterator absl::container_internal::raw_hash_map::try_emplace(const_iterator,key_arg<K> && k,Args &&...args)
```

AST · строки 145–148

```
147 Возвращает try_emplace(std::forward<K>(k), std::forward<Args>(args)...).first
```

<a id="sym-2066240"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 151 · function

```
iterator absl::container_internal::raw_hash_map::try_emplace(const_iterator,const key_arg<K> & k,Args &&...args)
```

AST · строки 151–154

```
153 Возвращает try_emplace(k, std::forward<Args>(args)...).first
```

<a id="sym-2066241"></a>

## absl::container_internal::raw_hash_map::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 157 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::at(const key_arg<K> & key)
```

Границы Ctags · строки 157–164

```
158 Объявляет — auto it = this->find(key);
159 Если (it == this->end())
160   Вызывает base_internal::ThrowStdOutOfRange( "absl::container_internal::raw_hash_map<>::at")
163 Возвращает Policy::value(&*it)
```

<a id="sym-2066242"></a>

## absl::container_internal::raw_hash_map::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 167 · function

```
MappedConstReference<P> absl::container_internal::raw_hash_map::at(const key_arg<K> & key) const
```

AST · строки 167–175

```
169 Объявляет — auto it = this->find(key);
170 Если (it == this->end())
171   Вызывает base_internal::ThrowStdOutOfRange( "absl::container_internal::raw_hash_map<>::at")
174 Возвращает Policy::value(&*it)
```

<a id="sym-2066243"></a>

## absl::container_internal::raw_hash_map::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 178 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::operator [](key_arg<K> && key)
```

Границы Ctags · строки 178–185

```
183 Возвращает Policy::value( &this->unchecked_deref(try_emplace(std::forward<K>(key)).first))
```

<a id="sym-2066244"></a>

## absl::container_internal::raw_hash_map::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 188 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::operator [](const key_arg<K> & key)
```

AST · строки 188–194

```
193 Возвращает Policy::value(&this->unchecked_deref(try_emplace(key).first))
```

<a id="sym-2066245"></a>

## absl::container_internal::raw_hash_map::insert_or_assign_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 198 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign_impl(K && k,V && v)
```

AST · строки 198–207

```
200 Объявляет — auto res = this->find_or_prepare_insert(k);
201 Если (res.second)
202   Вызывает this->emplace_at(res.first, std::forward<K>(k), std::forward<V>(v))
203 Иначе
204   Записывает в Policy::value(&*res.first) значение std::forward<V>(v)
206 Возвращает res
```

<a id="sym-2066246"></a>

## absl::container_internal::raw_hash_map::try_emplace_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_map.h, строка 210 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace_impl(K && k,Args &&...args)
```

AST · строки 210–219

```
212 Объявляет — auto res = this->find_or_prepare_insert(k);
213 Если (res.second)
214   Вызывает this->emplace_at(res.first, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...))
218 Возвращает res
```

<a id="sym-2066247"></a>

## absl::container_internal::SentinelEmptyGeneration

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 260 · function

```
GenerationType absl::container_internal::SentinelEmptyGeneration()
```

AST · строки 260–260

```
260 Возвращает 0
```

<a id="sym-2066248"></a>

## absl::container_internal::NextGeneration

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 262 · function

```
GenerationType absl::container_internal::NextGeneration(GenerationType generation)
```

AST · строки 262–264

```
263 Возвращает ++generation == SentinelEmptyGeneration() ? ++generation : generation
```

<a id="sym-2066249"></a>

## absl::container_internal::SwisstableGenerationsEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 267 · function

```
bool absl::container_internal::SwisstableGenerationsEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-2066250"></a>

## absl::container_internal::NumGenerationBytes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 268 · function

```
size_t absl::container_internal::NumGenerationBytes()
```

Возвращает результат sizeof с аргументами GenerationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает sizeof(GenerationType)
```

<a id="sym-2066251"></a>

## absl::container_internal::SwisstableGenerationsEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 270 · function

```
bool absl::container_internal::SwisstableGenerationsEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-2066252"></a>

## absl::container_internal::NumGenerationBytes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 271 · function

```
size_t absl::container_internal::NumGenerationBytes()
```

AST · строки 271–271

```
271 Возвращает 0
```

<a id="sym-2066253"></a>

## absl::container_internal::SwapAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 275 · function

```
void absl::container_internal::SwapAlloc(AllocType & lhs,AllocType & rhs,std::true_type)
```

AST · строки 275–279

```
277 Объявляет — using std::swap;
278 Вызывает swap(lhs, rhs)
```

<a id="sym-2066254"></a>

## absl::container_internal::SwapAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 281 · function

```
void absl::container_internal::SwapAlloc(AllocType & lhs,AllocType & rhs,std::false_type)
```

AST · строки 281–287

```
283 Операция — (void)lhs
284 Операция — (void)rhs
285 Вызывает assert(lhs == rhs && "It's UB to call swap with unequal non-propagating allocators.")
```

<a id="sym-2066255"></a>

## absl::container_internal::CopyAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 290 · function

```
void absl::container_internal::CopyAlloc(AllocType & lhs,AllocType & rhs,std::true_type)
```

Выполняет присваивание lhs из rhs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в lhs значение rhs
```

<a id="sym-2066256"></a>

## absl::container_internal::CopyAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 295 · function

```
void absl::container_internal::CopyAlloc(AllocType &,AllocType &,std::false_type)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-2066257"></a>

## absl::container_internal::probe_seq::probe_seq

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 324 · function

```
absl::container_internal::probe_seq::probe_seq(size_t hash,size_t mask)
```

AST · строки 324–328

```
325 Вызывает assert(((mask + 1) & mask) == 0 && "not a mask")
326 Записывает в mask_ значение mask
327 Записывает в offset_ значение hash & mask_
```

<a id="sym-2066258"></a>

## absl::container_internal::probe_seq::offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 331 · function

```
size_t absl::container_internal::probe_seq::offset() const
```

AST · строки 331–331

```
331 Возвращает offset_
```

<a id="sym-2066259"></a>

## absl::container_internal::probe_seq::offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 332 · function

```
size_t absl::container_internal::probe_seq::offset(size_t i) const
```

AST · строки 332–332

```
332 Возвращает (offset_ + i) & mask_
```

<a id="sym-2066260"></a>

## absl::container_internal::probe_seq::next

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 334 · function

```
void absl::container_internal::probe_seq::next()
```

AST · строки 334–338

```
335 Обновляет index_ операцией += с Width
336 Обновляет offset_ операцией += с index_
337 Обновляет offset_ операцией &= с mask_
```

<a id="sym-2066261"></a>

## absl::container_internal::probe_seq::index

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 340 · function

```
size_t absl::container_internal::probe_seq::index() const
```

AST · строки 340–340

```
340 Возвращает index_
```

<a id="sym-2066262"></a>

## absl::container_internal::RequireUsableKey::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 355 · prototype

```
std::pair<decltype(std::declval<const Hash &> ()(std::declval<const PassedKey &> ())) ,decltype(std::declval<const Eq &> ()(std::declval<const ContainerKey &> (),std::declval<const PassedKey &> ())) > * absl::container_internal::RequireUsableKey::operator ()(const PassedKey &,const Args &...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2066263"></a>

## absl::container_internal::IsNoThrowSwappable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 370 · function

```
bool absl::container_internal::IsNoThrowSwappable(std::true_type={} )
```

Границы Ctags · строки 370–373

```
371 Объявляет — using std::swap;
372 Возвращает noexcept(swap(std::declval<T&>(), std::declval<T&>()))
```

<a id="sym-2066264"></a>

## absl::container_internal::IsNoThrowSwappable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 375 · function

```
bool absl::container_internal::IsNoThrowSwappable(std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 375–377

```
376 Возвращает false
```

<a id="sym-2066265"></a>

## absl::container_internal::TrailingZeros

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 380 · function

```
uint32_t absl::container_internal::TrailingZeros(T x)
```

AST · строки 380–383

```
381 Вызывает ABSL_ASSUME(x != 0)
382 Возвращает static_cast<uint32_t>(countr_zero(x))
```

<a id="sym-2066266"></a>

## absl::container_internal::NonIterableBitMask::NonIterableBitMask

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 400 · function

```
absl::container_internal::NonIterableBitMask::NonIterableBitMask(T mask)
```

AST · строки 400–400

```
400 Инициализирует — : mask_(mask)
400 Пустое тело функции.
```

<a id="sym-2066267"></a>

## absl::container_internal::NonIterableBitMask::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 402 · function

```
absl::container_internal::NonIterableBitMask::operator bool() const
```

Результат определяет оператор != для левого операнда this->mask_ и правого операнда 0.

Границы Ctags · строки 402–402

```
402 Возвращает this->mask_ != 0
```

<a id="sym-2066268"></a>

## absl::container_internal::NonIterableBitMask::LowestBitSet

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 405 · function

```
uint32_t absl::container_internal::NonIterableBitMask::LowestBitSet() const
```

AST · строки 405–407

```
406 Возвращает container_internal::TrailingZeros(mask_) >> Shift
```

<a id="sym-2066269"></a>

## absl::container_internal::NonIterableBitMask::HighestBitSet

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 410 · function

```
uint32_t absl::container_internal::NonIterableBitMask::HighestBitSet() const
```

AST · строки 410–412

```
411 Возвращает static_cast<uint32_t>((bit_width(mask_) - 1) >> Shift)
```

<a id="sym-2066270"></a>

## absl::container_internal::NonIterableBitMask::TrailingZeros

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 415 · function

```
uint32_t absl::container_internal::NonIterableBitMask::TrailingZeros() const
```

AST · строки 415–417

```
416 Возвращает container_internal::TrailingZeros(mask_) >> Shift
```

<a id="sym-2066271"></a>

## absl::container_internal::NonIterableBitMask::LeadingZeros

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 420 · function

```
uint32_t absl::container_internal::NonIterableBitMask::LeadingZeros() const
```

AST · строки 420–426

```
421 Объявляет — constexpr int total_significant_bits = SignificantBits << Shift;
422 Объявляет — constexpr int extra_bits = sizeof(T) * 8 - total_significant_bits;
423 Возвращает static_cast<uint32_t>( countl_zero(static_cast<T>(mask_ << extra_bits))) >> Shift
```

<a id="sym-2066272"></a>

## absl::container_internal::BitMask::BitMask

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 453 · function

```
absl::container_internal::BitMask::BitMask(T mask)
```

AST · строки 453–457

```
453 Инициализирует — : Base(mask)
454 Если (Shift == 3 && !NullifyBitsOnIteration)
455   Вызывает assert(this->mask_ == (this->mask_ & kMsbs8Bytes))
```

<a id="sym-2066273"></a>

## absl::container_internal::BitMask::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 463 · function

```
BitMask & absl::container_internal::BitMask::operator ++()
```

Границы Ctags · строки 463–469

```
464 Если (Shift == 3 && NullifyBitsOnIteration)
465   Обновляет this->mask_ операцией &= с kMsbs8Bytes
467 Обновляет this->mask_ операцией &= с (this->mask_ - 1)
468 Возвращает *this
```

<a id="sym-2066274"></a>

## absl::container_internal::BitMask::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 471 · function

```
uint32_t absl::container_internal::BitMask::operator *() const
```

Возвращает результат Base::LowestBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает Base::LowestBitSet()
```

<a id="sym-2066275"></a>

## absl::container_internal::BitMask::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 473 · function

```
BitMask absl::container_internal::BitMask::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 473–473

```
473 Возвращает *this
```

<a id="sym-2066276"></a>

## absl::container_internal::BitMask::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 474 · function

```
BitMask absl::container_internal::BitMask::end() const
```

Возвращает результат BitMask с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает BitMask(0)
```

<a id="sym-2066277"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 477 · function

```
bool absl::container_internal::operator ==(const BitMask & a,const BitMask & b)
```

Результат определяет оператор == для левого операнда a.mask_ и правого операнда b.mask_.

AST · строки 477–479

```
478 Возвращает a.mask_ == b.mask_
```

<a id="sym-2066278"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 480 · function

```
bool absl::container_internal::operator !=(const BitMask & a,const BitMask & b)
```

Результат определяет оператор != для левого операнда a.mask_ и правого операнда b.mask_.

AST · строки 480–482

```
481 Возвращает a.mask_ != b.mask_
```

<a id="sym-2066279"></a>

## absl::container_internal::EmptyGroup

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 540 · function

```
ctrl_t * absl::container_internal::EmptyGroup()
```

AST · строки 540–544

```
543 Возвращает const_cast<ctrl_t*>(kEmptyGroup + 16)
```

<a id="sym-2066280"></a>

## absl::container_internal::SooControl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 552 · function

```
ctrl_t * absl::container_internal::SooControl()
```

AST · строки 552–556

```
555 Возвращает const_cast<ctrl_t*>(kSooControl)
```

<a id="sym-2066281"></a>

## absl::container_internal::IsSooControl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 558 · function

```
bool absl::container_internal::IsSooControl(const ctrl_t * ctrl)
```

AST · строки 558–558

```
558 Возвращает ctrl == SooControl()
```

<a id="sym-2066282"></a>

## absl::container_internal::EmptyGeneration

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 561 · prototype

```
GenerationType * absl::container_internal::EmptyGeneration()
```

Комментарий исходника

```
Returns a pointer to a generation to use for an empty hashtable.
```

<a id="sym-2066283"></a>

## absl::container_internal::IsEmptyGeneration

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 565 · function

```
bool absl::container_internal::IsEmptyGeneration(const GenerationType * generation)
```

AST · строки 565–567

```
566 Возвращает *generation == SentinelEmptyGeneration()
```

<a id="sym-2066284"></a>

## absl::container_internal::ShouldInsertBackwardsForDebug

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 571 · prototype

```
bool absl::container_internal::ShouldInsertBackwardsForDebug(size_t capacity,size_t hash,const ctrl_t * ctrl)
```

Комментарий исходника

```
Mixes a randomly generated per-process seed with `hash` and `ctrl` to
randomize insertion order within groups.
```

<a id="sym-2066285"></a>

## absl::container_internal::ShouldInsertBackwards

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 574 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE bool absl::container_internal::ShouldInsertBackwards(ABSL_ATTRIBUTE_UNUSED size_t capacity,ABSL_ATTRIBUTE_UNUSED size_t hash,ABSL_ATTRIBUTE_UNUSED const ctrl_t * ctrl)
```

AST · строки 574–582

```
577 Ветка препроцессора — #if defined(NDEBUG)
578   Возвращает false
579   Ветка препроцессора — #else
580     Возвращает ShouldInsertBackwardsForDebug(capacity, hash, ctrl)
```

<a id="sym-2066286"></a>

## absl::container_internal::GetInsertionOffset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 590 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE auto absl::container_internal::GetInsertionOffset(Mask mask,ABSL_ATTRIBUTE_UNUSED size_t capacity,ABSL_ATTRIBUTE_UNUSED size_t hash,ABSL_ATTRIBUTE_UNUSED const ctrl_t * ctrl)
```

AST · строки 590–601

```
594 Ветка препроцессора — #if defined(NDEBUG)
595   Возвращает mask.LowestBitSet()
596   Ветка препроцессора — #else
597     Возвращает ShouldInsertBackwardsForDebug(capacity, hash, ctrl) ? mask.HighestBitSet() : mask.LowestBitSet()
```

<a id="sym-2066287"></a>

## absl::container_internal::PerTableSalt

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 608 · function

```
size_t absl::container_internal::PerTableSalt(const ctrl_t * ctrl)
```

AST · строки 608–613

```
612 Возвращает reinterpret_cast<uintptr_t>(ctrl) >> 12
```

<a id="sym-2066288"></a>

## absl::container_internal::H1

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 615 · function

```
size_t absl::container_internal::H1(size_t hash,const ctrl_t * ctrl)
```

AST · строки 615–617

```
616 Возвращает (hash >> 7) ^ PerTableSalt(ctrl)
```

<a id="sym-2066289"></a>

## absl::container_internal::H2

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 622 · function

```
h2_t absl::container_internal::H2(size_t hash)
```

AST · строки 622–622

```
622 Возвращает hash & 0x7F
```

<a id="sym-2066290"></a>

## absl::container_internal::IsEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 625 · function

```
bool absl::container_internal::IsEmpty(ctrl_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда ctrl_t::kEmpty.

AST · строки 625–625

```
625 Возвращает c == ctrl_t::kEmpty
```

<a id="sym-2066291"></a>

## absl::container_internal::IsFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 626 · function

```
bool absl::container_internal::IsFull(ctrl_t c)
```

AST · строки 626–631

```
630 Возвращает static_cast<std::underlying_type_t<ctrl_t>>(c) >= 0
```

<a id="sym-2066292"></a>

## absl::container_internal::IsDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 632 · function

```
bool absl::container_internal::IsDeleted(ctrl_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда ctrl_t::kDeleted.

AST · строки 632–632

```
632 Возвращает c == ctrl_t::kDeleted
```

<a id="sym-2066293"></a>

## absl::container_internal::IsEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 633 · function

```
bool absl::container_internal::IsEmptyOrDeleted(ctrl_t c)
```

Результат определяет оператор < для левого операнда c и правого операнда ctrl_t::kSentinel.

AST · строки 633–633

```
633 Возвращает c < ctrl_t::kSentinel
```

<a id="sym-2066294"></a>

## absl::container_internal::_mm_cmpgt_epi8_fixed

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 669 · function

```
__m128i absl::container_internal::_mm_cmpgt_epi8_fixed(__m128i a,__m128i b)
```

AST · строки 669–678

```
670 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
671   Если (std::is_unsigned<char>::value)
672     Объявляет — const __m128i mask = _mm_set1_epi8(0x80);
673     Объявляет — const __m128i diff = _mm_subs_epi8(b, a);
674     Возвращает _mm_cmpeq_epi8(_mm_and_si128(diff, mask), mask)
677 Возвращает _mm_cmpgt_epi8(a, b)
```

<a id="sym-2066295"></a>

## absl::container_internal::GroupSse2Impl::GroupSse2Impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 683 · function

```
absl::container_internal::GroupSse2Impl::GroupSse2Impl(const ctrl_t * pos)
```

AST · строки 683–685

```
684 Записывает в ctrl значение _mm_loadu_si128(reinterpret_cast<const __m128i*>(pos))
```

<a id="sym-2066296"></a>

## absl::container_internal::GroupSse2Impl::Match

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 688 · function

```
BitMask<uint16_t,kWidth> absl::container_internal::GroupSse2Impl::Match(h2_t hash) const
```

AST · строки 688–694

```
689 Объявляет — auto match = _mm_set1_epi8(static_cast<char>(hash));
690 Объявляет — BitMask<uint16_t, kWidth> result = BitMask<uint16_t, kWidth>(0);
691 Записывает в result значение BitMask<uint16_t, kWidth>( static_cast<uint16_t>(_mm_movemask_epi8(_mm_cmpeq_epi8(match, ctrl))))
693 Возвращает result
```

<a id="sym-2066297"></a>

## absl::container_internal::GroupSse2Impl::MaskEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 697 · function

```
NonIterableBitMask<uint16_t,kWidth> absl::container_internal::GroupSse2Impl::MaskEmpty() const
```

AST · строки 697–707

```
698 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
700   Возвращает NonIterableBitMask<uint16_t, kWidth>( static_cast<uint16_t>(_mm_movemask_epi8(_mm_sign_epi8(ctrl, ctrl))))
702   Ветка препроцессора — #else
703     Объявляет — auto match = _mm_set1_epi8(static_cast<char>(ctrl_t::kEmpty));
704     Возвращает NonIterableBitMask<uint16_t, kWidth>( static_cast<uint16_t>(_mm_movemask_epi8(_mm_cmpeq_epi8(match, ctrl))))
```

<a id="sym-2066298"></a>

## absl::container_internal::GroupSse2Impl::MaskFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 712 · function

```
BitMask<uint16_t,kWidth> absl::container_internal::GroupSse2Impl::MaskFull() const
```

AST · строки 712–715

```
713 Возвращает BitMask<uint16_t, kWidth>( static_cast<uint16_t>(_mm_movemask_epi8(ctrl) ^ 0xffff))
```

<a id="sym-2066299"></a>

## absl::container_internal::GroupSse2Impl::MaskNonFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 720 · function

```
auto absl::container_internal::GroupSse2Impl::MaskNonFull() const
```

AST · строки 720–723

```
721 Возвращает BitMask<uint16_t, kWidth>( static_cast<uint16_t>(_mm_movemask_epi8(ctrl)))
```

<a id="sym-2066300"></a>

## absl::container_internal::GroupSse2Impl::MaskEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 726 · function

```
NonIterableBitMask<uint16_t,kWidth> absl::container_internal::GroupSse2Impl::MaskEmptyOrDeleted() const
```

AST · строки 726–730

```
727 Объявляет — auto special = _mm_set1_epi8(static_cast<char>(ctrl_t::kSentinel));
728 Возвращает NonIterableBitMask<uint16_t, kWidth>(static_cast<uint16_t>( _mm_movemask_epi8(_mm_cmpgt_epi8_fixed(special, ctrl))))
```

<a id="sym-2066301"></a>

## absl::container_internal::GroupSse2Impl::CountLeadingEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 733 · function

```
uint32_t absl::container_internal::GroupSse2Impl::CountLeadingEmptyOrDeleted() const
```

AST · строки 733–737

```
734 Объявляет — auto special = _mm_set1_epi8(static_cast<char>(ctrl_t::kSentinel));
735 Возвращает TrailingZeros(static_cast<uint32_t>( _mm_movemask_epi8(_mm_cmpgt_epi8_fixed(special, ctrl)) + 1))
```

<a id="sym-2066302"></a>

## absl::container_internal::GroupSse2Impl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 739 · function

```
void absl::container_internal::GroupSse2Impl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 739–750

```
740 Объявляет — auto msbs = _mm_set1_epi8(static_cast<char>(-128));
741 Объявляет — auto x126 = _mm_set1_epi8(126);
742 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
743   Объявляет — auto res = _mm_or_si128(_mm_shuffle_epi8(x126, ctrl), msbs);
744   Ветка препроцессора — #else
745     Объявляет — auto zero = _mm_setzero_si128();
746     Объявляет — auto special_mask = _mm_cmpgt_epi8_fixed(zero, ctrl);
747     Объявляет — auto res = _mm_or_si128(msbs, _mm_andnot_si128(special_mask, x126));
749 Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(dst), res)
```

<a id="sym-2066303"></a>

## absl::container_internal::GroupAArch64Impl::GroupAArch64Impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 760 · function

```
absl::container_internal::GroupAArch64Impl::GroupAArch64Impl(const ctrl_t * pos)
```

AST · строки 760–762

```
761 Записывает в ctrl значение vld1_u8(reinterpret_cast<const uint8_t*>(pos))
```

<a id="sym-2066304"></a>

## absl::container_internal::GroupAArch64Impl::Match

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 764 · function

```
auto absl::container_internal::GroupAArch64Impl::Match(h2_t hash) const
```

AST · строки 764–770

```
765 Объявляет — uint8x8_t dup = vdup_n_u8(hash);
766 Объявляет — auto mask = vceq_u8(ctrl, dup);
767 Возвращает BitMask<uint64_t, kWidth, /*Shift=*/3, /*NullifyBitsOnIteration=*/true>( vget_lane_u64(vreinterpret_u64_u8(mask), 0))
```

<a id="sym-2066305"></a>

## absl::container_internal::GroupAArch64Impl::MaskEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 772 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupAArch64Impl::MaskEmpty() const
```

AST · строки 772–779

```
773 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(vceq_s8( vdup_n_s8(static_cast<int8_t>(ctrl_t::kEmpty)), vreinterpret_s8_u8(ctrl))), 0);
778 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>(mask)
```

<a id="sym-2066306"></a>

## absl::container_internal::GroupAArch64Impl::MaskFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 784 · function

```
auto absl::container_internal::GroupAArch64Impl::MaskFull() const
```

AST · строки 784–791

```
785 Объявляет — uint64_t mask = vget_lane_u64( vreinterpret_u64_u8(vcge_s8(vreinterpret_s8_u8(ctrl), vdup_n_s8(static_cast<int8_t>(0)))), 0);
789 Возвращает BitMask<uint64_t, kWidth, /*Shift=*/3, /*NullifyBitsOnIteration=*/true>(mask)
```

<a id="sym-2066307"></a>

## absl::container_internal::GroupAArch64Impl::MaskNonFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 796 · function

```
auto absl::container_internal::GroupAArch64Impl::MaskNonFull() const
```

AST · строки 796–803

```
797 Объявляет — uint64_t mask = vget_lane_u64( vreinterpret_u64_u8(vclt_s8(vreinterpret_s8_u8(ctrl), vdup_n_s8(static_cast<int8_t>(0)))), 0);
801 Возвращает BitMask<uint64_t, kWidth, /*Shift=*/3, /*NullifyBitsOnIteration=*/true>(mask)
```

<a id="sym-2066308"></a>

## absl::container_internal::GroupAArch64Impl::MaskEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 805 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupAArch64Impl::MaskEmptyOrDeleted() const
```

AST · строки 805–812

```
806 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(vcgt_s8( vdup_n_s8(static_cast<int8_t>(ctrl_t::kSentinel)), vreinterpret_s8_u8(ctrl))), 0);
811 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>(mask)
```

<a id="sym-2066309"></a>

## absl::container_internal::GroupAArch64Impl::CountLeadingEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 814 · function

```
uint32_t absl::container_internal::GroupAArch64Impl::CountLeadingEmptyOrDeleted() const
```

AST · строки 814–825

```
815 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(vcle_s8( vdup_n_s8(static_cast<int8_t>(ctrl_t::kSentinel)), vreinterpret_s8_u8(ctrl))), 0);
824 Возвращает static_cast<uint32_t>(countr_zero(mask)) >> 3
```

<a id="sym-2066310"></a>

## absl::container_internal::GroupAArch64Impl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 827 · function

```
void absl::container_internal::GroupAArch64Impl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 827–834

```
828 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(ctrl), 0);
829 Объявляет — constexpr uint64_t slsbs = 0x0202020202020202ULL;
830 Объявляет — constexpr uint64_t midbs = 0x7e7e7e7e7e7e7e7eULL;
831 Объявляет — auto x = slsbs & (mask >> 6);
832 Объявляет — auto res = (x + midbs) | kMsbs8Bytes;
833 Вызывает little_endian::Store64(dst, res)
```

<a id="sym-2066311"></a>

## absl::container_internal::GroupPortableImpl::GroupPortableImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 843 · function

```
absl::container_internal::GroupPortableImpl::GroupPortableImpl(const ctrl_t * pos)
```

AST · строки 843–844

```
844 Инициализирует — : ctrl(little_endian::Load64(pos))
844 Пустое тело функции.
```

<a id="sym-2066312"></a>

## absl::container_internal::GroupPortableImpl::Match

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 846 · function

```
BitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::Match(h2_t hash) const
```

AST · строки 846–863

```
860 Объявляет — constexpr uint64_t lsbs = 0x0101010101010101ULL;
861 Объявляет — auto x = ctrl ^ (lsbs * hash);
862 Возвращает BitMask<uint64_t, kWidth, 3>((x - lsbs) & ~x & kMsbs8Bytes)
```

<a id="sym-2066313"></a>

## absl::container_internal::GroupPortableImpl::MaskEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 865 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::MaskEmpty() const
```

AST · строки 865–868

```
866 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>((ctrl & ~(ctrl << 6)) & kMsbs8Bytes)
```

<a id="sym-2066314"></a>

## absl::container_internal::GroupPortableImpl::MaskFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 873 · function

```
BitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::MaskFull() const
```

AST · строки 873–875

```
874 Возвращает BitMask<uint64_t, kWidth, 3>((ctrl ^ kMsbs8Bytes) & kMsbs8Bytes)
```

<a id="sym-2066315"></a>

## absl::container_internal::GroupPortableImpl::MaskNonFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 880 · function

```
auto absl::container_internal::GroupPortableImpl::MaskNonFull() const
```

AST · строки 880–882

```
881 Возвращает BitMask<uint64_t, kWidth, 3>(ctrl & kMsbs8Bytes)
```

<a id="sym-2066316"></a>

## absl::container_internal::GroupPortableImpl::MaskEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 884 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::MaskEmptyOrDeleted() const
```

AST · строки 884–887

```
885 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>((ctrl & ~(ctrl << 7)) & kMsbs8Bytes)
```

<a id="sym-2066317"></a>

## absl::container_internal::GroupPortableImpl::CountLeadingEmptyOrDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 889 · function

```
uint32_t absl::container_internal::GroupPortableImpl::CountLeadingEmptyOrDeleted() const
```

AST · строки 889–895

```
892 Объявляет — constexpr uint64_t bits = 0x0101010101010101ULL;
893 Возвращает static_cast<uint32_t>(countr_zero((ctrl | ~(ctrl >> 7)) & bits) >> 3)
```

<a id="sym-2066318"></a>

## absl::container_internal::GroupPortableImpl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 897 · function

```
void absl::container_internal::GroupPortableImpl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 897–902

```
898 Объявляет — constexpr uint64_t lsbs = 0x0101010101010101ULL;
899 Объявляет — auto x = ctrl & kMsbs8Bytes;
900 Объявляет — auto res = (~x + (x >> 7)) & ~lsbs;
901 Вызывает little_endian::Store64(dst, res)
```

<a id="sym-2066319"></a>

## absl::container_internal::RehashProbabilityConstant

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 933 · function

```
size_t absl::container_internal::RehashProbabilityConstant()
```

AST · строки 933–933

```
933 Возвращает 16
```

<a id="sym-2066320"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::CommonFieldsGenerationInfoEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 944 · prototype

```
absl::container_internal::CommonFieldsGenerationInfoEnabled::CommonFieldsGenerationInfoEnabled()
```

Явное объявление · строки 944–944

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066321"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::CommonFieldsGenerationInfoEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 945 · function

```
absl::container_internal::CommonFieldsGenerationInfoEnabled::CommonFieldsGenerationInfoEnabled(CommonFieldsGenerationInfoEnabled && that)
```

AST · строки 945–952

```
946 Инициализирует — : reserved_growth_(that.reserved_growth_), reservation_size_(that.reservation_size_), generation_(that.generation_)
949 Записывает в that.reserved_growth_ значение 0
950 Записывает в that.reservation_size_ значение 0
951 Записывает в that.generation_ значение EmptyGeneration()
```

<a id="sym-2066322"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 953 · prototype

```
CommonFieldsGenerationInfoEnabled & absl::container_internal::CommonFieldsGenerationInfoEnabled::operator =(CommonFieldsGenerationInfoEnabled &&)
```

Явное объявление · строки 953–953

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066323"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::should_rehash_for_bug_detection_on_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 960 · prototype

```
bool absl::container_internal::CommonFieldsGenerationInfoEnabled::should_rehash_for_bug_detection_on_insert(const ctrl_t * ctrl,size_t capacity) const
```

Комментарий исходника

```
Whether we should rehash on insert in order to detect bugs of using invalid
references. We rehash on the first insertion after reserved_growth_ reaches
0 after a call to reserve. We also do a rehash with low probability
whenever reserved_growth_ is zero.
```

<a id="sym-2066324"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::should_rehash_for_bug_detection_on_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 963 · prototype

```
bool absl::container_internal::CommonFieldsGenerationInfoEnabled::should_rehash_for_bug_detection_on_move(const ctrl_t * ctrl,size_t capacity) const
```

Комментарий исходника

```
Similar to above, except that we don't depend on reserved_growth_.
```

<a id="sym-2066325"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::maybe_increment_generation_on_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 965 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::maybe_increment_generation_on_insert()
```

AST · строки 965–973

```
966 Если (reserved_growth_ == kReservedGrowthJustRanOut)
966   Записывает в reserved_growth_ значение 0
968 Если (reserved_growth_ > 0)
969   Если (--reserved_growth_ == 0)
969     Записывает в reserved_growth_ значение kReservedGrowthJustRanOut
970 Иначе
971   Вызывает increment_generation()
```

<a id="sym-2066326"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::increment_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 974 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::increment_generation()
```

AST · строки 974–974

```
974 Записывает в *generation_ значение NextGeneration(*generation_)
```

<a id="sym-2066327"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::reset_reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 975 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::reset_reserved_growth(size_t reservation,size_t size)
```

AST · строки 975–977

```
976 Записывает в reserved_growth_ значение reservation - size
```

<a id="sym-2066328"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 978 · function

```
size_t absl::container_internal::CommonFieldsGenerationInfoEnabled::reserved_growth() const
```

AST · строки 978–978

```
978 Возвращает reserved_growth_
```

<a id="sym-2066329"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::set_reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 979 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::set_reserved_growth(size_t r)
```

Выполняет присваивание reserved_growth_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 979–979

```
979 Записывает в reserved_growth_ значение r
```

<a id="sym-2066330"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::reservation_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 980 · function

```
size_t absl::container_internal::CommonFieldsGenerationInfoEnabled::reservation_size() const
```

AST · строки 980–980

```
980 Возвращает reservation_size_
```

<a id="sym-2066331"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::set_reservation_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 981 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::set_reservation_size(size_t r)
```

Выполняет присваивание reservation_size_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 981–981

```
981 Записывает в reservation_size_ значение r
```

<a id="sym-2066332"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 982 · function

```
GenerationType absl::container_internal::CommonFieldsGenerationInfoEnabled::generation() const
```

AST · строки 982–982

```
982 Возвращает *generation_
```

<a id="sym-2066333"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::set_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 983 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::set_generation(GenerationType g)
```

AST · строки 983–983

```
983 Записывает в *generation_ значение g
```

<a id="sym-2066334"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 984 · function

```
GenerationType * absl::container_internal::CommonFieldsGenerationInfoEnabled::generation_ptr() const
```

AST · строки 984–984

```
984 Возвращает generation_
```

<a id="sym-2066335"></a>

## absl::container_internal::CommonFieldsGenerationInfoEnabled::set_generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 985 · function

```
void absl::container_internal::CommonFieldsGenerationInfoEnabled::set_generation_ptr(GenerationType * g)
```

Выполняет присваивание generation_ из g. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 985–985

```
985 Записывает в generation_ значение g
```

<a id="sym-2066336"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::CommonFieldsGenerationInfoDisabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1011 · prototype

```
absl::container_internal::CommonFieldsGenerationInfoDisabled::CommonFieldsGenerationInfoDisabled()
```

Явное объявление · строки 1011–1011

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066337"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::CommonFieldsGenerationInfoDisabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1012 · prototype

```
absl::container_internal::CommonFieldsGenerationInfoDisabled::CommonFieldsGenerationInfoDisabled(CommonFieldsGenerationInfoDisabled &&)
```

Явное объявление · строки 1012–1012

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066338"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1014 · prototype

```
CommonFieldsGenerationInfoDisabled & absl::container_internal::CommonFieldsGenerationInfoDisabled::operator =(CommonFieldsGenerationInfoDisabled &&)
```

Явное объявление · строки 1014–1014

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066339"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::should_rehash_for_bug_detection_on_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1017 · function

```
bool absl::container_internal::CommonFieldsGenerationInfoDisabled::should_rehash_for_bug_detection_on_insert(const ctrl_t *,size_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1017–1019

```
1018 Возвращает false
```

<a id="sym-2066340"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::should_rehash_for_bug_detection_on_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1020 · function

```
bool absl::container_internal::CommonFieldsGenerationInfoDisabled::should_rehash_for_bug_detection_on_move(const ctrl_t *,size_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1020–1022

```
1021 Возвращает false
```

<a id="sym-2066341"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::maybe_increment_generation_on_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1023 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::maybe_increment_generation_on_insert()
```

AST · строки 1023–1023

```
1023 Пустое тело функции.
```

<a id="sym-2066342"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::increment_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1024 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::increment_generation()
```

AST · строки 1024–1024

```
1024 Пустое тело функции.
```

<a id="sym-2066343"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::reset_reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1025 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::reset_reserved_growth(size_t,size_t)
```

AST · строки 1025–1025

```
1025 Пустое тело функции.
```

<a id="sym-2066344"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1026 · function

```
size_t absl::container_internal::CommonFieldsGenerationInfoDisabled::reserved_growth() const
```

AST · строки 1026–1026

```
1026 Возвращает 0
```

<a id="sym-2066345"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::set_reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1027 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::set_reserved_growth(size_t)
```

AST · строки 1027–1027

```
1027 Пустое тело функции.
```

<a id="sym-2066346"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::reservation_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1028 · function

```
size_t absl::container_internal::CommonFieldsGenerationInfoDisabled::reservation_size() const
```

AST · строки 1028–1028

```
1028 Возвращает 0
```

<a id="sym-2066347"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::set_reservation_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1029 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::set_reservation_size(size_t)
```

AST · строки 1029–1029

```
1029 Пустое тело функции.
```

<a id="sym-2066348"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1030 · function

```
GenerationType absl::container_internal::CommonFieldsGenerationInfoDisabled::generation() const
```

AST · строки 1030–1030

```
1030 Возвращает 0
```

<a id="sym-2066349"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::set_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1031 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::set_generation(GenerationType)
```

AST · строки 1031–1031

```
1031 Пустое тело функции.
```

<a id="sym-2066350"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1032 · function

```
GenerationType * absl::container_internal::CommonFieldsGenerationInfoDisabled::generation_ptr() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1032–1032

```
1032 Возвращает nullptr
```

<a id="sym-2066351"></a>

## absl::container_internal::CommonFieldsGenerationInfoDisabled::set_generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1033 · function

```
void absl::container_internal::CommonFieldsGenerationInfoDisabled::set_generation_ptr(GenerationType *)
```

AST · строки 1033–1033

```
1033 Пустое тело функции.
```

<a id="sym-2066352"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::HashSetIteratorGenerationInfoEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1038 · prototype

```
absl::container_internal::HashSetIteratorGenerationInfoEnabled::HashSetIteratorGenerationInfoEnabled()
```

Явное объявление · строки 1038–1038

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066353"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::HashSetIteratorGenerationInfoEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1039 · function

```
absl::container_internal::HashSetIteratorGenerationInfoEnabled::HashSetIteratorGenerationInfoEnabled(const GenerationType * generation_ptr)
```

AST · строки 1039–1041

```
1041 Инициализирует — : generation_ptr_(generation_ptr), generation_(*generation_ptr)
1041 Пустое тело функции.
```

<a id="sym-2066354"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1043 · function

```
GenerationType absl::container_internal::HashSetIteratorGenerationInfoEnabled::generation() const
```

AST · строки 1043–1043

```
1043 Возвращает generation_
```

<a id="sym-2066355"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::reset_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1044 · function

```
void absl::container_internal::HashSetIteratorGenerationInfoEnabled::reset_generation()
```

AST · строки 1044–1044

```
1044 Записывает в generation_ значение *generation_ptr_
```

<a id="sym-2066356"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1045 · function

```
const GenerationType * absl::container_internal::HashSetIteratorGenerationInfoEnabled::generation_ptr() const
```

AST · строки 1045–1045

```
1045 Возвращает generation_ptr_
```

<a id="sym-2066357"></a>

## absl::container_internal::HashSetIteratorGenerationInfoEnabled::set_generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1046 · function

```
void absl::container_internal::HashSetIteratorGenerationInfoEnabled::set_generation_ptr(const GenerationType * ptr)
```

Выполняет присваивание generation_ptr_ из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1046–1046

```
1046 Записывает в generation_ptr_ значение ptr
```

<a id="sym-2066358"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::HashSetIteratorGenerationInfoDisabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1055 · prototype

```
absl::container_internal::HashSetIteratorGenerationInfoDisabled::HashSetIteratorGenerationInfoDisabled()
```

Явное объявление · строки 1055–1055

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066359"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::HashSetIteratorGenerationInfoDisabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1056 · function

```
absl::container_internal::HashSetIteratorGenerationInfoDisabled::HashSetIteratorGenerationInfoDisabled(const GenerationType *)
```

AST · строки 1056–1056

```
1056 Пустое тело функции.
```

<a id="sym-2066360"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1058 · function

```
GenerationType absl::container_internal::HashSetIteratorGenerationInfoDisabled::generation() const
```

AST · строки 1058–1058

```
1058 Возвращает 0
```

<a id="sym-2066361"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::reset_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1059 · function

```
void absl::container_internal::HashSetIteratorGenerationInfoDisabled::reset_generation()
```

AST · строки 1059–1059

```
1059 Пустое тело функции.
```

<a id="sym-2066362"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1060 · function

```
const GenerationType * absl::container_internal::HashSetIteratorGenerationInfoDisabled::generation_ptr() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1060–1060

```
1060 Возвращает nullptr
```

<a id="sym-2066363"></a>

## absl::container_internal::HashSetIteratorGenerationInfoDisabled::set_generation_ptr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1061 · function

```
void absl::container_internal::HashSetIteratorGenerationInfoDisabled::set_generation_ptr(const GenerationType *)
```

AST · строки 1061–1061

```
1061 Пустое тело функции.
```

<a id="sym-2066364"></a>

## absl::container_internal::GrowthInfo::GrowthInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1095 · prototype

```
absl::container_internal::GrowthInfo::GrowthInfo()
```

Явное объявление · строки 1095–1095

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066365"></a>

## absl::container_internal::GrowthInfo::InitGrowthLeftNoDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1099 · function

```
void absl::container_internal::GrowthInfo::InitGrowthLeftNoDeleted(size_t growth_left)
```

Выполняет присваивание growth_left_info_ из growth_left. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1099–1101

```
1100 Записывает в growth_left_info_ значение growth_left
```

<a id="sym-2066366"></a>

## absl::container_internal::GrowthInfo::OverwriteFullAsEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1104 · function

```
void absl::container_internal::GrowthInfo::OverwriteFullAsEmpty()
```

AST · строки 1104–1104

```
1104 Операция — ++growth_left_info_
```

<a id="sym-2066367"></a>

## absl::container_internal::GrowthInfo::OverwriteEmptyAsFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1107 · function

```
void absl::container_internal::GrowthInfo::OverwriteEmptyAsFull()
```

AST · строки 1107–1110

```
1108 Вызывает assert(GetGrowthLeft() > 0)
1109 Операция — --growth_left_info_
```

<a id="sym-2066368"></a>

## absl::container_internal::GrowthInfo::OverwriteManyEmptyAsFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1113 · function

```
void absl::container_internal::GrowthInfo::OverwriteManyEmptyAsFull(size_t cnt)
```

AST · строки 1113–1116

```
1114 Вызывает assert(GetGrowthLeft() >= cnt)
1115 Обновляет growth_left_info_ операцией -= с cnt
```

<a id="sym-2066369"></a>

## absl::container_internal::GrowthInfo::OverwriteControlAsFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1119 · function

```
void absl::container_internal::GrowthInfo::OverwriteControlAsFull(ctrl_t ctrl)
```

AST · строки 1119–1122

```
1120 Вызывает assert(GetGrowthLeft() >= static_cast<size_t>(IsEmpty(ctrl)))
1121 Обновляет growth_left_info_ операцией -= с static_cast<size_t>(IsEmpty(ctrl))
```

<a id="sym-2066370"></a>

## absl::container_internal::GrowthInfo::OverwriteFullAsDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1125 · function

```
void absl::container_internal::GrowthInfo::OverwriteFullAsDeleted()
```

AST · строки 1125–1125

```
1125 Обновляет growth_left_info_ операцией |= с kDeletedBit
```

<a id="sym-2066371"></a>

## absl::container_internal::GrowthInfo::HasNoDeletedAndGrowthLeft

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1130 · function

```
bool absl::container_internal::GrowthInfo::HasNoDeletedAndGrowthLeft() const
```

AST · строки 1130–1132

```
1131 Возвращает static_cast<std::make_signed_t<size_t>>(growth_left_info_) > 0
```

<a id="sym-2066372"></a>

## absl::container_internal::GrowthInfo::HasNoGrowthLeftAndNoDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1137 · function

```
bool absl::container_internal::GrowthInfo::HasNoGrowthLeftAndNoDeleted() const
```

Результат определяет оператор == для левого операнда growth_left_info_ и правого операнда 0.

AST · строки 1137–1137

```
1137 Возвращает growth_left_info_ == 0
```

<a id="sym-2066373"></a>

## absl::container_internal::GrowthInfo::HasNoDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1140 · function

```
bool absl::container_internal::GrowthInfo::HasNoDeleted() const
```

AST · строки 1140–1142

```
1141 Возвращает static_cast<std::make_signed_t<size_t>>(growth_left_info_) >= 0
```

<a id="sym-2066374"></a>

## absl::container_internal::GrowthInfo::GetGrowthLeft

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1145 · function

```
size_t absl::container_internal::GrowthInfo::GetGrowthLeft() const
```

AST · строки 1145–1145

```
1145 Возвращает growth_left_info_ & kGrowthLeftMask
```

<a id="sym-2066375"></a>

## absl::container_internal::IsValidCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1160 · function

```
bool absl::container_internal::IsValidCapacity(size_t n)
```

AST · строки 1160–1160

```
1160 Возвращает ((n + 1) & n) == 0 && n > 0
```

<a id="sym-2066376"></a>

## absl::container_internal::NumClonedBytes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1167 · function

```
size_t absl::container_internal::NumClonedBytes()
```

AST · строки 1167–1167

```
1167 Возвращает Group::kWidth - 1
```

<a id="sym-2066377"></a>

## absl::container_internal::NumControlBytes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1170 · function

```
size_t absl::container_internal::NumControlBytes(size_t capacity)
```

AST · строки 1170–1172

```
1171 Возвращает capacity + 1 + NumClonedBytes()
```

<a id="sym-2066378"></a>

## absl::container_internal::ControlOffset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1176 · function

```
size_t absl::container_internal::ControlOffset(bool has_infoz)
```

AST · строки 1176–1178

```
1177 Возвращает (has_infoz ? sizeof(HashtablezInfoHandle) : 0) + sizeof(GrowthInfo)
```

<a id="sym-2066379"></a>

## absl::container_internal::RawHashSetLayout::RawHashSetLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1183 · function

```
absl::container_internal::RawHashSetLayout::RawHashSetLayout(size_t capacity,size_t slot_align,bool has_infoz)
```

AST · строки 1183–1191

```
1184 Инициализирует — : capacity_(capacity), control_offset_(ControlOffset(has_infoz)), generation_offset_(control_offset_ + NumControlBytes(capacity)), slot_offset_( (generation_offset_ + NumGenerationBytes() + slot_align - 1) & (~slot_align + 1))
1190 Вызывает assert(IsValidCapacity(capacity))
```

<a id="sym-2066380"></a>

## absl::container_internal::RawHashSetLayout::capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1194 · function

```
size_t absl::container_internal::RawHashSetLayout::capacity() const
```

AST · строки 1194–1194

```
1194 Возвращает capacity_
```

<a id="sym-2066381"></a>

## absl::container_internal::RawHashSetLayout::control_offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1198 · function

```
size_t absl::container_internal::RawHashSetLayout::control_offset() const
```

AST · строки 1198–1198

```
1198 Возвращает control_offset_
```

<a id="sym-2066382"></a>

## absl::container_internal::RawHashSetLayout::generation_offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1202 · function

```
size_t absl::container_internal::RawHashSetLayout::generation_offset() const
```

AST · строки 1202–1202

```
1202 Возвращает generation_offset_
```

<a id="sym-2066383"></a>

## absl::container_internal::RawHashSetLayout::slot_offset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1206 · function

```
size_t absl::container_internal::RawHashSetLayout::slot_offset() const
```

AST · строки 1206–1206

```
1206 Возвращает slot_offset_
```

<a id="sym-2066384"></a>

## absl::container_internal::RawHashSetLayout::alloc_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1210 · function

```
size_t absl::container_internal::RawHashSetLayout::alloc_size(size_t slot_size) const
```

AST · строки 1210–1212

```
1211 Возвращает slot_offset_ + capacity_ * slot_size
```

<a id="sym-2066385"></a>

## absl::container_internal::SooCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1230 · function

```
size_t absl::container_internal::SooCapacity()
```

AST · строки 1230–1230

```
1230 Возвращает 1
```

<a id="sym-2066386"></a>

## absl::container_internal::MaybeInitializedPtr::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1256 · function

```
void * absl::container_internal::MaybeInitializedPtr::get() const
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 1256–1256

```
1256 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(p)
```

<a id="sym-2066387"></a>

## absl::container_internal::MaybeInitializedPtr::set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1257 · function

```
void absl::container_internal::MaybeInitializedPtr::set(void * ptr)
```

Выполняет присваивание p из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1257–1257

```
1257 Записывает в p значение ptr
```

<a id="sym-2066388"></a>

## absl::container_internal::HeapPtrs::HeapPtrs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1263 · prototype

```
absl::container_internal::HeapPtrs::HeapPtrs()
```

Явное объявление · строки 1263–1263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066389"></a>

## absl::container_internal::HeapPtrs::HeapPtrs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1264 · function

```
absl::container_internal::HeapPtrs::HeapPtrs(ctrl_t * c)
```

AST · строки 1264–1264

```
1264 Инициализирует — : control(c)
1264 Пустое тело функции.
```

<a id="sym-2066390"></a>

## absl::container_internal::HeapOrSoo::HeapOrSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1285 · prototype

```
absl::container_internal::HeapOrSoo::HeapOrSoo()
```

Явное объявление · строки 1285–1285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066391"></a>

## absl::container_internal::HeapOrSoo::HeapOrSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1286 · function

```
absl::container_internal::HeapOrSoo::HeapOrSoo(ctrl_t * c)
```

AST · строки 1286–1286

```
1286 Инициализирует — : heap(c)
1286 Пустое тело функции.
```

<a id="sym-2066392"></a>

## absl::container_internal::HeapOrSoo::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1288 · function

```
ctrl_t * & absl::container_internal::HeapOrSoo::control()
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами heap.control. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1288–1290

```
1289 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(heap.control)
```

<a id="sym-2066393"></a>

## absl::container_internal::HeapOrSoo::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1291 · function

```
ctrl_t * absl::container_internal::HeapOrSoo::control() const
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами heap.control. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1293

```
1292 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(heap.control)
```

<a id="sym-2066394"></a>

## absl::container_internal::HeapOrSoo::slot_array

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1294 · function

```
MaybeInitializedPtr & absl::container_internal::HeapOrSoo::slot_array()
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами heap.slot_array. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1294–1296

```
1295 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(heap.slot_array)
```

<a id="sym-2066395"></a>

## absl::container_internal::HeapOrSoo::slot_array

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1297 · function

```
MaybeInitializedPtr absl::container_internal::HeapOrSoo::slot_array() const
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами heap.slot_array. Сам вызов записан как отдельная инструкция.

AST · строки 1297–1299

```
1298 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(heap.slot_array)
```

<a id="sym-2066396"></a>

## absl::container_internal::HeapOrSoo::get_soo_data

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1300 · function

```
void * absl::container_internal::HeapOrSoo::get_soo_data()
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами soo_data. Сам вызов записан как отдельная инструкция.

AST · строки 1300–1302

```
1301 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(soo_data)
```

<a id="sym-2066397"></a>

## absl::container_internal::HeapOrSoo::get_soo_data

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1303 · function

```
const void * absl::container_internal::HeapOrSoo::get_soo_data() const
```

Передаёт управление ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN с аргументами soo_data. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1305

```
1304 Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED_RETURN(soo_data)
```

<a id="sym-2066398"></a>

## absl::container_internal::CommonFields::CommonFields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1316 · function

```
absl::container_internal::CommonFields::CommonFields()
```

AST · строки 1316–1316

```
1316 Инициализирует — : capacity_(0), size_(0), heap_or_soo_(EmptyGroup())
1316 Пустое тело функции.
```

<a id="sym-2066399"></a>

## absl::container_internal::CommonFields::CommonFields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1317 · function

```
absl::container_internal::CommonFields::CommonFields(soo_tag_t)
```

AST · строки 1317–1317

```
1317 Инициализирует — : capacity_(SooCapacity()), size_(0)
1317 Пустое тело функции.
```

<a id="sym-2066400"></a>

## absl::container_internal::CommonFields::CommonFields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1318 · function

```
absl::container_internal::CommonFields::CommonFields(full_soo_tag_t)
```

AST · строки 1318–1319

```
1319 Инициализирует — : capacity_(SooCapacity()), size_(size_t{1} << HasInfozShift())
1319 Пустое тело функции.
```

<a id="sym-2066401"></a>

## absl::container_internal::CommonFields::CommonFields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1322 · prototype

```
absl::container_internal::CommonFields::CommonFields(const CommonFields &)
```

Явное объявление · строки 1322–1322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2066402"></a>

## absl::container_internal::CommonFields::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1323 · prototype

```
CommonFields & absl::container_internal::CommonFields::operator =(const CommonFields &)
```

Явное объявление · строки 1323–1323

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2066403"></a>

## absl::container_internal::CommonFields::CommonFields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1326 · prototype

```
absl::container_internal::CommonFields::CommonFields(CommonFields && that)
```

Явное объявление · строки 1326–1326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066404"></a>

## absl::container_internal::CommonFields::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1327 · prototype

```
CommonFields & absl::container_internal::CommonFields::operator =(CommonFields &&)
```

Явное объявление · строки 1327–1327

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066405"></a>

## absl::container_internal::CommonFields::CreateDefault

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1330 · function

```
CommonFields absl::container_internal::CommonFields::CreateDefault()
```

AST · строки 1330–1332

```
1331 Возвращает kSooEnabled ? CommonFields{soo_tag_t{}} : CommonFields{}
```

<a id="sym-2066406"></a>

## absl::container_internal::CommonFields::soo_data

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1335 · function

```
const void * absl::container_internal::CommonFields::soo_data() const
```

Возвращает результат heap_or_soo_.get_soo_data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает heap_or_soo_.get_soo_data()
```

<a id="sym-2066407"></a>

## absl::container_internal::CommonFields::soo_data

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1336 · function

```
void * absl::container_internal::CommonFields::soo_data()
```

Возвращает результат heap_or_soo_.get_soo_data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1336

```
1336 Возвращает heap_or_soo_.get_soo_data()
```

<a id="sym-2066408"></a>

## absl::container_internal::CommonFields::heap_or_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1338 · function

```
HeapOrSoo absl::container_internal::CommonFields::heap_or_soo() const
```

AST · строки 1338–1338

```
1338 Возвращает heap_or_soo_
```

<a id="sym-2066409"></a>

## absl::container_internal::CommonFields::heap_or_soo_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1339 · function

```
const HeapOrSoo & absl::container_internal::CommonFields::heap_or_soo_ref() const
```

Границы Ctags · строки 1339–1339

```
1339 Возвращает heap_or_soo_
```

<a id="sym-2066410"></a>

## absl::container_internal::CommonFields::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1341 · function

```
ctrl_t * absl::container_internal::CommonFields::control() const
```

Возвращает результат heap_or_soo_.control без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает heap_or_soo_.control()
```

<a id="sym-2066411"></a>

## absl::container_internal::CommonFields::set_control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1342 · function

```
void absl::container_internal::CommonFields::set_control(ctrl_t * c)
```

AST · строки 1342–1342

```
1342 Записывает в heap_or_soo_.control() значение c
```

<a id="sym-2066412"></a>

## absl::container_internal::CommonFields::backing_array_start

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1343 · function

```
void * absl::container_internal::CommonFields::backing_array_start() const
```

AST · строки 1343–1347

```
1345 Вызывает assert(reinterpret_cast<uintptr_t>(control()) % alignof(size_t) == 0)
1346 Возвращает control() - ControlOffset(has_infoz())
```

<a id="sym-2066413"></a>

## absl::container_internal::CommonFields::slot_array

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1350 · function

```
void * absl::container_internal::CommonFields::slot_array() const
```

AST · строки 1350–1350

```
1350 Возвращает heap_or_soo_.slot_array().get()
```

<a id="sym-2066414"></a>

## absl::container_internal::CommonFields::slots_union

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1351 · function

```
MaybeInitializedPtr absl::container_internal::CommonFields::slots_union() const
```

Возвращает результат heap_or_soo_.slot_array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1351

```
1351 Возвращает heap_or_soo_.slot_array()
```

<a id="sym-2066415"></a>

## absl::container_internal::CommonFields::set_slots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1352 · function

```
void absl::container_internal::CommonFields::set_slots(void * s)
```

AST · строки 1352–1352

```
1352 Вызывает heap_or_soo_.slot_array().set(s)
```

<a id="sym-2066416"></a>

## absl::container_internal::CommonFields::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1355 · function

```
size_t absl::container_internal::CommonFields::size() const
```

AST · строки 1355–1355

```
1355 Возвращает size_ >> HasInfozShift()
```

<a id="sym-2066417"></a>

## absl::container_internal::CommonFields::set_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1356 · function

```
void absl::container_internal::CommonFields::set_size(size_t s)
```

AST · строки 1356–1358

```
1357 Записывает в size_ значение (s << HasInfozShift()) | (size_ & HasInfozMask())
```

<a id="sym-2066418"></a>

## absl::container_internal::CommonFields::set_empty_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1359 · function

```
void absl::container_internal::CommonFields::set_empty_soo()
```

AST · строки 1359–1362

```
1360 Вызывает AssertInSooMode()
1361 Записывает в size_ значение 0
```

<a id="sym-2066419"></a>

## absl::container_internal::CommonFields::set_full_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1363 · function

```
void absl::container_internal::CommonFields::set_full_soo()
```

AST · строки 1363–1366

```
1364 Вызывает AssertInSooMode()
1365 Записывает в size_ значение size_t{1} << HasInfozShift()
```

<a id="sym-2066420"></a>

## absl::container_internal::CommonFields::increment_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1367 · function

```
void absl::container_internal::CommonFields::increment_size()
```

AST · строки 1367–1370

```
1368 Вызывает assert(size() < capacity())
1369 Обновляет size_ операцией += с size_t{1} << HasInfozShift()
```

<a id="sym-2066421"></a>

## absl::container_internal::CommonFields::decrement_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1371 · function

```
void absl::container_internal::CommonFields::decrement_size()
```

AST · строки 1371–1374

```
1372 Вызывает assert(size() > 0)
1373 Обновляет size_ операцией -= с size_t{1} << HasInfozShift()
```

<a id="sym-2066422"></a>

## absl::container_internal::CommonFields::capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1377 · function

```
size_t absl::container_internal::CommonFields::capacity() const
```

AST · строки 1377–1377

```
1377 Возвращает capacity_
```

<a id="sym-2066423"></a>

## absl::container_internal::CommonFields::set_capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1378 · function

```
void absl::container_internal::CommonFields::set_capacity(size_t c)
```

AST · строки 1378–1381

```
1379 Вызывает assert(c == 0 || IsValidCapacity(c))
1380 Записывает в capacity_ значение c
```

<a id="sym-2066424"></a>

## absl::container_internal::CommonFields::growth_left

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1387 · function

```
size_t absl::container_internal::CommonFields::growth_left() const
```

AST · строки 1387–1387

```
1387 Возвращает growth_info().GetGrowthLeft()
```

<a id="sym-2066425"></a>

## absl::container_internal::CommonFields::growth_info

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1389 · function

```
GrowthInfo & absl::container_internal::CommonFields::growth_info()
```

Границы Ctags · строки 1389–1393

```
1390 Объявляет — auto* gl_ptr = reinterpret_cast<GrowthInfo*>(control()) - 1;
1391 Вызывает assert(reinterpret_cast<uintptr_t>(gl_ptr) % alignof(GrowthInfo) == 0)
1392 Возвращает *gl_ptr
```

<a id="sym-2066426"></a>

## absl::container_internal::CommonFields::growth_info

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1394 · function

```
GrowthInfo absl::container_internal::CommonFields::growth_info() const
```

AST · строки 1394–1396

```
1395 Возвращает const_cast<CommonFields*>(this)->growth_info()
```

<a id="sym-2066427"></a>

## absl::container_internal::CommonFields::has_infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1398 · function

```
bool absl::container_internal::CommonFields::has_infoz() const
```

AST · строки 1398–1400

```
1399 Возвращает ABSL_PREDICT_FALSE((size_ & HasInfozMask()) != 0)
```

<a id="sym-2066428"></a>

## absl::container_internal::CommonFields::set_has_infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1401 · function

```
void absl::container_internal::CommonFields::set_has_infoz(bool has_infoz)
```

AST · строки 1401–1403

```
1402 Записывает в size_ значение (size() << HasInfozShift()) | static_cast<size_t>(has_infoz)
```

<a id="sym-2066429"></a>

## absl::container_internal::CommonFields::infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1405 · function

```
HashtablezInfoHandle absl::container_internal::CommonFields::infoz()
```

AST · строки 1405–1409

```
1406 Возвращает has_infoz() ? *reinterpret_cast<HashtablezInfoHandle*>(backing_array_start()) : HashtablezInfoHandle()
```

<a id="sym-2066430"></a>

## absl::container_internal::CommonFields::set_infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1410 · function

```
void absl::container_internal::CommonFields::set_infoz(HashtablezInfoHandle infoz)
```

AST · строки 1410–1413

```
1411 Вызывает assert(has_infoz())
1412 Записывает в *reinterpret_cast<HashtablezInfoHandle*>(backing_array_start()) значение infoz
```

<a id="sym-2066431"></a>

## absl::container_internal::CommonFields::should_rehash_for_bug_detection_on_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1415 · function

```
bool absl::container_internal::CommonFields::should_rehash_for_bug_detection_on_insert() const
```

AST · строки 1415–1418

```
1416 Возвращает CommonFieldsGenerationInfo:: should_rehash_for_bug_detection_on_insert(control(), capacity())
```

<a id="sym-2066432"></a>

## absl::container_internal::CommonFields::should_rehash_for_bug_detection_on_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1419 · function

```
bool absl::container_internal::CommonFields::should_rehash_for_bug_detection_on_move() const
```

AST · строки 1419–1422

```
1420 Возвращает CommonFieldsGenerationInfo::should_rehash_for_bug_detection_on_move( control(), capacity())
```

<a id="sym-2066433"></a>

## absl::container_internal::CommonFields::reset_reserved_growth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1423 · function

```
void absl::container_internal::CommonFields::reset_reserved_growth(size_t reservation)
```

AST · строки 1423–1425

```
1424 Вызывает CommonFieldsGenerationInfo::reset_reserved_growth(reservation, size())
```

<a id="sym-2066434"></a>

## absl::container_internal::CommonFields::alloc_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1428 · function

```
size_t absl::container_internal::CommonFields::alloc_size(size_t slot_size,size_t slot_align) const
```

AST · строки 1428–1431

```
1429 Возвращает RawHashSetLayout(capacity(), slot_align, has_infoz()) .alloc_size(slot_size)
```

<a id="sym-2066435"></a>

## absl::container_internal::CommonFields::move_non_heap_or_soo_fields

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1434 · function

```
void absl::container_internal::CommonFields::move_non_heap_or_soo_fields(CommonFields & that)
```

AST · строки 1434–1439

```
1435 Записывает в static_cast<CommonFieldsGenerationInfo&>(*this) значение std::move(static_cast<CommonFieldsGenerationInfo&>(that))
1437 Записывает в capacity_ значение that.capacity_
1438 Записывает в size_ значение that.size_
```

<a id="sym-2066436"></a>

## absl::container_internal::CommonFields::TombstonesCount

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1442 · function

```
size_t absl::container_internal::CommonFields::TombstonesCount() const
```

AST · строки 1442–1445

```
1443 Возвращает static_cast<size_t>( std::count(control(), control() + capacity(), ctrl_t::kDeleted))
```

<a id="sym-2066437"></a>

## absl::container_internal::CommonFields::HasInfozShift

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1449 · function

```
size_t absl::container_internal::CommonFields::HasInfozShift()
```

AST · строки 1449–1449

```
1449 Возвращает 1
```

<a id="sym-2066438"></a>

## absl::container_internal::CommonFields::HasInfozMask

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1450 · function

```
size_t absl::container_internal::CommonFields::HasInfozMask()
```

AST · строки 1450–1452

```
1451 Возвращает (size_t{1} << HasInfozShift()) - 1
```

<a id="sym-2066439"></a>

## absl::container_internal::CommonFields::AssertInSooMode

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1456 · function

```
void absl::container_internal::CommonFields::AssertInSooMode() const
```

AST · строки 1456–1459

```
1457 Вызывает assert(capacity() == SooCapacity())
1458 Вызывает assert(!has_infoz())
```

<a id="sym-2066440"></a>

## absl::container_internal::NextCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1483 · function

```
size_t absl::container_internal::NextCapacity(size_t n)
```

AST · строки 1483–1486

```
1484 Вызывает assert(IsValidCapacity(n) || n == 0)
1485 Возвращает n * 2 + 1
```

<a id="sym-2066441"></a>

## absl::container_internal::ConvertDeletedToEmptyAndFullToDeleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1496 · prototype

```
void absl::container_internal::ConvertDeletedToEmptyAndFullToDeleted(ctrl_t * ctrl,size_t capacity)
```

Комментарий исходника

```
Applies the following mapping to every byte in the control array:
* kDeleted -> kEmpty
* kEmpty -> kEmpty
* _ -> kDeleted
PRECONDITION:
IsValidCapacity(capacity)
ctrl[capacity] == ctrl_t::kSentinel
ctrl[i] != ctrl_t::kSentinel for all i < capacity
```

<a id="sym-2066442"></a>

## absl::container_internal::NormalizeCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1499 · function

```
size_t absl::container_internal::NormalizeCapacity(size_t n)
```

AST · строки 1499–1501

```
1500 Возвращает n ? ~size_t{} >> countl_zero(n) : 1
```

<a id="sym-2066443"></a>

## absl::container_internal::CapacityToGrowth

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1513 · function

```
size_t absl::container_internal::CapacityToGrowth(size_t capacity)
```

AST · строки 1513–1521

```
1514 Вызывает assert(IsValidCapacity(capacity))
1516 Если (Group::kWidth == 8 && capacity == 7)
1518   Возвращает 6
1520 Возвращает capacity - capacity / 8
```

<a id="sym-2066444"></a>

## absl::container_internal::GrowthToLowerboundCapacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1528 · function

```
size_t absl::container_internal::GrowthToLowerboundCapacity(size_t growth)
```

AST · строки 1528–1535

```
1530 Если (Group::kWidth == 8 && growth == 7)
1532   Возвращает 8
1534 Возвращает growth + static_cast<size_t>((static_cast<int64_t>(growth) - 1) / 7)
```

<a id="sym-2066445"></a>

## absl::container_internal::SelectBucketCountForIterRange

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1538 · function

```
size_t absl::container_internal::SelectBucketCountForIterRange(InputIter first,InputIter last,size_t bucket_count)
```

AST · строки 1538–1551

```
1540 Если (bucket_count != 0)
1541   Возвращает bucket_count
1543 Операция — using InputIterCategory = typename std::iterator_traits<InputIter>::iterator_category;
1545 Если (std::is_base_of<std::random_access_iterator_tag, InputIterCategory>::value)
1547   Возвращает GrowthToLowerboundCapacity( static_cast<size_t>(std::distance(first, last)))
1550 Возвращает 0
```

<a id="sym-2066446"></a>

## absl::container_internal::SwisstableDebugEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1553 · function

```
bool absl::container_internal::SwisstableDebugEnabled()
```

AST · строки 1553–1560

```
1554 Ветка препроцессора — #if defined(ABSL_SWISSTABLE_ENABLE_GENERATIONS) || \
1556   Возвращает true
1557   Ветка препроцессора — #else
1558     Возвращает false
```

<a id="sym-2066447"></a>

## absl::container_internal::AssertIsFull

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1562 · function

```
void absl::container_internal::AssertIsFull(const ctrl_t * ctrl,GenerationType generation,const GenerationType * generation_ptr,const char * operation)
```

AST · строки 1562–1601

```
1565 Если (!SwisstableDebugEnabled())
1565   Завершает вызов без значения
1571 Если (ABSL_PREDICT_FALSE(ctrl == nullptr))
1572   Вызывает ABSL_RAW_LOG(FATAL, "%s called on end() iterator.", operation)
1574 Если (ABSL_PREDICT_FALSE(ctrl == EmptyGroup()))
1575   Вызывает ABSL_RAW_LOG(FATAL, "%s called on default-constructed iterator.", operation)
1578 Если (SwisstableGenerationsEnabled())
1579   Если (ABSL_PREDICT_FALSE(generation != *generation_ptr))
1580     Вызывает ABSL_RAW_LOG(FATAL, "%s called on invalid iterator. The table could have " "rehashed or moved since this iterator was initialized.", operation)
1585   Если (ABSL_PREDICT_FALSE(!IsFull(*ctrl)))
1586     Вызывает ABSL_RAW_LOG( FATAL, "%s called on invalid iterator. The element was likely erased.", operation)
1591 Иначе
1592   Если (ABSL_PREDICT_FALSE(!IsFull(*ctrl)))
1593     Вызывает ABSL_RAW_LOG( FATAL, "%s called on invalid iterator. The element might have been erased " "or the table might have rehashed. Consider running with " "--config=asan to diagnose rehashing issues.", operation)
```

<a id="sym-2066448"></a>

## absl::container_internal::AssertIsValidForComparison

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1604 · function

```
void absl::container_internal::AssertIsValidForComparison(const ctrl_t * ctrl,GenerationType generation,const GenerationType * generation_ptr)
```

AST · строки 1604–1627

```
1607 Если (!SwisstableDebugEnabled())
1607   Завершает вызов без значения
1608 Объявляет — const bool ctrl_is_valid_for_comparison = ctrl == nullptr || ctrl == EmptyGroup() || IsFull(*ctrl);
1610 Если (SwisstableGenerationsEnabled())
1611   Если (ABSL_PREDICT_FALSE(generation != *generation_ptr))
1612     Вызывает ABSL_RAW_LOG(FATAL, "Invalid iterator comparison. The table could have rehashed " "or moved since this iterator was initialized.")
1616   Если (ABSL_PREDICT_FALSE(!ctrl_is_valid_for_comparison))
1617     Вызывает ABSL_RAW_LOG( FATAL, "Invalid iterator comparison. The element was likely erased.")
1620 Иначе
1621   Вызывает ABSL_HARDENING_ASSERT( ctrl_is_valid_for_comparison && "Invalid iterator comparison. The element might have been erased or " "the table might have rehashed. Consider running with --config=asan to " "diagnose rehashing issues.")
```

<a id="sym-2066449"></a>

## absl::container_internal::AreItersFromSameContainer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1633 · function

```
bool absl::container_internal::AreItersFromSameContainer(const ctrl_t * ctrl_a,const ctrl_t * ctrl_b,const void * const & slot_a,const void * const & slot_b)
```

AST · строки 1633–1650

```
1638 Если (ctrl_a == nullptr || ctrl_b == nullptr)
1638   Возвращает true
1639 Объявляет — const bool a_is_soo = IsSooControl(ctrl_a);
1640 Если (a_is_soo != IsSooControl(ctrl_b))
1640   Возвращает false
1641 Если (a_is_soo)
1641   Возвращает slot_a == slot_b
1643 Объявляет — const void* low_slot = slot_a;
1644 Объявляет — const void* hi_slot = slot_b;
1645 Если (ctrl_a > ctrl_b)
1646   Вызывает std::swap(ctrl_a, ctrl_b)
1647   Вызывает std::swap(low_slot, hi_slot)
1649 Возвращает ctrl_b < low_slot && low_slot <= hi_slot
```

<a id="sym-2066450"></a>

## absl::container_internal::AssertSameContainer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1655 · function

```
void absl::container_internal::AssertSameContainer(const ctrl_t * ctrl_a,const ctrl_t * ctrl_b,const void * const & slot_a,const void * const & slot_b,const GenerationType * generation_ptr_a,const GenerationType * generation_ptr_b)
```

AST · строки 1655–1712

```
1660 Если (!SwisstableDebugEnabled())
1660   Завершает вызов без значения
1669 Объявляет — const auto fail_if = [](bool is_invalid, const char* message) { if (ABSL_PREDICT_FALSE(is_invalid)) { ABSL_RAW_LOG(FATAL, "Invalid iterator comparison. %s", message); } };
1675 Объявляет — const bool a_is_default = ctrl_a == EmptyGroup();
1676 Объявляет — const bool b_is_default = ctrl_b == EmptyGroup();
1677 Если (a_is_default && b_is_default)
1677   Завершает вызов без значения
1678 Вызывает fail_if(a_is_default != b_is_default, "Comparing default-constructed hashtable iterator with a " "non-default-constructed hashtable iterator.")
1682 Если (SwisstableGenerationsEnabled())
1683   Если (ABSL_PREDICT_TRUE(generation_ptr_a == generation_ptr_b))
1683     Завершает вызов без значения
1686   Объявляет — const bool a_is_soo = IsSooControl(ctrl_a);
1687   Объявляет — const bool b_is_soo = IsSooControl(ctrl_b);
1688   Вызывает fail_if(a_is_soo != b_is_soo || (a_is_soo && b_is_soo), "Comparing iterators from different hashtables.")
1691   Объявляет — const bool a_is_empty = IsEmptyGeneration(generation_ptr_a);
1692   Объявляет — const bool b_is_empty = IsEmptyGeneration(generation_ptr_b);
1693   Вызывает fail_if(a_is_empty != b_is_empty, "Comparing an iterator from an empty hashtable with an iterator " "from a non-empty hashtable.")
1696   Вызывает fail_if(a_is_empty && b_is_empty, "Comparing iterators from different empty hashtables.")
1699   Объявляет — const bool a_is_end = ctrl_a == nullptr;
1700   Объявляет — const bool b_is_end = ctrl_b == nullptr;
1701   Вызывает fail_if(a_is_end || b_is_end, "Comparing iterator with an end() iterator from a different " "hashtable.")
1704   Вызывает fail_if(true, "Comparing non-end() iterators from different hashtables.")
1705 Иначе
1706   Вызывает ABSL_HARDENING_ASSERT( AreItersFromSameContainer(ctrl_a, ctrl_b, slot_a, slot_b) && "Invalid iterator comparison. The iterators may be from different " "containers or the container might have rehashed or moved. Consider " "running with --config=asan to diagnose issues.")
```

<a id="sym-2066451"></a>

## absl::container_internal::AssertSameContainer::__anondde0574e0102

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1669 · function

```
absl::container_internal::AssertSameContainer::__anondde0574e0102(bool is_invalid, const char* message)
```

Лямбда AST · строки 1669–1673

```
1669 Захват лямбды — []
1670 Если (ABSL_PREDICT_FALSE(is_invalid))
1671   Вызывает ABSL_RAW_LOG(FATAL, "Invalid iterator comparison. %s", message)
```

<a id="sym-2066452"></a>

## absl::container_internal::is_small

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1731 · function

```
bool absl::container_internal::is_small(size_t capacity)
```

AST · строки 1731–1731

```
1731 Возвращает capacity < Group::kWidth - 1
```

<a id="sym-2066453"></a>

## absl::container_internal::is_single_group

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1735 · function

```
bool absl::container_internal::is_single_group(size_t capacity)
```

Результат определяет оператор <= для левого операнда capacity и правого операнда Group::kWidth.

AST · строки 1735–1737

```
1736 Возвращает capacity <= Group::kWidth
```

<a id="sym-2066454"></a>

## absl::container_internal::probe

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1740 · function

```
probe_seq<Group::kWidth> absl::container_internal::probe(const ctrl_t * ctrl,const size_t capacity,size_t hash)
```

AST · строки 1740–1743

```
1742 Возвращает probe_seq<Group::kWidth>(H1(hash, ctrl), capacity)
```

<a id="sym-2066455"></a>

## absl::container_internal::probe

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1744 · function

```
probe_seq<Group::kWidth> absl::container_internal::probe(const CommonFields & common,size_t hash)
```

AST · строки 1744–1746

```
1745 Возвращает probe(common.control(), common.capacity(), hash)
```

<a id="sym-2066456"></a>

## absl::container_internal::find_first_non_full

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1756 · function

```
FindInfo absl::container_internal::find_first_non_full(const CommonFields & common,size_t hash)
```

AST · строки 1756–1774

```
1757 Объявляет — auto seq = probe(common, hash);
1758 Объявляет — const ctrl_t* ctrl = common.control();
1759 Если (IsEmptyOrDeleted(ctrl[seq.offset()]) && !ShouldInsertBackwards(common.capacity(), hash, ctrl))
1761   Возвращает {seq.offset(), /*probe_length=*/0}
1763 Цикл с условием — while (true)
1764   Объявляет — GroupFullEmptyOrDeleted g{ctrl + seq.offset()};
1765   Объявляет — auto mask = g.MaskEmptyOrDeleted();
1766   Если (mask)
1767     Возвращает { seq.offset(GetInsertionOffset(mask, common.capacity(), hash, ctrl)), seq.index()}
1771   Вызывает seq.next()
1772   Вызывает assert(seq.index() <= common.capacity() && "full table!")
```

<a id="sym-2066457"></a>

## absl::container_internal::find_first_non_full_outofline

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1783 · prototype

```
FindInfo absl::container_internal::find_first_non_full_outofline(const CommonFields &,size_t)
```

Комментарий исходника

```
Non-inlined version of find_first_non_full for use in less
performance critical routines.
```

<a id="sym-2066458"></a>

## absl::container_internal::ResetGrowthLeft

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1785 · function

```
void absl::container_internal::ResetGrowthLeft(CommonFields & common)
```

AST · строки 1785–1788

```
1786 Вызывает common.growth_info().InitGrowthLeftNoDeleted( CapacityToGrowth(common.capacity()) - common.size())
```

<a id="sym-2066459"></a>

## absl::container_internal::ResetCtrl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1792 · function

```
void absl::container_internal::ResetCtrl(CommonFields & common,size_t slot_size)
```

AST · строки 1792–1799

```
1793 Объявляет — const size_t capacity = common.capacity();
1794 Объявляет — ctrl_t* ctrl = common.control();
1795 Вызывает std::memset(ctrl, static_cast<int8_t>(ctrl_t::kEmpty), capacity + 1 + NumClonedBytes())
1797 Записывает в ctrl[capacity] значение ctrl_t::kSentinel
1798 Вызывает SanitizerPoisonMemoryRegion(common.slot_array(), slot_size * capacity)
```

<a id="sym-2066460"></a>

## absl::container_internal::DoSanitizeOnSetCtrl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1802 · function

```
void absl::container_internal::DoSanitizeOnSetCtrl(const CommonFields & c,size_t i,ctrl_t h,size_t slot_size)
```

AST · строки 1802–1811

```
1804 Вызывает assert(i < c.capacity())
1805 Объявляет — auto* slot_i = static_cast<const char*>(c.slot_array()) + i * slot_size;
1806 Если (IsFull(h))
1807   Вызывает SanitizerUnpoisonMemoryRegion(slot_i, slot_size)
1808 Иначе
1809   Вызывает SanitizerPoisonMemoryRegion(slot_i, slot_size)
```

<a id="sym-2066461"></a>

## absl::container_internal::SetCtrl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1817 · function

```
void absl::container_internal::SetCtrl(const CommonFields & c,size_t i,ctrl_t h,size_t slot_size)
```

AST · строки 1817–1824

```
1819 Вызывает DoSanitizeOnSetCtrl(c, i, h, slot_size)
1820 Объявляет — ctrl_t* ctrl = c.control();
1821 Записывает в ctrl[i] значение h
1822 Записывает в ctrl[((i - NumClonedBytes()) & c.capacity()) + (NumClonedBytes() & c.capacity())] значение h
```

<a id="sym-2066462"></a>

## absl::container_internal::SetCtrl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1826 · function

```
void absl::container_internal::SetCtrl(const CommonFields & c,size_t i,h2_t h,size_t slot_size)
```

AST · строки 1826–1828

```
1827 Вызывает SetCtrl(c, i, static_cast<ctrl_t>(h), slot_size)
```

<a id="sym-2066463"></a>

## absl::container_internal::SetCtrlInSingleGroupTable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1832 · function

```
void absl::container_internal::SetCtrlInSingleGroupTable(const CommonFields & c,size_t i,ctrl_t h,size_t slot_size)
```

AST · строки 1832–1839

```
1834 Вызывает assert(is_single_group(c.capacity()))
1835 Вызывает DoSanitizeOnSetCtrl(c, i, h, slot_size)
1836 Объявляет — ctrl_t* ctrl = c.control();
1837 Записывает в ctrl[i] значение h
1838 Записывает в ctrl[i + c.capacity() + 1] значение h
```

<a id="sym-2066464"></a>

## absl::container_internal::SetCtrlInSingleGroupTable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1841 · function

```
void absl::container_internal::SetCtrlInSingleGroupTable(const CommonFields & c,size_t i,h2_t h,size_t slot_size)
```

AST · строки 1841–1844

```
1843 Вызывает SetCtrlInSingleGroupTable(c, i, static_cast<ctrl_t>(h), slot_size)
```

<a id="sym-2066465"></a>

## absl::container_internal::BackingArrayAlignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1847 · function

```
size_t absl::container_internal::BackingArrayAlignment(size_t align_of_slot)
```

AST · строки 1847–1849

```
1848 Возвращает (std::max)(align_of_slot, alignof(GrowthInfo))
```

<a id="sym-2066466"></a>

## absl::container_internal::SlotAddress

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1853 · function

```
void * absl::container_internal::SlotAddress(void * slot_array,size_t slot,size_t slot_size)
```

AST · строки 1853–1856

```
1854 Возвращает static_cast<void*>(static_cast<char*>(slot_array) + (slot * slot_size))
```

<a id="sym-2066467"></a>

## absl::container_internal::IterateOverFullSlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1862 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::container_internal::IterateOverFullSlots(const CommonFields & c,SlotType * slot,Callback cb)
```

AST с фрагментами · строки 1862–1905

```
1864 Объявляет — const size_t cap = c.capacity();
1865 Объявляет — const ctrl_t* ctrl = c.control();
1866 Если (is_small(cap))
1874   Вызывает assert(cap <= GroupPortableImpl::kWidth && "unexpectedly large small capacity")
1876   Операция — static_assert(Group::kWidth >= GroupPortableImpl::kWidth, "unexpected group width");
1880   Объявляет — const auto mask = GroupPortableImpl(ctrl + cap).MaskFull();
1881   Операция — --ctrl
1882   Операция — --slot
1883   Перебор — for (uint32_t i : mask)
1884     Вызывает cb(ctrl + i, slot + i)
1886   Завершает вызов без значения
1888 Объявляет — size_t remaining = c.size();
1889 Объявляет — ABSL_ATTRIBUTE_UNUSED const size_t original_size_for_assert = remaining;
1890 Цикл с условием — while (remaining != 0)
1891   Перебор — for (uint32_t i : GroupFullEmptyOrDeleted(ctrl).MaskFull())
1892     Вызывает assert(IsFull(ctrl[i]) && "hash table was modified unexpectedly")
1893     Вызывает cb(ctrl + i, slot + i)
1894     Операция — --remaining
1896   Обновляет ctrl операцией += с Group::kWidth
1897   Обновляет slot операцией += с Group::kWidth
1898   Вызывает assert((remaining == 0 || *(ctrl - 1) != ctrl_t::kSentinel) && "hash table was modified unexpectedly")
1903 Вызывает assert(original_size_for_assert >= c.size() && "hash table was modified unexpectedly")
```

<a id="sym-2066468"></a>

## absl::container_internal::ShouldSampleHashtablezInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1908 · function

```
bool absl::container_internal::ShouldSampleHashtablezInfo()
```

AST · строки 1908–1915

```
1914 Возвращает std::is_same<CharAlloc, std::allocator<char>>::value
```

<a id="sym-2066469"></a>

## absl::container_internal::SampleHashtablezInfo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1918 · function

```
HashtablezInfoHandle absl::container_internal::SampleHashtablezInfo(size_t sizeof_slot,size_t sizeof_key,size_t sizeof_value,size_t old_capacity,bool was_soo,HashtablezInfoHandle forced_infoz,CommonFields & c)
```

AST · строки 1918–1935

```
1923 Если (forced_infoz.IsSampled())
1923   Возвращает forced_infoz
1926 Если (kSooEnabled && was_soo && c.size() == 0)
1927   Возвращает Sample(sizeof_slot, sizeof_key, sizeof_value, SooCapacity())
1931 Если (!kSooEnabled && old_capacity == 0)
1932   Возвращает Sample(sizeof_slot, sizeof_key, sizeof_value, 0)
1934 Возвращает c.infoz()
```

<a id="sym-2066470"></a>

## absl::container_internal::HashSetResizeHelper::HashSetResizeHelper

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1943 · function

```
absl::container_internal::HashSetResizeHelper::HashSetResizeHelper(CommonFields & c,bool was_soo,bool had_soo_slot,HashtablezInfoHandle forced_infoz)
```

AST · строки 1943–1949

```
1945 Инициализирует — : old_capacity_(c.capacity()), had_infoz_(c.has_infoz()), was_soo_(was_soo), had_soo_slot_(had_soo_slot), forced_infoz_(forced_infoz)
1949 Пустое тело функции.
```

<a id="sym-2066471"></a>

## absl::container_internal::HashSetResizeHelper::FindFirstNonFullAfterResize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1958 · function

```
FindInfo absl::container_internal::HashSetResizeHelper::FindFirstNonFullAfterResize(const CommonFields & c,size_t old_capacity,size_t hash)
```

AST · строки 1958–1977

```
1961 Если (!IsGrowingIntoSingleGroupApplicable(old_capacity, c.capacity()))
1962   Возвращает find_first_non_full(c, hash)
1968 Объявляет — size_t offset = probe(c, hash).offset();
1971 Если (offset - (old_capacity + 1) >= old_capacity)
1973   Записывает в offset значение old_capacity / 2
1975 Вызывает assert(IsEmpty(c.control()[offset]))
1976 Возвращает FindInfo{offset, 0}
```

<a id="sym-2066472"></a>

## absl::container_internal::HashSetResizeHelper::old_heap_or_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1979 · function

```
HeapOrSoo & absl::container_internal::HashSetResizeHelper::old_heap_or_soo()
```

Границы Ctags · строки 1979–1979

```
1979 Возвращает old_heap_or_soo_
```

<a id="sym-2066473"></a>

## absl::container_internal::HashSetResizeHelper::old_soo_data

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1980 · function

```
void * absl::container_internal::HashSetResizeHelper::old_soo_data()
```

Возвращает результат old_heap_or_soo_.get_soo_data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1980–1980

```
1980 Возвращает old_heap_or_soo_.get_soo_data()
```

<a id="sym-2066474"></a>

## absl::container_internal::HashSetResizeHelper::old_ctrl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1981 · function

```
ctrl_t * absl::container_internal::HashSetResizeHelper::old_ctrl() const
```

AST · строки 1981–1984

```
1982 Вызывает assert(!was_soo_)
1983 Возвращает old_heap_or_soo_.control()
```

<a id="sym-2066475"></a>

## absl::container_internal::HashSetResizeHelper::old_slots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1985 · function

```
void * absl::container_internal::HashSetResizeHelper::old_slots() const
```

AST · строки 1985–1988

```
1986 Вызывает assert(!was_soo_)
1987 Возвращает old_heap_or_soo_.slot_array().get()
```

<a id="sym-2066476"></a>

## absl::container_internal::HashSetResizeHelper::old_capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1989 · function

```
size_t absl::container_internal::HashSetResizeHelper::old_capacity() const
```

AST · строки 1989–1989

```
1989 Возвращает old_capacity_
```

<a id="sym-2066477"></a>

## absl::container_internal::HashSetResizeHelper::SooSlotIndex

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 1996 · function

```
size_t absl::container_internal::HashSetResizeHelper::SooSlotIndex()
```

AST · строки 1996–1996

```
1996 Возвращает 1
```

<a id="sym-2066478"></a>

## absl::container_internal::HashSetResizeHelper::InitializeSlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2033 · function

```
ABSL_ATTRIBUTE_NOINLINE bool absl::container_internal::HashSetResizeHelper::InitializeSlots(CommonFields & c,Alloc alloc,ctrl_t soo_slot_h2,size_t key_size,size_t value_size)
```

AST · строки 2033–2085

```
2037 Вызывает assert(c.capacity())
2038 Объявляет — HashtablezInfoHandle infoz = ShouldSampleHashtablezInfo<Alloc>() ? SampleHashtablezInfo<SooEnabled>(SizeOfSlot, key_size, value_size, old_capacity_, was_soo_, forced_infoz_, c) : HashtablezInfoHandle{};
2045 Объявляет — const bool has_infoz = infoz.IsSampled();
2046 Объявляет — RawHashSetLayout layout(c.capacity(), AlignOfSlot, has_infoz);
2047 Объявляет — char* mem = static_cast<char*>(Allocate<BackingArrayAlignment(AlignOfSlot)>( &alloc, layout.alloc_size(SizeOfSlot)));
2049 Объявляет — const GenerationType old_generation = c.generation();
2050 Вызывает c.set_generation_ptr( reinterpret_cast<GenerationType*>(mem + layout.generation_offset()))
2052 Вызывает c.set_generation(NextGeneration(old_generation))
2053 Вызывает c.set_control(reinterpret_cast<ctrl_t*>(mem + layout.control_offset()))
2054 Вызывает c.set_slots(mem + layout.slot_offset())
2055 Вызывает ResetGrowthLeft(c)
2057 Объявляет — const bool grow_single_group = IsGrowingIntoSingleGroupApplicable(old_capacity_, layout.capacity());
2059 Если (SooEnabled && was_soo_ && grow_single_group)
2060   Вызывает InitControlBytesAfterSoo(c.control(), soo_slot_h2, layout.capacity())
2061   Если (TransferUsesMemcpy && had_soo_slot_)
2062     Вызывает TransferSlotAfterSoo(c, SizeOfSlot)
2065 Иначе
2065   Если ((SooEnabled || old_capacity_ != 0) && grow_single_group)
2066     Если (TransferUsesMemcpy)
2067       Вызывает GrowSizeIntoSingleGroupTransferable(c, SizeOfSlot)
2068       Вызывает DeallocateOld<AlignOfSlot>(alloc, SizeOfSlot)
2069     Иначе
2070       Вызывает GrowIntoSingleGroupShuffleControlBytes(c.control(), layout.capacity())
2072   Иначе
2073     Вызывает ResetCtrl(c, SizeOfSlot)
2076 Вызывает c.set_has_infoz(has_infoz)
2077 Если (has_infoz)
2078   Вызывает infoz.RecordStorageChanged(c.size(), layout.capacity())
2079   Если ((SooEnabled && was_soo_) || grow_single_group || old_capacity_ == 0)
2080     Вызывает infoz.RecordRehash(0)
2082   Вызывает c.set_infoz(infoz)
2084 Возвращает grow_single_group
```

<a id="sym-2066479"></a>

## absl::container_internal::HashSetResizeHelper::GrowSizeIntoSingleGroup

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2093 · function

```
void absl::container_internal::HashSetResizeHelper::GrowSizeIntoSingleGroup(CommonFields & c,Alloc & alloc_ref)
```

AST · строки 2093–2112

```
2094 Вызывает assert(old_capacity_ < Group::kWidth / 2)
2095 Вызывает assert(IsGrowingIntoSingleGroupApplicable(old_capacity_, c.capacity()))
2096 Операция — using slot_type = typename PolicyTraits::slot_type;
2097 Вызывает assert(is_single_group(c.capacity()))
2099 Объявляет — auto* new_slots = static_cast<slot_type*>(c.slot_array());
2100 Объявляет — auto* old_slots_ptr = static_cast<slot_type*>(old_slots());
2102 Объявляет — size_t shuffle_bit = old_capacity_ / 2 + 1;
2103 Цикл — for (size_t i = 0; i < old_capacity_; ++i)
2104   Если (IsFull(old_ctrl()[i]))
2105     Объявляет — size_t new_i = i ^ shuffle_bit;
2106     Вызывает SanitizerUnpoisonMemoryRegion(new_slots + new_i, sizeof(slot_type))
2107     Вызывает PolicyTraits::transfer(&alloc_ref, new_slots + new_i, old_slots_ptr + i)
2111 Вызывает PoisonSingleGroupEmptySlots(c, sizeof(slot_type))
```

<a id="sym-2066480"></a>

## absl::container_internal::HashSetResizeHelper::DeallocateOld

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2116 · function

```
void absl::container_internal::HashSetResizeHelper::DeallocateOld(CharAlloc alloc_ref,size_t slot_size)
```

AST · строки 2116–2122

```
2117 Вызывает SanitizerUnpoisonMemoryRegion(old_slots(), slot_size * old_capacity_)
2118 Объявляет — auto layout = RawHashSetLayout(old_capacity_, AlignOfSlot, had_infoz_);
2119 Вызывает Deallocate<BackingArrayAlignment(AlignOfSlot)>( &alloc_ref, old_ctrl() - layout.control_offset(), layout.alloc_size(slot_size))
```

<a id="sym-2066481"></a>

## absl::container_internal::HashSetResizeHelper::IsGrowingIntoSingleGroupApplicable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2126 · function

```
bool absl::container_internal::HashSetResizeHelper::IsGrowingIntoSingleGroupApplicable(size_t old_capacity,size_t new_capacity)
```

AST · строки 2126–2131

```
2130 Возвращает is_single_group(new_capacity) && old_capacity < new_capacity
```

<a id="sym-2066482"></a>

## absl::container_internal::HashSetResizeHelper::GrowSizeIntoSingleGroupTransferable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2136 · prototype

```
void absl::container_internal::HashSetResizeHelper::GrowSizeIntoSingleGroupTransferable(CommonFields & c,size_t slot_size)
```

Комментарий исходника

```
Relocates control bytes and slots into new single group for
transferable objects.
Must be called only if IsGrowingIntoSingleGroupApplicable returned true.
```

<a id="sym-2066483"></a>

## absl::container_internal::HashSetResizeHelper::TransferSlotAfterSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2141 · prototype

```
void absl::container_internal::HashSetResizeHelper::TransferSlotAfterSoo(CommonFields & c,size_t slot_size)
```

Комментарий исходника

```
If there was an SOO slot and slots are transferable, transfers the SOO slot
into the new heap allocation. Must be called only if
IsGrowingIntoSingleGroupApplicable returned true.
```

<a id="sym-2066484"></a>

## absl::container_internal::HashSetResizeHelper::GrowIntoSingleGroupShuffleControlBytes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2171 · prototype

```
void absl::container_internal::HashSetResizeHelper::GrowIntoSingleGroupShuffleControlBytes(ctrl_t * new_ctrl,size_t new_capacity) const
```

Комментарий исходника

```
Shuffle control bits deterministically to the next capacity.
Returns offset for newly added element with given hash.

PRECONDITIONs:
1. new_ctrl is allocated for new_capacity,
but not initialized.
2. new_capacity is a single group.

All elements are transferred into the first `old_capacity + 1` positions
of the new_ctrl. Elements are rotated by `old_capacity_ / 2 + 1` positions
in order to change an order and keep it non deterministic.
Although rotation itself deterministic, position of the new added element
will be based on `H1` and is not deterministic.

Examples:
S = kSentinel, E = kEmpty

old_ctrl = SEEEEEEEE...
new_ctrl = ESEEEEEEE...

old_ctrl = 0SEEEEEEE...
new_ctrl = E0ESE0EEE...

old_ctrl = 012S012EEEEEEEEE...
new_ctrl = 2E01EEES2E01EEE...

old_ctrl = 0123456S0123456EEEEEEEEEEE...
new_ctrl = 456E0123EEEEEES456E0123EEE...
```

<a id="sym-2066485"></a>

## absl::container_internal::HashSetResizeHelper::InitControlBytesAfterSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2178 · prototype

```
void absl::container_internal::HashSetResizeHelper::InitControlBytesAfterSoo(ctrl_t * new_ctrl,ctrl_t h2,size_t new_capacity)
```

Комментарий исходника

```
If the table was SOO, initializes new control bytes. `h2` is the control
byte corresponding to the full slot. Must be called only if
IsGrowingIntoSingleGroupApplicable returned true.
Requires: `had_soo_slot_ || h2 == ctrl_t::kEmpty`.
```

<a id="sym-2066486"></a>

## absl::container_internal::HashSetResizeHelper::GrowIntoSingleGroupShuffleTransferableSlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2194 · prototype

```
void absl::container_internal::HashSetResizeHelper::GrowIntoSingleGroupShuffleTransferableSlots(void * new_slots,size_t slot_size) const
```

Комментарий исходника

```
Shuffle trivially transferable slots in the way consistent with
GrowIntoSingleGroupShuffleControlBytes.

PRECONDITIONs:
1. old_capacity must be non-zero.
2. new_ctrl is fully initialized using
GrowIntoSingleGroupShuffleControlBytes.
3. new_slots is allocated and *not* poisoned.

POSTCONDITIONS:
1. new_slots are transferred from old_slots_ consistent with
GrowIntoSingleGroupShuffleControlBytes.
2. Empty new_slots are *not* poisoned.
```

<a id="sym-2066487"></a>

## absl::container_internal::HashSetResizeHelper::PoisonSingleGroupEmptySlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2204 · function

```
void absl::container_internal::HashSetResizeHelper::PoisonSingleGroupEmptySlots(CommonFields & c,size_t slot_size) const
```

AST · строки 2204–2212

```
2206 Цикл — for (size_t i = 0; i < c.capacity(); ++i)
2207   Если (!IsFull(c.control()[i]))
2208     Вызывает SanitizerPoisonMemoryRegion(SlotAddress(c.slot_array(), i, slot_size), slot_size)
```

<a id="sym-2066488"></a>

## absl::container_internal::PrepareInsertCommon

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2223 · function

```
void absl::container_internal::PrepareInsertCommon(CommonFields & common)
```

AST · строки 2223–2226

```
2224 Вызывает common.increment_size()
2225 Вызывает common.maybe_increment_generation_on_insert()
```

<a id="sym-2066489"></a>

## absl::container_internal::PrepareInsertAfterSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2229 · prototype

```
size_t absl::container_internal::PrepareInsertAfterSoo(size_t hash,size_t slot_size,CommonFields & common)
```

Комментарий исходника

```
Like prepare_insert, but for the case of inserting into a full SOO table.
```

<a id="sym-2066490"></a>

## absl::container_internal::ClearBackingArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2260 · prototype

```
void absl::container_internal::ClearBackingArray(CommonFields & c,const PolicyFunctions & policy,bool reuse,bool soo_enabled)
```

Комментарий исходника

```
ClearBackingArray clears the backing array, either modifying it in place,
or creating a new one based on the value of "reuse".
REQUIRES: c.capacity > 0
```

<a id="sym-2066491"></a>

## absl::container_internal::EraseMetaOnly

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2264 · prototype

```
void absl::container_internal::EraseMetaOnly(CommonFields & c,size_t index,size_t slot_size)
```

Комментарий исходника

```
Type-erased version of raw_hash_set::erase_meta_only.
```

<a id="sym-2066492"></a>

## absl::container_internal::DeallocateStandard

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2271 · function

```
ABSL_ATTRIBUTE_NOINLINE void absl::container_internal::DeallocateStandard(CommonFields & common,const PolicyFunctions & policy)
```

AST · строки 2271–2282

```
2274 Вызывает SanitizerUnpoisonMemoryRegion(common.slot_array(), policy.slot_size * common.capacity())
2277 Объявляет — std::allocator<char> alloc;
2278 Вызывает common.infoz().Unregister()
2279 Вызывает Deallocate<BackingArrayAlignment(AlignOfSlot)>( &alloc, common.backing_array_start(), common.alloc_size(policy.slot_size, AlignOfSlot))
```

<a id="sym-2066493"></a>

## absl::container_internal::TransferRelocatable

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2288 · function

```
ABSL_ATTRIBUTE_NOINLINE void absl::container_internal::TransferRelocatable(void *,void * dst,void * src)
```

Передаёт управление memcpy с аргументами dst, src, SizeOfSlot. Сам вызов записан как отдельная инструкция.

AST · строки 2288–2290

```
2289 Вызывает memcpy(dst, src, SizeOfSlot)
```

<a id="sym-2066494"></a>

## absl::container_internal::GetHashRefForEmptyHasher

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2293 · prototype

```
const void * absl::container_internal::GetHashRefForEmptyHasher(const CommonFields & common)
```

Комментарий исходника

```
Type erased raw_hash_set::get_hash_ref_fn for the empty hash function case.
```

<a id="sym-2066495"></a>

## absl::container_internal::PrepareInsertNonSoo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2310 · prototype

```
size_t absl::container_internal::PrepareInsertNonSoo(CommonFields & common,size_t hash,FindInfo target,const PolicyFunctions & policy)
```

Комментарий исходника

```
Given the hash of a value not currently in the table and the first empty
slot in the probe sequence, finds a viable slot index to insert it at.

In case there's no space left, the table can be resized or rehashed
(for tables with deleted slots, see FindInsertPositionWithGrowthOrRehash).

In the case of absence of deleted slots and positive growth_left, the element
can be inserted in the provided `target` position.

When the table has deleted slots (according to GrowthInfo), the target
position will be searched one more time using `find_first_non_full`.

REQUIRES: Table is not SOO.
REQUIRES: At least one non-full slot available.
REQUIRES: `target` is a valid empty position to insert.
```

<a id="sym-2066496"></a>

## absl::container_internal::raw_hash_set::SooEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2373 · function

```
bool absl::container_internal::raw_hash_set::SooEnabled()
```

AST · строки 2373–2377

```
2374 Возвращает PolicyTraits::soo_enabled() && sizeof(slot_type) <= sizeof(HeapOrSoo) && alignof(slot_type) <= alignof(HeapOrSoo)
```

<a id="sym-2066497"></a>

## absl::container_internal::raw_hash_set::fits_in_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2380 · function

```
bool absl::container_internal::raw_hash_set::fits_in_soo(size_t size) const
```

AST · строки 2380–2382

```
2381 Возвращает SooEnabled() && size <= SooCapacity()
```

<a id="sym-2066498"></a>

## absl::container_internal::raw_hash_set::is_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2384 · function

```
bool absl::container_internal::raw_hash_set::is_soo() const
```

AST · строки 2384–2384

```
2384 Возвращает fits_in_soo(capacity())
```

<a id="sym-2066499"></a>

## absl::container_internal::raw_hash_set::is_full_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2385 · function

```
bool absl::container_internal::raw_hash_set::is_full_soo() const
```

AST · строки 2385–2385

```
2385 Возвращает is_soo() && !empty()
```

<a id="sym-2066500"></a>

## absl::container_internal::raw_hash_set::KeyTypeCanBeHashed

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2388 · prototype

```
decltype(h (k)) absl::container_internal::raw_hash_set::KeyTypeCanBeHashed(const Hash & h,const key_type & k)
```

Комментарий исходника

```
Give an early error when key_type is not hashable/eq.
```

<a id="sym-2066501"></a>

## absl::container_internal::raw_hash_set::KeyTypeCanBeEq

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2389 · prototype

```
decltype(eq (k,k)) absl::container_internal::raw_hash_set::KeyTypeCanBeEq(const Eq & eq,const key_type & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-2066502"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2451 · function

```
absl::container_internal::raw_hash_set::iterator::iterator()
```

AST · строки 2451–2451

```
2451 Пустое тело функции.
```

<a id="sym-2066503"></a>

## absl::container_internal::raw_hash_set::iterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2454 · function

```
reference absl::container_internal::raw_hash_set::iterator::operator *() const
```

AST · строки 2454–2457

```
2455 Вызывает AssertIsFull(ctrl_, generation(), generation_ptr(), "operator*()")
2456 Возвращает unchecked_deref()
```

<a id="sym-2066504"></a>

## absl::container_internal::raw_hash_set::iterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2460 · function

```
pointer absl::container_internal::raw_hash_set::iterator::operator ->() const
```

AST с фрагментами · строки 2460–2463

```
2461 Вызывает AssertIsFull(ctrl_, generation(), generation_ptr(), "operator->")
2462 Возвращает &operator*()
```

<a id="sym-2066505"></a>

## absl::container_internal::raw_hash_set::iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2466 · function

```
iterator & absl::container_internal::raw_hash_set::iterator::operator ++()
```

Границы Ctags · строки 2466–2473

```
2467 Вызывает AssertIsFull(ctrl_, generation(), generation_ptr(), "operator++")
2468 Операция — ++ctrl_
2469 Операция — ++slot_
2470 Вызывает skip_empty_or_deleted()
2471 Если (ABSL_PREDICT_FALSE(*ctrl_ == ctrl_t::kSentinel))
2471   Записывает в ctrl_ значение nullptr
2472 Возвращает *this
```

<a id="sym-2066506"></a>

## absl::container_internal::raw_hash_set::iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2475 · function

```
iterator absl::container_internal::raw_hash_set::iterator::operator ++(int)
```

AST · строки 2475–2479

```
2476 Объявляет — auto tmp = *this;
2477 Операция — ++*this
2478 Возвращает tmp
```

<a id="sym-2066507"></a>

## absl::container_internal::raw_hash_set::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2481 · function

```
bool absl::container_internal::raw_hash_set::operator ==(const iterator & a,const iterator & b)
```

AST · строки 2481–2487

```
2482 Вызывает AssertIsValidForComparison(a.ctrl_, a.generation(), a.generation_ptr())
2483 Вызывает AssertIsValidForComparison(b.ctrl_, b.generation(), b.generation_ptr())
2484 Вызывает AssertSameContainer(a.ctrl_, b.ctrl_, a.slot_, b.slot_, a.generation_ptr(), b.generation_ptr())
2486 Возвращает a.ctrl_ == b.ctrl_
```

<a id="sym-2066508"></a>

## absl::container_internal::raw_hash_set::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2488 · function

```
bool absl::container_internal::raw_hash_set::operator !=(const iterator & a,const iterator & b)
```

AST · строки 2488–2490

```
2489 Возвращает !(a == b)
```

<a id="sym-2066509"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2493 · function

```
absl::container_internal::raw_hash_set::iterator::iterator(ctrl_t * ctrl,slot_type * slot,const GenerationType * generation_ptr)
```

AST · строки 2493–2501

```
2495 Инициализирует — : HashSetIteratorGenerationInfo(generation_ptr), ctrl_(ctrl), slot_(slot)
2500 Вызывает ABSL_ASSUME(ctrl != nullptr)
```

<a id="sym-2066510"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2505 · function

```
absl::container_internal::raw_hash_set::iterator::iterator(ctrl_t * ctrl,MaybeInitializedPtr slot,const GenerationType * generation_ptr)
```

AST · строки 2505–2513

```
2507 Инициализирует — : HashSetIteratorGenerationInfo(generation_ptr), ctrl_(ctrl), slot_(to_slot(slot.get()))
2512 Вызывает ABSL_ASSUME(ctrl != nullptr)
```

<a id="sym-2066511"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2515 · function

```
absl::container_internal::raw_hash_set::iterator::iterator(const GenerationType * generation_ptr)
```

AST · строки 2515–2516

```
2516 Инициализирует — : HashSetIteratorGenerationInfo(generation_ptr), ctrl_(nullptr)
2516 Пустое тело функции.
```

<a id="sym-2066512"></a>

## absl::container_internal::raw_hash_set::iterator::skip_empty_or_deleted

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2520 · function

```
void absl::container_internal::raw_hash_set::iterator::skip_empty_or_deleted()
```

AST · строки 2520–2527

```
2521 Цикл с условием — while (IsEmptyOrDeleted(*ctrl_))
2522   Объявляет — uint32_t shift = GroupFullEmptyOrDeleted{ctrl_}.CountLeadingEmptyOrDeleted();
2524   Обновляет ctrl_ операцией += с shift
2525   Обновляет slot_ операцией += с shift
```

<a id="sym-2066513"></a>

## absl::container_internal::raw_hash_set::iterator::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2529 · function

```
ctrl_t * absl::container_internal::raw_hash_set::iterator::control() const
```

AST · строки 2529–2529

```
2529 Возвращает ctrl_
```

<a id="sym-2066514"></a>

## absl::container_internal::raw_hash_set::iterator::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2530 · function

```
slot_type * absl::container_internal::raw_hash_set::iterator::slot() const
```

AST · строки 2530–2530

```
2530 Возвращает slot_
```

<a id="sym-2066515"></a>

## absl::container_internal::raw_hash_set::iterator::unchecked_equals

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2545 · function

```
bool absl::container_internal::raw_hash_set::iterator::unchecked_equals(const iterator & b)
```

AST · строки 2545–2545

```
2545 Возвращает ctrl_ == b.control()
```

<a id="sym-2066516"></a>

## absl::container_internal::raw_hash_set::iterator::unchecked_deref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2549 · function

```
reference absl::container_internal::raw_hash_set::iterator::unchecked_deref() const
```

Возвращает результат PolicyTraits::element с аргументами slot_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2549–2549

```
2549 Возвращает PolicyTraits::element(slot_)
```

<a id="sym-2066517"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2565 · prototype

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator()
```

Явное объявление · строки 2565–2565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066518"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2567 · function

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator(iterator i)
```

AST · строки 2567–2567

```
2567 Инициализирует — : inner_(std::move(i))
2567 Пустое тело функции.
```

<a id="sym-2066519"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2569 · function

```
reference absl::container_internal::raw_hash_set::const_iterator::operator *() const
```

AST · строки 2569–2569

```
2569 Возвращает *inner_
```

<a id="sym-2066520"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2570 · function

```
pointer absl::container_internal::raw_hash_set::const_iterator::operator ->() const
```

AST с фрагментами · строки 2570–2570

```
2570 Возвращает inner_.operator->()
```

<a id="sym-2066521"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2572 · function

```
const_iterator & absl::container_internal::raw_hash_set::const_iterator::operator ++()
```

Границы Ctags · строки 2572–2575

```
2573 Операция — ++inner_
2574 Возвращает *this
```

<a id="sym-2066522"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2576 · function

```
const_iterator absl::container_internal::raw_hash_set::const_iterator::operator ++(int)
```

AST · строки 2576–2576

```
2576 Возвращает inner_++
```

<a id="sym-2066523"></a>

## absl::container_internal::raw_hash_set::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2578 · function

```
bool absl::container_internal::raw_hash_set::operator ==(const const_iterator & a,const const_iterator & b)
```

Результат определяет оператор == для левого операнда a.inner_ и правого операнда b.inner_.

AST · строки 2578–2580

```
2579 Возвращает a.inner_ == b.inner_
```

<a id="sym-2066524"></a>

## absl::container_internal::raw_hash_set::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2581 · function

```
bool absl::container_internal::raw_hash_set::operator !=(const const_iterator & a,const const_iterator & b)
```

AST · строки 2581–2583

```
2582 Возвращает !(a == b)
```

<a id="sym-2066525"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2586 · function

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator(const ctrl_t * ctrl,const slot_type * slot,const GenerationType * gen)
```

AST · строки 2586–2589

```
2588 Инициализирует — : inner_(const_cast<ctrl_t*>(ctrl), const_cast<slot_type*>(slot), gen)
2588 Пустое тело функции.
```

<a id="sym-2066526"></a>

## absl::container_internal::raw_hash_set::const_iterator::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2590 · function

```
ctrl_t * absl::container_internal::raw_hash_set::const_iterator::control() const
```

Возвращает результат inner_.control без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2590–2590

```
2590 Возвращает inner_.control()
```

<a id="sym-2066527"></a>

## absl::container_internal::raw_hash_set::const_iterator::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2591 · function

```
slot_type * absl::container_internal::raw_hash_set::const_iterator::slot() const
```

Возвращает результат inner_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2591–2591

```
2591 Возвращает inner_.slot()
```

<a id="sym-2066528"></a>

## absl::container_internal::raw_hash_set::const_iterator::unchecked_equals

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2595 · function

```
bool absl::container_internal::raw_hash_set::const_iterator::unchecked_equals(const const_iterator & b)
```

Возвращает результат inner_.unchecked_equals с аргументами b.inner_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2595–2597

```
2596 Возвращает inner_.unchecked_equals(b.inner_)
```

<a id="sym-2066529"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2605 · function

```
absl::container_internal::raw_hash_set::raw_hash_set()
```

AST · строки 2605–2608

```
2608 Пустое тело функции.
```

<a id="sym-2066530"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2610 · function

```
ABSL_ATTRIBUTE_NOINLINE absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

Границы Ctags · строки 2610–2619

```
2616 Если (bucket_count > (SooEnabled() ? SooCapacity() : 0))
2617   Вызывает resize(NormalizeCapacity(bucket_count))
```

<a id="sym-2066531"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2621 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 2621–2623

```
2623 Инициализирует — : raw_hash_set(bucket_count, hash, key_equal(), alloc)
2623 Пустое тело функции.
```

<a id="sym-2066532"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2625 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const allocator_type & alloc)
```

AST · строки 2625–2626

```
2626 Инициализирует — : raw_hash_set(bucket_count, hasher(), key_equal(), alloc)
2626 Пустое тело функции.
```

<a id="sym-2066533"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2628 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const allocator_type & alloc)
```

AST · строки 2628–2629

```
2629 Инициализирует — : raw_hash_set(0, hasher(), key_equal(), alloc)
2629 Пустое тело функции.
```

<a id="sym-2066534"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2632 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 2632–2638

```
2635 Инициализирует — : raw_hash_set(SelectBucketCountForIterRange(first, last, bucket_count), hash, eq, alloc)
2637 Вызывает insert(first, last)
```

<a id="sym-2066535"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2641 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 2641–2643

```
2643 Инициализирует — : raw_hash_set(first, last, bucket_count, hash, key_equal(), alloc)
2643 Пустое тело функции.
```

<a id="sym-2066536"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2646 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 2646–2648

```
2648 Инициализирует — : raw_hash_set(first, last, bucket_count, hasher(), key_equal(), alloc)
2648 Пустое тело функции.
```

<a id="sym-2066537"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2651 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,const allocator_type & alloc)
```

AST · строки 2651–2652

```
2652 Инициализирует — : raw_hash_set(first, last, 0, hasher(), key_equal(), alloc)
2652 Пустое тело функции.
```

<a id="sym-2066538"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2676 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 2676–2679

```
2679 Инициализирует — : raw_hash_set(init.begin(), init.end(), bucket_count, hash, eq, alloc)
2679 Пустое тело функции.
```

<a id="sym-2066539"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2681 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 2681–2684

```
2684 Инициализирует — : raw_hash_set(init.begin(), init.end(), bucket_count, hash, eq, alloc)
2684 Пустое тело функции.
```

<a id="sym-2066540"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2687 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 2687–2689

```
2689 Инициализирует — : raw_hash_set(init, bucket_count, hash, key_equal(), alloc)
2689 Пустое тело функции.
```

<a id="sym-2066541"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2691 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 2691–2693

```
2693 Инициализирует — : raw_hash_set(init, bucket_count, hash, key_equal(), alloc)
2693 Пустое тело функции.
```

<a id="sym-2066542"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2696 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 2696–2698

```
2698 Инициализирует — : raw_hash_set(init, bucket_count, hasher(), key_equal(), alloc)
2698 Пустое тело функции.
```

<a id="sym-2066543"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2700 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 2700–2702

```
2702 Инициализирует — : raw_hash_set(init, bucket_count, hasher(), key_equal(), alloc)
2702 Пустое тело функции.
```

<a id="sym-2066544"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2705 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,const allocator_type & alloc)
```

AST · строки 2705–2706

```
2706 Инициализирует — : raw_hash_set(init, 0, hasher(), key_equal(), alloc)
2706 Пустое тело функции.
```

<a id="sym-2066545"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2708 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 2708–2710

```
2710 Инициализирует — : raw_hash_set(init, 0, hasher(), key_equal(), alloc)
2710 Пустое тело функции.
```

<a id="sym-2066546"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2712 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const raw_hash_set & that)
```

AST · строки 2712–2714

```
2713 Инициализирует — : raw_hash_set(that, AllocTraits::select_on_container_copy_construction( that.alloc_ref()))
2714 Пустое тело функции.
```

<a id="sym-2066547"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2716 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const raw_hash_set & that,const allocator_type & a)
```

AST с фрагментами · строки 2716–2780

```
2717 Инициализирует — : raw_hash_set(GrowthToLowerboundCapacity(that.size()), that.hash_ref(), that.eq_ref(), a)
2719 Объявляет — const size_t size = that.size();
2720 Если (size == 0)
2721   Завершает вызов без значения
2725 Если (fits_in_soo(size))
2726   Вызывает assert(size == 1)
2727   Вызывает common().set_full_soo()
2728   Вызывает emplace_at(soo_iterator(), *that.begin())
2729   Объявляет — const HashtablezInfoHandle infoz = try_sample_soo();
2730   Если (infoz.IsSampled())
2730     Вызывает resize_with_soo_infoz(infoz)
2731   Завершает вызов без значения
2733 Вызывает assert(!that.is_soo())
2734 Объявляет — const size_t cap = capacity();
2744 Объявляет — size_t offset = cap;
2745 Объявляет — const size_t shift = is_single_group(cap) ? (PerTableSalt(control()) | 1) : 0;
2747 Вызывает IterateOverFullSlots( that.common(), that.slot_array(), [&](const ctrl_t* that_ctrl, slot_type* that_slot) ABSL_ATTRIBUTE_ALWAYS_INLINE { if (shift == 0) { // Big tables case. Position must be searched via probing. // The table is guaranteed to be empty, so we can do faster than // a full `insert`. const size_t hash = PolicyTraits::apply( HashElement{hash_ref()}, PolicyTraits::element(that_slot)); FindInfo target = find_first_non_full_outofline(common(), hash); infoz().RecordInsert(hash, target.probe_length); offset = target.offset; } else { // Small tables case. Next position is computed via shift. offset = (offset + shift) & cap; } const h2_t h2 = static_cast<h2_t>(*that_ctrl); assert( // We rely that hash is not changed for small tables. H2(PolicyTraits::apply(HashElement{hash_ref()}, PolicyTraits::element(that_slot))) == h2 && "hash function value changed unexpectedly during the copy"); SetCtrl(common(), offset, h2, sizeof(slot_type)); emplace_at(iterator_at(offset), PolicyTraits::element(that_slot)); common().maybe_increment_generation_on_insert(); })
2773 Если (shift != 0)
2776   Вызывает infoz().RecordStorageChanged(size, cap)
2778 Вызывает common().set_size(size)
2779 Вызывает growth_info().OverwriteManyEmptyAsFull(size)
```

<a id="sym-2066548"></a>

## absl::container_internal::raw_hash_set::raw_hash_set::__anondde0574e0302

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2750 · function

```
absl::container_internal::raw_hash_set::raw_hash_set::__anondde0574e0302(const ctrl_t* that_ctrl, slot_type* that_slot)
```

Лямбда AST · строки 2750–2772

```
2749 Захват лямбды — [&]
2751 Если (shift == 0)
2755   Объявляет — const size_t hash = PolicyTraits::apply( HashElement{hash_ref()}, PolicyTraits::element(that_slot));
2757   Объявляет — FindInfo target = find_first_non_full_outofline(common(), hash);
2758   Вызывает infoz().RecordInsert(hash, target.probe_length)
2759   Записывает в offset значение target.offset
2760 Иначе
2762   Записывает в offset значение (offset + shift) & cap
2764 Объявляет — const h2_t h2 = static_cast<h2_t>(*that_ctrl);
2765 Вызывает assert( // We rely that hash is not changed for small tables. H2(PolicyTraits::apply(HashElement{hash_ref()}, PolicyTraits::element(that_slot))) == h2 && "hash function value changed unexpectedly during the copy")
2769 Вызывает SetCtrl(common(), offset, h2, sizeof(slot_type))
2770 Вызывает emplace_at(iterator_at(offset), PolicyTraits::element(that_slot))
2771 Вызывает common().maybe_increment_generation_on_insert()
```

<a id="sym-2066549"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2782 · function

```
ABSL_ATTRIBUTE_NOINLINE absl::container_internal::raw_hash_set::raw_hash_set(raw_hash_set && that)
```

Границы Ctags · строки 2782–2800

```
2795 Если (!PolicyTraits::transfer_uses_memcpy() && that.is_full_soo())
2796   Вызывает transfer(soo_slot(), that.soo_slot())
2798 Записывает в that.common() значение CommonFields::CreateDefault<SooEnabled()>()
2799 Вызывает maybe_increment_generation_or_rehash_on_move()
```

<a id="sym-2066550"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2802 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(raw_hash_set && that,const allocator_type & a)
```

AST · строки 2802–2811

```
2803 Инициализирует — : settings_(CommonFields::CreateDefault<SooEnabled()>(), that.hash_ref(), that.eq_ref(), a)
2805 Если (a == that.alloc_ref())
2806   Вызывает swap_common(that)
2807   Вызывает maybe_increment_generation_or_rehash_on_move()
2808 Иначе
2809   Вызывает move_elements_allocs_unequal(std::move(that))
```

<a id="sym-2066551"></a>

## absl::container_internal::raw_hash_set::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2813 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::operator =(const raw_hash_set & that)
```

Границы Ctags · строки 2813–2824

```
2814 Если (ABSL_PREDICT_FALSE(this == &that))
2814   Возвращает *this
2815 Объявляет — constexpr bool propagate_alloc = AllocTraits::propagate_on_container_copy_assignment::value;
2821 Объявляет — raw_hash_set tmp(that, propagate_alloc ? that.alloc_ref() : alloc_ref());
2823 Возвращает assign_impl<propagate_alloc>(std::move(tmp))
```

<a id="sym-2066552"></a>

## absl::container_internal::raw_hash_set::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2826 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::operator =(raw_hash_set && that)
```

Границы Ctags с фрагментами · строки 2826–2836

```
2833 Возвращает move_assign( std::move(that), typename AllocTraits::propagate_on_container_move_assignment())
```

<a id="sym-2066553"></a>

## absl::container_internal::raw_hash_set::~raw_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2838 · function

```
absl::container_internal::raw_hash_set::~raw_hash_set()
```

Передаёт управление destructor_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2838–2838

```
2838 Вызывает destructor_impl()
```

<a id="sym-2066554"></a>

## absl::container_internal::raw_hash_set::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2840 · function

```
iterator absl::container_internal::raw_hash_set::begin()
```

Границы Ctags · строки 2840–2848

```
2841 Если (ABSL_PREDICT_FALSE(empty()))
2841   Возвращает end()
2842 Если (is_soo())
2842   Возвращает soo_iterator()
2843 Объявляет — iterator it = {control(), common().slots_union(), common().generation_ptr()};
2845 Вызывает it.skip_empty_or_deleted()
2846 Вызывает assert(IsFull(*it.control()))
2847 Возвращает it
```

<a id="sym-2066555"></a>

## absl::container_internal::raw_hash_set::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2849 · function

```
iterator absl::container_internal::raw_hash_set::end()
```

Границы Ctags · строки 2849–2851

```
2850 Возвращает iterator(common().generation_ptr())
```

<a id="sym-2066556"></a>

## absl::container_internal::raw_hash_set::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2853 · function

```
const_iterator absl::container_internal::raw_hash_set::begin() const
```

Границы Ctags · строки 2853–2855

```
2854 Возвращает const_cast<raw_hash_set*>(this)->begin()
```

<a id="sym-2066557"></a>

## absl::container_internal::raw_hash_set::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2856 · function

```
const_iterator absl::container_internal::raw_hash_set::end() const
```

Границы Ctags · строки 2856–2858

```
2857 Возвращает iterator(common().generation_ptr())
```

<a id="sym-2066558"></a>

## absl::container_internal::raw_hash_set::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2859 · function

```
const_iterator absl::container_internal::raw_hash_set::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2859–2861

```
2860 Возвращает begin()
```

<a id="sym-2066559"></a>

## absl::container_internal::raw_hash_set::cend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2862 · function

```
const_iterator absl::container_internal::raw_hash_set::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2862–2862

```
2862 Возвращает end()
```

<a id="sym-2066560"></a>

## absl::container_internal::raw_hash_set::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2864 · function

```
bool absl::container_internal::raw_hash_set::empty() const
```

AST · строки 2864–2864

```
2864 Возвращает !size()
```

<a id="sym-2066561"></a>

## absl::container_internal::raw_hash_set::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2865 · function

```
size_t absl::container_internal::raw_hash_set::size() const
```

AST · строки 2865–2865

```
2865 Возвращает common().size()
```

<a id="sym-2066562"></a>

## absl::container_internal::raw_hash_set::capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2866 · function

```
size_t absl::container_internal::raw_hash_set::capacity() const
```

AST с фрагментами · строки 2866–2873

```
2867 Объявляет — const size_t cap = common().capacity();
2869 Объявляет — ABSL_ATTRIBUTE_UNUSED static constexpr bool kEnabled = SooEnabled();
2870 Объявляет — ABSL_ATTRIBUTE_UNUSED static constexpr size_t kCapacity = SooCapacity();
2871 Вызывает ABSL_ASSUME(!kEnabled || cap >= kCapacity)
2872 Возвращает cap
```

<a id="sym-2066563"></a>

## absl::container_internal::raw_hash_set::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2874 · function

```
size_t absl::container_internal::raw_hash_set::max_size() const
```

AST · строки 2874–2874

```
2874 Возвращает (std::numeric_limits<size_t>::max)()
```

<a id="sym-2066564"></a>

## absl::container_internal::raw_hash_set::clear

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2876 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::container_internal::raw_hash_set::clear()
```

AST · строки 2876–2897

```
2884 Объявляет — const size_t cap = capacity();
2885 Если (cap == 0)
2887 Иначе
2887   Если (is_soo())
2888     Если (!empty())
2888       Вызывает destroy(soo_slot())
2889     Вызывает common().set_empty_soo()
2890   Иначе
2891     Вызывает destroy_slots()
2892     Вызывает ClearBackingArray(common(), GetPolicyFunctions(), /*reuse=*/cap < 128, SooEnabled())
2895 Вызывает common().set_reserved_growth(0)
2896 Вызывает common().set_reservation_size(0)
```

<a id="sym-2066565"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2909 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(T && value)
```

Границы Ctags · строки 2909–2911

```
2910 Возвращает emplace(std::forward<T>(value))
```

<a id="sym-2066566"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2927 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(const T & value)
```

Возвращает результат emplace с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2927–2930

```
2929 Возвращает emplace(value)
```

<a id="sym-2066567"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2937 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(init_type && value)
```

Границы Ctags · строки 2937–2940

```
2939 Возвращает emplace(std::move(value))
```

<a id="sym-2066568"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2947 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,T && value)
```

AST · строки 2947–2949

```
2948 Возвращает insert(std::forward<T>(value)).first
```

<a id="sym-2066569"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2954 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,const T & value)
```

AST · строки 2954–2957

```
2956 Возвращает insert(value).first
```

<a id="sym-2066570"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2959 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,init_type && value)
```

AST · строки 2959–2962

```
2961 Возвращает insert(std::move(value)).first
```

<a id="sym-2066571"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2965 · function

```
void absl::container_internal::raw_hash_set::insert(InputIt first,InputIt last)
```

AST · строки 2965–2967

```
2966 Цикл — for (; first != last; ++first)
2966   Вызывает emplace(*first)
```

<a id="sym-2066572"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2970 · function

```
void absl::container_internal::raw_hash_set::insert(std::initializer_list<T> ilist)
```

AST · строки 2970–2972

```
2971 Вызывает insert(ilist.begin(), ilist.end())
```

<a id="sym-2066573"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2974 · function

```
void absl::container_internal::raw_hash_set::insert(std::initializer_list<init_type> ilist)
```

AST · строки 2974–2976

```
2975 Вызывает insert(ilist.begin(), ilist.end())
```

<a id="sym-2066574"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2978 · function

```
insert_return_type absl::container_internal::raw_hash_set::insert(node_type && node)
```

Границы Ctags · строки 2978–2990

```
2979 Если (!node)
2979   Возвращает {end(), false, node_type()}
2980 Объявляет — const auto& elem = PolicyTraits::element(CommonAccess::GetSlot(node));
2981 Объявляет — auto res = PolicyTraits::apply( InsertSlot<false>{*this, std::move(*CommonAccess::GetSlot(node))}, elem);
2984 Если (res.second)
2985   Вызывает CommonAccess::Reset(&node)
2986   Возвращает {res.first, true, node_type()}
2987 Иначе
2988   Возвращает {res.first, false, std::move(node)}
```

<a id="sym-2066575"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 2992 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,node_type && node)
```

AST · строки 2992–2997

```
2994 Объявляет — auto res = insert(std::move(node));
2995 Записывает в node значение std::move(res.node)
2996 Возвращает res.position
```

<a id="sym-2066576"></a>

## absl::container_internal::raw_hash_set::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3010 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::emplace(Args &&...args)
```

Границы Ctags · строки 3010–3014

```
3012 Возвращает PolicyTraits::apply(EmplaceDecomposable{*this}, std::forward<Args>(args)...)
```

<a id="sym-2066577"></a>

## absl::container_internal::raw_hash_set::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3021 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::emplace(Args &&...args)
```

Границы Ctags · строки 3021–3029

```
3023 Объявляет — alignas(slot_type) unsigned char raw[sizeof(slot_type)];
3024 Объявляет — slot_type* slot = to_slot(&raw);
3026 Вызывает construct(slot, std::forward<Args>(args)...)
3027 Объявляет — const auto& elem = PolicyTraits::element(slot);
3028 Возвращает PolicyTraits::apply(InsertSlot<true>{*this, std::move(*slot)}, elem)
```

<a id="sym-2066578"></a>

## absl::container_internal::raw_hash_set::emplace_hint

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3032 · function

```
iterator absl::container_internal::raw_hash_set::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 3032–3035

```
3034 Возвращает emplace(std::forward<Args>(args)...).first
```

<a id="sym-2066579"></a>

## absl::container_internal::raw_hash_set::constructor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3070 · function

```
void absl::container_internal::raw_hash_set::constructor::operator ()(Args &&...args) const
```

AST · строки 3070–3074

```
3071 Вызывает assert(*slot_)
3072 Вызывает PolicyTraits::construct(alloc_, *slot_, std::forward<Args>(args)...)
3073 Записывает в *slot_ значение nullptr
```

<a id="sym-2066580"></a>

## absl::container_internal::raw_hash_set::constructor::constructor

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3077 · function

```
absl::container_internal::raw_hash_set::constructor::constructor(allocator_type * a,slot_type ** slot)
```

AST · строки 3077–3077

```
3077 Инициализирует — : alloc_(a), slot_(slot)
3077 Пустое тело функции.
```

<a id="sym-2066581"></a>

## absl::container_internal::raw_hash_set::lazy_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3084 · function

```
iterator absl::container_internal::raw_hash_set::lazy_emplace(const key_arg<K> & key,F && f)
```

AST · строки 3084–3093

```
3086 Объявляет — auto res = find_or_prepare_insert(key);
3087 Если (res.second)
3088   Объявляет — slot_type* slot = res.first.slot();
3089   Вызывает std::forward<F>(f)(constructor(&alloc_ref(), &slot))
3090   Вызывает assert(!slot)
3092 Возвращает res.first
```

<a id="sym-2066582"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3105 · function

```
size_type absl::container_internal::raw_hash_set::erase(const key_arg<K> & key)
```

AST · строки 3105–3110

```
3106 Объявляет — auto it = find(key);
3107 Если (it == end())
3107   Возвращает 0
3108 Вызывает erase(it)
3109 Возвращает 1
```

<a id="sym-2066583"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3125 · function

```
void absl::container_internal::raw_hash_set::erase(const_iterator cit)
```

Передаёт управление erase с аргументами cit.inner_. Сам вызов записан как отдельная инструкция.

AST · строки 3125–3125

```
3125 Вызывает erase(cit.inner_)
```

<a id="sym-2066584"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3129 · function

```
void absl::container_internal::raw_hash_set::erase(iterator it)
```

AST · строки 3129–3137

```
3130 Вызывает AssertIsFull(it.control(), it.generation(), it.generation_ptr(), "erase()")
3131 Вызывает destroy(it.slot())
3132 Если (is_soo())
3133   Вызывает common().set_empty_soo()
3134 Иначе
3135   Вызывает erase_meta_only(it)
```

<a id="sym-2066585"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3139 · function

```
iterator absl::container_internal::raw_hash_set::erase(const_iterator first,const_iterator last)
```

AST · строки 3139–3164

```
3143 Если (empty())
3143   Возвращает end()
3144 Если (first == last)
3144   Возвращает last.inner_
3145 Если (is_soo())
3146   Вызывает destroy(soo_slot())
3147   Вызывает common().set_empty_soo()
3148   Возвращает end()
3150 Если (first == begin() && last == end())
3154   Вызывает destroy_slots()
3155   Вызывает ClearBackingArray(common(), GetPolicyFunctions(), /*reuse=*/true, SooEnabled())
3157   Вызывает common().set_reserved_growth(common().reservation_size())
3158   Возвращает end()
3160 Цикл с условием — while (first != last)
3161   Вызывает erase(first++)
3163 Возвращает last.inner_
```

<a id="sym-2066586"></a>

## absl::container_internal::raw_hash_set::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3169 · function

```
void absl::container_internal::raw_hash_set::merge(raw_hash_set<Policy,H,E,Alloc> & src)
```

AST · строки 3169–3188

```
3170 Вызывает assert(this != &src)
3172 Объявляет — const auto insert_slot = [this](slot_type* src_slot) { return PolicyTraits::apply(InsertSlot<false>{*this, std::move(*src_slot)}, PolicyTraits::element(src_slot)) .second; };
3178 Если (src.is_soo())
3179   Если (src.empty())
3179     Завершает вызов без значения
3180   Если (insert_slot(src.soo_slot()))
3180     Вызывает src.common().set_empty_soo()
3181   Завершает вызов без значения
3183 Цикл — for (auto it = src.begin(), e = src.end(); it != e;)
3184   Объявляет — auto next = std::next(it);
3185   Если (insert_slot(it.slot()))
3185     Вызывает src.erase_meta_only(it)
3186   Записывает в it значение next
```

<a id="sym-2066587"></a>

## absl::container_internal::raw_hash_set::merge::__anondde0574e0402

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3172 · function

```
absl::container_internal::raw_hash_set::merge::__anondde0574e0402(slot_type* src_slot)
```

Лямбда AST · строки 3172–3176

```
3172 Захват лямбды — [this]
3173 Возвращает PolicyTraits::apply(InsertSlot<false>{*this, std::move(*src_slot)}, PolicyTraits::element(src_slot)) .second
```

<a id="sym-2066588"></a>

## absl::container_internal::raw_hash_set::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3191 · function

```
void absl::container_internal::raw_hash_set::merge(raw_hash_set<Policy,H,E,Alloc> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 3191–3193

```
3192 Вызывает merge(src)
```

<a id="sym-2066589"></a>

## absl::container_internal::raw_hash_set::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3195 · function

```
node_type absl::container_internal::raw_hash_set::extract(const_iterator position)
```

AST · строки 3195–3205

```
3196 Вызывает AssertIsFull(position.control(), position.inner_.generation(), position.inner_.generation_ptr(), "extract()")
3198 Объявляет — auto node = CommonAccess::Transfer<node_type>(alloc_ref(), position.slot());
3199 Если (is_soo())
3200   Вызывает common().set_empty_soo()
3201 Иначе
3202   Вызывает erase_meta_only(position)
3204 Возвращает node
```

<a id="sym-2066590"></a>

## absl::container_internal::raw_hash_set::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3210 · function

```
node_type absl::container_internal::raw_hash_set::extract(const key_arg<K> & key)
```

AST · строки 3210–3213

```
3211 Объявляет — auto it = find(key);
3212 Возвращает it == end() ? node_type() : extract(const_iterator{it})
```

<a id="sym-2066591"></a>

## absl::container_internal::raw_hash_set::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3215 · function

```
void absl::container_internal::raw_hash_set::swap(raw_hash_set & that)
```

AST с фрагментами · строки 3215–3225

```
3219 Объявляет — using std::swap;
3220 Вызывает swap_common(that)
3221 Вызывает swap(hash_ref(), that.hash_ref())
3222 Вызывает swap(eq_ref(), that.eq_ref())
3223 Вызывает SwapAlloc(alloc_ref(), that.alloc_ref(), typename AllocTraits::propagate_on_container_swap{})
```

<a id="sym-2066592"></a>

## absl::container_internal::raw_hash_set::rehash

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3227 · function

```
void absl::container_internal::raw_hash_set::rehash(size_t n)
```

AST · строки 3227–3269

```
3228 Объявляет — const size_t cap = capacity();
3229 Если (n == 0)
3230   Если (cap == 0 || is_soo())
3230     Завершает вызов без значения
3231   Если (empty())
3232     Вызывает ClearBackingArray(common(), GetPolicyFunctions(), /*reuse=*/false, SooEnabled())
3234     Завершает вызов без значения
3236   Если (fits_in_soo(size()))
3238     Если (infoz().IsSampled())
3239       Объявляет — const size_t kInitialSampledCapacity = NextCapacity(SooCapacity());
3240       Если (capacity() > kInitialSampledCapacity)
3241         Вызывает resize(kInitialSampledCapacity)
3244       Вызывает assert(infoz().IsSampled())
3245       Завершает вызов без значения
3247     Объявляет — alignas(slot_type) unsigned char slot_space[sizeof(slot_type)];
3248     Объявляет — slot_type* tmp_slot = to_slot(slot_space);
3249     Вызывает transfer(tmp_slot, begin().slot())
3250     Вызывает ClearBackingArray(common(), GetPolicyFunctions(), /*reuse=*/false, SooEnabled())
3252     Вызывает transfer(soo_slot(), tmp_slot)
3253     Вызывает common().set_full_soo()
3254     Завершает вызов без значения
3260 Объявляет — auto m = NormalizeCapacity(n | GrowthToLowerboundCapacity(size()));
3262 Если (n == 0 || m > cap)
3263   Вызывает resize(m)
3267   Вызывает infoz().RecordReservation(n)
```

<a id="sym-2066593"></a>

## absl::container_internal::raw_hash_set::reserve

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3271 · function

```
void absl::container_internal::raw_hash_set::reserve(size_t n)
```

AST · строки 3271–3284

```
3272 Объявляет — const size_t max_size_before_growth = is_soo() ? SooCapacity() : size() + growth_left();
3274 Если (n > max_size_before_growth)
3275   Объявляет — size_t m = GrowthToLowerboundCapacity(n);
3276   Вызывает resize(NormalizeCapacity(m))
3280   Вызывает infoz().RecordReservation(n)
3282 Вызывает common().reset_reserved_growth(n)
3283 Вызывает common().set_reservation_size(n)
```

<a id="sym-2066594"></a>

## absl::container_internal::raw_hash_set::count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3296 · function

```
size_t absl::container_internal::raw_hash_set::count(const key_arg<K> & key) const
```

AST · строки 3296–3298

```
3297 Возвращает find(key) == end() ? 0 : 1
```

<a id="sym-2066595"></a>

## absl::container_internal::raw_hash_set::prefetch

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3306 · function

```
void absl::container_internal::raw_hash_set::prefetch(const key_arg<K> & key) const
```

AST · строки 3306–3316

```
3307 Если (SooEnabled() ? is_soo() : capacity() == 0)
3307   Завершает вызов без значения
3308 Операция — (void)key
3310 Ветка препроцессора — #ifdef ABSL_HAVE_PREFETCH
3311   Вызывает prefetch_heap_block()
3312   Объявляет — auto seq = probe(common(), hash_ref()(key));
3313   Вызывает PrefetchToLocalCache(control() + seq.offset())
3314   Вызывает PrefetchToLocalCache(slot_array() + seq.offset())
```

<a id="sym-2066596"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3326 · function

```
iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key,size_t hash)
```

AST · строки 3326–3331

```
3328 Вызывает AssertHashEqConsistent(key)
3329 Если (is_soo())
3329   Возвращает find_soo(key)
3330 Возвращает find_non_soo(key, hash)
```

<a id="sym-2066597"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3333 · function

```
iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key)
```

Границы Ctags · строки 3333–3338

```
3334 Вызывает AssertHashEqConsistent(key)
3335 Если (is_soo())
3335   Возвращает find_soo(key)
3336 Вызывает prefetch_heap_block()
3337 Возвращает find_non_soo(key, hash_ref()(key))
```

<a id="sym-2066598"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3341 · function

```
const_iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key,size_t hash) const
```

AST · строки 3341–3344

```
3343 Возвращает const_cast<raw_hash_set*>(this)->find(key, hash)
```

<a id="sym-2066599"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3346 · function

```
const_iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key) const
```

AST · строки 3346–3349

```
3348 Возвращает const_cast<raw_hash_set*>(this)->find(key)
```

<a id="sym-2066600"></a>

## absl::container_internal::raw_hash_set::contains

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3352 · function

```
bool absl::container_internal::raw_hash_set::contains(const key_arg<K> & key) const
```

AST · строки 3352–3358

```
3357 Возвращает !find(key).unchecked_equals(end())
```

<a id="sym-2066601"></a>

## absl::container_internal::raw_hash_set::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3361 · function

```
std::pair<iterator,iterator> absl::container_internal::raw_hash_set::equal_range(const key_arg<K> & key)
```

AST · строки 3361–3366

```
3363 Объявляет — auto it = find(key);
3364 Если (it != end())
3364   Возвращает {it, std::next(it)}
3365 Возвращает {it, it}
```

<a id="sym-2066602"></a>

## absl::container_internal::raw_hash_set::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3368 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::raw_hash_set::equal_range(const key_arg<K> & key) const
```

AST · строки 3368–3373

```
3370 Объявляет — auto it = find(key);
3371 Если (it != end())
3371   Возвращает {it, std::next(it)}
3372 Возвращает {it, it}
```

<a id="sym-2066603"></a>

## absl::container_internal::raw_hash_set::bucket_count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3375 · function

```
size_t absl::container_internal::raw_hash_set::bucket_count() const
```

Возвращает результат capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3375–3375

```
3375 Возвращает capacity()
```

<a id="sym-2066604"></a>

## absl::container_internal::raw_hash_set::load_factor

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3376 · function

```
float absl::container_internal::raw_hash_set::load_factor() const
```

AST · строки 3376–3378

```
3377 Возвращает capacity() ? static_cast<double>(size()) / capacity() : 0.0
```

<a id="sym-2066605"></a>

## absl::container_internal::raw_hash_set::max_load_factor

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3379 · function

```
float absl::container_internal::raw_hash_set::max_load_factor() const
```

AST · строки 3379–3379

```
3379 Возвращает 1.0f
```

<a id="sym-2066606"></a>

## absl::container_internal::raw_hash_set::max_load_factor

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3380 · function

```
void absl::container_internal::raw_hash_set::max_load_factor(float)
```

AST · строки 3380–3382

```
3380 Пустое тело функции.
```

<a id="sym-2066607"></a>

## absl::container_internal::raw_hash_set::hash_function

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3384 · function

```
hasher absl::container_internal::raw_hash_set::hash_function() const
```

Возвращает результат hash_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3384–3384

```
3384 Возвращает hash_ref()
```

<a id="sym-2066608"></a>

## absl::container_internal::raw_hash_set::key_eq

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3385 · function

```
key_equal absl::container_internal::raw_hash_set::key_eq() const
```

Возвращает результат eq_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3385–3385

```
3385 Возвращает eq_ref()
```

<a id="sym-2066609"></a>

## absl::container_internal::raw_hash_set::get_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3386 · function

```
allocator_type absl::container_internal::raw_hash_set::get_allocator() const
```

Возвращает результат alloc_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3386–3386

```
3386 Возвращает alloc_ref()
```

<a id="sym-2066610"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3388 · function

```
bool absl::container_internal::operator ==(const raw_hash_set & a,const raw_hash_set & b)
```

AST · строки 3388–3398

```
3389 Если (a.size() != b.size())
3389   Возвращает false
3390 Объявляет — const raw_hash_set* outer = &a;
3391 Объявляет — const raw_hash_set* inner = &b;
3392 Если (outer->capacity() > inner->capacity())
3392   Вызывает std::swap(outer, inner)
3393 Перебор — for (const value_type& elem : *outer)
3394   Объявляет — auto it = PolicyTraits::apply(FindElement{*inner}, elem);
3395   Если (it == inner->end() || !(*it == elem))
3395     Возвращает false
3397 Возвращает true
```

<a id="sym-2066611"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3400 · function

```
bool absl::container_internal::operator !=(const raw_hash_set & a,const raw_hash_set & b)
```

AST · строки 3400–3402

```
3401 Возвращает !(a == b)
```

<a id="sym-2066612"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3407 · function

```
std::enable_if<H::is_hashable::value,H>::type absl::container_internal::AbslHashValue(H h,const raw_hash_set & s)
```

AST · строки 3407–3410

```
3408 Возвращает H::combine(H::combine_unordered(std::move(h), s.begin(), s.end()), s.size())
```

<a id="sym-2066613"></a>

## absl::container_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3412 · function

```
void absl::container_internal::swap(raw_hash_set & a,raw_hash_set & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 3412–3415

```
3414 Вызывает a.swap(b)
```

<a id="sym-2066614"></a>

## absl::container_internal::raw_hash_set::FindElement::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3426 · function

```
const_iterator absl::container_internal::raw_hash_set::FindElement::operator ()(const K & key,Args &&...) const
```

Возвращает результат s.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3426–3428

```
3427 Возвращает s.find(key)
```

<a id="sym-2066615"></a>

## absl::container_internal::raw_hash_set::HashElement::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3434 · function

```
size_t absl::container_internal::raw_hash_set::HashElement::operator ()(const K & key,Args &&...) const
```

Возвращает результат h с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3434–3436

```
3435 Возвращает h(key)
```

<a id="sym-2066616"></a>

## absl::container_internal::raw_hash_set::EqualElement::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3443 · function

```
bool absl::container_internal::raw_hash_set::EqualElement::operator ()(const K2 & lhs,Args &&...) const
```

Возвращает результат eq с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3443–3445

```
3444 Возвращает eq(lhs, rhs)
```

<a id="sym-2066617"></a>

## absl::container_internal::raw_hash_set::EmplaceDecomposable::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3452 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::EmplaceDecomposable::operator ()(const K & key,Args &&...args) const
```

AST · строки 3452–3458

```
3453 Объявляет — auto res = s.find_or_prepare_insert(key);
3454 Если (res.second)
3455   Вызывает s.emplace_at(res.first, std::forward<Args>(args)...)
3457 Возвращает res
```

<a id="sym-2066618"></a>

## absl::container_internal::raw_hash_set::InsertSlot::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3465 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::InsertSlot::operator ()(const K & key,Args &&...)
```

AST · строки 3465–3473

```
3466 Объявляет — auto res = s.find_or_prepare_insert(key);
3467 Если (res.second)
3468   Вызывает s.transfer(res.first.slot(), &slot)
3469 Иначе
3469   Если (do_destroy)
3470     Вызывает s.destroy(&slot)
3472 Возвращает res
```

<a id="sym-2066619"></a>

## absl::container_internal::raw_hash_set::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3481 · function

```
void absl::container_internal::raw_hash_set::construct(slot_type * slot,Args &&...args)
```

AST · строки 3481–3483

```
3482 Вызывает PolicyTraits::construct(&alloc_ref(), slot, std::forward<Args>(args)...)
```

<a id="sym-2066620"></a>

## absl::container_internal::raw_hash_set::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3484 · function

```
void absl::container_internal::raw_hash_set::destroy(slot_type * slot)
```

AST · строки 3484–3486

```
3485 Вызывает PolicyTraits::destroy(&alloc_ref(), slot)
```

<a id="sym-2066621"></a>

## absl::container_internal::raw_hash_set::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3487 · function

```
void absl::container_internal::raw_hash_set::transfer(slot_type * to,slot_type * from)
```

AST · строки 3487–3489

```
3488 Вызывает PolicyTraits::transfer(&alloc_ref(), to, from)
```

<a id="sym-2066622"></a>

## absl::container_internal::raw_hash_set::find_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3494 · function

```
iterator absl::container_internal::raw_hash_set::find_soo(const key_arg<K> & key)
```

AST · строки 3494–3500

```
3495 Вызывает assert(is_soo())
3496 Возвращает empty() || !PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, PolicyTraits::element(soo_slot())) ? end() : soo_iterator()
```

<a id="sym-2066623"></a>

## absl::container_internal::raw_hash_set::find_non_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3503 · function

```
iterator absl::container_internal::raw_hash_set::find_non_soo(const key_arg<K> & key,size_t hash)
```

AST · строки 3503–3519

```
3504 Вызывает assert(!is_soo())
3505 Объявляет — auto seq = probe(common(), hash);
3506 Объявляет — const ctrl_t* ctrl = control();
3507 Цикл с условием — while (true)
3508   Объявляет — Group g{ctrl + seq.offset()};
3509   Перебор — for (uint32_t i : g.Match(H2(hash)))
3510     Если (ABSL_PREDICT_TRUE(PolicyTraits::apply( EqualElement<K>{key, eq_ref()}, PolicyTraits::element(slot_array() + seq.offset(i)))))
3513       Возвращает iterator_at(seq.offset(i))
3515   Если (ABSL_PREDICT_TRUE(g.MaskEmpty()))
3515     Возвращает end()
3516   Вызывает seq.next()
3517   Вызывает assert(seq.index() <= capacity() && "full table!")
```

<a id="sym-2066624"></a>

## absl::container_internal::raw_hash_set::try_sample_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3524 · function

```
HashtablezInfoHandle absl::container_internal::raw_hash_set::try_sample_soo()
```

AST · строки 3524–3529

```
3525 Вызывает assert(is_soo())
3526 Если (!ShouldSampleHashtablezInfo<CharAlloc>())
3526   Возвращает HashtablezInfoHandle{}
3527 Возвращает Sample(sizeof(slot_type), sizeof(key_type), sizeof(value_type), SooCapacity())
```

<a id="sym-2066625"></a>

## absl::container_internal::raw_hash_set::destroy_slots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3531 · function

```
void absl::container_internal::raw_hash_set::destroy_slots()
```

AST с фрагментами · строки 3531–3538

```
3532 Вызывает assert(!is_soo())
3533 Если (PolicyTraits::template destroy_is_trivial<Alloc>())
3533   Завершает вызов без значения
3534 Вызывает IterateOverFullSlots( common(), slot_array(), [&](const ctrl_t*, slot_type* slot) ABSL_ATTRIBUTE_ALWAYS_INLINE { this->destroy(slot); })
```

<a id="sym-2066626"></a>

## absl::container_internal::raw_hash_set::destroy_slots::__anondde0574e0502

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3537 · function

```
absl::container_internal::raw_hash_set::destroy_slots::__anondde0574e0502(const ctrl_t*, slot_type* slot)
```

Лямбда AST · строки 3537–3537

```
3536 Захват лямбды — [&]
3537 Вызывает this->destroy(slot)
```

<a id="sym-2066627"></a>

## absl::container_internal::raw_hash_set::dealloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3540 · function

```
void absl::container_internal::raw_hash_set::dealloc()
```

AST · строки 3540–3548

```
3541 Вызывает assert(capacity() != 0)
3543 Вызывает SanitizerUnpoisonMemoryRegion(slot_array(), sizeof(slot_type) * capacity())
3544 Вызывает infoz().Unregister()
3545 Вызывает Deallocate<BackingArrayAlignment(alignof(slot_type))>( &alloc_ref(), common().backing_array_start(), common().alloc_size(sizeof(slot_type), alignof(slot_type)))
```

<a id="sym-2066628"></a>

## absl::container_internal::raw_hash_set::destructor_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3550 · function

```
void absl::container_internal::raw_hash_set::destructor_impl()
```

AST · строки 3550–3560

```
3551 Если (capacity() == 0)
3551   Завершает вызов без значения
3552 Если (is_soo())
3553   Если (!empty())
3554     Вызывает ABSL_SWISSTABLE_IGNORE_UNINITIALIZED(destroy(soo_slot()))
3556   Завершает вызов без значения
3558 Вызывает destroy_slots()
3559 Вызывает dealloc()
```

<a id="sym-2066629"></a>

## absl::container_internal::raw_hash_set::erase_meta_only

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3566 · function

```
void absl::container_internal::raw_hash_set::erase_meta_only(const_iterator it)
```

AST · строки 3566–3570

```
3567 Вызывает assert(!is_soo())
3568 Вызывает EraseMetaOnly(common(), static_cast<size_t>(it.control() - control()), sizeof(slot_type))
```

<a id="sym-2066630"></a>

## absl::container_internal::raw_hash_set::hash_of

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3572 · function

```
size_t absl::container_internal::raw_hash_set::hash_of(slot_type * slot) const
```

AST · строки 3572–3575

```
3573 Возвращает PolicyTraits::apply(HashElement{hash_ref()}, PolicyTraits::element(slot))
```

<a id="sym-2066631"></a>

## absl::container_internal::raw_hash_set::resize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3585 · function

```
void absl::container_internal::raw_hash_set::resize(size_t new_capacity)
```

AST · строки 3585–3587

```
3586 Вызывает raw_hash_set::resize_impl(common(), new_capacity, HashtablezInfoHandle{})
```

<a id="sym-2066632"></a>

## absl::container_internal::raw_hash_set::resize_with_soo_infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3592 · function

```
void absl::container_internal::raw_hash_set::resize_with_soo_infoz(HashtablezInfoHandle forced_infoz)
```

AST · строки 3592–3596

```
3593 Вызывает assert(forced_infoz.IsSampled())
3594 Вызывает raw_hash_set::resize_impl(common(), NextCapacity(SooCapacity()), forced_infoz)
```

<a id="sym-2066633"></a>

## absl::container_internal::raw_hash_set::resize_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3600 · function

```
ABSL_ATTRIBUTE_NOINLINE void absl::container_internal::raw_hash_set::resize_impl(CommonFields & common,size_t new_capacity,HashtablezInfoHandle forced_infoz)
```

AST · строки 3600–3686

```
3603 Объявляет — raw_hash_set* set = reinterpret_cast<raw_hash_set*>(&common);
3604 Вызывает assert(IsValidCapacity(new_capacity))
3605 Вызывает assert(!set->fits_in_soo(new_capacity))
3606 Объявляет — const bool was_soo = set->is_soo();
3607 Объявляет — const bool had_soo_slot = was_soo && !set->empty();
3608 Объявляет — const ctrl_t soo_slot_h2 = had_soo_slot ? static_cast<ctrl_t>(H2(set->hash_of(set->soo_slot()))) : ctrl_t::kEmpty;
3611 Объявляет — HashSetResizeHelper resize_helper(common, was_soo, had_soo_slot, forced_infoz);
3618 Если (PolicyTraits::transfer_uses_memcpy() || !had_soo_slot)
3619   Записывает в resize_helper.old_heap_or_soo() значение common.heap_or_soo()
3620 Иначе
3621   Вызывает set->transfer(set->to_slot(resize_helper.old_soo_data()), set->soo_slot())
3624 Вызывает common.set_capacity(new_capacity)
3628 Объявляет — const bool grow_single_group = resize_helper.InitializeSlots<CharAlloc, sizeof(slot_type), PolicyTraits::transfer_uses_memcpy(), SooEnabled(), alignof(slot_type)>( common, CharAlloc(set->alloc_ref()), soo_slot_h2, sizeof(key_type), sizeof(value_type));
3636 Если (!SooEnabled() && resize_helper.old_capacity() == 0)
3638   Завершает вызов без значения
3640 Вызывает assert(resize_helper.old_capacity() > 0)
3642 Если (was_soo && !had_soo_slot)
3642   Завершает вызов без значения
3644 Объявляет — slot_type* new_slots = set->slot_array();
3645 Если (grow_single_group)
3646   Если (PolicyTraits::transfer_uses_memcpy())
3648     Завершает вызов без значения
3650   Если (was_soo)
3651     Вызывает set->transfer(new_slots + resize_helper.SooSlotIndex(), to_slot(resize_helper.old_soo_data()))
3653     Завершает вызов без значения
3654   Иначе
3657     Вызывает resize_helper.GrowSizeIntoSingleGroup<PolicyTraits>(common, set->alloc_ref())
3660 Иначе
3662   Объявляет — const auto insert_slot = [&](slot_type* slot) { size_t hash = PolicyTraits::apply(HashElement{set->hash_ref()}, PolicyTraits::element(slot)); auto target = find_first_non_full(common, hash); SetCtrl(common, target.offset, H2(hash), sizeof(slot_type)); set->transfer(new_slots + target.offset, slot); return target.probe_length; };
3670   Если (was_soo)
3671     Вызывает insert_slot(to_slot(resize_helper.old_soo_data()))
3672     Завершает вызов без значения
3673   Иначе
3674     Объявляет — auto* old_slots = static_cast<slot_type*>(resize_helper.old_slots());
3675     Объявляет — size_t total_probe_length = 0;
3676     Цикл — for (size_t i = 0; i != resize_helper.old_capacity(); ++i)
3677       Если (IsFull(resize_helper.old_ctrl()[i]))
3678         Обновляет total_probe_length операцией += с insert_slot(old_slots + i)
3681     Вызывает common.infoz().RecordRehash(total_probe_length)
3684 Операция — resize_helper.DeallocateOld<alignof(slot_type)>(CharAlloc(set->alloc_ref()), sizeof(slot_type))
```

<a id="sym-2066634"></a>

## absl::container_internal::raw_hash_set::resize_impl::__anondde0574e0602

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3662 · function

```
absl::container_internal::raw_hash_set::resize_impl::__anondde0574e0602(slot_type* slot)
```

Лямбда AST · строки 3662–3669

```
3662 Захват лямбды — [&]
3663 Объявляет — size_t hash = PolicyTraits::apply(HashElement{set->hash_ref()}, PolicyTraits::element(slot));
3665 Объявляет — auto target = find_first_non_full(common, hash);
3666 Вызывает SetCtrl(common, target.offset, H2(hash), sizeof(slot_type))
3667 Вызывает set->transfer(new_slots + target.offset, slot)
3668 Возвращает target.probe_length
```

<a id="sym-2066635"></a>

## absl::container_internal::raw_hash_set::to_slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3690 · function

```
slot_type * absl::container_internal::raw_hash_set::to_slot(void * buf)
```

AST · строки 3690–3690

```
3690 Возвращает static_cast<slot_type*>(buf)
```

<a id="sym-2066636"></a>

## absl::container_internal::raw_hash_set::move_common

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3693 · function

```
void absl::container_internal::raw_hash_set::move_common(bool that_is_full_soo,allocator_type & rhs_alloc,CommonFields & lhs,CommonFields && rhs)
```

AST · строки 3693–3703

```
3695 Если (PolicyTraits::transfer_uses_memcpy() || !that_is_full_soo)
3696   Записывает в lhs значение std::move(rhs)
3697 Иначе
3698   Вызывает lhs.move_non_heap_or_soo_fields(rhs)
3700   Вызывает PolicyTraits::transfer(&rhs_alloc, to_slot(lhs.soo_data()), to_slot(rhs.soo_data()))
```

<a id="sym-2066637"></a>

## absl::container_internal::raw_hash_set::swap_common

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3707 · function

```
void absl::container_internal::raw_hash_set::swap_common(raw_hash_set & that)
```

AST · строки 3707–3719

```
3708 Объявляет — using std::swap;
3709 Если (PolicyTraits::transfer_uses_memcpy())
3710   Вызывает swap(common(), that.common())
3711   Завершает вызов без значения
3713 Объявляет — CommonFields tmp = CommonFields::CreateDefault<SooEnabled()>();
3714 Объявляет — const bool that_is_full_soo = that.is_full_soo();
3715 Вызывает move_common(that_is_full_soo, that.alloc_ref(), tmp, std::move(that.common()))
3717 Вызывает move_common(is_full_soo(), alloc_ref(), that.common(), std::move(common()))
3718 Вызывает move_common(that_is_full_soo, that.alloc_ref(), common(), std::move(tmp))
```

<a id="sym-2066638"></a>

## absl::container_internal::raw_hash_set::maybe_increment_generation_or_rehash_on_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3721 · function

```
void absl::container_internal::raw_hash_set::maybe_increment_generation_or_rehash_on_move()
```

AST · строки 3721–3729

```
3722 Если (!SwisstableGenerationsEnabled() || capacity() == 0 || is_soo())
3723   Завершает вызов без значения
3725 Вызывает common().increment_generation()
3726 Если (!empty() && common().should_rehash_for_bug_detection_on_move())
3727   Вызывает resize(capacity())
```

<a id="sym-2066639"></a>

## absl::container_internal::raw_hash_set::assign_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3732 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::assign_impl(raw_hash_set && that)
```

Границы Ctags · строки 3732–3746

```
3735 Вызывает destructor_impl()
3736 Вызывает move_common(that.is_full_soo(), that.alloc_ref(), common(), std::move(that.common()))
3739 Записывает в hash_ref() значение that.hash_ref()
3740 Записывает в eq_ref() значение that.eq_ref()
3741 Вызывает CopyAlloc(alloc_ref(), that.alloc_ref(), std::integral_constant<bool, propagate_alloc>())
3743 Записывает в that.common() значение CommonFields::CreateDefault<SooEnabled()>()
3744 Вызывает maybe_increment_generation_or_rehash_on_move()
3745 Возвращает *this
```

<a id="sym-2066640"></a>

## absl::container_internal::raw_hash_set::move_elements_allocs_unequal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3748 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::move_elements_allocs_unequal(raw_hash_set && that)
```

Границы Ctags · строки 3748–3760

```
3749 Объявляет — const size_t size = that.size();
3750 Если (size == 0)
3750   Возвращает *this
3751 Вызывает reserve(size)
3752 Цикл — for (iterator it = that.begin(); it != that.end(); ++it)
3753   Вызывает insert(std::move(PolicyTraits::element(it.slot())))
3754   Вызывает that.destroy(it.slot())
3756 Если (!that.is_soo())
3756   Вызывает that.dealloc()
3757 Записывает в that.common() значение CommonFields::CreateDefault<SooEnabled()>()
3758 Вызывает maybe_increment_generation_or_rehash_on_move()
3759 Возвращает *this
```

<a id="sym-2066641"></a>

## absl::container_internal::raw_hash_set::move_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3762 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::move_assign(raw_hash_set && that,std::true_type)
```

Границы Ctags · строки 3762–3765

```
3764 Возвращает assign_impl<true>(std::move(that))
```

<a id="sym-2066642"></a>

## absl::container_internal::raw_hash_set::move_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3766 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::move_assign(raw_hash_set && that,std::false_type)
```

Границы Ctags · строки 3766–3781

```
3768 Если (alloc_ref() == that.alloc_ref())
3769   Возвращает assign_impl<false>(std::move(that))
3772 Вызывает assert(this != &that)
3773 Вызывает destructor_impl()
3778 Записывает в hash_ref() значение that.hash_ref()
3779 Записывает в eq_ref() значение that.eq_ref()
3780 Возвращает move_elements_allocs_unequal(std::move(that))
```

<a id="sym-2066643"></a>

## absl::container_internal::raw_hash_set::find_or_prepare_insert_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3784 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::find_or_prepare_insert_soo(const K & key)
```

AST · строки 3784–3802

```
3785 Если (empty())
3786   Объявляет — const HashtablezInfoHandle infoz = try_sample_soo();
3787   Если (infoz.IsSampled())
3788     Вызывает resize_with_soo_infoz(infoz)
3789   Иначе
3790     Вызывает common().set_full_soo()
3791     Возвращает {soo_iterator(), true}
3793 Иначе
3793   Если (PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, PolicyTraits::element(soo_slot())))
3795     Возвращает {soo_iterator(), false}
3796   Иначе
3797     Вызывает resize(NextCapacity(SooCapacity()))
3799 Объявляет — const size_t index = PrepareInsertAfterSoo(hash_ref()(key), sizeof(slot_type), common());
3801 Возвращает {iterator_at(index), true}
```

<a id="sym-2066644"></a>

## absl::container_internal::raw_hash_set::find_or_prepare_insert_non_soo

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3805 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::find_or_prepare_insert_non_soo(const K & key)
```

AST · строки 3805–3831

```
3806 Вызывает assert(!is_soo())
3807 Вызывает prefetch_heap_block()
3808 Объявляет — auto hash = hash_ref()(key);
3809 Объявляет — auto seq = probe(common(), hash);
3810 Объявляет — const ctrl_t* ctrl = control();
3811 Цикл с условием — while (true)
3812   Объявляет — Group g{ctrl + seq.offset()};
3813   Перебор — for (uint32_t i : g.Match(H2(hash)))
3814     Если (ABSL_PREDICT_TRUE(PolicyTraits::apply( EqualElement<K>{key, eq_ref()}, PolicyTraits::element(slot_array() + seq.offset(i)))))
3817       Возвращает {iterator_at(seq.offset(i)), false}
3819   Объявляет — auto mask_empty = g.MaskEmpty();
3820   Если (ABSL_PREDICT_TRUE(mask_empty))
3821     Объявляет — size_t target = seq.offset( GetInsertionOffset(mask_empty, capacity(), hash, control()));
3823     Возвращает {iterator_at(PrepareInsertNonSoo(common(), hash, FindInfo{target, seq.index()}, GetPolicyFunctions())), true}
3828   Вызывает seq.next()
3829   Вызывает assert(seq.index() <= capacity() && "full table!")
```

<a id="sym-2066645"></a>

## absl::container_internal::raw_hash_set::AssertHashEqConsistent

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3837 · function

```
void absl::container_internal::raw_hash_set::AssertHashEqConsistent(ABSL_ATTRIBUTE_UNUSED const K & key)
```

AST · строки 3837–3878

```
3838 Ветка препроцессора — #ifndef NDEBUG
3839   Если (empty())
3839     Завершает вызов без значения
3841   Объявляет — const size_t hash_of_arg = hash_ref()(key);
3842   Объявляет — const auto assert_consistent = [&](const ctrl_t*, slot_type* slot) { const value_type& element = PolicyTraits::element(slot); const bool is_key_equal = PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, element); if (!is_key_equal) return; const size_t hash_of_slot = PolicyTraits::apply(HashElement{hash_ref()}, element); const bool is_hash_equal = hash_of_arg == hash_of_slot; if (!is_hash_equal) { // In this case, we're going to crash. Do a couple of other checks for // idempotence issues. Recalculating hash/eq here is also convenient for // debugging with gdb/lldb. const size_t once_more_hash_arg = hash_ref()(key); assert(hash_of_arg == once_more_hash_arg && "hash is not idempotent."); const size_t once_more_hash_slot = PolicyTraits::apply(HashElement{hash_ref()}, element); assert(hash_of_slot == once_more_hash_slot && "hash is not idempotent."); const bool once_more_eq = PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, element); assert(is_key_equal == once_more_eq && "equality is not idempotent."); } assert((!is_key_equal || is_hash_equal) && "eq(k1, k2) must imply that hash(k1) == hash(k2). " "hash/eq functors are inconsistent."); };
3870   Если (is_soo())
3871     Вызывает assert_consistent(/*unused*/ nullptr, soo_slot())
3872     Завершает вызов без значения
3875   Если (capacity() > 16)
3875     Завершает вызов без значения
3876   Вызывает IterateOverFullSlots(common(), slot_array(), assert_consistent)
```

<a id="sym-2066646"></a>

## absl::container_internal::raw_hash_set::AssertHashEqConsistent::__anondde0574e0702

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3842 · function

```
absl::container_internal::raw_hash_set::AssertHashEqConsistent::__anondde0574e0702(const ctrl_t*, slot_type* slot)
```

Лямбда AST · строки 3842–3868

```
3842 Захват лямбды — [&]
3843 Объявляет — const value_type& element = PolicyTraits::element(slot);
3844 Объявляет — const bool is_key_equal = PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, element);
3846 Если (!is_key_equal)
3846   Завершает вызов без значения
3848 Объявляет — const size_t hash_of_slot = PolicyTraits::apply(HashElement{hash_ref()}, element);
3850 Объявляет — const bool is_hash_equal = hash_of_arg == hash_of_slot;
3851 Если (!is_hash_equal)
3855   Объявляет — const size_t once_more_hash_arg = hash_ref()(key);
3856   Вызывает assert(hash_of_arg == once_more_hash_arg && "hash is not idempotent.")
3857   Объявляет — const size_t once_more_hash_slot = PolicyTraits::apply(HashElement{hash_ref()}, element);
3859   Вызывает assert(hash_of_slot == once_more_hash_slot && "hash is not idempotent.")
3861   Объявляет — const bool once_more_eq = PolicyTraits::apply(EqualElement<K>{key, eq_ref()}, element);
3863   Вызывает assert(is_key_equal == once_more_eq && "equality is not idempotent.")
3865 Вызывает assert((!is_key_equal || is_hash_equal) && "eq(k1, k2) must imply that hash(k1) == hash(k2). " "hash/eq functors are inconsistent.")
```

<a id="sym-2066647"></a>

## absl::container_internal::raw_hash_set::find_or_prepare_insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3884 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::find_or_prepare_insert(const K & key)
```

AST · строки 3884–3888

```
3885 Вызывает AssertHashEqConsistent(key)
3886 Если (is_soo())
3886   Возвращает find_or_prepare_insert_soo(key)
3887 Возвращает find_or_prepare_insert_non_soo(key)
```

<a id="sym-2066648"></a>

## absl::container_internal::raw_hash_set::emplace_at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3899 · function

```
void absl::container_internal::raw_hash_set::emplace_at(iterator iter,Args &&...args)
```

AST · строки 3899–3904

```
3900 Вызывает construct(iter.slot(), std::forward<Args>(args)...)
3902 Вызывает assert(PolicyTraits::apply(FindElement{*this}, *iter) == iter && "constructed value does not match the lookup key")
```

<a id="sym-2066649"></a>

## absl::container_internal::raw_hash_set::iterator_at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3906 · function

```
iterator absl::container_internal::raw_hash_set::iterator_at(size_t i)
```

Границы Ctags · строки 3906–3908

```
3907 Возвращает {control() + i, slot_array() + i, common().generation_ptr()}
```

<a id="sym-2066650"></a>

## absl::container_internal::raw_hash_set::iterator_at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3909 · function

```
const_iterator absl::container_internal::raw_hash_set::iterator_at(size_t i) const
```

Границы Ctags · строки 3909–3911

```
3910 Возвращает const_cast<raw_hash_set*>(this)->iterator_at(i)
```

<a id="sym-2066651"></a>

## absl::container_internal::raw_hash_set::unchecked_deref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3913 · function

```
reference absl::container_internal::raw_hash_set::unchecked_deref(iterator it)
```

Возвращает результат it.unchecked_deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3913–3913

```
3913 Возвращает it.unchecked_deref()
```

<a id="sym-2066652"></a>

## absl::container_internal::raw_hash_set::growth_left

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3928 · function

```
size_t absl::container_internal::raw_hash_set::growth_left() const
```

AST · строки 3928–3931

```
3929 Вызывает assert(!is_soo())
3930 Возвращает common().growth_left()
```

<a id="sym-2066653"></a>

## absl::container_internal::raw_hash_set::growth_info

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3933 · function

```
GrowthInfo & absl::container_internal::raw_hash_set::growth_info()
```

Границы Ctags · строки 3933–3936

```
3934 Вызывает assert(!is_soo())
3935 Возвращает common().growth_info()
```

<a id="sym-2066654"></a>

## absl::container_internal::raw_hash_set::growth_info

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3937 · function

```
GrowthInfo absl::container_internal::raw_hash_set::growth_info() const
```

AST · строки 3937–3940

```
3938 Вызывает assert(!is_soo())
3939 Возвращает common().growth_info()
```

<a id="sym-2066655"></a>

## absl::container_internal::raw_hash_set::prefetch_heap_block

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3945 · function

```
void absl::container_internal::raw_hash_set::prefetch_heap_block() const
```

AST · строки 3945–3950

```
3946 Вызывает assert(!is_soo())
3947 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_prefetch) || defined(__GNUC__)
3948   Вызывает __builtin_prefetch(control(), 0, 1)
```

<a id="sym-2066656"></a>

## absl::container_internal::raw_hash_set::common

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3952 · function

```
CommonFields & absl::container_internal::raw_hash_set::common()
```

Границы Ctags · строки 3952–3952

```
3952 Возвращает settings_.template get<0>()
```

<a id="sym-2066657"></a>

## absl::container_internal::raw_hash_set::common

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3953 · function

```
const CommonFields & absl::container_internal::raw_hash_set::common() const
```

Границы Ctags · строки 3953–3953

```
3953 Возвращает settings_.template get<0>()
```

<a id="sym-2066658"></a>

## absl::container_internal::raw_hash_set::control

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3955 · function

```
ctrl_t * absl::container_internal::raw_hash_set::control() const
```

AST · строки 3955–3958

```
3956 Вызывает assert(!is_soo())
3957 Возвращает common().control()
```

<a id="sym-2066659"></a>

## absl::container_internal::raw_hash_set::slot_array

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3959 · function

```
slot_type * absl::container_internal::raw_hash_set::slot_array() const
```

AST · строки 3959–3962

```
3960 Вызывает assert(!is_soo())
3961 Возвращает static_cast<slot_type*>(common().slot_array())
```

<a id="sym-2066660"></a>

## absl::container_internal::raw_hash_set::soo_slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3963 · function

```
slot_type * absl::container_internal::raw_hash_set::soo_slot()
```

AST · строки 3963–3966

```
3964 Вызывает assert(is_soo())
3965 Возвращает static_cast<slot_type*>(common().soo_data())
```

<a id="sym-2066661"></a>

## absl::container_internal::raw_hash_set::soo_slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3967 · function

```
const slot_type * absl::container_internal::raw_hash_set::soo_slot() const
```

AST · строки 3967–3969

```
3968 Возвращает const_cast<raw_hash_set*>(this)->soo_slot()
```

<a id="sym-2066662"></a>

## absl::container_internal::raw_hash_set::soo_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3970 · function

```
iterator absl::container_internal::raw_hash_set::soo_iterator()
```

AST · строки 3970–3972

```
3971 Возвращает {SooControl(), soo_slot(), common().generation_ptr()}
```

<a id="sym-2066663"></a>

## absl::container_internal::raw_hash_set::soo_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3973 · function

```
const_iterator absl::container_internal::raw_hash_set::soo_iterator() const
```

AST · строки 3973–3975

```
3974 Возвращает const_cast<raw_hash_set*>(this)->soo_iterator()
```

<a id="sym-2066664"></a>

## absl::container_internal::raw_hash_set::infoz

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3976 · function

```
HashtablezInfoHandle absl::container_internal::raw_hash_set::infoz()
```

AST · строки 3976–3979

```
3977 Вызывает assert(!is_soo())
3978 Возвращает common().infoz()
```

<a id="sym-2066665"></a>

## absl::container_internal::raw_hash_set::hash_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3981 · function

```
hasher & absl::container_internal::raw_hash_set::hash_ref()
```

Границы Ctags · строки 3981–3981

```
3981 Возвращает settings_.template get<1>()
```

<a id="sym-2066666"></a>

## absl::container_internal::raw_hash_set::hash_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3982 · function

```
const hasher & absl::container_internal::raw_hash_set::hash_ref() const
```

Границы Ctags · строки 3982–3982

```
3982 Возвращает settings_.template get<1>()
```

<a id="sym-2066667"></a>

## absl::container_internal::raw_hash_set::eq_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3983 · function

```
key_equal & absl::container_internal::raw_hash_set::eq_ref()
```

Границы Ctags · строки 3983–3983

```
3983 Возвращает settings_.template get<2>()
```

<a id="sym-2066668"></a>

## absl::container_internal::raw_hash_set::eq_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3984 · function

```
const key_equal & absl::container_internal::raw_hash_set::eq_ref() const
```

Границы Ctags · строки 3984–3984

```
3984 Возвращает settings_.template get<2>()
```

<a id="sym-2066669"></a>

## absl::container_internal::raw_hash_set::alloc_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3985 · function

```
allocator_type & absl::container_internal::raw_hash_set::alloc_ref()
```

Границы Ctags · строки 3985–3985

```
3985 Возвращает settings_.template get<3>()
```

<a id="sym-2066670"></a>

## absl::container_internal::raw_hash_set::alloc_ref

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3986 · function

```
const allocator_type & absl::container_internal::raw_hash_set::alloc_ref() const
```

Границы Ctags · строки 3986–3988

```
3987 Возвращает settings_.template get<3>()
```

<a id="sym-2066671"></a>

## absl::container_internal::raw_hash_set::get_hash_ref_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3990 · function

```
const void * absl::container_internal::raw_hash_set::get_hash_ref_fn(const CommonFields & common)
```

AST · строки 3990–3993

```
3991 Объявляет — auto* h = reinterpret_cast<const raw_hash_set*>(&common);
3992 Возвращает &h->hash_ref()
```

<a id="sym-2066672"></a>

## absl::container_internal::raw_hash_set::transfer_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3994 · function

```
void absl::container_internal::raw_hash_set::transfer_slot_fn(void * set,void * dst,void * src)
```

AST · строки 3994–3997

```
3995 Объявляет — auto* h = static_cast<raw_hash_set*>(set);
3996 Вызывает h->transfer(static_cast<slot_type*>(dst), static_cast<slot_type*>(src))
```

<a id="sym-2066673"></a>

## absl::container_internal::raw_hash_set::dealloc_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 3999 · function

```
void absl::container_internal::raw_hash_set::dealloc_fn(CommonFields & common,const PolicyFunctions &)
```

AST · строки 3999–4010

```
4000 Объявляет — auto* set = reinterpret_cast<raw_hash_set*>(&common);
4003 Вызывает SanitizerUnpoisonMemoryRegion(common.slot_array(), sizeof(slot_type) * common.capacity())
4006 Вызывает common.infoz().Unregister()
4007 Вызывает Deallocate<BackingArrayAlignment(alignof(slot_type))>( &set->alloc_ref(), common.backing_array_start(), common.alloc_size(sizeof(slot_type), alignof(slot_type)))
```

<a id="sym-2066674"></a>

## absl::container_internal::raw_hash_set::GetPolicyFunctions

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4012 · function

```
const PolicyFunctions & absl::container_internal::raw_hash_set::GetPolicyFunctions()
```

Границы Ctags · строки 4012–4029

```
4013 Объявляет — static constexpr PolicyFunctions value = { sizeof(slot_type), // TODO(b/328722020): try to type erase // for standard layout and alignof(Hash) <= alignof(CommonFields). std::is_empty<hasher>::value ? &GetHashRefForEmptyHasher : &raw_hash_set::get_hash_ref_fn, PolicyTraits::template get_hash_slot_fn<hasher>(), PolicyTraits::transfer_uses_memcpy() ? TransferRelocatable<sizeof(slot_type)> : &raw_hash_set::transfer_slot_fn, (std::is_same<SlotAlloc, std::allocator<slot_type>>::value ? &DeallocateStandard<alignof(slot_type)> : &raw_hash_set::dealloc_fn), &raw_hash_set::resize_impl, };
4028 Возвращает value
```

<a id="sym-2066675"></a>

## absl::container_internal::HashtableFreeFunctionsAccess::EraseIf

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4043 · function

```
Set::size_type absl::container_internal::HashtableFreeFunctionsAccess::EraseIf(Predicate & pred,Set * c)
```

AST с фрагментами · строки 4043–4073

```
4044 Если (c->empty())
4045   Возвращает 0
4047 Если (c->is_soo())
4048   Объявляет — auto it = c->soo_iterator();
4049   Если (!pred(*it))
4050     Вызывает assert(c->size() == 1 && "hash table was modified unexpectedly")
4051     Возвращает 0
4053   Вызывает c->destroy(it.slot())
4054   Вызывает c->common().set_empty_soo()
4055   Возвращает 1
4057 Объявляет — ABSL_ATTRIBUTE_UNUSED const size_t original_size_for_assert = c->size();
4058 Объявляет — size_t num_deleted = 0;
4059 Вызывает IterateOverFullSlots( c->common(), c->slot_array(), [&](const ctrl_t* ctrl, auto* slot) { if (pred(Set::PolicyTraits::element(slot))) { c->destroy(slot); EraseMetaOnly(c->common(), static_cast<size_t>(ctrl - c->control()), sizeof(*slot)); ++num_deleted; } })
4070 Вызывает assert(original_size_for_assert - num_deleted == c->size() && "hash table was modified unexpectedly")
4072 Возвращает num_deleted
```

<a id="sym-2066676"></a>

## absl::container_internal::HashtableFreeFunctionsAccess::EraseIf::__anondde0574e0802

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4060 · function

```
absl::container_internal::HashtableFreeFunctionsAccess::EraseIf::__anondde0574e0802(const ctrl_t* ctrl, auto* slot)
```

Лямбда AST · строки 4060–4067

```
4060 Захват лямбды — [&]
4061 Если (pred(Set::PolicyTraits::element(slot)))
4062   Вызывает c->destroy(slot)
4063   Вызывает EraseMetaOnly(c->common(), static_cast<size_t>(ctrl - c->control()), sizeof(*slot))
4065   Операция — ++num_deleted
```

<a id="sym-2066677"></a>

## absl::container_internal::HashtableFreeFunctionsAccess::ForEach

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4076 · function

```
void absl::container_internal::HashtableFreeFunctionsAccess::ForEach(Callback & cb,Set * c)
```

AST · строки 4076–4090

```
4077 Если (c->empty())
4078   Завершает вызов без значения
4080 Если (c->is_soo())
4081   Вызывает cb(*c->soo_iterator())
4082   Завершает вызов без значения
4084 Операция — using ElementTypeWithConstness = decltype(*c->begin());
4085 Вызывает IterateOverFullSlots( c->common(), c->slot_array(), [&cb](const ctrl_t*, auto* slot) { ElementTypeWithConstness& element = Set::PolicyTraits::element(slot); cb(element); })
```

<a id="sym-2066678"></a>

## absl::container_internal::HashtableFreeFunctionsAccess::ForEach::__anondde0574e0902

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4086 · function

```
absl::container_internal::HashtableFreeFunctionsAccess::ForEach::__anondde0574e0902(const ctrl_t*, auto* slot)
```

Лямбда AST · строки 4086–4089

```
4086 Захват лямбды — [&cb]
4087 Объявляет — ElementTypeWithConstness& element = Set::PolicyTraits::element(slot);
4088 Вызывает cb(element)
```

<a id="sym-2066679"></a>

## absl::container_internal::EraseIf

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4095 · function

```
raw_hash_set<P,H,E,A>::size_type absl::container_internal::EraseIf(Predicate & pred,raw_hash_set<P,H,E,A> * c)
```

Возвращает результат HashtableFreeFunctionsAccess::EraseIf с аргументами pred, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4095–4098

```
4097 Возвращает HashtableFreeFunctionsAccess::EraseIf(pred, c)
```

<a id="sym-2066680"></a>

## absl::container_internal::ForEach

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4102 · function

```
void absl::container_internal::ForEach(Callback & cb,raw_hash_set<P,H,E,A> * c)
```

Возвращает результат HashtableFreeFunctionsAccess::ForEach с аргументами cb, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4102–4104

```
4103 Возвращает HashtableFreeFunctionsAccess::ForEach(cb, c)
```

<a id="sym-2066681"></a>

## absl::container_internal::ForEach

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4106 · function

```
void absl::container_internal::ForEach(Callback & cb,const raw_hash_set<P,H,E,A> * c)
```

Возвращает результат HashtableFreeFunctionsAccess::ForEach с аргументами cb, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4106–4108

```
4107 Возвращает HashtableFreeFunctionsAccess::ForEach(cb, c)
```

<a id="sym-2066682"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4116 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes(const Set & set,const typename Set::key_type & key)
```

AST с фрагментами · строки 4116–4137

```
4118 Если (set.is_soo())
4118   Возвращает 0
4119 Объявляет — size_t num_probes = 0;
4120 Объявляет — size_t hash = set.hash_ref()(key);
4121 Объявляет — auto seq = probe(set.common(), hash);
4122 Объявляет — const ctrl_t* ctrl = set.control();
4123 Цикл с условием — while (true)
4124   Объявляет — container_internal::Group g{ctrl + seq.offset()};
4125   Перебор — for (uint32_t i : g.Match(container_internal::H2(hash)))
4126     Если (Traits::apply( typename Set::template EqualElement<typename Set::key_type>{ key, set.eq_ref()}, Traits::element(set.slot_array() + seq.offset(i)))) return num_probes; ++num_probes
4131       Операция — ;
4133   Если (g.MaskEmpty())
4133     Возвращает num_probes
4134   Вызывает seq.next()
4135   Операция — ++num_probes
```

<a id="sym-2066683"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::AllocatedByteSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/raw_hash_set.h, строка 4139 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::AllocatedByteSize(const Set & c)
```

AST · строки 4139–4154

```
4140 Объявляет — size_t capacity = c.capacity();
4141 Если (capacity == 0)
4141   Возвращает 0
4142 Объявляет — size_t m = c.is_soo() ? 0 : c.common().alloc_size(sizeof(Slot), alignof(Slot));
4145 Объявляет — size_t per_slot = Traits::space_used(static_cast<const Slot*>(nullptr));
4146 Если (per_slot != ~size_t{})
4147   Обновляет m операцией += с per_slot * c.size()
4148 Иначе
4149   Цикл — for (auto it = c.begin(); it != c.end(); ++it)
4150     Обновляет m операцией += с Traits::space_used(it.slot())
4153 Возвращает m
```

<a id="sym-2066684"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 47 · prototype

```
absl::container_internal::CountingAllocator::CountingAllocator()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066685"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 48 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(int64_t * bytes_used)
```

AST · строки 48–48

```
48 Инициализирует — : bytes_used_(bytes_used)
48 Пустое тело функции.
```

<a id="sym-2066686"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 49 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(int64_t * bytes_used,int64_t * instance_count)
```

AST · строки 49–50

```
50 Инициализирует — : bytes_used_(bytes_used), instance_count_(instance_count)
50 Пустое тело функции.
```

<a id="sym-2066687"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 53 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(const CountingAllocator<U> & x)
```

AST · строки 53–54

```
54 Инициализирует — : bytes_used_(x.bytes_used_), instance_count_(x.instance_count_)
54 Пустое тело функции.
```

<a id="sym-2066688"></a>

## absl::container_internal::CountingAllocator::allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 56 · function

```
pointer absl::container_internal::CountingAllocator::allocate(size_type n,typename AllocatorTraits::const_void_pointer hint=nullptr)
```

AST · строки 56–65

```
59 Объявляет — Allocator allocator;
60 Объявляет — pointer ptr = AllocatorTraits::allocate(allocator, n, hint);
61 Если (bytes_used_ != nullptr)
62   Обновляет *bytes_used_ операцией += с n * sizeof(T)
64 Возвращает ptr
```

<a id="sym-2066689"></a>

## absl::container_internal::CountingAllocator::deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 67 · function

```
void absl::container_internal::CountingAllocator::deallocate(pointer p,size_type n)
```

AST · строки 67–73

```
68 Объявляет — Allocator allocator;
69 Вызывает AllocatorTraits::deallocate(allocator, p, n)
70 Если (bytes_used_ != nullptr)
71   Обновляет *bytes_used_ операцией -= с n * sizeof(T)
```

<a id="sym-2066690"></a>

## absl::container_internal::CountingAllocator::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 76 · function

```
void absl::container_internal::CountingAllocator::construct(U * p,Args &&...args)
```

AST · строки 76–82

```
77 Объявляет — Allocator allocator;
78 Вызывает AllocatorTraits::construct(allocator, p, std::forward<Args>(args)...)
79 Если (instance_count_ != nullptr)
80   Обновляет *instance_count_ операцией += с 1
```

<a id="sym-2066691"></a>

## absl::container_internal::CountingAllocator::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 85 · function

```
void absl::container_internal::CountingAllocator::destroy(U * p)
```

AST · строки 85–99

```
86 Объявляет — Allocator allocator;
88 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
89   Операция — #pragma GCC diagnostic push
90   Операция — #pragma GCC diagnostic ignored "-Wuse-after-free"
92 Вызывает AllocatorTraits::destroy(allocator, p)
93 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
94   Операция — #pragma GCC diagnostic pop
96 Если (instance_count_ != nullptr)
97   Обновляет *instance_count_ операцией -= с 1
```

<a id="sym-2066692"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 107 · function

```
bool absl::container_internal::operator ==(const CountingAllocator & a,const CountingAllocator & b)
```

AST · строки 107–111

```
109 Возвращает a.bytes_used_ == b.bytes_used_ && a.instance_count_ == b.instance_count_
```

<a id="sym-2066693"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 113 · function

```
bool absl::container_internal::operator !=(const CountingAllocator & a,const CountingAllocator & b)
```

AST · строки 113–116

```
115 Возвращает !(a == b)
```

<a id="sym-2066694"></a>

## absl::container_internal::CopyAssignPropagatingCountingAlloc::CopyAssignPropagatingCountingAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 130 · function

```
absl::container_internal::CopyAssignPropagatingCountingAlloc::CopyAssignPropagatingCountingAlloc(const CopyAssignPropagatingCountingAlloc<U> & other)
```

AST · строки 130–132

```
132 Инициализирует — : Base(other.bytes_used_, other.instance_count_)
132 Пустое тело функции.
```

<a id="sym-2066695"></a>

## absl::container_internal::MoveAssignPropagatingCountingAlloc::MoveAssignPropagatingCountingAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 148 · function

```
absl::container_internal::MoveAssignPropagatingCountingAlloc::MoveAssignPropagatingCountingAlloc(const MoveAssignPropagatingCountingAlloc<U> & other)
```

AST · строки 148–150

```
150 Инициализирует — : Base(other.bytes_used_, other.instance_count_)
150 Пустое тело функции.
```

<a id="sym-2066696"></a>

## absl::container_internal::SwapPropagatingCountingAlloc::SwapPropagatingCountingAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 166 · function

```
absl::container_internal::SwapPropagatingCountingAlloc::SwapPropagatingCountingAlloc(const SwapPropagatingCountingAlloc<U> & other)
```

AST · строки 166–168

```
168 Инициализирует — : Base(other.bytes_used_, other.instance_count_)
168 Пустое тело функции.
```

<a id="sym-2066697"></a>

## absl::container_internal::MinimumAlignmentAlloc::MinimumAlignmentAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 180 · prototype

```
absl::container_internal::MinimumAlignmentAlloc::MinimumAlignmentAlloc()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066698"></a>

## absl::container_internal::MinimumAlignmentAlloc::MinimumAlignmentAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 183 · function

```
absl::container_internal::MinimumAlignmentAlloc::MinimumAlignmentAlloc(const MinimumAlignmentAlloc<U> &)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-2066699"></a>

## absl::container_internal::MinimumAlignmentAlloc::allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 190 · function

```
T * absl::container_internal::MinimumAlignmentAlloc::allocate(size_t n)
```

AST · строки 190–195

```
191 Объявляет — T* ptr = std::allocator<T>::allocate(n + 1);
192 Объявляет — char* cptr = reinterpret_cast<char*>(ptr);
193 Обновляет cptr операцией += с alignof(T)
194 Возвращает reinterpret_cast<T*>(cptr)
```

<a id="sym-2066700"></a>

## absl::container_internal::MinimumAlignmentAlloc::deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 197 · function

```
void absl::container_internal::MinimumAlignmentAlloc::deallocate(T * ptr,size_t n)
```

AST · строки 197–201

```
198 Объявляет — char* cptr = reinterpret_cast<char*>(ptr);
199 Обновляет cptr операцией -= с alignof(T)
200 Вызывает std::allocator<T>::deallocate(reinterpret_cast<T*>(cptr), n + 1)
```

<a id="sym-2066701"></a>

## absl::container_internal::IsAssertEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 204 · function

```
bool absl::container_internal::IsAssertEnabled()
```

AST · строки 204–212

```
206 Объявляет — bool assert_enabled = false;
207 Вызывает assert([&]() { // NOLINT assert_enabled = true; return true; }())
211 Возвращает assert_enabled
```

<a id="sym-2066702"></a>

## absl::container_internal::IsAssertEnabled::__anonfb087f560102

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 207 · function

```
absl::container_internal::IsAssertEnabled::__anonfb087f560102()
```

Лямбда AST · строки 207–210

```
207 Захват лямбды — [&]
208 Записывает в assert_enabled значение true
209 Возвращает true
```

<a id="sym-2066703"></a>

## absl::container_internal::TestCopyAssignAllocPropagation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 215 · function

```
void absl::container_internal::TestCopyAssignAllocPropagation()
```

AST · строки 215–257

```
216 Объявляет — int64_t bytes1 = 0, instances1 = 0, bytes2 = 0, instances2 = 0;
217 Объявляет — CopyAssignPropagatingCountingAlloc<int> allocator1(&bytes1, &instances1);
218 Объявляет — CopyAssignPropagatingCountingAlloc<int> allocator2(&bytes2, &instances2);
222 Объявляет — Container<CopyAssignPropagatingCountingAlloc<int>> c1(allocator1);
223 Объявляет — Container<CopyAssignPropagatingCountingAlloc<int>> c2(allocator2);
225 Цикл — for (int i = 0; i < 100; ++i)
225   Вызывает c1.insert(i)
227 Вызывает EXPECT_NE(c2.get_allocator(), allocator1)
228 Вызывает EXPECT_EQ(instances1, 100)
229 Вызывает EXPECT_EQ(instances2, 0)
231 Записывает в c2 значение c1
233 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
234 Вызывает EXPECT_EQ(instances1, 200)
235 Вызывает EXPECT_EQ(instances2, 0)
239 Объявляет — Container<CountingAllocator<int>> c1(allocator1), c2(allocator2);
241 Цикл — for (int i = 0; i < 100; ++i)
241   Вызывает c1.insert(i)
243 Вызывает EXPECT_EQ(c2.get_allocator(), allocator2)
244 Вызывает EXPECT_EQ(instances1, 100)
245 Вызывает EXPECT_EQ(instances2, 0)
247 Записывает в c2 значение c1
249 Вызывает EXPECT_EQ(c2.get_allocator(), allocator2)
250 Вызывает EXPECT_EQ(instances1, 100)
251 Вызывает EXPECT_EQ(instances2, 100)
253 Вызывает EXPECT_EQ(bytes1, 0)
254 Вызывает EXPECT_EQ(instances1, 0)
255 Вызывает EXPECT_EQ(bytes2, 0)
256 Вызывает EXPECT_EQ(instances2, 0)
```

<a id="sym-2066704"></a>

## absl::container_internal::TestMoveAssignAllocPropagation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 260 · function

```
void absl::container_internal::TestMoveAssignAllocPropagation()
```

AST · строки 260–319

```
261 Объявляет — int64_t bytes1 = 0, instances1 = 0, bytes2 = 0, instances2 = 0;
262 Объявляет — MoveAssignPropagatingCountingAlloc<int> allocator1(&bytes1, &instances1);
263 Объявляет — MoveAssignPropagatingCountingAlloc<int> allocator2(&bytes2, &instances2);
267 Объявляет — Container<MoveAssignPropagatingCountingAlloc<int>> c1(allocator1);
268 Объявляет — Container<MoveAssignPropagatingCountingAlloc<int>> c2(allocator2);
270 Цикл — for (int i = 0; i < 100; ++i)
270   Вызывает c1.insert(i)
272 Вызывает EXPECT_NE(c2.get_allocator(), allocator1)
273 Вызывает EXPECT_EQ(instances1, 100)
274 Вызывает EXPECT_EQ(instances2, 0)
276 Записывает в c2 значение std::move(c1)
278 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
279 Вызывает EXPECT_EQ(instances1, 100)
280 Вызывает EXPECT_EQ(instances2, 0)
284 Объявляет — Container<CountingAllocator<int>> c1(allocator1), c2(allocator1);
286 Цикл — for (int i = 0; i < 100; ++i)
286   Вызывает c1.insert(i)
288 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
289 Вызывает EXPECT_EQ(instances1, 100)
290 Вызывает EXPECT_EQ(instances2, 0)
292 Записывает в c2 значение std::move(c1)
294 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
295 Вызывает EXPECT_EQ(instances1, 100)
296 Вызывает EXPECT_EQ(instances2, 0)
300 Объявляет — Container<CountingAllocator<int>> c1(allocator1), c2(allocator2);
302 Цикл — for (int i = 0; i < 100; ++i)
302   Вызывает c1.insert(i)
304 Вызывает EXPECT_NE(c2.get_allocator(), allocator1)
305 Вызывает EXPECT_EQ(instances1, 100)
306 Вызывает EXPECT_EQ(instances2, 0)
308 Записывает в c2 значение std::move(c1)
310 Вызывает EXPECT_EQ(c2.get_allocator(), allocator2)
311 Вызывает EXPECT_LE(instances1, 100)
313 Вызывает EXPECT_EQ(instances2, 100)
315 Вызывает EXPECT_EQ(bytes1, 0)
316 Вызывает EXPECT_EQ(instances1, 0)
317 Вызывает EXPECT_EQ(bytes2, 0)
318 Вызывает EXPECT_EQ(instances2, 0)
```

<a id="sym-2066705"></a>

## absl::container_internal::TestSwapAllocPropagation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 322 · function

```
void absl::container_internal::TestSwapAllocPropagation()
```

AST · строки 322–374

```
323 Объявляет — int64_t bytes1 = 0, instances1 = 0, bytes2 = 0, instances2 = 0;
324 Объявляет — SwapPropagatingCountingAlloc<int> allocator1(&bytes1, &instances1);
325 Объявляет — SwapPropagatingCountingAlloc<int> allocator2(&bytes2, &instances2);
329 Объявляет — Container<SwapPropagatingCountingAlloc<int>> c1(allocator1), c2(allocator2);
331 Цикл — for (int i = 0; i < 100; ++i)
331   Вызывает c1.insert(i)
333 Вызывает EXPECT_NE(c2.get_allocator(), allocator1)
334 Вызывает EXPECT_EQ(instances1, 100)
335 Вызывает EXPECT_EQ(instances2, 0)
337 Вызывает c2.swap(c1)
339 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
340 Вызывает EXPECT_EQ(instances1, 100)
341 Вызывает EXPECT_EQ(instances2, 0)
345 Объявляет — Container<CountingAllocator<int>> c1(allocator1), c2(allocator1);
347 Цикл — for (int i = 0; i < 100; ++i)
347   Вызывает c1.insert(i)
349 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
350 Вызывает EXPECT_EQ(instances1, 100)
351 Вызывает EXPECT_EQ(instances2, 0)
353 Вызывает c2.swap(c1)
355 Вызывает EXPECT_EQ(c2.get_allocator(), allocator1)
356 Вызывает EXPECT_EQ(instances1, 100)
357 Вызывает EXPECT_EQ(instances2, 0)
361 Объявляет — Container<CountingAllocator<int>> c1(allocator1), c2(allocator2);
363 Цикл — for (int i = 0; i < 100; ++i)
363   Вызывает c1.insert(i)
365 Вызывает EXPECT_NE(c1.get_allocator(), c2.get_allocator())
366 Если (IsAssertEnabled())
367   Вызывает EXPECT_DEATH_IF_SUPPORTED(c2.swap(c1), "")
370 Вызывает EXPECT_EQ(bytes1, 0)
371 Вызывает EXPECT_EQ(instances1, 0)
372 Вызывает EXPECT_EQ(bytes2, 0)
373 Вызывает EXPECT_EQ(instances2, 0)
```

<a id="sym-2066706"></a>

## absl::container_internal::TestAllocPropagation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_allocator.h, строка 377 · function

```
void absl::container_internal::TestAllocPropagation()
```

AST · строки 377–381

```
378 Вызывает TestCopyAssignAllocPropagation<Container>()
379 Вызывает TestMoveAssignAllocPropagation<Container>()
380 Вызывает TestSwapAllocPropagation<Container>()
```

<a id="sym-2066707"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 34 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(int x)
```

AST · строки 34–37

```
34 Инициализирует — : value_(x)
35 Операция — ++num_instances_
36 Операция — ++num_live_instances_
```

<a id="sym-2066708"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 38 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(const BaseCountedInstance & x)
```

AST · строки 38–43

```
39 Инициализирует — : value_(x.value_), is_live_(x.is_live_)
40 Операция — ++num_instances_
41 Если (is_live_)
41   Операция — ++num_live_instances_
42 Операция — ++num_copies_
```

<a id="sym-2066709"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 44 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(BaseCountedInstance && x)
```

AST · строки 44–49

```
45 Инициализирует — : value_(x.value_), is_live_(x.is_live_)
46 Записывает в x.is_live_ значение false
47 Операция — ++num_instances_
48 Операция — ++num_moves_
```

<a id="sym-2066710"></a>

## absl::test_internal::BaseCountedInstance::~BaseCountedInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 50 · function

```
absl::test_internal::BaseCountedInstance::~BaseCountedInstance()
```

AST · строки 50–53

```
51 Операция — --num_instances_
52 Если (is_live_)
52   Операция — --num_live_instances_
```

<a id="sym-2066711"></a>

## absl::test_internal::BaseCountedInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 55 · function

```
BaseCountedInstance & absl::test_internal::BaseCountedInstance::operator =(const BaseCountedInstance & x)
```

Границы Ctags · строки 55–62

```
56 Записывает в value_ значение x.value_
57 Если (is_live_)
57   Операция — --num_live_instances_
58 Записывает в is_live_ значение x.is_live_
59 Если (is_live_)
59   Операция — ++num_live_instances_
60 Операция — ++num_copies_
61 Возвращает *this
```

<a id="sym-2066712"></a>

## absl::test_internal::BaseCountedInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 63 · function

```
BaseCountedInstance & absl::test_internal::BaseCountedInstance::operator =(BaseCountedInstance && x)
```

Границы Ctags · строки 63–70

```
64 Записывает в value_ значение x.value_
65 Если (is_live_)
65   Операция — --num_live_instances_
66 Записывает в is_live_ значение x.is_live_
67 Записывает в x.is_live_ значение false
68 Операция — ++num_moves_
69 Возвращает *this
```

<a id="sym-2066713"></a>

## absl::test_internal::BaseCountedInstance::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 72 · function

```
bool absl::test_internal::BaseCountedInstance::operator ==(const BaseCountedInstance & x) const
```

AST · строки 72–75

```
73 Операция — ++num_comparisons_
74 Возвращает value_ == x.value_
```

<a id="sym-2066714"></a>

## absl::test_internal::BaseCountedInstance::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 77 · function

```
bool absl::test_internal::BaseCountedInstance::operator !=(const BaseCountedInstance & x) const
```

AST · строки 77–80

```
78 Операция — ++num_comparisons_
79 Возвращает value_ != x.value_
```

<a id="sym-2066715"></a>

## absl::test_internal::BaseCountedInstance::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 82 · function

```
bool absl::test_internal::BaseCountedInstance::operator <(const BaseCountedInstance & x) const
```

AST · строки 82–85

```
83 Операция — ++num_comparisons_
84 Возвращает value_ < x.value_
```

<a id="sym-2066716"></a>

## absl::test_internal::BaseCountedInstance::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 87 · function

```
bool absl::test_internal::BaseCountedInstance::operator >(const BaseCountedInstance & x) const
```

AST · строки 87–90

```
88 Операция — ++num_comparisons_
89 Возвращает value_ > x.value_
```

<a id="sym-2066717"></a>

## absl::test_internal::BaseCountedInstance::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 92 · function

```
bool absl::test_internal::BaseCountedInstance::operator <=(const BaseCountedInstance & x) const
```

AST · строки 92–95

```
93 Операция — ++num_comparisons_
94 Возвращает value_ <= x.value_
```

<a id="sym-2066718"></a>

## absl::test_internal::BaseCountedInstance::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 97 · function

```
bool absl::test_internal::BaseCountedInstance::operator >=(const BaseCountedInstance & x) const
```

AST · строки 97–100

```
98 Операция — ++num_comparisons_
99 Возвращает value_ >= x.value_
```

<a id="sym-2066719"></a>

## absl::test_internal::BaseCountedInstance::compare

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 102 · function

```
absl::weak_ordering absl::test_internal::BaseCountedInstance::compare(const BaseCountedInstance & x) const
```

AST · строки 102–108

```
103 Операция — ++num_comparisons_
104 Возвращает value_ < x.value_ ? absl::weak_ordering::less : value_ == x.value_ ? absl::weak_ordering::equivalent : absl::weak_ordering::greater
```

<a id="sym-2066720"></a>

## absl::test_internal::BaseCountedInstance::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 110 · function

```
int absl::test_internal::BaseCountedInstance::value() const
```

AST · строки 110–113

```
111 Если (!is_live_)
111   Вызывает std::abort()
112 Возвращает value_
```

<a id="sym-2066721"></a>

## absl::test_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 115 · function

```
std::ostream & absl::test_internal::operator <<(std::ostream & o,const BaseCountedInstance & v)
```

Границы Ctags · строки 115–118

```
117 Возвращает o << "[value:" << v.value() << "]"
```

<a id="sym-2066722"></a>

## absl::test_internal::BaseCountedInstance::SwapImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 121 · function

```
void absl::test_internal::BaseCountedInstance::SwapImpl(BaseCountedInstance & lhs,BaseCountedInstance & rhs)
```

AST · строки 121–128

```
124 Объявляет — using std::swap;
125 Вызывает swap(lhs.value_, rhs.value_)
126 Вызывает swap(lhs.is_live_, rhs.is_live_)
127 Операция — ++BaseCountedInstance::num_swaps_
```

<a id="sym-2066723"></a>

## absl::test_internal::InstanceTracker::InstanceTracker

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 162 · function

```
absl::test_internal::InstanceTracker::InstanceTracker()
```

AST · строки 162–166

```
163 Инициализирует — : start_instances_(BaseCountedInstance::num_instances_), start_live_instances_(BaseCountedInstance::num_live_instances_)
165 Вызывает ResetCopiesMovesSwaps()
```

<a id="sym-2066724"></a>

## absl::test_internal::InstanceTracker::~InstanceTracker

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 167 · function

```
absl::test_internal::InstanceTracker::~InstanceTracker()
```

AST · строки 167–170

```
168 Если (instances() != 0)
168   Вызывает std::abort()
169 Если (live_instances() != 0)
169   Вызывает std::abort()
```

<a id="sym-2066725"></a>

## absl::test_internal::InstanceTracker::instances

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 175 · function

```
int absl::test_internal::InstanceTracker::instances() const
```

AST · строки 175–177

```
176 Возвращает BaseCountedInstance::num_instances_ - start_instances_
```

<a id="sym-2066726"></a>

## absl::test_internal::InstanceTracker::live_instances

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 181 · function

```
int absl::test_internal::InstanceTracker::live_instances() const
```

AST · строки 181–183

```
182 Возвращает BaseCountedInstance::num_live_instances_ - start_live_instances_
```

<a id="sym-2066727"></a>

## absl::test_internal::InstanceTracker::moves

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 187 · function

```
int absl::test_internal::InstanceTracker::moves() const
```

AST · строки 187–187

```
187 Возвращает BaseCountedInstance::num_moves_ - start_moves_
```

<a id="sym-2066728"></a>

## absl::test_internal::InstanceTracker::copies

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 191 · function

```
int absl::test_internal::InstanceTracker::copies() const
```

AST · строки 191–193

```
192 Возвращает BaseCountedInstance::num_copies_ - start_copies_
```

<a id="sym-2066729"></a>

## absl::test_internal::InstanceTracker::swaps

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 197 · function

```
int absl::test_internal::InstanceTracker::swaps() const
```

AST · строки 197–197

```
197 Возвращает BaseCountedInstance::num_swaps_ - start_swaps_
```

<a id="sym-2066730"></a>

## absl::test_internal::InstanceTracker::comparisons

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 201 · function

```
int absl::test_internal::InstanceTracker::comparisons() const
```

AST · строки 201–203

```
202 Возвращает BaseCountedInstance::num_comparisons_ - start_comparisons_
```

<a id="sym-2066731"></a>

## absl::test_internal::InstanceTracker::ResetCopiesMovesSwaps

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 209 · function

```
void absl::test_internal::InstanceTracker::ResetCopiesMovesSwaps()
```

AST · строки 209–214

```
210 Записывает в start_moves_ значение BaseCountedInstance::num_moves_
211 Записывает в start_copies_ значение BaseCountedInstance::num_copies_
212 Записывает в start_swaps_ значение BaseCountedInstance::num_swaps_
213 Записывает в start_comparisons_ значение BaseCountedInstance::num_comparisons_
```

<a id="sym-2066732"></a>

## absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 228 · function

```
absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance(int x)
```

AST · строки 228–228

```
228 Инициализирует — : BaseCountedInstance(x)
228 Пустое тело функции.
```

<a id="sym-2066733"></a>

## absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 229 · prototype

```
absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance(const CopyableOnlyInstance & rhs)
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066734"></a>

## absl::test_internal::CopyableOnlyInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 230 · prototype

```
CopyableOnlyInstance & absl::test_internal::CopyableOnlyInstance::operator =(const CopyableOnlyInstance & rhs)
```

Явное объявление · строки 230–230

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066735"></a>

## absl::test_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 232 · function

```
void absl::test_internal::swap(CopyableOnlyInstance & lhs,CopyableOnlyInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 232–234

```
233 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2066736"></a>

## absl::test_internal::CopyableOnlyInstance::supports_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 236 · function

```
bool absl::test_internal::CopyableOnlyInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-2066737"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 242 · function

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(int x)
```

AST · строки 242–242

```
242 Инициализирует — : BaseCountedInstance(x)
242 Пустое тело функции.
```

<a id="sym-2066738"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 243 · prototype

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(const CopyableMovableInstance & rhs)
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066739"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 244 · prototype

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(CopyableMovableInstance && rhs)
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066740"></a>

## absl::test_internal::CopyableMovableInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 245 · prototype

```
CopyableMovableInstance & absl::test_internal::CopyableMovableInstance::operator =(const CopyableMovableInstance & rhs)
```

Явное объявление · строки 245–245

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066741"></a>

## absl::test_internal::CopyableMovableInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 247 · prototype

```
CopyableMovableInstance & absl::test_internal::CopyableMovableInstance::operator =(CopyableMovableInstance && rhs)
```

Явное объявление · строки 247–247

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066742"></a>

## absl::test_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 249 · function

```
void absl::test_internal::swap(CopyableMovableInstance & lhs,CopyableMovableInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 249–251

```
250 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2066743"></a>

## absl::test_internal::CopyableMovableInstance::supports_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 253 · function

```
bool absl::test_internal::CopyableMovableInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–253

```
253 Возвращает true
```

<a id="sym-2066744"></a>

## absl::test_internal::MovableOnlyInstance::MovableOnlyInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 259 · function

```
absl::test_internal::MovableOnlyInstance::MovableOnlyInstance(int x)
```

AST · строки 259–259

```
259 Инициализирует — : BaseCountedInstance(x)
259 Пустое тело функции.
```

<a id="sym-2066745"></a>

## absl::test_internal::MovableOnlyInstance::MovableOnlyInstance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 260 · prototype

```
absl::test_internal::MovableOnlyInstance::MovableOnlyInstance(MovableOnlyInstance && other)
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066746"></a>

## absl::test_internal::MovableOnlyInstance::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 261 · prototype

```
MovableOnlyInstance & absl::test_internal::MovableOnlyInstance::operator =(MovableOnlyInstance && other)
```

Явное объявление · строки 261–261

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066747"></a>

## absl::test_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 263 · function

```
void absl::test_internal::swap(MovableOnlyInstance & lhs,MovableOnlyInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 263–265

```
264 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2066748"></a>

## absl::test_internal::MovableOnlyInstance::supports_move

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/test_instance_tracker.h, строка 267 · function

```
bool absl::test_internal::MovableOnlyInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-2066749"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 33 · function

```
absl::container_internal::Tracked::Tracked()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2066750"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 35 · function

```
absl::container_internal::Tracked::Tracked(const T & val)
```

AST · строки 35–35

```
35 Инициализирует — : val_(val)
35 Пустое тело функции.
```

<a id="sym-2066751"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 36 · function

```
absl::container_internal::Tracked::Tracked(const Tracked & that)
```

AST · строки 36–41

```
37 Инициализирует — : val_(that.val_), num_moves_(that.num_moves_), num_copies_(that.num_copies_)
40 Операция — ++(*num_copies_)
```

<a id="sym-2066752"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 42 · function

```
absl::container_internal::Tracked::Tracked(Tracked && that)
```

AST · строки 42–47

```
43 Инициализирует — : val_(std::move(that.val_)), num_moves_(std::move(that.num_moves_)), num_copies_(std::move(that.num_copies_))
46 Операция — ++(*num_moves_)
```

<a id="sym-2066753"></a>

## absl::container_internal::Tracked::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 48 · function

```
Tracked & absl::container_internal::Tracked::operator =(const Tracked & that)
```

Границы Ctags · строки 48–53

```
49 Записывает в val_ значение that.val_
50 Записывает в num_moves_ значение that.num_moves_
51 Записывает в num_copies_ значение that.num_copies_
52 Операция — ++(*num_copies_)
```

<a id="sym-2066754"></a>

## absl::container_internal::Tracked::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 54 · function

```
Tracked & absl::container_internal::Tracked::operator =(Tracked && that)
```

Границы Ctags · строки 54–59

```
55 Записывает в val_ значение std::move(that.val_)
56 Записывает в num_moves_ значение std::move(that.num_moves_)
57 Записывает в num_copies_ значение std::move(that.num_copies_)
58 Операция — ++(*num_moves_)
```

<a id="sym-2066755"></a>

## absl::container_internal::Tracked::val

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 61 · function

```
const T & absl::container_internal::Tracked::val() const
```

Границы Ctags · строки 61–61

```
61 Возвращает val_
```

<a id="sym-2066756"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 63 · function

```
bool absl::container_internal::operator ==(const Tracked & a,const Tracked & b)
```

Результат определяет оператор == для левого операнда a.val_ и правого операнда b.val_.

AST · строки 63–65

```
64 Возвращает a.val_ == b.val_
```

<a id="sym-2066757"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 66 · function

```
bool absl::container_internal::operator !=(const Tracked & a,const Tracked & b)
```

AST · строки 66–68

```
67 Возвращает !(a == b)
```

<a id="sym-2066758"></a>

## absl::container_internal::Tracked::num_copies

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 70 · function

```
size_t absl::container_internal::Tracked::num_copies()
```

AST · строки 70–70

```
70 Возвращает *num_copies_
```

<a id="sym-2066759"></a>

## absl::container_internal::Tracked::num_moves

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/tracked.h, строка 71 · function

```
size_t absl::container_internal::Tracked::num_moves()
```

AST · строки 71–71

```
71 Возвращает *num_moves_
```

<a id="sym-2066760"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 34 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ConstructorTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066761"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 36 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,NoArgs)
```

AST · строки 36–40

```
37 Объявляет — TypeParam m;
38 Вызывает EXPECT_TRUE(m.empty())
39 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
```

<a id="sym-2066762"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 42 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCount)
```

AST · строки 42–47

```
43 Объявляет — TypeParam m(123);
44 Вызывает EXPECT_TRUE(m.empty())
45 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
46 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066763"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 49 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHash)
```

AST · строки 49–57

```
50 Операция — using H = typename TypeParam::hasher;
51 Объявляет — H hasher;
52 Объявляет — TypeParam m(123, hasher);
53 Вызывает EXPECT_EQ(m.hash_function(), hasher)
54 Вызывает EXPECT_TRUE(m.empty())
55 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
56 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066764"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 59 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqual)
```

AST · строки 59–70

```
60 Операция — using H = typename TypeParam::hasher;
61 Операция — using E = typename TypeParam::key_equal;
62 Объявляет — H hasher;
63 Объявляет — E equal;
64 Объявляет — TypeParam m(123, hasher, equal);
65 Вызывает EXPECT_EQ(m.hash_function(), hasher)
66 Вызывает EXPECT_EQ(m.key_eq(), equal)
67 Вызывает EXPECT_TRUE(m.empty())
68 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
69 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066765"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 72 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqualAlloc)
```

AST · строки 72–86

```
73 Операция — using H = typename TypeParam::hasher;
74 Операция — using E = typename TypeParam::key_equal;
75 Операция — using A = typename TypeParam::allocator_type;
76 Объявляет — H hasher;
77 Объявляет — E equal;
78 Объявляет — A alloc(0);
79 Объявляет — TypeParam m(123, hasher, equal, alloc);
80 Вызывает EXPECT_EQ(m.hash_function(), hasher)
81 Вызывает EXPECT_EQ(m.key_eq(), equal)
82 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
83 Вызывает EXPECT_TRUE(m.empty())
84 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
85 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066766"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 106 · function

```
void absl::container_internal::BucketCountAllocTest(std::false_type)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-2066767"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 109 · function

```
void absl::container_internal::BucketCountAllocTest(std::true_type)
```

AST · строки 109–117

```
110 Операция — using A = typename TypeParam::allocator_type;
111 Объявляет — A alloc(0);
112 Объявляет — TypeParam m(123, alloc);
113 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
114 Вызывает EXPECT_TRUE(m.empty())
115 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
116 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066768"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 119 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountAlloc)
```

AST · строки 119–121

```
120 Вызывает BucketCountAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066769"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 124 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::false_type)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-2066770"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 127 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::true_type)
```

AST · строки 127–138

```
128 Операция — using H = typename TypeParam::hasher;
129 Операция — using A = typename TypeParam::allocator_type;
130 Объявляет — H hasher;
131 Объявляет — A alloc(0);
132 Объявляет — TypeParam m(123, hasher, alloc);
133 Вызывает EXPECT_EQ(m.hash_function(), hasher)
134 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
135 Вызывает EXPECT_TRUE(m.empty())
136 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
137 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066771"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 140 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashAlloc)
```

AST · строки 140–142

```
141 Вызывает BucketCountHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066772"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 156 · function

```
void absl::container_internal::AllocTest(std::false_type)
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-2066773"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 159 · function

```
void absl::container_internal::AllocTest(std::true_type)
```

AST · строки 159–166

```
160 Операция — using A = typename TypeParam::allocator_type;
161 Объявляет — A alloc(0);
162 Объявляет — TypeParam m(alloc);
163 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
164 Вызывает EXPECT_TRUE(m.empty())
165 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
```

<a id="sym-2066774"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 168 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Alloc)
```

AST · строки 168–170

```
169 Вызывает AllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066775"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 172 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashEqualAlloc)
```

AST · строки 172–189

```
173 Операция — using T = hash_internal::GeneratedType<TypeParam>;
174 Операция — using H = typename TypeParam::hasher;
175 Операция — using E = typename TypeParam::key_equal;
176 Операция — using A = typename TypeParam::allocator_type;
177 Объявляет — H hasher;
178 Объявляет — E equal;
179 Объявляет — A alloc(0);
180 Объявляет — std::vector<T> values;
181 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
183 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, equal, alloc);
184 Вызывает EXPECT_EQ(m.hash_function(), hasher)
185 Вызывает EXPECT_EQ(m.key_eq(), equal)
186 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
187 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
188 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066776"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 192 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::false_type)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-2066777"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 195 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::true_type)
```

AST · строки 195–206

```
196 Операция — using T = hash_internal::GeneratedType<TypeParam>;
197 Операция — using A = typename TypeParam::allocator_type;
198 Объявляет — A alloc(0);
199 Объявляет — std::vector<T> values;
200 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
202 Объявляет — TypeParam m(values.begin(), values.end(), 123, alloc);
203 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
204 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
205 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066778"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 208 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketAlloc)
```

AST · строки 208–210

```
209 Вызывает InputIteratorBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066779"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 213 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::false_type)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-2066780"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 216 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::true_type)
```

AST · строки 216–230

```
217 Операция — using T = hash_internal::GeneratedType<TypeParam>;
218 Операция — using H = typename TypeParam::hasher;
219 Операция — using A = typename TypeParam::allocator_type;
220 Объявляет — H hasher;
221 Объявляет — A alloc(0);
222 Объявляет — std::vector<T> values;
223 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
225 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, alloc);
226 Вызывает EXPECT_EQ(m.hash_function(), hasher)
227 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
228 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
229 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066781"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 232 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashAlloc)
```

AST · строки 232–234

```
233 Вызывает InputIteratorBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066782"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 236 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructor)
```

AST · строки 236–252

```
237 Операция — using T = hash_internal::GeneratedType<TypeParam>;
238 Операция — using H = typename TypeParam::hasher;
239 Операция — using E = typename TypeParam::key_equal;
240 Операция — using A = typename TypeParam::allocator_type;
241 Объявляет — H hasher;
242 Объявляет — E equal;
243 Объявляет — A alloc(0);
244 Объявляет — hash_internal::UniqueGenerator<T> gen;
245 Объявляет — TypeParam m(123, hasher, equal, alloc);
246 Цикл — for (size_t i = 0; i != 10; ++i)
246   Вызывает m.insert(gen())
247 Объявляет — TypeParam n(m);
248 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
249 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
250 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
251 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066783"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 255 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::false_type)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-2066784"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 258 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::true_type)
```

AST · строки 258–274

```
259 Операция — using T = hash_internal::GeneratedType<TypeParam>;
260 Операция — using H = typename TypeParam::hasher;
261 Операция — using E = typename TypeParam::key_equal;
262 Операция — using A = typename TypeParam::allocator_type;
263 Объявляет — H hasher;
264 Объявляет — E equal;
265 Объявляет — A alloc(0);
266 Объявляет — hash_internal::UniqueGenerator<T> gen;
267 Объявляет — TypeParam m(123, hasher, equal, alloc);
268 Цикл — for (size_t i = 0; i != 10; ++i)
268   Вызывает m.insert(gen())
269 Объявляет — TypeParam n(m, A(11));
270 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
271 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
272 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
273 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066785"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 276 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructorAlloc)
```

AST · строки 276–278

```
277 Вызывает CopyConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066786"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 282 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructor)
```

AST · строки 282–299

```
283 Операция — using T = hash_internal::GeneratedType<TypeParam>;
284 Операция — using H = typename TypeParam::hasher;
285 Операция — using E = typename TypeParam::key_equal;
286 Операция — using A = typename TypeParam::allocator_type;
287 Объявляет — H hasher;
288 Объявляет — E equal;
289 Объявляет — A alloc(0);
290 Объявляет — hash_internal::UniqueGenerator<T> gen;
291 Объявляет — TypeParam m(123, hasher, equal, alloc);
292 Цикл — for (size_t i = 0; i != 10; ++i)
292   Вызывает m.insert(gen())
293 Объявляет — TypeParam t(m);
294 Объявляет — TypeParam n(std::move(t));
295 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
296 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
297 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
298 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066787"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 302 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::false_type)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-2066788"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 305 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::true_type)
```

AST · строки 305–322

```
306 Операция — using T = hash_internal::GeneratedType<TypeParam>;
307 Операция — using H = typename TypeParam::hasher;
308 Операция — using E = typename TypeParam::key_equal;
309 Операция — using A = typename TypeParam::allocator_type;
310 Объявляет — H hasher;
311 Объявляет — E equal;
312 Объявляет — A alloc(0);
313 Объявляет — hash_internal::UniqueGenerator<T> gen;
314 Объявляет — TypeParam m(123, hasher, equal, alloc);
315 Цикл — for (size_t i = 0; i != 10; ++i)
315   Вызывает m.insert(gen())
316 Объявляет — TypeParam t(m);
317 Объявляет — TypeParam n(std::move(t), A(1));
318 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
319 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
320 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
321 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066789"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 324 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructorAlloc)
```

AST · строки 324–326

```
325 Вызывает MoveConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066790"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 330 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashEqualAlloc)
```

AST · строки 330–346

```
331 Операция — using T = hash_internal::GeneratedType<TypeParam>;
332 Объявляет — hash_internal::UniqueGenerator<T> gen;
333 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
334 Операция — using H = typename TypeParam::hasher;
335 Операция — using E = typename TypeParam::key_equal;
336 Операция — using A = typename TypeParam::allocator_type;
337 Объявляет — H hasher;
338 Объявляет — E equal;
339 Объявляет — A alloc(0);
340 Объявляет — TypeParam m(values, 123, hasher, equal, alloc);
341 Вызывает EXPECT_EQ(m.hash_function(), hasher)
342 Вызывает EXPECT_EQ(m.key_eq(), equal)
343 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
344 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
345 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066791"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 349 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::false_type)
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-2066792"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 352 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::true_type)
```

AST · строки 352–362

```
353 Операция — using T = hash_internal::GeneratedType<TypeParam>;
354 Операция — using A = typename TypeParam::allocator_type;
355 Объявляет — hash_internal::UniqueGenerator<T> gen;
356 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
357 Объявляет — A alloc(0);
358 Объявляет — TypeParam m(values, 123, alloc);
359 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
360 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
361 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066793"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 364 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketAlloc)
```

AST · строки 364–366

```
365 Вызывает InitializerListBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066794"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 369 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::false_type)
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-2066795"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 372 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::true_type)
```

AST · строки 372–385

```
373 Операция — using T = hash_internal::GeneratedType<TypeParam>;
374 Операция — using H = typename TypeParam::hasher;
375 Операция — using A = typename TypeParam::allocator_type;
376 Объявляет — H hasher;
377 Объявляет — A alloc(0);
378 Объявляет — hash_internal::UniqueGenerator<T> gen;
379 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
380 Объявляет — TypeParam m(values, 123, hasher, alloc);
381 Вызывает EXPECT_EQ(m.hash_function(), hasher)
382 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
383 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
384 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066796"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 387 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashAlloc)
```

AST · строки 387–389

```
388 Вызывает InitializerListBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066797"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 391 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Assignment)
```

AST · строки 391–406

```
392 Операция — using T = hash_internal::GeneratedType<TypeParam>;
393 Операция — using H = typename TypeParam::hasher;
394 Операция — using E = typename TypeParam::key_equal;
395 Операция — using A = typename TypeParam::allocator_type;
396 Объявляет — H hasher;
397 Объявляет — E equal;
398 Объявляет — A alloc(0);
399 Объявляет — hash_internal::UniqueGenerator<T> gen;
400 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
401 Объявляет — TypeParam n;
402 Записывает в n значение m
403 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
404 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
405 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066798"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 411 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignment)
```

AST · строки 411–427

```
412 Операция — using T = hash_internal::GeneratedType<TypeParam>;
413 Операция — using H = typename TypeParam::hasher;
414 Операция — using E = typename TypeParam::key_equal;
415 Операция — using A = typename TypeParam::allocator_type;
416 Объявляет — H hasher;
417 Объявляет — E equal;
418 Объявляет — A alloc(0);
419 Объявляет — hash_internal::UniqueGenerator<T> gen;
420 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
421 Объявляет — TypeParam t(m);
422 Объявляет — TypeParam n;
423 Записывает в n значение std::move(t)
424 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
425 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
426 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066799"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 429 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerList)
```

AST · строки 429–436

```
430 Операция — using T = hash_internal::GeneratedType<TypeParam>;
431 Объявляет — hash_internal::UniqueGenerator<T> gen;
432 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
433 Объявляет — TypeParam m;
434 Записывает в m значение values
435 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066800"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 438 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOverwritesExisting)
```

AST · строки 438–445

```
439 Операция — using T = hash_internal::GeneratedType<TypeParam>;
440 Объявляет — hash_internal::UniqueGenerator<T> gen;
441 Объявляет — TypeParam m({gen(), gen(), gen()});
442 Объявляет — TypeParam n({gen()});
443 Записывает в n значение m
444 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066801"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 447 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignmentOverwritesExisting)
```

AST · строки 447–455

```
448 Операция — using T = hash_internal::GeneratedType<TypeParam>;
449 Объявляет — hash_internal::UniqueGenerator<T> gen;
450 Объявляет — TypeParam m({gen(), gen(), gen()});
451 Объявляет — TypeParam t(m);
452 Объявляет — TypeParam n({gen()});
453 Записывает в n значение std::move(t)
454 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066802"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 457 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerListOverwritesExisting)
```

AST · строки 457–464

```
458 Операция — using T = hash_internal::GeneratedType<TypeParam>;
459 Объявляет — hash_internal::UniqueGenerator<T> gen;
460 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
461 Объявляет — TypeParam m;
462 Записывает в m значение values
463 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066803"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 466 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOnSelf)
```

AST · строки 466–473

```
467 Операция — using T = hash_internal::GeneratedType<TypeParam>;
468 Объявляет — hash_internal::UniqueGenerator<T> gen;
469 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
470 Объявляет — TypeParam m(values);
471 Записывает в m значение *&m
472 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066804"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_constructor_test.h, строка 479 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ConstructorTest,NoArgs,BucketCount,BucketCountHash,BucketCountHashEqual,BucketCountHashEqualAlloc,BucketCountAlloc,BucketCountHashAlloc,Alloc,InputIteratorBucketHashEqualAlloc,InputIteratorBucketAlloc,InputIteratorBucketHashAlloc,CopyConstructor,CopyConstructorAlloc,MoveConstructor,MoveConstructorAlloc,InitializerListBucketHashEqualAlloc,InitializerListBucketAlloc,InitializerListBucketHashAlloc,Assignment,MoveAssignment,AssignmentFromInitializerList,AssignmentOverwritesExisting,MoveAssignmentOverwritesExisting,AssignmentFromInitializerListOverwritesExisting,AssignmentOnSelf)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066805"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(LookupTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066806"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,At)
```

AST · строки 32–42

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m(values.begin(), values.end());
38 Перебор — for (const auto& p : values)
39   Объявляет — const auto& val = m.at(p.first);
40   Операция — EXPECT_EQ(p.second, val) << ::testing::PrintToString(p.first)
```

<a id="sym-2066807"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 44 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,OperatorBracket)
```

AST · строки 44–58

```
45 Операция — using T = hash_internal::GeneratedType<TypeParam>;
46 Операция — using V = typename TypeParam::mapped_type;
47 Объявляет — std::vector<T> values;
48 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
50 Объявляет — TypeParam m;
51 Перебор — for (const auto& p : values)
52   Объявляет — auto& val = m[p.first];
53   Операция — EXPECT_EQ(V(), val) << ::testing::PrintToString(p.first)
54   Записывает в val значение p.second
56 Перебор — for (const auto& p : values)
57   Операция — EXPECT_EQ(p.second, m[p.first]) << ::testing::PrintToString(p.first)
```

<a id="sym-2066808"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Count)
```

AST · строки 60–71

```
61 Операция — using T = hash_internal::GeneratedType<TypeParam>;
62 Объявляет — std::vector<T> values;
63 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
65 Объявляет — TypeParam m;
66 Перебор — for (const auto& p : values)
67   Операция — EXPECT_EQ(0, m.count(p.first)) << ::testing::PrintToString(p.first)
68 Вызывает m.insert(values.begin(), values.end())
69 Перебор — for (const auto& p : values)
70   Операция — EXPECT_EQ(1, m.count(p.first)) << ::testing::PrintToString(p.first)
```

<a id="sym-2066809"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Find)
```

AST · строки 73–89

```
74 Объявляет — using std::get;
75 Операция — using T = hash_internal::GeneratedType<TypeParam>;
76 Объявляет — std::vector<T> values;
77 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
79 Объявляет — TypeParam m;
80 Перебор — for (const auto& p : values)
81   Операция — EXPECT_TRUE(m.end() == m.find(p.first)) << ::testing::PrintToString(p.first)
83 Вызывает m.insert(values.begin(), values.end())
84 Перебор — for (const auto& p : values)
85   Объявляет — auto it = m.find(p.first);
86   Операция — EXPECT_TRUE(m.end() != it) << ::testing::PrintToString(p.first)
87   Операция — EXPECT_EQ(p.second, get<1>(*it)) << ::testing::PrintToString(p.first)
```

<a id="sym-2066810"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 91 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,EqualRange)
```

AST · строки 91–108

```
92 Объявляет — using std::get;
93 Операция — using T = hash_internal::GeneratedType<TypeParam>;
94 Объявляет — std::vector<T> values;
95 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
97 Объявляет — TypeParam m;
98 Перебор — for (const auto& p : values)
99   Объявляет — auto r = m.equal_range(p.first);
100   Вызывает ASSERT_EQ(0, std::distance(r.first, r.second))
102 Вызывает m.insert(values.begin(), values.end())
103 Перебор — for (const auto& p : values)
104   Объявляет — auto r = m.equal_range(p.first);
105   Вызывает ASSERT_EQ(1, std::distance(r.first, r.second))
106   Операция — EXPECT_EQ(p.second, get<1>(*r.first)) << ::testing::PrintToString(p.first)
```

<a id="sym-2066811"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_lookup_test.h, строка 110 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(LookupTest,At,OperatorBracket,Count,Find,EqualRange)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066812"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(MembersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066813"></a>

## absl::container_internal::UseType

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 33 · function

```
void absl::container_internal::UseType()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2066814"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 35 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,Typedefs)
```

AST · строки 35–67

```
36 Вызывает EXPECT_TRUE((std::is_same<std::pair<const typename TypeParam::key_type, typename TypeParam::mapped_type>, typename TypeParam::value_type>()))
39 Вызывает EXPECT_TRUE((absl::conjunction< absl::negation<std::is_signed<typename TypeParam::size_type>>, std::is_integral<typename TypeParam::size_type>>()))
42 Вызывает EXPECT_TRUE((absl::conjunction< std::is_signed<typename TypeParam::difference_type>, std::is_integral<typename TypeParam::difference_type>>()))
45 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::hasher&>()( std::declval<const typename TypeParam::key_type&>())), size_t>()))
49 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::key_equal&>()( std::declval<const typename TypeParam::key_type&>(), std::declval<const typename TypeParam::key_type&>())), bool>()))
54 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::allocator_type::value_type, typename TypeParam::value_type>()))
56 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::value_type&, typename TypeParam::reference>()))
58 Вызывает EXPECT_TRUE((std::is_same<const typename TypeParam::value_type&, typename TypeParam::const_reference>()))
60 Вызывает EXPECT_TRUE((std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::pointer, typename TypeParam::pointer>()))
63 Вызывает EXPECT_TRUE( (std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::const_pointer, typename TypeParam::const_pointer>()))
```

<a id="sym-2066815"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 69 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,SimpleFunctions)
```

AST · строки 69–71

```
70 Вызывает EXPECT_GT(TypeParam().max_size(), 0)
```

<a id="sym-2066816"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,BeginEnd)
```

AST с фрагментами · строки 73–79

```
74 Объявляет — TypeParam t = {typename TypeParam::value_type{}};
75 Вызывает EXPECT_EQ(t.begin(), t.cbegin())
76 Вызывает EXPECT_EQ(t.end(), t.cend())
77 Вызывает EXPECT_NE(t.begin(), t.end())
78 Вызывает EXPECT_NE(t.cbegin(), t.cend())
```

<a id="sym-2066817"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_members_test.h, строка 81 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(MembersTest,Typedefs,SimpleFunctions,BeginEnd)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066818"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 32 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066819"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 34 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Clear)
```

AST · строки 34–44

```
35 Операция — using T = hash_internal::GeneratedType<TypeParam>;
36 Объявляет — std::vector<T> values;
37 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
39 Объявляет — TypeParam m(values.begin(), values.end());
40 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
41 Вызывает m.clear()
42 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAre())
43 Вызывает EXPECT_TRUE(m.empty())
```

<a id="sym-2066820"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 46 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Insert)
```

AST · строки 46–58

```
47 Операция — using T = hash_internal::GeneratedType<TypeParam>;
48 Операция — using V = typename TypeParam::mapped_type;
49 Объявляет — T val = hash_internal::Generator<T>()();
50 Объявляет — TypeParam m;
51 Объявляет — auto p = m.insert(val);
52 Вызывает EXPECT_TRUE(p.second)
53 Вызывает EXPECT_EQ(val, *p.first)
54 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
55 Записывает в p значение m.insert(val2)
56 Вызывает EXPECT_FALSE(p.second)
57 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2066821"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertHint)
```

AST · строки 60–72

```
61 Операция — using T = hash_internal::GeneratedType<TypeParam>;
62 Операция — using V = typename TypeParam::mapped_type;
63 Объявляет — T val = hash_internal::Generator<T>()();
64 Объявляет — TypeParam m;
65 Объявляет — auto it = m.insert(m.end(), val);
66 Вызывает EXPECT_TRUE(it != m.end())
67 Вызывает EXPECT_EQ(val, *it)
68 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
69 Записывает в it значение m.insert(it, val2)
70 Вызывает EXPECT_TRUE(it != m.end())
71 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2066822"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 74 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRange)
```

AST · строки 74–82

```
75 Операция — using T = hash_internal::GeneratedType<TypeParam>;
76 Объявляет — std::vector<T> values;
77 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
79 Объявляет — TypeParam m;
80 Вызывает m.insert(values.begin(), values.end())
81 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066823"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 84 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertWithinCapacity)
```

AST · строки 84–96

```
85 Операция — using T = hash_internal::GeneratedType<TypeParam>;
86 Операция — using V = typename TypeParam::mapped_type;
87 Объявляет — T val = hash_internal::Generator<T>()();
88 Объявляет — TypeParam m;
89 Вызывает m.reserve(10)
90 Объявляет — const size_t original_capacity = m.bucket_count();
91 Вызывает m.insert(val)
92 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
93 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
94 Вызывает m.insert(val2)
95 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2066824"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 98 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRangeWithinCapacity)
```

AST · строки 98–114

```
99 Ветка препроцессора — #if !defined(__GLIBCXX__)
100   Операция — using T = hash_internal::GeneratedType<TypeParam>;
101   Объявляет — std::vector<T> base_values;
102   Вызывает std::generate_n(std::back_inserter(base_values), 10, hash_internal::Generator<T>())
104   Объявляет — std::vector<T> values;
105   Цикл с условием — while (values.size() != 100)
106     Вызывает std::copy_n(base_values.begin(), 10, std::back_inserter(values))
108   Объявляет — TypeParam m;
109   Вызывает m.reserve(10)
110   Объявляет — const size_t original_capacity = m.bucket_count();
111   Вызывает m.insert(values.begin(), values.end())
112   Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2066825"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 116 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertOrAssign)
```

AST · строки 116–134

```
117 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
118   Объявляет — using std::get;
119   Операция — using K = typename TypeParam::key_type;
120   Операция — using V = typename TypeParam::mapped_type;
121   Объявляет — K k = hash_internal::Generator<K>()();
122   Объявляет — V val = hash_internal::Generator<V>()();
123   Объявляет — TypeParam m;
124   Объявляет — auto p = m.insert_or_assign(k, val);
125   Вызывает EXPECT_TRUE(p.second)
126   Вызывает EXPECT_EQ(k, get<0>(*p.first))
127   Вызывает EXPECT_EQ(val, get<1>(*p.first))
128   Объявляет — V val2 = hash_internal::Generator<V>()();
129   Записывает в p значение m.insert_or_assign(k, val2)
130   Вызывает EXPECT_FALSE(p.second)
131   Вызывает EXPECT_EQ(k, get<0>(*p.first))
132   Вызывает EXPECT_EQ(val2, get<1>(*p.first))
```

<a id="sym-2066826"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 136 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertOrAssignHint)
```

AST · строки 136–153

```
137 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
138   Объявляет — using std::get;
139   Операция — using K = typename TypeParam::key_type;
140   Операция — using V = typename TypeParam::mapped_type;
141   Объявляет — K k = hash_internal::Generator<K>()();
142   Объявляет — V val = hash_internal::Generator<V>()();
143   Объявляет — TypeParam m;
144   Объявляет — auto it = m.insert_or_assign(m.end(), k, val);
145   Вызывает EXPECT_TRUE(it != m.end())
146   Вызывает EXPECT_EQ(k, get<0>(*it))
147   Вызывает EXPECT_EQ(val, get<1>(*it))
148   Объявляет — V val2 = hash_internal::Generator<V>()();
149   Записывает в it значение m.insert_or_assign(it, k, val2)
150   Вызывает EXPECT_EQ(k, get<0>(*it))
151   Вызывает EXPECT_EQ(val2, get<1>(*it))
```

<a id="sym-2066827"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 155 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Emplace)
```

AST · строки 155–169

```
156 Операция — using T = hash_internal::GeneratedType<TypeParam>;
157 Операция — using V = typename TypeParam::mapped_type;
158 Объявляет — T val = hash_internal::Generator<T>()();
159 Объявляет — TypeParam m;
162 Объявляет — auto p = m.emplace(val);
163 Вызывает EXPECT_TRUE(p.second)
164 Вызывает EXPECT_EQ(val, *p.first)
165 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
166 Записывает в p значение m.emplace(val2)
167 Вызывает EXPECT_FALSE(p.second)
168 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2066828"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 171 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EmplaceHint)
```

AST · строки 171–183

```
172 Операция — using T = hash_internal::GeneratedType<TypeParam>;
173 Операция — using V = typename TypeParam::mapped_type;
174 Объявляет — T val = hash_internal::Generator<T>()();
175 Объявляет — TypeParam m;
178 Объявляет — auto it = m.emplace_hint(m.end(), val);
179 Вызывает EXPECT_EQ(val, *it)
180 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
181 Записывает в it значение m.emplace_hint(it, val2)
182 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2066829"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 185 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,TryEmplace)
```

AST · строки 185–201

```
186 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
187   Операция — using T = hash_internal::GeneratedType<TypeParam>;
188   Операция — using V = typename TypeParam::mapped_type;
189   Объявляет — T val = hash_internal::Generator<T>()();
190   Объявляет — TypeParam m;
193   Объявляет — auto p = m.try_emplace(val.first, val.second);
194   Вызывает EXPECT_TRUE(p.second)
195   Вызывает EXPECT_EQ(val, *p.first)
196   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
197   Записывает в p значение m.try_emplace(val2.first, val2.second)
198   Вызывает EXPECT_FALSE(p.second)
199   Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2066830"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 203 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,TryEmplaceHint)
```

AST · строки 203–217

```
204 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
205   Операция — using T = hash_internal::GeneratedType<TypeParam>;
206   Операция — using V = typename TypeParam::mapped_type;
207   Объявляет — T val = hash_internal::Generator<T>()();
208   Объявляет — TypeParam m;
211   Объявляет — auto it = m.try_emplace(m.end(), val.first, val.second);
212   Вызывает EXPECT_EQ(val, *it)
213   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
214   Записывает в it значение m.try_emplace(it, val2.first, val2.second)
215   Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2066831"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 226 · function

```
IfNotVoid<decltype(m->erase (m->begin ())) > absl::container_internal::EraseFirst::operator ()(Map * m,int) const
```

AST · строки 226–229

```
228 Возвращает m->erase(m->begin())
```

<a id="sym-2066832"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 231 · function

```
Map::iterator absl::container_internal::EraseFirst::operator ()(Map * m,...) const
```

AST · строки 231–235

```
232 Объявляет — auto it = m->begin();
233 Вызывает m->erase(it++)
234 Возвращает it
```

<a id="sym-2066833"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 238 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Erase)
```

AST · строки 238–255

```
239 Операция — using T = hash_internal::GeneratedType<TypeParam>;
240 Объявляет — using std::get;
241 Объявляет — std::vector<T> values;
242 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
244 Объявляет — TypeParam m(values.begin(), values.end());
245 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
246 Объявляет — auto& first = *m.begin();
247 Объявляет — std::vector<T> values2;
248 Перебор — for (const auto& val : values)
249   Если (get<0>(val) != get<0>(first))
249     Вызывает values2.push_back(val)
250 Объявляет — auto it = EraseFirst()(&m, 0);
251 Вызывает ASSERT_TRUE(it != m.end())
252 Вызывает EXPECT_EQ(1, std::count(values2.begin(), values2.end(), *it))
253 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values2.begin(), values2.end()))
```

<a id="sym-2066834"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 257 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseRange)
```

AST · строки 257–267

```
258 Операция — using T = hash_internal::GeneratedType<TypeParam>;
259 Объявляет — std::vector<T> values;
260 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
262 Объявляет — TypeParam m(values.begin(), values.end());
263 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
264 Объявляет — auto it = m.erase(m.begin(), m.end());
265 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAre())
266 Вызывает EXPECT_TRUE(it == m.end())
```

<a id="sym-2066835"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 269 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseKey)
```

AST · строки 269–280

```
270 Операция — using T = hash_internal::GeneratedType<TypeParam>;
271 Объявляет — std::vector<T> values;
272 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
274 Объявляет — TypeParam m(values.begin(), values.end());
275 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
276 Вызывает EXPECT_EQ(1, m.erase(values[0].first))
277 Вызывает EXPECT_EQ(0, std::count(m.begin(), m.end(), values[0]))
278 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values.begin() + 1, values.end()))
```

<a id="sym-2066836"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 282 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Swap)
```

AST · строки 282–295

```
283 Операция — using T = hash_internal::GeneratedType<TypeParam>;
284 Объявляет — std::vector<T> v1;
285 Объявляет — std::vector<T> v2;
286 Вызывает std::generate_n(std::back_inserter(v1), 5, hash_internal::Generator<T>())
287 Вызывает std::generate_n(std::back_inserter(v2), 5, hash_internal::Generator<T>())
288 Объявляет — TypeParam m1(v1.begin(), v1.end());
289 Объявляет — TypeParam m2(v2.begin(), v2.end());
290 Вызывает EXPECT_THAT(items(m1), ::testing::UnorderedElementsAreArray(v1))
291 Вызывает EXPECT_THAT(items(m2), ::testing::UnorderedElementsAreArray(v2))
292 Вызывает m1.swap(m2)
293 Вызывает EXPECT_THAT(items(m1), ::testing::UnorderedElementsAreArray(v2))
294 Вызывает EXPECT_THAT(items(m2), ::testing::UnorderedElementsAreArray(v1))
```

<a id="sym-2066837"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 300 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ModifiersTest,Clear,Insert,InsertHint,InsertRange,InsertWithinCapacity,InsertRangeWithinCapacity,InsertOrAssign,InsertOrAssignHint,Emplace,EmplaceHint,TryEmplace,TryEmplaceHint,Erase,EraseRange,EraseKey,Swap)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066838"></a>

## absl::container_internal::UniquePtrModifiersTest::UniquePtrModifiersTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 316 · function

```
absl::container_internal::UniquePtrModifiersTest::UniquePtrModifiersTest()
```

AST · строки 316–320

```
317 Операция — static_assert(is_unique_ptr<typename UnordMap::mapped_type>::value, "UniquePtrModifiersTyest may only be called with a " "std::unique_ptr value type.");
```

<a id="sym-2066839"></a>

## absl::container_internal::GTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 323 · prototype

```
absl::container_internal::GTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(UniquePtrModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-598)

<a id="sym-2066840"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 325 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(UniquePtrModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066841"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 329 · function

```
absl::container_internal::TYPED_TEST_P(UniquePtrModifiersTest,TryEmplace)
```

AST · строки 329–344

```
330 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
331   Операция — using T = hash_internal::GeneratedType<TypeParam>;
332   Операция — using V = typename TypeParam::mapped_type;
333   Объявляет — T val = hash_internal::Generator<T>()();
334   Объявляет — TypeParam m;
335   Объявляет — auto p = m.try_emplace(val.first, std::move(val.second));
336   Вызывает EXPECT_TRUE(p.second)
338   Вызывает EXPECT_EQ(val.second, nullptr)
339   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
340   Записывает в p значение m.try_emplace(val2.first, std::move(val2.second))
341   Вызывает EXPECT_FALSE(p.second)
342   Вызывает EXPECT_NE(val2.second, nullptr)
```

<a id="sym-2066842"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_map_modifiers_test.h, строка 346 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(UniquePtrModifiersTest,TryEmplace)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066843"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 35 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ConstructorTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066844"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 37 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,NoArgs)
```

AST · строки 37–41

```
38 Объявляет — TypeParam m;
39 Вызывает EXPECT_TRUE(m.empty())
40 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
```

<a id="sym-2066845"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 43 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCount)
```

AST · строки 43–48

```
44 Объявляет — TypeParam m(123);
45 Вызывает EXPECT_TRUE(m.empty())
46 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
47 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066846"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 50 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHash)
```

AST · строки 50–58

```
51 Операция — using H = typename TypeParam::hasher;
52 Объявляет — H hasher;
53 Объявляет — TypeParam m(123, hasher);
54 Вызывает EXPECT_EQ(m.hash_function(), hasher)
55 Вызывает EXPECT_TRUE(m.empty())
56 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
57 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066847"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqual)
```

AST · строки 60–71

```
61 Операция — using H = typename TypeParam::hasher;
62 Операция — using E = typename TypeParam::key_equal;
63 Объявляет — H hasher;
64 Объявляет — E equal;
65 Объявляет — TypeParam m(123, hasher, equal);
66 Вызывает EXPECT_EQ(m.hash_function(), hasher)
67 Вызывает EXPECT_EQ(m.key_eq(), equal)
68 Вызывает EXPECT_TRUE(m.empty())
69 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
70 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066848"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqualAlloc)
```

AST · строки 73–95

```
74 Операция — using H = typename TypeParam::hasher;
75 Операция — using E = typename TypeParam::key_equal;
76 Операция — using A = typename TypeParam::allocator_type;
77 Объявляет — H hasher;
78 Объявляет — E equal;
79 Объявляет — A alloc(0);
80 Объявляет — TypeParam m(123, hasher, equal, alloc);
81 Вызывает EXPECT_EQ(m.hash_function(), hasher)
82 Вызывает EXPECT_EQ(m.key_eq(), equal)
83 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
84 Вызывает EXPECT_TRUE(m.empty())
85 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
86 Вызывает EXPECT_GE(m.bucket_count(), 123)
88 Объявляет — const auto& cm = m;
89 Вызывает EXPECT_EQ(cm.hash_function(), hasher)
90 Вызывает EXPECT_EQ(cm.key_eq(), equal)
91 Вызывает EXPECT_EQ(cm.get_allocator(), alloc)
92 Вызывает EXPECT_TRUE(cm.empty())
93 Вызывает EXPECT_THAT(keys(cm), ::testing::UnorderedElementsAre())
94 Вызывает EXPECT_GE(cm.bucket_count(), 123)
```

<a id="sym-2066849"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 115 · function

```
void absl::container_internal::BucketCountAllocTest(std::false_type)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2066850"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 118 · function

```
void absl::container_internal::BucketCountAllocTest(std::true_type)
```

AST · строки 118–126

```
119 Операция — using A = typename TypeParam::allocator_type;
120 Объявляет — A alloc(0);
121 Объявляет — TypeParam m(123, alloc);
122 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
123 Вызывает EXPECT_TRUE(m.empty())
124 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
125 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066851"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 128 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountAlloc)
```

AST · строки 128–130

```
129 Вызывает BucketCountAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066852"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 133 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::false_type)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2066853"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 136 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::true_type)
```

AST · строки 136–147

```
137 Операция — using H = typename TypeParam::hasher;
138 Операция — using A = typename TypeParam::allocator_type;
139 Объявляет — H hasher;
140 Объявляет — A alloc(0);
141 Объявляет — TypeParam m(123, hasher, alloc);
142 Вызывает EXPECT_EQ(m.hash_function(), hasher)
143 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
144 Вызывает EXPECT_TRUE(m.empty())
145 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
146 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066854"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 149 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashAlloc)
```

AST · строки 149–151

```
150 Вызывает BucketCountHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066855"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 165 · function

```
void absl::container_internal::AllocTest(std::false_type)
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-2066856"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 168 · function

```
void absl::container_internal::AllocTest(std::true_type)
```

AST · строки 168–175

```
169 Операция — using A = typename TypeParam::allocator_type;
170 Объявляет — A alloc(0);
171 Объявляет — TypeParam m(alloc);
172 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
173 Вызывает EXPECT_TRUE(m.empty())
174 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
```

<a id="sym-2066857"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 177 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Alloc)
```

AST · строки 177–179

```
178 Вызывает AllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066858"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 181 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashEqualAlloc)
```

AST · строки 181–198

```
182 Операция — using T = hash_internal::GeneratedType<TypeParam>;
183 Операция — using H = typename TypeParam::hasher;
184 Операция — using E = typename TypeParam::key_equal;
185 Операция — using A = typename TypeParam::allocator_type;
186 Объявляет — H hasher;
187 Объявляет — E equal;
188 Объявляет — A alloc(0);
189 Объявляет — std::vector<T> values;
190 Цикл — for (size_t i = 0; i != 10; ++i)
191   Вызывает values.push_back(hash_internal::Generator<T>()())
192 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, equal, alloc);
193 Вызывает EXPECT_EQ(m.hash_function(), hasher)
194 Вызывает EXPECT_EQ(m.key_eq(), equal)
195 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
196 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
197 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066859"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 201 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::false_type)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-2066860"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 204 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::true_type)
```

AST · строки 204–215

```
205 Операция — using T = hash_internal::GeneratedType<TypeParam>;
206 Операция — using A = typename TypeParam::allocator_type;
207 Объявляет — A alloc(0);
208 Объявляет — std::vector<T> values;
209 Цикл — for (size_t i = 0; i != 10; ++i)
210   Вызывает values.push_back(hash_internal::Generator<T>()())
211 Объявляет — TypeParam m(values.begin(), values.end(), 123, alloc);
212 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
213 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
214 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066861"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 217 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketAlloc)
```

AST · строки 217–219

```
218 Вызывает InputIteratorBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066862"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 222 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::false_type)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-2066863"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 225 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::true_type)
```

AST · строки 225–239

```
226 Операция — using T = hash_internal::GeneratedType<TypeParam>;
227 Операция — using H = typename TypeParam::hasher;
228 Операция — using A = typename TypeParam::allocator_type;
229 Объявляет — H hasher;
230 Объявляет — A alloc(0);
231 Объявляет — std::vector<T> values;
232 Цикл — for (size_t i = 0; i != 10; ++i)
233   Вызывает values.push_back(hash_internal::Generator<T>()())
234 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, alloc);
235 Вызывает EXPECT_EQ(m.hash_function(), hasher)
236 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
237 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
238 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066864"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 241 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashAlloc)
```

AST · строки 241–243

```
242 Вызывает InputIteratorBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066865"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 245 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructor)
```

AST · строки 245–261

```
246 Операция — using T = hash_internal::GeneratedType<TypeParam>;
247 Операция — using H = typename TypeParam::hasher;
248 Операция — using E = typename TypeParam::key_equal;
249 Операция — using A = typename TypeParam::allocator_type;
250 Объявляет — H hasher;
251 Объявляет — E equal;
252 Объявляет — A alloc(0);
253 Объявляет — TypeParam m(123, hasher, equal, alloc);
254 Цикл — for (size_t i = 0; i != 10; ++i)
254   Вызывает m.insert(hash_internal::Generator<T>()())
255 Объявляет — TypeParam n(m);
256 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
257 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
258 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
259 Вызывает EXPECT_EQ(m, n)
260 Вызывает EXPECT_NE(TypeParam(0, hasher, equal, alloc), n)
```

<a id="sym-2066866"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 264 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::false_type)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-2066867"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 267 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::true_type)
```

AST · строки 267–282

```
268 Операция — using T = hash_internal::GeneratedType<TypeParam>;
269 Операция — using H = typename TypeParam::hasher;
270 Операция — using E = typename TypeParam::key_equal;
271 Операция — using A = typename TypeParam::allocator_type;
272 Объявляет — H hasher;
273 Объявляет — E equal;
274 Объявляет — A alloc(0);
275 Объявляет — TypeParam m(123, hasher, equal, alloc);
276 Цикл — for (size_t i = 0; i != 10; ++i)
276   Вызывает m.insert(hash_internal::Generator<T>()())
277 Объявляет — TypeParam n(m, A(11));
278 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
279 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
280 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
281 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066868"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 284 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructorAlloc)
```

AST · строки 284–286

```
285 Вызывает CopyConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066869"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 290 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructor)
```

AST · строки 290–306

```
291 Операция — using T = hash_internal::GeneratedType<TypeParam>;
292 Операция — using H = typename TypeParam::hasher;
293 Операция — using E = typename TypeParam::key_equal;
294 Операция — using A = typename TypeParam::allocator_type;
295 Объявляет — H hasher;
296 Объявляет — E equal;
297 Объявляет — A alloc(0);
298 Объявляет — TypeParam m(123, hasher, equal, alloc);
299 Цикл — for (size_t i = 0; i != 10; ++i)
299   Вызывает m.insert(hash_internal::Generator<T>()())
300 Объявляет — TypeParam t(m);
301 Объявляет — TypeParam n(std::move(t));
302 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
303 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
304 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
305 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066870"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 309 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::false_type)
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-2066871"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 312 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::true_type)
```

AST · строки 312–328

```
313 Операция — using T = hash_internal::GeneratedType<TypeParam>;
314 Операция — using H = typename TypeParam::hasher;
315 Операция — using E = typename TypeParam::key_equal;
316 Операция — using A = typename TypeParam::allocator_type;
317 Объявляет — H hasher;
318 Объявляет — E equal;
319 Объявляет — A alloc(0);
320 Объявляет — TypeParam m(123, hasher, equal, alloc);
321 Цикл — for (size_t i = 0; i != 10; ++i)
321   Вызывает m.insert(hash_internal::Generator<T>()())
322 Объявляет — TypeParam t(m);
323 Объявляет — TypeParam n(std::move(t), A(1));
324 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
325 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
326 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
327 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066872"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 330 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructorAlloc)
```

AST · строки 330–332

```
331 Вызывает MoveConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2066873"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 336 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashEqualAlloc)
```

AST · строки 336–352

```
337 Операция — using T = hash_internal::GeneratedType<TypeParam>;
338 Объявляет — hash_internal::Generator<T> gen;
339 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
340 Операция — using H = typename TypeParam::hasher;
341 Операция — using E = typename TypeParam::key_equal;
342 Операция — using A = typename TypeParam::allocator_type;
343 Объявляет — H hasher;
344 Объявляет — E equal;
345 Объявляет — A alloc(0);
346 Объявляет — TypeParam m(values, 123, hasher, equal, alloc);
347 Вызывает EXPECT_EQ(m.hash_function(), hasher)
348 Вызывает EXPECT_EQ(m.key_eq(), equal)
349 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
350 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
351 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066874"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 355 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::false_type)
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-2066875"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 358 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::true_type)
```

AST · строки 358–368

```
359 Операция — using T = hash_internal::GeneratedType<TypeParam>;
360 Операция — using A = typename TypeParam::allocator_type;
361 Объявляет — hash_internal::Generator<T> gen;
362 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
363 Объявляет — A alloc(0);
364 Объявляет — TypeParam m(values, 123, alloc);
365 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
366 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
367 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066876"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 370 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketAlloc)
```

AST · строки 370–372

```
371 Вызывает InitializerListBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066877"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 375 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::false_type)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-2066878"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 378 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::true_type)
```

AST · строки 378–391

```
379 Операция — using T = hash_internal::GeneratedType<TypeParam>;
380 Операция — using H = typename TypeParam::hasher;
381 Операция — using A = typename TypeParam::allocator_type;
382 Объявляет — H hasher;
383 Объявляет — A alloc(0);
384 Объявляет — hash_internal::Generator<T> gen;
385 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
386 Объявляет — TypeParam m(values, 123, hasher, alloc);
387 Вызывает EXPECT_EQ(m.hash_function(), hasher)
388 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
389 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
390 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2066879"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 393 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashAlloc)
```

AST · строки 393–395

```
394 Вызывает InitializerListBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2066880"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 397 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyAssignment)
```

AST · строки 397–412

```
398 Операция — using T = hash_internal::GeneratedType<TypeParam>;
399 Операция — using H = typename TypeParam::hasher;
400 Операция — using E = typename TypeParam::key_equal;
401 Операция — using A = typename TypeParam::allocator_type;
402 Объявляет — H hasher;
403 Объявляет — E equal;
404 Объявляет — A alloc(0);
405 Объявляет — hash_internal::Generator<T> gen;
406 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
407 Объявляет — TypeParam n;
408 Записывает в n значение m
409 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
410 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
411 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066881"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 417 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignment)
```

AST · строки 417–433

```
418 Операция — using T = hash_internal::GeneratedType<TypeParam>;
419 Операция — using H = typename TypeParam::hasher;
420 Операция — using E = typename TypeParam::key_equal;
421 Операция — using A = typename TypeParam::allocator_type;
422 Объявляет — H hasher;
423 Объявляет — E equal;
424 Объявляет — A alloc(0);
425 Объявляет — hash_internal::Generator<T> gen;
426 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
427 Объявляет — TypeParam t(m);
428 Объявляет — TypeParam n;
429 Записывает в n значение std::move(t)
430 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
431 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
432 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066882"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 435 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerList)
```

AST · строки 435–442

```
436 Операция — using T = hash_internal::GeneratedType<TypeParam>;
437 Объявляет — hash_internal::Generator<T> gen;
438 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
439 Объявляет — TypeParam m;
440 Записывает в m значение values
441 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066883"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 444 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOverwritesExisting)
```

AST · строки 444–451

```
445 Операция — using T = hash_internal::GeneratedType<TypeParam>;
446 Объявляет — hash_internal::Generator<T> gen;
447 Объявляет — TypeParam m({gen(), gen(), gen()});
448 Объявляет — TypeParam n({gen()});
449 Записывает в n значение m
450 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066884"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 453 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignmentOverwritesExisting)
```

AST · строки 453–461

```
454 Операция — using T = hash_internal::GeneratedType<TypeParam>;
455 Объявляет — hash_internal::Generator<T> gen;
456 Объявляет — TypeParam m({gen(), gen(), gen()});
457 Объявляет — TypeParam t(m);
458 Объявляет — TypeParam n({gen()});
459 Записывает в n значение std::move(t)
460 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2066885"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 463 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerListOverwritesExisting)
```

AST · строки 463–470

```
464 Операция — using T = hash_internal::GeneratedType<TypeParam>;
465 Объявляет — hash_internal::Generator<T> gen;
466 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
467 Объявляет — TypeParam m;
468 Записывает в m значение values
469 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066886"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 472 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOnSelf)
```

AST · строки 472–479

```
473 Операция — using T = hash_internal::GeneratedType<TypeParam>;
474 Объявляет — hash_internal::Generator<T> gen;
475 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
476 Объявляет — TypeParam m(values);
477 Записывает в m значение *&m
478 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066887"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_constructor_test.h, строка 481 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ConstructorTest,NoArgs,BucketCount,BucketCountHash,BucketCountHashEqual,BucketCountHashEqualAlloc,BucketCountAlloc,BucketCountHashAlloc,Alloc,InputIteratorBucketHashEqualAlloc,InputIteratorBucketAlloc,InputIteratorBucketHashAlloc,CopyConstructor,CopyConstructorAlloc,MoveConstructor,MoveConstructorAlloc,InitializerListBucketHashEqualAlloc,InitializerListBucketAlloc,InitializerListBucketHashAlloc,CopyAssignment,MoveAssignment,AssignmentFromInitializerList,AssignmentOverwritesExisting,MoveAssignmentOverwritesExisting,AssignmentFromInitializerListOverwritesExisting,AssignmentOnSelf)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066888"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_lookup_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(LookupTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066889"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_lookup_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Count)
```

AST · строки 32–43

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m;
38 Перебор — for (const auto& v : values)
39   Операция — EXPECT_EQ(0, m.count(v)) << ::testing::PrintToString(v)
40 Вызывает m.insert(values.begin(), values.end())
41 Перебор — for (const auto& v : values)
42   Операция — EXPECT_EQ(1, m.count(v)) << ::testing::PrintToString(v)
```

<a id="sym-2066890"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_lookup_test.h, строка 45 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Find)
```

AST с фрагментами · строки 45–65

```
46 Операция — using T = hash_internal::GeneratedType<TypeParam>;
47 Объявляет — std::vector<T> values;
48 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
50 Объявляет — TypeParam m;
51 Перебор — for (const auto& v : values)
52   Операция — EXPECT_TRUE(m.end() == m.find(v)) << ::testing::PrintToString(v)
53 Вызывает m.insert(values.begin(), values.end())
54 Перебор — for (const auto& v : values)
55   Объявляет — typename TypeParam::iterator it = m.find(v);
56   Операция — static_assert(std::is_same<const typename TypeParam::value_type&, decltype(*it)>::value, "");
59   Операция — static_assert(std::is_same<const typename TypeParam::value_type*, decltype(it.operator->())>::value, "");
62   Операция — EXPECT_TRUE(m.end() != it) << ::testing::PrintToString(v)
63   Операция — EXPECT_EQ(v, *it) << ::testing::PrintToString(v)
```

<a id="sym-2066891"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_lookup_test.h, строка 67 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,EqualRange)
```

AST · строки 67–83

```
68 Операция — using T = hash_internal::GeneratedType<TypeParam>;
69 Объявляет — std::vector<T> values;
70 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
72 Объявляет — TypeParam m;
73 Перебор — for (const auto& v : values)
74   Объявляет — auto r = m.equal_range(v);
75   Вызывает ASSERT_EQ(0, std::distance(r.first, r.second))
77 Вызывает m.insert(values.begin(), values.end())
78 Перебор — for (const auto& v : values)
79   Объявляет — auto r = m.equal_range(v);
80   Вызывает ASSERT_EQ(1, std::distance(r.first, r.second))
81   Вызывает EXPECT_EQ(v, *r.first)
```

<a id="sym-2066892"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_lookup_test.h, строка 85 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(LookupTest,Count,Find,EqualRange)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066893"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(MembersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066894"></a>

## absl::container_internal::UseType

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 33 · function

```
void absl::container_internal::UseType()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2066895"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 35 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,Typedefs)
```

AST · строки 35–66

```
36 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::key_type, typename TypeParam::value_type>()))
38 Вызывает EXPECT_TRUE((absl::conjunction< absl::negation<std::is_signed<typename TypeParam::size_type>>, std::is_integral<typename TypeParam::size_type>>()))
41 Вызывает EXPECT_TRUE((absl::conjunction< std::is_signed<typename TypeParam::difference_type>, std::is_integral<typename TypeParam::difference_type>>()))
44 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::hasher&>()( std::declval<const typename TypeParam::key_type&>())), size_t>()))
48 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::key_equal&>()( std::declval<const typename TypeParam::key_type&>(), std::declval<const typename TypeParam::key_type&>())), bool>()))
53 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::allocator_type::value_type, typename TypeParam::value_type>()))
55 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::value_type&, typename TypeParam::reference>()))
57 Вызывает EXPECT_TRUE((std::is_same<const typename TypeParam::value_type&, typename TypeParam::const_reference>()))
59 Вызывает EXPECT_TRUE((std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::pointer, typename TypeParam::pointer>()))
62 Вызывает EXPECT_TRUE( (std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::const_pointer, typename TypeParam::const_pointer>()))
```

<a id="sym-2066896"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 68 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,SimpleFunctions)
```

AST · строки 68–70

```
69 Вызывает EXPECT_GT(TypeParam().max_size(), 0)
```

<a id="sym-2066897"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 72 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,BeginEnd)
```

AST с фрагментами · строки 72–78

```
73 Объявляет — TypeParam t = {typename TypeParam::value_type{}};
74 Вызывает EXPECT_EQ(t.begin(), t.cbegin())
75 Вызывает EXPECT_EQ(t.end(), t.cend())
76 Вызывает EXPECT_NE(t.begin(), t.end())
77 Вызывает EXPECT_NE(t.cbegin(), t.cend())
```

<a id="sym-2066898"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_members_test.h, строка 80 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(MembersTest,Typedefs,SimpleFunctions,BeginEnd)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066899"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2066900"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Clear)
```

AST · строки 32–42

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m(values.begin(), values.end());
38 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
39 Вызывает m.clear()
40 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
41 Вызывает EXPECT_TRUE(m.empty())
```

<a id="sym-2066901"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 44 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Insert)
```

AST · строки 44–53

```
45 Операция — using T = hash_internal::GeneratedType<TypeParam>;
46 Объявляет — T val = hash_internal::Generator<T>()();
47 Объявляет — TypeParam m;
48 Объявляет — auto p = m.insert(val);
49 Вызывает EXPECT_TRUE(p.second)
50 Вызывает EXPECT_EQ(val, *p.first)
51 Записывает в p значение m.insert(val)
52 Вызывает EXPECT_FALSE(p.second)
```

<a id="sym-2066902"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 55 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertHint)
```

AST · строки 55–65

```
56 Операция — using T = hash_internal::GeneratedType<TypeParam>;
57 Объявляет — T val = hash_internal::Generator<T>()();
58 Объявляет — TypeParam m;
59 Объявляет — auto it = m.insert(m.end(), val);
60 Вызывает EXPECT_TRUE(it != m.end())
61 Вызывает EXPECT_EQ(val, *it)
62 Записывает в it значение m.insert(it, val)
63 Вызывает EXPECT_TRUE(it != m.end())
64 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2066903"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 67 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRange)
```

AST · строки 67–75

```
68 Операция — using T = hash_internal::GeneratedType<TypeParam>;
69 Объявляет — std::vector<T> values;
70 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
72 Объявляет — TypeParam m;
73 Вызывает m.insert(values.begin(), values.end())
74 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2066904"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 77 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertWithinCapacity)
```

AST · строки 77–87

```
78 Операция — using T = hash_internal::GeneratedType<TypeParam>;
79 Объявляет — T val = hash_internal::Generator<T>()();
80 Объявляет — TypeParam m;
81 Вызывает m.reserve(10)
82 Объявляет — const size_t original_capacity = m.bucket_count();
83 Вызывает m.insert(val)
84 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
85 Вызывает m.insert(val)
86 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2066905"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 89 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRangeWithinCapacity)
```

AST · строки 89–105

```
90 Ветка препроцессора — #if !defined(__GLIBCXX__)
91   Операция — using T = hash_internal::GeneratedType<TypeParam>;
92   Объявляет — std::vector<T> base_values;
93   Вызывает std::generate_n(std::back_inserter(base_values), 10, hash_internal::Generator<T>())
95   Объявляет — std::vector<T> values;
96   Цикл с условием — while (values.size() != 100)
97     Вызывает values.insert(values.end(), base_values.begin(), base_values.end())
99   Объявляет — TypeParam m;
100   Вызывает m.reserve(10)
101   Объявляет — const size_t original_capacity = m.bucket_count();
102   Вызывает m.insert(values.begin(), values.end())
103   Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2066906"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 107 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Emplace)
```

AST · строки 107–119

```
108 Операция — using T = hash_internal::GeneratedType<TypeParam>;
109 Объявляет — T val = hash_internal::Generator<T>()();
110 Объявляет — TypeParam m;
113 Объявляет — auto p = m.emplace(val);
114 Вызывает EXPECT_TRUE(p.second)
115 Вызывает EXPECT_EQ(val, *p.first)
116 Записывает в p значение m.emplace(val)
117 Вызывает EXPECT_FALSE(p.second)
118 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2066907"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 121 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EmplaceHint)
```

AST · строки 121–131

```
122 Операция — using T = hash_internal::GeneratedType<TypeParam>;
123 Объявляет — T val = hash_internal::Generator<T>()();
124 Объявляет — TypeParam m;
127 Объявляет — auto it = m.emplace_hint(m.end(), val);
128 Вызывает EXPECT_EQ(val, *it)
129 Записывает в it значение m.emplace_hint(it, val)
130 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2066908"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 140 · function

```
IfNotVoid<decltype(m->erase (m->begin ())) > absl::container_internal::EraseFirst::operator ()(Map * m,int) const
```

AST · строки 140–143

```
142 Возвращает m->erase(m->begin())
```

<a id="sym-2066909"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 145 · function

```
Map::iterator absl::container_internal::EraseFirst::operator ()(Map * m,...) const
```

AST · строки 145–149

```
146 Объявляет — auto it = m->begin();
147 Вызывает m->erase(it++)
148 Возвращает it
```

<a id="sym-2066910"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 152 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Erase)
```

AST · строки 152–167

```
153 Операция — using T = hash_internal::GeneratedType<TypeParam>;
154 Объявляет — std::vector<T> values;
155 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
157 Объявляет — TypeParam m(values.begin(), values.end());
158 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
159 Объявляет — std::vector<T> values2;
160 Перебор — for (const auto& val : values)
161   Если (val != *m.begin())
161     Вызывает values2.push_back(val)
162 Объявляет — auto it = EraseFirst()(&m, 0);
163 Вызывает ASSERT_TRUE(it != m.end())
164 Вызывает EXPECT_EQ(1, std::count(values2.begin(), values2.end(), *it))
165 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values2.begin(), values2.end()))
```

<a id="sym-2066911"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 169 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseRange)
```

AST · строки 169–179

```
170 Операция — using T = hash_internal::GeneratedType<TypeParam>;
171 Объявляет — std::vector<T> values;
172 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
174 Объявляет — TypeParam m(values.begin(), values.end());
175 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
176 Объявляет — auto it = m.erase(m.begin(), m.end());
177 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
178 Вызывает EXPECT_TRUE(it == m.end())
```

<a id="sym-2066912"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 181 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseKey)
```

AST · строки 181–192

```
182 Операция — using T = hash_internal::GeneratedType<TypeParam>;
183 Объявляет — std::vector<T> values;
184 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
186 Объявляет — TypeParam m(values.begin(), values.end());
187 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
188 Вызывает EXPECT_EQ(1, m.erase(values[0]))
189 Вызывает EXPECT_EQ(0, std::count(m.begin(), m.end(), values[0]))
190 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values.begin() + 1, values.end()))
```

<a id="sym-2066913"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 194 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Swap)
```

AST · строки 194–207

```
195 Операция — using T = hash_internal::GeneratedType<TypeParam>;
196 Объявляет — std::vector<T> v1;
197 Объявляет — std::vector<T> v2;
198 Вызывает std::generate_n(std::back_inserter(v1), 5, hash_internal::Generator<T>())
199 Вызывает std::generate_n(std::back_inserter(v2), 5, hash_internal::Generator<T>())
200 Объявляет — TypeParam m1(v1.begin(), v1.end());
201 Объявляет — TypeParam m2(v2.begin(), v2.end());
202 Вызывает EXPECT_THAT(keys(m1), ::testing::UnorderedElementsAreArray(v1))
203 Вызывает EXPECT_THAT(keys(m2), ::testing::UnorderedElementsAreArray(v2))
204 Вызывает m1.swap(m2)
205 Вызывает EXPECT_THAT(keys(m1), ::testing::UnorderedElementsAreArray(v2))
206 Вызывает EXPECT_THAT(keys(m2), ::testing::UnorderedElementsAreArray(v1))
```

<a id="sym-2066914"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/unordered_set_modifiers_test.h, строка 212 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ModifiersTest,Clear,Insert,InsertHint,InsertRange,InsertWithinCapacity,InsertRangeWithinCapacity,Emplace,EmplaceHint,Erase,EraseRange,EraseKey,Swap)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2066915"></a>

## absl::node_hash_map::node_hash_map

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 170 · function

```
absl::node_hash_map::node_hash_map()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-2066916"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 556 · function

```
node_hash_map<K,V,H,E,A>::size_type absl::erase_if(node_hash_map<K,V,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2066917"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 571 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(const node_hash_map<K,V,H,E,A> & c,Function && f)
```

AST · строки 571–575

```
573 Вызывает container_internal::ForEach(f, &c)
574 Возвращает f
```

<a id="sym-2066918"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 578 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(node_hash_map<K,V,H,E,A> & c,Function && f)
```

AST · строки 578–582

```
580 Вызывает container_internal::ForEach(f, &c)
581 Возвращает f
```

<a id="sym-2066919"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 585 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(node_hash_map<K,V,H,E,A> && c,Function && f)
```

AST · строки 585–589

```
587 Вызывает container_internal::ForEach(f, &c)
588 Возвращает f
```

<a id="sym-2066920"></a>

## absl::container_internal::NodeHashMapPolicy::new_element

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 607 · function

```
value_type * absl::container_internal::NodeHashMapPolicy::new_element(Allocator * alloc,Args &&...args)
```

AST · строки 607–616

```
608 Операция — using PairAlloc = typename absl::allocator_traits< Allocator>::template rebind_alloc<value_type>;
610 Объявляет — PairAlloc pair_alloc(*alloc);
611 Объявляет — value_type* res = absl::allocator_traits<PairAlloc>::allocate(pair_alloc, 1);
613 Вызывает absl::allocator_traits<PairAlloc>::construct(pair_alloc, res, std::forward<Args>(args)...)
615 Возвращает res
```

<a id="sym-2066921"></a>

## absl::container_internal::NodeHashMapPolicy::delete_element

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 619 · function

```
void absl::container_internal::NodeHashMapPolicy::delete_element(Allocator * alloc,value_type * pair)
```

AST · строки 619–625

```
620 Операция — using PairAlloc = typename absl::allocator_traits< Allocator>::template rebind_alloc<value_type>;
622 Объявляет — PairAlloc pair_alloc(*alloc);
623 Вызывает absl::allocator_traits<PairAlloc>::destroy(pair_alloc, pair)
624 Вызывает absl::allocator_traits<PairAlloc>::deallocate(pair_alloc, pair, 1)
```

<a id="sym-2066922"></a>

## absl::container_internal::NodeHashMapPolicy::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 630 · function

```
decltype(absl::container_internal::DecomposePair (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::NodeHashMapPolicy::apply(F && f,Args &&...args)
```

AST · строки 630–633

```
631 Возвращает absl::container_internal::DecomposePair(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2066923"></a>

## absl::container_internal::NodeHashMapPolicy::element_space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 635 · function

```
size_t absl::container_internal::NodeHashMapPolicy::element_space_used(const value_type *)
```

Возвращает результат sizeof с аргументами value_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–637

```
636 Возвращает sizeof(value_type)
```

<a id="sym-2066924"></a>

## absl::container_internal::NodeHashMapPolicy::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 639 · function

```
Value & absl::container_internal::NodeHashMapPolicy::value(value_type * elem)
```

Границы Ctags · строки 639–639

```
639 Возвращает elem->second
```

<a id="sym-2066925"></a>

## absl::container_internal::NodeHashMapPolicy::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 640 · function

```
const Value & absl::container_internal::NodeHashMapPolicy::value(const value_type * elem)
```

Границы Ctags · строки 640–640

```
640 Возвращает elem->second
```

<a id="sym-2066926"></a>

## absl::container_internal::NodeHashMapPolicy::get_hash_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_map.h, строка 643 · function

```
HashSlotFn absl::container_internal::NodeHashMapPolicy::get_hash_slot_fn()
```

AST · строки 643–647

```
644 Возвращает memory_internal::IsLayoutCompatible<Key, Value>::value ? &TypeErasedDerefAndApplyToSlotFn<Hash, Key> : nullptr
```

<a id="sym-2066927"></a>

## absl::node_hash_set::node_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 164 · function

```
absl::node_hash_set::node_hash_set()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-2066928"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 465 · function

```
node_hash_set<T,H,E,A>::size_type absl::erase_if(node_hash_set<T,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2066929"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 479 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(const node_hash_set<T,H,E,A> & c,Function && f)
```

AST · строки 479–483

```
481 Вызывает container_internal::ForEach(f, &c)
482 Возвращает f
```

<a id="sym-2066930"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 485 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(node_hash_set<T,H,E,A> & c,Function && f)
```

AST · строки 485–488

```
486 Вызывает container_internal::ForEach(f, &c)
487 Возвращает f
```

<a id="sym-2066931"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 490 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(node_hash_set<T,H,E,A> && c,Function && f)
```

AST · строки 490–493

```
491 Вызывает container_internal::ForEach(f, &c)
492 Возвращает f
```

<a id="sym-2066932"></a>

## absl::container_internal::NodeHashSetPolicy::new_element

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 507 · function

```
T * absl::container_internal::NodeHashSetPolicy::new_element(Allocator * alloc,Args &&...args)
```

AST · строки 507–515

```
508 Операция — using ValueAlloc = typename absl::allocator_traits<Allocator>::template rebind_alloc<T>;
510 Объявляет — ValueAlloc value_alloc(*alloc);
511 Объявляет — T* res = absl::allocator_traits<ValueAlloc>::allocate(value_alloc, 1);
512 Вызывает absl::allocator_traits<ValueAlloc>::construct(value_alloc, res, std::forward<Args>(args)...)
514 Возвращает res
```

<a id="sym-2066933"></a>

## absl::container_internal::NodeHashSetPolicy::delete_element

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 518 · function

```
void absl::container_internal::NodeHashSetPolicy::delete_element(Allocator * alloc,T * elem)
```

AST · строки 518–524

```
519 Операция — using ValueAlloc = typename absl::allocator_traits<Allocator>::template rebind_alloc<T>;
521 Объявляет — ValueAlloc value_alloc(*alloc);
522 Вызывает absl::allocator_traits<ValueAlloc>::destroy(value_alloc, elem)
523 Вызывает absl::allocator_traits<ValueAlloc>::deallocate(value_alloc, elem, 1)
```

<a id="sym-2066934"></a>

## absl::container_internal::NodeHashSetPolicy::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 529 · function

```
decltype(absl::container_internal::DecomposeValue (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::NodeHashSetPolicy::apply(F && f,Args &&...args)
```

AST · строки 529–532

```
530 Возвращает absl::container_internal::DecomposeValue( std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2066935"></a>

## absl::container_internal::NodeHashSetPolicy::element_space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 534 · function

```
size_t absl::container_internal::NodeHashSetPolicy::element_space_used(const T *)
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает sizeof(T)
```

<a id="sym-2066936"></a>

## absl::container_internal::NodeHashSetPolicy::get_hash_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/node_hash_set.h, строка 537 · function

```
HashSlotFn absl::container_internal::NodeHashSetPolicy::get_hash_slot_fn()
```

AST · строки 537–539

```
538 Возвращает &TypeErasedDerefAndApplyToSlotFn<Hash, T>
```

<a id="sym-2066937"></a>

## absl::crc32c_t::crc32c_t

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 51 · prototype

```
absl::crc32c_t::crc32c_t()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066938"></a>

## absl::crc32c_t::crc32c_t

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 52 · function

```
absl::crc32c_t::crc32c_t(uint32_t crc)
```

AST · строки 52–52

```
52 Инициализирует — : crc_(crc)
52 Пустое тело функции.
```

<a id="sym-2066939"></a>

## absl::crc32c_t::crc32c_t

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 54 · prototype

```
absl::crc32c_t::crc32c_t(const crc32c_t &)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2066940"></a>

## absl::crc32c_t::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 55 · prototype

```
crc32c_t & absl::crc32c_t::operator =(const crc32c_t &)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2066941"></a>

## absl::crc32c_t::operator uint32_t

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 57 · function

```
absl::crc32c_t::operator uint32_t() const
```

Границы Ctags · строки 57–57

```
57 Возвращает crc_
```

<a id="sym-2066942"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 59 · function

```
bool absl::operator ==(crc32c_t lhs,crc32c_t rhs)
```

AST · строки 59–61

```
60 Возвращает static_cast<uint32_t>(lhs) == static_cast<uint32_t>(rhs)
```

<a id="sym-2066943"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 63 · function

```
bool absl::operator !=(crc32c_t lhs,crc32c_t rhs)
```

AST · строки 63–63

```
63 Возвращает !(lhs == rhs)
```

<a id="sym-2066944"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 66 · function

```
void absl::AbslStringify(Sink & sink,crc32c_t crc)
```

AST · строки 66–68

```
67 Вызывает absl::Format(&sink, "%08x", static_cast<uint32_t>(crc))
```

<a id="sym-2066945"></a>

## absl::crc_internal::ExtendCrc32cInternal

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 78 · prototype

```
crc32c_t absl::crc_internal::ExtendCrc32cInternal(crc32c_t initial_crc,absl::string_view buf_to_add)
```

Комментарий исходника

```
Non-inline code path for `absl::ExtendCrc32c()`. Do not call directly.
Call `absl::ExtendCrc32c()` (defined below) instead.
```

<a id="sym-2066946"></a>

## absl::ComputeCrc32c

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 89 · prototype

```
crc32c_t absl::ComputeCrc32c(absl::string_view buf)
```

Комментарий исходника

```
ComputeCrc32c()

Returns the CRC32C value of the provided string.
```

<a id="sym-2066947"></a>

## absl::ExtendCrc32c

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 102 · function

```
crc32c_t absl::ExtendCrc32c(crc32c_t initial_crc,absl::string_view buf_to_add)
```

AST · строки 102–113

```
105 Если (buf_to_add.size() <= 64)
106   Объявляет — uint32_t crc = static_cast<uint32_t>(initial_crc);
107   Если (crc_internal::ExtendCrc32cInline(&crc, buf_to_add.data(), buf_to_add.size()))
109     Возвращает crc32c_t{crc}
112 Возвращает crc_internal::ExtendCrc32cInternal(initial_crc, buf_to_add)
```

<a id="sym-2066948"></a>

## absl::ExtendCrc32cByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 123 · prototype

```
crc32c_t absl::ExtendCrc32cByZeroes(crc32c_t initial_crc,size_t length)
```

Комментарий исходника

```
ExtendCrc32cByZeroes()

Computes a CRC32C value for a buffer with an `initial_crc` CRC32C value,
where `length` bytes with a value of 0 are appended to the buffer. Using this
function is more efficient than computing a CRC32C value for the combined
buffer from scratch.

This operation has a runtime cost of O(log(`length`))
```

<a id="sym-2066949"></a>

## absl::MemcpyCrc32c

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 132 · prototype

```
crc32c_t absl::MemcpyCrc32c(void * dest,const void * src,size_t count,crc32c_t initial_crc=crc32c_t{0})
```

Комментарий исходника

```
MemcpyCrc32c()

Copies `src` to `dest` using `memcpy()` semantics, returning the CRC32C
value of the copied buffer.

Using `MemcpyCrc32c()` is potentially faster than performing the `memcpy()`
and `ComputeCrc32c()` operations separately.
```

<a id="sym-2066950"></a>

## absl::ConcatCrc32c

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 152 · prototype

```
crc32c_t absl::ConcatCrc32c(crc32c_t crc1,crc32c_t crc2,size_t crc2_length)
```

Комментарий исходника

```
ConcatCrc32c()

Calculates the CRC32C value of two buffers with known CRC32C values
concatenated together.

Given a buffer with CRC32C value `crc1` and a buffer with
CRC32C value `crc2` and length, `crc2_length`, returns the CRC32C value of
the concatenation of these two buffers.

This operation has a runtime cost of O(log(`crc2_length`)).
```

<a id="sym-2066951"></a>

## absl::RemoveCrc32cPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 165 · prototype

```
crc32c_t absl::RemoveCrc32cPrefix(crc32c_t prefix_crc,crc32c_t full_string_crc,size_t remaining_string_length)
```

Комментарий исходника

```
RemoveCrc32cPrefix()

Calculates the CRC32C value of an existing buffer with a series of bytes
(the prefix) removed from the beginning of that buffer.

Given the CRC32C value of an existing buffer, `full_string_crc`; The CRC32C
value of a prefix of that buffer, `prefix_crc`; and the length of the buffer
with the prefix removed, `remaining_string_length` , return the CRC32C
value of the buffer with the prefix removed.

This operation has a runtime cost of O(log(`remaining_string_length`)).
```

<a id="sym-2066952"></a>

## absl::RemoveCrc32cSuffix

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 177 · prototype

```
crc32c_t absl::RemoveCrc32cSuffix(crc32c_t full_string_crc,crc32c_t suffix_crc,size_t suffix_length)
```

Комментарий исходника

```
RemoveCrc32cSuffix()

Calculates the CRC32C value of an existing buffer with a series of bytes
(the suffix) removed from the end of that buffer.

Given a CRC32C value of an existing buffer `full_string_crc`, the CRC32C
value of the suffix to remove `suffix_crc`, and the length of that suffix
`suffix_len`, returns the CRC32C value of the buffer with suffix removed.

This operation has a runtime cost of O(log(`suffix_len`))
```

<a id="sym-2066953"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/crc/crc32c.h, строка 183 · function

```
std::ostream & absl::operator <<(std::ostream & os,crc32c_t crc)
```

Границы Ctags · строки 183–185

```
184 Возвращает os << absl::StreamFormat("%08x", static_cast<uint32_t>(crc))
```

<a id="sym-2066954"></a>

## absl::crc_internal::GetCpuType

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/cpu_detect.h, строка 50 · prototype

```
CpuType absl::crc_internal::GetCpuType()
```

Комментарий исходника

```
Returns the type of host CPU this code is running on.  Returns kUnknown if
the host CPU is of unknown type, or if detection otherwise fails.
```

<a id="sym-2066955"></a>

## absl::crc_internal::SupportsArmCRC32PMULL

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/cpu_detect.h, строка 57 · prototype

```
bool absl::crc_internal::SupportsArmCRC32PMULL()
```

Комментарий исходника

```
Returns whether the host CPU supports the CPU features needed for our
accelerated implementations. The CpuTypes enumerated above apart from
kUnknown support the required features. On unknown CPUs, we can use
this to see if it's safe to use hardware acceleration, though without any
tuning.
```

<a id="sym-2066956"></a>

## absl::crc_internal::CRC::~CRC

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 41 · prototype

```
absl::crc_internal::CRC::~CRC()
```

Реализация для этой записи пока не установлена.

<a id="sym-2066957"></a>

## absl::crc_internal::CRC::Extend

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 46 · prototype

```
void absl::crc_internal::CRC::Extend(uint32_t * crc,const void * bytes,size_t length) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2066958"></a>

## absl::crc_internal::CRC::ExtendByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 51 · prototype

```
void absl::crc_internal::CRC::ExtendByZeroes(uint32_t * crc,size_t length) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2066959"></a>

## absl::crc_internal::CRC::UnextendByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 56 · prototype

```
void absl::crc_internal::CRC::UnextendByZeroes(uint32_t * crc,size_t length) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2066960"></a>

## absl::crc_internal::CRC::Scramble

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 64 · prototype

```
void absl::crc_internal::CRC::Scramble(uint32_t * crc) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2066961"></a>

## absl::crc_internal::CRC::Unscramble

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 65 · prototype

```
void absl::crc_internal::CRC::Unscramble(uint32_t * crc) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2066962"></a>

## absl::crc_internal::CRC::Crc32c

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 69 · prototype

```
CRC * absl::crc_internal::CRC::Crc32c()
```

Комментарий исходника

```
Crc32c() returns the singleton implementation of CRC for the CRC32C
polynomial.  Returns a handle that MUST NOT be destroyed with delete.
```

<a id="sym-2066963"></a>

## absl::crc_internal::CRC::CRC

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 72 · prototype

```
absl::crc_internal::CRC::CRC()
```

Реализация для этой записи пока не установлена.

<a id="sym-2066964"></a>

## absl::crc_internal::CRC::CRC

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 75 · prototype

```
absl::crc_internal::CRC::CRC(const CRC &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2066965"></a>

## absl::crc_internal::CRC::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc.h, строка 76 · prototype

```
CRC & absl::crc_internal::CRC::operator =(const CRC &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2066966"></a>

## absl::crc_internal::CRC32_u8

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 70 · prototype

```
uint32_t absl::crc_internal::CRC32_u8(uint32_t crc,uint8_t v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066985) · [вариант 2](symbols-2068.md#sym-2067004)

Комментарий исходника

```
Starting with the initial value in |crc|, accumulates a CRC32 value for
unsigned integers of different sizes.
```

<a id="sym-2066967"></a>

## absl::crc_internal::CRC32_u16

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 72 · prototype

```
uint32_t absl::crc_internal::CRC32_u16(uint32_t crc,uint16_t v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066986) · [вариант 2](symbols-2068.md#sym-2067005)

<a id="sym-2066968"></a>

## absl::crc_internal::CRC32_u32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 74 · prototype

```
uint32_t absl::crc_internal::CRC32_u32(uint32_t crc,uint32_t v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066987) · [вариант 2](symbols-2068.md#sym-2067006)

<a id="sym-2066969"></a>

## absl::crc_internal::CRC32_u64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 76 · prototype

```
uint32_t absl::crc_internal::CRC32_u64(uint32_t crc,uint64_t v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066988) · [вариант 2](symbols-2068.md#sym-2067007)

<a id="sym-2066970"></a>

## absl::crc_internal::V128_Load

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 79 · prototype

```
V128 absl::crc_internal::V128_Load(const V128 * src)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066989) · [вариант 2](symbols-2068.md#sym-2067008)

Комментарий исходника

```
Loads 128 bits of integer data. |src| must be 16-byte aligned.
```

<a id="sym-2066971"></a>

## absl::crc_internal::V128_LoadU

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 82 · prototype

```
V128 absl::crc_internal::V128_LoadU(const V128 * src)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066990) · [вариант 2](symbols-2068.md#sym-2067009)

Комментарий исходника

```
Load 128 bits of integer data. |src| does not need to be aligned.
```

<a id="sym-2066972"></a>

## absl::crc_internal::V128_Store

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 85 · prototype

```
void absl::crc_internal::V128_Store(V128 * dst,V128 data)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066991) · [вариант 2](symbols-2068.md#sym-2067010)

Комментарий исходника

```
Store 128 bits of integer data. |src| must be 16-byte aligned.
```

<a id="sym-2066973"></a>

## absl::crc_internal::V128_PMulHi

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 88 · prototype

```
V128 absl::crc_internal::V128_PMulHi(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066992) · [вариант 2](symbols-2068.md#sym-2067011)

Комментарий исходника

```
Polynomially multiplies the high 64 bits of |l| and |r|.
```

<a id="sym-2066974"></a>

## absl::crc_internal::V128_PMulLow

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 91 · prototype

```
V128 absl::crc_internal::V128_PMulLow(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066993) · [вариант 2](symbols-2068.md#sym-2067012)

Комментарий исходника

```
Polynomially multiplies the low 64 bits of |l| and |r|.
```

<a id="sym-2066975"></a>

## absl::crc_internal::V128_PMul01

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 94 · prototype

```
V128 absl::crc_internal::V128_PMul01(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066994) · [вариант 2](symbols-2068.md#sym-2067013)

Комментарий исходника

```
Polynomially multiplies the low 64 bits of |r| and high 64 bits of |l|.
```

<a id="sym-2066976"></a>

## absl::crc_internal::V128_PMul10

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 97 · prototype

```
V128 absl::crc_internal::V128_PMul10(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066995) · [вариант 2](symbols-2068.md#sym-2067014)

Комментарий исходника

```
Polynomially multiplies the low 64 bits of |l| and high 64 bits of |r|.
```

<a id="sym-2066977"></a>

## absl::crc_internal::V128_Xor

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 100 · prototype

```
V128 absl::crc_internal::V128_Xor(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066996) · [вариант 2](symbols-2068.md#sym-2067015)

Комментарий исходника

```
Produces a XOR operation of |l| and |r|.
```

<a id="sym-2066978"></a>

## absl::crc_internal::V128_And

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 103 · prototype

```
V128 absl::crc_internal::V128_And(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066997) · [вариант 2](symbols-2068.md#sym-2067016)

Комментарий исходника

```
Produces an AND operation of |l| and |r|.
```

<a id="sym-2066979"></a>

## absl::crc_internal::V128_From64WithZeroFill

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 109 · prototype

```
V128 absl::crc_internal::V128_From64WithZeroFill(const uint64_t r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066998) · [вариант 2](symbols-2068.md#sym-2067017)

Комментарий исходника

```
Sets the lower half of a 128 bit register to the given 64-bit value and
zeroes the upper half.
dst[63:0] := |r|
dst[127:64] := |0|
```

<a id="sym-2066980"></a>

## absl::crc_internal::V128_ShiftRight

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 113 · prototype

```
V128 absl::crc_internal::V128_ShiftRight(const V128 l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2066999) · [вариант 2](symbols-2068.md#sym-2067018)

Комментарий исходника

```
Shift |l| right by |imm| bytes while shifting in zeros.
```

<a id="sym-2066981"></a>

## absl::crc_internal::V128_Extract32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 117 · prototype

```
int absl::crc_internal::V128_Extract32(const V128 l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2067.md#sym-2067000) · [вариант 2](symbols-2068.md#sym-2067019)

Комментарий исходника

```
Extracts a 32-bit integer from |l|, selected with |imm|.
```

<a id="sym-2066982"></a>

## absl::crc_internal::V128_Extract64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 121 · prototype

```
uint64_t absl::crc_internal::V128_Extract64(const V128 l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2068.md#sym-2067001) · [вариант 2](symbols-2068.md#sym-2067020)

Комментарий исходника

```
Extracts a 64-bit integer from |l|, selected with |imm|.
```

<a id="sym-2066983"></a>

## absl::crc_internal::V128_Low64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 124 · prototype

```
int64_t absl::crc_internal::V128_Low64(const V128 l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2068.md#sym-2067002) · [вариант 2](symbols-2068.md#sym-2067021)

Комментарий исходника

```
Extracts the low 64 bits from V128.
```

<a id="sym-2066984"></a>

## absl::crc_internal::V128_Add64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 127 · prototype

```
V128 absl::crc_internal::V128_Add64(const V128 l,const V128 r)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2068.md#sym-2067003) · [вариант 2](symbols-2068.md#sym-2067022)

Комментарий исходника

```
Add packed 64-bit integers in |l| and |r|.
```

<a id="sym-2066985"></a>

## absl::crc_internal::CRC32_u8

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 133 · function

```
uint32_t absl::crc_internal::CRC32_u8(uint32_t crc,uint8_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_crc32_u8 с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает _mm_crc32_u8(crc, v)
```

<a id="sym-2066986"></a>

## absl::crc_internal::CRC32_u16

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 137 · function

```
uint32_t absl::crc_internal::CRC32_u16(uint32_t crc,uint16_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_crc32_u16 с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает _mm_crc32_u16(crc, v)
```

<a id="sym-2066987"></a>

## absl::crc_internal::CRC32_u32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 141 · function

```
uint32_t absl::crc_internal::CRC32_u32(uint32_t crc,uint32_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_crc32_u32 с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает _mm_crc32_u32(crc, v)
```

<a id="sym-2066988"></a>

## absl::crc_internal::CRC32_u64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 145 · function

```
uint32_t absl::crc_internal::CRC32_u64(uint32_t crc,uint64_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

AST · строки 145–147

```
146 Возвращает static_cast<uint32_t>(_mm_crc32_u64(crc, v))
```

<a id="sym-2066989"></a>

## absl::crc_internal::V128_Load

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 149 · function

```
V128 absl::crc_internal::V128_Load(const V128 * src)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_load_si128 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает _mm_load_si128(src)
```

<a id="sym-2066990"></a>

## absl::crc_internal::V128_LoadU

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 151 · function

```
V128 absl::crc_internal::V128_LoadU(const V128 * src)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_loadu_si128 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает _mm_loadu_si128(src)
```

<a id="sym-2066991"></a>

## absl::crc_internal::V128_Store

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 153 · function

```
void absl::crc_internal::V128_Store(V128 * dst,V128 data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Передаёт управление _mm_store_si128 с аргументами dst, data. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает _mm_store_si128(dst, data)
```

<a id="sym-2066992"></a>

## absl::crc_internal::V128_PMulHi

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 155 · function

```
V128 absl::crc_internal::V128_PMulHi(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_clmulepi64_si128 с аргументами l, r, 0x11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает _mm_clmulepi64_si128(l, r, 0x11)
```

<a id="sym-2066993"></a>

## absl::crc_internal::V128_PMulLow

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 159 · function

```
V128 absl::crc_internal::V128_PMulLow(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_clmulepi64_si128 с аргументами l, r, 0x00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает _mm_clmulepi64_si128(l, r, 0x00)
```

<a id="sym-2066994"></a>

## absl::crc_internal::V128_PMul01

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 163 · function

```
V128 absl::crc_internal::V128_PMul01(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_clmulepi64_si128 с аргументами l, r, 0x01. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает _mm_clmulepi64_si128(l, r, 0x01)
```

<a id="sym-2066995"></a>

## absl::crc_internal::V128_PMul10

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 167 · function

```
V128 absl::crc_internal::V128_PMul10(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_clmulepi64_si128 с аргументами l, r, 0x10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает _mm_clmulepi64_si128(l, r, 0x10)
```

<a id="sym-2066996"></a>

## absl::crc_internal::V128_Xor

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 171 · function

```
V128 absl::crc_internal::V128_Xor(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_xor_si128 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает _mm_xor_si128(l, r)
```

<a id="sym-2066997"></a>

## absl::crc_internal::V128_And

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 173 · function

```
V128 absl::crc_internal::V128_And(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_and_si128 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает _mm_and_si128(l, r)
```

<a id="sym-2066998"></a>

## absl::crc_internal::V128_From64WithZeroFill

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 175 · function

```
V128 absl::crc_internal::V128_From64WithZeroFill(const uint64_t r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

AST · строки 175–177

```
176 Возвращает _mm_set_epi64x(static_cast<int64_t>(0), static_cast<int64_t>(r))
```

<a id="sym-2066999"></a>

## absl::crc_internal::V128_ShiftRight

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 180 · function

```
V128 absl::crc_internal::V128_ShiftRight(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_srli_si128 с аргументами l, imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает _mm_srli_si128(l, imm)
```

<a id="sym-2067000"></a>

## absl::crc_internal::V128_Extract32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 185 · function

```
int absl::crc_internal::V128_Extract32(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_extract_epi32 с аргументами l, imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает _mm_extract_epi32(l, imm)
```

